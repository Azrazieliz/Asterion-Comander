//! Cumulative discovery over the existing typed WP09 induction engine.
//!
//! A retained developmental mechanism becomes an actual, hygienically lifted
//! function production. Later search executes that function, including its
//! inherited functions, instead of storing an answer table or rebuilding its
//! elementary syntax. These checkpoints are experimental state, not activation
//! authority; the public dispatcher must not accept caller-authored checkpoints.
mod adaptive;
use crate::cognition::{engineering, induction};
use engineering::{digest, encode, Grammar, Production};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};

const SCHEMA: &str = "asterion.control.cumulative-discovery/1";
const DOMAIN: &str = "control.development.discovery-checkpoint";
const FRAGMENT_SCHEMA: &str = "asterion.control.reusable-mechanism/1";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Fragment {
    schema: String,
    mechanism: Value,
    source_program_digest: String,
    function_name: String,
    functions: BTreeMap<String, Value>,
    production: Production,
    input_bindings: Vec<Value>,
    source_roots: BTreeSet<String>,
    dependency_revisions: BTreeSet<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Discovery {
    schema: String,
    base_grammar: Option<Grammar>,
    contract: Value,
    induction: Option<Value>,
    selected: Option<Value>,
    fragments: BTreeMap<String, Fragment>,
    active_revisions: BTreeSet<String>,
    generation: u64,
    completed_generations: Vec<Value>,
}

fn seal(s: &Discovery) -> Result<Value, String> {
    let state = encode(s)?;
    Ok(json!({"state":state,"digest":digest(DOMAIN,&state)?}))
}

fn nonempty<'a>(v: &'a Value, key: &str) -> Result<&'a str, String> {
    v[key].as_str().filter(|s| !s.is_empty())
        .ok_or_else(|| format!("E_TYPE: discovery {key} must be nonempty text"))
}

fn roots(value: &Value) -> Result<BTreeSet<String>, String> {
    let roots: BTreeSet<String> = serde_json::from_value(value.clone())
        .map_err(|e| format!("E_PROVENANCE: discovery original source roots: {e}"))?;
    if roots.is_empty() || roots.iter().any(String::is_empty) {
        return Err("E_PROVENANCE: nonempty transitive discovery source roots required".into());
    }
    Ok(roots)
}

fn contract(value: &Value, grammar: &Grammar) -> Result<Value, String> {
    let types: BTreeMap<String, String> = serde_json::from_value(value["inputTypes"].clone())
        .map_err(|e| format!("E_TYPE: discovery input contracts use JSON pointers: {e}"))?;
    if types.iter().any(|(path, kind)| (!path.is_empty() && !path.starts_with('/')) || kind.is_empty()) {
        return Err("E_TYPE: discovery input pointer/type contract".into());
    }
    let output = nonempty(value, "outputType")?;
    if output != grammar.start && output != "any" && grammar.start != "any"
        && !(output == "number" && grammar.start == "integer") {
        return Err("E_TYPE: discovery output contract conflicts with construction start type".into());
    }
    // Meaning-bearing units, coordinate systems and semantic roles stay in the
    // exact contract; no successor may silently replace them during resume.
    Ok(value.clone())
}

fn open(cp: &Value) -> Result<Discovery, String> {
    if cp["digest"] != digest(DOMAIN, &cp["state"])? {
        return Err("E_INTEGRITY: cumulative discovery checkpoint changed".into());
    }
    let s: Discovery = serde_json::from_value(cp["state"].clone())
        .map_err(|e| format!("E_CHECKPOINT: cumulative discovery: {e}"))?;
    if s.schema != SCHEMA || s.active_revisions.iter().any(|r| !s.fragments.contains_key(r)) {
        return Err("E_REVISION: cumulative discovery state/active dependencies".into());
    }
    if let Some(g) = &s.base_grammar { g.validate()?; static_grammar(g)?; contract(&s.contract, g)?; }
    if let Some(cp)=&s.induction {static_grammar(&Grammar::read(&cp["state"]["grammar"])?)?;}
    for (revision, f) in &s.fragments {
        if f.schema != FRAGMENT_SCHEMA || f.mechanism["revision"] != *revision
            || f.mechanism["sourceRoots"] != encode(&f.source_roots)?
            || f.production.source_roots.iter().cloned().collect::<BTreeSet<_>>() != f.source_roots
            || f.functions.get(&f.function_name).is_none()
            || f.dependency_revisions.iter().any(|r| !s.fragments.contains_key(r)) {
            return Err("E_REVISION: retained computational mechanism closure".into());
        }
        super::validate_mechanism(&f.mechanism)?;
        if f.mechanism["program"]["functions"] != encode(&f.functions)? {
            return Err("E_INTEGRITY: retained mechanism function body changed".into());
        }
    }
    if let Some(candidate) = &s.selected {
        if candidate["programDigest"] != digest("control.engineering.source", &candidate["program"])? {
            return Err("E_INTEGRITY: retained discovery result changed".into());
        }
        if s.induction.is_none() { return Err("E_CHECKPOINT: selected result lost discovery continuation".into()); }
    }
    Ok(s)
}

