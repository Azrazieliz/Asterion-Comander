//! Lexical binding and control/data-flow for the actual WP09 source tree.
//! Unknown type information stays unknown; this is not Java/Rust comprehension.
use super::{digest, nonempty,required};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub(crate) struct Node {
    pub path: String,
    pub operation: String,
    pub result_type: String,
    pub lexical_scope: BTreeMap<String, String>,
    #[serde(default)]
    pub lexical_definitions: BTreeMap<String, String>,
    pub control_parent: Option<String>,
}
#[derive(Default)]
struct Analysis {
    nodes: Vec<Node>,
    reads: BTreeSet<String>,
    free: BTreeSet<String>,
    calls: BTreeSet<String>,
    invalid_calls: Vec<String>,
    effects: Vec<String>,
    edges: Vec<Value>,
    diagnostics: Vec<Value>,
}

pub(crate) fn escape(key: &str) -> String { key.replace('~', "~0").replace('/', "~1") }
pub(crate) fn scalar_type(value: &Value) -> String {
    match value {
        Value::Null => "null", Value::Bool(_) => "boolean", Value::Number(n) if n.is_i64() || n.is_u64() => "integer",
        Value::Number(_) => "number", Value::String(_) => "string", Value::Array(_) => "array", Value::Object(_) => "object",
    }.into()
}
pub(crate) fn compatible(expected: &str, actual: &str) -> bool {
    // Acquired structural representation sorts are deliberately more
    // precise than the runtime's coarse object/array/any tags. An
    // unknown expression cannot silently claim a specific source-shaped
    // role. Explicit pure structural coercions are supplied by source
    // grammar productions; all previous non-refined rules are unchanged.
    if expected.starts_with("source-shape/") { return expected == actual; }
    if actual.starts_with("source-shape/") { return expected == "any" || expected == actual; }
    expected == "any" || actual == "any" || expected == actual || (expected == "number" && actual == "integer")
}

/// Infer only semantics established by the shared interpreter. Input and
/// property declarations are supplied by the actual source contract.
pub(crate) fn inferred_type(node: &Value, scope: &BTreeMap<String, String>, input: &BTreeMap<String, String>) -> String {
    TypeContext::new(input, None).infer(node, scope, 0)
}
struct TypeContext<'a> {
    inputs: &'a BTreeMap<String, String>,
    functions: Option<&'a Map<String, Value>>,
    active: BTreeSet<String>,
    returns: BTreeMap<(String, Vec<String>), String>,
    unfinished_paths: u64,
}
impl<'a> TypeContext<'a> {
    fn new(inputs: &'a BTreeMap<String, String>, functions: Option<&'a Map<String, Value>>) -> Self {
        Self { inputs, functions, active: BTreeSet::new(), returns: BTreeMap::new(), unfinished_paths: 0 }
    }

    fn infer_call(&mut self, node: &Value, scope: &BTreeMap<String, String>, depth: usize) -> String {
        let Some(name) = node["name"].as_str() else { return "any".into(); };
        let Some(function) = self.functions.and_then(|functions| functions.get(name)) else { return "any".into(); };
        let (Some(parameters), Some(args)) = (function["parameters"].as_array(), node["args"].as_array())
            else { return "any".into(); };
        if parameters.len() != args.len() { return "any".into(); }
        if self.active.contains(name) {
            self.unfinished_paths = self.unfinished_paths.saturating_add(1);
            return "any".into();
        }
        let argument_types = args.iter().map(|arg| self.infer(arg, scope, depth + 1)).collect::<Vec<_>>();
        let key = (name.to_owned(), argument_types.clone());
        if let Some(result) = self.returns.get(&key) { return result.clone(); }
        let mut frame = BTreeMap::new();
        for (parameter, kind) in parameters.iter().zip(argument_types) {
            let Some(name) = parameter.as_str() else { return "any".into(); };
            if frame.insert(name.to_owned(), kind).is_some() { return "any".into(); }
        }
        // Callee locals are not inherited from the source caller. With an
        // open recursive edge, keep that part unknown rather than assuming
        // the first observed return type describes all reachable branches.
        let prior_paths = self.unfinished_paths;
        self.active.insert(name.to_owned());
        let result = self.infer(&function["body"], &frame, depth + 1);
        self.active.remove(name);
        // Unfinished paths are stack-local. Resolved unknown types may be
        // memoized too, so shared untyped helpers do not expand repeatedly.
        if result != "any" || self.unfinished_paths == prior_paths { self.returns.insert(key, result.clone()); }
        result
    }

