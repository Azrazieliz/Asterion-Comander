//! Bounded, operational architecture transformations over ordinary WP09 programs.
//!
//! Source identity is not authority, and a transformed program is not an accepted
//! successor. These operations produce inspectable candidates. Preservation is
//! stated for value semantics, separately from the changed finite resource cost.
use super::{make_mechanism, validate_mechanism};
use crate::cognition::engineering::{self, digest, resident_bytes};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};

struct Work<'a> {
    cancel: &'a AtomicBool,
    remaining: u64,
    memory: u64,
    used: u64,
    retained: u64,
}
impl<'a> Work<'a> {
    fn new(q: &Value, cancel: &'a AtomicBool) -> Result<Self, String> {
        let grant=|key:&str,fallback:u64|->Result<u64,String>{match q["grant"].get(key){None=>Ok(fallback),
            Some(value)=>value.as_u64().ok_or_else(||format!("E_TYPE: architecture grant {key} must be an unsigned integer"))}};
        let w = Self { cancel, remaining: grant("steps",65536)?,
            memory: grant("memoryBytes",64 << 20)?, used: 0,
            retained: resident_bytes(q)?.checked_mul(4).ok_or("E_RESOURCE: architecture source extent")? };
        w.admit(q, 4)?;
        Ok(w)
    }
    fn charge(&mut self, depth: usize) -> Result<(), String> {
        if self.cancel.load(Ordering::Acquire) { return Err("E_CANCELLED: architecture construction interrupted before publication".into()); }
        if depth > 256 || self.remaining == 0 { return Err("E_RESOURCE: architecture structural grant exhausted; no candidate published".into()); }
        self.remaining -= 1; self.used += 1; Ok(())
    }
    fn admit(&self, value: &Value, copies: u64) -> Result<(), String> {
        if resident_bytes(value)?.checked_mul(copies).is_none_or(|bytes| bytes > self.memory) {
            return Err("E_RESOURCE: architecture candidate and source residency exceeds grant".into());
        }
        Ok(())
    }
    fn retain(&mut self, bytes:u64)->Result<(),String>{
        self.retained=self.retained.checked_add(bytes).filter(|n|*n<=self.memory)
            .ok_or("E_RESOURCE: architecture evidence and candidate residency exceeds grant")?;Ok(())
    }
}