fn grant_memory(q: &Value) -> Result<u64, String> {
    if q.get("grant").is_some_and(|g|!g.is_null()&&!g.is_object()) {return Err("E_TYPE: discovery grant object required".into());}
    q["grant"].get("memoryBytes").map(|v| v.as_u64().filter(|n| *n > 0)
        .ok_or_else(|| "E_RESOURCE: positive discovery memory grant required".to_owned()))
        .unwrap_or(Ok(64 << 20))
}

fn admit(q:&Value,s:&Discovery,bytes:u64,continuation:&str,transition_applied:bool)->Result<Option<Value>,String>{
    if bytes>=grant_memory(q)?{
        // A resource refusal must not strand a private cursor in a failed Work
        // task. The host can renew this exact input's grant. An unapplied next
        // or refine action must remain that action, with its fresh evidence.
        return Ok(Some(response(s,json!({"state":"suspended","transitionApplied":transition_applied,
            "continuationOperation":continuation,"blocker":{"kind":"memory","minimumMemoryBytes":bytes.saturating_add(1),
                "requestedMemoryBytes":bytes.saturating_add(1),"resourceClass":"memory"},
            "progress":{"zeroProgress":true,"transitionsThisGrant":0,"observationRunsThisGrant":0},
            "receipt":{"nativeStepsThisGrant":0,"completedDiscoveryWorkPreserved":true}}))?));
    }
    Ok(None)
}
fn admission_bytes(s:&Discovery)->Result<u64,String>{Ok(engineering::resident_bytes(&encode(s)?)?.saturating_mul(2))}
fn transition_bytes(q:&Value,s:&Discovery)->Result<u64,String>{
    Ok(admission_bytes(s)?.saturating_add(engineering::resident_bytes(q)?.saturating_mul(2)))
}

fn scan(node: &Value, calls: &mut BTreeSet<String>, paths: &mut BTreeSet<String>, depth: usize) -> Result<(), String> {
    if depth > 256 { return Err("E_RESOURCE: mechanism dependency syntax depth".into()); }
    if node["op"] == "const" { return Ok(()); }
    if node["op"] == "rewrite" {
        return Err("E_PROFILE: dynamic rewrite rule AST execution requires separate dependency/effect analysis before cumulative discovery".into());
    }
    if node["op"] == "call" { calls.insert(nonempty(node, "name")?.into()); }
    if node["op"] == "input" {
        let path = node.get("path").map(|v| v.as_str().ok_or("E_TYPE: static input pointer required for mechanism lifting"))
            .transpose()?.unwrap_or("");
        paths.insert(path.into());
    }
    match node {
        Value::Array(a) => for v in a { scan(v, calls, paths, depth + 1)?; },
        Value::Object(o) => for (k, v) in o {
            if node["op"] != "match" || k != "pattern" { scan(v, calls, paths, depth + 1)?; }
        },
        _ => {},
    }
    Ok(())
}

