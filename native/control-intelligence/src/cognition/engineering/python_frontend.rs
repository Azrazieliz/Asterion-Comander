//! Semantic lowering for the closed, value-oriented Python source profile.
//!
//! CPython supplies syntax and byte spans, never execution or inferred meaning.
//! Statements become lexically scoped WP09 terms, with explicit carried state
//! for finite collection loops. Recognized compiler helpers require exact source
//! bytes, not a trusted spelling or an annotation supplied by the candidate.
use super::python_source::{kind, name, offset, raw_digest};
use super::{analysis, digest, nonempty, program, required};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
#[path="python_pattern_matching.rs"]
mod python_pattern_matching;
#[path="python_value_calls.rs"]
mod python_value_calls;
#[path="python_protected.rs"]
mod python_protected;
#[path="python_runtime_closures.rs"]
mod python_runtime_closures;
#[path="python_mutable_values.rs"]
mod python_mutable_values;
#[path="python_async_comprehensions.rs"]
mod python_async_comprehensions;
#[path="python_sync_generators.rs"]
mod python_sync_generators;
#[path="python_module_state.rs"]
mod python_module_state;
use python_runtime_closures::{CELL,RuntimeCallable,cell_read,cell_write,cell_clear};
use python_protected::{RUNTIME_SLOT,EXCEPTION_VALUE};
pub(super) fn exception_class_name(name:&str)->bool{python_protected::exception_class_name(name)}
pub(super) fn value_method_name(name:&str)->bool{
 matches!(name,"get"|"copy"|"strip"|"lstrip"|"rstrip"|"lower"|"upper"|"capitalize"|"swapcase"|"split"|"rsplit"|"splitlines"|"join"|"replace"|"startswith"|"endswith"|"find"|"rfind"|"index"|"rindex"|"count"|"isascii"|"isdecimal"|"isdigit"|"isnumeric"|"isalpha"|"isalnum"|"isspace")
}
fn source_value(operator:&str,args:Vec<Value>)->Value{json!({"op":"source.value","operator":operator,"args":args})}


type Scope = BTreeMap<String, Value>;
const FRAME: &str = "$python-defining-frame";
const OPTIONAL: &str = "$python-optional-ellipsis";
const CLOSURE: &str = "$python-local-function";
const CALLABLE: &str = "$python-original-callable";
const UNBOUND: &str = "$python-unbound-local";
fn ellipsis(node: &Value) -> bool {
    kind(node) == "Constant" && node["value"]["_unsupportedPythonConstant"] == "ellipsis"
}
fn optional_binding(value: Value) -> Value {
    json!({OPTIONAL:value})
}
fn ordinary_binding(value: &Value) -> Result<Value, String> {
    if let Some(cell)=value.get(CELL){return Ok(cell_read(cell.clone()));}
    if let Some(pair) = value.get(OPTIONAL) {
        Ok(
            json!({"op":"assert","condition":at(pair.clone(),json!(0)),"value":at(pair.clone(),json!(1)),"code":"E_UNSUPPORTED: Python Ellipsis cannot escape the JSON value profile"}),
        )
    } else if let Some(slot)=value.get(RUNTIME_SLOT) {
        Ok(choose(at(slot.clone(),json!(0)),at(slot.clone(),json!(1)),json!({"op":"source.raise","value":constant(json!({"constructor":"UnboundLocalError","arguments":["source local is unbound"],"keywords":{},"sourceDeclaredExceptionalExit":false,"ambientConstructorExecuted":false}))})))
    } else if value.get(CLOSURE).is_some() || value.get(CALLABLE).is_some() {
        Err("E_UNSUPPORTED: a local function cannot escape as a JSON value".into())
    } else if value.get(UNBOUND).is_some() {
        Err("E_SCOPE: Python local is read before an admitted assignment".into())
    } else {
        Ok(value.clone())
    }
}
fn declared_locals(node: &Value, out: &mut BTreeSet<String>) {
    match kind(node) {
        "FunctionDef" | "AsyncFunctionDef" | "ClassDef" => {
            if let Some(name) = node["name"].as_str() {
                out.insert(name.into());
            }
            return;
        }
        "Lambda" => return,
        "Assign" => {
            if let Some(targets) = node["targets"].as_array() {
                for target in targets {
                    if kind(target) != "Subscript" {
                        target_names(target, out);
                    }
                }
            }
        }
        "ExceptHandler"=>{if let Some(name)=node["name"].as_str(){out.insert(name.into());}},
        "MatchAs"|"MatchStar"=>{if let Some(name)=node["name"].as_str(){out.insert(name.into());}},
        "withitem"=>target_names(&node["optional_vars"],out),
        "AugAssign" | "AnnAssign" | "For" | "AsyncFor" => {
            if kind(&node["target"]) != "Subscript" {
                target_names(&node["target"], out);
            }
        }
        _ => {}
    }
    match node {
        Value::Array(values) => {
            for value in values {
                declared_locals(value, out);
            }
        }
        Value::Object(fields) => {
            for value in fields.values() {
                declared_locals(value, out);
            }
        }
        _ => {}
    }
}
fn literal_default(node: &Value) -> Result<Value, String> {
    match kind(node) {
        "Constant" if !node["value"].is_object() && !node["value"].is_array() => {
            Ok(node["value"].clone())
        }
        "List" | "Tuple" => Ok(Value::Array(
            node["elts"]
                .as_array()
                .ok_or("E_SYNTAX: literal default sequence")?
                .iter()
                .map(literal_default)
                .collect::<Result<Vec<_>, _>>()?,
        )),
        "Dict" => {
            let keys = node["keys"]
                .as_array()
                .ok_or("E_SYNTAX: literal default keys")?;
            let values = node["values"]
                .as_array()
                .filter(|v| v.len() == keys.len())
                .ok_or("E_SYNTAX: literal default values")?;
            let mut fields = serde_json::Map::new();
            for (key, value) in keys.iter().zip(values) {
                let key = literal_default(key)?
                    .as_str()
                    .ok_or("E_UNSUPPORTED: default record requires string keys")?
                    .to_owned();
                fields.insert(key, literal_default(value)?);
            }
            Ok(Value::Object(fields))
        }
        _ => Err(
            "E_UNSUPPORTED: default evaluation requires a qualified definition-time expression"
                .into(),
        ),
    }
}
fn constant(v: Value) -> Value {
    json!({"op":"const","value":v})
}
/// A statically written Python raise is an exceptional source outcome, not
/// an authorization to instantiate an imported exception or run a constructor.
/// Preserve exact JSON literal arguments as source evidence and abort the pure
/// computation at that branch. Dynamic constructors and chaining remain outside
/// this value profile; neither is silently treated as a successful return.
pub(super) fn declared_raise(statement:&Value)->Result<Value,String>{
    if kind(statement)!="Raise"||!statement["cause"].is_null(){return Err("E_UNSUPPORTED: Python exception chaining or re-raise".into());}
    let exception=&statement["exc"];
    if kind(exception)!="Call"||kind(&exception["func"])!="Name"{return Err("E_UNSUPPORTED: only a direct source-declared exception constructor is admitted".into());}
    let name=name(&exception["func"]["id"])?;
    if !exception_class_name(&name)&&exception["func"].get("_asterionSourceExceptionIdentity").is_none(){return Err("E_UNSUPPORTED: unrecognized source exception descriptor".into());}
    let args=exception["args"].as_array().ok_or("E_SYNTAX: declared exception argument list")?.iter().map(literal_default).collect::<Result<Vec<_>,_>>()?;
    let mut keywords=BTreeMap::new();for keyword in exception["keywords"].as_array().ok_or("E_SYNTAX: declared exception keyword list")?{
        let key=keyword["arg"].as_str().ok_or("E_UNSUPPORTED: dynamic exception keyword expansion")?;
        if keywords.insert(key.to_owned(),literal_default(&keyword["value"])?).is_some(){return Err("E_SYNTAX: duplicate exception keyword".into());}
    }
    let mut descriptor=json!({"constructor":name,"arguments":args,"keywords":keywords,"sourceDeclaredExceptionalExit":true,"ambientConstructorExecuted":false});
    if let Some(identity)=exception["func"].get("_asterionSourceExceptionIdentity"){descriptor["actualOriginalSourceExceptionIdentity"]=identity.clone();}
    if let Some(ancestors)=exception["func"].get("_asterionExceptionAncestors"){descriptor["sourceExceptionAncestors"]=ancestors.clone();}
    Ok(descriptor)
}
fn contains_declared_raise(value:&Value)->bool{
    if value["op"]=="assert"&&value["code"].as_str().is_some_and(|c|c.starts_with("PYTHON_DECLARED_RAISE:")){return true;}
    match value{Value::Array(v)=>v.iter().any(contains_declared_raise),Value::Object(v)=>v.values().any(contains_declared_raise),_=>false}
}
fn variable(n: &str) -> Value {
    json!({"op":"var","name":n})
}
fn at(v: Value, k: Value) -> Value {
    json!({"op":"at","value":v,"key":constant(k)})
}
fn choose(c: Value, a: Value, b: Value) -> Value {
    json!({"op":"if","condition":c,"then":a,"else":b})
}
fn compare(op: &str, a: Value, b: Value) -> Value {
    json!({"op":"compare","operator":op,"args":[a,b]})
}
fn numeric_compare(op: &str, a: Value, b: Value) -> Value {
    json!({"op":"compare","operator":op,"numeric":"exact-real","args":[a,b]})
}
fn raw_equal(a: Value, b: Value) -> Value {
    // Native membership compares represented JSON values directly. Canonical
    // equality normalizes Unicode and must not redefine Python string identity.
    compare("in", a, json!({"op":"array","items":[b]}))
}
fn is_type(v: Value, typ: &str) -> Value {
    json!({"op":"get","value":{"op":"match","value":v,"pattern":{"$var":"subject","$type":typ}},"path":"/matched"})
}
fn truth(v: Value) -> Value {
    let bound = variable("$python-truth:operand");
    let body = truth_bound(bound);
    local(
        vec![json!({"name":"$python-truth:operand","value":v})],
        body,
    )
}
fn truth_bound(v: Value) -> Value {
    // JSON has no user-defined __bool__, NaN, infinity, or non-finite integers.
    choose(
        is_type(v.clone(), "null"),
        constant(json!(false)),
        choose(
            is_type(v.clone(), "boolean"),
            v.clone(),
            choose(
                is_type(v.clone(), "number"),
                json!({"op":"or","items":[numeric_compare("lt",v.clone(),constant(json!(0))),numeric_compare("gt",v.clone(),constant(json!(0)))]}),
                numeric_compare("gt", json!({"op":"length","value":v}), constant(json!(0))),
            ),
        ),
    )
}
fn boolean_number(v: Value) -> Value {
    let bound = variable("$python-number:operand");
    let body = choose(
        is_type(bound.clone(), "boolean"),
        choose(bound.clone(), constant(json!(1)), constant(json!(0))),
        bound,
    );
    local(
        vec![json!({"name":"$python-number:operand","value":v})],
        body,
    )
}
fn local(bindings: Vec<Value>, body: Value) -> Value {
    if bindings.is_empty() {
        body
    } else {
        json!({"op":"let","bindings":bindings,"body":body})
    }
}
fn names_in(node: &Value, out: &mut BTreeSet<String>) {
    if kind(node) == "Name" {
        if let Some(id) = node["id"].as_str() {
            out.insert(id.into());
        }
    }
    match node {
        Value::Object(o) => {
            for v in o.values() {
                names_in(v, out)
            }
        }
        Value::Array(a) => {
            for v in a {
                names_in(v, out)
            }
        }
        _ => {}
    }
}
fn node_contains(node: &Value, types: &[&str]) -> bool {
    if types.contains(&kind(node)) {
        return true;
    }
    match node {
        Value::Object(o) => o.values().any(|v| node_contains(v, types)),
        Value::Array(a) => a.iter().any(|v| node_contains(v, types)),
        _ => false,
    }
}
fn assigned(node: &Value, out: &mut BTreeSet<String>) {
    if matches!(kind(node),"MatchAs"|"MatchStar"){if let Some(name)=node["name"].as_str(){out.insert(name.into());}}
    if kind(node) == "Assign" {
        if let Some(ts) = node["targets"].as_array() {
            for t in ts {
                target_names(t, out);
            }
        }
    }
    if kind(node) == "AugAssign" {
        target_names(&node["target"], out);
    }
    match node {
        Value::Object(o) => {
            for v in o.values() {
                assigned(v, out)
            }
        }
        Value::Array(a) => {
            for v in a {
                assigned(v, out)
            }
        }
        _ => {}
    }
}
fn target_names(node: &Value, out: &mut BTreeSet<String>) {
    match kind(node) {
        "Name" => {
            if let Some(id) = node["id"].as_str() {
                out.insert(id.into());
            }
        }
        "Tuple" | "List" => {
            if let Some(items) = node["elts"].as_array() {
                for t in items {
                    target_names(t, out);
                }
            }
        }
        "Subscript" => {
            if kind(&node["value"]) == "Name" {
                if let Some(id) = node["value"]["id"].as_str() {
                    out.insert(id.into());
                }
            }
        }
        _ => {}
    }
}