fn text<'a>(v: &'a Value, key: &str) -> Result<&'a str, String> {
    v[key].as_str().filter(|s| !s.is_empty()).ok_or_else(|| format!("E_TYPE: architecture {key} required"))
}
fn pointer(path: &str) -> bool {
    if path.is_empty() { return true; }
    if !path.starts_with('/') { return false; }
    let mut chars = path.chars();
    while let Some(c) = chars.next() {
        if c == '~' && !matches!(chars.next(), Some('0' | '1')) { return false; }
    }
    true
}
fn input() -> Value { json!({"op":"input","path":""}) }
fn variable(name: &str) -> Value { json!({"op":"var","name":name}) }
fn call(name: &str, value: Value) -> Value { json!({"op":"call","name":name,"args":[value]}) }
fn observable_body(p:&Value,body:Value)->Value{
    // Rewrite is excluded from this profile, so WP09's optional retained trace
    // is exactly empty. Materialize its observable wrapper at component scope;
    // do not silently drop it or wrap the entire composition a second time.
    if p["returnTrace"]==true{json!({"op":"record","fields":{"result":body,"rewrites":{"op":"const","value":[]}}})}else{body}
}
fn reference(m: &Value) -> Value {
    json!({"id":m["id"],"revision":m["revision"],"programDigest":m["programDigest"]})
}
fn roots(mechanisms: &[&Value]) -> Result<Vec<String>, String> {
    let mut out = BTreeSet::new();
    for m in mechanisms {
        for root in m["sourceRoots"].as_array().ok_or("E_PROVENANCE: mechanism source closure")? {
            out.insert(root.as_str().ok_or("E_PROVENANCE: source root text")?.to_owned());
        }
    }
    Ok(out.into_iter().collect())
}
fn dependencies(mechanisms: &[&Value], program:&Value, bindings:&[(&Value,&str)]) -> Result<Vec<Value>, String> {
    let mut out = BTreeMap::new();
    let mut occurrences:BTreeMap<(String,String),usize>=BTreeMap::new();
    for m in mechanisms {
        *occurrences.entry((text(m,"id")?.into(),text(m,"revision")?.into())).or_default()+=1;
        let mut rows = vec![reference(m)];
        if let Some(inherited) = m["dependencies"].as_array() { rows.extend(inherited.iter().cloned()); }
        for mut row in rows {
            if let Some(name)=row["functionName"].as_str(){
                // A provenance dependency is preserved even if its old local
                // function name is no longer an executable binding here.
                let old=&m["program"]["functions"][name];
                if old.is_null() || program["functions"].get(name)!=Some(old){
                    let old_binding=json!({"functionName":name,"definitionDigest":row["definitionDigest"],
                        "relation":"historical source binding; not a current execution claim"});
                    let object=row.as_object_mut().ok_or("E_TYPE: dependency record")?;
                    object.remove("functionName");object.remove("definitionDigest");object.insert("priorExecutionBinding".into(),old_binding);
                }
            }
            let key = (text(&row, "id")?.to_owned(), text(&row, "revision")?.to_owned());
            if let Some(prior) = out.insert(key, row.clone()) {
                if prior["programDigest"] != row["programDigest"] {
                    return Err("E_PROVENANCE: one dependency revision has conflicting executable identities".into());
                }
            }
        }
    }
    for (m,name) in bindings{
        let key=(text(m,"id")?.to_owned(),text(m,"revision")?.to_owned());
        let row=out.get_mut(&key).ok_or("E_INVARIANT: transformed component dependency absent")?;
        let definition=program["functions"].get(*name).ok_or("E_INVARIANT: imported component entry absent")?;
        row["functionName"]=json!(name);row["definitionDigest"]=json!(digest("control.development.function",definition)?);
        row["bindingTransformation"]=json!("collision-free closure names and explicit immutable global input argument");
    }
    for(key,count)in occurrences{
        if count>1{
            let row=out.get_mut(&key).ok_or("E_INVARIANT: repeated component absent")?;
            let mut locations=Vec::new();
            for(m,name)in bindings{
                if m["id"]==key.0 && m["revision"]==key.1{
                    locations.push(json!({"functionName":name,"definitionDigest":digest("control.development.function",&program["functions"][*name])?}));
                }
            }
            let object=row.as_object_mut().ok_or("E_TYPE: repeated dependency")?;
            object.remove("functionName");object.remove("definitionDigest");
            object.insert("executionBindings".into(),json!(locations));
            object.insert("executionBindingScope".into(),json!("multiple uses; no single function-entry receipt establishes all uses"));
        }
    }
    Ok(out.into_values().collect())
}

// Include all source strings, not just known binder forms. This deliberately
// conservative freshness check also protects future WP09 binder additions.
fn source_strings(v: &Value, out: &mut BTreeSet<String>, w: &mut Work<'_>, depth: usize) -> Result<(), String> {
    w.charge(depth)?;
    if v["op"] == "const" { return Ok(()); }
    match v {
        Value::String(s) => { out.insert(s.clone()); },
        Value::Array(a) => for x in a { source_strings(x, out, w, depth + 1)?; },
        Value::Object(o) => for (k, x) in o {
            if v["op"] != "match" || k != "pattern" { out.insert(k.clone());source_strings(x, out, w, depth + 1)?; }
        },
        _ => {},
    }
    Ok(())
}
fn fresh(stem: &str, occupied: &mut BTreeSet<String>) -> String {
    let mut name = stem.to_owned(); let mut suffix = 0u64;
    while occupied.contains(&name) { suffix += 1; name = format!("{stem}_{suffix}"); }
    occupied.insert(name.clone()); name
}