fn closure(program: &Value) -> Result<(BTreeSet<String>, BTreeSet<String>), String> {
    let report = engineering::analyze_program(program, None)?;
    if report["pure"] != true || report["lexicallyClosed"] != true {
        return Err("E_EFFECT: reusable discovery requires closed native computation without host effects".into());
    }
    let mut pending = BTreeSet::new(); let mut paths = BTreeSet::new();
    scan(&program["body"], &mut pending, &mut paths, 0)?;
    let mut reached = BTreeSet::new();
    while let Some(name) = pending.pop_first() {
        if !reached.insert(name.clone()) { continue; }
        let function = program["functions"].get(&name).ok_or("E_DEPENDENCY: retained function unavailable")?;
        scan(&function["body"], &mut pending, &mut paths, 0)?;
    }
    Ok((reached, paths))
}

fn dependency_rows(s: &Discovery, program: &Value) -> Result<Vec<Value>, String> {
    let (names, _) = closure(program)?;
    Ok(s.active_revisions.iter().filter_map(|revision| {
        let f = &s.fragments[revision];
        names.contains(&f.function_name).then(|| json!({
            "id":f.mechanism["id"],"revision":revision,"programDigest":f.mechanism["programDigest"],
            "functionName":f.function_name,"evidence":"source-declared callable dependency; execution contribution is measured separately"}))
    }).collect())
}

fn annotate(s: &Discovery, candidate: &mut Value) -> Result<(), String> {
    candidate["reusedMechanisms"] = json!(dependency_rows(s, &candidate["program"])?);
    candidate["reuseScope"] = json!("developmental candidate composition; retained function availability conveys no independent qualification or activation");
    Ok(())
}

fn response(s: &Discovery, mut native: Value) -> Result<Value, String> {
    native["schema"] = json!("asterion.control.cumulative-discovery-result/1");
    native["complete"] = json!(matches!(native["state"].as_str(),Some("candidate"|"reusable-candidate"|"hypotheses"|"unchanged")));
    native["objectiveComplete"] = json!(false);
    if let Some(candidate)=native.get("candidate") {
        let mut dependencies=dependency_rows(s,&candidate["program"])?;
        for dep in &mut dependencies {
            let revision=nonempty(dep,"revision")?.to_owned();
            let function=nonempty(dep,"functionName")?.to_owned();
            dep["sourceRoots"]=s.fragments[&revision].mechanism["sourceRoots"].clone();
            dep["definitionDigest"]=json!(digest("control.development.function",&candidate["program"]["functions"][&function])?);
        }
        let mechanism=super::make_mechanism(&json!({"id":format!("discovery/{}",nonempty(candidate,"programDigest")?),
            "program":candidate["program"],"contract":s.contract,"sourceRoots":candidate["trainingRoots"],"dependencies":dependencies}))?;
        native["mechanism"]=mechanism;
    }
    if native.get("reusableFragment").is_some(){native["mechanism"]=native["reusableFragment"]["mechanism"].clone();}
    native["checkpoint"] = seal(s)?;
    native["discoveryGeneration"] = json!(s.generation);
    native["retainedMechanisms"] = json!(s.fragments.values().map(|f| json!({
        "id":f.mechanism["id"],"revision":f.mechanism["revision"],"functionName":f.function_name,
        "programDigest":f.mechanism["programDigest"],"sourceRoots":f.source_roots,
        "scope":"developmental search building block","activeInSearch":s.active_revisions.contains(f.mechanism["revision"].as_str().unwrap_or(""))
    })).collect::<Vec<_>>());
    native["independentQualification"] = json!(false);
    native["activationAuthorized"] = json!(false);
    native["authority"] = json!("authenticated host checkpoint required for continuation; content hashes do not confer trust");
    Ok(native)
}

fn representation_context(value: &Value) -> Value {
    let mut context=value.clone();
    if let Some(fields)=context.as_object_mut() {fields.remove("inputTypes");fields.remove("outputType");}
    context
}

