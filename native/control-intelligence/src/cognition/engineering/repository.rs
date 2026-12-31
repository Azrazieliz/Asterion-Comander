//! Executable cross-file semantics over an exact authorized repository snapshot.
//! Parser syntax is not a semantic oracle. Native linkage resolves lexical
//! bindings, relative imports, original constants and the reached call closure.
use super::{analysis, digest, nonempty, python_source, required};
use serde_json::{json, Value};
use std::cell::{Cell,OnceCell};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
#[path="repository_revision_semantics.rs"] mod repository_revision_semantics;
#[path="repository_module_state.rs"] mod repository_module_state;
use std::sync::atomic::{AtomicBool, Ordering};
struct Unit<'source> {
    path: String,
    source: &'source str,
    syntax: Option<&'source Value>,
    native_syntax: &'source OnceCell<Result<Value,String>>,
    syntax_memory: &'source Cell<u64>,
    sha256: String,
    is_package: bool,
    linked: OnceCell<Result<UnitBindings<'source>, String>>,
}
struct NameAlias<'source> {
    target: &'source str,
    declaration: &'source Value,
    site: usize,
}
struct UnitBindings<'source> {
    functions: BTreeMap<String, &'source Value>,
    classes: BTreeMap<String, &'source Value>,
    constants: BTreeMap<String, &'source Value>,
    aliases: BTreeMap<String, NameAlias<'source>>,
    symbols: BTreeMap<String, (String, String)>,
    modules: BTreeMap<String, String>,
    unaliased_modules: BTreeMap<String, BTreeSet<String>>,
    mutated_namespaces: BTreeSet<String>,
    declarations: BTreeSet<String>,
    declaration_sites: BTreeMap<String, usize>,
    unaliased_import_sites: BTreeMap<String, usize>,
    static_package_names: bool,
    runtime_states:BTreeSet<String>,
    runtime_only_states:BTreeSet<String>,
}
impl<'source> UnitBindings<'source> {
    fn admitted_symbol(&self, name: &str) -> bool {
        self.functions.contains_key(name) || self.constants.contains_key(name)||self.runtime_states.contains(name)
            || self.symbols.contains_key(name) || self.aliases.contains_key(name)
    }
    fn checked_alias(&self, module: &str, name: &str) -> Result<Option<&NameAlias<'source>>, String> {
        let Some(alias) = self.aliases.get(name) else { return Ok(None); };
        if !self.declaration_sites.get(alias.target).is_some_and(|site| *site < alias.site) {
            return Err(format!("E_DEPENDENCY: {module}.{name} captures {} before an original binding is available", alias.target));
        }
        Ok(Some(alias))
    }
}
impl<'source> Unit<'source> {
    fn bindings(&self, module: &str, cancel: &AtomicBool) -> Result<&UnitBindings<'source>, String> {
        if cancel.load(Ordering::Acquire) { return Err("E_CANCELLED: repository lexical admission".into()); }
        self.linked.get_or_init(|| parse_bindings(self, module, cancel))
            .as_ref().map_err(|why| format!("{why} in original source {}", self.path))
    }
}
fn identifier(v: &Value) -> Result<String, String> {
    python_source::name(v)
}
fn kind(v: &Value) -> &str {
    python_source::kind(v)
}
pub(super) fn path_ok(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.chars().any(char::is_control)
        && path
            .split('/')
            .all(|p| !p.is_empty() && p != "." && p != "..")
}
fn literal(node: &Value) -> bool {
    match kind(node) {
        "Constant" => !node["value"].is_object() && !node["value"].is_array(),
        "List" | "Tuple" => node["elts"]
            .as_array()
            .is_some_and(|v| v.iter().all(literal)),
        "Set"=>node["elts"].as_array().is_some_and(|v|v.iter().all(|n|kind(n)=="Constant"&&n["value"].is_string())),
        "Dict" => {
            node["keys"]
                .as_array()
                .is_some_and(|v| v.iter().all(|v| !v.is_null() && literal(v)))
                && node["values"]
                    .as_array()
                    .is_some_and(|v| v.iter().all(literal))
        }
        _ => false,
    }
}
fn immutable_literal(node: &Value) -> bool {
    match kind(node) {
        "Constant" => node.get("value").is_some_and(|value| !value.is_object() && !value.is_array()),
        "Tuple" => node["elts"].as_array().is_some_and(|items| items.iter().all(immutable_literal)),
        _ => false,
    }
}
/// Admit original literal string-set bindings only within the static,
/// nonescaping membership/union use profile. A mutation, arbitrary alias,
/// first-class passage or dynamic module use invalidates this source proof.
fn static_set_uses(node:&Value,symbol:&str,allowed:bool)->bool{
    if kind(node)=="Name"&&node["id"]==symbol{return allowed&&node["ctx"]["_type"]=="Load";}
    if matches!(kind(node),"Global"|"Nonlocal")&&node["names"].as_array().is_some_and(|v|v.iter().any(|n|n==symbol)){return false;}
    if kind(node)=="Compare"{
        if !static_set_uses(&node["left"],symbol,false){return false;}
        let Some(rights)=node["comparators"].as_array()else{return false;};let Some(ops)=node["ops"].as_array()else{return false;};
        return rights.iter().zip(ops).all(|(right,op)|static_set_uses(right,symbol,ops.len()==1&&matches!(kind(op),"In"|"NotIn")));
    }
    if kind(node)=="BinOp"&&kind(&node["op"])=="BitOr"{return static_set_uses(&node["left"],symbol,true)&&static_set_uses(&node["right"],symbol,true);}
    match node{Value::Array(v)=>v.iter().all(|x|static_set_uses(x,symbol,false)),Value::Object(v)=>v.values().all(|x|static_set_uses(x,symbol,false)),_=>true}
}
fn source_name(node: &Value) -> Option<&str> {
    if kind(node) == "Name" && node["ctx"]["_type"] == "Load" { node["id"].as_str() } else { None }
}
fn module_name(value: &str) -> bool {
    !value.is_empty() && value.split('.').all(|v| identifier(&json!(v)).is_ok())
}
/// Canonical repository-relative Python package source identity. Explicit module
/// identities always win; no heuristic stripping of src/ or guessing import
/// aliases. A path with a nonidentifier component remains unmapped.
pub(super) fn implicit_python_module(path:&str)->Option<String>{
    if !path_ok(path){return None;}let stem=path.strip_suffix(".py").or_else(||path.strip_suffix(".pyw"))?;
    let mut components=stem.split('/').collect::<Vec<_>>();if components.last()==Some(&"__init__"){components.pop();}
    let module=components.join(".");module_name(&module).then_some(module)
}
pub(super) fn resolve_module(current: &str, path: &str, module: &str, level: u64) -> Result<String, String> {
    if level == 0 {
        return Ok(module.into());
    }
    let mut package = current.split('.').collect::<Vec<_>>();
    if !path.ends_with("/__init__.py") && path != "__init__.py" {
        package.pop();
    }
    for _ in 1..level {
        if package.pop().is_none() {
            return Err("E_DEPENDENCY: relative import escapes supplied repository package".into());
        }
    }
    if package.is_empty() {
        return Err("E_DEPENDENCY: unresolved relative package root".into());
    }
    let mut result = package.join(".");
    if !module.is_empty() {
        result.push('.');
        result.push_str(module);
    }
    Ok(result)
}
fn attribute_path(mut node: &Value) -> Option<(&str, Vec<&str>)> {
    let mut parts = Vec::new();
    while kind(node) == "Attribute" {
        parts.push(node["attr"].as_str()?);
        node = &node["value"];
    }
    if kind(node) != "Name" || parts.is_empty() { return None; }
    parts.reverse();
    Some((node["id"].as_str()?, parts))
}
fn collect_namespace_writes(node: &Value, names: &mut BTreeSet<String>) {
    if matches!(kind(node), "FunctionDef" | "AsyncFunctionDef" | "Lambda") { return; }
    if matches!(node["ctx"]["_type"].as_str(), Some("Store" | "Del")) {
        if let Some((root, _)) = attribute_path(node) { names.insert(root.into()); }
    }
    match node {
        Value::Array(values) => for value in values { collect_namespace_writes(value, names); },
        Value::Object(fields) => for value in fields.values() { collect_namespace_writes(value, names); },
        _ => {}
    }
}
fn static_package_bindings(body: &[Value]) -> bool {
    let mut declared = BTreeSet::new();
    for statement in body {
        let admitted = match kind(statement) {
            "Pass" => true,
            "Expr" => kind(&statement["value"]) == "Constant" && statement["value"]["value"].is_string(),
            // These are textual imports, not executed initialization.
            "Import" | "ImportFrom" => true,
            "Assign" => statement["targets"].as_array().is_some_and(|targets|
                targets.len() == 1 && kind(&targets[0]) == "Name"
                && (literal(&statement["value"]) || source_name(&statement["value"]).is_some_and(|name|declared.contains(name)))),
            _ => false,
        };
        if !admitted { return false; }
        let mut names = Vec::new();
        module_bindings(statement, &mut names);
        declared.extend(names);
    }
    true
}
fn module_bindings(node: &Value, names: &mut Vec<String>) {
    match kind(node) {
        "FunctionDef" | "AsyncFunctionDef" | "ClassDef" => {
            if let Some(name) = node["name"].as_str() {
                names.push(name.into());
            }
            return;
        }
        "Import" | "ImportFrom" => {
            if let Some(aliases) = node["names"].as_array() {
                for alias in aliases {
                    if let Some(name) = alias["asname"].as_str().or_else(|| alias["name"].as_str())
                    {
                        names.push(name.split('.').next().unwrap_or(name).into());
                    }
                }
            }
            return;
        }
        "Assign" => {
            if let Some(targets) = node["targets"].as_array() {
                for target in targets {
                    let mut found = BTreeSet::new();
                    add_target(target, &mut found);
                    names.extend(found);
                }
            }
        }
        "AugAssign" | "AnnAssign" | "For" | "AsyncFor" => {
            let mut found = BTreeSet::new();
            add_target(&node["target"], &mut found);
            names.extend(found);
        }
        "Delete" => {
            if let Some(targets) = node["targets"].as_array() {
                for target in targets {
                    let mut found = BTreeSet::new();
                    add_target(target, &mut found);
                    names.extend(found);
                }
            }
        }
        _ => {}
    }
    if let Some(fields) = node.as_object() {
        for value in fields.values() {
            if let Some(nodes) = value.as_array() {
                for child in nodes {
                    module_bindings(child, names);
                }
            }
        }
    }
}
fn admit_unit<'source>(row: &'source Value, implicit_module: Option<String>, native_syntax: &'source OnceCell<Result<Value,String>>, syntax_memory: &'source Cell<u64>) -> Result<(String, Unit<'source>), String> {
    let path = nonempty(row, "path")?;
    if !path_ok(&path) {
        return Err("E_SCOPE: repository source path must be relative and canonical".into());
    }
    let module = if let Some(module)=implicit_module{module}else{nonempty(row, "module")?};
    if !module_name(&module) {
        return Err("E_TYPE: explicit Python module identity".into());
    }
    let source = required(row, "source")?
        .as_str()
        .ok_or("E_TYPE: exact repository source bytes")?;
    let sha256 = python_source::raw_digest(source);
    if row.get("sha256").is_some_and(|v| v != &json!(sha256)) {
        return Err("E_REVISION: repository source digest mismatch".into());
    }
    let is_package = path.ends_with("/__init__.py") || path == "__init__.py";
    Ok((module, Unit { path, source, syntax: row.get("syntax"), native_syntax, syntax_memory, sha256, is_package, linked: OnceCell::new() }))
}