/// Turn global input reads into an explicit immutable argument. Every inherited
/// function receives that argument, including recursive calls. Literal AST data
/// and match patterns remain opaque. No caller binding is captured.
fn remap(v: &Value, functions: &BTreeMap<String, String>, parameter: &str,
    w: &mut Work<'_>, depth: usize) -> Result<Value, String> {
    w.charge(depth)?;
    if v["op"] == "const" { return Ok(v.clone()); }
    if v["op"] == "rewrite" {
        return Err("E_PROFILE: composition cannot remap executable rewrite rules carried as data".into());
    }
    if v["op"] == "input" {
        let path = v["path"].as_str().unwrap_or("");
        if !pointer(path) { return Err("E_PATH: composition requires a valid input JSON pointer".into()); }
        return Ok(if path.is_empty() { variable(parameter) }
            else { json!({"op":"get","value":variable(parameter),"path":path}) });
    }
    let mut mapped = match v {
        Value::Array(a) => Value::Array(a.iter().map(|x| remap(x, functions, parameter, w, depth + 1)).collect::<Result<_, _>>()?),
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| Ok((k.clone(),
            if v["op"] == "match" && k == "pattern" { x.clone() } else { remap(x, functions, parameter, w, depth + 1)? })))
            .collect::<Result<_, String>>()?),
        _ => v.clone(),
    };
    if v["op"] == "call" {
        mapped["name"] = json!(functions.get(text(v, "name")?).ok_or("E_DEPENDENCY: composition function closure")?);
        mapped["args"].as_array_mut().ok_or("E_TYPE: composition call arguments")?.insert(0, variable(parameter));
    }
    Ok(mapped)
}
fn import(m: &Value, occupied: &mut BTreeSet<String>, w: &mut Work<'_>) -> Result<(String, Map<String, Value>), String> {
    let p = &m["program"];
    source_strings(p, occupied, w, 0)?;
    let pin = text(m, "revision")?;
    let stem = format!("__control_component_{}", &pin[..pin.len().min(20)]);
    let parameter = fresh(&format!("{stem}_input"), occupied);
    let entry = fresh(&format!("{stem}_entry"), occupied);
    let old = p["functions"].as_object();
    let mut names = BTreeMap::new();
    if let Some(old) = old {
        for name in old.keys() {
            let local_pin = digest("control.architecture.function-name", &json!([pin,name]))?;
            names.insert(name.clone(), fresh(&format!("{stem}_{}", &local_pin[..20]), occupied));
        }
    }
    let mut out = Map::new();
    if let Some(old) = old {
        for (name, f) in old {
            let mut params = f["parameters"].as_array().ok_or("E_TYPE: inherited function parameters")?.clone();
            params.insert(0, json!(parameter));
            out.insert(names[name].clone(), json!({"parameters":params,"body":remap(&f["body"], &names, &parameter, w, 0)?}));
        }
    }
    out.insert(entry.clone(), json!({"parameters":[parameter],"body":observable_body(p,remap(&p["body"], &names, &parameter, w, 0)?)}));
    Ok((entry, out))
}
fn program(body: Value, functions: Map<String, Value>) -> Value {
    json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":body,"functions":functions})
}
fn compatible_branch(a: &Value, b: &Value) -> Result<(), String> {
    if a["contract"] != b["contract"] {
        return Err("E_COMPATIBILITY: branch replacement requires identical declared type and representation contracts".into());
    }
    Ok(())
}
fn composed_contract(producer: &Value, consumer: &Value) -> Result<Value, String> {
    let expected = consumer["contract"]["inputTypes"].as_object().ok_or("E_TYPE: consumer input contract")?;
    // This profile deliberately requires a typed whole-value boundary. A field
    // mapping or unit conversion is a separate executable representation adapter.
    if expected.len() != 1 || expected.get("") != Some(&producer["contract"]["outputType"]) {
        return Err("E_COMPATIBILITY: composition requires an exact whole-value output/input type correspondence".into());
    }
    let produced_meaning = &producer["contract"]["semantics"]["output"];
    let consumed_meaning = &consumer["contract"]["semantics"]["input"];
    if produced_meaning != consumed_meaning {
        return Err("E_COMPATIBILITY: units, shape or representation meaning changed at composition boundary".into());
    }
    Ok(json!({"inputTypes":producer["contract"]["inputTypes"],"outputType":consumer["contract"]["outputType"],
        "semantics":{"input":producer["contract"]["semantics"]["input"],
            "output":consumer["contract"]["semantics"]["output"]}}))
}
fn make_successor(id: &str, base: &Value, components: &[&Value], p: Value, contract: Value, bindings:&[(&Value,&str)]) -> Result<Value, String> {
    make_mechanism(&json!({"id":id,"program":p,"contract":contract,"sourceRoots":roots(components)?,
        "dependencies":dependencies(components,&p,bindings)?,"predecessor":reference(base)}))
}
fn report(m: Value, base: &Value, kind: &str, preservation: Value, w: &Work<'_>, extra: Value) -> Result<Value, String> {
    w.admit(&m, 4)?;
    Ok(json!({"schema":"asterion.control.architecture-transformation/1","state":"candidate","mechanism":m,
        "transformation":kind,"predecessor":reference(base),"preservation":preservation,
        "rollback":{"retainedPredecessorRequired":true,"predecessor":reference(base),"activationPerformed":false},
        "resources":{"basis":"source-derived conservative live-JSON estimate","baselineResidentBytes":resident_bytes(&base["program"])?,
            "candidateResidentBytes":resident_bytes(&m["program"])?,"structuralWork":w.used,"physicalPhoneMeasurement":false},
        "details":extra,"independentQualification":false,"activationAuthorized":false,"canonicalWrite":false}))
}