#[derive(Clone)]
struct Signature {
    positional: Vec<String>,
    positional_only: usize,
    keyword_only: Vec<String>,
    vararg: Option<String>,
    kwarg: Option<String>,
    defaults: BTreeMap<String, Value>,
}
impl Signature {
    fn read(function: &Value) -> Result<Self, String> {
        if !matches!(kind(function),"FunctionDef"|"AsyncFunctionDef"|"Lambda") {
            return Err("E_SYNTAX: owned Python callable".into());
        }
        let args = &function["args"];
        let mut positional = Vec::new();
        for field in ["posonlyargs", "args"] {
            for a in args[field]
                .as_array()
                .ok_or("E_SYNTAX: positional signature")?
            {
                positional.push(name(&a["arg"])?);
            }
        }
        let positional_only = args["posonlyargs"].as_array().unwrap().len();
        let keyword_only = args["kwonlyargs"]
            .as_array()
            .ok_or("E_SYNTAX: keyword-only signature")?
            .iter()
            .map(|a| name(&a["arg"]))
            .collect::<Result<Vec<_>, _>>()?;
        let vararg = if args["vararg"].is_null() {
            None
        } else {
            Some(name(&args["vararg"]["arg"])?)
        };
        let kwarg = if args["kwarg"].is_null() {
            None
        } else {
            Some(name(&args["kwarg"]["arg"])?)
        };
        let mut defaults = BTreeMap::new();
        let supplied = args["defaults"]
            .as_array()
            .ok_or("E_SYNTAX: default signature")?;
        if supplied.len() > positional.len() {
            return Err("E_SYNTAX: too many positional defaults".into());
        }
        for (n, v) in positional[positional.len() - supplied.len()..]
            .iter()
            .zip(supplied)
        {
            defaults.insert(n.clone(), v.clone());
        }
        let supplied = args["kw_defaults"]
            .as_array()
            .ok_or("E_SYNTAX: keyword defaults")?;
        if supplied.len() != keyword_only.len() {
            return Err("E_SYNTAX: keyword default arity".into());
        }
        for (n, v) in keyword_only.iter().zip(supplied) {
            if !v.is_null() {
                defaults.insert(n.clone(), v.clone());
            }
        }
        let result = Self {
            positional,
            positional_only,
            keyword_only,
            vararg,
            kwarg,
            defaults,
        };
        let params = result.parameters();
        if params.iter().collect::<BTreeSet<_>>().len() != params.len() {
            return Err("E_SYNTAX: duplicate formal binding".into());
        }
        Ok(result)
    }
    fn parameters(&self) -> Vec<String> {
        self.positional
            .iter()
            .chain(&self.keyword_only)
            .chain(self.vararg.iter())
            .chain(self.kwarg.iter())
            .cloned()
            .collect()
    }
    fn sentinel(&self, name: &str) -> bool {
        self.defaults.get(name).is_some_and(ellipsis)
    }
    fn metadata(&self) -> Result<Value, String> {
        let defaults = self
            .defaults
            .iter()
            .map(|(name, node)| {
                Ok((
                    name.clone(),
                    if ellipsis(node) {
                        json!({"kind":"ellipsis"})
                    } else {
                        json!({"kind":"json","value":literal_default(node)?})
                    },
                ))
            })
            .collect::<Result<BTreeMap<_, _>, String>>()?;
        Ok(
            json!({"positional":self.positional,"positionalOnly":self.positional_only,"keywordOnly":self.keyword_only,"vararg":self.vararg,"kwarg":self.kwarg,"defaults":defaults,
            "ellipsisParameters":self.defaults.iter().filter(|(_,node)|ellipsis(node)).map(|(name,_)|name).collect::<Vec<_>>(),
            "entryConvention":"input object binds every formal; varargs use arrays; keyword captures use records; Ellipsis-default formals use [present,value] pairs from cognition.engineering.python.arguments"}),
        )
    }
}
#[derive(Clone)]
enum End {
    Null,
    State(BTreeSet<String>),
}
struct Compiler<'a> {
    definitions: &'a BTreeMap<String, Value>,
    functions: BTreeMap<String, Value>,
    active: BTreeSet<String>,
    used: BTreeSet<String>,
    intrinsics: BTreeMap<String, String>,
    next: u64,
    lifted: u64,
    virtual_source_overlay: bool,
    precise_source_values: bool,
    specializations: BTreeMap<String,Value>,
    eager_iterators: u32,
    runtime_callables:BTreeMap<String,RuntimeCallable>,
    runtime_dispatch_used:bool,
    runtime_await_used:bool,
    runtime_sleep_used:bool,
    original_repository_link:bool,
    mutable_source_values:bool,
    module_initialization:bool,
    module_binding_ids:BTreeSet<String>,
}
impl<'a> Compiler<'a> {
    fn fresh(&mut self) -> String {
        let n = format!("$python-local:{}", self.next);
        self.next += 1;
        n
    }
    fn expression_once(&mut self, value: Value) -> (Value, Value) {
        let n = self.fresh();
        (json!({"name":n,"value":value}), variable(&n))
    }
    fn statement_continuation(
        &mut self,
        bindings: Vec<Value>,
        body: Value,
    ) -> Result<Value, String> {
        // A source assignment replaces a lexical value. Keeping every prior
        // SSA version in one native scope retains entire obsolete records.
        // Closure conversion gives the tail only the values it actually reads;
        // WP09's ordinary tail-call transition can then release the old scope.
        // Argument evaluation remains ordered and no source value is omitted.
        let report = analysis::analyze_program(&program(body.clone(), &BTreeMap::new()), None)?;
        let captures: Vec<String> = serde_json::from_value(report["freeVariables"].clone())
            .map_err(|_| "E_INVARIANT: continuation free variables")?;
        let id = format!("$python-statement-continuation:{}", self.fresh());
        self.functions
            .insert(id.clone(), json!({"parameters":captures,"body":body}));
        self.lifted += 1;
        Ok(local(
            bindings,
            json!({"op":"call","name":id,"args":captures.iter().map(|name|variable(name)).collect::<Vec<_>>()}),
        ))
    }
    fn function_scope(
        &mut self,
        signature: &Signature,
        body: &Value,
        mut scope: Scope,
        inputs: bool,
    ) -> Scope {
        scope.insert(FRAME.into(), json!(self.fresh()));
        let mut locals = BTreeSet::new();
        declared_locals(body, &mut locals);
        let mut outer=BTreeSet::new();python_runtime_closures::declaration_names(body,"Nonlocal",&mut outer);python_runtime_closures::declaration_names(body,"Global",&mut outer);locals.retain(|n|!outer.contains(n));
        for name in locals {
            scope.insert(name, json!({"$python-unbound-local":true}));
        }
        for name in signature.parameters() {
            let value = if inputs {
                json!({"op":"input","path":format!("/{}",analysis::escape(&name))})
            } else {
                variable(&name)
            };
            scope.insert(
                name.clone(),
                if signature.sentinel(&name) {
                    optional_binding(value)
                } else {
                    value
                },
            );
        }
        scope
    }
    fn call_value(
        &mut self,
        signature: &Signature,
        formal: &str,
        node: &Value,
        scope: &Scope,
        depth: usize,
    ) -> Result<Value, String> {
        // A callable argument is an actual source function/closure value.
        // Its defining lexical cells, not a copied callback prediction,
        // cross the original source call boundary.
        if signature.sentinel(formal) {
            if ellipsis(node) {
                return Ok(constant(json!([false, null])));
            }
            if kind(node) == "Name" {
                if let Some(pair) = scope.get(&name(&node["id"])?).and_then(|v| v.get(OPTIONAL)) {
                    return Ok(pair.clone());
                }
            }
            Ok(
                json!({"op":"array","items":[constant(json!(true)),self.expression(node,scope,depth+1)?]}),
            )
        } else {
            self.expression(node, scope, depth + 1)
        }
    }
    fn function(&mut self, id: &str) -> Result<(), String> {
        if self.functions.contains_key(id) || self.active.contains(id) {
            return Ok(());
        }
        let function = self
            .definitions
            .get(id)
            .ok_or_else(|| format!("E_DEPENDENCY: exact owned Python definition {id}"))?
            .clone();
        let signature = Signature::read(&function)?;
        self.active.insert(id.into());
        let params = signature.parameters();
        let scope = self.function_scope(&signature, &function["body"], Scope::new(), false);
        let (scope,prelude)=self.prepare_runtime_frame(&signature,&function["body"],scope)?;
        let body = local(prelude,self.owned_function_body(function["body"].as_array().ok_or("E_SYNTAX: function statements")?,scope)?);
        self.functions
            .insert(id.into(), json!({"parameters":params,"body":body}));
        self.active.remove(id);
        self.used.insert(id.into());
        Ok(())
    }
    fn call_bound_function(&mut self,original:&str,signature:&Signature,values:Vec<Value>)->Result<Value,String>{
        let formals=signature.parameters();
        let callbacks=formals.iter().zip(&values).filter_map(|(formal,value)|value.get(CALLABLE).and_then(Value::as_str).map(|id|(formal.clone(),id.to_owned()))).collect::<BTreeMap<_,_>>();
        if callbacks.is_empty(){
            self.function(original)?;return Ok(json!({"op":"call","name":original,"args":values}));
        }
        for callable in callbacks.values(){if !self.definitions.contains_key(callable){return Err("E_DEPENDENCY: source higher-order callback declaration disappeared".into());}}
        let identity=json!({"originalFunction":original,"sourceCallableFormals":callbacks});
        let id=format!("$python-source-callable-specialization:{}",digest("control.python.original-callable-specialization",&identity)?);
        if !self.functions.contains_key(&id)&&!self.active.contains(&id){
            let function=self.definitions.get(original).ok_or("E_DEPENDENCY: source callable specialization definition")?.clone();
            let mut scope=self.function_scope(signature,&function["body"],Scope::new(),false);
            for (formal,callback)in &callbacks{scope.insert(formal.clone(),json!({CALLABLE:callback}));}
            let parameters=formals.iter().filter(|n|!callbacks.contains_key(*n)).cloned().collect::<Vec<_>>();
            self.active.insert(id.clone());
            let (scope,prelude)=self.prepare_runtime_frame(signature,&function["body"],scope)?;
            let body=local(prelude,self.owned_function_body(function["body"].as_array().ok_or("E_SYNTAX: specialized original callable body")?,scope)?);
            self.active.remove(&id);self.used.insert(original.into());
            self.functions.insert(id.clone(),json!({"parameters":parameters,"body":body}));
            self.specializations.insert(id.clone(),identity);
        }
        let args=formals.iter().zip(values).filter(|(formal,_)|!callbacks.contains_key(*formal)).map(|(_,value)|value).collect::<Vec<_>>();
        Ok(json!({"op":"call","name":id,"args":args}))
    }
    fn bind_dynamic_signature(&mut self,signature:&Signature,owner:&str,args:&[Value],keywords:&[Value],scope:&Scope,depth:usize)->Result<(Vec<Value>,Vec<Value>),String>{
        if args.iter().any(ellipsis)||keywords.iter().any(|k|ellipsis(&k["value"])){return Err("E_SCOPE: dynamic argument expansion containing explicit Ellipsis requires exact sentinel identity".into());}
        let mut bindings=vec![];let mut positional=constant(json!([]));let mut keyword_record=constant(json!({}));
        for node in args{
            let value=if kind(node)=="Starred"{let value=self.expression(&node["value"],scope,depth+1)?;self.finite_iterable(value,false)}
                else{json!({"op":"array","items":[self.expression(node,scope,depth+1)?]})};
            let next=json!({"op":"concat","args":[positional,value]});let(b,v)=self.expression_once(next);bindings.push(b);positional=v;
        }
        for keyword in keywords{
            let value=self.expression(&keyword["value"],scope,depth+1)?;
            let part=if let Some(name)=keyword["arg"].as_str(){json!({"op":"record","fields":BTreeMap::from([(name.to_owned(),value)])})}else{self.source_read(value)};
            let next=source_value("merge_keywords",vec![keyword_record,part]);let(b,v)=self.expression_once(next);bindings.push(b);keyword_record=v;
        }
        let metadata=if self.mutable_source_values{self.runtime_signature_metadata(signature,owner,depth+1)?}else{constant(signature.metadata()?)};let bound=source_value("bind_call",vec![positional,keyword_record,metadata]);
        let(binding,bound)=self.expression_once(bound);bindings.push(binding);
        let values=(0..signature.parameters().len()).map(|i|at(bound.clone(),json!(i))).collect();
        Ok((bindings,values))
    }
    fn signature_call(
        &mut self,
        signature: &Signature,
        owner:&str,
        args: &[Value],
        keywords: &[Value],
        scope: &Scope,
        depth: usize,
    ) -> Result<(Vec<Value>,Vec<Value>), String> {
        if args.iter().any(|a| kind(a) == "Starred") || keywords.iter().any(|k| k["arg"].is_null())
        {
            return self.bind_dynamic_signature(signature,owner,args,keywords,scope,depth+1);
        }
        if args.len() > signature.positional.len() && signature.vararg.is_none() {
            return Err("E_TYPE: too many positional call arguments".into());
        }
        let mut values = BTreeMap::new();
        let mut extra = Vec::new();
        let mut bindings=vec![];let eager=!keywords.is_empty();
        for (i, arg) in args.iter().enumerate() {
            if let Some(n) = signature.positional.get(i) {
                let value=self.call_value(signature,n,arg,scope,depth+1)?;
                let value=if eager&&value.get(CALLABLE).is_none(){let(b,v)=self.expression_once(value);bindings.push(b);v}else{value};
                values.insert(n.clone(),value);
            } else {
                let value=self.expression(arg,scope,depth+1)?;
                let value=if eager{let(b,v)=self.expression_once(value);bindings.push(b);v}else{value};
                extra.push(value);
            }
        }
        let mut extras = serde_json::Map::new();
        let mut seen = BTreeSet::new();
        for k in keywords {
            let n = name(&k["arg"])?;
            if !seen.insert(n.clone()) {
                return Err("E_TYPE: duplicate Python call keyword".into());
            }
            let formal = signature.positional[signature.positional_only..].contains(&n)
                || signature.keyword_only.contains(&n);
            if formal {
                let value = self.call_value(signature, &n, &k["value"], scope, depth + 1)?;
                let value=if value.get(CALLABLE).is_none(){let(b,v)=self.expression_once(value);bindings.push(b);v}else{value};
                if values.insert(n, value).is_some() {
                    return Err("E_TYPE: repeated positional and keyword argument".into());
                }
            } else if signature.kwarg.is_some() {
                let value=self.expression(&k["value"],scope,depth+1)?;
                let(b,v)=self.expression_once(value);bindings.push(b);extras.insert(n,v);
            } else {
                return Err("E_TYPE: unknown or positional-only keyword argument".into());
            }
        }
        for n in signature.positional.iter().chain(&signature.keyword_only) {
            if !values.contains_key(n) {
                let d = signature
                    .defaults
                    .get(n)
                    .ok_or_else(|| format!("E_TYPE: missing Python argument {n}"))?;
                let value = if ellipsis(d) {
                    constant(json!([false, null]))
                } else {
                    self.source_default(owner,n,d)?
                };
                values.insert(n.clone(), value);
            }
        }
        if let Some(n) = &signature.vararg {
            values.insert(n.clone(), json!({"op":"array","items":extra}));
        }
        if let Some(n) = &signature.kwarg {
            values.insert(n.clone(), json!({"op":"record","fields":extras}));
        }
        let values=signature.parameters().iter().map(|n|values.remove(n).ok_or_else(||"E_INVARIANT: bound formal argument".to_owned())).collect::<Result<Vec<_>,_>>()?;
        Ok((bindings,values))
    }
    fn bind_target(
        &mut self,
        target: &Value,
        value: Value,
        scope: &mut Scope,
        owned: &mut BTreeSet<String>,
    ) -> Result<Vec<Value>, String> {
        match kind(target) {
            "Name" if python_module_state::marked(target)=>{let actual=self.module_write(target,value)?;let(b,_)=self.expression_once(actual);Ok(vec![b])},
            "Name" => {
                let n = name(&target["id"])?;
                let alias = self.fresh();
                if let Some(cell)=scope.get(&n).and_then(|v|v.get(CELL)).cloned(){owned.remove(&n);return Ok(vec![json!({"name":alias,"value":cell_write(cell,value)})]);}
                scope.insert(n.clone(), variable(&alias));
                owned.remove(&n);
                Ok(vec![json!({"name":alias,"value":value})])
            }
            "Tuple" | "List" => {
                let elements = target["elts"]
                    .as_array()
                    .ok_or("E_SYNTAX: unpacking target")?;
                let value=if self.mutable_source_values{self.source_iterable(value,false)}else{value};
                let (binding, v) = self.expression_once(value);
                let checked = self.fresh();
                let mut result = vec![
                    binding,
                    json!({"name":checked,"value":{"op":"assert","condition":compare("eq",json!({"op":"length","value":v.clone()}),constant(json!(elements.len()))),"value":v,"code":"E_TYPE: exact Python unpacking arity"}}),
                ];
                for (i, t) in elements.iter().enumerate() {
                    result.extend(self.bind_target(
                        t,
                        at(variable(&checked), json!(i)),
                        scope,
                        owned,
                    )?);
                }
                Ok(result)
            }
            "Subscript" if self.mutable_source_values=>self.source_mutation_target(target,value,scope,0),
            "Subscript" if kind(&target["value"]) == "Name" => {
                let n = name(&target["value"]["id"])?;
                if !owned.contains(&n) {
                    return Err(
                        "E_UNSUPPORTED: mutation requires an unaliased locally constructed record"
                            .into(),
                    );
                }
                let before = ordinary_binding(scope.get(&n).ok_or("E_SCOPE: mutated local record")?)?;
                let key = self.expression(&target["slice"], scope, 0)?;
                let replacement = json!({"op":"merge","replace":true,"args":[before,{"op":"object","entries":{"op":"array","items":[{"op":"array","items":[key,value]}]}}]});
                let alias = self.fresh();
                if let Some(cell)=scope.get(&n).and_then(|v|v.get(CELL)).cloned(){return Ok(vec![json!({"name":alias,"value":cell_write(cell,replacement)})]);}
                scope.insert(n, variable(&alias));
                Ok(vec![json!({"name":alias,"value":replacement})])
            }
            _ => Err(
                "E_UNSUPPORTED: Python assignment target escapes the owned value profile".into(),
            ),
        }
    }
    fn block(
        &mut self,
        statements: &[Value],
        mut scope: Scope,
        mut owned: BTreeSet<String>,
        end: End,
        depth: usize,
    ) -> Result<Value, String> {
        if depth > 256 {
            return Err("E_RESOURCE: native Python statement nesting".into());
        }
        let Some((statement, rest)) = statements.split_first() else {
            return Ok(match end {
                End::Null => constant(Value::Null),
                End::State(names) => {
                    json!({"op":"record","fields":names.iter().map(|n|Ok((n.clone(),ordinary_binding(scope.get(n).ok_or("E_SCOPE: loop-carried name absent")?)?))).collect::<Result<BTreeMap<_,_>,String>>()?})
                }
            });
        };
        match kind(statement) {
            "FunctionDef"|"AsyncFunctionDef" => {
                let bindings=self.runtime_define_statement(statement,&mut scope,&mut owned,depth+1)?;
                let next=self.block(rest,scope,owned,end,depth+1)?;self.statement_continuation(bindings,next)
            }
            "Nonlocal"=>self.block(rest,scope,owned,end,depth+1),
            "Global"=>{self.module_global_declaration(statement)?;self.block(rest,scope,owned,end,depth+1)},
            "Delete"=>{let mut bindings=vec![];for target in statement["targets"].as_array().ok_or("E_SYNTAX: original deletion targets")?{bindings.extend(self.source_delete_target(target,&scope,depth+1)?);}let next=self.block(rest,scope,owned,end,depth+1)?;self.statement_continuation(bindings,next)}
            "Return" => {
                if statement["value"].is_null() {
                    Ok(constant(Value::Null))
                } else {
                    self.expression(&statement["value"], &scope, depth + 1)
                }
            }
            "Raise" => {
                if let Ok(descriptor)=declared_raise(statement){
                    Ok(json!({"op":"assert","condition":{"op":"const","value":false},"value":{"op":"const","value":null},"code":format!("PYTHON_DECLARED_RAISE:{}",descriptor)}))
                }else{Ok(json!({"op":"source.raise","value":self.protected_raise_value(statement,&scope,depth+1)?}))}
            }
            "Pass" => self.block(rest, scope, owned, end, depth + 1),
            "Expr"
                if kind(&statement["value"]) == "Constant"
                    && statement["value"]["value"].is_string() =>
            {
                self.block(rest, scope, owned, end, depth + 1)
            }
            "Expr"=>{let expression=self.expression(&statement["value"],&scope,depth+1)?;let (binding,_)=self.expression_once(expression);let next=self.block(rest,scope,owned,end,depth+1)?;self.statement_continuation(vec![binding],next)},
            "Assert"=>{let condition=self.expression(&statement["test"],&scope,depth+1)?;let condition=self.source_truth(condition);let error=json!({"op":"source.raise","value":constant(json!({"constructor":"AssertionError","arguments":[],"keywords":{},"sourceDeclaredExceptionalExit":true,"ambientConstructorExecuted":false}))});let next=self.block(rest,scope,owned,end,depth+1)?;Ok(choose(condition,next,error))},
            "Assign"|"AnnAssign" => {
                if statement["value"].is_null(){return self.block(rest,scope,owned,end,depth+1);}
                let targets=if kind(statement)=="AnnAssign"{vec![&statement["target"]]}else{statement["targets"].as_array().filter(|v|!v.is_empty()).ok_or("E_SYNTAX: source assignment targets")?.iter().collect::<Vec<_>>()};
                if targets.len()>1&&!self.mutable_source_values{return Err("E_UNSUPPORTED: chained source assignment may alias mutable values".into());}
                let mut references = BTreeSet::new();
                names_in(&statement["value"], &mut references);
                for n in references {
                    owned.remove(&n);
                }
                let value = self.expression(&statement["value"], &scope, depth + 1)?;
                let mut bindings=vec![];let value=if targets.len()>1{let(b,v)=self.expression_once(value);bindings.push(b);v}else{value};
                for target in &targets{bindings.extend(self.bind_target(target,value.clone(),&mut scope,&mut owned)?);if kind(target)=="Name"&&kind(&statement["value"])=="Dict"&&!self.mutable_source_values{owned.insert(name(&target["id"])?);}}
                let body = self.block(rest, scope, owned, end, depth + 1)?;
                self.statement_continuation(bindings, body)
            }
            "AugAssign" if kind(&statement["target"]) == "Name" => {
                let n = name(&statement["target"]["id"])?;
                let left = if python_module_state::marked(&statement["target"]){self.module_read(&statement["target"])?}else{ordinary_binding(scope.get(&n).ok_or("E_SCOPE: augmented local assignment")?)?};
                let right = self.expression(&statement["value"], &scope, depth + 1)?;
                let value = self.source_augment(left,kind(&statement["op"]),right)?;
                let bindings =
                    self.bind_target(&statement["target"], value, &mut scope, &mut owned)?;
                let body = self.block(rest, scope, owned, end, depth + 1)?;
                self.statement_continuation(bindings, body)
            }
            "AugAssign" if self.mutable_source_values&&kind(&statement["target"])=="Subscript"=>{let bindings=self.source_augmented_index(statement,&scope,depth+1)?;let next=self.block(rest,scope,owned,end,depth+1)?;self.statement_continuation(bindings,next)},
            "If" => {
                let condition = self.expression(&statement["test"], &scope, depth + 1)?;
                let mut yes = statement["body"]
                    .as_array()
                    .ok_or("E_SYNTAX: if statements")?
                    .clone();
                yes.extend_from_slice(rest);
                let mut no = statement["orelse"]
                    .as_array()
                    .ok_or("E_SYNTAX: else statements")?
                    .clone();
                no.extend_from_slice(rest);
                Ok(choose(
                    self.source_truth(condition),
                    self.block(&yes, scope.clone(), owned.clone(), end.clone(), depth + 1)?,
                    self.block(&no, scope, owned, end, depth + 1)?,
                ))
            }
            "Match"=>{let expanded=self.expand_original_match(statement,&scope)?;let done=self.protected_block(&expanded,scope.clone(),owned.clone(),depth+1)?;self.protected_to_ordinary(done,rest,&scope,owned,end,depth+1)}
            "Try"=>{
                let done=self.protected_try(statement,scope.clone(),owned.clone(),depth+1)?;
                self.protected_to_ordinary(done,rest,&scope,owned,end,depth+1)
            }
            "While"=>{
                let done=self.protected_while(statement,&[],scope.clone(),owned.clone(),depth+1)?;
                self.protected_to_ordinary(done,rest,&scope,owned,end,depth+1)
            }
            "AsyncFor"=>{let done=self.protected_async_for(statement,&[],scope.clone(),owned.clone(),depth+1)?;self.protected_to_ordinary(done,rest,&scope,owned,end,depth+1)},
            "AsyncWith"=>{let done=self.protected_async_with(statement,scope.clone(),owned.clone(),depth+1)?;self.protected_to_ordinary(done,rest,&scope,owned,end,depth+1)},
            "With"=>{let done=self.protected_sync_with(statement,scope.clone(),owned.clone(),depth+1)?;self.protected_to_ordinary(done,rest,&scope,owned,end,depth+1)},
            "For" if node_contains(&statement["body"],&["Try","Return","Break","Continue","Await"])||statement["orelse"].as_array().is_some_and(|a|!a.is_empty())||self.mutable_source_values||scope.values().any(|v|v.get(RUNTIME_SLOT).is_some()||v.get(CELL).is_some())=>{
                let done=self.protected_for(statement,&[],scope.clone(),owned.clone(),depth+1)?;
                self.protected_to_ordinary(done,rest,&scope,owned,end,depth+1)
            }
            "For" => {
                if !statement["orelse"]
                    .as_array()
                    .ok_or("E_SYNTAX: for else")?
                    .is_empty()
                    || node_contains(
                        &statement["body"],
                        &["Return", "Break", "Continue", "Yield", "Await"],
                    )
                {
                    return Err("E_UNSUPPORTED: loop control requires explicit completion semantics outside the current profile".into());
                }
                let iterable = self.expression(&statement["iter"], &scope, depth + 1)?;
                let values = self.finite_iterable(iterable,false);
                let mut changes = BTreeSet::new();
                assigned(&statement["body"], &mut changes);
                let mut targets = BTreeSet::new();
                target_names(&statement["target"], &mut targets);
                let mut reads = BTreeSet::new();
                names_in(&Value::Array(rest.to_vec()), &mut reads);
                if targets.iter().any(|n| {
                    reads.contains(n) && !scope.get(n).is_some_and(|v| v.get(UNBOUND).is_none())
                }) {
                    return Err(
                        "E_UNSUPPORTED: possibly unbound loop target escapes an empty collection"
                            .into(),
                    );
                }
                changes.extend(
                    targets
                        .iter()
                        .filter(|n| scope.get(*n).is_some_and(|v| v.get(UNBOUND).is_none()))
                        .cloned(),
                );
                if changes.iter().any(|n| {
                    !scope.get(n).is_some_and(|v| v.get(UNBOUND).is_none()) && reads.contains(n)
                }) {
                    return Err(
                        "E_UNSUPPORTED: possibly unbound loop local escapes an empty collection"
                            .into(),
                    );
                }
                changes.retain(|n| scope.get(n).is_some_and(|v| v.get(UNBOUND).is_none()));
                let initial = json!({"op":"record","fields":changes.iter().map(|n|(n.clone(),scope[n].clone())).collect::<BTreeMap<_,_>>()});
                let state = self.fresh();
                let item = self.fresh();
                let ordinal = self.fresh();
                let mut inner = scope.clone();
                for n in &changes {
                    inner.insert(n.clone(), at(variable(&state), json!(n)));
                }
                let prefix = self.bind_target(
                    &statement["target"],
                    variable(&item),
                    &mut inner,
                    &mut owned.clone(),
                )?;
                let step = local(
                    prefix,
                    self.block(
                        statement["body"].as_array().ok_or("E_SYNTAX: for body")?,
                        inner,
                        owned.clone(),
                        End::State(changes.clone()),
                        depth + 1,
                    )?,
                );
                let folded = json!({"op":"fold","value":values,"initial":initial,"itemName":item,"indexName":ordinal,"accumulatorName":state,"body":step});
                let (binding, value) = self.expression_once(folded);
                for n in &changes {
                    scope.insert(n.clone(), at(value.clone(), json!(n)));
                }
                Ok(local(
                    vec![binding],
                    self.block(rest, scope, owned, end, depth + 1)?,
                ))
            }
            other => Err(format!(
                "E_UNSUPPORTED: Python statement {other}; retained as an explicit semantic gap"
            )),
        }
    }
    fn binary(&mut self, operator: &str, left: Value, right: Value) -> Result<Value, String> {
        if self.mutable_source_values{return Ok(self.source_binary_mutable(left,operator,right));}
        if self.precise_source_values||!matches!(operator,"Add"|"Sub"|"Mult"){
            if !matches!(operator,"Add"|"Sub"|"Mult"|"Div"|"FloorDiv"|"Mod"|"Pow"|"BitAnd"|"BitOr"|"BitXor"|"LShift"|"RShift"){return Err(format!("E_UNSUPPORTED: Python arithmetic {operator}"));}
            return Ok(source_value(&format!("binary.{operator}"),vec![left,right]));
        }
        let op=match operator{"Add"=>"add","Sub"=>"sub","Mult"=>"mul",_=>unreachable!()};
        let (a, av) = self.expression_once(left);
        let (b, bv) = self.expression_once(right);
        let integer = json!({"op":"integer","operator":op,"args":[boolean_number(av.clone()),boolean_number(bv.clone())]});
        let value = if operator == "Add" {
            choose(
                json!({"op":"or","items":[is_type(av.clone(),"string"),is_type(av.clone(),"array")]}),
                json!({"op":"concat","args":[av,bv]}),
                integer,
            )
        } else {
            integer
        };
        Ok(local(vec![a, b], value))
    }
    fn equal(&mut self, left: Value, right: Value) -> Value {
        const ID: &str = "$python-json-equality/1";
        if !self.functions.contains_key(ID) {
            // Value equality is recursive and keeps Python's bool/number rule.
            // It is distinct from canonical, typed WP09 equality in a program.
            let a = variable("a");
            let b = variable("b");
            let both_numbers = json!({"op":"and","items":[json!({"op":"or","items":[is_type(a.clone(),"number"),is_type(a.clone(),"boolean")]}),json!({"op":"or","items":[is_type(b.clone(),"number"),is_type(b.clone(),"boolean")]})]});
            let numeric = json!({"op":"and","items":[numeric_compare("le",boolean_number(a.clone()),boolean_number(b.clone())),numeric_compare("ge",boolean_number(a.clone()),boolean_number(b.clone()))]});
            let recurse = |x: Value, y: Value| json!({"op":"call","name":ID,"args":[x,y]});
            let sequence = choose(
                compare(
                    "eq",
                    json!({"op":"length","value":a.clone()}),
                    json!({"op":"length","value":b.clone()}),
                ),
                json!({"op":"fold","value":a.clone(),"initial":constant(json!(true)),"itemName":"element","indexName":"ordinal","accumulatorName":"same","body":{"op":"and","items":[variable("same"),recurse(variable("element"),json!({"op":"at","value":b.clone(),"key":variable("ordinal")}))]}}),
                constant(json!(false)),
            );
            let record = choose(
                raw_equal(
                    json!({"op":"keys","value":a.clone()}),
                    json!({"op":"keys","value":b.clone()}),
                ),
                json!({"op":"fold","value":{"op":"keys","value":a.clone()},"initial":constant(json!(true)),"itemName":"key","indexName":"ordinal","accumulatorName":"same","body":{"op":"and","items":[variable("same"),recurse(json!({"op":"at","value":a.clone(),"key":variable("key")}),json!({"op":"at","value":b.clone(),"key":variable("key")}))]}}),
                constant(json!(false)),
            );
            let body = choose(
                both_numbers,
                numeric,
                choose(
                    json!({"op":"and","items":[is_type(a.clone(),"array"),is_type(b.clone(),"array")]}),
                    sequence,
                    choose(
                        json!({"op":"and","items":[is_type(a.clone(),"object"),is_type(b.clone(),"object")]}),
                        record,
                        raw_equal(a, b),
                    ),
                ),
            );
            self.functions
                .insert(ID.into(), json!({"parameters":["a","b"],"body":body}));
        }
        json!({"op":"call","name":ID,"args":[left,right]})
    }
    /// Convert a finite represented Python iterable exactly once to the
    /// native sequence carrier. Unicode text iterates by characters. The
    /// JSON record representation does not retain Python insertion order;
    /// its keys may therefore be iterated only for order-independent
    /// identity-key record reconstruction, never arbitrary list/loop order.
    fn finite_iterable(&mut self, value: Value, unordered_record_keys: bool) -> Value {
        if self.mutable_source_values{return self.source_iterable(value,unordered_record_keys);}
        if matches!(value["op"].as_str(),Some("array"|"range"|"text.chars"|"keys")) || value["op"]=="const"&&value["value"].is_array(){return value;}
        if self.precise_source_values{return source_value("sequence",vec![value,constant(json!(unordered_record_keys))]);}
        let(binding,v)=self.expression_once(value);
        let sequence=choose(is_type(v.clone(),"string"),json!({"op":"text.chars","value":v.clone()}),json!({"op":"assert","condition":is_type(v.clone(),"array"),"value":v.clone(),"code":"E_TYPE: finite Python iterable requires represented array or text; ordered dictionary iteration is unresolved"}));
        let result=if unordered_record_keys{choose(is_type(v.clone(),"object"),json!({"op":"keys","value":v}),sequence)}else{sequence};
        local(vec![binding],result)
    }
    fn comprehension(
        &mut self,
        node: &Value,
        scope: &Scope,
        depth: usize,
    ) -> Result<Value, String> {
        let generators = node["generators"]
            .as_array()
            .filter(|v| !v.is_empty())
            .ok_or("E_SYNTAX: comprehension generators")?;
        self.comprehension_level(node, generators, scope, depth + 1)
    }
    fn comprehension_level(
        &mut self,
        node: &Value,
        generators: &[Value],
        scope: &Scope,
        depth: usize,
    ) -> Result<Value, String> {
        if depth > 256 {
            return Err("E_RESOURCE: comprehension nesting".into());
        }
        if generators.is_empty() {
            let value = if kind(node) == "DictComp" {
                json!({"op":"array","items":[self.expression(&node["key"],scope,depth+1)?,self.expression(&node["value"],scope,depth+1)?]})
            } else {
                self.expression(&node["elt"], scope, depth + 1)?
            };
            return Ok(json!({"op":"array","items":[value]}));
        }
        let g = &generators[0];
        if g["is_async"] != 0 {
            return Err("E_UNSUPPORTED: async comprehension has effects".into());
        }
        let iterable = self.expression(&g["iter"], scope, depth + 1)?;
        let identity_key_record=kind(node)=="DictComp"&&generators.len()==1&&node["generators"].as_array().is_some_and(|g|g.len()==1)&&kind(&node["key"])=="Name"&&kind(&g["target"])=="Name"&&node["key"]["id"]==g["target"]["id"];
        let values = self.finite_iterable(iterable,identity_key_record);
        let item = self.fresh();
        let index = self.fresh();
        let acc = self.fresh();
        let mut inner = scope.clone();
        let bindings = self.bind_target(
            &g["target"],
            variable(&item),
            &mut inner,
            &mut BTreeSet::new(),
        )?;
        let mut body = self.comprehension_level(node, &generators[1..], &inner, depth + 1)?;
        for test in g["ifs"]
            .as_array()
            .ok_or("E_SYNTAX: comprehension conditions")?
            .iter()
            .rev()
        {
            let c = self.expression(test, &inner, depth + 1)?;
            body = choose(self.source_truth(c), body, constant(json!([])));
        }
        let body = local(
            bindings,
            json!({"op":"concat","args":[variable(&acc),body]}),
        );
        let rows = json!({"op":"fold","value":values,"initial":constant(json!([])),"itemName":item,"indexName":index,"accumulatorName":acc,"body":body});
        if generators.len() == node["generators"].as_array().unwrap().len()
            && kind(node) == "DictComp"
        {
            let pair = self.fresh();
            let ordinal = self.fresh();
            let result = self.fresh();
            if self.mutable_source_values{let entries=json!({"op":"map","value":rows,"itemName":pair,"indexName":ordinal,"body":{"op":"record","fields":{"key":at(variable(&pair),json!(0)),"value":at(variable(&pair),json!(1))}}});return Ok(json!({"op":"source.container.dictionary","value":entries}));}
            Ok(
                json!({"op":"fold","value":rows,"initial":constant(json!({})),"itemName":pair,"indexName":ordinal,"accumulatorName":result,"body":{"op":"merge","replace":true,"args":[variable(&result),{"op":"object","entries":{"op":"array","items":[variable(&pair)]}}]}}),
            )
        } else {
            Ok(rows)
        }
    }
    /// Exact unformatted conversion of admitted JSON scalar values. Integer
    /// decimal digits are generated by ordinary native arithmetic and a finite
    /// fold, not delegated to Python or a target-specific string template.
    fn scalar_text(&mut self,value:Value)->Result<Value,String>{let value=self.source_project(value);
        let (binding,v)=self.expression_once(value);let state=self.fresh();let item=self.fresh();let index=self.fresh();
        let negative=numeric_compare("lt",v.clone(),constant(json!(0)));
        let magnitude=choose(negative.clone(),json!({"op":"integer","operator":"sub","args":[constant(json!(0)),v.clone()]}),v.clone());
        let remain=at(variable(&state),json!("remaining"));let text=at(variable(&state),json!("text"));
        let digit=json!({"op":"at","value":constant(json!(["0","1","2","3","4","5","6","7","8","9"])),"key":{"op":"integer","operator":"rem","args":[remain.clone(),constant(json!(10))]}});
        let step=choose(numeric_compare("gt",remain.clone(),constant(json!(0))),json!({"op":"record","fields":{"remaining":{"op":"integer","operator":"div","args":[remain,constant(json!(10))]},"text":{"op":"concat","args":[digit,text]}}}),variable(&state));
        let fold=json!({"op":"fold","value":{"op":"range","start":constant(json!(0)),"end":constant(json!(20))},"initial":{"op":"record","fields":{"remaining":magnitude,"text":constant(json!(""))}},"itemName":item,"indexName":index,"accumulatorName":state,"body":step});
        let number=at(fold,json!("text"));let (digits,d)=self.expression_once(number);
        let decimal=local(vec![digits],choose(raw_equal(d.clone(),constant(json!(""))),constant(json!("0")),choose(negative,json!({"op":"concat","args":[constant(json!("-")),d.clone()]}),d)));
        let inaccessible=json!({"op":"assert","condition":constant(json!(false)),"value":constant(Value::Null),"code":"E_UNSUPPORTED: Python unformatted scalar text requires string, bool, null or exact integer"});
        Ok(local(vec![binding],choose(is_type(v.clone(),"string"),v.clone(),choose(is_type(v.clone(),"boolean"),choose(v.clone(),constant(json!("True")),constant(json!("False"))),choose(is_type(v.clone(),"null"),constant(json!("None")),choose(is_type(v,"integer"),decimal,inaccessible))))))
    }
    /// A finite, nonescaping generator under builtin any/all keeps the
    /// short-circuit predicate semantics. The JSON iterable is already a
    /// materialized value; no arbitrary iterator or host effects are invoked.
    fn generator_quantifier(&mut self,node:&Value,scope:&Scope,want_any:bool,depth:usize)->Result<Value,String>{
        let generators=node["generators"].as_array().filter(|v|v.len()==1).ok_or("E_UNSUPPORTED: finite any/all initially admits one nonescaping generator")?;
        let g=&generators[0];if g["is_async"]!=0{return Err("E_UNSUPPORTED: asynchronous generators have host effects".into());}
        let values=self.expression(&g["iter"],scope,depth+1)?;let mut inner=scope.clone();let item=self.fresh();let ordinal=self.fresh();let acc=self.fresh();
        let bindings=self.bind_target(&g["target"],variable(&item),&mut inner,&mut BTreeSet::new())?;
        let element=self.expression(&node["elt"],&inner,depth+1)?;let mut predicate=self.source_truth(element);
        for test in g["ifs"].as_array().ok_or("E_SYNTAX: generator filters")?.iter().rev(){let condition=self.expression(test,&inner,depth+1)?;predicate=choose(self.source_truth(condition),predicate,variable(&acc));}
        let done=if want_any{variable(&acc)}else{json!({"op":"not","value":variable(&acc)})};
        let body=choose(done,variable(&acc),local(bindings,predicate));
        Ok(json!({"op":"fold","value":values,"initial":constant(json!(!want_any)),"itemName":item,"indexName":ordinal,"accumulatorName":acc,"body":body}))
    }
    fn expression(&mut self, node: &Value, scope: &Scope, depth: usize) -> Result<Value, String> {
        if depth > 256 {
            return Err("E_RESOURCE: native Python expression nesting".into());
        }
        match kind(node) {
            "Name" if python_module_state::marked(node)=>self.module_read(node),
            "Name" => {let id=name(&node["id"])?;if let Some(symbol)=node["_asterionSourceAsyncIdentity"]["symbol"].as_str().filter(|symbol|self.original_repository_link&&node["_asterionSourceAsyncIdentity"]["module"]=="asyncio"&&node["_asterionSourceAsyncIdentity"]["isolatedVirtualLifecycleOnly"]==true&&id==format!("__asterion_source_async_{symbol}")){return self.runtime_async_builtin(symbol,depth+1);}if let Some(value)=scope.get(&id){if let Some(original)=value.get(CALLABLE).and_then(Value::as_str){self.runtime_named_callable(original,depth+1)}else if let Some(closure)=value.get(CLOSURE){self.runtime_local_callable(&closure["definition"],scope,depth+1)}else{ordinary_binding(value)}}else if self.definitions.contains_key(&id){self.runtime_named_callable(&id,depth+1)}else{Err(format!("E_SCOPE: Python global {id} lacks original value authority"))}},
            "Lambda"=>self.runtime_local_callable(node,scope,depth+1),
            "Await"=>{let coroutine=self.expression(&node["value"],scope,depth+1)?;self.runtime_await(coroutine)},
            "Yield"=>{let value=if node["value"].is_null(){constant(Value::Null)}else{self.expression(&node["value"],scope,depth+1)?};Ok(self.source_generator_yield(value))},
            "YieldFrom"=>{let source=self.expression(&node["value"],scope,depth+1)?;self.source_yield_from(source)},
            "Constant" => {
                let v = required(node, "value")?;
                if v.is_array() || v.is_object() {
                    return Err(
                        "E_UNSUPPORTED: Python constant has no faithful JSON value representation"
                            .into(),
                    );
                }
                Ok(constant(v.clone()))
            }
            "JoinedStr"=>{
                let mut parts=Vec::new();for part in node["values"].as_array().ok_or("E_SYNTAX: formatted string components")?{
                    if kind(part)=="Constant"&&part["value"].is_string(){parts.push(constant(part["value"].clone()));}
                    else if kind(part)=="FormattedValue"&&part["conversion"].as_i64()==Some(-1)&&part["format_spec"].is_null(){let value=self.expression(&part["value"],scope,depth+1)?;parts.push(self.scalar_text(value)?);}
                    else{return Err("E_UNSUPPORTED: custom Python formatting or repr conversion remains unqualified".into());}
                }
                Ok(if parts.is_empty(){constant(json!(""))}else{json!({"op":"concat","args":parts})})
            }
            "List" | "Tuple" => {let elements=node["elts"].as_array().ok_or("E_SYNTAX: sequence literal")?;let value=if elements.iter().any(|e|kind(e)=="Starred"){let mut parts=vec![];for element in elements{if kind(element)=="Starred"{let value=self.expression(&element["value"],scope,depth+1)?;parts.push(self.finite_iterable(value,false));}else{parts.push(json!({"op":"array","items":[self.expression(element,scope,depth+1)?]}));}}json!({"op":"concat","args":parts})}else{json!({"op":"array","items":elements.iter().map(|v|self.expression(v,scope,depth+1)).collect::<Result<Vec<_>,_>>()?})};Ok(if kind(node)=="List"{self.source_new(value)}else{value})},
            "Set"=>{if !self.mutable_source_values{return Err("E_SCOPE: source set requires the execution-local typed container representation".into());}let elements=node["elts"].as_array().ok_or("E_SYNTAX: source set literal")?;let mut parts=vec![];for element in elements{if kind(element)=="Starred"{let v=self.expression(&element["value"],scope,depth+1)?;parts.push(self.finite_iterable(v,true));}else{parts.push(json!({"op":"array","items":[self.expression(element,scope,depth+1)?]}));}}Ok(self.source_set(if parts.is_empty(){constant(json!([]))}else{json!({"op":"concat","args":parts})}))}
            "Dict" => {
                if self.mutable_source_values{return self.source_dictionary(node,scope,depth+1);}
                let keys = node["keys"].as_array().ok_or("E_SYNTAX: dictionary keys")?;
                let values = node["values"]
                    .as_array()
                    .filter(|a| a.len() == keys.len())
                    .ok_or("E_SYNTAX: dictionary values")?;
                let mut parts = Vec::new();
                let mut fields = serde_json::Map::new();
                for (k, v) in keys.iter().zip(values) {
                    let v = self.expression(v, scope, depth + 1)?;
                    if k.is_null() {
                        if !fields.is_empty() {
                            parts.push(json!({"op":"record","fields":std::mem::take(&mut fields)}));
                        }
                        parts.push(v);
                    } else if kind(k) == "Constant" && k["value"].is_string() {
                        let key = k["value"].as_str().unwrap();
                        if fields.contains_key(key) {
                            parts.push(json!({"op":"record","fields":std::mem::take(&mut fields)}));
                        }
                        fields.insert(key.into(), v);
                    } else {
                        if !fields.is_empty() {
                            parts.push(json!({"op":"record","fields":std::mem::take(&mut fields)}));
                        }
                        let k = self.expression(k, scope, depth + 1)?;
                        parts.push(json!({"op":"object","entries":{"op":"array","items":[{"op":"array","items":[k,v]}]}}));
                    }
                }
                if !fields.is_empty() || parts.is_empty() {
                    parts.push(json!({"op":"record","fields":fields}));
                }
                if parts.len() == 1 {
                    Ok(parts.remove(0))
                } else {
                    Ok(json!({"op":"merge","replace":true,"args":parts}))
                }
            }
            "IfExp" => {
                let c = self.expression(&node["test"], scope, depth + 1)?;
                Ok(choose(
                    self.source_truth(c),
                    self.expression(&node["body"], scope, depth + 1)?,
                    self.expression(&node["orelse"], scope, depth + 1)?,
                ))
            }
            "BoolOp" => {
                let values = node["values"]
                    .as_array()
                    .filter(|v| !v.is_empty())
                    .ok_or("E_SYNTAX: boolean operands")?;
                let mut body = self.expression(values.last().unwrap(), scope, depth + 1)?;
                let and = match kind(&node["op"]) {
                    "And" => true,
                    "Or" => false,
                    _ => return Err("E_SYNTAX: boolean operator".into()),
                };
                for v in values[..values.len() - 1].iter().rev() {
                    let value = self.expression(v, scope, depth + 1)?;
                    let (binding, value) = self.expression_once(value);
                    body = local(
                        vec![binding],
                        if and {
                            choose(self.source_truth(value.clone()), body, value)
                        } else {
                            choose(self.source_truth(value.clone()), value, body)
                        },
                    );
                }
                Ok(body)
            }
            "UnaryOp" => {
                let v = self.expression(&node["operand"], scope, depth + 1)?;
                let op=kind(&node["op"]);
                if matches!(op,"UAdd"|"USub"|"Invert")&&(self.precise_source_values||op=="Invert"){return Ok(source_value(&format!("unary.{op}"),vec![v]));}
                match op {
                    "Not" => Ok(json!({"op":"not","value":self.source_truth(v)})),
                    "USub" => Ok(
                        json!({"op":"integer","operator":"sub","args":[constant(json!(0)),boolean_number(v)]}),
                    ),
                    "UAdd" => {
                        let (binding, value) = self.expression_once(boolean_number(v));
                        Ok(local(
                            vec![binding],
                            json!({"op":"assert","condition":is_type(value.clone(),"number"),"value":value,"code":"E_TYPE: unary plus requires a numeric value"}),
                        ))
                    }
                    _ => Err("E_UNSUPPORTED: unary arithmetic".into()),
                }
            }
            "BinOp" => {
                let a = self.expression(&node["left"], scope, depth + 1)?;
                let b = self.expression(&node["right"], scope, depth + 1)?;
                self.binary(kind(&node["op"]), a, b)
            }
            "AsterionOriginalSingletonPattern"|"AsterionOriginalSequencePattern"|"AsterionOriginalMappingPattern"=>self.original_pattern_expression(node,scope,depth+1),
            "Compare" => self.comparison(node, scope, depth + 1),
            "Subscript" => {
                if kind(&node["slice"]) == "Slice" {
                    let mut values=vec![self.expression(&node["value"],scope,depth+1)?];
                    for field in ["lower","upper","step"]{let v=&node["slice"][field];values.push(if v.is_null(){constant(Value::Null)}else{self.expression(v,scope,depth+1)?});}
                    return Ok(if self.mutable_source_values{let receiver=values.remove(0);self.source_slice(receiver,values)}else{source_value("slice",values)});
                }
                let v = self.expression(&node["value"], scope, depth + 1)?;
                let key = self.expression(&node["slice"], scope, depth + 1)?;
                if self.mutable_source_values{return Ok(self.source_index(v,key));}
                if self.precise_source_values{return Ok(source_value("index",vec![v,key]));}
                let (a, av) = self.expression_once(v);
                let (b, bv) = self.expression_once(key);
                let sequence = choose(
                    is_type(av.clone(), "string"),
                    json!({"op":"text.chars","value":av.clone()}),
                    av.clone(),
                );
                let key = choose(
                    is_type(av.clone(), "object"),
                    bv.clone(),
                    boolean_number(bv),
                );
                let (bound, key) = self.expression_once(key);
                let adjusted = choose(
                    json!({"op":"and","items":[json!({"op":"not","value":is_type(av.clone(),"object")}),is_type(key.clone(),"integer"),numeric_compare("lt",key.clone(),constant(json!(0)))]}),
                    json!({"op":"integer","operator":"add","args":[json!({"op":"length","value":av}),key.clone()]}),
                    key,
                );
                Ok(local(
                    vec![a, b, bound],
                    json!({"op":"at","value":sequence,"key":adjusted}),
                ))
            }
            "ListComp"|"DictComp"|"GeneratorExp" if python_async_comprehensions::required(node)||kind(node)=="GeneratorExp"=>self.runtime_async_comprehension(node,scope,depth+1),
            "SetComp"=>{if !self.mutable_source_values{return Err("E_SCOPE: source set comprehension requires the execution-local typed container representation".into());}let value=self.comprehension(node,scope,depth+1)?;Ok(self.source_set(value))},
            "ListComp" | "DictComp" => {let value=self.comprehension(node,scope,depth+1)?;Ok(if kind(node)=="ListComp"{self.source_new(value)}else{value})},
            "Attribute" if matches!(node["attr"].as_str(),Some("args"|"__class__"|"value"))=>{
                let value=self.expression(&node["value"],scope,depth+1)?;let (binding,v)=self.expression_once(value);
                let projected=choose(is_type(v.clone(),"object"),compare("in",constant(json!(EXCEPTION_VALUE)),json!({"op":"keys","value":v.clone()})),constant(json!(false)));
                let descriptor=at(v,json!(EXCEPTION_VALUE));
                let out=if node["attr"]=="args"{at(descriptor,json!("arguments"))}else if node["attr"]=="value"{python_sync_generators::iteration_value(descriptor)}else{json!({"op":"source.exception-type","value":descriptor})};
                Ok(local(vec![binding],json!({"op":"assert","condition":projected,"value":out,"code":"E_SCOPE: source exception attribute requires projected exception identity"})))
            },
            "Call" => self.call(node, scope, depth + 1),
            other => Err(format!(
                "E_UNSUPPORTED: Python expression {other}; no silent approximation"
            )),
        }
    }
    fn comparison(&mut self, node: &Value, scope: &Scope, depth: usize) -> Result<Value, String> {
        let ops = node["ops"]
            .as_array()
            .ok_or("E_SYNTAX: comparison operators")?;
        let rights = node["comparators"]
            .as_array()
            .filter(|v| v.len() == ops.len() && !v.is_empty())
            .ok_or("E_SYNTAX: comparison operands")?;
        if ops.len()==1&&matches!(kind(&ops[0]),"Is"|"IsNot"|"Eq"|"NotEq")&&kind(&rights[0])=="Name"{
            let class=name(&rights[0]["id"])?;
            if (python_protected::exception_class_name(&class)||rights[0].get("_asterionSourceExceptionIdentity").is_some())&&!scope.contains_key(&class)&&!self.definitions.contains_key(&class){
                let value=self.expression(&node["left"],scope,depth+1)?;
                let(binding,v)=self.expression_once(value);
                let target=constant(json!({"$python-source-exception-type":class}));
                let same=raw_equal(v,target);
                return Ok(local(vec![binding],if matches!(kind(&ops[0]),"IsNot"|"NotEq"){json!({"op":"not","value":same})}else{same}));
            }
        }
        if ops.len()==1&&matches!(kind(&ops[0]),"Is"|"IsNot")&&kind(&node["left"])=="Call"&&kind(&node["left"]["func"])=="Name"&&node["left"]["func"]["id"]=="type"&&
            !scope.contains_key("type")&&!self.definitions.contains_key("type")&&kind(&rights[0])=="Name"{
            let class=name(&rights[0]["id"])?;let args=node["left"]["args"].as_array().filter(|v|v.len()==1).ok_or("E_UNSUPPORTED: exact builtin type identity arity")?;
            if !scope.contains_key(&class)&&!self.definitions.contains_key(&class)&&node["left"]["keywords"].as_array().is_some_and(Vec::is_empty){
                let typ=match class.as_str(){"int"=>"integer","bool"=>"boolean","str"=>"string","dict"=>if self.mutable_source_values{"dict"}else{"object"},"list" if self.mutable_source_values=>"list","tuple" if self.mutable_source_values=>"tuple",_=>return Err("E_UNSUPPORTED: Python type identity outside represented JSON classes".into())};
                let value=self.expression(&args[0],scope,depth+1)?;let same=self.source_type_is(value,typ);return Ok(if kind(&ops[0])=="IsNot"{json!({"op":"not","value":same})}else{same});
            }
        }
        if ops.len() == 1 && (ellipsis(&node["left"]) || ellipsis(&rights[0])) {
            let other = if ellipsis(&node["left"]) {
                &rights[0]
            } else {
                &node["left"]
            };
            let absent = if ellipsis(other) {
                constant(json!(true))
            } else if kind(other) == "Name" {
                if let Some(pair) = scope
                    .get(&name(&other["id"])?)
                    .and_then(|v| v.get(OPTIONAL))
                {
                    json!({"op":"not","value":at(pair.clone(),json!(0))})
                } else {
                    let value = self.expression(other, scope, depth + 1)?;
                    let (binding, _) = self.expression_once(value);
                    local(vec![binding], constant(json!(false)))
                }
            } else {
                let value = self.expression(other, scope, depth + 1)?;
                let (binding, _) = self.expression_once(value);
                local(vec![binding], constant(json!(false)))
            };
            return match kind(&ops[0]) {
                "Is" | "Eq" => Ok(absent),
                "IsNot" | "NotEq" => Ok(json!({"op":"not","value":absent})),
                _ => Err("E_UNSUPPORTED: ordered comparison with Python Ellipsis".into()),
            };
        }
        let left = self.expression(&node["left"], scope, depth + 1)?;
        let (first, mut last) = self.expression_once(left);
        let mut bindings = vec![first];
        let mut tests = Vec::new();
        // Pure operands have no effects. Their failures are still lazy between
        // chained comparisons, so later operands live inside a guarded let.
        for (op, node) in ops.iter().zip(rights) {
            // Only a nonescaping literal set used as the sole containment
            // operand can be represented as a native value-membership fold.
            // Set iteration, ordering, identity and mutable set values are
            // deliberately not approximated by a JSON array.
            let literal_set=kind(node)=="Set"&&!self.mutable_source_values;
            let right=if literal_set{
                if ops.len()!=1||!matches!(kind(op),"In"|"NotIn"){return Err("E_UNSUPPORTED: Python set has no escaping JSON value representation".into());}
                let elements=node["elts"].as_array().ok_or("E_SYNTAX: literal set elements")?;
                if !elements.iter().all(|v|kind(v)=="Constant"&&v["value"].is_string()){return Err("E_UNSUPPORTED: only finite literal string membership sets are qualified".into());}
                json!({"op":"array","items":elements.iter().map(|v|constant(v["value"].clone())).collect::<Vec<_>>()})
            }else{self.expression(node, scope, depth + 1)?};
            let (binding, r) = self.expression_once(right);
            let operator=kind(op);
            let precise=self.precise_source_values&&!literal_set&&matches!(operator,"Eq"|"NotEq"|"Lt"|"LtE"|"Gt"|"GtE"|"In"|"NotIn");
            let test=if self.mutable_source_values{if matches!(operator,"Is"|"IsNot"){let same=self.source_same(last.clone(),r.clone());if operator=="IsNot"{json!({"op":"not","value":same})}else{same}}else{self.source_compare(last.clone(),operator,r.clone())}}else if precise{source_value(&format!("compare.{operator}"),vec![last.clone(),r.clone()])}else{match operator{
            "Eq"=>self.equal(last.clone(),r.clone()),"NotEq"=>json!({"op":"not","value":self.equal(last.clone(),r.clone())}),
            "Lt"|"LtE"|"Gt"|"GtE"=>numeric_compare(match kind(op){"Lt"=>"lt","LtE"=>"le","Gt"=>"gt",_=>"ge"},boolean_number(last.clone()),boolean_number(r.clone())),
            "In"|"NotIn"=>{
                let found=if literal_set{
                    let scalar=json!({"op":"or","items":[is_type(last.clone(),"null"),is_type(last.clone(),"boolean"),is_type(last.clone(),"number"),is_type(last.clone(),"string")]});
                    json!({"op":"assert","condition":scalar,"value":compare("in",last.clone(),r.clone()),"code":"E_TYPE: Python set membership requires a represented hashable scalar"})
                }else{let item=self.fresh();let ordinal=self.fresh();let acc=self.fresh();let sequence=choose(is_type(r.clone(),"object"),json!({"op":"keys","value":r.clone()}),r.clone());json!({"op":"fold","value":sequence,"initial":constant(json!(false)),"itemName":item,"indexName":ordinal,"accumulatorName":acc,"body":{"op":"or","items":[variable(&acc),self.equal(last.clone(),variable(&item))]}})};
                if kind(op)=="NotIn"{json!({"op":"not","value":found})}else{found}
            },
            "Is"|"IsNot" if (kind(node)=="Constant"&&node["value"].is_null()) || (ops.len()==1&&kind(&node["left"])=="Constant"&&node["left"]["value"].is_null())=>{let same=compare("eq",last.clone(),r.clone());if kind(op)=="IsNot"{json!({"op":"not","value":same})}else{same}},
            _=>return Err("E_UNSUPPORTED: identity/string ordering/containment outside the JSON value profile".into()),
        }};
            tests.push((binding, test));
            last = r;
        }
        let mut body = constant(json!(true));
        for (binding, test) in tests.into_iter().rev() {
            body = local(vec![binding], choose(test, body, constant(json!(false))));
        }
        Ok(local(std::mem::take(&mut bindings), body))
    }
    fn call(&mut self, node: &Value, scope: &Scope, depth: usize) -> Result<Value, String> {
        let args = node["args"].as_array().ok_or("E_SYNTAX: call arguments")?;
        let keywords = node["keywords"]
            .as_array()
            .ok_or("E_SYNTAX: call keywords")?;
        if kind(&node["func"])=="Lambda"{let callable=self.runtime_local_callable(&node["func"],scope,depth+1)?;return self.runtime_call(callable,args,keywords,scope,depth+1);}
        if kind(&node["func"])=="Attribute"{
            if let Some(method)=node["func"]["attr"].as_str(){if let Some(value)=self.runtime_generator_method(node,method,args,keywords,scope,depth+1)?{return Ok(value);}if let Some(value)=self.runtime_task_method(node,method,args,keywords,scope,depth+1)?{return Ok(value);}if let Some(value)=self.source_mutable_method(node,method,args,keywords,scope,depth+1)?{return Ok(value);}}
            if let Some(method)=node["func"]["attr"].as_str().filter(|name|value_method_name(name)&&(*name!="get"||self.precise_source_values)){
                return self.value_method(method,node,args,keywords,scope,depth+1);
            }
        }
        // Pure JSON dictionaries carry the exact get(key[, default]) method
        // semantics without loading a host object or invoking user code.
        // Evaluate receiver first, then key and default eagerly, and leave
        // the absent-key branch distinct from a present JSON null value.
        if kind(&node["func"])=="Attribute"&&node["func"]["attr"]=="get"{
            if !keywords.is_empty()||!(1..=2).contains(&args.len())||args.iter().any(|a|kind(a)=="Starred"){return Err("E_UNSUPPORTED: exact builtin dictionary get signature".into());}
            let receiver=self.expression(&node["func"]["value"],scope,depth+1)?;
            let (recv,object)=self.expression_once(receiver);
            let key=self.expression(&args[0],scope,depth+1)?;
            let (key_bind,key)=self.expression_once(key);
            let default=if args.len()==2{self.expression(&args[1],scope,depth+1)?}else{constant(Value::Null)};
            let (default_bind,fallback)=self.expression_once(default);
            let found=compare("in",key.clone(),json!({"op":"keys","value":object.clone()}));
            let lookup=choose(found,json!({"op":"at","value":object.clone(),"key":key.clone()}),fallback);
            let checked=json!({"op":"assert","condition":is_type(key,"string"),"value":lookup,"code":"E_TYPE: JSON dictionary key must be a string"});
            let body=json!({"op":"assert","condition":is_type(object,"object"),"value":local(vec![key_bind,default_bind],checked),"code":"E_TYPE: builtin dictionary get requires a represented object"});
            return Ok(local(vec![recv],body));
        }
        if kind(&node["func"]) != "Name" {
            let callable=self.expression(&node["func"],scope,depth+1)?;return self.runtime_call(callable,args,keywords,scope,depth+1);
        }
        let id = name(&node["func"]["id"])?;
        if python_module_state::marked(&node["func"]){let callable=self.module_read(&node["func"])?;return self.runtime_call(callable,args,keywords,scope,depth+1);}
        if node["func"].get("_asterionSourceAsyncIdentity").is_some(){let callable=self.expression(&node["func"],scope,depth+1)?;return self.runtime_call(callable,args,keywords,scope,depth+1);}
        if scope.contains_key(&id){let callable=self.expression(&node["func"],scope,depth+1)?;return self.runtime_call(callable,args,keywords,scope,depth+1);}
        if let Some(intrinsic) = self.intrinsics.get(&id).cloned() {
            return self.intrinsic(&intrinsic, args, keywords, scope, depth + 1);
        }
        if self.definitions.contains_key(&id) {
            if kind(&self.definitions[&id])=="AsyncFunctionDef"||python_runtime_closures::sync_generator(&self.definitions[&id])||self.module_initialization||python_runtime_closures::memoized_definition(&self.definitions[&id]){let callable=self.runtime_named_callable(&id,depth+1)?;return self.runtime_call(callable,args,keywords,scope,depth+1);}
            let signature = Signature::read(&self.definitions[&id])?;
            let (bindings,values) = self.signature_call(&signature,&id,args,keywords,scope,depth+1)?;
            return Ok(local(bindings,self.call_bound_function(&id,&signature,values)?));
        }
        // Original resource lowering has already bound the exact source
        // builtin/module or lexical handle and passed an explicit isolated
        // data carrier. The spelling is admitted only in that synthetic
        // compilation context, never as an ordinary unresolved Python name.
        if self.virtual_source_overlay {
            if let Some(operation)=id.strip_prefix("__asterion_owned_virtual_source_") {
                if operation=="world_ref"{
                    if args.len()!=1||!keywords.is_empty()||kind(&args[0])!="Name"{return Err("E_SCOPE: exact shared source world reference binding".into());}
                    let n=name(&args[0]["id"])?;return scope.get(&n).and_then(|v|v.get(CELL)).cloned().ok_or("E_SCOPE: original shared world address missing".into());
                }
                if let Some(operator)=operation.strip_prefix("value_"){
                    let admitted=matches!(operator,"sequence"|"zip"|"sorted_keyed"|"shared_resource_get"|"shared_resource_put"|"shared_collection_read"|"shared_collection_project"|"shared_collection_alias"|"shared_maybe_alias"|"shared_augmented"|"shared_field_alias"|"shared_field_maybe_alias"|"shared_index_alias"|"shared_collection_replace"|"shared_field_replace"|"shared_collection_apply"|"shared_state"|"shared_return"|"shared_failure");
                    if !admitted||!keywords.is_empty()||args.iter().any(|a|kind(a)=="Starred"){return Err("E_TYPE: exact original state-threaded source value operation".into());}
                    let values=args.iter().map(|a|self.expression(a,scope,depth+1)).collect::<Result<Vec<_>,_>>()?;
                    return Ok(source_value(operator,values));
                }
                if matches!(operation,"exception_type"|"exception_text"){
                    if args.len()!=1||!keywords.is_empty(){return Err("E_TYPE: source exception projection arity".into());}
                    let exception=self.expression(&args[0],scope,depth+1)?;
                    return Ok(json!({"op":if operation=="exception_type"{"source.exception-type"}else{"source.exception-text"},"value":at(exception,json!(EXCEPTION_VALUE))}));
                }
                if !keywords.is_empty()||args.iter().any(|a|kind(a)=="Starred"){return Err("E_TYPE: exact virtual source resource operand binding".into());}
                let arity=match operation{
                    "path"|"os_path_join"=>None,
                    "os_path_dirname"|"os_path_basename"|"path_parent"|"path_name"|"path_suffix"|"path_stem"|"json_loads"=>Some(1),
                    "json_dumps"=>Some(2),
                    "seal"=>Some(1),
                    "close"|"closed"|"flush"|"tell"|"file_name"|"file_mode"|"readable"|"writable"|"seekable"|"exists"|"is_file"|"is_dir"|"json_load"=>Some(2),
                    "read"|"readline"|"readlines"|"write"|"writelines"|"read_text"|"unlink"|"rename"|"replace"=>Some(3),
                    "seek"|"json_dump"|"write_text"|"mkdir"=>Some(4),
                    "open"=>Some(5),
                    _=>return Err("E_SCOPE: unknown isolated source resource operation".into()),
                };
                if arity.is_some_and(|n|args.len()!=n){return Err("E_TYPE: isolated source resource operand count".into());}
                let values=args.iter().map(|a|self.expression(a,scope,depth+1)).collect::<Result<Vec<_>,_>>()?;
                return Ok(json!({"op":"source.resource","operator":operation,"args":values}));
            }
        }
        if matches!(id.as_str(),"iter"|"next"){
            if !keywords.is_empty()||args.is_empty()||args.len()>if id=="next"{2}else{1}{return Err("E_TYPE: source synchronous iterator builtin arity".into());}
            let iterator=self.expression(&args[0],scope,depth+1)?;if id=="iter"{return Ok(self.source_sync_iterator(iterator));}
            let default=args.get(1).map(|v|self.expression(v,scope,depth+1)).transpose()?;
            return Ok(self.source_sync_next_default(iterator,default));
        }
        if matches!(id.as_str(),"aiter"|"anext"){
            if !keywords.is_empty()||args.is_empty()||args.len()>if id=="anext"{2}else{1}{return Err("E_TYPE: source asynchronous iterator builtin arity".into());}
            let iterator=self.expression(&args[0],scope,depth+1)?;if id=="aiter"{return Ok(self.source_async_iterator(iterator));}
            let default=args.get(1).map(|v|self.expression(v,scope,depth+1)).transpose()?;
            return Ok(self.source_generator_request(iterator,constant(Value::Null),"next",default));
        }
        if matches!(id.as_str(),"int"|"float"|"sorted"|"min"|"max"|"map"|"filter"){
            return self.value_builtin(&id,args,keywords,scope,depth+1);
        }
        if !keywords.is_empty() || args.iter().any(|a| kind(a) == "Starred") {
            return Err("E_UNSUPPORTED: builtin keyword or expanded arguments".into());
        }
        if id=="isinstance"&&args.len()==2{
            let target=&args[1];let classes=if kind(target)=="Tuple"{target["elts"].as_array().ok_or("E_TYPE: isinstance type tuple")?.clone()}else{vec![target.clone()]};
            if classes.is_empty(){let value=self.expression(&args[0],scope,depth+1)?;let(b,_)=self.expression_once(value);return Ok(local(vec![b],constant(json!(false))));}
            let value=self.expression(&args[0],scope,depth+1)?;let(binding,value)=self.expression_once(value);
            let mut types=vec![];
            for class in &classes{
                if kind(class)!="Name"{return Err("E_SCOPE: isinstance requires exact unshadowed represented builtin types".into());}
                let declared_exception=class.get("_asterionSourceExceptionIdentity").is_some();
                let class=name(&class["id"])?;
                if scope.contains_key(&class)||self.definitions.contains_key(&class){return Err("E_SCOPE: source custom isinstance class identity remains unresolved".into());}
                match class.as_str(){
                    "int"=>{types.push(is_type(value.clone(),"integer"));types.push(is_type(value.clone(),"boolean"));},
                    "bool"=>types.push(is_type(value.clone(),"boolean")),
                    "str"=>types.push(is_type(value.clone(),"string")),
                    "list"=>types.push(self.source_type_is(value.clone(),if self.mutable_source_values{"list"}else{"array"})),
                    "dict"=>types.push(self.source_type_is(value.clone(),if self.mutable_source_values{"dict"}else{"object"})),
                    "tuple" if self.mutable_source_values=>types.push(self.source_type_is(value.clone(),"tuple")),
                    "set" if self.mutable_source_values=>types.push(self.source_type_is(value.clone(),"set")),
                    "float"=>types.push(json!({"op":"and","items":[is_type(value.clone(),"number"),{"op":"not","value":is_type(value.clone(),"integer")}]})),
                    // Tuple identity is projected into arrays; do not make
                    // a false distinction from the original list class.
                    "object"=>types.push(constant(json!(true))),
                    _ if python_protected::exception_class_name(&class)||declared_exception=>{
                        let projected=choose(is_type(value.clone(),"object"),compare("in",constant(json!(EXCEPTION_VALUE)),json!({"op":"keys","value":value.clone()})),constant(json!(false)));
                        types.push(choose(projected,json!({"op":"source.exception-matches","value":at(value.clone(),json!(EXCEPTION_VALUE)),"classes":constant(json!([class]))}),constant(json!(false))));
                    },
                    _=>return Err("E_SCOPE: isinstance source type identity is outside represented value classes".into()),
                }
            }
            return Ok(local(vec![binding],json!({"op":"or","items":types})));
        }
        if matches!(id.as_str(),"any"|"all"|"list"|"tuple"|"sum")&&args.len()>=1&&args.len()<=if id=="sum"{2}else{1}{
            // The same incremental source iterator contract drives native
            // generator consumers and ordinary collection consumers.
            let eager=matches!(id.as_str(),"list"|"tuple");if eager{self.eager_iterators+=1;}let source=self.expression(&args[0],scope,depth+1);if eager{self.eager_iterators-=1;}let source=source?;let start=args.get(1).map(|v|self.expression(v,scope,depth+1)).transpose()?;
            return self.source_sync_reduce(source,&id,start);
        }
        let eager=matches!(id.as_str(),"list"|"tuple")&&args.len()==1;
        if eager{self.eager_iterators+=1;}
        let values = args.iter().map(|v| self.expression(v, scope, depth + 1)).collect::<Result<Vec<_>, _>>();
        if eager{self.eager_iterators-=1;}
        let mut values=values?;
        match (id.as_str(), values.len()) {
            ("len", 1) if self.mutable_source_values=>Ok(self.source_length(values.remove(0))),
            ("set",0) if self.mutable_source_values=>Ok(self.source_set(constant(json!([])))),
            ("set",1) if self.mutable_source_values=>Ok(self.source_set(values.remove(0))),
            ("len", 1) => if self.precise_source_values{Ok(source_value("length",values))}else{Ok(json!({"op":"length","value":values.remove(0)}))},
            ("list",0) if self.mutable_source_values=>Ok(self.source_new(constant(json!([])))),
            ("list" | "tuple", 0) => Ok(constant(json!([]))),
            ("dict",0) if self.mutable_source_values=>Ok(self.source_empty_dict()),
            ("dict",0)=>Ok(constant(json!({}))),
            ("dict",1) if self.mutable_source_values=>Ok(self.source_dict(values.remove(0))),
            ("dict",1) if self.precise_source_values=>Ok(source_value("dict",values)),
            ("dict",1)=>{
                let value=values.remove(0);let(binding,v)=self.expression_once(value);
                let item=self.fresh();let i=self.fresh();let acc=self.fresh();
                let pair=variable(&item);
                let entry=json!({"op":"assert","condition":compare("eq",json!({"op":"length","value":pair}),constant(json!(2))),"value":{"op":"object","entries":{"op":"array","items":[pair]}},"code":"E_TYPE: exact Python dictionary pair arity"});
                let converted=json!({"op":"fold","value":v.clone(),"initial":constant(json!({})),"itemName":item,"indexName":i,"accumulatorName":acc,"body":{"op":"merge","replace":true,"args":[variable(&acc),entry]}});
                let out=choose(is_type(v.clone(),"object"),v,converted);
                Ok(local(vec![binding],out))
            },
            ("enumerate",1|2)=>{
                let start=if values.len()==2{values.pop().unwrap()}else{constant(json!(0))};
                let sequence=self.finite_iterable(values.remove(0),false);
                let (s,seq)=self.expression_once(sequence);let (n,start)=self.expression_once(start);
                let item=self.fresh();let i=self.fresh();let acc=self.fresh();
                let ordinal=json!({"op":"integer","operator":"add","args":[boolean_number(start),variable(&i)]});
                Ok(local(vec![s,n],json!({"op":"fold","value":seq,"initial":constant(json!([])),"itemName":item,"indexName":i,"accumulatorName":acc,"body":{"op":"concat","args":[variable(&acc),{"op":"array","items":[{"op":"array","items":[ordinal,variable(&item)]}]}]}})))
            },
            ("zip",n)=>{
                if n==0{return Ok(constant(json!([])));}
                let mut bindings=vec![];let mut sequences=vec![];
                for value in values{let seq=self.finite_iterable(value,false);let(b,v)=self.expression_once(seq);bindings.push(b);sequences.push(v);}
                let mut shortest=json!({"op":"length","value":sequences[0]});
                for seq in &sequences[1..]{
                    let length=json!({"op":"length","value":seq});
                    shortest=choose(numeric_compare("le",shortest.clone(),length.clone()),shortest,length);
                }
                let i=self.fresh();let ordinal=self.fresh();
                let items=sequences.iter().map(|seq|json!({"op":"at","value":seq,"key":variable(&i)})).collect::<Vec<_>>();
                Ok(local(bindings,json!({"op":"map","value":{"op":"range","start":constant(json!(0)),"end":shortest},"itemName":i,"indexName":ordinal,"body":{"op":"array","items":items}})))
            },
            ("sum",1|2)=>{
                if values.len()==1{values.push(constant(json!(0)));}
                if self.mutable_source_values{let iterable=values.remove(0);values.insert(0,self.source_iterable(iterable,false));}
                Ok(source_value("sum",values))
            },
            ("list"|"tuple",1) if self.mutable_source_values=>{let value=self.source_iterable(values.remove(0),false);Ok(if id=="list"{self.source_new(value)}else{value})},
            ("list" | "tuple",1)if self.precise_source_values=>Ok(source_value("sequence",vec![values.remove(0),constant(json!(false))])),
            ("list" | "tuple", 1) => {
                let value = values.remove(0);
                Ok(choose(
                    is_type(value.clone(), "string"),
                    json!({"op":"text.chars","value":value.clone()}),
                    json!({"op":"assert","condition":is_type(value.clone(),"array"),"value":value,"code":"E_TYPE: collection conversion requires an array or string"}),
                ))
            }
            ("bool", 1) => Ok(self.source_truth(values.remove(0))),
            ("str", 1) => {
                let (binding,v)=self.expression_once(values.remove(0));
                let ordinary=if self.precise_source_values||self.mutable_source_values{source_value("str",vec![self.source_project(v.clone())])}else{self.scalar_text(v.clone())?};
                let special=choose(is_type(v.clone(),"object"),compare("in",constant(json!(EXCEPTION_VALUE)),json!({"op":"keys","value":v.clone()})),constant(json!(false)));
                Ok(local(vec![binding],choose(special,json!({"op":"source.exception-text","value":at(v,json!(EXCEPTION_VALUE))}),ordinary)))
            },
            ("type",1) if self.virtual_source_overlay=>{
                let (binding,v)=self.expression_once(values.remove(0));
                let projected=choose(is_type(v.clone(),"object"),compare("in",constant(json!(EXCEPTION_VALUE)),json!({"op":"keys","value":v.clone()})),constant(json!(false)));
                Ok(local(vec![binding],json!({"op":"assert","condition":projected,"value":{"op":"source.exception-type","value":at(v,json!(EXCEPTION_VALUE))},"code":"E_SCOPE: exact source type value currently requires a projected exception"})))
            },
            ("range",n)if n==3||self.precise_source_values&&matches!(n,1|2)=>{
                if values.len()==1{values.insert(0,constant(json!(0)));}
                if values.len()==2{values.push(constant(json!(1)));}
                Ok(source_value("range",values))
            },
            ("range", 1 | 2) => {
                let end = values.pop().unwrap();
                let start = values.pop().unwrap_or_else(|| constant(json!(0)));
                Ok(choose(
                    numeric_compare("ge", start.clone(), end.clone()),
                    constant(json!([])),
                    json!({"op":"range","start":start,"end":end}),
                ))
            }
            _ => Err(format!(
                "E_DEPENDENCY: no admitted semantics for Python callable {id}"
            )),
        }
    }
    fn intrinsic(
        &mut self,
        id: &str,
        args: &[Value],
        keywords: &[Value],
        scope: &Scope,
        depth: usize,
    ) -> Result<Value, String> {
        if !keywords.is_empty() {
            return Err("E_UNSUPPORTED: exact compiler helper call convention".into());
        }
        let arity = match id {
            "fold" | "get" | "match" | "integer" | "require" => 3,
            "at" | "range" | "add" | "kind" => 2,
            "keys" | "concat" | "object" => 1,
            _ => 0,
        };
        if args.len() != arity {
            return Err("E_TYPE: exact compiler runtime arity".into());
        }
        if id == "fold" {
            let signature = Signature::read(&args[2])?;
            if kind(&args[2]) != "Lambda"
                || signature.parameters().len() != 3
                || !signature.defaults.is_empty()
            {
                return Err(
                    "E_UNSUPPORTED: compiler fold needs its explicit three-binding lambda".into(),
                );
            }
            let value = self.expression(&args[0], scope, depth + 1)?;
            let initial = self.expression(&args[1], scope, depth + 1)?;
            let names = signature.parameters();
            let aliases = [self.fresh(), self.fresh(), self.fresh()];
            let mut inner = scope.clone();
            for (n, a) in names.iter().zip(&aliases) {
                inner.insert(n.clone(), variable(a));
            }
            return Ok(
                json!({"op":"fold","value":value,"initial":initial,"itemName":aliases[0],"indexName":aliases[1],"accumulatorName":aliases[2],"body":self.expression(&args[2]["body"],&inner,depth+1)?}),
            );
        }
        if id == "get" {
            let value = self.expression(&args[0], scope, depth + 1)?;
            let path = self.expression(&args[1], scope, depth + 1)?;
            let mut result = json!({"op":"get","value":value,"path":path});
            if kind(&args[2]) == "Lambda" {
                let signature = Signature::read(&args[2])?;
                if !signature.parameters().is_empty() {
                    return Err("E_TYPE: lazy compiler fallback arity".into());
                }
                result["default"] = self.expression(&args[2]["body"], scope, depth + 1)?;
            } else if !(kind(&args[2]) == "Constant" && args[2]["value"].is_null()) {
                return Err("E_UNSUPPORTED: exact lazy compiler fallback".into());
            }
            return Ok(result);
        }
        if id == "require" {
            if kind(&args[1]) != "Lambda" || !Signature::read(&args[1])?.parameters().is_empty() {
                return Err("E_UNSUPPORTED: exact lazy compiler assertion".into());
            }
            if kind(&args[2]) != "Constant" || !args[2]["value"].is_string() {
                return Err("E_UNSUPPORTED: literal assertion code".into());
            }
            return Ok(
                json!({"op":"assert","condition":self.expression(&args[0],scope,depth+1)?,"value":self.expression(&args[1]["body"],scope,depth+1)?,"code":args[2]["value"]}),
            );
        }
        if id == "integer" {
            let operator = args[2]["value"]
                .as_str()
                .filter(|_| kind(&args[2]) == "Constant")
                .ok_or("E_UNSUPPORTED: literal compiler integer operation")?;
            if ![
                "add", "sub", "mul", "div", "rem", "and", "or", "xor", "shl", "shr",
            ]
            .contains(&operator)
            {
                return Err("E_UNSUPPORTED: exact integer operation".into());
            }
            return Ok(
                json!({"op":"integer","operator":operator,"args":[self.expression(&args[0],scope,depth+1)?,self.expression(&args[1],scope,depth+1)?]}),
            );
        }
        if id == "match" || id == "kind" {
            let value = self.expression(&args[0], scope, depth + 1)?;
            let type_arg = if id == "match" { 2 } else { 1 };
            if kind(&args[type_arg]) != "Constant" || !args[type_arg]["value"].is_string() {
                return Err(
                    "E_UNSUPPORTED: compiler type pattern must be explicit original text".into(),
                );
            }
            let typ = args[type_arg]["value"].as_str().unwrap();
            if ![
                "any", "null", "object", "array", "string", "boolean", "integer", "number",
            ]
            .contains(&typ)
            {
                return Err("E_UNSUPPORTED: compiler type identity".into());
            }
            if id == "kind" {
                return Ok(is_type(value, typ));
            }
            if kind(&args[1]) != "Constant" || !args[1]["value"].is_string() {
                return Err("E_UNSUPPORTED: compiler pattern binding must be literal".into());
            }
            return Ok(
                json!({"op":"match","value":value,"pattern":{"$var":args[1]["value"],"$type":typ}}),
            );
        }
        let mut values = args
            .iter()
            .map(|v| self.expression(v, scope, depth + 1))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(match id {
            "at" => json!({"op":"at","value":values.remove(0),"key":values.remove(0)}),
            "keys" => json!({"op":"keys","value":values.remove(0)}),
            "object" => json!({"op":"object","entries":values.remove(0)}),
            "range" => json!({"op":"range","start":values.remove(0),"end":values.remove(0)}),
            "add" => json!({"op":"integer","operator":"add","args":values}),
            "concat" => {
                if kind(&args[0]) != "List" {
                    return Err(
                        "E_UNSUPPORTED: compiler concat requires its explicit operand vector"
                            .into(),
                    );
                }
                json!({"op":"concat","args":args[0]["elts"].as_array().unwrap().iter().map(|v|self.expression(v,scope,depth+1)).collect::<Result<Vec<_>,_>>()?})
            }
            _ => return Err("E_UNSUPPORTED: exact compiler intrinsic".into()),
        })
    }
}

