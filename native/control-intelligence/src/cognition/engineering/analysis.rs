//! Lexical binding and control/data-flow for the actual WP09 source tree.
//! Unknown type information stays unknown; this is not Java/Rust comprehension.
use super::{digest, nonempty,required};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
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
    expected == "any" || actual == "any" || expected == actual || (expected == "number" && actual == "integer")
}

/// Infer only semantics established by the shared interpreter. Input and
/// property declarations are supplied by the actual source contract.
pub(crate) fn inferred_type(node: &Value, scope: &BTreeMap<String, String>, input: &BTreeMap<String, String>) -> String {
    let child = |key: &str| inferred_type(&node[key], scope, input);
    match node["op"].as_str().unwrap_or("") {
        "const" => scalar_type(&node["value"]),
        "input" => input.get(node["path"].as_str().unwrap_or("")).cloned().unwrap_or_else(|| "any".into()),
        "var" => scope.get(node["name"].as_str().unwrap_or("")).cloned().unwrap_or_else(|| "any".into()),
        "integer" | "length" | "bytes.length" | "text.byte-length" => "integer".into(),
        "arithmetic" => "number".into(),
        "compare" | "and" | "or" | "not" => "boolean".into(),
        "array" | "range" | "map" | "filter" | "keys" | "entries" | "sort" | "unique" | "group" | "text.chars" | "linear.solve" => "array".into(),
        "record" | "object" | "merge" | "iterate" | "match" | "attempt" | "bytes.concat" => "object".into(),
        "normalize" | "identity" | "text.slice" | "bytes.sha256" | "chunk.digest" => "string".into(),
        "digest" => if node["bytes"]==true{"array"}else{"string"}.into(),
        "rational" => if node["float"]==true{"number"}else{"object"}.into(),
        "get" => {
            let path = node["path"].as_str().unwrap_or("");
            if node["value"]["op"] == "input" {
                let base = node["value"]["path"].as_str().unwrap_or("");
                input.get(&format!("{base}{path}")).cloned().unwrap_or_else(|| "any".into())
            } else { "any".into() }
        },
        "fold" => child("initial"),
        "assert" | "patch" => child("value"),
        "if" => { let a = child("then"); let b = child("else"); if a == b { a } else { "any".into() } },
        "let" => {
            let mut local = scope.clone();
            if let Some(bindings) = node["bindings"].as_array() {
                for binding in bindings {
                    if let Some(name) = binding["name"].as_str() { local.insert(name.into(), inferred_type(&binding["value"], &local, input)); }
                }
            }
            inferred_type(&node["body"], &local, input)
        },
        "concat" => node["args"].as_array().and_then(|a| a.first()).map(|a| inferred_type(a, scope, input)).unwrap_or_else(|| "any".into()),
        _ => "any".into(),
    }
}

fn walk_container(value: &Value, path: &str, scope: &BTreeMap<String, String>, definitions: &BTreeMap<String, String>,
    input: &BTreeMap<String, String>, parent: Option<&str>, a: &mut Analysis, depth: usize) -> Result<(), String> {
    if depth > 256 { return Err("E_RESOURCE: engineering syntax stack admission".into()); }
    if value.get("op").and_then(Value::as_str).is_some() {
        return walk(value, path, scope, definitions, input, parent, a, depth + 1);
    }
    match value {
        Value::Array(rows) => for (i, row) in rows.iter().enumerate() { walk_container(row, &format!("{path}/{i}"), scope, definitions, input, parent, a, depth + 1)?; },
        Value::Object(rows) => for (key, row) in rows { walk_container(row, &format!("{path}/{}", escape(key)), scope, definitions, input, parent, a, depth + 1)?; },
        _ => {}
    }
    Ok(())
}