fn deterministic_scalar(v: &Value, w: &mut Work<'_>, depth: usize) -> Result<(), String> {
    w.charge(depth)?;
    if v["op"] == "const" { return Ok(()); }
    if let Some(op) = v["op"].as_str() {
        if !matches!(op, "input"|"var"|"get"|"at"|"integer"|"arithmetic"|"compare"|"length"|"array"|"record"|"concat"|"not"|"and"|"or") {
            return Err("E_PROFILE: shared eager expression must have established deterministic, effect-free value semantics".into());
        }
    }
    match v {
        Value::Array(a) => for x in a { deterministic_scalar(x, w, depth + 1)?; },
        Value::Object(o) => for x in o.values() { deterministic_scalar(x, w, depth + 1)?; },
        _ => {},
    }
    Ok(())
}
fn transform(q: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    let mut w = Work::new(q, cancel)?; w.charge(0)?;
    let base = &q["baseline"]; validate_mechanism(base)?;
    if q.get("baselineRevision").is_some_and(|pin| pin != &base["revision"]) {
        return Err("E_REVISION: architecture baseline changed".into());
    }
    let kind = text(&q["transformation"], "kind")?;
    let id = q["id"].as_str().filter(|id| !id.is_empty()).unwrap_or(text(base,"id")?);
    let mut occupied = BTreeSet::new();
    let unverified = json!({"kind":"unverified","reason":"executable behavior intentionally changes; independent comparison and retention required"});
    match kind {
        "compose" => {
            let component = &q["component"]; validate_mechanism(component)?;
            let contract = composed_contract(base, component)?;
            let (first, mut functions) = import(base, &mut occupied, &mut w)?;
            let (next, imported) = import(component, &mut occupied, &mut w)?; functions.extend(imported);
            let p = program(call(&next, call(&first, input())), functions);
            let m = make_successor(id, base, &[base,component], p, contract,&[(base,&first),(component,&next)])?;
            report(m, base, kind, unverified, &w, json!({"producer":reference(base),"consumer":reference(component),
                "composition":"consumer executes actual producer value through explicit immutable input","parameterMigration":"no learned numerical state in this profile"}))
        },
        "dormant-branch" | "conditional-route" => {
            let component = &q["component"]; validate_mechanism(component)?; compatible_branch(base, component)?;
            source_strings(&base["program"], &mut occupied, &mut w, 0)?;
            let mut functions = base["program"]["functions"].as_object().cloned().unwrap_or_default();
            let (extension, imported) = import(component, &mut occupied, &mut w)?; functions.extend(imported);
            let mut inherited = vec![base,component];
            let mut guard_binding:Option<String>=None;
            let (condition, preservation) = if kind == "dormant-branch" {
                (json!({"op":"const","value":false}),json!({"kind":"exact-value-semantics",
                    "argument":"WP09 if evaluates only its selected branch; literal false selects the unchanged predecessor computation and function definitions, with its optional observable empty-trace wrapper reproduced explicitly",
                    "scope":"same input and sufficient resource grant; no new component executes",
                    "resourceFailureEquivalence":false,"newCapacity":"candidate branch and its actual functions are present but inactive"}))
            } else {
                let guard = &q["guard"]; validate_mechanism(guard)?;
                if guard["contract"]["inputTypes"] != base["contract"]["inputTypes"] || guard["contract"]["outputType"] != "boolean"
                    || guard["contract"]["semantics"]["input"] != base["contract"]["semantics"]["input"] {
                    return Err("E_COMPATIBILITY: conditional router requires a boolean guard over the exact predecessor input meaning".into());
                }
                let (entry, imported) = import(guard,&mut occupied,&mut w)?; functions.extend(imported); inherited.push(guard);
                guard_binding=Some(entry.clone());
                (call(&entry,input()),unverified)
            };
            let mut p=base["program"].clone();p.as_object_mut().ok_or("E_TYPE: predecessor program")?.remove("returnTrace");
            p["body"]=json!({"op":"if","condition":condition,"then":call(&extension,input()),
                "else":observable_body(&base["program"],base["program"]["body"].clone())});p["functions"]=json!(functions);
            let mut bindings=vec![(component,extension.as_str())];
            if let Some(entry)=guard_binding.as_deref(){bindings.push((&q["guard"],entry));}
            let m = make_successor(id,base,&inherited,p,base["contract"].clone(),&bindings)?;
            report(m,base,kind,preservation,&w,json!({"candidateComponent":reference(component),"branchSelection":"lazy native WP09 if"}))
        },
        "replace" => {
            let component = &q["component"]; validate_mechanism(component)?; compatible_branch(base,component)?;
            let m=make_successor(id,base,&[base,component],component["program"].clone(),component["contract"].clone(),&[])?;
            report(m,base,kind,unverified,&w,json!({"replacement":reference(component)}))
        },
        "share-eager" => {
            let mut p=base["program"].clone(); let body=&base["program"]["body"];
            if !matches!(body["op"].as_str(),Some("integer"|"arithmetic"|"compare"|"concat")) {
                return Err("E_PROFILE: shared subcomputation currently supports eager argument roots only".into());
            }
            let args=body["args"].as_array().filter(|a|a.len()>1).ok_or("E_PROFILE: eager operands required")?;
            let repeated=&args[0]; deterministic_scalar(repeated,&mut w,0)?;
            let count=args.iter().filter(|a|*a==repeated).count();
            if count<2{return Err("E_PROFILE: first eager operand has no exact repeated sibling".into());}
            source_strings(&p,&mut occupied,&mut w,0)?;let name=fresh("__control_shared_value",&mut occupied);
            let mut shared_body=body.clone();shared_body["args"]=json!(args.iter().map(|a|if a==repeated{variable(&name)}else{a.clone()}).collect::<Vec<_>>());
            p["body"]=json!({"op":"let","bindings":[{"name":name,"value":repeated}],"body":shared_body});
            let m=make_successor(id,base,&[base],p,base["contract"].clone(),&[])?;
            report(m,base,kind,json!({"kind":"exact-value-semantics","argument":"the first eager operand is evaluated at its original position, then immutable value references replace exact deterministic repetitions without capture",
                "scope":"successful values and non-resource expression failures; finite resource/cancellation behavior can differ","resourceFailureEquivalence":false}),&w,
                json!({"sharedOccurrences":count,"avoidedRepeatedEvaluations":count-1,"notAThroughputMeasurement":true}))
        },
        _=>Err("E_UNSUPPORTED: architecture transformation kind".into()),
    }
}