fn enrich(mut grammar: Grammar, fragments: &BTreeMap<String, Fragment>, active: &BTreeSet<String>) -> Result<Grammar, String> {
    let mut ids: BTreeSet<String> = grammar.productions.iter().map(|p| p.id.clone()).collect();
    for revision in active {
        let f = fragments.get(revision).ok_or("E_DEPENDENCY: missing retained fragment")?;
        for (name, body) in &f.functions {
            if grammar.functions.get(name).is_some_and(|prior| prior != body) {
                return Err("E_DEPENDENCY: exact retained function identity conflicts with acquired grammar".into());
            }
            grammar.functions.insert(name.clone(), body.clone());
        }
        if ids.insert(f.production.id.clone()) { grammar.productions.push(f.production.clone()); }
        else if grammar.productions.iter().find(|p| p.id == f.production.id)
            .is_none_or(|p| encode(p).ok() != encode(&f.production).ok()) {
            return Err("E_DEPENDENCY: retained production identity changed".into());
        }
        let source = format!("control:retained-mechanism/{revision}");
        let pin = nonempty(&f.mechanism, "programDigest")?.to_owned();
        if grammar.source_digests.get(&source).is_some_and(|prior| prior != &pin) {
            return Err("E_PROVENANCE: retained mechanism source identity changed".into());
        }
        grammar.source_digests.insert(source, pin);
    }
    grammar.validate()?;
    static_grammar(&grammar)?;
    Ok(grammar)
}

fn static_grammar(grammar:&Grammar)->Result<(),String>{
    // Rewrite executes expressions carried in rule data. Literal opacity is
    // sound only while that separate dynamic source profile remains excluded;
    // it must not be fitted first and rejected only after a candidate exists.
    for production in &grammar.productions {scan(&production.template,&mut BTreeSet::new(),&mut BTreeSet::new(),0)?;}
    for function in grammar.functions.values() {scan(&function["body"],&mut BTreeSet::new(),&mut BTreeSet::new(),0)?;}
    Ok(())
}

fn resume(q: &Value, mut s: Discovery, cancel: &AtomicBool) -> Result<Value, String> {
    if let Some(blocked)=admit(q,&s,admission_bytes(&s)?,"cognition.development.discover.resume",true)?{return Ok(blocked);}
    let cp = s.induction.as_ref().ok_or("E_EVIDENCE: withdrawn discovery requires new admissible evidence")?;
    // The existing induction engine separately accounts its exact current
    // search and VM state. Reserve additional retained fragments/history here.
    let total = engineering::resident_bytes(&encode(&s)?)?.saturating_mul(2);
    let inner = engineering::resident_bytes(cp)?.saturating_mul(2);
    let reserve = total.saturating_sub(inner);
    let mut grant = q.get("grant").cloned().filter(Value::is_object).unwrap_or_else(|| json!({}));
    grant["memoryBytes"] = json!(grant_memory(q)?.saturating_sub(reserve));
    let mut native = induction::resume(cp, &grant, cancel)?;
    s.induction = Some(native["checkpoint"].clone());
    if let Some(candidate) = native.get_mut("candidate") {
        annotate(&s, candidate)?;
        s.selected = Some(candidate.clone());
    }
    if let Some(bytes) = native["blocker"]["minimumMemoryBytes"].as_u64() {
        native["blocker"]["minimumMemoryBytes"] = json!(bytes.saturating_add(reserve));
    }
    response(&s, native)
}