fn compiler_intrinsics(
    source: &str,
    definitions: &BTreeMap<String, Value>,
) -> Result<BTreeMap<String, String>, String> {
    let runtime = super::python_backend::RUNTIME;
    let mut result = BTreeMap::new();
    for (id, definition) in definitions {
        if !id.starts_with("_asterion_native_") {
            continue;
        }
        let Some((prefix, suffix)) = id.rsplit_once('_') else {
            continue;
        };
        let prefix = format!("{prefix}_");
        let marker = format!("def @P@{suffix}(");
        let Some(start) = runtime.find(&marker) else {
            continue;
        };
        let end = runtime[start + 4..]
            .find("\ndef ")
            .map(|n| start + 4 + n)
            .unwrap_or(runtime.len());
        let expected = runtime[start..end].trim_end().replace("@P@", &prefix);
        let start = offset(source, &definition["lineno"], &definition["col_offset"])?;
        let end = offset(
            source,
            &definition["end_lineno"],
            &definition["end_col_offset"],
        )?;
        if source.get(start..end) == Some(expected.as_str()) {
            result.insert(id.clone(), suffix.into());
        }
    }
    // A recognized helper with owned dependencies is valid only when those
    // exact runtime dependencies were independently recognized too.
    let candidates = result.clone();
    for (id, _) in &candidates {
        let mut names = BTreeSet::new();
        names_in(&definitions[id], &mut names);
        if names
            .iter()
            .any(|n| n.starts_with("_asterion_native_") && n != id && !candidates.contains_key(n))
        {
            result.remove(id);
        }
    }
    Ok(result)
}