fn inspect(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut w=Work::new(q,cancel)?;w.charge(0)?;let m=&q["mechanism"];let analysis=validate_mechanism(m)?;
    let nodes=analysis["nodes"].as_array().ok_or("E_INVARIANT: mechanism operational analysis")?;
    let mut edges=Vec::new();let mut repeats:BTreeMap<String,Vec<String>>=BTreeMap::new();
    for node in nodes{
        w.charge(0)?;let path=text(node,"path")?;let actual=m["program"].pointer(path).ok_or("E_INVARIANT: analyzed architecture source path")?;
        if node["operation"]=="call"{
            let from=if path.starts_with("/functions/"){format!("function:{}",path.split('/').nth(2).unwrap_or("").replace("~1","/").replace("~0","~"))}else{"$entry".into()};
            edges.push(json!({"from":from,"to":format!("function:{}",text(actual,"name")?),"functionName":actual["name"],"sourcePath":path,"relation":"declared-call",
                "controlParent":node["controlParent"],"executionReached":"unmeasured","causalContribution":"unmeasured"}));
        }
        if !matches!(node["operation"].as_str(),Some("const"|"var"|"input")){
            let key=digest("control.architecture.repeated-computation",&json!({"body":actual,"definitions":node["lexicalDefinitions"]}))?;
            repeats.entry(key).or_default().push(path.into());
        }
    }
    let mut may_reach=BTreeSet::from(["$entry".to_owned()]);
    loop{
        let before=may_reach.len();
        for edge in &edges{w.charge(0)?;if may_reach.contains(text(edge,"from")?){may_reach.insert(text(edge,"to")?.into());}}
        if before==may_reach.len(){break;}
    }
    let duplicates:Vec<_>=repeats.into_iter().filter(|(_,paths)|paths.len()>1).map(|(pin,paths)|json!({"structuralIdentity":pin,"paths":paths,
        "shareability":"requires dominance, lexical and effect checks; repeated spelling alone is not permission to hoist"})).collect();
    let result=json!({"schema":"asterion.control.operational-architecture/1","mechanism":reference(m),"analysis":analysis,
        "dependencies":m["dependencies"],"calls":edges,"sourceReachableFunctions":may_reach,"repeatedComputations":duplicates,
        "executionEvidence":"none; source reachability is not observed execution or causal necessity",
        "supportedTransformations":["compose","dormant-branch","conditional-route","replace","share-eager"],
        "resources":{"structuralWork":w.used,"sourceResidentBytes":resident_bytes(&m["program"])?},"independentQualification":false});
    w.admit(&result,2)?;Ok(result)
}