/// Semantic admission is separate from snapshot identity. An unrelated unit
/// can contribute exact source bytes without entering the executable closure.
fn parse_bindings<'source>(unit: &Unit<'source>, module: &str, cancel: &AtomicBool) -> Result<UnitBindings<'source>, String> {
    let syntax = match unit.syntax {
        Some(syntax) => syntax,
        None => unit.native_syntax.get_or_init(|| {
            let memory = unit.syntax_memory.get();
            let syntax = super::python_syntax::module(unit.source,memory)?;
            let retained = super::resident_bytes(&syntax)?.saturating_mul(4);
            unit.syntax_memory.set(memory.checked_sub(retained).ok_or("E_RESOURCE: repository syntax memory grant")?);
            Ok(syntax)
        }).as_ref().map_err(Clone::clone)?,
    };
    if kind(syntax) != "Module" {
        return Err("E_TYPE: original CPython module syntax required".into());
    }
    let body = syntax["body"].as_array().ok_or("E_SYNTAX: module body")?;
    let path = &unit.path;let (runtime_states,runtime_only_states)=repository_module_state::inventory(body);
    let mut unit = UnitBindings {
        functions: BTreeMap::new(),
        classes: BTreeMap::new(),
        constants: BTreeMap::new(),
        aliases: BTreeMap::new(),
        symbols: BTreeMap::new(),
        modules: BTreeMap::new(),
        unaliased_modules: BTreeMap::new(),
        mutated_namespaces: BTreeSet::new(),
        declarations: BTreeSet::new(),
        declaration_sites: BTreeMap::new(),
        unaliased_import_sites: BTreeMap::new(),
        static_package_names: unit.is_package && static_package_bindings(body),runtime_states,runtime_only_states,
    };
    for (site, statement) in body.iter().enumerate() {
        if cancel.load(Ordering::Acquire) { return Err("E_CANCELLED: repository lexical admission".into()); }
        collect_namespace_writes(statement, &mut unit.mutated_namespaces);
        if kind(statement) != "Import" {
            let mut names = Vec::new();
            module_bindings(statement, &mut names);
            for name in names {
                if !unit.declarations.insert(name.clone())&&(!unit.runtime_states.contains(&name)||matches!(kind(statement),"FunctionDef"|"AsyncFunctionDef"|"ClassDef"|"ImportFrom")||unit.functions.contains_key(&name)||unit.classes.contains_key(&name)||unit.modules.contains_key(&name)||unit.unaliased_modules.contains_key(&name)){
                    return Err("E_UNSUPPORTED: rebound source function/class/import module binding requires distinct temporal declaration identities".into());
                }
                unit.declaration_sites.entry(name).or_insert(site);
            }
        }
        match kind(statement) {
            "FunctionDef"|"AsyncFunctionDef" => {
                let name = identifier(&statement["name"])?;
                if unit.functions.insert(name, statement).is_some() {
                    return Err("E_UNSUPPORTED: repeated top-level definitions require temporal module execution".into());
                }
            }
            "ClassDef"=>{
                let name=identifier(&statement["name"])?;
                if unit.classes.insert(name,statement).is_some(){return Err("E_UNSUPPORTED: repeated source class declaration".into());}
            }
            "Assign" => {
                let targets = statement["targets"]
                    .as_array()
                    .ok_or("E_SYNTAX: global assignment targets")?;
                if targets.len() == 1 && kind(&targets[0]) == "Name" {
                    let name = identifier(&targets[0]["id"])?;
                    if literal(&statement["value"]) {
                        if kind(&statement["value"])!="Set"||body.iter().enumerate().all(|(other,node)|other==site||static_set_uses(node,&name,false)){
                            unit.constants.insert(name, &statement["value"]);
                        }
                    } else if let Some(target) = source_name(&statement["value"]) {
                        unit.aliases.insert(name, NameAlias { target, declaration: statement, site });
                    }
                }
            }
            "ImportFrom" => {
                let requested = statement["module"].as_str().unwrap_or("");
                let level = statement["level"]
                    .as_u64()
                    .ok_or("E_SYNTAX: relative import level")?;
                if level == 0 && requested == "__future__" {
                    continue;
                }
                let target = resolve_module(module, path, requested, level)?;
                for alias in statement["names"]
                    .as_array()
                    .ok_or("E_SYNTAX: imported names")?
                {
                    let original = identifier(&alias["name"])?;
                    let local = if alias["asname"].is_null() {
                        original.clone()
                    } else {
                        identifier(&alias["asname"])?
                    };
                    if unit
                        .symbols
                        .insert(local, (target.clone(), original))
                        .is_some()
                    {
                        return Err("E_UNSUPPORTED: rebound import alias".into());
                    }
                }
            }
            "Import" => {
                for alias in statement["names"]
                    .as_array()
                    .ok_or("E_SYNTAX: imported modules")?
                {
                    let target = alias["name"]
                        .as_str()
                        .filter(|v| module_name(v))
                        .ok_or("E_SYNTAX: imported module name")?;
                    if alias["asname"].is_null() {
                        // Python binds the first name, not the last dotted
                        // component. Repeated static imports of siblings bind
                        // the same package root; a different binding may not.
                        let root = target.split('.').next().ok_or("E_SYNTAX: module import root")?;
                        if !unit.declarations.insert(root.into()) && !unit.unaliased_modules.contains_key(root) {
                            return Err("E_UNSUPPORTED: imported package root has a different binding".into());
                        }
                        unit.unaliased_modules.entry(root.into()).or_default().insert(target.into());
                        unit.declaration_sites.entry(root.into()).or_insert(site);
                        unit.unaliased_import_sites.entry(target.into()).or_insert(site);
                    } else {
                        let local = identifier(&alias["asname"])?;
                        if !unit.declarations.insert(local.clone()) || unit.modules.insert(local.clone(), target.into()).is_some() {
                            return Err("E_UNSUPPORTED: rebound module import".into());
                        }
                        unit.declaration_sites.insert(local, site);
                    }
                }
            }
            _ => {}
        }
    }
    // A write via another name still mutates that imported module object.
    // Mark the original chain so either spelling abstains on attribute reads.
    for mut root in unit.mutated_namespaces.clone() {
        let mut seen = BTreeSet::new();
        while seen.insert(root.clone()) {
            let Some(alias) = unit.aliases.get(&root) else { break; };
            root = alias.target.to_owned();
            unit.mutated_namespaces.insert(root.clone());
        }
    }
    if unit
        .functions
        .keys()
        .chain(unit.constants.keys())
        .chain(unit.aliases.keys())
        .any(|n| (unit.symbols.contains_key(n)&&!unit.runtime_states.contains(n)) || unit.modules.contains_key(n) || unit.unaliased_modules.contains_key(n))
    {
        return Err("E_UNSUPPORTED: source declaration shadows an import; module execution ordering required".into());
    }
    Ok(unit)
}
#[derive(Clone)]
struct OriginalExceptionBinding{constructor:String,ancestors:Vec<String>,source:Option<Value>}
impl OriginalExceptionBinding{
 fn ast(self,original:&Value)->Value{
  let mut node=json!({"_type":"Name","id":self.constructor,"ctx":{"_type":"Load"},"_asterionExceptionAncestors":self.ancestors});
  if let Some(source)=self.source{node["_asterionSourceExceptionIdentity"]=source;}
  for key in ["lineno","col_offset","end_lineno","end_col_offset"]{if let Some(v)=original.get(key){node[key]=v.clone();}}
  node
 }
}
pub(super) fn builtin_exception(name:&str)->bool{
 matches!(name,"BaseException"|"Exception"|"KeyboardInterrupt"|"SystemExit"|"GeneratorExit"|"StopIteration"|"StopAsyncIteration"|"ArithmeticError"|"AssertionError"|"AttributeError"|"BufferError"|"EOFError"|"ImportError"|"ModuleNotFoundError"|"LookupError"|"IndexError"|"KeyError"|"MemoryError"|"NameError"|"UnboundLocalError"|"OSError"|"BlockingIOError"|"ChildProcessError"|"ConnectionError"|"BrokenPipeError"|"ConnectionAbortedError"|"ConnectionRefusedError"|"ConnectionResetError"|"FileExistsError"|"FileNotFoundError"|"InterruptedError"|"IsADirectoryError"|"NotADirectoryError"|"PermissionError"|"ProcessLookupError"|"TimeoutError"|"ReferenceError"|"RuntimeError"|"NotImplementedError"|"RecursionError"|"SyntaxError"|"IndentationError"|"TabError"|"TypeError"|"ValueError"|"UnicodeError"|"UnicodeDecodeError"|"UnicodeEncodeError"|"UnicodeTranslateError"|"FloatingPointError"|"OverflowError"|"ZeroDivisionError")
}
fn external_exception(module:&str,name:&str)->Option<OriginalExceptionBinding>{
 let valid=match module{"builtins"=>builtin_exception(name),"json"=>name=="JSONDecodeError","io"=>name=="UnsupportedOperation","asyncio"|"asyncio.exceptions"=>matches!(name,"CancelledError"|"InvalidStateError"),_=>false};
 valid.then(||OriginalExceptionBinding{constructor:name.into(),ancestors:vec![],source:None})
}
struct ResolvedSymbol {
    module: String,
    symbol: String,
    constant: bool,
    stateful:bool,
    route: Vec<(String, String)>,
}
fn resolve_symbol(units:&BTreeMap<String,Unit<'_>>,module:&str,symbol:&str,cancel:&AtomicBool)->Result<ResolvedSymbol,String>{resolve_symbol_mode(units,module,symbol,cancel,false)}
fn resolve_symbol_mode(
    units: &BTreeMap<String, Unit<'_>>,
    module: &str,
    symbol: &str,
    cancel: &AtomicBool,
    live:bool,
) -> Result<ResolvedSymbol, String> {
    let mut module = module.to_owned();
    let mut symbol = symbol.to_owned();
    let mut visited = BTreeSet::new();
    let mut route = Vec::new();
    let mut alias_frontiers = BTreeMap::<String,usize>::new();
    loop {
        let step = (module.clone(), symbol.clone());
        if !visited.insert(step.clone()) {
            return Err("E_DEPENDENCY: cyclic unresolved import alias".into());
        }
        route.push(step);
        let unit = units.get(&module).ok_or_else(|| {
            format!("E_DEPENDENCY: source module {module} is absent from the authorized snapshot")
        })?.bindings(&module, cancel)?;
        if alias_frontiers.get(&module).is_some_and(|before|
            !unit.declaration_sites.get(&symbol).is_some_and(|site| site < before)) {
            return Err(format!("E_DEPENDENCY: source binding {module}.{symbol} is not available at the alias declaration"));
        }
        if live&&unit.runtime_states.contains(&symbol){return Ok(ResolvedSymbol{module,symbol,constant:true,stateful:true,route});}
        if unit.functions.contains_key(&symbol) || unit.constants.contains_key(&symbol) {
            let constant = unit.constants.contains_key(&symbol);
            if constant && !alias_frontiers.is_empty() && !immutable_literal(unit.constants[&symbol]) {
                return Err("E_UNSUPPORTED: static alias to a shared mutable original value".into());
            }
            return Ok(ResolvedSymbol { module, symbol, constant,stateful:false, route });
        }
        if let Some(alias) = unit.checked_alias(&module, &symbol)? {
            alias_frontiers.entry(module.clone()).and_modify(|before| *before = (*before).min(alias.site)).or_insert(alias.site);
            symbol = alias.target.to_owned();
            continue;
        }
        if let Some((m, s)) = unit.symbols.get(&symbol) {
            module = m.clone();
            symbol = s.clone();
            continue;
        }
        return Err(format!("E_DEPENDENCY: original symbol {module}.{symbol} is not an admitted function or constant"));
    }
}
fn qualified(module: &str, symbol: &str) -> String {
    format!(
        "_asterion_link_{}_{}",
        &python_source::raw_digest(module)[..20],
        symbol
    )
}
fn add_target(node: &Value, names: &mut BTreeSet<String>) {
    match kind(node) {
        "Name" => {
            if let Some(n) = node["id"].as_str() {
                names.insert(n.into());
            }
        }
        "List" | "Tuple" => {
            if let Some(a) = node["elts"].as_array() {
                for n in a {
                    add_target(n, names);
                }
            }
        }
        _ => {}
    }
}
fn collect_locals(node: &Value, names: &mut BTreeSet<String>, root: bool) {
    if !root
        && matches!(
            kind(node),
            "FunctionDef" | "AsyncFunctionDef" | "Lambda" | "ListComp" | "DictComp" | "GeneratorExp"
        )
    {
        if matches!(kind(node),"FunctionDef"|"AsyncFunctionDef") {
            if let Some(name) = node["name"].as_str() {
                names.insert(name.into());
            }
        }
        return;
    }
    if root {
        let args = &node["args"];
        for key in ["args", "posonlyargs", "kwonlyargs"] {
            if let Some(values) = args[key].as_array() {
                for value in values {
                    if let Some(n) = value["arg"].as_str() {
                        names.insert(n.into());
                    }
                }
            }
        }
        for key in ["vararg", "kwarg"] {
            if let Some(n) = args[key]["arg"].as_str() {
                names.insert(n.into());
            }
        }
    }
    match kind(node) {
        "Assign" => {
            if let Some(values) = node["targets"].as_array() {
                for n in values {
                    add_target(n, names);
                }
            }
        }
        "For" | "AsyncFor" | "AugAssign" | "AnnAssign" | "NamedExpr" => add_target(&node["target"], names),
        "withitem"=>add_target(&node["optional_vars"],names),
        "ExceptHandler"=>if let Some(n)=node["name"].as_str(){names.insert(n.into());},
        "Import" | "ImportFrom" => {
            let mut bindings = Vec::new();
            module_bindings(node, &mut bindings);
            names.extend(bindings);
        }
        _ => {}
    }
    match node {
        Value::Object(o) => {
            for n in o.values() {
                collect_locals(n, names, false);
            }
        }
        Value::Array(a) => {
            for n in a {
                collect_locals(n, names, false);
            }
        }
        _ => {}
    }
}
struct Linker<'a, 'source> {
    units: &'a BTreeMap<String, Unit<'source>>,
    cancel: &'a AtomicBool,
    pending: VecDeque<(String, String)>,
    routes: BTreeMap<(String, String), Vec<(String, String)>>,
    used_modules: BTreeSet<String>,
    module_state_enabled:bool,
    module_bindings:BTreeSet<(String,String)>,
    prepared_module_state:BTreeMap<String,Vec<(usize,Vec<Value>)>>,
    prepared_module_required:BTreeMap<String,BTreeSet<String>>,
    prepared_global_activation:BTreeSet<String>,
}
impl<'a, 'source> Linker<'a, 'source> {
    fn reference(&mut self, module: &str, symbol: &str) -> Result<ResolvedSymbol, String> {
        let mut resolved = resolve_symbol_mode(self.units,module,symbol,self.cancel,self.module_state_enabled)?;
        self.used_modules.extend(resolved.route.iter().map(|(module, _)| module.clone()));
        if !resolved.constant&&!resolved.stateful{self.pending.push_back((resolved.module.clone(),resolved.symbol.clone()));}
        if resolved.stateful{self.module_bindings.extend(resolved.route.iter().cloned());}
        else if self.module_state_enabled&&!resolved.constant&&resolved.route.len()>1{
            // A from-import of a source callable captures the actual value at
            // that declaration, rather than fabricating a permanently live
            // reference to the exporting module name. Preserve the final
            // original declaration in the callable link closure as well.
            for pair in resolved.route.iter().take(resolved.route.len()-1){self.module_bindings.insert(pair.clone());}
            resolved.stateful=true;
        }
        self.routes.entry((module.into(), symbol.into())).or_insert_with(|| resolved.route.clone());
        Ok(resolved)
    }
    fn exported_module(&self, original_module: &str, original_name: &str) -> Result<Option<(String, BTreeSet<String>)>, String> {
        let (mut module, mut name) = (original_module.to_owned(), original_name.to_owned());
        let mut visited = BTreeSet::new();
        let mut evidence = BTreeSet::new();
        let mut alias_frontiers = BTreeMap::<String,usize>::new();
        loop {
            if !visited.insert((module.clone(), name.clone())) {
                return Err("E_DEPENDENCY: cyclic original module re-export".into());
            }
            let child = format!("{module}.{name}");
            let Some(unit) = self.units.get(&module) else {
                if self.units.contains_key(&child) { return Err(format!("E_DEPENDENCY: package initializer {module} is absent")); }
                return Ok(None);
            };
            let unit = unit.bindings(&module, self.cancel)?;
            evidence.insert(module.clone());
            if alias_frontiers.get(&module).is_some_and(|before|
                unit.declaration_sites.get(&name).is_some_and(|site|site >= before)) {
                return Err(format!("E_DEPENDENCY: exported binding {module}.{name} follows the alias declaration"));
            }
            if unit.mutated_namespaces.contains(&name) {
                return Err(format!("E_UNSUPPORTED: exported namespace {module}.{name} is mutated"));
            }
            if let Some(target) = unit.modules.get(&name) { return Ok(Some((target.clone(), evidence))); }
            if let Some(alias) = unit.checked_alias(&module, &name)? {
                alias_frontiers.entry(module.clone()).and_modify(|before| *before = (*before).min(alias.site)).or_insert(alias.site);
                name = alias.target.to_owned();
                continue;
            }
            if unit.unaliased_modules.contains_key(&name) {
                // Even a dotted import binds the top-level module object.
                return Ok(Some((name, evidence)));
            }
            let mut loading_original_child = false;
            if let Some((target, exported)) = unit.symbols.get(&name) {
                // In the package's own 'from . import child', the assignment
                // has not happened yet. With no competing declaration, this
                // resolves the package's exact child rather than a self-cycle.
                loading_original_child = target == &module && exported == &name;
                if !loading_original_child {
                    (module, name) = (target.clone(), exported.clone());
                    continue;
                }
            }
            if unit.declarations.contains(&name) && !loading_original_child { return Ok(None); }
            if !self.units.contains_key(&child) { return Ok(None); }
            if (!unit.static_package_names&&!self.module_state_enabled)||unit.declarations.contains("__getattr__") {
                return Err(format!("E_DEPENDENCY: {child} is not an unambiguous original submodule binding"));
            }
            return Ok(Some((child, evidence)));
        }
    }
    fn module_attribute(&mut self, node: &Value, module: &str, locals: &BTreeSet<String>) -> Result<Option<(String, String)>, String> {
        let Some((root, parts)) = attribute_path(node) else { return Ok(None); };
        if locals.contains(root) { return Ok(None); }
        let (symbol, package_path) = parts.split_last().ok_or("E_SYNTAX: module attribute")?;
        let unit = self.units[module].bindings(module, self.cancel)?;
        let direct = if package_path.is_empty() { unit.modules.get(root).cloned() } else { None };
        let namespace = || {
            let path = std::iter::once(root).chain(package_path.iter().copied()).collect::<Vec<_>>().join(".");
            unit.unaliased_modules.get(root).filter(|imports| imports.contains(&path)).map(|_| path)
        };
        let (target, exporting_units) = if let Some(target) = direct.or_else(namespace) {
            (target, BTreeSet::new())
        } else if package_path.is_empty() {
            let exported = if let Some((package, member)) = unit.symbols.get(root) {
                self.exported_module(package, member)?
            } else if unit.aliases.contains_key(root) {
                self.exported_module(module, root)?
            } else { return Ok(None); };
            let Some(resolved) = exported else { return Ok(None); };
            resolved
        } else { return Ok(None); };
        if unit.mutated_namespaces.contains(root) {
            let stateful=self.module_state_enabled&&resolve_symbol_mode(self.units,&target,symbol,self.cancel,true).is_ok_and(|binding|binding.stateful);
            if !stateful{
                let original=&self.units[module];let syntax=if let Some(syntax)=original.syntax{syntax}else{original.native_syntax.get().ok_or("E_INTEGRITY: original namespace mutation syntax missing")?.as_ref().map_err(Clone::clone)?};
                fn member_write(node:&Value,root:&str,symbol:&str,bindings:&UnitBindings)->bool{
                    if matches!(kind(node),"FunctionDef"|"AsyncFunctionDef"|"Lambda"){return false;}
                    if matches!(node["ctx"]["_type"].as_str(),Some("Store"|"Del")){if let Some((name,parts))=attribute_path(node){if parts.last().copied()==Some(symbol){let mut name=name.to_owned();let mut seen=BTreeSet::new();while seen.insert(name.clone()){if name==root{return true;}let Some(alias)=bindings.aliases.get(&name)else{break;};name=alias.target.to_owned();}}}}
                    match node{Value::Array(a)=>a.iter().any(|n|member_write(n,root,symbol,bindings)),Value::Object(o)=>o.values().any(|n|member_write(n,root,symbol,bindings)),_=>false}
                }
                if !self.module_state_enabled||member_write(syntax,root,symbol,unit){return Err(format!("E_UNSUPPORTED: source imported namespace member {root}.{symbol} is rebound outside a live value slot"));}
            }
        }
        self.used_modules.extend(exporting_units);
        // Keep any supplied parent package bytes in the verified closure;
        // never execute their top-level code or synthesize missing modules.
        for (index, _) in target.match_indices('.') {
            let parent = &target[..index];
            if let Some(source) = self.units.get(parent) {
                if !source.is_package { return Err(format!("E_DEPENDENCY: {parent} is not an original package")); }
                self.used_modules.insert(parent.into());
            }
        }
        Ok(Some((target, (*symbol).into())))
    }
    fn definition_time_default(&mut self, node: &mut Value, module: &str, before: usize, depth: usize) -> Result<(), String> {
        if depth > 256 { return Err("E_RESOURCE: repository default nesting".into()); }
        if kind(node) == "Tuple" {
            for item in node["elts"].as_array_mut().ok_or("E_SYNTAX: repository default tuple")? {
                self.definition_time_default(item, module, before, depth + 1)?;
            }
            return Ok(());
        }
        let target = if kind(node) == "Name" && node["ctx"]["_type"] == "Load" {
            let name = node["id"].as_str().ok_or("E_SYNTAX: definition-time source name")?;
            let unit = self.units[module].bindings(module, self.cancel)?;
            if !unit.admitted_symbol(name) { if matches!(name,"__name__"|"__package__"){let value=if name=="__name__"||self.units[module].is_package{module.to_owned()}else{module.rsplit_once('.').map(|(parent,_)|parent.to_owned()).unwrap_or_default()};*node=json!({"_type":"Constant","value":value});}return Ok(()); }
            Some((name.to_owned(), module.to_owned(), name.to_owned()))
        } else if kind(node) == "Attribute" && node["ctx"]["_type"] == "Load" {
            let Some((root, _)) = attribute_path(node) else { return Ok(()); };
            let Some((target, symbol)) = self.module_attribute(node, module, &BTreeSet::new())? else { return Ok(()); };
            Some((root.to_owned(), target, symbol))
        } else {
            if !literal(node)&&!node.is_null(){match node{Value::Array(a)=>for n in a{self.definition_time_default(n,module,before,depth+1)?;},Value::Object(o)=>for n in o.values_mut(){self.definition_time_default(n,module,before,depth+1)?;},_=>{}}self.rewrite(node,module,&BTreeSet::new(),depth+1)?;}
            return Ok(());
        };
        let Some((binding, target_module, symbol)) = target else { return Ok(()); };
        let unit = self.units[module].bindings(module, self.cancel)?;
        let site = if unit.unaliased_modules.contains_key(&binding) {
            unit.unaliased_import_sites.get(&target_module)
        } else { unit.declaration_sites.get(&binding) };
        if !site.is_some_and(|site| *site < before) {
            return Err(format!("E_DEPENDENCY: source binding {module}.{binding} is not available at function definition"));
        }
        let resolved = self.reference(&target_module, &symbol)?;
        let declarations = &self.units[module].bindings(module, self.cancel)?.declaration_sites;
        if resolved.route.iter().any(|(m, name)| m == module
            && !declarations.get(name).is_some_and(|site| *site < before)) {
            return Err(format!("E_DEPENDENCY: alias for {module}.{binding} reaches a binding declared after the function"));
        }
        if !self.module_state_enabled&&(!resolved.constant||!self.units[&resolved.module].bindings(&resolved.module,self.cancel)?.constants.get(&resolved.symbol).is_some_and(|v|immutable_literal(v))){
            return Err(format!("E_UNSUPPORTED: default {module}.{binding} needs module-state initialization"));
        }
        self.load_constant(node, &resolved)
    }
    fn load_constant(&self, node: &mut Value, resolved: &ResolvedSymbol) -> Result<(), String> {
        if resolved.stateful{*node=repository_module_state::resolved_binding(node,resolved);return Ok(());}
        if !resolved.constant {
            // Preserve a source-owned callable reference as its exact
            // qualified identity. The value frontend materializes only
            // exact source-owned callable declarations and their lexical
            // cells; it never invokes a dynamic ambient host object.
            let mut reference=json!({"_type":"Name","id":qualified(&resolved.module,&resolved.symbol),"ctx":{"_type":"Load"}});
            for key in ["lineno","col_offset","end_lineno","end_col_offset"]{if let Some(v)=node.get(key){reference[key]=v.clone();}}
            *node=reference;return Ok(());
        }
        let mut literal = (*self.units[&resolved.module].bindings(&resolved.module, self.cancel)?.constants[&resolved.symbol]).clone();
        // Lower the actual declaration value, but leave the selected source
        // expression pinned to the original use, not the imported module's line.
        for key in ["lineno", "col_offset", "end_lineno", "end_col_offset"] {
            if let Some(position) = node.get(key) { literal[key] = position.clone(); }
            else if let Some(fields) = literal.as_object_mut() { fields.remove(key); }
        }
        *node = literal;
        Ok(())
    }
    fn resolve_source_exception(&mut self,module:&str,symbol:&str,visited:&mut BTreeSet<(String,String)>)->Result<OriginalExceptionBinding,String>{
        let id=(module.to_owned(),symbol.to_owned());
        if !visited.insert(id.clone()){return Err("E_SCOPE: cyclic original source exception inheritance".into());}
        let result=if !self.units.contains_key(module){
            external_exception(module,symbol).ok_or_else(||format!("E_DEPENDENCY: actual source exception {module}.{symbol} is unavailable"))
        }else{
            let unit=self.units[module].bindings(module,self.cancel)?;
            if let Some((target,member))=unit.symbols.get(symbol).cloned(){
                let binding=self.resolve_source_exception(&target,&member,visited)?;
                self.used_modules.insert(module.to_owned());Ok(binding)
            }else if let Some(alias)=unit.checked_alias(module,symbol)?{
                let target=alias.target.to_owned();let binding=self.resolve_source_exception(module,&target,visited)?;
                self.used_modules.insert(module.to_owned());Ok(binding)
            }else if let Some(class)=unit.classes.get(symbol).copied().cloned(){
                // Inherit only a source-proven default exception constructor.
                // A custom __new__/__init__/__str__ or metaclass is actual
                // source behavior, not a string descriptor to guess.
                let simple=class["decorator_list"].as_array().is_some_and(|a|a.is_empty())&&class["keywords"].as_array().is_some_and(|a|a.is_empty())&&class["body"].as_array().is_some_and(|a|a.iter().all(|n|kind(n)=="Pass"||kind(n)=="Expr"&&kind(&n["value"])=="Constant"&&n["value"]["value"].is_string()||kind(n)=="Assign"&&literal(&n["value"])));
                let bases=class["bases"].as_array().filter(|a|a.len()==1).ok_or("E_SCOPE: source exception inheritance needs one exact default base")?;
                if !simple{return Err("E_SCOPE: source exception overrides its constructor/representation or module lifecycle".into());}
                let class_site=unit.declaration_sites.get(symbol).copied().ok_or("E_SCOPE: exact source exception declaration order")?;
                let root=if kind(&bases[0])=="Name"{bases[0]["id"].as_str()}else{attribute_path(&bases[0]).map(|(root,_)|root)};
                if root.and_then(|n|unit.declaration_sites.get(n)).is_some_and(|site|*site>=class_site){return Err("E_SCOPE: source exception base is not initialized before the subclass".into());}
                let parent=self.original_exception_node(&bases[0],module,&BTreeSet::new(),visited)?;
                let mut ancestors=vec![parent.constructor.clone()];ancestors.extend(parent.ancestors);
                let source=json!({"module":module,"symbol":symbol,"path":self.units[module].path,"sourceSha256":self.units[module].sha256,"definitionLine":class["lineno"],"definitionEndLine":class["end_lineno"],"defaultConstructorInheritedFrom":parent.constructor});
                self.used_modules.insert(module.to_owned());Ok(OriginalExceptionBinding{constructor:qualified(module,symbol),ancestors,source:Some(source)})
            }else if !unit.declarations.contains(symbol)&&builtin_exception(symbol){
                Ok(OriginalExceptionBinding{constructor:symbol.into(),ancestors:vec![],source:None})
            }else{Err(format!("E_SCOPE: original exception class {module}.{symbol} has unresolved source ownership"))}
        };
        visited.remove(&id);result
    }
    fn original_exception_node(&mut self,node:&Value,module:&str,locals:&BTreeSet<String>,visited:&mut BTreeSet<(String,String)>)->Result<OriginalExceptionBinding,String>{
        if kind(node)=="Name"{
            let name=identifier(&node["id"])?;
            if locals.contains(&name){return Err("E_SCOPE: dynamically rebound source exception constructor".into());}
            return self.resolve_source_exception(module,&name,visited);
        }
        let Some((target,symbol))=self.module_attribute(node,module,locals)?else{return Err("E_SCOPE: original exception class identity is unresolved".into());};
        self.resolve_source_exception(&target,&symbol,visited)
    }
    fn original_exception_identity(&mut self,node:&Value,module:&str,locals:&BTreeSet<String>)->Result<OriginalExceptionBinding,String>{
        self.original_exception_node(node,module,locals,&mut BTreeSet::new())
    }
    fn rewrite_exception_type(&mut self,node:&mut Value,module:&str,locals:&BTreeSet<String>,depth:usize)->Result<(),String>{
        if depth>256{return Err("E_RESOURCE: nested source exception type".into());}
        if node.is_null(){return Ok(());}
        if kind(node)=="Tuple"{for element in node["elts"].as_array_mut().ok_or("E_SYNTAX: source handler class tuple")?{self.rewrite_exception_type(element,module,locals,depth+1)?;}return Ok(());}
        let binding=self.original_exception_identity(node,module,locals)?;
        *node=binding.ast(node);Ok(())
    }
    fn rewrite_possible_exception_type(&mut self,node:&mut Value,module:&str,locals:&BTreeSet<String>,depth:usize)->Result<(),String>{
        if kind(node)=="Tuple"{for item in node["elts"].as_array_mut().ok_or("E_SYNTAX: source type identity tuple")?{self.rewrite_possible_exception_type(item,module,locals,depth+1)?;}return Ok(());}
        if matches!(kind(node),"Name"|"Attribute"){
            if let Ok(binding)=self.original_exception_identity(node,module,locals){*node=binding.ast(node);return Ok(());}
        }
        self.rewrite(node,module,locals,depth+1)
    }
    fn original_source_async_builtin(&mut self,module:&str,symbol:&str,seen:&mut BTreeSet<(String,String)>)->Result<Option<String>,String>{
        if !seen.insert((module.into(),symbol.into())){return Ok(None);}
        if module=="asyncio"&&!self.units.contains_key(module){return Ok(matches!(symbol,"sleep"|"create_task"|"ensure_future"|"gather"|"run"|"current_task").then(||symbol.to_owned()));}
        if module=="contextlib"&&!self.units.contains_key(module){return Ok(matches!(symbol,"asynccontextmanager"|"contextmanager").then(||symbol.to_owned()));}
        let Some(unit)=self.units.get(module)else{return Ok(None);};let bindings=unit.bindings(module,self.cancel)?;
        if bindings.functions.contains_key(symbol)||bindings.classes.contains_key(symbol)||bindings.constants.contains_key(symbol){return Ok(None);}
        let route=bindings.symbols.get(symbol).cloned().or_else(||bindings.aliases.get(symbol).map(|a|(module.to_owned(),a.target.to_owned())));
        let Some((target,member))=route else{return Ok(None);};let result=self.original_source_async_builtin(&target,&member,seen)?;if result.is_some(){self.used_modules.insert(module.into());}Ok(result)
    }
    fn original_async_ast(&self,source:&Value,symbol:&str)->Value{
        let mut value=json!({"_type":"Name","id":format!("__asterion_source_async_{symbol}"),"ctx":{"_type":"Load"},"_asterionSourceAsyncIdentity":{"module":if matches!(symbol,"asynccontextmanager"|"contextmanager"){"contextlib"}else{"asyncio"},"symbol":symbol,"isolatedVirtualLifecycleOnly":true}});
        for key in ["lineno","col_offset","end_lineno","end_col_offset"]{if let Some(v)=source.get(key){value[key]=v.clone();}}value
    }
    fn rewrite(
        &mut self,
        node: &mut Value,
        module: &str,
        locals: &BTreeSet<String>,
        depth: usize,
    ) -> Result<(), String> {
        if depth > 256 {
            return Err("E_RESOURCE: repository lexical linkage nesting".into());
        }
        if repository_module_state::marked(node)||kind(node)=="Global"&&node["_asterionSourceGlobalsResolved"]==true{return Ok(());}
        if kind(node) == "Constant" {return Ok(());}
        if kind(node)=="Attribute"&&matches!(node["ctx"]["_type"].as_str(),Some("Store"|"Del")){
            if let Some((target,symbol))=self.module_attribute(node,module,locals)?{let resolved=self.reference(&target,&symbol)?;if !resolved.stateful{return Err("E_SCOPE: source module attribute write requires an admitted live original value slot".into());}return self.load_constant(node,&resolved);}
        }
        if kind(node)=="Raise"{
            // Source-owned exceptional exits are never ambient exception
            // constructors. Preserve original class identity; only the
            // exact lexical argument expressions are linked as source work.
            if !node["cause"].is_null(){return Err("E_SCOPE: source exception chaining is unresolved".into());}
            if node["exc"].is_null(){return Ok(());}
            if kind(&node["exc"])=="Call"{
                let target=&node["exc"]["func"];
                let exception=self.original_exception_identity(target,module,locals)?;
                let target=exception.ast(target);
                node["exc"]["func"]=target;
                for key in ["args","keywords"]{self.rewrite(&mut node["exc"][key],module,locals,depth+1)?;}
                return Ok(());
            }
            if kind(&node["exc"])=="Name"&&node["exc"]["id"].as_str().is_some_and(|n|locals.contains(n)){return Ok(());}
            if matches!(kind(&node["exc"]),"Name"|"Attribute"){
                let exception=self.original_exception_identity(&node["exc"],module,locals)?;
                let function=exception.ast(&node["exc"]);
                node["exc"]=json!({"_type":"Call","func":function,"args":[],"keywords":[]});return Ok(());
            }
            return Err("E_SCOPE: source raise does not identify a declared exception or lexical exception value".into());
        }
        if kind(node)=="ExceptHandler"{
            self.rewrite_exception_type(&mut node["type"],module,locals,depth+1)?;
            let mut nested=locals.clone();if let Some(name)=node["name"].as_str(){nested.insert(name.into());}
            return self.rewrite(&mut node["body"],module,&nested,depth+1);
        }
        if matches!(kind(node),"Lambda"|"FunctionDef"|"AsyncFunctionDef") {
            for key in ["defaults", "kw_defaults"] {
                self.rewrite(&mut node["args"][key], module, locals, depth + 1)?;
            }
            if let Some(decorators)=node["decorator_list"].as_array_mut(){for decorator in decorators{self.rewrite(decorator,module,locals,depth+1)?;}}
            repository_module_state::mark_function_globals(self,module,node)?;
            let mut nested = locals.clone();
            collect_locals(node, &mut nested, true);
            return self.rewrite(&mut node["body"], module, &nested, depth + 1);
        }
        if matches!(kind(node), "ListComp" | "DictComp" | "GeneratorExp") {
            let mut nested = locals.clone();
            for generator in node["generators"]
                .as_array_mut()
                .ok_or("E_SYNTAX: repository comprehension")?
            {
                self.rewrite(&mut generator["iter"], module, &nested, depth + 1)?;
                add_target(&generator["target"], &mut nested);
                self.rewrite(&mut generator["ifs"], module, &nested, depth + 1)?;
            }
            for key in ["elt", "key", "value"] {
                if let Some(v) = node.get_mut(key) {
                    self.rewrite(v, module, &nested, depth + 1)?;
                }
            }
            return Ok(());
        }
        if kind(node)=="Compare"{
            self.rewrite_possible_exception_type(&mut node["left"],module,locals,depth+1)?;
            for right in node["comparators"].as_array_mut().ok_or("E_SYNTAX: original comparison")?{self.rewrite_possible_exception_type(right,module,locals,depth+1)?;}
            return Ok(());
        }
        if kind(node) == "Call" {
            if repository_module_state::marked(&node["func"]){for key in ["args","keywords"]{self.rewrite(&mut node[key],module,locals,depth+1)?;}return Ok(());}
            let unit = self.units[module].bindings(module, self.cancel)?;
            let builtin_isinstance=!locals.contains("isinstance")&&!unit.declarations.contains("isinstance");
            let target = if kind(&node["func"]) == "Name" {
                let id = node["func"]["id"]
                    .as_str()
                    .ok_or("E_SYNTAX: direct repository call")?;
                if locals.contains(id) {
                    None
                } else if unit.admitted_symbol(id) {
                    Some((module.to_owned(), id.to_owned()))
                } else if unit.declarations.contains(id) {
                    // A builtin is not a fallback for an explicit source
                    // binding that we could not admit.
                    return Err(format!("E_UNSUPPORTED: declared repository binding {module}.{id} is not an admitted callable"));
                } else {
                    None
                }
            } else {
                self.module_attribute(&node["func"], module, locals)?
            };
            if let Some((m, s)) = target {
                if let Some(symbol)=self.original_source_async_builtin(&m,&s,&mut BTreeSet::new())?{node["func"]=self.original_async_ast(&node["func"],&symbol);}
                else{let resolved = self.reference(&m, &s)?;
                 if resolved.stateful{self.load_constant(&mut node["func"],&resolved)?;}else{if resolved.constant {return Err("E_TYPE: original repository constant is not callable".into());}node["func"] = json!({"_type":"Name","id":qualified(&resolved.module,&resolved.symbol),"ctx":{"_type":"Load"}});}}
             }else if kind(&node["func"])=="Attribute"&&node["func"]["attr"].as_str().is_some_and(super::python_frontend::value_method_name){
                self.rewrite(&mut node["func"]["value"],module,locals,depth+1)?;
            }else if kind(&node["func"])!="Name"{
                // A returned/subscripted source callable may itself be
                // the callee. Resolve that actual original source value
                // before the frontend's closed callable dispatch.
                self.rewrite(&mut node["func"],module,locals,depth+1)?;
            }
            if kind(&node["func"])=="Name"&&node["func"]["id"]=="isinstance"&&builtin_isinstance{
                if let Some(args)=node["args"].as_array_mut().filter(|a|a.len()==2){
                    self.rewrite(&mut args[0],module,locals,depth+1)?;
                    self.rewrite_possible_exception_type(&mut args[1],module,locals,depth+1)?;
                    self.rewrite(&mut node["keywords"],module,locals,depth+1)?;
                    return Ok(());
                }
            }
            for key in ["args", "keywords"] {
                self.rewrite(&mut node[key], module, locals, depth + 1)?;
            }
            return Ok(());
        }
        if node["ctx"]["_type"] == "Load" {
            if let Some((module, symbol)) = self.module_attribute(node, module, locals)? {
                if let Some(symbol)=self.original_source_async_builtin(&module,&symbol,&mut BTreeSet::new())?{*node=self.original_async_ast(node,&symbol);return Ok(());}
                let resolved = self.reference(&module, &symbol)?;
                return self.load_constant(node, &resolved);
            }
        }
        if kind(node) == "Name" && node["ctx"]["_type"] == "Load" {
            let id = node["id"]
                .as_str()
                .ok_or("E_SYNTAX: repository source name")?
                .to_owned();
            if !locals.contains(&id) {
                let unit = self.units[module].bindings(module, self.cancel)?;
                if unit.admitted_symbol(&id) {
                    if let Some(symbol)=self.original_source_async_builtin(module,&id,&mut BTreeSet::new())?{*node=self.original_async_ast(node,&symbol);return Ok(());}
                    let resolved = self.reference(module, &id)?;
                    self.load_constant(node, &resolved)?;
                } else if unit.declarations.contains(&id) {
                    return Err(format!("E_UNSUPPORTED: declared repository binding {module}.{id} is not an admitted value"));
                }else if matches!(id.as_str(),"__name__"|"__package__"){let value=if id=="__name__"{module.to_owned()}else if self.units[module].is_package{module.to_owned()}else{module.rsplit_once('.').map(|(parent,_)|parent.to_owned()).unwrap_or_default()};*node=json!({"_type":"Constant","value":value});}
            }
            return Ok(());
        }
        match node {
            Value::Object(o) => {
                for n in o.values_mut() {
                    self.rewrite(n, module, locals, depth + 1)?;
                }
            }
            Value::Array(a) => {
                for n in a {
                    self.rewrite(n, module, locals, depth + 1)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}
/// Reconstruct declaration-time ordering for the reached source closure.
/// Imported dependencies precede the importing declaration, but a later
/// import does not move earlier declarations behind it. Unreached modules
/// and unrelated original module commands are not executed.
fn reached_definition_order(entry:&str,units:&BTreeMap<String,Unit>,used:&BTreeSet<String>,reached:&BTreeSet<String>,cancel:&AtomicBool)->Result<Vec<String>,String>{
 fn visit(module:&str,units:&BTreeMap<String,Unit>,used:&BTreeSet<String>,reached:&BTreeSet<String>,seen:&mut BTreeSet<String>,out:&mut Vec<String>,cancel:&AtomicBool)->Result<(),String>{
  if !used.contains(module)||seen.contains(module){return Ok(());}if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original definition ordering".into());}
  // Python loads admitted parent packages before a child module.
  for (index,_) in module.match_indices('.') {let parent=&module[..index];visit(parent,units,used,reached,seen,out,cancel)?;}
  if !seen.insert(module.into()){return Ok(());}
  let unit=units.get(module).ok_or("E_DEPENDENCY: reached definition source module")?;let _=unit.bindings(module,cancel)?;
  let syntax=if let Some(syntax)=unit.syntax{syntax}else{unit.native_syntax.get().ok_or("E_INTEGRITY: reached source syntax absent")?.as_ref().map_err(Clone::clone)?};
  for row in syntax["body"].as_array().ok_or("E_SYNTAX: original declaration body")?{match kind(row){
   "Import"=>for alias in row["names"].as_array().into_iter().flatten(){if let Some(target)=alias["name"].as_str(){visit(target,units,used,reached,seen,out,cancel)?;}},
   "ImportFrom"=>{let target=resolve_module(module,&unit.path,row["module"].as_str().unwrap_or(""),row["level"].as_u64().unwrap_or(0))?;visit(&target,units,used,reached,seen,out,cancel)?;for alias in row["names"].as_array().into_iter().flatten(){if let Some(member)=alias["name"].as_str(){let child=if target.is_empty(){member.to_owned()}else{format!("{target}.{member}")};visit(&child,units,used,reached,seen,out,cancel)?;}}},
   "FunctionDef"|"AsyncFunctionDef"=>if let Some(symbol)=row["name"].as_str(){let id=qualified(module,symbol);if reached.contains(&id){out.push(id);}},
   _=>{},
  }}
  Ok(())
 }
 let mut seen=BTreeSet::new();let mut out=vec![];visit(entry,units,used,reached,&mut seen,&mut out,cancel)?;for module in used{visit(module,units,used,reached,&mut seen,&mut out,cancel)?;}Ok(out)
}
fn source_module_events(entry:&str,linker:&Linker<'_,'_>,reached:&BTreeSet<String>)->Result<Vec<Value>,String>{
 fn visit(module:&str,linker:&Linker<'_,'_>,reached:&BTreeSet<String>,seen:&mut BTreeSet<String>,events:&mut Vec<Value>)->Result<(),String>{
  if !linker.used_modules.contains(module)||seen.contains(module){return Ok(());}if linker.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native source module initialization ordering".into());}
  for (index,_) in module.match_indices('.') {visit(&module[..index],linker,reached,seen,events)?;}
  if !seen.insert(module.into()){return Ok(());}
  let unit=&linker.units[module];let _=unit.bindings(module,linker.cancel)?;let syntax=if let Some(syntax)=unit.syntax{syntax}else{unit.native_syntax.get().ok_or("E_INTEGRITY: original initialization syntax absent")?.as_ref().map_err(Clone::clone)?};
  let prepared=linker.prepared_module_state.get(module);let mut by_site=BTreeMap::<usize,Vec<Value>>::new();for(site,statements)in prepared.into_iter().flatten(){by_site.entry(*site).or_default().extend(statements.iter().cloned());}
  for(site,row)in syntax["body"].as_array().ok_or("E_SYNTAX: module source initialization order")?.iter().enumerate(){match kind(row){
   "Import"=>for alias in row["names"].as_array().into_iter().flatten(){if let Some(target)=alias["name"].as_str(){visit(target,linker,reached,seen,events)?;}},
   "ImportFrom"=>{let target=resolve_module(module,&unit.path,row["module"].as_str().unwrap_or(""),row["level"].as_u64().unwrap_or(0))?;visit(&target,linker,reached,seen,events)?;for alias in row["names"].as_array().into_iter().flatten(){if let Some(member)=alias["name"].as_str(){let child=if target.is_empty(){member.to_owned()}else{format!("{target}.{member}")};visit(&child,linker,reached,seen,events)?;}}},
   "FunctionDef"|"AsyncFunctionDef"=>if let Some(symbol)=row["name"].as_str(){let id=qualified(module,symbol);if reached.contains(&id){events.push(json!({"kind":"definition","module":module,"symbol":id,"originalDeclarationSite":site}));}},
   _=>{},
  }
  if let Some(statements)=by_site.remove(&site){events.push(json!({"kind":"statement","module":module,"statements":statements,"originalDeclarationSite":site}));}}
  if !by_site.is_empty(){return Err("E_INTEGRITY: source initialization crossed original declaration site".into());}Ok(())
 }
 let mut seen=BTreeSet::new();let mut events=vec![];visit(entry,linker,reached,&mut seen,&mut events)?;for module in &linker.used_modules{visit(module,linker,reached,&mut seen,&mut events)?;}Ok(events)
}
fn shift_lines(node: &mut Value, lines: u64) {
    match node {
        Value::Object(o) => {
            for key in ["lineno", "end_lineno"] {
                if let Some(v) = o.get_mut(key) {
                    if let Some(n) = v.as_u64() {
                        *v = json!(n + lines);
                    }
                }
            }
            for v in o.values_mut() {
                shift_lines(v, lines);
            }
        }
        Value::Array(a) => {
            for v in a {
                shift_lines(v, lines)
            }
        }
        _ => {}
    }
}
#[path="go_source_semantics.rs"] mod go_source_semantics;
pub(crate) fn import(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    if request["entry"]["language"]=="go"{return go_source_semantics::import(request,cancel);}
    if request["entry"]["language"]=="rust"{return super::rust_repository::import(request,cancel);}
    if request["entry"]["language"]=="typescript"{return super::typescript_repository::import(request,cancel);}
    if matches!(request["entry"]["language"].as_str(),Some("c"|"cpp")){return crate::reasoning::source::c_values::import(request,cancel);}
    if request["entry"]["language"]=="java"{return crate::reasoning::source::java_values::import(request,cancel);}
    if request["entry"]["language"]=="kotlin"{return crate::reasoning::source::kotlin::import(request,cancel);}
    let snapshot = required(request, "snapshot")?;
    let repository = nonempty(snapshot, "repositoryId")?;
    let revision = nonempty(snapshot, "revision")?;
    let files = snapshot["files"]
        .as_array()
        .filter(|v| !v.is_empty())
        .ok_or("E_SOURCE: actual repository source units required")?;
    let memory = request["grant"]["memoryBytes"]
        .as_u64()
        .unwrap_or(256 << 20);
    if super::resident_bytes(snapshot)?.saturating_mul(8) > memory {
        return Err("E_RESOURCE: source snapshot linkage memory admission".into());
    }
    let mut units = BTreeMap::new();
    let mut paths = BTreeSet::new();
    let mut identity_only = BTreeMap::new();
    let native_syntax: Vec<OnceCell<Result<Value,String>>> = (0..files.len()).map(|_| OnceCell::new()).collect();
    let syntax_memory = Cell::new(memory.saturating_sub(super::resident_bytes(snapshot)?.saturating_mul(8)));
    for (row,parsed) in files.iter().zip(&native_syntax) {
        if cancel.load(Ordering::Acquire) {
            return Err("E_CANCELLED: repository source admission".into());
        }
        // Mixed-language and unmapped source units retain their exact
        // identity in the repository manifest without entering a Python
        // execution closure. An unmapped dependency must still fail closed.
        let implicit_module=if request["entry"]["language"]=="python"&&row.get("module").is_none_or(Value::is_null)&&row["language"].as_str().is_none_or(|l|l.eq_ignore_ascii_case("python")){
            row["path"].as_str().and_then(implicit_python_module)
        }else{None};
        if row.get("module").is_none_or(Value::is_null)&&implicit_module.is_none(){
            let path=nonempty(row,"path")?;
            if !path_ok(&path)||!paths.insert(path.clone()){return Err("E_SOURCE: duplicate or invalid original repository path".into());}
            let source=required(row,"source")?.as_str().ok_or("E_TYPE: exact repository source bytes")?;
            let sha=python_source::raw_digest(source);
            if row.get("sha256").is_some_and(|v|v!=&json!(sha)){return Err("E_REVISION: repository source digest mismatch".into());}
            identity_only.insert(path.clone(),json!({"path":path,"sourceSha256":sha,"module":Value::Null}));
            continue;
        }
        let (module, unit) = admit_unit(row,implicit_module,parsed,&syntax_memory)?;
        if !paths.insert(unit.path.clone()) || units.insert(module, unit).is_some() {
            return Err("E_SOURCE: duplicate original repository unit identity".into());
        }
    }
    let entry = required(request, "entry")?;
    // Every admitted Python unit already has one canonical module and
    // exact repository-relative path. Path-bound production callers,
    // generated shadow procedures and repair transport need not duplicate
    // the module spelling, but must resolve that same actual admitted unit.
    // No suffix lookup, inferred external import or host execution is added.
    let original_entry_module_from_exact_path=entry.get("module").is_none_or(Value::is_null)&&entry["language"]=="python";
    let original_module=if original_entry_module_from_exact_path{
        let path=nonempty(entry,"path")?;if !path_ok(&path){return Err("E_SCOPE: original Python entry path is invalid".into());}
        let mut candidates=units.iter().filter(|(_,unit)|unit.path==path).map(|(module,_)|module.clone());
        let Some(module)=candidates.next()else{return Err("E_DEPENDENCY: exact Python entry path has no admitted source module".into());};
        if candidates.next().is_some(){return Err("E_INTEGRITY: exact Python entry path has competing canonical modules".into());}module
    }else{nonempty(entry,"module")?};
    let original_symbol = nonempty(entry, "symbol")?;
    let original_entry_module=original_module.clone();
    let entry_definition = resolve_symbol(&units, &original_module, &original_symbol, cancel)?;
    if entry_definition.constant {
        return Err("E_TYPE: executable repository entry must be an owned function".into());
    }
    let ResolvedSymbol { module: entry_module, symbol: entry_symbol, route: entry_route, .. } = entry_definition;
    let entry_modules = entry_route.iter().map(|(module, _)| module.clone()).collect();
    let mut linker = Linker {
        units: &units,
        cancel,
        pending: VecDeque::from([(entry_module.clone(), entry_symbol.clone())]),
        routes: BTreeMap::from([((original_module, original_symbol.clone()), entry_route)]),
        used_modules: entry_modules,module_state_enabled:snapshot["nativeSourceResourceOverlay"]!=true,module_bindings:BTreeSet::new(),prepared_module_state:BTreeMap::new(),prepared_module_required:BTreeMap::new(),prepared_global_activation:BTreeSet::new(),
    };
    let mut reached: BTreeMap<String, (String, Value)> = BTreeMap::new();
    let mut source_symbols = Vec::new();
    loop {
        let Some((module,symbol))=linker.pending.pop_front()else{
            if linker.module_state_enabled{let next=linker.used_modules.iter().find(|module|linker.module_state_pending(module)).cloned();if let Some(module)=next{linker.prepare_module_state(&module)?;continue;}}
            break;
        };
        if cancel.load(Ordering::Acquire) {
            return Err(
                "E_CANCELLED: repository semantic linkage; no source or state was published".into(),
            );
        }
        let id = qualified(&module, &symbol);
        if let Some((prior, _)) = reached.get(&id) {
            if prior != &module {
                return Err(
                    "E_INVARIANT: distinct source modules collided in native symbol identity"
                        .into(),
                );
            }
            continue;
        }
        let bindings = units[&module].bindings(&module, cancel)?;
        let mut function = bindings.functions.get(&symbol).copied().cloned()
            .ok_or("E_DEPENDENCY: reached source function absent")?;
        // Default arguments are created in the defining module before
        // formal parameters or caller locals exist. Lower only source-pinned
        // immutable values; the shared Python signature binder owns call arity.
        let definition_site = bindings.declaration_sites[&symbol];
        for field in ["defaults", "kw_defaults"] {
            if let Some(defaults) = function["args"][field].as_array_mut() {
                for value in defaults { linker.definition_time_default(value, &module, definition_site, 0)?; }
            }
        }
        repository_module_state::mark_function_globals(&mut linker,&module,&mut function)?;
        let mut locals = BTreeSet::new();
        collect_locals(&function, &mut locals, true);
        if let Some(decorators)=function["decorator_list"].as_array_mut(){for decorator in decorators{linker.rewrite(decorator,&module,&BTreeSet::new(),0)?;}}
        linker.rewrite(&mut function["body"], &module, &locals, 0)?;
        function["name"] = json!(id);
        reached.insert(id.clone(), (module.clone(), function));
        linker.used_modules.insert(module.clone());
        source_symbols.push(json!({"module":module,"symbol":symbol,"qualifiedSymbol":id,"path":units[&module].path,"sourceSha256":units[&module].sha256}));
    }
    let mut joined = String::new();
    let mut line_offsets = BTreeMap::new();
    let mut byte_offsets = BTreeMap::new();
    let mut closure = Vec::new();
    let mut lines = 0u64;
    for module in &linker.used_modules {
        let unit = &units[module];
        line_offsets.insert(module.clone(), lines);
        byte_offsets.insert(module.clone(), joined.len());
        joined.push_str(unit.source);
        let terminated=unit.source.ends_with('\n')||unit.source.ends_with('\r');
        if !unit.source.ends_with('\n') {joined.push('\n');}
        lines += super::python_syntax::line_starts(unit.source).len().saturating_sub(1) as u64 + u64::from(!terminated);
        closure.push(json!({"module":module,"path":unit.path,"sourceSha256":unit.sha256}));
    }
    let dependency_routes = linker.routes.values().map(|route| {
        let definitions = route.iter().map(|(module, symbol)| {
            let unit = &units[module];
            let bindings = unit.bindings(module, cancel)?;
            let defined = bindings.functions.get(symbol).copied().or_else(|| bindings.constants.get(symbol).copied())
                .or_else(|| bindings.aliases.get(symbol).map(|alias|alias.declaration));
            Ok(json!({"module":module,"symbol":symbol,"path":unit.path,"sourceSha256":unit.sha256,
                "kind":if bindings.functions.contains_key(symbol){"function"}else if bindings.constants.contains_key(symbol){"literal-constant"}
                    else if bindings.aliases.contains_key(symbol){"static-binding-alias"}else{"import-alias"},
                "definitionLine":defined.and_then(|node|node.get("lineno")),
                "definitionEndLine":defined.and_then(|node|node.get("end_lineno"))}))
        }).collect::<Result<Vec<_>,String>>()?;
        Ok(json!({"route":definitions}))
    }).collect::<Result<Vec<_>,String>>()?;
    let source_module_bindings=linker.module_bindings.iter().map(|(module,symbol)|json!({"module":module,"symbol":symbol,"qualifiedBinding":qualified(module,symbol),"actualOriginalSourceBinding":true})).collect::<Vec<_>>();
    let source_module_initialization=if linker.module_state_enabled&&(!source_module_bindings.is_empty()||linker.prepared_module_state.values().any(|events|!events.is_empty())){source_module_events(&original_entry_module,&linker,&reached.keys().cloned().collect())?}else{vec![]};
    let source_definition_order=if reached.values().any(|(_,definition)|definition["decorator_list"].as_array().is_some_and(|a|!a.is_empty())||["defaults","kw_defaults"].iter().any(|field|definition["args"][*field].as_array().into_iter().flatten().any(|v|!v.is_null()&&!literal(v)))){reached_definition_order(&original_entry_module,&units,&linker.used_modules,&reached.keys().cloned().collect(),cancel)?}else{vec![]};
    let mut definitions = BTreeMap::new();
    for (id, (module, mut function)) in reached {
        shift_lines(&mut function, line_offsets[&module]);
        definitions.insert(id, function);
    }
    let linked = python_source::import(
        &json!({"source":joined,"sourcePath":"<exact-repository-closure>","definitions":definitions,"sourceDefinitionOrder":source_definition_order,"sourceModuleBindings":source_module_bindings,"sourceModuleInitialization":source_module_initialization,"entry":qualified(&entry_module,&entry_symbol),"nativeSourceResourceOverlay":snapshot["nativeSourceResourceOverlay"]==true&&original_symbol.starts_with("__asterion_owned_")}),
    )?;
    // Recover the exact original-module coordinates rather than treating
    // the synthetic joined closure as an editable file.
    let origin=&units[&entry_module];
    let base=byte_offsets[&entry_module] as u64;
    let mut original_binding=linked["binding"].clone();
    for key in ["definitionStartByte","expressionStartByte","expressionEndByte"]{
        let local=original_binding[key].as_u64().and_then(|v|v.checked_sub(base))
            .filter(|v|*v<=origin.source.len() as u64&&origin.source.is_char_boundary(*v as usize))
            .ok_or("E_INVARIANT: linked source span outside original defining unit")?;
        original_binding[key]=json!(local);
    }
    let start=original_binding["expressionStartByte"].as_u64().unwrap() as usize;
    let end=original_binding["expressionEndByte"].as_u64().unwrap() as usize;
    if start>end||original_binding["originalExpression"]!=origin.source[start..end]{return Err("E_INVARIANT: linked expression differs from original defining module".into());}
    original_binding["entry"]=json!(entry_symbol);original_binding["sourcePath"]=json!(origin.path);
    original_binding["module"]=json!(entry_module);original_binding["sourceSha256"]=json!(origin.sha256);
    original_binding["parserAuthority"]=json!(if origin.syntax.is_none(){"native RustPython syntax from exact original bytes"}else{"supplied host syntax"});
    if original_binding["originalDeclaredValueSignature"].is_null()&&origin.syntax.is_none(){
        let original_scope=origin.bindings(&entry_module,cancel)?;
        if let Some(definition)=original_scope.functions.get(&entry_symbol){let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20)/8;
            if let Some(inferred)=super::source_projection::python_inferred_signature(definition,memory,cancel)?{
                original_binding["inputProjection"]=inferred["inputProjection"].clone();
                original_binding["actualOriginalSourceInferredValueSignature"]=inferred;
                original_binding["actualInferredSourceValueDomainIsProspectiveProbeOnly"]=json!(true);
            }
        }
    }
    let semantics = analysis::analyze_program(&linked["program"], request.get("inputTypes"))?;
    let mut supplied = units
        .iter()
        .map(|(module, unit)| json!({"module":module,"path":unit.path,"sourceSha256":unit.sha256}))
        .collect::<Vec<_>>();
    supplied.extend(identity_only.values().cloned());
    let identity =
        json!({"repositoryId":repository,"revision":revision,"sourceUnits":supplied,"entry":entry});
    let closure_identity = json!({"repositoryId":repository,"revision":revision,"sourceClosure":closure,"entry":entry});
    Ok(
        json!({"state":"linked","schema":"asterion.control.repository-semantics/1","repositoryId":repository,"revision":revision,
        "snapshotDigest":digest("control.engineering.repository-snapshot",&identity)?,"closureDigest":digest("control.engineering.repository-closure",&closure_identity)?,"sourceUnits":supplied,"entry":entry,"sourceClosure":closure,"resolvedSymbols":source_symbols,"dependencyRoutes":dependency_routes,"binding":linked["binding"],"originalEntryBinding":original_binding,
        "providedSourceUnits":files.len(),"identityOnlySourceUnits":identity_only.len(),"semanticallyReachedSourceUnits":linker.used_modules.len(),
        "semanticallyBoundSourceUnits":units.values().filter(|unit|unit.linked.get().is_some()).count(),"program":linked["program"],"programDigest":linked["binding"]["programDigest"],"semantics":semantics,
        "parserAuthority":if linker.used_modules.iter().all(|module|units[module].syntax.is_none()) {"native RustPython syntax from exact reached source bytes; native lexical linkage and lowering"} else {"native or supplied host syntax; native lexical linkage and lowering"},
        "nativeParsedSourceUnits":units.values().filter(|u|matches!(u.native_syntax.get(),Some(Ok(_)))).count(),
        "repositoryIdentityAuthenticatedByThisOperation":false,"actualOriginalEntryModuleDerivedFromExactAdmittedPath":original_entry_module_from_exact_path,"ambientModuleCodeExecuted":false,"publicationAuthorized":false,"generalRepositoryComprehension":false,
        "qualificationScope":"executable semantics of the admitted pure function closure across exact source units",
        "limitations":["module initialization and external effects are not executed","unavailable or unsupported reached dependencies remain explicit errors","snapshot units outside the reached closure are identity-checked, not semantically interpreted","only reached function bodies and literal original globals receive semantic lowering","snapshot discovery and authorization remain host responsibilities"]}),
    )
}

/// Resumable structural indexing of the complete *supplied* repository
/// snapshot. Original source acquisition and repository authorization remain
/// host-owned. This uses the same native source parser as executable linkage;
/// the index never runs module initialization or guesses missing dependencies.
#[derive(Clone,Debug,serde::Serialize,serde::Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct RepositoryIndex {
    schema:String,
    repository_id:String,
    revision:String,
    snapshot_digest:String,
    manifest:Vec<Value>,
    cursor:usize,
    units:Vec<Value>,
    link_cursor:usize,
    links:Vec<Value>,
    work:u64,
    #[serde(default)] structural_profile:u8,
    #[serde(default)] prior_legacy_work:u64,
    #[serde(default)] kotlin_reindex:Vec<usize>,
    #[serde(default)] reindexed_units:u64,
    #[serde(default)] record_cursor:usize,
    #[serde(default)] xml_reindexed_units:u64,
    #[serde(default)] gradle_reindexed_units:u64,
    #[serde(default)] java_reindexed_units:u64,
    #[serde(default)] actual_source_revision_delta:Value,
    #[serde(default)] other_delta_reindexed_units:u64,
}
fn source_language(path:&str)->&str{
    match path.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str(){
        "py"|"pyw"=>"python","rs"=>"rust","go"=>"go","java"=>"java","kt"|"kts"=>"kotlin",
        "c"|"h"=>"c","cc"|"cpp"|"cxx"|"hpp"|"hh"|"hxx"=>"cpp","cs"=>"csharp",
        "js"|"mjs"|"cjs"=>"javascript","ts"|"tsx"|"mts"|"cts"=>"typescript","xml"=>"xml","gradle"=>"groovy",_=>"unresolved",
    }
}
fn index_links(unit:&Value,gradle_available:bool)->impl Iterator<Item=(&'static str,&Value)>{
    unit["calls"].as_array().into_iter().flatten().map(|r|("call-site",r))
        .chain(unit["dependencies"].as_array().into_iter().flatten().map(|r|("import",r)))
        .chain(unit["file"]["gradleStructure"]["declarations"].as_array().into_iter().flatten()
            .filter(|r|r["kind"]=="included-project"||r["kind"]=="dependency"&&r["dependency"]["kind"]=="project").map(|r|("gradle-project-link",r)))
        .chain(unit["file"]["androidXml"]["references"].as_array().into_iter().flatten().map(|r|("android-xml-link",r)))
        .chain(unit["file"]["kotlinTypeReferences"].as_array().into_iter().flatten().map(|r|("kotlin-type-reference",r)))
        .chain((gradle_available&&unit["status"]=="indexed"&&matches!(unit["language"].as_str(),Some("kotlin"|"java"|"c"|"cpp"|"xml"))&&!unit["file"]["gradleStructure"].is_object()).then_some(("gradle-source-owner",&unit["file"])).into_iter())
}
fn indexed_import(manifest:&[Value],row:&Value,unit:&Value,java:&crate::reasoning::source::JavaSourceIndex,kotlin:&crate::reasoning::source::kotlin::KotlinSourceIndex)->Value{
    let mut candidates=BTreeSet::new();
    if unit["language"]=="python"{
        let current=unit["module"].as_str();let specified=row["module"].as_str().unwrap_or("");
        let level=row["relativeLevel"].as_u64().unwrap_or(0);
        let base=if level==0{Some(specified.to_owned())}else{
            current.and_then(|m|resolve_module(m,unit["path"].as_str().unwrap_or(""),specified,level).ok())
        };
        if let Some(base)=base{
            let child=row["importedName"].as_str().filter(|s|*s!="*").map(|name|if base.is_empty(){name.to_owned()}else{format!("{base}.{name}")});
            for file in manifest{
                if file["module"].as_str().is_some_and(|m|m==base||child.as_deref()==Some(m)){
                    if let Some(path)=file["path"].as_str(){candidates.insert(path.to_owned());}
                }
            }
        }
    }else if unit["language"]=="java"{candidates=java.import_paths(row);}else if unit["language"]=="kotlin"{candidates=kotlin.import_paths(row);}
    json!({"kind":"import","path":row["path"],"line":row["line"],"target":row["target"],
        "candidateSourcePaths":candidates,"resolution":if candidates.is_empty(){"unresolved"}else if candidates.len()==1{"source-candidate"}else{"ambiguous"},
        "runtimeBindingEstablished":false})
}
/// Shared exact identity of an original retained source index. A trusted
/// host may reuse its already-completed index without reparsing every source
/// unit. All byte digests, paths, languages and modules are independently
/// reproduced from the actual current snapshot.
pub(super) fn snapshot_index_identity<'a>(snapshot:&'a Value,cancel:&AtomicBool)->Result<(BTreeMap<String,&'a Value>,Vec<Value>,String),String>{
    let repository_id=nonempty(snapshot,"repositoryId")?;
    let revision=nonempty(snapshot,"revision")?;
    let files=snapshot["files"].as_array().filter(|v|!v.is_empty()).ok_or("E_SOURCE: supplied repository source units required")?;
    let mut ordered=BTreeMap::new();let mut modules=BTreeSet::new();
    for row in files{
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: repository snapshot admission".into());}
        let path=nonempty(row,"path")?;
        if !path_ok(&path)||ordered.insert(path.clone(),row).is_some(){return Err("E_SOURCE: distinct canonical repository paths required".into());}
        if let Some(module)=row.get("module").filter(|v|!v.is_null()){
            let name=module.as_str().filter(|m|module_name(m)).ok_or("E_SOURCE: explicit valid repository module identity")?;
            if !modules.insert(name.to_owned()){return Err("E_SOURCE: duplicate module identity".into());}
        }
    }
    let mut manifest=Vec::new();
    for (path,row) in &ordered{
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: repository snapshot identity".into());}
        let source=row["source"].as_str().ok_or("E_TYPE: exact repository text source")?;
        let sha=python_source::raw_digest(source);
        if row.get("sha256").is_some_and(|v|v!=&json!(sha)){return Err("E_REVISION: repository source digest mismatch".into());}
        let language=row["language"].as_str().map(str::to_ascii_lowercase).unwrap_or_else(||source_language(path).to_owned());
        manifest.push(json!({"path":path,"module":row.get("module"),"language":language,"sourceSha256":sha,"bytes":source.len()}));
    }
    let snapshot_digest=digest("control.engineering.repository-index",&json!({"repositoryId":repository_id,"revision":revision,"files":manifest}))?;
    Ok((ordered,manifest,snapshot_digest))
}
pub(super) fn validate_completed_index(snapshot:&Value,index:&Value,cancel:&AtomicBool)->Result<(),String>{
    let(_,manifest,pin)=snapshot_index_identity(snapshot,cancel)?;
    if index["state"]!="indexed"||index["complete"]!=true||index["repositoryId"]!=snapshot["repositoryId"]||index["revision"]!=snapshot["revision"]||
        index["snapshotDigest"]!=pin||index["sourceManifest"]!=json!(manifest){return Err("E_REVISION: reviewed source index identity changed".into());}
    let units=index["units"].as_array().ok_or("E_SOURCE: completed original source index units")?;
    if units.len()!=manifest.len()||units.iter().zip(&manifest).any(|(unit,pin)|unit["path"]!=pin["path"]||unit["sourceSha256"]!=pin["sourceSha256"]||unit["language"]!=pin["language"]||unit["module"]!=pin["module"]){return Err("E_REVISION: reviewed source index unit ownership changed".into());}
    Ok(())
}
pub(crate) fn index(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let snapshot=required(request,"snapshot")?;
    let repository_id=nonempty(snapshot,"repositoryId")?;
    let revision=nonempty(snapshot,"revision")?;
    let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
    let work_grant=request["grant"]["work"].as_u64().unwrap_or(32);
    if memory==0||work_grant==0{return Err("E_RESOURCE: positive repository index grants required".into());}
    let snapshot_bytes=super::resident_bytes(snapshot)?.saturating_mul(4);
    if snapshot_bytes>memory{return Err("E_RESOURCE: repository index input memory admission".into());}
    let (ordered,manifest,snapshot_digest)=snapshot_index_identity(snapshot,cancel)?;
    let mut state=if let Some(cp)=request.get("checkpoint"){
        if cp["digest"]!=digest("control.engineering.repository-index-checkpoint",&cp["state"])?{return Err("E_INTEGRITY: repository index checkpoint".into());}
        let mut state:RepositoryIndex=serde_json::from_value(cp["state"].clone()).map_err(|e|format!("E_CHECKPOINT: repository index: {e}"))?;
        let gradle_available_before=state.units.iter().any(|unit|unit["file"]["gradleStructure"]["kind"]=="settings");
        // Preserve exact legacy source pins across static configuration
        // classification improvements. No source bytes are replaced.
        let mut legacy_manifest=manifest.clone();
        for row in &mut legacy_manifest{let path=row["path"].as_str().unwrap_or("");let old_xml=state.structural_profile<=10&&row["language"]=="xml";let old_gradle=state.structural_profile<=11&&row["language"]=="groovy";if (old_xml||old_gradle)&&ordered[path]["language"].as_str().is_none(){row["language"]=json!("unresolved");}}
        let migrated_language=state.structural_profile<=11&&state.manifest!=manifest&&state.manifest==legacy_manifest&&state.snapshot_digest==digest("control.engineering.repository-index",&json!({"repositoryId":repository_id,"revision":revision,"files":legacy_manifest}))?;
        if state.schema!="asterion.control.repository-index/1"||(!migrated_language&&(state.snapshot_digest!=snapshot_digest||state.manifest!=manifest))
            ||state.repository_id!=repository_id||state.revision!=revision||state.cursor>manifest.len()
            ||state.units.len()!=state.cursor||state.links.len()!=state.link_cursor
            ||state.work!=(state.cursor.saturating_add(state.link_cursor).saturating_add(state.record_cursor) as u64).saturating_add(state.reindexed_units)
            ||state.record_cursor>state.units.len()||(state.cursor<manifest.len()&&state.record_cursor!=0)||state.kotlin_reindex.windows(2).any(|pair|pair[0]>=pair[1])||state.kotlin_reindex.iter().any(|&i|i>=state.cursor)
            ||state.units.iter().zip(&state.manifest).any(|(unit,pin)|unit["path"]!=pin["path"]||unit["sourceSha256"]!=pin["sourceSha256"]||unit["language"]!=pin["language"]||unit["module"]!=pin["module"])
            ||state.link_cursor>state.units.iter().map(|u|index_links(u,gradle_available_before).count()).sum::<usize>()
            ||(state.cursor<manifest.len()&&state.link_cursor!=0){
            return Err("E_REVISION: repository index continuation inputs changed".into());
        }
        if matches!(state.structural_profile,0|2){
            // Old Java/other lexical indexes used line/name symbol IDs and
            // omitted namespaces. Retain the exact source pin; explicitly
            // rebuild incompatible graph work rather than join two profiles.
            if state.units.iter().any(|unit|if state.structural_profile==0{!matches!(unit["language"].as_str(),Some("python"|"rust"))}else{unit["language"]=="java"}){
                state.prior_legacy_work=state.prior_legacy_work.saturating_add(state.work);state.cursor=0;state.link_cursor=0;state.units.clear();state.links.clear();state.work=0;state.kotlin_reindex.clear();state.reindexed_units=0;state.xml_reindexed_units=0;state.gradle_reindexed_units=0;state.java_reindexed_units=0;
            }
            state.structural_profile=3;
        }
        if state.structural_profile==3{
            state.kotlin_reindex=state.units.iter().enumerate().filter(|(_,unit)|unit["language"]=="kotlin"&&unit["file"]["kotlinSemanticProfile"]!=2).map(|(i,_)|i).collect();
            if !state.kotlin_reindex.is_empty(){state.prior_legacy_work=state.prior_legacy_work.saturating_add(state.link_cursor as u64);state.work=state.work.saturating_sub(state.link_cursor as u64);state.link_cursor=0;state.links.clear();}
            state.structural_profile=4;
        }
        if state.structural_profile==4{
            // The new Gradle linkage pass changes only source candidates.
            // Retain every admitted unit and the actual reindex cursor.
            let stale_gradle=state.units.iter().enumerate().filter(|(_,u)|u["file"]["gradleStructure"].is_object()&&u["file"]["gradleStructure"]["schema"]!="asterion.control.gradle-kotlin-declarations/2").map(|(i,_)|i).collect::<Vec<_>>();
            if !stale_gradle.is_empty(){
                state.kotlin_reindex.extend(stale_gradle);state.kotlin_reindex.sort_unstable();state.kotlin_reindex.dedup();
            }
            if state.units.iter().any(|u|u["file"]["gradleStructure"].is_object())||!state.kotlin_reindex.is_empty(){
                state.prior_legacy_work=state.prior_legacy_work.saturating_add(state.link_cursor as u64);
                state.work=state.work.saturating_sub(state.link_cursor as u64);state.link_cursor=0;state.links.clear();
            }
            state.structural_profile=5;
        }
        if state.structural_profile==5{
            let stale=state.units.iter().enumerate().filter(|(_,u)|u["language"]=="kotlin"&&u["file"]["kotlinSemanticProfile"]!=3).map(|(i,_)|i).collect::<Vec<_>>();
            state.kotlin_reindex.extend(stale);state.kotlin_reindex.sort_unstable();state.kotlin_reindex.dedup();
            if !state.kotlin_reindex.is_empty(){state.prior_legacy_work=state.prior_legacy_work.saturating_add(state.link_cursor as u64);state.work=state.work.saturating_sub(state.link_cursor as u64);state.link_cursor=0;state.links.clear();}
            state.structural_profile=6;
        }
        if state.structural_profile==6{
            let stale=state.units.iter().enumerate().filter(|(_,u)|u["language"]=="kotlin"&&u["file"]["kotlinSemanticProfile"]!=4).map(|(i,_)|i).collect::<Vec<_>>();
            state.kotlin_reindex.extend(stale);state.kotlin_reindex.sort_unstable();state.kotlin_reindex.dedup();
            if !state.kotlin_reindex.is_empty(){state.prior_legacy_work=state.prior_legacy_work.saturating_add(state.link_cursor as u64);state.work=state.work.saturating_sub(state.link_cursor as u64);state.link_cursor=0;state.links.clear();}
            state.structural_profile=7;
        }
        if state.structural_profile==7{
            if state.units.iter().any(|u|u["file"]["gradleStructure"]["kind"]=="settings"){
                state.prior_legacy_work=state.prior_legacy_work.saturating_add(state.link_cursor as u64);state.work=state.work.saturating_sub(state.link_cursor as u64);state.link_cursor=0;state.links.clear();
            }state.structural_profile=8;
        }
        if state.structural_profile==8{
            let stale=state.units.iter().enumerate().filter(|(_,u)|u["language"]=="kotlin"&&u["file"]["kotlinSemanticProfile"]!=5).map(|(i,_)|i).collect::<Vec<_>>();
            state.kotlin_reindex.extend(stale);state.kotlin_reindex.sort_unstable();state.kotlin_reindex.dedup();
            if !state.kotlin_reindex.is_empty(){state.prior_legacy_work=state.prior_legacy_work.saturating_add(state.link_cursor as u64);state.work=state.work.saturating_sub(state.link_cursor as u64);state.link_cursor=0;state.links.clear();}
            state.structural_profile=9;
        }
        if state.structural_profile==9{
            let stale=state.units.iter().enumerate().filter(|(_,u)|u["language"]=="kotlin"&&u["file"]["kotlinSemanticProfile"]!=6).map(|(i,_)|i).collect::<Vec<_>>();
            state.kotlin_reindex.extend(stale);state.kotlin_reindex.sort_unstable();state.kotlin_reindex.dedup();
            if !state.kotlin_reindex.is_empty(){state.prior_legacy_work=state.prior_legacy_work.saturating_add(state.link_cursor as u64);state.work=state.work.saturating_sub(state.link_cursor as u64);state.link_cursor=0;state.links.clear();}
            state.structural_profile=10;
        }
        if state.structural_profile==10{
            if migrated_language{state.manifest=manifest.clone();state.snapshot_digest=snapshot_digest.clone();for(i,unit)in state.units.iter_mut().enumerate(){if state.manifest[i]["language"]=="xml"{unit["language"]=json!("xml");}}}
            let stale=state.units.iter().enumerate().filter(|(_,u)|u["language"]=="xml"&&!u["file"]["androidXml"].is_object()).map(|(i,_)|i).collect::<Vec<_>>();
            state.kotlin_reindex.extend(stale);state.kotlin_reindex.sort_unstable();state.kotlin_reindex.dedup();
            if !state.kotlin_reindex.is_empty(){state.prior_legacy_work=state.prior_legacy_work.saturating_add(state.link_cursor as u64);state.work=state.work.saturating_sub(state.link_cursor as u64);state.link_cursor=0;state.links.clear();}
            state.structural_profile=11;
        }
        if state.structural_profile==11{
            if migrated_language{state.manifest=manifest.clone();state.snapshot_digest=snapshot_digest.clone();for(i,unit)in state.units.iter_mut().enumerate(){if state.manifest[i]["language"]=="groovy"{unit["language"]=json!("groovy");}}}
            let stale=state.units.iter().enumerate().filter(|(_,u)|u["language"]=="groovy"&&!u["file"]["gradleStructure"].is_object()).map(|(i,_)|i).collect::<Vec<_>>();
            state.kotlin_reindex.extend(stale);state.kotlin_reindex.sort_unstable();state.kotlin_reindex.dedup();
            if !state.kotlin_reindex.is_empty(){state.prior_legacy_work=state.prior_legacy_work.saturating_add(state.link_cursor as u64);state.work=state.work.saturating_sub(state.link_cursor as u64);state.link_cursor=0;state.links.clear();}
            state.structural_profile=12;
        }
        if state.structural_profile==12{
            let stale=state.units.iter().enumerate().filter(|(_,u)|u["language"]=="kotlin"&&u["file"]["kotlinSemanticProfile"]!=7).map(|(i,_)|i).collect::<Vec<_>>();
            state.kotlin_reindex.extend(stale);state.kotlin_reindex.sort_unstable();state.kotlin_reindex.dedup();
            if !state.kotlin_reindex.is_empty(){state.prior_legacy_work=state.prior_legacy_work.saturating_add(state.link_cursor as u64);state.work=state.work.saturating_sub(state.link_cursor as u64);state.link_cursor=0;state.links.clear();}
            state.structural_profile=13;
        }
        if state.structural_profile==13{
            let stale=state.units.iter().enumerate().filter(|(_,u)|u["language"]=="java"&&(u["file"]["javaValueProfile"]!=2||u["file"]["javaApiProfile"]!=1)).map(|(i,_)|i).collect::<Vec<_>>();
            state.kotlin_reindex.extend(stale);state.kotlin_reindex.sort_unstable();state.kotlin_reindex.dedup();
            if !state.kotlin_reindex.is_empty(){state.prior_legacy_work=state.prior_legacy_work.saturating_add(state.link_cursor as u64);state.work=state.work.saturating_sub(state.link_cursor as u64);state.link_cursor=0;state.links.clear();}
            state.structural_profile=14;
        }else if state.structural_profile!=14{return Err("E_REVISION: unsupported repository structural index profile".into());}
        state
    }else{RepositoryIndex{schema:"asterion.control.repository-index/1".into(),repository_id,revision,snapshot_digest,manifest,cursor:0,units:vec![],link_cursor:0,links:vec![],work:0,structural_profile:14,prior_legacy_work:0,kotlin_reindex:vec![],reindexed_units:0,record_cursor:0,xml_reindexed_units:0,gradle_reindexed_units:0,java_reindexed_units:0,actual_source_revision_delta:Value::Null,other_delta_reindexed_units:0}};
    let start=state.work;let reindexed_before=state.reindexed_units;let mut blocker=Value::Null;
    let mut resident=super::resident_bytes(&serde_json::to_value(&state).map_err(|e|e.to_string())?)?.saturating_mul(4).saturating_add(snapshot_bytes);
    // Only the incompatible Kotlin units are reacquired; previously
    // observed Python/Rust/Java and other unit graphs remain untouched.
    while state.work-start<work_grant&&!state.kotlin_reindex.is_empty(){
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
        let idx=state.kotlin_reindex[0];let pin=&state.manifest[idx];let path=pin["path"].as_str().unwrap();let language=pin["language"].as_str().unwrap();let source=ordered[path]["source"].as_str().unwrap();let available=memory.saturating_sub(resident);
        if (source.len()as u64).saturating_mul(64)>available{blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add((source.len()as u64).saturating_mul(64))});break;}
        let result=if language=="go"{go_source_semantics::analyze(path,source,&state.revision,cancel)}else{crate::reasoning::execute_cancelable(&json!({"operation":"reasoning.analyze_source","files":[{"path":path,"source":source,"language":language,"revision":state.revision}],"memory_bytes":available}),cancel)};
        let unit=match result{Ok(result)=>{let file=&result["files"][0];if file["source_sha256"]!=pin["sourceSha256"]||file["path"]!=pin["path"]{return Err("E_INTEGRITY: Structural reindex source receipt changed".into());}
            json!({"path":path,"module":pin["module"],"language":language,"sourceSha256":pin["sourceSha256"],"status":"indexed","file":file,"calls":result["calls"],"dependencies":result["dependencies"]})},
            Err(e) if e.starts_with("E_CANCELLED:")=>{blocker=json!({"kind":"interrupted"});break;},Err(e) if e.starts_with("E_RESOURCE:")=>{blocker=json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":e});break;},
            Err(e)=>json!({"path":path,"module":pin["module"],"language":language,"sourceSha256":pin["sourceSha256"],"status":"unresolved","detail":e,"calls":[],"dependencies":[]})};
        let retained=super::resident_bytes(&unit)?.saturating_mul(4);if retained>available{blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(retained)});break;}
        resident=resident.saturating_sub(super::resident_bytes(&state.units[idx])?.saturating_mul(4)).saturating_add(retained);state.units[idx]=unit;state.kotlin_reindex.remove(0);if language=="xml"{state.xml_reindexed_units=state.xml_reindexed_units.checked_add(1).ok_or("E_RESOURCE: XML reindex count")?;}else if language=="groovy"{state.gradle_reindexed_units=state.gradle_reindexed_units.checked_add(1).ok_or("E_RESOURCE: Gradle reindex count")?;}else if language=="java"{state.java_reindexed_units=state.java_reindexed_units.checked_add(1).ok_or("E_RESOURCE: Java reindex count")?;}else if language!="kotlin"&&!state.actual_source_revision_delta.is_null(){state.other_delta_reindexed_units=state.other_delta_reindexed_units.checked_add(1).ok_or("E_RESOURCE: source delta unit reindex count")?;}state.reindexed_units=state.reindexed_units.checked_add(1).ok_or("E_RESOURCE: Kotlin reindex count")?;state.work=state.work.checked_add(1).ok_or("E_RESOURCE: repository index work counter")?;
    }
    while blocker.is_null()&&state.kotlin_reindex.is_empty()&&state.work-start<work_grant&&state.cursor<state.manifest.len(){
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
        let pin=&state.manifest[state.cursor];let path=pin["path"].as_str().unwrap();let language=pin["language"].as_str().unwrap();
        let source=ordered[path]["source"].as_str().unwrap();
        let available=memory.saturating_sub(resident);
        if (source.len() as u64).saturating_mul(64)>available{blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add((source.len() as u64).saturating_mul(64))});break;}
        let inspected=if language=="go"{go_source_semantics::analyze(path,source,&state.revision,cancel)}else{crate::reasoning::execute_cancelable(&json!({"operation":"reasoning.analyze_source","files":[{"path":path,"source":source,"language":language,"revision":state.revision}],"memory_bytes":available}),cancel)};
        let unit=match inspected{
            Ok(result)=>{
                let file=&result["files"][0];if file["source_sha256"]!=pin["sourceSha256"]||file["path"]!=pin["path"]{return Err("E_INTEGRITY: source index receipt mismatch".into());}
                json!({"path":path,"module":pin["module"],"language":language,"sourceSha256":pin["sourceSha256"],"status":"indexed","file":file,"calls":result["calls"],"dependencies":result["dependencies"]})
            },
            Err(e) if e.starts_with("E_CANCELLED")=>{blocker=json!({"kind":"interrupted"});break;},
            Err(e) if e.starts_with("E_RESOURCE")=>{blocker=json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":e});break;},
            Err(e)=>json!({"path":path,"module":pin["module"],"language":language,"sourceSha256":pin["sourceSha256"],"status":"unresolved","detail":e,"calls":[],"dependencies":[]}),
        };
        let retained=super::resident_bytes(&unit)?.saturating_mul(4);
        if retained>available{blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(retained)});break;}
        resident=resident.saturating_add(retained);state.units.push(unit);state.cursor+=1;state.work=state.work.checked_add(1).ok_or("E_RESOURCE: repository index work counter")?;
    }
    let record_work=if state.units.iter().any(|u|u["file"]["kotlinDataClasses"].as_array().is_some_and(|rows|!rows.is_empty())){state.units.len()}else{0};
    if blocker.is_null()&&state.kotlin_reindex.is_empty()&&state.cursor==state.manifest.len()&&state.record_cursor<record_work&&state.work-start<work_grant{
        let catalog_bytes=state.units.iter().try_fold(0u64,|sum,u|Ok::<u64,String>(sum.saturating_add(super::resident_bytes(&u["file"]["kotlinDataClasses"])?.saturating_mul(8))))?;
        if resident.saturating_add(catalog_bytes)>memory{blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(catalog_bytes)});}
        else{
            let catalog=crate::reasoning::source::kotlin::RecordIndex::new(&state.units)?;
            while state.record_cursor<record_work&&state.work-start<work_grant{
                if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
                let before=super::resident_bytes(&state.units[state.record_cursor])?.saturating_mul(4);
                if resident.saturating_add(catalog_bytes).saturating_add(before)>memory{blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(catalog_bytes).saturating_add(before)});break;}
                let mut unit=state.units[state.record_cursor].clone();match catalog.qualify(&mut unit,cancel){Ok(())=>{},Err(e) if e.starts_with("E_CANCELLED")=>{blocker=json!({"kind":"interrupted"});break;},Err(e)=>return Err(e)}
                let after=super::resident_bytes(&unit)?.saturating_mul(4);
                if resident.saturating_add(catalog_bytes).saturating_add(after)>memory{blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(catalog_bytes).saturating_add(after)});break;}
                resident=resident.saturating_sub(before).saturating_add(after);state.units[state.record_cursor]=unit;state.record_cursor+=1;state.work=state.work.checked_add(1).ok_or("E_RESOURCE: repository record index work")?;
            }
        }
    }
    let gradle_available=state.units.iter().any(|unit|unit["file"]["gradleStructure"]["kind"]=="settings");
    let total_links=state.units.iter().map(|unit|index_links(unit,gradle_available).count()).sum::<usize>();
    let java_bytes=state.units.iter().filter(|u|u["language"]=="java"||u["language"]=="kotlin").try_fold(0u64,|sum,u|Ok::<u64,String>(sum.saturating_add(super::resident_bytes(&u["file"][if u["language"]=="java"{"javaNamespace"}else{"kotlinNamespace"}])?.saturating_mul(4)).saturating_add((u["file"]["symbols"].as_array().map_or(0,Vec::len)as u64).saturating_mul(768))))?;
    let gradle_bytes=state.units.iter().filter(|u|u["file"]["gradleStructure"].is_object()).try_fold(0u64,|sum,u|Ok::<u64,String>(sum.saturating_add(super::resident_bytes(&u["file"]["gradleStructure"])?.saturating_mul(4))))?;
    let xml_bytes=state.units.iter().filter(|u|u["file"]["androidXml"].is_object()).try_fold(0u64,|sum,u|Ok::<u64,String>(sum.saturating_add(super::resident_bytes(&u["file"]["androidXml"])?.saturating_mul(4))))?;
    let index_bytes=xml_bytes.saturating_add((total_links as u64).saturating_mul(40)).saturating_add(gradle_bytes).saturating_add(state.units.iter()
        .map(|unit|unit["file"]["symbols"].as_array().map_or(0,Vec::len) as u64)
        .sum::<u64>().saturating_mul(384)).saturating_add(java_bytes);
    if blocker.is_null()&&state.kotlin_reindex.is_empty()&&state.cursor==state.manifest.len()&&state.record_cursor==record_work&&state.link_cursor<total_links&&state.work-start<work_grant
        &&resident.saturating_add(index_bytes)>memory{
        blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(index_bytes)});
    }
    if blocker.is_null()&&state.kotlin_reindex.is_empty()&&state.cursor==state.manifest.len()&&state.record_cursor==record_work&&state.link_cursor<total_links&&state.work-start<work_grant{
        // Recreated from admitted exact unit graphs, not a mutable checkpoint
        // cache. A call site's candidate set remains syntactic, not dispatch proof.
        let mut symbols:BTreeMap<String,Vec<Value>>=BTreeMap::new();
        for unit in &state.units{
            for symbol in unit["file"]["symbols"].as_array().into_iter().flatten(){
                if symbol["kind"]=="function"{
                    symbols.entry(symbol["name"].as_str().unwrap_or("").into()).or_default().push(json!({"symbol":symbol["id"],"path":symbol["path"]}));
                }
            }
        }
        let java=crate::reasoning::source::JavaSourceIndex::new(state.units.iter().map(|u|&u["file"]));
        let kotlin=crate::reasoning::source::kotlin::KotlinSourceIndex::new(state.units.iter().map(|u|&u["file"]));
        let gradle=crate::reasoning::source::gradle_kotlin::ProjectIndex::new(state.units.iter());
        let android=if state.units.iter().any(|u|u["file"]["androidXml"].is_object()){crate::reasoning::source::android_xml::Index::new(&state.units)}else{crate::reasoning::source::android_xml::Index::default()};
        let rows=state.units.iter().flat_map(|u|index_links(u,gradle_available).map(move |(kind,row)|(u,kind,row))).collect::<Vec<_>>();
        while state.work-start<work_grant&&state.link_cursor<total_links{
            if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
            let (unit,kind,row)=rows[state.link_cursor];
            let link=if kind=="import"{indexed_import(&state.manifest,row,unit,&java,&kotlin)}else if kind=="gradle-project-link"{gradle.link(unit,row)}else if kind=="gradle-source-owner"{gradle.owner(unit)}else if kind=="android-xml-link"{android.link(unit,row,&gradle)}else if kind=="kotlin-type-reference"{
                let scope=kotlin.type_scope(unit["path"].as_str().unwrap_or(""),row);json!({"kind":"kotlin-type-reference","path":row["path"],"line":row["line"],"owner":row["owner"],"role":row["role"],"target":row["writtenName"],"qualifiedName":row["qualifiedName"],"nullable":row["nullable"],"candidateSymbols":scope["candidateSymbols"],"resolution":scope["state"],"runtimeBindingEstablished":false})
            }else{
                let target=row["target"].as_str().unwrap_or("");
                let kotlin_scope=if unit["language"]=="kotlin"{kotlin.call_scope(unit["path"].as_str().unwrap_or(""),row)}else{Value::Null};
                let candidates=if unit["language"]=="kotlin"{kotlin_scope["candidateSymbols"].as_array().map(Vec::as_slice).unwrap_or(&[])}else{symbols.get(target).map(Vec::as_slice).unwrap_or(&[])};
                let staged=(candidates.len() as u64).saturating_mul(1536);
                if resident.saturating_add(index_bytes).saturating_add(staged)>memory{
                    blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(index_bytes).saturating_add(staged)});
                    break;
                }
                let mut link=json!({"kind":"call-site","path":row["path"],"line":row["line"],"caller":row["caller"],"target":target,
                    "qualifier":row["qualifier"],"candidateSymbols":candidates,"resolution":if candidates.is_empty(){"unresolved"}else if candidates.len()==1{"candidate"}else{"ambiguous"},"runtimeBindingEstablished":false});
                let scope=java.call_scope(unit["path"].as_str().unwrap_or(""),row);if !scope.is_null(){link["javaLexicalScope"]=scope;}if !kotlin_scope.is_null(){link["kotlinLexicalScope"]=kotlin_scope;}link
            };
            let retained=super::resident_bytes(&link)?.saturating_mul(4);
            let required=resident.saturating_add(index_bytes).saturating_add(retained);
            if required>memory{blocker=json!({"kind":"memory","minimumMemoryBytes":required});break;}
            resident=resident.saturating_add(retained);state.links.push(link);state.link_cursor+=1;state.work=state.work.checked_add(1).ok_or("E_RESOURCE: repository index work counter")?;
        }
    }
    let complete=state.kotlin_reindex.is_empty()&&state.cursor==state.manifest.len()&&state.record_cursor==record_work&&state.link_cursor==total_links;
    let unresolved=state.units.iter().filter(|u|u["status"]!="indexed").count();
    let progress=json!({"filesProcessed":state.cursor,"filesTotal":state.manifest.len(),"recordUnitsProcessed":state.record_cursor,"recordUnitsTotal":record_work,"linksProcessed":state.link_cursor,"linksDiscovered":total_links,
        "workThisGrant":state.work-start,"workTotal":state.work,"previousWorkReplayed":state.reindexed_units-reindexed_before,"kotlinUnitsReindexed":state.reindexed_units.saturating_sub(state.xml_reindexed_units).saturating_sub(state.gradle_reindexed_units).saturating_sub(state.java_reindexed_units).saturating_sub(state.other_delta_reindexed_units),"actualOtherChangedSourceUnitsReindexed":state.other_delta_reindexed_units,"javaUnitsReindexed":state.java_reindexed_units,"xmlUnitsReindexed":state.xml_reindexed_units,"gradleUnitsReindexed":state.gradle_reindexed_units,"pendingKotlinReindex":state.kotlin_reindex.len(),"priorLegacyIndexWorkDiscarded":state.prior_legacy_work,"structuralProfile":state.structural_profile,"unresolvedUnits":unresolved});
    let mut result=json!({"state":if complete{"indexed"}else{"suspended"},"complete":complete,"objectiveComplete":complete&&unresolved==0,
        "repositoryId":state.repository_id,"revision":state.revision,"snapshotDigest":state.snapshot_digest,"sourceManifest":state.manifest,
        "progress":progress,"blocker":blocker,"repositoryIdentityAuthenticatedByThisOperation":false,"ambientCodeExecuted":false,
        "generalRepositoryComprehension":false,"runtimeBindingEstablished":false});
    if !state.actual_source_revision_delta.is_null(){result["actualIncrementalSourceRevisionSemantics"]=state.actual_source_revision_delta.clone();}
    if complete{result["units"]=json!(state.units);result["links"]=json!(state.links);}
    else{let sealed=serde_json::to_value(state).map_err(|e|e.to_string())?;result["checkpoint"]=json!({"digest":digest("control.engineering.repository-index-checkpoint",&sealed)?,"state":sealed});}
    Ok(result)
}

/// Re-index a native isolated revision using the actual original native index.
pub(super) fn indexed_source_revision(previous:&Value,prior:&Value,current:&Value,memory:u64,work:u64,cancel:&AtomicBool)->Result<Value,String>{repository_revision_semantics::revise(previous,prior,current,memory,work,cancel)}
