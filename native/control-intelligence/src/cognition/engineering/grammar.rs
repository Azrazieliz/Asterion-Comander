//! Grammar acquisition from exact original WP09 ASTs. Operators, literal
//! vocabulary, relationships, and reusable constructions come from source.
//! The search does not contain task-specific desired programs or patch rules.
use super::{analysis, digest, encode, nonempty, resident_bytes};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet}, sync::atomic::{AtomicBool, Ordering}};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
pub struct Production {
    pub id: String,
    pub result_type: String,
    pub template: Value,
    #[serde(default)] pub requires: BTreeMap<String, String>,
    pub source_roots: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
pub struct Grammar {
    pub schema: String,
    pub start: String,
    pub productions: Vec<Production>,
    #[serde(default)] pub functions: BTreeMap<String, Value>,
    #[serde(default)] pub source_digests: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Acquisition {
    schema: String,
    corpus: Vec<Value>,
    source_index: usize,
    node_index: usize,
    nodes: Vec<analysis::Node>,
    grammar: Grammar,
    signatures: BTreeMap<String, usize>,
    total_nodes: u64,
    #[serde(default)] retain_whole_programs: bool,
    #[serde(default)] retain_closed_subplans: bool,
    #[serde(default)] acquired_closed_subplans:BTreeSet<String>,
    #[serde(default,skip_serializing_if="Option::is_none")] versioned_program:Option<Value>,
}

pub(crate) fn hole(value: &Value) -> Option<(&str, &str)> {
    Some((value.get("$hole")?.as_str()?, value.get("type")?.as_str()?))
}
pub(crate) fn holes(value: &Value, out: &mut BTreeMap<String, String>) -> Result<(), String> {
    if let Some((id, kind)) = hole(value) {
        if id.is_empty() || kind.is_empty() { return Err("E_TYPE: nonempty typed construction hole".into()); }
        if out.insert(id.into(), kind.into()).is_some_and(|old| old != kind) {
            return Err("E_TYPE: shared construction hole has incompatible types".into());
        }
        return Ok(());
    }
    if value["op"] == "const" { return Ok(()); }
    match value {
        Value::Array(values) => for value in values { holes(value, out)?; },
        Value::Object(values) => for (key,child) in values { if value["op"]!="match"||key!="pattern" { holes(child, out)?; } },
        _ => {},
    }
    Ok(())
}

fn validate_template(value: &Value, depth: usize) -> Result<(), String> {
    if depth > 256 { return Err("E_RESOURCE: construction syntax admission".into()); }
    if hole(value).is_some() { return Ok(()); }
    if value["op"] == "const" { return Ok(()); }
    if matches!(value["op"].as_str(), Some("native.query" | "native.invoke")) {
        return Err("E_EFFECT: an acquired grammar cannot grant host capability".into());
    }
    match value {
        Value::Array(rows) => for row in rows { validate_template(row, depth + 1)?; },
        Value::Object(rows) => for (key,row) in rows { if value["op"]!="match"||key!="pattern" { validate_template(row, depth + 1)?; } },
        _ => {},
    }
    Ok(())
}

impl Grammar {
    pub(crate) fn read(value: &Value) -> Result<Self, String> {
        let result: Self = serde_json::from_value(value.clone()).map_err(|e| format!("E_TYPE: acquired construction grammar: {e}"))?;
        result.validate()?; Ok(result)
    }
    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.schema != "asterion.control.program-productions/1" || self.start.is_empty() || self.productions.is_empty() {
            return Err("E_SCHEMA: acquired typed program productions required".into());
        }
        let mut ids = BTreeSet::new();
        for production in &self.productions {
            if production.id.is_empty() || production.result_type.is_empty() || !ids.insert(&production.id)
                || production.source_roots.is_empty() || production.source_roots.iter().any(String::is_empty) {
                return Err("E_EVIDENCE: unique source-grounded typed productions required".into());
            }
            holes(&production.template, &mut BTreeMap::new())?;
            validate_template(&production.template, 0)?;
        }
        for f in self.functions.values() { validate_template(&f["body"], 0)?; }
        Ok(())
    }
}