fn walk(node: &Value, path: &str, scope: &BTreeMap<String, String>, definitions: &BTreeMap<String, String>,
    input: &BTreeMap<String, String>, parent: Option<&str>, a: &mut Analysis, depth: usize) -> Result<(), String> {
    if depth > 256 { return Err("E_RESOURCE: engineering syntax stack admission".into()); }
    let operation = nonempty(node, "op")?;
    let result_type = inferred_type(node, scope, input);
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
        "call" => { a.calls.insert(required(node,"name")?.as_str().ok_or("E_TYPE: source function name")?.to_owned()); },
        "let" => {
            let mut local = scope.clone(); let mut defs = definitions.clone();
            for (i, binding) in node["bindings"].as_array().ok_or("E_TYPE: source let bindings")?.iter().enumerate() {
                let value_path = format!("{path}/bindings/{i}/value");
                walk(&binding["value"], &value_path, &local, &defs, input, parent, a, depth + 1)?;
                let name = required(binding,"name")?.as_str().ok_or("E_TYPE: source binding name")?.to_owned();
                local.insert(name.clone(), inferred_type(&binding["value"], &local, input)); defs.insert(name, value_path);
            }
            walk(&node["body"], &format!("{path}/body"), &local, &defs, input, parent, a, depth + 1)?;
            return Ok(());
        },
        "map" | "filter" | "fold" | "group" | "sort" | "unique" => {
            walk(&node["value"], &format!("{path}/value"), scope, definitions, input, parent, a, depth + 1)?;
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
                walk(&node["initial"], &format!("{path}/initial"), scope, definitions, input, parent, a, depth + 1)?;
                let acc = node["accumulatorName"].as_str().unwrap_or("acc");
                if acc == item || acc == node["indexName"].as_str().unwrap_or("index") {
                    a.diagnostics.push(json!({"path":path,"kind":"binding-collision","variable":acc,
                        "declaredRoles":["collection-binding","carried-accumulator"],"effectiveRole":"carried-accumulator",
                        "defectStatus":"requires behavioral evidence"}));
                }
                local.insert(acc.into(), inferred_type(&node["initial"], scope, input)); defs.insert(acc.into(), format!("{path}/carried-state"));
            }
            let body = if matches!(operation.as_str(), "group" | "sort" | "unique") { "key" } else { "body" };
            if let Some(expression) = node.get(body) { walk(expression, &format!("{path}/{body}"), &local, &defs, input, Some(path), a, depth + 1)?; }
            return Ok(());
        },
        "iterate" => {
            for field in ["initial", "maximum"] { walk(&node[field], &format!("{path}/{field}"), scope, definitions, input, parent, a, depth + 1)?; }
            let mut local = scope.clone(); let mut defs = definitions.clone();
            let state = node["stateName"].as_str().unwrap_or("state"); let index = node["indexName"].as_str().unwrap_or("iteration");
            if state.is_empty() || index.is_empty() || state == index { return Err("E_TYPE: distinct iterate bindings required".into()); }
            local.insert(state.into(), inferred_type(&node["initial"], scope, input)); defs.insert(state.into(), format!("{path}/carried-state"));
            local.insert(index.into(), "integer".into()); defs.insert(index.into(), format!("{path}/iteration-index"));
            for field in ["condition", "body"] { walk(&node[field], &format!("{path}/{field}"), &local, &defs, input, Some(path), a, depth + 1)?; }
            return Ok(());
        },
        "if" => {
            walk(&node["condition"], &format!("{path}/condition"), scope, definitions, input, parent, a, depth + 1)?;
            for field in ["then", "else"] { walk(&node[field], &format!("{path}/{field}"), scope, definitions, input, Some(&format!("{path}/condition")), a, depth + 1)?; }
            return Ok(());
        },
        _ => {}
    }
    for (field, child) in node.as_object().ok_or("E_TYPE: actual source node")? {
        if field == "op" || field == "pattern" { continue; }
        walk_container(child, &format!("{path}/{}", escape(field)), scope, definitions, input, parent, a, depth + 1)?;
    }
    Ok(())
}

pub(crate) fn inspect_nodes(program: &Value, types: Option<&Value>) -> Result<(Vec<Node>, Value), String> {
    if program["schema"] != "asterion.program/1" || program["numericPolicy"] != "strict-reference-v1" {
        return Err("E_SCHEMA: existing strict WP09 program required".into());
    }
    let input: BTreeMap<String, String> = types.map(|v| serde_json::from_value(v.clone())).transpose().map_err(|e| format!("E_TYPE: source input types: {e}"))?.unwrap_or_default();
    let mut a = Analysis::default();
    walk(&program["body"], "/body", &BTreeMap::new(), &BTreeMap::new(), &input, None, &mut a, 0)?;
    if let Some(functions) = program.get("functions") {
        for (name, f) in functions.as_object().ok_or("E_TYPE: owned source functions")? {
            let mut scope = BTreeMap::new(); let mut definitions = BTreeMap::new();
            for parameter in f["parameters"].as_array().ok_or("E_TYPE: function parameters")? {
                let p = parameter.as_str().ok_or("E_TYPE: source function parameter")?;
                scope.insert(p.into(), "any".into()); definitions.insert(p.into(), format!("/functions/{}/parameters/{p}", escape(name)));
            }
            walk(&f["body"], &format!("/functions/{}/body", escape(name)), &scope, &definitions, &input, None, &mut a, 0)?;
        }
    }
    let missing: Vec<_> = a.calls.iter().filter(|name| program["functions"].get(*name).is_none()).cloned().collect();
    let result = json!({"schema":"asterion.control.program-semantics/1","sourceDigest":digest("control.engineering.source",program)?,
        "profile":"WP09 typed term programs","nodes":a.nodes,"dataFlow":a.edges,"inputPaths":a.reads,
        "freeVariables":a.free,"calls":a.calls,"missingFunctions":missing,"hostEffectSites":a.effects,
        "pure":a.effects.is_empty(),"lexicallyClosed":a.free.is_empty() && missing.is_empty(),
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
    Ok(())
}