fn start(q: &Value, previous: Option<Discovery>, cancel: &AtomicBool) -> Result<Value, String> {
    if let Some(prior)=&previous{
        if let Some(blocked)=admit(q,prior,transition_bytes(q,prior)?,"cognition.development.discover.next",false)?{return Ok(blocked);}
    }
    let mut s = match previous {
        Some(mut s) => {
            if let Some(candidate) = &s.selected {
                s.completed_generations.push(json!({"generation":s.generation,"programDigest":candidate["programDigest"],
                    "trainingRoots":candidate["trainingRoots"],"reusedMechanisms":candidate["reusedMechanisms"],
                    "status":"candidate constructed; independent qualification and activation remain separate"}));
            }
            s.generation = s.generation.checked_add(1).ok_or("E_RESOURCE: discovery generation overflow")?;
            s.selected = None; s.induction = None; s
        },
        None => Discovery { schema:SCHEMA.into(),base_grammar:None,contract:Value::Null,induction:None,selected:None,
            fragments:BTreeMap::new(),active_revisions:BTreeSet::new(),generation:0,completed_generations:vec![] },
    };
    let proposed_contract = q.get("contract").unwrap_or(&s.contract);
    let base = if q["constructProductions"]==true {
        let prior=q.get("grammar").map(Grammar::read).transpose()?.or_else(||s.base_grammar.clone());
        adaptive::expand(prior,proposed_contract,q,cancel)?
    } else if let Some(value)=q.get("grammar"){Grammar::read(value)?}
        else{s.base_grammar.clone().ok_or("E_INPUT: discovery source grammar required")?};
    s.contract = contract(proposed_contract, &base)?;
    s.base_grammar = Some(base.clone());
    s.active_revisions = if q["useRetained"] == false { BTreeSet::new() }
        else if let Some(selected)=q.get("reuseRevisions") {
            let selected:BTreeSet<String>=serde_json::from_value(selected.clone()).map_err(|e|format!("E_TYPE: exact reuse revisions: {e}"))?;
            if selected.iter().any(|r|!s.fragments.contains_key(r)){return Err("E_DEPENDENCY: requested retained revision unavailable".into());}
            selected
        }else { s.fragments.keys().cloned().collect() };
    for revision in &s.active_revisions {
        let retained=&s.fragments[revision].mechanism["contract"];
        if representation_context(retained)!=representation_context(&s.contract) {
            return Err("E_REPRESENTATION: retained mechanism context changed; explicit correspondence or separate non-reuse discovery is required".into());
        }
    }
    let grammar = enrich(base, &s.fragments, &s.active_revisions)?;
    let mut request = q.clone(); request["grammar"] = encode(&grammar)?;
    s.induction = Some(induction::start(&request)?);
    resume(q, s, cancel)
}

/// Input captures and helper calls are alpha-renamed together. Literals and
/// match patterns remain opaque. Every old input read becomes an explicit
/// parameter, including reads inside inherited helper functions; it cannot
/// accidentally observe the outer problem's input when composed elsewhere.
fn lift(node: &Value, names: &BTreeMap<String, String>, captures: &BTreeMap<String, String>, depth: usize) -> Result<Value, String> {
    if depth > 256 { return Err("E_RESOURCE: retained mechanism lifting depth".into()); }
    if node["op"] == "const" { return Ok(node.clone()); }
    if node["op"] == "input" {
        let path = node["path"].as_str().unwrap_or("");
        return Ok(json!({"op":"var","name":captures.get(path).ok_or("E_INVARIANT: retained input capture")?}));
    }
    let mut result = match node {
        Value::Array(a) => Value::Array(a.iter().map(|v| lift(v, names, captures, depth + 1)).collect::<Result<_, _>>()?),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| Ok((k.clone(),
            if node["op"] == "match" && k == "pattern" { v.clone() } else { lift(v, names, captures, depth + 1)? }
        ))).collect::<Result<_, String>>()?),
        _ => node.clone(),
    };
    if node["op"] == "call" {
        result["name"] = json!(names.get(nonempty(node, "name")?).ok_or("E_DEPENDENCY: unclosed inherited call")?);
        let args = result["args"].as_array_mut().ok_or("E_TYPE: retained call arguments")?;
        args.extend(captures.values().map(|name| json!({"op":"var","name":name})));
    }
    Ok(result)
}

fn all_strings(value: &Value, strings: &mut BTreeSet<String>) {
    match value {
        Value::String(s) => { strings.insert(s.clone()); },
        Value::Array(a) => for v in a { all_strings(v, strings); },
        Value::Object(o) => for (k, v) in o { strings.insert(k.clone()); all_strings(v, strings); },
        _ => {},
    }
}

fn fresh(base: String, names: &mut BTreeSet<String>) -> String {
    let mut name = base.clone(); let mut n = 0;
    while !names.insert(name.clone()) { n += 1; name = format!("{base}_{n}"); }
    name
}

fn type_predicate(value: Value, kind: &str) -> Value {
    json!({"op":"get","value":{"op":"match","value":value,"pattern":{"$var":"checked","$type":kind}},"path":"/matched"})
}