fn abstract_children(node: &Value, path: &str, root: &analysis::Node, nodes: &BTreeMap<String, analysis::Node>,
    next: &mut usize, names: &mut BTreeMap<String, String>) -> Result<Value, String> {
    if path != root.path && node.get("op").and_then(Value::as_str).is_some() {
        let child = nodes.get(path).ok_or("E_INVARIANT: source semantic child missing")?;
        // Identical spelling under distinct binders does not establish one
        // shared computation. Preserve declaration identity, including an
        // inner shadowing declaration whose inferred type is unchanged.
        let signature = digest("control.engineering.operand", &json!({"expression":node,"definitions":child.lexical_definitions}))?;
        let name = names.entry(signature).or_insert_with(|| { let id = format!("p{next}"); *next += 1; id }).clone();
        let bind: BTreeMap<_, _> = child.lexical_scope.iter().filter(|(k, v)| root.lexical_scope.get(*k) != Some(*v)).map(|(k, v)| (k.clone(), v.clone())).collect();
        return Ok(json!({"$hole":name,"type":child.result_type,"bind":bind}));
    }
    if node["op"] == "const" { return Ok(node.clone()); }
    Ok(match node {
        Value::Array(rows) => Value::Array(rows.iter().enumerate().map(|(i, v)| abstract_children(v, &format!("{path}/{i}"), root, nodes, next, names)).collect::<Result<_, _>>()?),
        Value::Object(rows) => Value::Object(rows.iter().map(|(k, v)| Ok((k.clone(),if node["op"]=="match"&&k=="pattern"{v.clone()}else{abstract_children(v, &format!("{path}/{}", analysis::escape(k)), root, nodes, next, names)?}))).collect::<Result<_, String>>()?),
        _ => node.clone(),
    })
}

fn source_roots(row:&Value)->Result<Vec<String>,String>{
    let mut roots=BTreeSet::from([nonempty(row,"sourceRoot")?]);
    if let Some(lineage)=row.get("sourceLineage"){
        for root in lineage.as_array().ok_or("E_TYPE: acquired source lineage must be a list of original roots")?{
            roots.insert(root.as_str().filter(|v|!v.is_empty()).ok_or("E_PROVENANCE: nonempty inherited source root")?.into());
        }
    }
    Ok(roots.into_iter().collect())
}

/// A new source may independently invent the same local callable names as
/// another source. Preserve the exact original digest, but alpha-rename
/// that source's conflicting callable namespace before reusable acquisition.
/// This is source-level symbol binding, not a domain-specific generator.
fn version_source_functions(original:&Value,root:&str,grammar:&Grammar)->Result<Option<Value>,String>{
 let Some(functions)=original["functions"].as_object()else{return Ok(None);};
 if !functions.iter().any(|(id,body)|grammar.functions.get(id).is_some_and(|old|old!=body)){return Ok(None);}
 let pin=digest("control.engineering.source-function-namespace",&json!({"source":root,"original":original}))?;
 let mut prefix=format!("acquired_{}",&pin[..14]);while original.to_string().contains(&prefix)||grammar.functions.keys().any(|name|name.starts_with(&prefix)){prefix.push('_');}
 let names=functions.keys().enumerate().map(|(i,name)|(name.clone(),format!("{prefix}_{i}"))).collect::<BTreeMap<_,_>>();
 let (nodes,_)=analysis::inspect_nodes(original,None)?;let mut result=original.clone();
 for n in nodes.into_iter().filter(|n|n.operation=="call"){
  let node=result.pointer_mut(&n.path).ok_or("E_INVARIANT: original source callable span")?;
  let name=node["name"].as_str().ok_or("E_SOURCE: original source callable identity")?;
  node["name"]=json!(names.get(name).ok_or("E_DEPENDENCY: source-only callable cannot be versioned")?);
 }
 let renamed=result["functions"].as_object().ok_or("E_SOURCE: original callable declarations")?.iter().map(|(id,body)|(names[id].clone(),body.clone())).collect::<BTreeMap<_,_>>();
 result["functions"]=json!(renamed);analysis::pure_closed(&result)?;Ok(Some(result))
}