pub(crate) fn import(request: &Value) -> Result<Value, String> {
    let source = required(request, "source")?
        .as_str()
        .ok_or("E_TYPE: exact original Python source")?;
    let entry = nonempty(request, "entry")?;
    let definitions: BTreeMap<String, Value> =
        serde_json::from_value(required(request, "definitions")?.clone())
            .map_err(|e| format!("E_TYPE: original Python AST: {e}"))?;
    let definition = definitions
        .get(&entry)
        .ok_or("E_SOURCE: selected function absent from original syntax")?;
    let signature = Signature::read(definition)?;
    let params = signature.parameters();
    let intrinsics = compiler_intrinsics(source, &definitions)?;
    let module_state=request["sourceModuleBindings"].as_array().is_some_and(|a|!a.is_empty())||request["sourceModuleInitialization"].as_array().is_some_and(|events|events.iter().any(|e|e["kind"]=="statement"));
    let typed_sets=definitions.values().any(python_mutable_values::requires_set_values);
    let mutable_source_values=request["nativeSourceResourceOverlay"]!=true&&(typed_sets||module_state||intrinsics.is_empty()&&definitions.values().any(python_mutable_values::requires_mutable_source));
    let mut compiler = Compiler {
        definitions: &definitions,
        functions: BTreeMap::new(),
        active: BTreeSet::new(),
        used: BTreeSet::new(),
        intrinsics,
        next: 0,
        lifted: 0,
        virtual_source_overlay: request["nativeSourceResourceOverlay"]==true
            && entry.contains("__asterion_owned_")
            && request["sourcePath"]=="<exact-repository-closure>",
        precise_source_values: request["nativeSourceResourceOverlay"]==true||definitions.values().any(|f|node_contains(&f["body"],&["Try","While"])),
        specializations:BTreeMap::new(),
        eager_iterators:0,
        runtime_callables:BTreeMap::new(),runtime_dispatch_used:false,runtime_await_used:false,runtime_sleep_used:false,original_repository_link:request["sourcePath"]=="<exact-repository-closure>",
        mutable_source_values,module_initialization:module_state,module_binding_ids:request["sourceModuleBindings"].as_array().into_iter().flatten().filter_map(|row|row["qualifiedBinding"].as_str().map(str::to_owned)).collect(),
    };
    let scope = compiler.function_scope(&signature, &definition["body"], Scope::new(), true);
    let statements = definition["body"]
        .as_array()
        .filter(|a| !a.is_empty())
        .ok_or("E_SYNTAX: source function body")?;
    let (scope,prelude)=compiler.prepare_runtime_frame(&signature,&definition["body"],scope)?;
    let world=if compiler.virtual_source_overlay{python_protected::shared_world_slots(&definition["body"]).and_then(|(heap,trace)|Some((scope.get(&heap)?.get(CELL)?.clone(),scope.get(&trace)?.get(CELL)?.clone())))}else{None};
    let body=if compiler.module_initialization||python_runtime_closures::general_decorators(definition){
        if !python_runtime_closures::general_decorators(definition)&&(python_runtime_closures::sync_generator(definition)||python_runtime_closures::async_generator(definition)){return Err("E_SCOPE: selected source generator entry requires an original consumer".into());}
        let body=compiler.call_decorated_entry(&entry,&signature)?;if kind(definition)=="AsyncFunctionDef"&&!python_runtime_closures::async_generator(definition){let body=compiler.runtime_await(body)?;compiler.source_run_lifecycle(body)}else{body}
    }else{
        let body=compiler.owned_function_body(statements,scope)?;
        if python_runtime_closures::async_generator(definition)||python_runtime_closures::sync_generator(definition){return Err("E_SCOPE: selected generator entry is lazy; an original consumer is required to observe its behavior".into());}
        if kind(definition)=="AsyncFunctionDef"{if let Some((heap,trace))=world{local(prelude,compiler.source_run_shared_lifecycle(body,heap,trace))}else{compiler.source_run_lifecycle(local(prelude,body))}}else{local(prelude,body)}
    };
    let initializers=compiler.compile_module_initialization(request)?;
    let body=compiler.source_project(local(initializers,body));
    compiler.finish_runtime_dispatch();
    let compiled = program(body, &compiler.functions);
    analysis::pure_closed(&compiled)?;
    let first = statements
        .iter()
        .find(|n| {
            !(kind(n) == "Expr"
                && kind(&n["value"]) == "Constant"
                && n["value"]["value"].is_string())
        })
        .ok_or("E_UNSUPPORTED: empty source function")?;
    let last = statements.last().unwrap();
    let expression_span = statements
        .iter()
        .filter(|n| {
            !(kind(n) == "Expr"
                && kind(&n["value"]) == "Constant"
                && n["value"]["value"].is_string())
        })
        .count()
        == 1
        && kind(first) == "Return"
        && !first["value"].is_null();
    let (begin, end) = if expression_span {
        (&first["value"], &first["value"])
    } else {
        (first, last)
    };
    let start = offset(source, &begin["lineno"], &begin["col_offset"])?;
    let end = offset(source, &end["end_lineno"], &end["end_col_offset"])?;
    if start > end {
        return Err("E_SOURCE: inverted source body span".into());
    }
    let mut binding = json!({"schema":"asterion.control.python-source-binding/1","sourcePath":request["sourcePath"],"sourceSha256":raw_digest(source),"entry":entry,"parameters":params,
        "signature":signature.metadata()?,
        "definitionStartByte":offset(source,&definition["lineno"],&definition["col_offset"])?,"expressionStartByte":start,"expressionEndByte":end,"originalExpression":&source[start..end],
        "replacementKind":if expression_span{"return-expression"}else{"function-statements"},"programDigest":digest("control.engineering.source",&compiled)?,
        "profile":"source-owned value functions, explicit lexical cells and closed runtime callable values, original nested and returned closures, finite collection and exceptional control, source coroutine creation and await, exact source-declared positional/keyword binding; tuple values are JSON projections",
        "optimization":{"lexicalContinuationLifting":true,"liftedContinuations":compiler.lifted},
        "parserAuthority":"supplied Python syntax projection and source spans; semantic lowering performed natively","sourceAstAuthenticatedByThisOperation":false});
    binding["sourceDeclaredExceptionOutcomes"]=json!(contains_declared_raise(&compiled));
    binding["actualOriginalCallableSpecializations"]=json!(compiler.specializations);
    binding["actualOriginalRuntimeCallableDeclarations"]=json!(compiler.runtime_callables.keys().collect::<Vec<_>>());
    if compiler.module_initialization{
        binding["actualOriginalModuleBindingIdentities"]=request["sourceModuleBindings"].clone();
        binding["actualSourceModuleInitializationPlan"]=json!(request["sourceModuleInitialization"].as_array().into_iter().flatten().map(|event|json!({"kind":event["kind"],"module":event["module"],"sourceDeclarationSite":event["originalDeclarationSite"],"symbol":event["symbol"],"sourceStatementCount":event["statements"].as_array().map_or(0,Vec::len)})).collect::<Vec<_>>());
        binding["actualNativeLiveModuleBindingOperationsImplemented"]=json!(true);
        binding["actualModuleInitializationSourceReachableSliceOnly"]=json!(true);
        binding["actualUnmodeledExternalModuleEffectsExecuted"]=json!(false);
        binding["actualCrossExecutionModuleStatePersistenceEstablished"]=json!(false);
    }
    binding["actualExecutionLocalLexicalCells"]=json!(true);
    binding["actualOriginalMutableSourceIdentityLowering"]=json!(compiler.mutable_source_values);
    binding["actualSourceCoroutineAwaitCompilerImplemented"]=json!(compiler.runtime_await_used);
    binding["actualSourceVirtualCooperativeSchedulingCompilerImplemented"]=json!(compiler.runtime_sleep_used||compiler.runtime_await_used);
    binding["actualSourceEntryAsyncDeclaration"]=json!(kind(definition)=="AsyncFunctionDef");
    if !signature.parameters().iter().any(|p|signature.sentinel(p)){
        if let Some(declared)=super::source_projection::python_declared_signature(definition){
            binding["inputProjection"]=declared["inputProjection"].clone();
            binding["returnProjection"]=declared["returnProjection"].clone();
            binding["originalDeclaredValueSignature"]=declared;
        }
    }
    Ok(
        json!({"state":"imported","program":compiled,"binding":binding,"dependencies":compiler.used,"recognizedCompilerRuntime":compiler.intrinsics,
        "sourceSemanticLoweringPerformed":true,"sourceProfileComplete":false,"generalPythonComprehension":false,
        "limitations":["no ambient host calls or external execution capability; lexical cells exist only within their sealed native execution","entry inputs require complete formal binding; returned callable descriptors cannot be resumed in an unrelated execution","dictionary insertion order, general borrowed mutable object identity and tuple identity remain outside JSON value projection","source coroutine creation and one-shot await are implemented; independent concurrent scheduling, external asynchronous providers, generator frames and arbitrary host attributes remain explicit gaps"]}),
    )
}