fn export(s: &Discovery, candidate: &Value) -> Result<Fragment, String> {
    let source_pin = nonempty(candidate, "programDigest")?.to_owned();
    if source_pin != digest("control.engineering.source", &candidate["program"])? {
        return Err("E_REVISION: discovery source changed before reuse".into());
    }
    let source_roots = roots(&candidate["trainingRoots"])?;
    let (reached, paths) = closure(&candidate["program"])?;
    let types: BTreeMap<String, String> = serde_json::from_value(s.contract["inputTypes"].clone()).map_err(|e|e.to_string())?;
    if paths.iter().any(|path| !types.contains_key(path)) {
        return Err("E_TYPE: retained mechanism contract must cover every original input read, including helper functions".into());
    }
    let export_pin=digest("control.development.fragment-contract",&json!({"programDigest":source_pin,"contract":s.contract}))?;
    let mut used = BTreeSet::new(); all_strings(&candidate["program"], &mut used);
    let captures: BTreeMap<_, _> = paths.iter().enumerate().map(|(i, path)|
        (path.clone(), fresh(format!("__discovery_{export_pin}_{i}"), &mut used))).collect();
    let function_name = fresh(format!("discovered_{export_pin}"), &mut used);
    let names: BTreeMap<_, _> = reached.iter().map(|name| Ok((name.clone(),
        fresh(format!("inherited_{}", digest("control.development.function-identity", &json!({"export":export_pin,"name":name}))?), &mut used))))
        .collect::<Result<_,String>>()?;
    let mut functions = BTreeMap::new();
    for name in &reached {
        let source = &candidate["program"]["functions"][name];
        let mut parameters = source["parameters"].as_array().ok_or("E_TYPE: inherited parameter list")?.clone();
        parameters.extend(captures.values().map(|name| json!(name)));
        functions.insert(names[name].clone(), json!({"parameters":parameters,"body":lift(&source["body"],&names,&captures,0)?}));
    }
    let mut body = lift(&candidate["program"]["body"], &names, &captures, 0)?;
    let output_name = fresh(format!("__discovery_result_{export_pin}"), &mut used);
    body = json!({"op":"let","bindings":[{"name":output_name,"value":body}],"body":{
        "op":"assert","condition":type_predicate(json!({"op":"var","name":output_name}),nonempty(&s.contract,"outputType")?),
        "value":{"op":"var","name":output_name},"code":"E_UNSUPPORTED: retained mechanism output contract"}});
    for (path, name) in captures.iter().rev() {
        body = json!({"op":"assert","condition":type_predicate(json!({"op":"var","name":name}),&types[path]),
            "value":body,"code":"E_UNSUPPORTED: retained mechanism input contract"});
    }
    functions.insert(function_name.clone(), json!({"parameters":captures.values().collect::<Vec<_>>(),"body":body}));
    let program = engineering::program(json!({"op":"call","name":function_name,
        "args":captures.keys().map(|path|json!({"op":"input","path":path})).collect::<Vec<_>>()}), &functions);
    let dependency_rows = dependency_rows(s, &candidate["program"])?;
    let dependency_revisions: BTreeSet<_> = dependency_rows.iter().map(|v|nonempty(v,"revision").map(str::to_owned)).collect::<Result<_,_>>()?;
    let dependencies: Vec<_> = dependency_rows.into_iter().map(|mut row| -> Result<Value,String> {
        let name = row["functionName"].as_str().unwrap_or("");
        let lifted=names[name].clone();
        row["functionName"] = json!(lifted);
        row["definitionDigest"]=json!(digest("control.development.function",&functions[&lifted])?);
        row["sourceRoots"]=s.fragments[row["revision"].as_str().ok_or("E_REVISION: dependency revision")?].mechanism["sourceRoots"].clone();
        row["representationRelationship"]=json!("alpha-renamed inherited body with explicit original-input captures");
        Ok(row)
    }).collect::<Result<_,_>>()?;
    let mechanism = super::make_mechanism(&json!({"id":format!("discovery/{source_pin}"),"program":program,
        "contract":s.contract,"sourceRoots":source_roots,"dependencies":dependencies,
        "predecessor":{"programDigest":source_pin,"relationship":"hygienic function lifting with explicit runtime type contracts"}}))?;
    let input_bindings: Vec<_> = captures.iter().enumerate().map(|(i,(path,name))|json!({
        "path":path,"type":types[path],"parameter":name,"hole":format!("arg{i}")})).collect();
    let template = json!({"op":"call","name":function_name,"args":input_bindings.iter().map(|b|
        json!({"$hole":b["hole"],"type":b["type"]})).collect::<Vec<_>>()});
    let production = Production { id:format!("retained:{}",nonempty(&mechanism,"revision")?),
        result_type:nonempty(&s.contract,"outputType")?.into(),template,requires:BTreeMap::new(),
        source_roots:source_roots.iter().cloned().collect() };
    Ok(Fragment { schema:FRAGMENT_SCHEMA.into(),mechanism,source_program_digest:source_pin,function_name,functions,
        production,input_bindings,source_roots,dependency_revisions })
}