pub fn acquire_grammar(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    let mut state: Acquisition = if let Some(checkpoint) = request.get("checkpoint") {
        if checkpoint["digest"]!=digest("control.engineering.acquisition-checkpoint",&checkpoint["state"])?{
            return Err("E_INTEGRITY: program source acquisition checkpoint".into());
        }
        serde_json::from_value(checkpoint["state"].clone()).map_err(|e| format!("E_CHECKPOINT: program acquisition: {e}"))?
    } else {
        let corpus = request["corpus"].as_array().filter(|a| !a.is_empty()).ok_or("E_EVIDENCE: original program corpus required")?.clone();
        let grammar = if let Some(prior) = request.get("prior") { Grammar::read(prior)? } else {
            Grammar { schema: "asterion.control.program-productions/1".into(), start: request["start"].as_str().unwrap_or("any").into(), productions: Vec::new(), functions: BTreeMap::new(), source_digests: BTreeMap::new() }
        };
        let signatures = grammar.productions.iter().enumerate().map(|(i, p)| {
            Ok((digest("control.engineering.production", &json!({"type":p.result_type,"template":p.template,"requires":p.requires}))?, i))
        }).collect::<Result<_, String>>()?;
        Acquisition { schema: "asterion.control.program-acquisition/1".into(), corpus, source_index: 0, node_index: 0, nodes: Vec::new(), grammar, signatures, total_nodes: 0,
            retain_whole_programs:request["retainWholePrograms"]==true,
            retain_closed_subplans:request["retainClosedSubplans"]==true,acquired_closed_subplans:BTreeSet::new(),versioned_program:None }
    };
    if state.schema != "asterion.control.program-acquisition/1" || state.source_index > state.corpus.len() || state.node_index > state.nodes.len() {
        return Err("E_CHECKPOINT: invalid program acquisition cursor".into());
    }
    let steps = request["grant"]["steps"].as_u64().unwrap_or(4096);
    let memory = request["grant"]["memoryBytes"].as_u64().unwrap_or(64 << 20);
    if steps == 0 { return Err("E_RESOURCE: positive acquisition scheduling grant required".into()); }
    let mut used = 0u64; let mut reason = "work-grant"; let mut minimum_memory=None;
    loop {
        if state.source_index == state.corpus.len() { break; }
        if cancel.load(Ordering::Acquire) { reason = "cancelled"; break; }
        if used >= steps { break; }
        let resident=resident_bytes(&encode(&state)?)?.saturating_mul(2);
        if resident > memory { reason = "memory-grant"; minimum_memory=Some(resident); break; }
        let row = &state.corpus[state.source_index];
        let source_root = nonempty(row, "sourceRoot")?;
        let lineage=source_roots(row)?;
        let original = &row["program"];
        if state.nodes.is_empty() {
            let (_, original_analysis) = analysis::inspect_nodes(original, row.get("inputTypes"))?;
            if original_analysis["pure"] != true { return Err("E_EFFECT: acquisition source contains ambient host operations".into()); }
            let source_digest = digest("control.engineering.source", original)?;
            if row.get("sourceDigest").is_some_and(|v| v != &json!(source_digest)) {
                return Err("E_PROVENANCE: supplied original program digest changed".into());
            }
            if state.grammar.source_digests.insert(source_root.clone(), source_digest.clone()).is_some_and(|old| old != source_digest) {
                return Err("E_PROVENANCE: original source root changed its program".into());
            }
            state.versioned_program=version_source_functions(original,&source_root,&state.grammar)?;
            let admitted=state.versioned_program.as_ref().unwrap_or(original);
            let (nodes,_)=analysis::inspect_nodes(admitted,row.get("inputTypes"))?;
            if let Some(functions) = admitted["functions"].as_object() {
                for (id, body) in functions {
                    if state.grammar.functions.insert(id.clone(), body.clone()).is_some_and(|old| old != *body) {
                        return Err("E_DEPENDENCY: source function identities conflict; version their names explicitly".into());
                    }
                }
            }
            state.nodes = nodes; state.node_index = 0;
            used += 1;
            continue;
        }
        if state.node_index == state.nodes.len() {
            state.source_index += 1; state.node_index = 0; state.nodes.clear(); state.versioned_program=None;
            continue;
        }
        let node = &state.nodes[state.node_index];
        let source = state.versioned_program.as_ref().unwrap_or(original).pointer(&node.path).ok_or("E_CHECKPOINT: exact source subtree missing")?;
        let nodes: BTreeMap<_, _> = state.nodes.iter().map(|n| (n.path.clone(), n.clone())).collect();
        let template = abstract_children(source, &node.path, node, &nodes, &mut 0, &mut BTreeMap::new())?;
        let fragment = super::program(source.clone(), &state.grammar.functions);
        let semantics = analysis::analyze_program(&fragment, row.get("inputTypes"))?;
        let requires = semantics["freeVariables"].as_array().ok_or("E_INVARIANT: fragment lexical analysis")?.iter()
            .filter_map(Value::as_str).map(|name| (name.to_owned(), node.lexical_scope.get(name).cloned().unwrap_or_else(|| "any".into()))).collect::<BTreeMap<_, _>>();
        let shape = json!({"type":node.result_type,"template":template,"requires":requires});
        let signature = digest("control.engineering.production", &shape)?;
        if let Some(&index) = state.signatures.get(&signature) {
            let roots = &mut state.grammar.productions[index].source_roots;
            for root in &lineage { if !roots.contains(root) { roots.push(root.clone()); } }
        } else {
            let production = Production { id: signature.clone(), result_type: node.result_type.clone(), template, requires, source_roots: lineage.clone() };
            let projected = resident_bytes(&encode(&state)?)?.saturating_mul(2).saturating_add(resident_bytes(&encode(&production)?)?.saturating_mul(2));
            if projected > memory { reason = "memory-grant"; minimum_memory=Some(projected); break; }
            state.signatures.insert(signature, state.grammar.productions.len()); state.grammar.productions.push(production);
        }
        // Preserve complete, lexically closed composite fragments as
        // reusable source-acquired productions, not manually selected
        // domain algorithms. Each fragment keeps its actual source lineage.
        // A later search is responsible for behavioral and independent fit.
        let closed_subplan=state.retain_closed_subplans&&node.path!="/body"&&semantics["lexicallyClosed"]==true&&semantics["pure"]==true&&
            semantics["nodes"].as_array().is_some_and(|rows|rows.len()>1);
        if state.retain_whole_programs&&node.path=="/body"||closed_subplan{
            let original_shape=json!({"type":node.result_type,"template":source,"requires":{}});
            let whole_id=digest("control.engineering.production",&original_shape)?;
            if !state.signatures.contains_key(&whole_id){
                let whole=Production{id:whole_id.clone(),result_type:node.result_type.clone(),template:source.clone(),requires:BTreeMap::new(),source_roots:lineage.clone()};
                let projected=resident_bytes(&encode(&state)?)?.saturating_mul(2).saturating_add(resident_bytes(&encode(&whole)?)?.saturating_mul(2));
                if projected>memory{reason="memory-grant";minimum_memory=Some(projected);break;}
                state.signatures.insert(whole_id.clone(),state.grammar.productions.len());state.grammar.productions.push(whole);
            }else if let Some(index)=state.signatures.get(&whole_id){
                let roots=&mut state.grammar.productions[*index].source_roots;
                for root in &lineage{if !roots.contains(root){roots.push(root.clone());}}
            }
            if closed_subplan{state.acquired_closed_subplans.insert(whole_id);}
        }
        state.node_index += 1; state.total_nodes = state.total_nodes.checked_add(1).ok_or("E_RESOURCE: acquisition progress counter")?; used += 1;
    }
    let complete = state.source_index == state.corpus.len();
    if complete { state.grammar.validate()?; }
    let checkpoint=encode(&state)?;
    Ok(json!({"state":if complete{"acquired"}else{"suspended"},"reason":if complete{Value::Null}else{json!(reason)},
        "blocker":if complete{Value::Null}else if let Some(bytes)=minimum_memory{json!({"kind":"memory","minimumMemoryBytes":bytes})}
            else{json!({"kind":if reason=="cancelled"{"interrupted"}else{"renewable-work-grant"}})},
        "grammar":state.grammar,"checkpoint":{"state":checkpoint,"digest":digest("control.engineering.acquisition-checkpoint",&checkpoint)?},"receipt":{"nodesThisGrant":used,"totalNodes":state.total_nodes,
        "originalSourcesRead":state.source_index,"closedCompositeSubplansAcquired":state.acquired_closed_subplans.len(),"closedCompositeSubplanIds":state.acquired_closed_subplans},"generalizationStatus":"productions inferred from original program syntax; behavioral qualification required",
        "canonicalWrite":false,"independentQualification":false}))
}