    fn infer(&mut self, node: &Value, scope: &BTreeMap<String, String>, depth: usize) -> String {
        if depth > 256 {
            self.unfinished_paths = self.unfinished_paths.saturating_add(1);
            return "any".into();
        }
        match node["op"].as_str().unwrap_or("") {
            "const" => scalar_type(&node["value"]),
            "input" => self.inputs.get(node["path"].as_str().unwrap_or("")).cloned().unwrap_or_else(|| "any".into()),
            "var" => scope.get(node["name"].as_str().unwrap_or("")).cloned().unwrap_or_else(|| "any".into()),
            "integer" | "length" | "bytes.length" | "text.byte-length" => "integer".into(),
            "arithmetic" => "number".into(),
            "source.value"=>match node["operator"].as_str(){
                Some("length"|"int"|"method.count"|"method.find"|"method.rfind"|"method.index"|"method.rindex")=>"integer",
                Some("float")=>"number",
                Some("str"|"method.strip"|"method.lstrip"|"method.rstrip"|"method.lower"|"method.upper"|"method.join"|"method.replace"|"method.capitalize"|"method.swapcase")=>"string",
                Some("sequence"|"range"|"sorted"|"method.split"|"method.rsplit"|"method.splitlines")=>"array",
                Some("dict"|"method.copy")=>"object",
                Some(n)if n.starts_with("compare.")||matches!(n,"method.startswith"|"method.endswith"|"method.isascii"|"method.isdecimal"|"method.isdigit"|"method.isnumeric"|"method.isalpha"|"method.isalnum"|"method.isspace")=>"boolean",
                _=>"any",
            }.into(),
            "source.resource" => match node["operator"].as_str(){
                Some("path"|"os_path_join"|"os_path_dirname"|"os_path_basename"|"path_parent"|"path_name"|"path_suffix"|"path_stem"|"json_dumps")=>"string",
                Some("json_loads")=> "any",
                Some(_)=>"object",
                None=>"any",
            }.into(),
            "compare" | "and" | "or" | "not"|"source.exception-matches" => "boolean".into(),
            "source.try"|"source.exception-type"=>"object".into(),
            "source.exception-text"=>"string".into(),
            "array" | "range" | "map" | "filter" | "keys" | "entries" | "sort" | "unique" | "group" | "text.chars" | "linear.solve" => "array".into(),
            "record" | "object" | "merge" | "iterate" | "match" | "attempt" | "bytes.concat" => "object".into(),
            "normalize" | "identity" | "text.slice" | "bytes.sha256" | "chunk.digest" => "string".into(),
            "digest" => if node["bytes"]==true{"array"}else{"string"}.into(),
            "rational" => if node["float"]==true{"number"}else{"object"}.into(),
            "get" => {
                let path = node["path"].as_str().unwrap_or("");
                if node["value"]["op"] == "input" {
                    let base = node["value"]["path"].as_str().unwrap_or("");
                    self.inputs.get(&format!("{base}{path}")).cloned().unwrap_or_else(|| "any".into())
                } else { "any".into() }
            },
            "fold" => {
                let initial = self.infer(&node["initial"], scope, depth + 1);
                let mut local = scope.clone();
                local.insert(node["itemName"].as_str().unwrap_or("item").into(), "any".into());
                local.insert(node["indexName"].as_str().unwrap_or("index").into(), "integer".into());
                local.insert(node["accumulatorName"].as_str().unwrap_or("acc").into(), initial.clone());
                let carried = self.infer(&node["body"], &local, depth + 1);
                if initial == carried { initial } else { "any".into() }
            },
            "assert" | "patch" => self.infer(&node["value"], scope, depth + 1),
            "if" => {
                let left = self.infer(&node["then"], scope, depth + 1);
                let right = self.infer(&node["else"], scope, depth + 1);
                if left == right { left }
                else if matches!((left.as_str(),right.as_str()),("integer","number")|("number","integer")) { "number".into() }
                else { "any".into() }
            },
            "let" => {
                let mut local = scope.clone();
                if let Some(bindings) = node["bindings"].as_array() {
                    for binding in bindings {
                        if let Some(name) = binding["name"].as_str() {
                            let kind = self.infer(&binding["value"], &local, depth + 1);
                            local.insert(name.into(), kind);
                        }
                    }
                }
                self.infer(&node["body"], &local, depth + 1)
            },
            "call" => self.infer_call(node, scope, depth + 1),
            "concat" => node["args"].as_array().and_then(|a| a.first()).map(|a| self.infer(a, scope, depth + 1)).unwrap_or_else(|| "any".into()),
            _ => "any".into(),
        }
    }
}