fn reuse(q: &Value, mut s: Discovery, cancel: &AtomicBool) -> Result<Value, String> {
    if let Some(blocked)=admit(q,&s,admission_bytes(&s)?,"cognition.development.reuse",false)?{return Ok(blocked);}
    if cancel.load(Ordering::Acquire) {
        return response(&s,json!({"state":"suspended","blocker":{"kind":"interrupted"}}));
    }
    let selected=s.selected.as_ref().ok_or("E_EVIDENCE: no constructed fitted mechanism available for reuse")?;
    let requested=q.get("candidateProgramDigest").unwrap_or(&selected["programDigest"])
        .as_str().filter(|v|!v.is_empty()).ok_or("E_REVISION: exact fitted candidate digest required")?;
    let mut candidate=induction::recover_candidate(s.induction.as_ref().ok_or("E_EVIDENCE: retained discovery missing")?,requested)?;
    annotate(&s,&mut candidate)?;
    // Reserve transformation copies before allocating lifted syntax, function
    // closures and the identity envelope. This is a conservative host estimate,
    // not a phone capacity or resident-memory measurement.
    let required=engineering::resident_bytes(&encode(&s)?)?.saturating_mul(2)
        .saturating_add(engineering::resident_bytes(&candidate["program"])?.saturating_mul(12));
    if let Some(blocked)=admit(q,&s,required,"cognition.development.reuse",false)?{return Ok(blocked);}
    let fragment = export(&s,&candidate)?;
    let projected=admission_bytes(&s)?.saturating_add(engineering::resident_bytes(&encode(&fragment)?)?.saturating_mul(4))
        .saturating_add(engineering::resident_bytes(&candidate)?.saturating_mul(4));
    if let Some(blocked)=admit(q,&s,projected,"cognition.development.reuse",false)?{return Ok(blocked);}
    s.selected=Some(candidate);
    let revision = nonempty(&fragment.mechanism,"revision")?.to_owned();
    if let Some(old) = s.fragments.get(&revision) {
        if encode(old)? != encode(&fragment)? { return Err("E_INTEGRITY: retained revision identity collision".into()); }
    }
    s.fragments.insert(revision.clone(),fragment.clone());
    // Availability for later experiments is separate from application activation.
    s.active_revisions.insert(revision);
    let grammar = enrich(s.base_grammar.clone().ok_or("E_EVIDENCE: discovery source grammar withdrawn")?,&s.fragments,&s.active_revisions)?;
    response(&s,json!({"state":"reusable-candidate","reusableFragment":fragment,"grammar":grammar,
        "resourceEstimate":{"preparationAdmissionBytes":required,"checkpointResidentBytes":engineering::resident_bytes(&encode(&s)?)?,
            "executableSerializedBytes":serde_json::to_vec(&fragment.mechanism["program"]).map_err(|e|e.to_string())?.len(),"kind":"source-derived conservative estimate","physicalPhoneMeasurement":false},
        "preservation":{"kind":"exact source transformation under declared contracts",
            "conditions":"all statically read inputs are present and satisfy the declared input types; actual result satisfies output type; sufficient resource grant",
            "scope":"alpha-renamed calls and explicit lexical captures preserve original values; runtime type guards may reject previously unconstrained inputs",
            "finiteFitIsUniversalProof":false},
        "integration":"operational production available to subsequent developmental discovery; independent evaluation and host activation remain required"}))
}