/// Bind ordinary JSON call arguments at the language boundary. An omitted
/// Ellipsis default is never represented by a magic user-visible JSON value:
/// presence travels in a separate pair, including when a real null is supplied.
pub(crate) fn arguments(request: &Value) -> Result<Value, String> {
    let binding = required(request, "binding")?;
    if binding["schema"] != "asterion.control.python-source-binding/1" {
        return Err("E_TYPE: Python source binding required".into());
    }
    let signature = &binding["signature"];
    let names = |field: &str| -> Result<Vec<String>, String> {
        serde_json::from_value(signature[field].clone())
            .map_err(|_| format!("E_TYPE: Python signature {field}"))
    };
    let positional = names("positional")?;
    let keyword_only = names("keywordOnly")?;
    let posonly = signature["positionalOnly"]
        .as_u64()
        .filter(|n| *n <= positional.len() as u64)
        .ok_or("E_TYPE: Python positional-only boundary")? as usize;
    let vararg = signature["vararg"].as_str();
    let kwarg = signature["kwarg"].as_str();
    let defaults = signature["defaults"]
        .as_object()
        .ok_or("E_TYPE: Python literal defaults")?;
    let parameters: Vec<String> = serde_json::from_value(binding["parameters"].clone())
        .map_err(|_| "E_TYPE: Python formal names")?;
    let expected = positional
        .iter()
        .chain(&keyword_only)
        .map(String::as_str)
        .chain(vararg)
        .chain(kwarg)
        .collect::<Vec<_>>();
    if expected != parameters.iter().map(String::as_str).collect::<Vec<_>>()
        || expected.iter().collect::<BTreeSet<_>>().len() != expected.len()
    {
        return Err("E_TYPE: inconsistent Python signature binding".into());
    }
    let mut values = serde_json::Map::new();
    if let Some(formals) = request.get("formals") {
        if request.get("arguments").is_some() {
            return Err("E_INPUT: choose formal values or call arguments".into());
        }
        for (name, value) in formals
            .as_object()
            .ok_or("E_TYPE: Python formal value object")?
        {
            if !parameters.contains(name) {
                return Err(format!("E_TYPE: unknown Python formal {name}"));
            }
            values.insert(name.clone(), value.clone());
        }
    } else {
        let call = required(request, "arguments")?;
        let empty_pos = Vec::new();
        let empty_kw = serde_json::Map::new();
        let args = call
            .get("positional")
            .map(|v| v.as_array().ok_or("E_TYPE: Python positional values"))
            .transpose()?
            .unwrap_or(&empty_pos);
        let keywords = call
            .get("keywords")
            .map(|v| v.as_object().ok_or("E_TYPE: Python keyword values"))
            .transpose()?
            .unwrap_or(&empty_kw);
        if args.len() > positional.len() && vararg.is_none() {
            return Err("E_TYPE: too many positional Python values".into());
        }
        for (name, value) in positional.iter().zip(args) {
            values.insert(name.clone(), value.clone());
        }
        if let Some(name) = vararg {
            values.insert(
                name.into(),
                Value::Array(args.iter().skip(positional.len()).cloned().collect()),
            );
        }
        let mut extras = serde_json::Map::new();
        for (name, value) in keywords {
            if positional[posonly..].contains(name) || keyword_only.contains(name) {
                if values.insert(name.clone(), value.clone()).is_some() {
                    return Err("E_TYPE: repeated positional and keyword Python value".into());
                }
            } else if kwarg.is_some() {
                extras.insert(name.clone(), value.clone());
            } else {
                return Err(format!(
                    "E_TYPE: unknown or positional-only Python keyword {name}"
                ));
            }
        }
        if let Some(name) = kwarg {
            values.insert(name.into(), Value::Object(extras));
        }
    }
    for name in &parameters {
        if defaults.get(name).is_some_and(|v| v["kind"] == "ellipsis") {
            let value = values
                .remove(name)
                .map(|v| json!([true, v]))
                .unwrap_or_else(|| json!([false, null]));
            values.insert(name.clone(), value);
        } else if !values.contains_key(name) {
            let value = if Some(name.as_str()) == vararg {
                json!([])
            } else if Some(name.as_str()) == kwarg {
                json!({})
            } else if let Some(default) = defaults.get(name).filter(|v| v["kind"] == "json") {
                required(default, "value")?.clone()
            } else {
                return Err(format!("E_TYPE: missing required Python value {name}"));
            };
            values.insert(name.clone(), value);
        }
    }
    if vararg.is_some_and(|n| !values[n].is_array())
        || kwarg.is_some_and(|n| !values[n].is_object())
    {
        return Err("E_TYPE: variadic Python captures require arrays and records".into());
    }
    Ok(
        json!({"state":"bound","input":values,"bindingDigest":digest("control.engineering.python-binding",binding)?,"ellipsisIsDistinctFromEveryJsonValue":true}),
    )
}