fn walk_container(value: &Value, path: &str, scope: &BTreeMap<String, String>, definitions: &BTreeMap<String, String>,
    types: &mut TypeContext<'_>, parent: Option<&str>, a: &mut Analysis, depth: usize) -> Result<(), String> {
    if depth > 256 { return Err("E_RESOURCE: engineering syntax stack admission".into()); }
    if value.get("op").and_then(Value::as_str).is_some() {
        return walk(value, path, scope, definitions, types, parent, a, depth + 1);
    }
    match value {
        Value::Array(rows) => for (i, row) in rows.iter().enumerate() { walk_container(row, &format!("{path}/{i}"), scope, definitions, types, parent, a, depth + 1)?; },
        Value::Object(rows) => for (key, row) in rows { walk_container(row, &format!("{path}/{}", escape(key)), scope, definitions, types, parent, a, depth + 1)?; },
        _ => {}
    }
    Ok(())
}

fn walk(node: &Value, path: &str, scope: &BTreeMap<String, String>, definitions: &BTreeMap<String, String>,
    types: &mut TypeContext<'_>, parent: Option<&str>, a: &mut Analysis, depth: usize) -> Result<(), String> {
    if depth > 256 { return Err("E_RESOURCE: engineering syntax stack admission".into()); }
    let operation = nonempty(node, "op")?;
    let result_type = types.infer(node, scope, 0);
    a.nodes.push(Node { path: path.into(), operation: operation.clone(), result_type: result_type.clone(), lexical_scope: scope.clone(), lexical_definitions:definitions.clone(), control_parent: parent.map(str::to_owned) });
    if result_type == "any" { a.diagnostics.push(json!({"path":path,"kind":"unresolved-static-type"})); }
    match operation.as_str() {
        "const" => { if node.get("value").is_none() { return Err("E_TYPE: actual constant value required".into()); } return Ok(()); },
        "input" => { a.reads.insert(node["path"].as_str().unwrap_or("").into()); return Ok(()); },
        "var" => {
            let name = required(node,"name")?.as_str().ok_or("E_TYPE: source variable name")?.to_owned();
            if let Some(definition) = definitions.get(&name) {
                a.edges.push(json!({"kind":"def-use","definition":definition,"use":path,"variable":name}));
            } else { a.free.insert(name); }
            return Ok(());
        },
        "native.query" | "native.invoke" => a.effects.push(path.into()),
        "call" => {
            let name = required(node,"name")?.as_str().ok_or("E_TYPE: source function name")?;
            a.calls.insert(name.to_owned());
            if let Some(function) = types.functions.and_then(|functions| functions.get(name)) {
                let callee = format!("/functions/{}", escape(name));
                a.edges.push(json!({"kind":"resolved-call","call":path,"definition":format!("{callee}/body")}));
                let args = node["args"].as_array();
                let parameters = function["parameters"].as_array();
                if let (Some(arguments), Some(parameters)) = (args, parameters) {
                    if arguments.len() != parameters.len() {
                        a.invalid_calls.push(path.into());
                        a.diagnostics.push(json!({"kind":"call-argument-arity","path":path,"expected":parameters.len(),"actual":arguments.len()}));
                    } else {
                        for (i, parameter) in parameters.iter().enumerate() {
                            a.edges.push(json!({"kind":"call-argument","argument":format!("{path}/args/{i}"),
                                "parameterDefinition":format!("{callee}/parameters/{i}"),"parameter":parameter}));
                        }
                    }
                } else {
                    a.invalid_calls.push(path.into());
                    a.diagnostics.push(json!({"kind":"call-signature-unavailable","path":path}));
                }
            }
        },
        "let" => {
            let mut local = scope.clone(); let mut defs = definitions.clone();
            for (i, binding) in node["bindings"].as_array().ok_or("E_TYPE: source let bindings")?.iter().enumerate() {
                let value_path = format!("{path}/bindings/{i}/value");
                walk(&binding["value"], &value_path, &local, &defs, types, parent, a, depth + 1)?;
                let name = required(binding,"name")?.as_str().ok_or("E_TYPE: source binding name")?.to_owned();
                local.insert(name.clone(), types.infer(&binding["value"], &local, 0)); defs.insert(name, value_path);
            }
            walk(&node["body"], &format!("{path}/body"), &local, &defs, types, parent, a, depth + 1)?;
            return Ok(());
        },
        "map" | "filter" | "fold" | "group" | "sort" | "unique" => {
            walk(&node["value"], &format!("{path}/value"), scope, definitions, types, parent, a, depth + 1)?;
            let mut local = scope.clone(); let mut defs = definitions.clone();
            let item = if matches!(operation.as_str(), "sort" | "unique") { "item" } else { node["itemName"].as_str().unwrap_or("item") };
            local.insert(item.into(), "any".into()); defs.insert(item.into(), format!("{path}/value/*"));
            if !matches!(operation.as_str(), "sort" | "unique") {
                let index = node["indexName"].as_str().unwrap_or("index"); local.insert(index.into(), "integer".into()); defs.insert(index.into(), format!("{path}/iteration-index"));
                if item == index {
                    a.diagnostics.push(json!({"path":path,"kind":"binding-collision","variable":item,
                        "declaredRoles":["collection-element","enumeration-ordinal"],"effectiveRole":"enumeration-ordinal",
                        "consequence":"the later ordinal binding hides the actual selected collection value",
                        "defectStatus":"requires behavioral evidence; explicit historical aliases may be intentional"}));
                }
            }
            if operation == "fold" {
                walk(&node["initial"], &format!("{path}/initial"), scope, definitions, types, parent, a, depth + 1)?;
                let acc = node["accumulatorName"].as_str().unwrap_or("acc");
                if acc == item || acc == node["indexName"].as_str().unwrap_or("index") {
                    a.diagnostics.push(json!({"path":path,"kind":"binding-collision","variable":acc,
                        "declaredRoles":["collection-binding","carried-accumulator"],"effectiveRole":"carried-accumulator",
                        "defectStatus":"requires behavioral evidence"}));
                }
                local.insert(acc.into(), result_type.clone()); defs.insert(acc.into(), format!("{path}/carried-state"));
            }
            let body = if matches!(operation.as_str(), "group" | "sort" | "unique") { "key" } else { "body" };
            if let Some(expression) = node.get(body) { walk(expression, &format!("{path}/{body}"), &local, &defs, types, Some(path), a, depth + 1)?; }
            return Ok(());
        },
        "iterate" => {
            for field in ["initial", "maximum"] { walk(&node[field], &format!("{path}/{field}"), scope, definitions, types, parent, a, depth + 1)?; }
            let mut local = scope.clone(); let mut defs = definitions.clone();
            let state = node["stateName"].as_str().unwrap_or("state"); let index = node["indexName"].as_str().unwrap_or("iteration");
            if state.is_empty() || index.is_empty() || state == index { return Err("E_TYPE: distinct iterate bindings required".into()); }
            local.insert(state.into(), types.infer(&node["initial"], scope, 0)); defs.insert(state.into(), format!("{path}/carried-state"));
            local.insert(index.into(), "integer".into()); defs.insert(index.into(), format!("{path}/iteration-index"));
            for field in ["condition", "body"] { walk(&node[field], &format!("{path}/{field}"), &local, &defs, types, Some(path), a, depth + 1)?; }
            return Ok(());
        },
        "if" => {
            walk(&node["condition"], &format!("{path}/condition"), scope, definitions, types, parent, a, depth + 1)?;
            for field in ["then", "else"] { walk(&node[field], &format!("{path}/{field}"), scope, definitions, types, Some(&format!("{path}/condition")), a, depth + 1)?; }
            return Ok(());
        },
        _ => {}
    }
    for (field, child) in node.as_object().ok_or("E_TYPE: actual source node")? {
        if field == "op" || field == "pattern" { continue; }
        walk_container(child, &format!("{path}/{}", escape(field)), scope, definitions, types, parent, a, depth + 1)?;
    }
    Ok(())
}