fn paths(value:&Value,field:&str)->Result<Vec<String>,String>{
    let mut seen=BTreeSet::new();let mut out=Vec::new();
    for value in value.as_array().ok_or_else(||format!("E_TYPE: {field} paths must be an array"))?{
        let p=value.as_str().filter(|p|pointer(p)).ok_or_else(||format!("E_PATH: {field} JSON pointer"))?;
        if !seen.insert(p.to_owned()){return Err(format!("E_TYPE: duplicate {field} path"));}out.push(p.into());
    }Ok(out)
}
fn observed_type(v:&Value)->&'static str{match v{Value::Null=>"null",Value::Bool(_)=>"boolean",Value::Number(n)if n.is_i64()||n.is_u64()=>"integer",
    Value::Number(_)=>"number",Value::String(_)=>"string",Value::Array(_)=>"array",Value::Object(_)=>"object"}}
fn projected(input:&Value,paths:&[String])->Value{
    json!(paths.iter().map(|p|match input.pointer(p){Some(v)=>json!({"present":true,"value":v}),None=>json!({"present":false})}).collect::<Vec<_>>())
}
fn deficiency(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut w=Work::new(q,cancel)?;w.charge(0)?;
    if q.get("absoluteTolerances").is_some(){return Err("E_PROFILE: representation collision analysis currently requires exact JSON observation semantics".into());}
    let rows=engineering::observations(&q["observations"],true)?;
    if rows.iter().any(|r|r.execution_input.is_some()||r.execution_scope.is_some()){
        return Err("E_PROFILE: representation investigation needs direct admitted observations".into());
    }
    let current=paths(&q["currentPaths"],"current")?;let candidates=paths(&q["candidatePaths"],"candidate")?;
    if candidates.iter().any(|p|current.contains(p)){return Err("E_TYPE: candidate distinction is already in current representation".into());}
    let mut groups:BTreeMap<String,Vec<usize>>=BTreeMap::new();let mut missing=Vec::new();
    for(i,row)in rows.iter().enumerate(){w.charge(0)?;
        let absent:Vec<_>=current.iter().filter(|p|row.input.pointer(p).is_none()).collect();
        if !absent.is_empty(){missing.push(json!({"case":row.id,"sourceRoot":row.source_root,"missingPaths":absent}));continue;}
        w.retain(256)?;groups.entry(digest("control.representation.projection",&projected(&row.input,&current))?).or_default().push(i);
    }
    let mut conflicts=Vec::new();let mut pairs=Vec::new();
    for group in groups.values(){for(i,&a)in group.iter().enumerate(){for &b in &group[i+1..]{w.charge(0)?;
        if rows[a].output!=rows[b].output{let conflict=json!({"left":rows[a].id,"right":rows[b].id,
            "leftSource":rows[a].source_root,"rightSource":rows[b].source_root,"projection":projected(&rows[a].input,&current),
            "leftOutput":rows[a].output,"rightOutput":rows[b].output});
            w.retain(resident_bytes(&conflict)?.saturating_mul(3).saturating_add(128))?;
            pairs.push((a,b));conflicts.push(conflict);}
    }}}
    let mut separates:BTreeMap<String,BTreeSet<usize>>=BTreeMap::new();let mut unobserved=Vec::new();
    for path in &candidates{
        let mut set=BTreeSet::new();let mut absent=Vec::new();
        for(index,&(a,b))in pairs.iter().enumerate(){w.charge(0)?;match(rows[a].input.pointer(path),rows[b].input.pointer(path)){
            (Some(x),Some(y))if x!=y=>{w.retain(256)?;set.insert(index);},(Some(_),Some(_))=>{},_=>{w.retain(128)?;absent.push(index);},
        }}
        if !absent.is_empty(){unobserved.push(json!({"path":path,"unmeasuredConflictIndices":absent}));}
        separates.insert(path.clone(),set);
    }
    // Greedy measured set cover chooses useful next distinctions; it is not a
    // proof that the selected variable caused the output or is sufficient later.
    let mut unresolved:BTreeSet<_>=(0..pairs.len()).collect();let mut selected=Vec::<String>::new();
    loop{
        let mut best:Option<(String,BTreeSet<usize>)>=None;
        for(path,indices)in &separates{
            w.charge(0)?;if selected.contains(path){continue;}
            let mut covered=BTreeSet::new();
            for index in indices{w.charge(0)?;if unresolved.contains(index){covered.insert(*index);}}
            if !covered.is_empty() && best.as_ref().is_none_or(|(prior,old)|covered.len()>old.len() || (covered.len()==old.len()&&path<prior)){
                best=Some((path.clone(),covered));
            }
        }
        let Some((path,covered))=best else{break;};w.charge(0)?;for index in &covered{unresolved.remove(index);}selected.push(path);
    }
    let mut expanded=current.clone();expanded.extend(selected.iter().cloned());
    let mut fields=Map::new();let mut types=Map::new();let mut meanings=Vec::new();
    for(index,path)in expanded.iter().enumerate(){w.charge(0)?;let name=format!("feature_{index:04}");
        let mut kinds=BTreeSet::new();for row in &rows{if let Some(value)=row.input.pointer(path){kinds.insert(observed_type(value));}}
        let kind=if kinds.len()==1{*kinds.first().unwrap()}else if kinds.iter().all(|k|matches!(*k,"integer"|"number")){"number"}else{"any"};
        fields.insert(name.clone(),json!({"op":"input","path":path}));types.insert(path.clone(),json!(kind));
        meanings.push(json!({"sourcePath":path,"outputPath":format!("/{name}"),"type":kind,
            "meaning":q["fieldContracts"][path],"valueConversion":"none"}));
    }
    let all_roots:Vec<_>=rows.iter().map(|r|r.source_root.clone()).collect::<BTreeSet<_>>().into_iter().collect();
    let id=q["id"].as_str().filter(|id|!id.is_empty()).unwrap_or("measured-representation");
    let representation=if fields.is_empty(){Value::Null}else{make_mechanism(&json!({"id":id,"program":program(json!({"op":"record","fields":fields}),Map::new()),
        "contract":{"inputTypes":types,"outputType":"object","semantics":{"representation":"measured-field-projection/1","fields":meanings}},
        "sourceRoots":all_roots,"dependencies":[]}))?};
    let suggestions:Vec<_>=separates.into_iter().map(|(path,indices)|json!({"path":path,"separatedConflictIndices":indices,
        "selectedForNextRepresentation":selected.contains(&path),"causalStatus":"not established"})).collect();
    let result=json!({"schema":"asterion.control.representation-investigation/1","state":if !pairs.is_empty(){"observed-aliasing"}else if !missing.is_empty(){"incomplete-observation"}else{"no-observed-aliasing"},
        "measurementSemantics":"exact JSON equality under the explicitly projected available variables","currentPaths":current,"conflicts":conflicts,
        "missingCurrentMeasurements":missing,"candidateDistinctions":suggestions,"missingCandidateMeasurements":unobserved,
        "selectedPaths":selected,"unresolvedConflictIndices":unresolved,"representation":representation,
        "preservation":{"kind":"exact-field-correspondence","argument":"all existing projected fields retain their names, source paths and values; additional fields copy actually observed input variables without conversion"},
        "hypotheses":["missing relevant variable","incomplete observed state","source conflict or noisy target","context or regime change"],
        "causeEstablished":false,"predictiveMechanismConstructed":false,
        "limitations":["separating observed conflicts is not evidence that a predictive law has been learned","the field list is a measurement proposal, not authority to acquire additional data",
            "missing selected input paths remain explicit execution errors","no absence-of-conflict claim extends beyond these developmental observations"],
        "resources":{"structuralWork":w.used,"physicalPhoneMeasurement":false},"independentQualification":false,"canonicalWrite":false});
    w.admit(&result,3)?;Ok(result)
}