#[cfg(test)]
mod rust_self_source_projection_tests{
    use super::*;
    use std::sync::atomic::AtomicBool;
    #[test]
    fn rust_projection_matches_original_control_compiler_constructor(){
        let source=include_str!("python_frontend.rs");let cancel=AtomicBool::new(false);
        let imported=super::super::rust_source::import(&json!({"source":source,"sourcePath":"native/control-intelligence/src/cognition/engineering/python_frontend.rs","entry":"raw_equal"}),&cancel).unwrap();
        assert_eq!(imported["state"],"imported");assert_eq!(imported["ambientModuleCodeExecuted"],false);
        assert!(imported["program"]["functions"].get("compare").is_some());
        let binding=&imported["binding"];let start=binding["bodyStartByte"].as_u64().unwrap() as usize;let end=binding["bodyEndByte"].as_u64().unwrap() as usize;
        assert_eq!(binding["originalBody"],source[start..end]);
        for (a,b) in [(json!({"op":"input","path":"/résumé"}),json!({"op":"const","value":["e\u{301}",1]})),(json!([{"owner":"project"},false]),json!({"value":null}))]{
            let expected=raw_equal(a.clone(),b.clone());
            let cursor=crate::cognition::continuation::start(&imported["program"],&json!({"a":a,"b":b})).unwrap();
            let result=crate::cognition::continuation::resume(&cursor,&json!({"steps":10000,"memoryBytes":64<<20}),&cancel).unwrap();
            assert_eq!(result["state"],"completed","{result}");assert_eq!(result["result"],expected);
        }
        assert!(super::super::rust_source::import(&json!({"source":"use serde_json::{json, Value}; fn effect() -> Value { std::fs::read_to_string(\"private\").unwrap(); json!(true) }","entry":"effect"}),&cancel).is_err());
    }
}