fn retract(q: &Value, mut s: Discovery) -> Result<Value, String> {
    let removed = roots(&q["removeSources"])?;
    let mut invalid: BTreeSet<_> = s.fragments.iter().filter(|(_, f)|!f.source_roots.is_disjoint(&removed))
        .map(|(revision,_)|revision.clone()).collect();
    loop {
        let additional: BTreeSet<_> = s.fragments.iter().filter(|(r,f)|!invalid.contains(*r)&&!f.dependency_revisions.is_disjoint(&invalid))
            .map(|(r,_)|r.clone()).collect();
        if additional.is_empty() { break; } invalid.extend(additional);
    }
    let active_invalid=!s.active_revisions.is_disjoint(&invalid);
    for revision in &invalid { s.fragments.remove(revision); s.active_revisions.remove(revision); }
    let live_roots = s.induction.as_ref().map(|cp|roots(&cp["state"]["sourceRoots"])).transpose()?.unwrap_or_default();
    let discovery_invalid = !live_roots.is_disjoint(&removed) || active_invalid;
    if discovery_invalid { s.induction=None; s.selected=None; }
    let base_invalid = s.base_grammar.as_ref().is_some_and(|g|g.productions.iter().flat_map(|p|&p.source_roots)
        .chain(g.source_digests.keys()).any(|root|removed.contains(root)));
    if base_invalid { s.base_grammar=None; }
    s.completed_generations.retain(|row|roots(&row["trainingRoots"]).is_ok_and(|r|r.is_disjoint(&removed)));
    response(&s,json!({"state":if discovery_invalid||base_invalid{"needs-reacquisition"}else{"unchanged"},
        "invalidatedMechanisms":invalid,"discoveryInvalidated":discovery_invalid,"baseGrammarWithdrawn":base_invalid,
        "derivedDefinitionsRemoved":true,"canonicalWrite":false}))
}

pub fn execute(q: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    match q["operation"].as_str().unwrap_or("") {
        "cognition.development.discover" => start(q,None,cancel),
        "cognition.development.discover.next" => start(q,Some(open(&q["checkpoint"])?),cancel),
        "cognition.development.discover.resume" => resume(q,open(&q["checkpoint"])?,cancel),
        "cognition.development.discover.refine" => {
            let mut s=open(&q["checkpoint"])?;
            if let Some(blocked)=admit(q,&s,transition_bytes(q,&s)?,"cognition.development.discover.refine",false)?{return Ok(blocked);}
            if q.get("contract").is_some_and(|c|c!=&s.contract) {
                return Err("E_REVISION: refinement cannot reinterpret the retained representation contract".into());
            }
            let mut request=q.clone();request["checkpoint"]=s.induction.clone().ok_or("E_EVIDENCE: withdrawn discovery")?;
            if let Some(grammar)=q.get("grammar") {
                request["grammar"]=encode(&enrich(Grammar::read(grammar)?,&s.fragments,&s.active_revisions)?)?;
            }
            let native=induction::refine(&request)?;s.induction=Some(native["checkpoint"].clone());s.selected=None;
            if let Some(grammar)=q.get("grammar"){s.base_grammar=Some(Grammar::read(grammar)?);}
            if let Some(blocked)=admit(q,&s,admission_bytes(&s)?,"cognition.development.discover.resume",true)?{return Ok(blocked);}
            response(&s,native)
        },
        "cognition.development.discover.hypotheses" => {
            let s=open(&q["checkpoint"])?;
            if let Some(blocked)=admit(q,&s,admission_bytes(&s)?,"cognition.development.discover.hypotheses",false)?{return Ok(blocked);}
            let mut native=induction::execute_cancelable(&json!({"operation":"cognition.induction.hypotheses",
                "checkpoint":s.induction.as_ref().ok_or("E_EVIDENCE: withdrawn discovery")?}),cancel)?;
            for candidate in native["candidates"].as_array_mut().ok_or("E_INVARIANT: discovery alternatives")? {annotate(&s,candidate)?;}
            native["state"]=json!("hypotheses");
            response(&s,native)
        },
        "cognition.development.reuse" => reuse(q,open(&q["checkpoint"])?,cancel),
        "cognition.development.reuse.retract" => retract(q,open(&q["checkpoint"])?),
        _ => Err("E_OPERATION: unknown cumulative discovery operation".into()),
    }
}