fn extend_representation(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut w=Work::new(q,cancel)?;w.charge(0)?;let base=&q["baseline"];validate_mechanism(base)?;
    let semantics=&base["contract"]["semantics"];
    if semantics["representation"]!="measured-field-projection/1" || base["contract"]["outputType"]!="object" {
        return Err("E_PROFILE: representation extension requires an exact retained measured-field projection".into());
    }
    let prior=semantics["fields"].as_array().ok_or("E_TYPE: retained field meanings")?;
    let source=base["program"]["body"]["fields"].as_object().ok_or("E_PROFILE: retained representation must execute its field projection")?;
    if base["program"]["body"]["op"]!="record" || source.len()!=prior.len()
        || base["program"]["functions"].as_object().is_some_and(|f|!f.is_empty()){
        return Err("E_PROFILE: retained representation executable differs from projection profile".into());
    }
    let mut request=q.clone();let mut current=Vec::new();let mut field_contracts=q["fieldContracts"].as_object().cloned().unwrap_or_default();
    for(index,field)in prior.iter().enumerate(){w.charge(0)?;
        let name=format!("feature_{index:04}");let path=field["sourcePath"].as_str().filter(|p|pointer(p)).ok_or("E_PATH: inherited representation source path")?;
        if field["outputPath"]!=format!("/{name}") || source.get(&name)!=Some(&json!({"op":"input","path":path}))
            || base["contract"]["inputTypes"][path]!=field["type"]{
            return Err("E_COMPATIBILITY: retained representation field identity or operational correspondence changed".into());
        }
        if field_contracts.get(path).is_some_and(|new|new!=&field["meaning"]){
            return Err("E_COMPATIBILITY: extension cannot reinterpret an existing field's units or meaning".into());
        }
        field_contracts.insert(path.into(),field["meaning"].clone());current.push(path.to_owned());
        for row in q["observations"].as_array().ok_or("E_TYPE: extension observations required")?{
            w.charge(0)?;
            if let Some(value)=row["input"].pointer(path){
                if !super::matches_type(value,field["type"].as_str().unwrap_or("")){
                    return Err("E_COMPATIBILITY: new evidence is outside an inherited representation type contract".into());
                }
            }
        }
    }
    request["currentPaths"]=json!(current);request["fieldContracts"]=json!(field_contracts);
    request["id"]=json!(q["id"].as_str().filter(|s|!s.is_empty()).unwrap_or(text(base,"id")?));
    let mut result=deficiency(&request,cancel)?;
    if result["representation"].is_null(){return Err("E_PROFILE: empty retained representation cannot be extended without observed fields".into());}
    let mut candidate=result["representation"].clone();
    for(index,field)in prior.iter().enumerate(){
        let path=field["sourcePath"].as_str().ok_or("E_PATH: inherited representation source path")?;
        candidate["contract"]["inputTypes"][path]=base["contract"]["inputTypes"][path].clone();
        candidate["contract"]["semantics"]["fields"][index]=field.clone();
    }
    // The temporary projection builder is not a separately retained mechanism.
    // Keep its observation roots, but do not invent a dependency on that
    // transient envelope or on its pre-migration contract revision.
    let candidate=make_mechanism(&json!({"id":candidate["id"],"program":candidate["program"],"contract":candidate["contract"],
        "sourceRoots":roots(&[base,&candidate])?,"dependencies":dependencies(&[base],&candidate["program"],&[])?,"predecessor":reference(base)}))?;
    result["representation"]=candidate;
    result["predecessor"]=reference(base);
    result["migration"]=json!({"kind":"append-only-exact-field-correspondence","existingFieldCount":prior.len(),
        "historicalDataReinterpreted":false,"newFieldsRequireNewMeasurements":true,"previousMechanismRetainedForRollback":true,
        "activationPerformed":false});
    w.admit(&result,3)?;Ok(result)
}

pub fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    match q["operation"].as_str().unwrap_or(""){
        "cognition.development.architecture.inspect"=>inspect(q,cancel),
        "cognition.development.architecture.transform"=>transform(q,cancel),
        "cognition.development.representation.deficiency"=>deficiency(q,cancel),
        "cognition.development.representation.extend"=>extend_representation(q,cancel),
        _=>Err("E_UNSUPPORTED: operational architecture or representation operation".into()),
    }
}