pub(crate) fn inspect_nodes(program: &Value, types: Option<&Value>) -> Result<(Vec<Node>, Value), String> {
    if program["schema"] != "asterion.program/1" || program["numericPolicy"] != "strict-reference-v1" {
        return Err("E_SCHEMA: existing strict WP09 program required".into());
    }
    let input: BTreeMap<String, String> = types.map(|v| serde_json::from_value(v.clone())).transpose().map_err(|e| format!("E_TYPE: source input types: {e}"))?.unwrap_or_default();
    let functions = program.get("functions").map(|v| v.as_object().ok_or("E_TYPE: owned source functions")).transpose()?;
    let mut types = TypeContext::new(&input, functions);
    let mut a = Analysis::default();
    walk(&program["body"], "/body", &BTreeMap::new(), &BTreeMap::new(), &mut types, None, &mut a, 0)?;
    if let Some(functions) = functions {
        for (name, f) in functions {
            let mut scope = BTreeMap::new(); let mut definitions = BTreeMap::new();
            for (i, parameter) in f["parameters"].as_array().ok_or("E_TYPE: function parameters")?.iter().enumerate() {
                let p = parameter.as_str().ok_or("E_TYPE: source function parameter")?;
                if scope.insert(p.into(), "any".into()).is_some() { return Err("E_TYPE: duplicate source function parameter".into()); }
                definitions.insert(p.into(), format!("/functions/{}/parameters/{i}", escape(name)));
            }
            let entered = types.active.insert(name.clone());
            walk(&f["body"], &format!("/functions/{}/body", escape(name)), &scope, &definitions, &mut types, None, &mut a, 0)?;
            if entered { types.active.remove(name); }
        }
    }
    let missing: Vec<_> = a.calls.iter().filter(|name| program["functions"].get(*name).is_none()).cloned().collect();
    let result = json!({"schema":"asterion.control.program-semantics/1","sourceDigest":digest("control.engineering.source",program)?,
        "profile":"WP09 typed term programs","nodes":a.nodes,"dataFlow":a.edges,"inputPaths":a.reads,
        "freeVariables":a.free,"calls":a.calls,"missingFunctions":missing,"invalidCallSites":a.invalid_calls,"hostEffectSites":a.effects,
        "pure":a.effects.is_empty(),"lexicallyClosed":a.free.is_empty() && missing.is_empty(),"callsWellBound":a.invalid_calls.is_empty(),
        "staticTypeCompleteness":if a.diagnostics.is_empty(){"known"}else{"partial"},"diagnostics":a.diagnostics,
        "runtimeTypeVerificationRequired":true,"arbitraryRepositoryComprehension":false});
    Ok((a.nodes, result))
}

pub fn analyze_program(program: &Value, input_types: Option<&Value>) -> Result<Value, String> {
    inspect_nodes(program, input_types).map(|(_, result)| result)
}

pub(crate) fn pure_closed(program: &Value) -> Result<(), String> {
    let report = analyze_program(program, None)?;
    if report["pure"] != true { return Err("E_EFFECT: program construction has no ambient host capability".into()); }
    if report["lexicallyClosed"] != true { return Err("E_SCOPE: candidate has unresolved lexical/function dependencies".into()); }
    if report["callsWellBound"] != true { return Err("E_TYPE: candidate call does not bind its admitted function signature".into()); }
    Ok(())
}
