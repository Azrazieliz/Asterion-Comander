//! Portable native computation skills. A skill is an immutable executable
//! graph of closed source programs, not a prompt, remote inference endpoint,
//! or a name for a one-off conversation. The host retains any durable files;
//! content digests bind bytes but do not grant provenance or action authority.
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};
use super::{continuation, engineering};

#[path="native_skill_observed_interface.rs"]
mod observed_interface;
#[path="native_skill_observed_evaluation.rs"]
mod observed_evaluation;
#[path="native_skill_observed_transfer.rs"]
mod observed_transfer;

const CAPSULE: &str = "asterion.control.native-computation-skill/1";
const CURSOR: &str = "asterion.control.native-computation-skill-cursor/1";
fn pin(domain: &str, value: &Value) -> Result<String, String> {
    asterion_store::operative::digest(domain, value).map_err(|e| e.to_string())
}
fn object<'a>(v: &'a Value, label: &str) -> Result<&'a Map<String, Value>, String> {
    v.as_object().ok_or_else(|| format!("E_TYPE: {label} must be a record"))
}
fn str_field<'a>(v: &'a Value, key: &str) -> Result<&'a str, String> {
    v[key].as_str().filter(|s| !s.trim().is_empty()).ok_or_else(|| format!("E_TYPE: missing {key}"))
}
fn bound_size(v: &Value, memory: u64) -> Result<(), String> {
    let n=engineering::resident_bytes(v)?.saturating_mul(2);
    if n>memory {return Err(format!("E_RESOURCE: native skill requires at least {n} bytes"));} Ok(())
}
fn cancelled(c: &AtomicBool) -> Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native computation skill".into())}else{Ok(())}}
fn key_name(s:&str)->bool{!s.is_empty()&&s.len()<=72&&s.chars().all(|c|c.is_ascii_alphanumeric()||matches!(c,'-'|'_'|':'))}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn pointer(path:&str)->Result<Vec<String>,String>{
    if path.is_empty(){return Ok(vec![]);} if !path.starts_with('/') {return Err("E_TYPE: skill binding requires a JSON pointer".into());}
    path[1..].split('/').map(|v|{let mut chars=v.chars();let mut decoded=String::new();while let Some(c)=chars.next(){if c!='~'{decoded.push(c);continue;}match chars.next(){Some('0')=>decoded.push('~'),Some('1')=>decoded.push('/'),_=>return Err("E_TYPE: invalid JSON pointer escape".into())}}Ok(decoded)}).collect()
}
fn join(prefix:&str,name:&str)->String{format!("{prefix}/{}",esc(name))}
fn overlap(a:&str,b:&str)->bool{a.is_empty()||b.is_empty()||a==b||a.starts_with(&(b.to_owned()+"/"))||b.starts_with(&(a.to_owned()+"/"))}
pub fn shape(values:&[&Value])->Result<Value,String>{
    if values.is_empty(){return Ok(json!({"kind":"unobserved"}));}
    fn kind(v:&Value)->&'static str{match v{Value::Null=>"null",Value::Bool(_)=>"boolean",Value::String(_)=>"string",Value::Number(n)if n.as_i64().is_some()=>"integer",Value::Number(_)=>"number",Value::Array(_)=>"array",Value::Object(_)=>"record"}}
    let kinds=values.iter().map(|v|kind(v)).collect::<BTreeSet<_>>();
    if kinds.contains("null")&&kinds.len()>1{let vals=values.iter().copied().filter(|v|!v.is_null()).collect::<Vec<_>>();let mut s=shape(&vals)?;s["nullable"]=json!(true);return Ok(s);}
    let kind=if kinds.len()==2&&kinds.contains("number")&&kinds.contains("integer"){"number"}else if kinds.len()==1{*kinds.first().unwrap()}else{
        // Actual relational tuples and mixed source collections carry
        // heterogeneous values. Keep their exact finite observed type
        // alternative set instead of dropping the entire source column.
        let mut groups=BTreeMap::<&str,Vec<&Value>>::new();for &v in values{let k=kind(v);groups.entry(if k=="integer"&&kinds.contains("number"){"number"}else{k}).or_default().push(v);}
        return Ok(json!({"kind":"union","variants":groups.values().map(|g|shape(g)).collect::<Result<Vec<_>,_>>()?}));
    };
    match kind{
        "array"=>{let items=values.iter().flat_map(|v|v.as_array().unwrap().iter()).collect::<Vec<_>>();Ok(json!({"kind":"array","item":shape(&items)?}))},
        "record"=>{let keys=values.iter().flat_map(|v|v.as_object().unwrap().keys()).cloned().collect::<BTreeSet<_>>();let mut fields=Map::new();for k in keys{let observed=values.iter().filter_map(|v|v.get(&k)).collect::<Vec<_>>();let mut s=shape(&observed)?;if observed.len()!=values.len(){s["optional"]=json!(true);}fields.insert(k,s);}Ok(json!({"kind":"record","fields":fields}))},
        _=>Ok(json!({"kind":kind}))
    }
}
fn legacy_projected<'a>(s:&'a Value,path:&str)->Result<Option<&'a Value>,String>{let mut s=s;for part in pointer(path)?{if s["kind"]!="record"{return Ok(None);}let Some(next)=s["fields"].get(&part)else{return Ok(None)};s=next;}Ok(Some(s))}
fn legacy_total_path<'a>(s:&'a Value,path:&str)->Result<Option<&'a Value>,String>{let mut s=s;if s["optional"]==true||s["nullable"]==true{return Ok(None);}for part in pointer(path)?{if s["kind"]!="record"{return Ok(None);}let Some(next)=s["fields"].get(&part)else{return Ok(None)};if next["optional"]==true||next["nullable"]==true{return Ok(None);}s=next;}Ok(Some(s))}
/// A link must prove that every value in the observed producer port shape
/// is admitted by the consumer port, not merely overlap on one sample.
pub fn legacy_compatible(source:&Value,target:&Value)->bool{
    if source["kind"]=="unobserved"||target["kind"]=="unobserved"||source["optional"]==true{return false;}
    if source["nullable"]==true&&target["nullable"]!=true{return false;}
    if source["kind"]=="union"{return source["variants"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(|v|legacy_compatible(v,target)));}
    if target["kind"]=="union"{return target["variants"].as_array().is_some_and(|a|a.iter().any(|v|legacy_compatible(source,v)));}
    if source["kind"]=="integer"&&target["kind"]=="number"{return true;}
    if source["kind"]!=target["kind"]{return false;}
    match source["kind"].as_str(){Some("record")=>target["fields"].as_object().is_some_and(|fields|fields.iter().all(|(k,t)|source["fields"].get(k).map(|s|legacy_compatible(s,t)||t["optional"]==true&&s["optional"]==true&&s["kind"]==t["kind"]).unwrap_or(t["optional"]==true))),Some("array")=>legacy_compatible(&source["item"],&target["item"]),Some(_)=>true,None=>false}
}
// Source-shape projection keeps a finite union of actual possible role
// types. A producer link requires the path on every possible variant;
// observed connector binding may target a known variant-specific path,
// with the assembled complete stage still validated at actual execution.
fn project_contract(shape:&Value,path:&[String],total:bool,all_variants:bool)->Option<Value>{
 if total&&shape["optional"]==true{return None;}
 if path.is_empty(){return Some(shape.clone());}
 if total&&shape["nullable"]==true{return None;}
 if shape["kind"]=="union"{let variants=shape["variants"].as_array()?;let mut found=vec![];for variant in variants{match project_contract(variant,path,total,all_variants){Some(v)=>found.push(v),None if all_variants=>return None,None=>{}}}found.sort_by_key(Value::to_string);found.dedup();return match found.len(){0=>None,1=>found.pop(),_=>Some(json!({"kind":"union","variants":found}))};}
 if shape["kind"]!="record"{return None;}project_contract(shape["fields"].get(&path[0])?,&path[1..],total,all_variants)
}
pub fn observed_port_shape(shape:&Value,path:&[String])->Option<Value>{project_contract(shape,path,false,false)}
pub fn total_port_shape(shape:&Value,path:&[String])->Option<Value>{project_contract(shape,path,true,true)}
fn accepts_null(shape:&Value)->bool{shape["nullable"]==true||shape["kind"]=="null"||shape["kind"]=="union"&&shape["variants"].as_array().is_some_and(|a|a.iter().any(accepts_null))}
fn compatible_type(source:&Value,target:&Value)->bool{
 if source["kind"]=="null"{return accepts_null(target);}
 if source["kind"]=="union"{return source["variants"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(|v|compatible(v,target)));}
 if target["kind"]=="union"{return target["variants"].as_array().is_some_and(|a|a.iter().any(|v|compatible_type(source,v)));}
 if source["kind"]=="integer"&&target["kind"]=="number"{return true;}
 if source["kind"]!=target["kind"]{return false;}
 match source["kind"].as_str(){
  Some("record")=>target["fields"].as_object().is_some_and(|fields|fields.iter().all(|(k,t)|source["fields"].get(k).map(|s|compatible(s,t)).unwrap_or(t["optional"]==true))),
  Some("array")=>compatible(&source["item"],&target["item"]),
  Some("integer"|"number"|"boolean"|"string"|"null")=>true,
  _=>false
 }
}
/// Require actual assignability across every observed producer alternative,
/// including null and nested optional roles, rather than equal outer tags.
pub fn compatible(source:&Value,target:&Value)->bool{
 if source["kind"]=="unobserved"||target["kind"]=="unobserved"||source["optional"]==true&&target["optional"]!=true||source["nullable"]==true&&!accepts_null(target){return false;}
 compatible_type(source,target)
}
pub fn validate_value(v:&Value,s:&Value,path:&str)->Result<(),String>{
    if v.is_null()&&s["nullable"]==true{return Ok(());} let ok=match s["kind"].as_str(){Some("null")=>v.is_null(),Some("boolean")=>v.is_boolean(),Some("string")=>v.is_string(),Some("integer")=>v.as_i64().is_some(),Some("number")=>v.is_number(),Some("unobserved")=>true,Some("union")=>s["variants"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().any(|variant|validate_value(v,variant,path).is_ok())),Some("array")=>{if let Some(a)=v.as_array(){for (i,x) in a.iter().enumerate(){validate_value(x,&s["item"],&join(path,&i.to_string()))?;}true}else{false}},Some("record")=>{if let Some(m)=v.as_object(){for(k,t)in object(&s["fields"],"shape fields")?{if let Some(x)=m.get(k){validate_value(x,t,&join(path,k))?;}else if t["optional"]!=true{return Err(format!("E_INPUT: required native skill input {}",join(path,k)));}}true}else{false}},_=>false};
    if ok{Ok(())}else{Err(format!("E_TYPE: native skill port {path} expects {}",s["kind"]))}
}
/// Value-free identities of all original known inputs, including compact
/// post-freeze independent witness hashes. Later source-disjoint transfer
/// cannot count the same already encountered exact input as new behavior.
pub fn stage_input_witness_digest(value:&Value)->Result<String,String>{pin("control.native-skill.stage-input",value)}
pub fn stage_observed_input_pins(stage:&Value)->Result<BTreeSet<String>,String>{
 let mut inputs=stage["sourceExamples"].as_array().ok_or("E_INTEGRITY: original native stage source examples")?.iter().map(|r|stage_input_witness_digest(&r["input"])).collect::<Result<BTreeSet<_>,_>>()?;
 for row in stage["actualIndependentObservedInterfaceExpansion"]["body"]["actualIndependentRowWitnesses"].as_array().into_iter().flatten(){let digest=str_field(row,"actualIndependentInputDigest")?;if digest.len()!=64||!digest.bytes().all(|b|b.is_ascii_hexdigit()){return Err("E_INTEGRITY: original independent native stage input identity".into());}inputs.insert(digest.to_owned());}
 Ok(inputs)
}
/// An observed connector value cannot establish a previously unobserved
/// collection element type merely because the execution validator accepts an
/// empty-derived wildcard. Retain the same shared type algebra and require
/// actual shape evidence at every bound, nonempty leaf.
pub fn validate_observed_value(value:&Value,shape:&Value,path:&str)->Result<(),String>{
 validate_value(value,shape,path)?;
 fn observed(v:&Value,s:&Value)->bool{
  if v.is_null()&&s["nullable"]==true{return true;}match s["kind"].as_str(){
   Some("unobserved")=>false,
   Some("union")=>s["variants"].as_array().is_some_and(|a|a.iter().any(|variant|validate_value(v,variant,"observed-variant").is_ok()&&observed(v,variant))),
   Some("array")=>v.as_array().is_some_and(|a|a.iter().all(|item|observed(item,&s["item"]))),
   Some("record")=>v.as_object().is_some_and(|o|s["fields"].as_object().is_some_and(|fields|fields.iter().all(|(k,f)|o.get(k).map(|value|observed(value,f)).unwrap_or(f["optional"]==true)))),
   _=>true
  }
 }
 if !observed(value,shape){return Err("E_TYPE: observed connector input requires an actually observed native role type".into());}Ok(())
}
fn input_paths(node:&Value,paths:&mut BTreeSet<String>){match node{Value::Object(v)=>{if v.get("op").and_then(Value::as_str)==Some("input"){paths.insert(v.get("path").and_then(Value::as_str).unwrap_or("").into());}for x in v.values(){input_paths(x,paths);}},Value::Array(v)=>for x in v{input_paths(x,paths);},_=>{}}}
fn original_content_pins(v:&Value)->Result<BTreeSet<String>,String>{
 if v.is_null(){return Ok(BTreeSet::new());}
 let rows=v.as_array().filter(|a|a.len()<=1024).ok_or("E_SCOPE: native skill source content lineage extent")?;let mut pins=BTreeSet::new();
 for p in rows{let p=p.as_str().filter(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("E_INTEGRITY: native skill source content witness")?;pins.insert(p.into());}Ok(pins)
}
fn evidence_support(r:&Value)->Result<Value,String>{
 let id=str_field(r,"sourceId")?;let sha=str_field(r,"sourceSha256")?;let scope=str_field(r,"sourceScopeDigest")?;
 let hex=|p:&str|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit());
 if !hex(sha)||!hex(scope)||!matches!(r["supportKind"].as_str(),Some("construction"|"independent-assessment"|"source-operator")){return Err("E_TYPE: native skill source support identity".into());}
 let mut row=json!({"sourceId":id,"sourceSha256":sha,"sourceScopeDigest":scope,"supportKind":r["supportKind"],"sourceSupportRequiresHostRevalidation":true});
 if let Some(pins)=r.get("originalIndependentWitnessSha256s").filter(|p|!p.is_null()){
  let pins=pins.as_array().filter(|a|a.len()<=96).ok_or("E_SCOPE: native skill upstream witness extent")?;let mut unique=BTreeSet::new();
  for p in pins{if !p.as_str().is_some_and(|p|hex(p)&&unique.insert(p)){return Err("E_INTEGRITY: native skill original upstream witness pin".into());}}
  row["originalIndependentWitnessSha256s"]=json!(unique);
 }
 Ok(row)
}
fn stage_from_candidate(c:&Value,stage:&str,remaining:&mut u64,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
    if c["complete"]!=true||c["externalEffectsAuthorized"]!=false||c["publicationAuthorized"]!=false{return Err("E_EVIDENCE: exact complete source candidate required for native skill".into());}
    let program=&c["program"];engineering::validate_owned_execution(program)?;
    let source=str_field(c,"sourceRoot")?;let original=str_field(c,"originalObjective")?;
    let rows=c["prospectiveEvaluation"].as_array().ok_or("E_EVIDENCE: prospective source examples absent")?;
    let predictive=c["sourceExamplesAreExecutablePredictions"]==true||rows.iter().any(|r|r["evidenceKind"]=="source-executable-prediction-replay");
    let mut paths=BTreeSet::new();input_paths(program,&mut paths);
    let wrapped=paths.iter().filter(|p|!p.is_empty()).all(|p|p=="/problem"||p.starts_with("/problem/"))&&paths.iter().any(|p|!p.is_empty());
    let mut examples=Vec::new();
    for r in rows{
        if r["matched"]!=true{continue;}
        let Some(input)=r.get("input") else{continue;};let Some(actual)=r.get("actual").or_else(||r.get("fusedNativeExecution")).or_else(||r.get("nativeResult")).or_else(||r.get("result"))else{continue;};
        if let Some(expected)=r.get("expected"){if expected!=actual{continue;}}
        let input=if wrapped&&input.get("problem").is_none(){json!({"problem":input})}else{input.clone()};
        examples.push(json!({"input":input,"output":actual,"sourceRowDigest":pin("control.native-skill.source-example",r)?,"evidenceKind":"original-matched-source-observation"}));
    }
    let mut replayed=0u64;
    if examples.len()<2||predictive{
        // Predictive model rows are executable forecasts, not independent observations.
        // Replay the exact source now rather than inherit a reported match.
        // Some real native construction mechanisms retain an expected
        // behavior case and a separate execution receipt, not the complete
        // successful output. Re-execute their own exact source programs
        // under the actual renewable work grant to recover output evidence.
        // Do not infer the result shape from an expected value alone.
        examples.clear();
        for r in rows{
            cancelled(cancel)?;if predictive&&(r["matched"]!=true||r["evidenceKind"]!="source-executable-prediction-replay"){continue;}let Some(raw)=r.get("input")else{continue;};
            if *remaining==0{return Err("E_RESOURCE: native skill source observations require a larger creation work grant".into());}
            let input=if wrapped&&raw.get("problem").is_none(){json!({"problem":raw})}else{raw.clone()};
            let actual=continuation::run(program,&input,&json!({"steps":*remaining,"memoryBytes":memory}),cancel)?;
            let used=actual["receipt"]["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: replayed skill source observation work receipt absent")?;
            if used>*remaining{return Err("E_RESOURCE: source observation exceeded native skill creation grant".into());}*remaining-=used;
            if actual["state"]!="completed"{return Err(format!("E_RESOURCE: source observation did not complete during native skill creation ({})",actual["blocker"]));}
            let result=&actual["result"];
            if r.get("expected").is_some_and(|expected|expected!=result)||predictive&&r.get("actual").is_some_and(|expected|expected!=result)||r["expectedSatisfiable"].as_bool().is_some_and(|v|result["ok"].as_bool()!=Some(v)){return Err("E_EVIDENCE: replayed native source program contradicted its original prospective objective".into());}
            examples.push(json!({"input":input,"output":result,"sourceRowDigest":pin("control.native-skill.source-example",r)?,"evidenceKind":if predictive{"source-executable-prediction-replay"}else{"replayed-exact-source-program"},"actualReplayReceipt":actual["receipt"]}));replayed+=1;
        }
    }
    if examples.len()<2{return Err("E_EVIDENCE: at least two actual matched source observations are required for a native computation skill".into());}
    let input=shape(&examples.iter().map(|e|&e["input"]).collect::<Vec<_>>())?;
    let output=shape(&examples.iter().map(|e|&e["output"]).collect::<Vec<_>>())?;
    let digest=pin("control.target-source-program",program)?;
    let mut support=Vec::new();
    if let Some(rows)=c.get("originalEvidenceSources"){
        for r in rows.as_array().ok_or("E_TYPE: native skill original evidence sources")?{
            support.push(evidence_support(r)?);
            if support.len()>96{return Err("E_RESOURCE: native skill source support extent".into());}
        }
    }
    Ok(json!({"id":stage,"sourceRoot":source,"sourceObjective":original,"sourceCandidateDigest":pin("control.native-skill.candidate",c)?,"program":program,"programDigest":digest,"inputShape":input,"outputShape":output,"sourceInputPaths":paths,"sourceExamples":examples,"sourceExamplesReplayed":replayed,"sourceExamplesAreExecutablePredictions":predictive,"predictionReplayEstablishesMeasuredObservation":false,"independentQualificationEstablished":false,"originalEvidenceSources":support}))
}
pub fn common_record_keys(shape:&Value)->BTreeSet<String>{
 if let Some(fields)=shape["fields"].as_object().filter(|_|shape["kind"]=="record"){return fields.keys().cloned().collect();}
 if shape["kind"]=="union"{let mut variants=shape["variants"].as_array().into_iter().flatten();if let Some(first)=variants.next(){let mut keys=common_record_keys(first);for variant in variants{keys=keys.intersection(&common_record_keys(variant)).cloned().collect();}return keys;}}
 BTreeSet::new()
}
fn collect_ports(shape:&Value,path:&str,out:&mut Vec<(String,Value)>){
    if shape["optional"]==true{return;}
    if !path.is_empty(){out.push((path.to_owned(),shape.clone()));}
    // A nullable value may be linked as a whole; its descendants are not
    // total until actual non-null branch observation.
    if shape["nullable"]==true{return;}
    for key in common_record_keys(shape){if let Some(field)=project_contract(shape,&[key.clone()],true,true){collect_ports(&field,&join(path,&key),out);}}
}
fn port_leaf(path:&str)->String{pointer(path).ok().and_then(|p|p.last().cloned()).unwrap_or_default().to_ascii_lowercase()}
fn index(stages:&[Value],name:&str)->Option<usize>{stages.iter().position(|v|v["id"]==name)}
fn link_record_version(stages:&[Value],row:&Value,origin:&str,strict:bool)->Result<Value,String>{
    let from=str_field(row,"fromStage")?;let to=str_field(row,"toStage")?;
    let from_path=row["fromPath"].as_str().ok_or("E_TYPE: fromPath must be JSON pointer")?;let to_path=row["toPath"].as_str().ok_or("E_TYPE: toPath must be JSON pointer")?;
    let a=index(stages,from).ok_or("E_INPUT: unknown producer stage")?;let b=index(stages,to).ok_or("E_INPUT: unknown consumer stage")?;
    if a>=b{return Err("E_SCOPE: native skill links only from a prior stage to a later stage".into());}
    let src=(if strict{project_contract(&stages[a]["outputShape"],&pointer(from_path)?,true,true)}else{legacy_total_path(&stages[a]["outputShape"],from_path)?.cloned()}).ok_or("E_TYPE: producer port absent, optional, or nullable in original evidence")?;
    let dst=(if strict{project_contract(&stages[b]["inputShape"],&pointer(to_path)?,false,true)}else{legacy_projected(&stages[b]["inputShape"],to_path)?.cloned()}).ok_or("E_TYPE: consumer port absent from original evidence")?;
    if !(if strict{compatible(&src,&dst)}else{legacy_compatible(&src,&dst)}){return Err("E_TYPE: native skill producer/consumer port shapes not demonstrably compatible".into());}
    if !stages[b]["sourceInputPaths"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|p|overlap(p,to_path)) {return Err("E_SCOPE: consumer port is not read by native source program".into());}
    let mut binding=json!({"fromStage":from,"fromPath":from_path,"toStage":to,"toPath":to_path,"producerShape":src,"consumerShape":dst,"bindingOrigin":origin});if strict{binding["typedRoleContractVersion"]=json!(2);}Ok(binding)
}
fn link_record(stages:&[Value],row:&Value,origin:&str)->Result<Value,String>{
 let strict=link_record_version(stages,row,origin,true)?;
 // Preserve exact historical fixed-shape link representation when the
 // stronger proof is identical. A versioned derived link is needed only
 // for actual newly admitted role projection/type behavior.
 if let Ok(legacy)=link_record_version(stages,row,origin,false){let mut previous=strict.clone();previous.as_object_mut().unwrap().remove("typedRoleContractVersion");if previous==legacy{return Ok(legacy);}}
 Ok(strict)
}
/// Automatic links are allowed only after an explicit request to connect
/// equally named output/input ports and only when a unique earlier port
/// matches the observed type. Ambiguous names never select a tool or wire.
fn infer_links(stages:&[Value],prior:&[Value])->Result<(Vec<Value>,Vec<Value>),String>{
    let mut links=prior.to_vec();let mut ambiguity=Vec::new();
    for b in 1..stages.len(){let mut targets=Vec::new();collect_ports(&stages[b]["inputShape"],"",&mut targets);let mut producers=Vec::new();for a in 0..b{let mut fields=Vec::new();collect_ports(&stages[a]["outputShape"],"",&mut fields);for(p,s)in fields{producers.push((a,p,s));}}
        for(target,ty)in targets{if links.iter().any(|l|l["toStage"]==stages[b]["id"]&&l["toPath"].as_str().is_some_and(|p|overlap(p,&target))){continue;}
            if !stages[b]["sourceInputPaths"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|p|overlap(p,&target)){continue;}
            let matches=producers.iter().filter(|(_,path,s)|port_leaf(path)==port_leaf(&target)&&compatible(s,&ty)).collect::<Vec<_>>();
            if let [(a,path,_)]=matches.as_slice(){let row=json!({"fromStage":stages[*a]["id"],"fromPath":path,"toStage":stages[b]["id"],"toPath":target});links.push(link_record(stages,&row,"unique-observed-name-and-shape")?);}
            else if matches.len()>1{ambiguity.push(json!({"toStage":stages[b]["id"],"toPath":target,"candidates":matches.iter().map(|(a,p,_)|json!({"stage":stages[*a]["id"],"path":p})).collect::<Vec<_>>()}));}
        }
    }Ok((links,ambiguity))
}
fn omit_linked(shape:&mut Value,parts:&[String])->Result<(),String>{if parts.is_empty(){*shape=json!({"kind":"supplied-by-upstream","optional":true});return Ok(());}if shape["kind"]=="union"{let variants=shape["variants"].as_array_mut().ok_or("E_INTEGRITY: linked source input variants")?;for variant in variants{omit_linked(variant,parts)?;}return Ok(());}let Some(fields)=shape["fields"].as_object_mut()else{return Err("E_INVARIANT: linked native skill input shape changed".into());};let Some(child)=fields.get_mut(&parts[0])else{return Err("E_INVARIANT: linked native skill field disappeared".into());};omit_linked(child,&parts[1..])?;Ok(())}
fn derived_inputs(stages:&[Value],links:&[Value])->Result<Value,String>{let mut fields=Map::new();for stage in stages{let id=str_field(stage,"id")?;let mut shape=stage["inputShape"].clone();for l in links.iter().filter(|l|l["toStage"]==id){omit_linked(&mut shape,&pointer(l["toPath"].as_str().unwrap_or(""))?)?;}fields.insert(id.into(),shape);}Ok(json!({"kind":"record","fields":fields}))}
fn validate_links(stages:&[Value],links:&[Value])->Result<(),String>{for (i,l) in links.iter().enumerate(){let origin=str_field(l,"bindingOrigin")?;if !matches!(origin,"explicit-owner-link"|"unique-observed-name-and-shape"|"requalified-destination-original-program-link"){return Err("E_EVIDENCE: unrecognized native skill binding origin".into());}let strict=match l.get("typedRoleContractVersion"){None=>false,Some(v)if v.as_u64()==Some(2)=>true,_=>return Err("E_INTEGRITY: native skill typed role contract version".into())};if link_record_version(stages,l,origin,strict)?!=*l{return Err("E_INTEGRITY: native skill link contract changed".into());}if links[..i].iter().any(|p|p["toStage"]==l["toStage"]&&overlap(p["toPath"].as_str().unwrap_or(""),l["toPath"].as_str().unwrap_or(""))){return Err("E_SCOPE: overlapping native skill consumers".into());}}Ok(())}
pub fn create(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    cancelled(cancel)?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);bound_size(q,memory)?;
    let name=str_field(q,"name")?;if !key_name(name){return Err("E_INPUT: native skill name must be an identifier".into());}
    let objective=str_field(q,"objective")?;let source=str_field(q,"sourceRoot")?;
    let candidates=q["candidates"].as_array().filter(|v|!v.is_empty()&&v.len()<=32).ok_or("E_INPUT: one to 32 ordered source projects required")?;
    let mut stages=Vec::new();let mut remaining=q["grant"]["steps"].as_u64().or_else(||q["grant"]["work"].as_u64()).unwrap_or(10000);let initial_remaining=remaining;for (i,c) in candidates.iter().enumerate(){cancelled(cancel)?;stages.push(stage_from_candidate(c,&format!("step{}",i+1),&mut remaining,memory,cancel)?);}
    let mut links=Vec::new();for row in q["links"].as_array().into_iter().flatten(){links.push(link_record(&stages,row,"explicit-owner-link")?);}validate_links(&stages,&links)?;
    let infer=q["inferMatchingPorts"]==true;let (links,ambiguity)=if infer{infer_links(&stages,&links)?}else{(links,vec![])};
    if !ambiguity.is_empty(){return Ok(json!({"state":"skill-binding-ambiguous","candidateBindings":links,"unresolvedPorts":ambiguity,"externalEffectsAuthorized":false,"publicationAuthorized":false}));}
    validate_links(&stages,&links)?;let input_contract=derived_inputs(&stages,&links)?;
    let output_contract=json!({"kind":"record","fields":stages.iter().map(|s|(s["id"].as_str().unwrap().to_owned(),s["outputShape"].clone())).collect::<BTreeMap<_,_>>()});
    let mut body=json!({"schema":CAPSULE,"name":name,"originalObjective":objective,"creationSource":source,"stages":stages,"links":links,"externalInputShape":input_contract,"outputShape":output_contract,"portableStandaloneExecution":true,"ambientCapabilitiesAllowed":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"independentQualificationEstablished":false});
    let mut inherited=BTreeSet::new();for candidate in candidates{inherited.extend(original_content_pins(&candidate["originalSourceContentPins"])?);}if !inherited.is_empty(){body["originalSourceContentPins"]=json!(inherited);}
    let cap=json!({"body":body,"digest":pin("control.native-skill.capsule",&body)?});bound_size(&cap,memory)?;
    Ok(json!({"state":"native-computation-skill-created","capsule":cap,"skillDigest":cap["digest"],"executionEstablished":false,"actualCreationReplaySteps":initial_remaining-remaining,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
}
/// Reuse existing portable competencies without needing their original
/// conversation or reconstructing the programs. Internal edges are remapped
/// by their immutable local stage identities. New cross-capsule edges are
/// subject to exactly the same shape and source-read checks as fresh skills.
pub fn compose(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    cancelled(cancel)?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);bound_size(q,memory)?;
    let name=str_field(q,"name")?;if !key_name(name){return Err("E_INPUT: native skill name must be an identifier".into());}
    let objective=str_field(q,"objective")?;let source=str_field(q,"sourceRoot")?;
    let capsules=q["capsules"].as_array().filter(|v|v.len()>=2&&v.len()<=16).ok_or("E_INPUT: at least two existing native skill capsules required")?;
    let mut stages=Vec::<Value>::new();let mut original_links=Vec::<Value>::new();let mut aliases=BTreeMap::<String,String>::new();let mut lineage=Vec::new();let mut sources=BTreeSet::<String>::new();let mut inherited=BTreeSet::new();
    for (i,cap) in capsules.iter().enumerate(){cancelled(cancel)?;validate_capsule(cap)?;let body=&cap["body"];inherited.extend(original_content_pins(&body["originalSourceContentPins"])?);let source_root=str_field(body,"creationSource")?.to_owned();sources.insert(source_root.clone());sources.extend(body["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
        let mut local=BTreeMap::new();let mut remapped=Vec::new();for stage in body["stages"].as_array().unwrap(){let prior=str_field(stage,"id")?;let next=format!("step{}",stages.len()+1);local.insert(prior.to_owned(),next.clone());aliases.insert(format!("skill{}:{prior}",i+1),next.clone());let mut cloned=stage.clone();cloned["id"]=json!(next);remapped.push(json!({"originalStage":prior,"composedStage":next,"originalProgramDigest":stage["programDigest"]}));stages.push(cloned);}
        for link in body["links"].as_array().unwrap(){let mut row=link.clone();row["fromStage"]=json!(local.get(str_field(link,"fromStage")?).ok_or("E_INVARIANT: original capsule producer missing")?);row["toStage"]=json!(local.get(str_field(link,"toStage")?).ok_or("E_INVARIANT: original capsule consumer missing")?);original_links.push(row);}
        lineage.push(json!({"sourceSkillDigest":cap["digest"],"sourceSkillName":body["name"],"sourceSkillCreationRoot":source_root,"stageCorrespondence":remapped}));
    }
    if stages.len()>32{return Err("E_RESOURCE: composed native skill graph exceeds source capsule stage bound".into());}
    for s in &stages{let id=str_field(s,"id")?;aliases.insert(id.to_owned(),id.to_owned());}
    validate_links(&stages,&original_links)?;let mut links=original_links.clone();
    for row in q["links"].as_array().into_iter().flatten(){let mut resolved=row.clone();let from=str_field(row,"fromStage")?;let to=str_field(row,"toStage")?;resolved["fromStage"]=json!(aliases.get(from).ok_or("E_INPUT: unknown composed producer stage")?);resolved["toStage"]=json!(aliases.get(to).ok_or("E_INPUT: unknown composed consumer stage")?);links.push(link_record(&stages,&resolved,"explicit-owner-link")?);}
    validate_links(&stages,&links)?;let (links,ambiguity)=if q["inferMatchingPorts"]==true{infer_links(&stages,&links)?}else{(links,vec![])};
    if !ambiguity.is_empty(){return Ok(json!({"state":"skill-binding-ambiguous","candidateBindings":links,"unresolvedPorts":ambiguity,"externalEffectsAuthorized":false,"publicationAuthorized":false}));}
    validate_links(&stages,&links)?;let input_contract=derived_inputs(&stages,&links)?;let output_contract=json!({"kind":"record","fields":stages.iter().map(|s|(s["id"].as_str().unwrap().to_owned(),s["outputShape"].clone())).collect::<BTreeMap<_,_>>()});
    let mut body=json!({"schema":CAPSULE,"name":name,"originalObjective":objective,"creationSource":source,"stages":stages,"links":links,"externalInputShape":input_contract,"outputShape":output_contract,"derivedSkillSources":sources,"sourceSkillCapsules":lineage,"retainedOriginalInternalLinkCount":original_links.len(),"portableStandaloneExecution":true,"ambientCapabilitiesAllowed":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"independentQualificationEstablished":false});
    if !inherited.is_empty(){body["originalSourceContentPins"]=json!(inherited);}
    let capsule=json!({"body":body,"digest":pin("control.native-skill.capsule",&body)?});validate_capsule(&capsule)?;bound_size(&capsule,memory)?;
    Ok(json!({"state":"native-computation-skill-created","capsule":capsule,"skillDigest":capsule["digest"],"portableCompositionEstablished":true,"executionEstablished":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
}
/// Internal post-freeze actual source-system qualification can widen the
/// observed typed contract without copying independent held values.
pub fn expand_independently_observed_source_interface(cap:&Value,held:&[Value],source:&Value,memory:u64)->Result<Value,String>{observed_interface::expand(cap,held,source,memory)}
pub fn expand_independently_observed_goal_interface(cap:&Value,assessment:&Value,role:&str,memory:u64)->Result<Value,String>{observed_evaluation::expand(cap,assessment,role,memory)}
pub fn observe_independent_destination_stage_types(origin:&Value,input:&Value,actual:&Value)->Result<Vec<Value>,String>{observed_transfer::observe(origin,input,actual)}
pub fn qualify_independent_destination_graph(origin:&Value,destination:&Value,fit:&[Value],eval:&[Value],receipts:&[Value],memory:u64)->Result<Value,String>{observed_transfer::attach(origin,destination,fit,eval,receipts,memory)}
pub fn known_independent_graph_input_pins(cap:&Value)->Result<BTreeSet<String>,String>{observed_transfer::known_whole_input_pins(cap)}
pub fn whole_input_witness_digest(value:&Value)->Result<String,String>{pin("control.native-skill.inputs",value)}
pub fn validate_capsule(cap:&Value)->Result<(),String>{
    let b=&cap["body"];if b["schema"]!=CAPSULE||cap["digest"]!=pin("control.native-skill.capsule",b)?||b["ambientCapabilitiesAllowed"]!=false||b["externalEffectsAuthorized"]!=false||b["publicationAuthorized"]!=false||b["independentQualificationEstablished"]!=false{return Err("E_INTEGRITY: native skill capsule identity or authority".into());}
    original_content_pins(&b["originalSourceContentPins"])?;
    if let Some(row)=b.get("wholeGraphIndependentAssessmentSource"){if evidence_support(row)?!=*row||row["supportKind"]!="independent-assessment"||!b["preAssessmentCapsuleDigest"].as_str().is_some_and(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit())){return Err("E_INTEGRITY: whole native graph independent source evidence changed".into());}}
    if !key_name(str_field(b,"name")?){return Err("E_TYPE: native skill name".into());}str_field(b,"creationSource")?;str_field(b,"originalObjective")?;
    let stages=b["stages"].as_array().filter(|a|!a.is_empty()&&a.len()<=32).ok_or("E_TYPE: native skill stages")?;
    let mut ids=BTreeSet::new();for (i,s) in stages.iter().enumerate(){let id=str_field(s,"id")?;if id!=format!("step{}",i+1)||!ids.insert(id){return Err("E_TYPE: native skill ordered stage identity".into());}str_field(s,"sourceRoot")?;str_field(s,"sourceCandidateDigest")?;str_field(s,"sourceObjective")?;engineering::validate_owned_execution(&s["program"])?;if s["programDigest"]!=pin("control.target-source-program",&s["program"])?||s["independentQualificationEstablished"]!=false{return Err("E_INTEGRITY: native skill source program identity".into());}
        let rows=s["sourceExamples"].as_array().filter(|v|v.len()>=2).ok_or("E_EVIDENCE: native skill source examples")?;
        if s["sourceExamplesAreExecutablePredictions"]==true&&(s["predictionReplayEstablishesMeasuredObservation"]!=false||rows.iter().any(|r|r["evidenceKind"]!="source-executable-prediction-replay"||r["actualReplayReceipt"].is_null())){return Err("E_EVIDENCE: predictive source replay is not a measured observation".into());}
        if rows.iter().any(|r|r.get("input").is_none()||r.get("output").is_none()||r["sourceRowDigest"].as_str().is_none_or(|v|v.len()!=64)){return Err("E_EVIDENCE: incomplete skill source row".into());}
        let fit_input=shape(&rows.iter().map(|e|&e["input"]).collect::<Vec<_>>())?;let fit_output=shape(&rows.iter().map(|e|&e["output"]).collect::<Vec<_>>())?;observed_interface::validate_stage(s,&fit_input,&fit_output)?;
        if let Some(support)=s.get("originalEvidenceSources"){
            let rows=support.as_array().filter(|a|a.len()<=96).ok_or("E_SCOPE: retained native skill evidence support")?;
            for row in rows{if evidence_support(row)?!=*row{return Err("E_INTEGRITY: native skill original source support changed".into());}}
        }
        super::goal_competence_acquisition::validate_retained_abstraction_manifest(s,b)?;
        if let Some(manifest)=s.get("actualQualifiedBehavioralOperatorManifest"){super::goal_competence_acquisition::validate_behavioral_operator_manifest(s,manifest)?;}
        if let Some(manifest)=s.get("actualHistoricalQualifiedBehavioralOperatorManifest"){super::goal_competence_acquisition::validate_historical_behavioral_operator_manifest(s,b,manifest)?;}
        let mut paths=BTreeSet::new();input_paths(&s["program"],&mut paths);if s["sourceInputPaths"]!=json!(paths){return Err("E_INTEGRITY: native skill source input paths changed".into());}
    }
    let links=b["links"].as_array().ok_or("E_TYPE: native skill links")?;validate_links(stages,links)?;
    if b["externalInputShape"]!=derived_inputs(stages,links)?||b["outputShape"]!=json!({"kind":"record","fields":stages.iter().map(|s|(s["id"].as_str().unwrap().to_owned(),s["outputShape"].clone())).collect::<BTreeMap<_,_>>()}){return Err("E_INTEGRITY: native skill derived input/output contract changed".into());}
    if let Some(interface)=b.get("originalObservedTransitionInterface"){validate_transition_interface(b,interface)?;}observed_transfer::validate_graph(b)?;
    Ok(())
}
/// Preserve exactly qualified reusable abstract productions in their
/// original carrier stage. Ordinary graph composition clones that stage
/// and its source proof, never grants new execution authority.
pub fn attach_qualified_abstraction_manifest(cap:&Value,manifest:&Value,memory:u64)->Result<Value,String>{
 validate_capsule(cap)?;let mut body=cap["body"].clone();let stages=body["stages"].as_array_mut().filter(|a|a.len()==1).ok_or("E_SCOPE: exact original abstraction carrier stage")?;
 stages[0]["actualQualifiedReusableAbstractionManifest"]=manifest.clone();let result=json!({"body":body,"digest":pin("control.native-skill.capsule",&body)?});validate_capsule(&result)?;bound_size(&result,memory)?;Ok(result)
}
/// Attach the compact executable anonymous operator only after its exact
/// current carrier has passed the protected original independent outcome.
pub fn attach_qualified_behavioral_operator(cap:&Value,manifest:&Value,memory:u64)->Result<Value,String>{
 validate_capsule(cap)?;let mut body=cap["body"].clone();let stages=body["stages"].as_array_mut().filter(|a|a.len()==1).ok_or("E_SCOPE: exact behavioral operator carrier stage")?;
 stages[0]["actualQualifiedBehavioralOperatorManifest"]=manifest.clone();let result=json!({"body":body,"digest":pin("control.native-skill.capsule",&body)?});validate_capsule(&result)?;bound_size(&result,memory)?;Ok(result)
}
/// A transferable recurrent role contract is derived only after the actual
/// frozen local transition passed separately observed original transition
/// inputs. This is immutable capability metadata, not a fold template or
/// authority to run new sources. The host still authenticates the exact
/// original independent assessment before retaining the capsule.
fn transition_roles_version(body:&Value,strict:bool)->Result<Option<Value>,String>{
 let Some([stage])=body["stages"].as_array().map(Vec::as_slice)else{return Ok(None);};
 if body["links"].as_array().is_none_or(|a|!a.is_empty()){return Ok(None);}
 let Some(inputs)=stage["inputShape"]["fields"].as_object()else{return Ok(None);};
 let Some(outputs)=stage["outputShape"]["fields"].as_object()else{return Ok(None);};
 let (Some(state),Some(event),Some(next))=(inputs.get("state"),inputs.get("event"),outputs.get("state"))else{return Ok(None);};
 if outputs.len()!=1||!(if strict{compatible(next,state)}else{legacy_compatible(next,state)})||inputs.keys().any(|k|!matches!(k.as_str(),"state"|"event"|"index"|"prefix"|"context"))||
    state["optional"]==true||event["optional"]==true{return Ok(None);}
 if inputs.get("index").is_some_and(|s|s["kind"]!="integer")||inputs.get("prefix").is_some_and(|s|s["kind"]!="array"||!(if strict{compatible(event,&s["item"])}else{legacy_compatible(event,&s["item"])}))||
    inputs.get("context").is_some_and(|s|s["kind"]!="record"){return Ok(None);}
 let path=|n:&str|if inputs.contains_key(n){json!(format!("/step1/{n}"))}else{Value::Null};
 Ok(Some(json!({"stateInputPath":"/step1/state","stateOutputPath":"/step1/state","orderedElementInputPath":"/step1/event",
  "sequenceIndexInputPath":path("index"),"precedingSequenceInputPath":path("prefix"),"unchangedContextInputPath":path("context"),
  "stateInputShape":state,"stateOutputShape":next,"orderedElementInputShape":event})))
}
fn transition_program_digest(body:&Value)->RTransition<String>{
 let stage=&body["stages"][0];let mut program=stage["program"].clone();
 if program["body"]["op"]!="record"||program["body"]["fields"].as_object().is_none_or(|f|f.len()!=1||!f.contains_key("state")){return Err("E_INTEGRITY: original single transition program output wrapper".into());}
 let source=program["body"]["fields"]["state"].take();program["body"]=source;engineering::digest("control.engineering.source",&program)
}
type RTransition<T>=Result<T,String>;
fn validate_transition_interface(body:&Value,proof:&Value)->Result<(),String>{
 let p=&proof["body"];let strict=match p.get("typedRoleContractVersion"){None=>false,Some(v)if v.as_u64()==Some(2)=>true,_=>return Err("E_INTEGRITY: original transition typed role contract version".into())};let Some(roles)=transition_roles_version(body,strict)?else{return Err("E_INTEGRITY: original transition interface no longer composable".into());};
 let hex=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));
 if proof["digest"]!=pin("control.native-skill.original-observed-transition-interface",p)?||p["schema"]!="asterion.control.original-observed-transition-interface/1"||p["roles"]!=roles||
    p["stageProgramDigest"]!=body["stages"][0]["programDigest"]||p["actualFrozenLocalProgramDigest"]!=transition_program_digest(body)?||
    !hex(&p["originalObservedAlignmentDigest"])||!hex(&p["actualIndependentLocalEvidenceDigest"])||!hex(&p["actualIndependentLocalResultDigest"])||
    p["actualFreshIndependentTransitionCount"].as_u64().is_none_or(|n|n<2)||p["actualIndependentOriginalTransitionsPassed"]!=true||
    p["freshDestinationSequenceOutcomeEstablished"]!=false||p["externalEffectsAuthorized"]!=false||
    body["stages"][0]["originalEvidenceSources"].as_array().is_none_or(|a|!a.iter().any(|r|r["supportKind"]=="independent-assessment")){
      return Err("E_INTEGRITY: original observed transition qualification identity changed".into());}
 Ok(())
}
pub fn with_observed_transition_interface(cap:&Value,alignment:&Value,assessment:&Value)->Result<Value,String>{
 validate_capsule(cap)?;let mut body=cap["body"].clone();let Some(roles)=transition_roles_version(&body,true)?else{return Ok(cap.clone());};
 if assessment["state"]!="evaluated"||assessment["passed"]!=true||assessment["programDigest"]!=transition_program_digest(&body)?||
   assessment["results"].as_array().is_none_or(|a|a.len()<2||a.iter().any(|r|r["partition"]!="evaluation"||r["passed"]!=true)){
      return Err("E_EVIDENCE: exact original local transition assessment required".into());}
 let mut p=json!({"schema":"asterion.control.original-observed-transition-interface/1","roles":roles,"stageProgramDigest":body["stages"][0]["programDigest"],
   "actualFrozenLocalProgramDigest":assessment["programDigest"],"originalObservedAlignmentDigest":alignment,
   "actualIndependentLocalEvidenceDigest":assessment["evidenceDigest"],"actualIndependentLocalResultDigest":assessment["resultDigest"],
   "actualFreshIndependentTransitionCount":assessment["results"].as_array().unwrap().len(),"actualIndependentOriginalTransitionsPassed":true,
   "freshDestinationSequenceOutcomeEstablished":false,"externalEffectsAuthorized":false});
 if transition_roles_version(&body,false)?.as_ref()!=Some(&p["roles"]){p["typedRoleContractVersion"]=json!(2);}
 body["originalObservedTransitionInterface"]=json!({"body":p,"digest":pin("control.native-skill.original-observed-transition-interface",&p)?});
 let result=json!({"body":body,"digest":pin("control.native-skill.capsule",&body)?});validate_capsule(&result)?;Ok(result)
}
/// Attach only the independent whole-graph assessment identity to the
/// otherwise unchanged portable program. Stage qualification is not implied.
pub fn with_whole_graph_assessment(cap:&Value,source:&Value)->Result<Value,String>{
 validate_capsule(cap)?;let assessed=evidence_support(source)?;let mut body=cap["body"].clone();
 let mut pins=original_content_pins(&body["originalSourceContentPins"])?;pins.insert(str_field(&assessed,"sourceSha256")?.to_owned());pins.extend(original_content_pins(&assessed["originalIndependentWitnessSha256s"])?);
 let mut roots=body["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();roots.insert(str_field(&assessed,"sourceId")?.to_owned());
 body["derivedSkillSources"]=json!(roots);body["originalSourceContentPins"]=json!(pins);body["wholeGraphIndependentAssessmentSource"]=assessed;
 body["preAssessmentCapsuleDigest"]=cap["digest"].clone();
 let retained=json!({"body":body,"digest":pin("control.native-skill.capsule",&body)?});validate_capsule(&retained)?;Ok(retained)
}
fn insert_port(dst:&mut Value,parts:&[String],input:&Value)->Result<(),String>{
    if parts.is_empty(){if dst!=input{return Err("E_INPUT: external native skill input conflicts with upstream output".into());}return Ok(());}
    if dst.is_null(){*dst=json!({});}
    let target=dst.as_object_mut().ok_or("E_TYPE: native skill consumer parent is not a record")?;
    if parts.len()==1{match target.get(&parts[0]){Some(existing)if existing!=input=>return Err(format!("E_INPUT: linked native skill port {} was also supplied with a conflicting external value",parts[0])),Some(_)=>{},None=>{target.insert(parts[0].clone(),input.clone());}}return Ok(());}
    let v=target.entry(parts[0].clone()).or_insert_with(||json!({}));insert_port(v,&parts[1..],input)
}
pub fn stage_input(body:&Value,inputs:&Value,results:&Value,i:usize)->Result<Value,String>{
    let stage=&body["stages"][i];let id=str_field(stage,"id")?;let links=body["links"].as_array().unwrap();let mut value=inputs.get(id).cloned().unwrap_or(Value::Null);let supplied=inputs.get(id).is_some();
    for link in links.iter().filter(|r|r["toStage"]==id){let from=str_field(link,"fromStage")?;let from_path=link["fromPath"].as_str().unwrap();let to_path=link["toPath"].as_str().unwrap();let result=results.get(from).ok_or("E_INVARIANT: producer stage incomplete")?;let v=result.pointer(from_path).ok_or("E_SCOPE: actual upstream output omitted linked port")?;
        validate_value(v,&link["producerShape"],from_path)?;validate_value(v,&link["consumerShape"],to_path)?;
        if to_path.is_empty()&&!supplied{value=v.clone();}else{insert_port(&mut value,&pointer(to_path)?,v)?;}
    }
    if value.is_null()&&!supplied&&stage["inputShape"]["kind"]=="record"{value=json!({});}validate_value(&value,&stage["inputShape"],id)?;Ok(value)
}
/// A finite fit sample describes observed interface evidence, not the
/// complete domain of an executable program. For an explicit owner run of a
/// single closed computation, reopen unseen nested data at the exact static
/// source operand paths. Keep strict scalar roles and every other field.
/// This is an isolated execution attempt, not a widened qualified contract.
fn validate_explicit_data_shape(v:&Value,s:&Value,path:&str,relax:&BTreeSet<String>)->Result<(),String>{
 if relax.contains(path){
  if s["kind"]=="record"&&v.is_object()||s["kind"]=="array"&&v.is_array(){return Ok(());}
 }
 if v.is_null()&&s["nullable"]==true{return Ok(());}
 match s["kind"].as_str(){
  Some("union")=>{if s["variants"].as_array().is_some_and(|a|a.iter().any(|r|validate_explicit_data_shape(v,r,path,relax).is_ok())){Ok(())}else{validate_value(v,s,path)}},
  Some("record")if v.is_object()=>{for(k,t)in object(&s["fields"],"explicit data shape fields")?{if let Some(x)=v.get(k){validate_explicit_data_shape(x,t,&join(path,k),relax)?;}else if t["optional"]!=true{return Err(format!("E_INPUT: required native skill input {}",join(path,k)));}}Ok(())},
  Some("array")if v.is_array()=>{for(i,x)in v.as_array().unwrap().iter().enumerate(){validate_explicit_data_shape(x,&s["item"],&join(path,&i.to_string()),relax)?;}Ok(())},
  _=>validate_value(v,s,path)
 }
}
fn stage_execution_input(body:&Value,inputs:&Value,results:&Value,i:usize,explicit:bool,record_unobserved:bool)->Result<(Value,Value),String>{
 match stage_input(body,inputs,results,i){
  Ok(value)=>{
   if !record_unobserved{return Ok((value,Value::Null));}
   // Empty fitted collections may have had no observed element type.
   // The exact native program accepts the current container, but this
   // is actual execution on new data, not evidence that the frozen
   // observed interface already covered it. Preserve that distinction
   // for automatic pure owner-objective computations too.
   let stage=&body["stages"][i];let mut gaps=BTreeSet::new();
   for path in stage["sourceInputPaths"].as_array().into_iter().flatten().filter_map(Value::as_str){
    let Some(actual)=value.pointer(path)else{continue;};let Some(observed)=project_contract(&stage["inputShape"],&pointer(path)?,false,false)else{continue;};
    if matches!(observed["kind"].as_str(),Some("array"|"record"))&&validate_value(actual,&observed,path).is_ok()&&validate_observed_value(actual,&observed,path).is_err(){gaps.insert(path.to_owned());}
   }
   if gaps.is_empty(){return Ok((value,Value::Null));}
   return Ok((value,json!({"actualExactDirectContainerOperandPaths":gaps,"actualFrozenProgramDigest":stage["programDigest"],"actualOriginalObservedInputShapeDigest":pin("control.native-skill.observed-input-shape",&stage["inputShape"])?,"actualInputOutsidePreviouslyObservedShape":true,"actualExistingExactNativeInputContractAccepted":true,"actualIndependentTransferOrInterfaceExpansionEstablished":false,"externalEffectsAuthorized":false})));
  },
  Err(original)=>{
   if !explicit||i!=0||body["stages"].as_array().is_none_or(|a|a.len()!=1)||body["links"].as_array().is_none_or(|a|!a.is_empty())||
     body["externalEffectsAuthorized"]!=false||body["ambientCapabilitiesAllowed"]!=false{return Err(original);}
   let stage=&body["stages"][i];let id=str_field(stage,"id")?;let Some(value)=inputs.get(id)else{return Err(original);};
   engineering::validate_owned_execution(&stage["program"])?;
   let mut relax=BTreeSet::new();
   for path in stage["sourceInputPaths"].as_array().into_iter().flatten().filter_map(Value::as_str){
    let Some(actual)=value.pointer(path)else{return Err(original);};
    let Some(observed)=project_contract(&stage["inputShape"],&pointer(path)?,false,false)else{return Err(original);};
    if validate_value(actual,&observed,path).is_ok(){continue;}
    // Only the directly consumed container may have unobserved members,
    // nesting, element count, or alternative nested data types. The actual
    // native interpreter must evaluate every value it subsequently reads.
    let one=|x:&Value|(x["kind"]=="record"&&actual.is_object())||(x["kind"]=="array"&&actual.is_array());
    if one(&observed)||observed["kind"]=="union"&&observed["variants"].as_array().is_some_and(|v|v.iter().any(one)){relax.insert(path.to_owned());}else{return Err(original);}
   }
   if relax.is_empty(){return Err(original);}
   validate_explicit_data_shape(value,&stage["inputShape"],"", &relax)?;
   // If a direct child path was consumed as well, the loop above checked
   // it against its own source-derived port shape, even when a parent was
   // reopened as variable data.
   Ok((value.clone(),json!({"actualOriginalObservedInterfaceMismatch":original,"actualExactDirectContainerOperandPaths":relax,"actualFrozenProgramDigest":stage["programDigest"],"actualOriginalObservedInputShapeDigest":pin("control.native-skill.observed-input-shape",&stage["inputShape"])?,"actualInputOutsidePreviouslyObservedShape":true,"actualIndependentTransferOrInterfaceExpansionEstablished":false,"externalEffectsAuthorized":false})))
  }
 }
}
fn execution_interface_receipt(stage:&Value,input_evidence:Value,output:&Value,id:&str,explicit:bool)->Result<Value,String>{
 let output_mismatch=match validate_value(output,&stage["outputShape"],id){Ok(())=>Value::Null,Err(e)if explicit&&!input_evidence.is_null()=>json!(e),Err(e)=>return Err(e)};
 if input_evidence.is_null(){return Ok(Value::Null);}
 let mut receipt=json!({"actualOriginalObservedOutputShapeMismatch":output_mismatch,"actualOriginalFrozenOutputShapeDigest":pin("control.native-skill.observed-output-shape",&stage["outputShape"])?,"actualIndependentOutcomeQualificationEstablished":false,"actualObservedInterfaceChanged":false,"externalEffectsAuthorized":false});if explicit{receipt["actualExplicitUnobservedDataExecution"]=input_evidence;}else{receipt["actualNativeUnobservedContainerExecution"]=input_evidence;}Ok(receipt)
}
fn seal(value:Value)->Result<Value,String>{Ok(json!({"value":value,"digest":pin("control.native-skill.cursor",&value)?}))}
pub fn start(q:&Value,cancel:&AtomicBool)->Result<Value,String>{start_mode(q,cancel,false)}
/// Ordinary explicit user invocation only; strict connectors, links,
/// qualification replay, and automated workflows retain their old contract.
pub fn start_explicit(q:&Value,cancel:&AtomicBool)->Result<Value,String>{start_mode(q,cancel,true)}
fn start_mode(q:&Value,cancel:&AtomicBool,explicit:bool)->Result<Value,String>{
    cancelled(cancel)?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);bound_size(q,memory)?;let cap=&q["capsule"];validate_capsule(cap)?;let input=object(&q["inputs"],"native skill inputs")?;
    let id=str_field(q,"requestId")?;if !key_name(id){return Err("E_INPUT: native skill request identity must be an identifier".into());}
    if input.keys().any(|k|index(cap["body"]["stages"].as_array().unwrap(),k).is_none()){return Err("E_INPUT: unknown external native skill stage input".into());}
    let mut body=json!({"schema":CURSOR,"capsule":cap,"requestId":id,"externalInputs":q["inputs"],"externalInputDigest":pin("control.native-skill.inputs",&q["inputs"] )?,"nextStage":0,"results":{},"stageReceipts":[],"child":null,"childInputDigest":null,"totalSteps":0,"actualSourceObservedContainerEvidenceVersion":"1"});
    if explicit{body["actualExplicitUnobservedDataExecutionAllowed"]=json!(true);}
    Ok(json!({"state":"suspended","checkpoint":seal(body)?,"requestId":id,"externalEffectsAuthorized":false}))
}
fn cursor_valid(v:&Value)->Result<(),String>{
    if v["schema"]!=CURSOR||v["externalInputDigest"]!=pin("control.native-skill.inputs",&v["externalInputs"])?{return Err("E_INTEGRITY: native skill input checkpoint changed".into());}validate_capsule(&v["capsule"])?;
    let stages=v["capsule"]["body"]["stages"].as_array().unwrap();let at=v["nextStage"].as_u64().ok_or("E_TYPE: native skill cursor stage")? as usize;let receipts=v["stageReceipts"].as_array().ok_or("E_TYPE: native skill stage receipts")?;
    let results=object(&v["results"],"native skill results")?;if at>stages.len()||receipts.len()!=at||results.len()!=at{return Err("E_INTEGRITY: native skill stage cursor mismatch".into());}
    for (i,s) in stages[..at].iter().enumerate(){let id=str_field(s,"id")?;let r=&receipts[i];let output=results.get(id).ok_or("E_INTEGRITY: retained stage output absent")?;let(input,exploration)=stage_execution_input(&v["capsule"]["body"],&v["externalInputs"],&v["results"],i,v["actualExplicitUnobservedDataExecutionAllowed"]==true,v["actualSourceObservedContainerEvidenceVersion"]=="1")?;
        if r["stageId"]!=id||r["programDigest"]!=s["programDigest"]||r["inputDigest"]!=pin("control.native-skill.stage-input",&input)?||r["outputDigest"]!=pin("control.native-skill.stage-output",output)?||r["actualObservedInterfaceExploration"]!=execution_interface_receipt(s,exploration,output,id,v["actualExplicitUnobservedDataExecutionAllowed"]==true)?{return Err("E_INTEGRITY: retained native skill stage receipt changed".into());}}
    if v["child"].is_null()!=v["childInputDigest"].is_null(){return Err("E_INTEGRITY: native skill child continuation mismatch".into());}Ok(())
}
pub fn resume(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let grant=q["grant"]["steps"].as_u64().or_else(||q["grant"]["work"].as_u64()).unwrap_or(10000);let cp=&q["checkpoint"];
    if cp["digest"]!=pin("control.native-skill.cursor",&cp["value"])?{return Err("E_INTEGRITY: native skill execution checkpoint".into());}bound_size(cp,memory)?;
    let mut v=cp["value"].clone();cursor_valid(&v)?;
    let mut used=0u64;let mut blocker=Value::Null;
    loop{
        let at=v["nextStage"].as_u64().unwrap() as usize;let count=v["capsule"]["body"]["stages"].as_array().unwrap().len();
        if at==count{let mut result=json!({"schema":"asterion.control.native-computation-skill-execution/1","state":"completed","requestId":v["requestId"],"skillDigest":v["capsule"]["digest"],"externalInputDigest":v["externalInputDigest"],"results":v["results"],"stageReceipts":v["stageReceipts"],"totalSteps":v["totalSteps"],"stepsThisGrant":used,"executionEstablished":true,"independentQualificationEstablished":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});if v["stageReceipts"].as_array().is_some_and(|rs|rs.iter().any(|r|!r["actualObservedInterfaceExploration"].is_null())){result["actualUnobservedDataExecutionOccurred"]=json!(true);}return Ok(result);}
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"cancelled"});break;} if used>=grant{blocker=json!({"kind":"work-grant"});break;}
        let(input,exploration)=stage_execution_input(&v["capsule"]["body"],&v["externalInputs"],&v["results"],at,v["actualExplicitUnobservedDataExecutionAllowed"]==true,v["actualSourceObservedContainerEvidenceVersion"]=="1")?;let input_digest=pin("control.native-skill.stage-input",&input)?;
        let stage=v["capsule"]["body"]["stages"][at].clone();let id=str_field(&stage,"id")?;
        if v["child"].is_null(){v["child"]=continuation::start(&stage["program"],&input)?;v["childInputDigest"]=json!(input_digest);}else if v["childInputDigest"]!=input_digest{return Err("E_INTEGRITY: native skill child input changed".into());}
        let held=engineering::resident_bytes(&v)?.saturating_mul(2);let Some(available)=memory.checked_sub(held).filter(|n|*n>0)else{blocker=json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)});break;};
        let child=continuation::resume(&v["child"],&json!({"steps":grant-used,"memoryBytes":available}),cancel)?;
        let work=child["receipt"]["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: native skill execution work receipt")?;if work>grant-used{return Err("E_RESOURCE: native skill child exceeded work grant".into());}used=used.saturating_add(work);v["totalSteps"]=json!(v["totalSteps"].as_u64().unwrap_or(0).saturating_add(work));
        match child["state"].as_str(){
            Some("completed")=>{let result=child["result"].clone();let interface=execution_interface_receipt(&stage,exploration,&result,id,v["actualExplicitUnobservedDataExecutionAllowed"]==true)?;let mut r=json!({"stageId":id,"sourceRoot":stage["sourceRoot"],"programDigest":stage["programDigest"],"inputDigest":input_digest,"outputDigest":pin("control.native-skill.stage-output",&result)?,"actualNativeExecutionReceipt":child["receipt"]});if !interface.is_null(){r["actualObservedInterfaceExploration"]=interface;}v["results"][id]=result;v["stageReceipts"].as_array_mut().unwrap().push(r);v["child"]=Value::Null;v["childInputDigest"]=Value::Null;v["nextStage"]=json!(at+1);}
            Some("suspended")=>{v["child"]=child["checkpoint"].clone();blocker=child["blocker"].clone();engineering::include_parent_memory(&mut blocker,held);break;}
            Some("blocked")=>return Ok(json!({"state":"blocked","requestId":v["requestId"],"skillDigest":v["capsule"]["digest"],"stageId":id,"completedStageReceipts":v["stageReceipts"],"blocker":child["blocker"],"stepsThisGrant":used,"executionEstablished":false,"externalEffectsAuthorized":false})),
            _=>return Err("E_INVARIANT: native skill child execution state".into())
        }
    }
    Ok(json!({"state":"suspended","requestId":v["requestId"],"checkpoint":seal(v.clone())?,"completedStageCount":v["nextStage"],"stepsThisGrant":used,"blocker":blocker,"externalEffectsAuthorized":false}))
}

#[path="native_skill_exact_transport.rs"] mod exact_transport;
pub fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{match q["operation"].as_str(){
    Some("cognition.integration.native_skill.exact_transport")=>exact_transport::execute(q,|r|execute(r,cancel)),
    Some("cognition.integration.native_skill.create")=>create(q,cancel),
    Some("cognition.integration.native_skill.compose")=>compose(q,cancel),
    Some("cognition.integration.native_skill.inspect")=>{validate_capsule(&q["capsule"])?;Ok(json!({"state":"valid-portable-native-computation-skill","skillDigest":q["capsule"]["digest"],"definition":q["capsule"]["body"],"externalEffectsAuthorized":false,"independentQualificationEstablished":false}))},
    Some("cognition.integration.native_skill.start")=>start(q,cancel),
    Some("cognition.integration.native_skill.resume")=>resume(q,cancel),
    _=>Err("E_UNSUPPORTED: native computation skill operation".into())}}

/// Rebuild an origin portable program's capsule with actual fresh local
/// destination execution evidence only. Historical origin examples are
/// used for validation of the origin identity and never copied. The new
/// source examples remain executable predictions, not independent outcome
/// labels. A separate destination holdout assessment is required.
pub fn rebase_from_fresh_executions(origin:&Value,objective:&str,source:&str,fresh:&[Value],support:&[Value],historical:&Value,origin_lease_digest:&str,cancel:&AtomicBool)->Result<Value,String>{
    validate_capsule(origin)?;if fresh.len()<2||fresh.len()>48||objective.trim().is_empty()||source.trim().is_empty(){return Err("E_SCOPE: fresh destination native program observations required".into());}
    let original=&origin["body"];let old=original["stages"].as_array().unwrap();let mut stages=Vec::new();let mut inherited=original_content_pins(historical)?;inherited.extend(original_content_pins(&original["originalSourceContentPins"])?);
    for r in old.iter().flat_map(|s|s["originalEvidenceSources"].as_array().into_iter().flatten()){if let Some(p)=r["sourceSha256"].as_str(){inherited.insert(p.into());}inherited.extend(original_content_pins(&r["originalIndependentWitnessSha256s"])?);}
    for (i,s) in old.iter().enumerate(){
        cancelled(cancel)?;let id=str_field(s,"id")?;let mut examples=Vec::new();let mut distinct=BTreeSet::new();
        for row in fresh{
            let actual=&row["actualExecution"];
            if actual["state"]!="completed"||actual["skillDigest"]!=origin["digest"]||actual["executionEstablished"]!=true||actual["externalEffectsAuthorized"]!=false||
                actual["externalInputDigest"]!=pin("control.native-skill.inputs",&row["freshOriginalInput"])?{
                return Err("E_EVIDENCE: exact fresh destination native execution receipt required".into());
            }
            let output=actual["results"].get(id).ok_or("E_EVIDENCE: fresh destination stage output absent")?;
            let receipt=actual["stageReceipts"].as_array().and_then(|a|a.get(i)).ok_or("E_EVIDENCE: fresh destination stage receipt absent")?;
            // Actual pure standalone exploration must be available to the
            // cumulative acquisition path, not discarded solely because its
            // data exceeded sample-derived original structure. Reconstruct
            // precisely the admission and result receipt from the original
            // immutable program. This still supplies predictions, never
            // independent correctness labels or a new permitted effect.
            let observed=&receipt["actualObservedInterfaceExploration"];
            let explicit=observed["actualExplicitUnobservedDataExecution"].is_object();
            let recorded_gap=observed["actualNativeUnobservedContainerExecution"].is_object()||observed["actualExplicitUnobservedDataExecution"]["actualExistingExactNativeInputContractAccepted"]==true;
            let(input,exploration)=stage_execution_input(original,&row["freshOriginalInput"],&actual["results"],i,explicit,recorded_gap)?;
            if receipt["stageId"]!=id||receipt["programDigest"]!=s["programDigest"]||
                receipt["inputDigest"]!=pin("control.native-skill.stage-input",&input)?||
                receipt["outputDigest"]!=pin("control.native-skill.stage-output",output)?||
                receipt["actualObservedInterfaceExploration"]!=execution_interface_receipt(s,exploration,output,id,explicit)?{return Err("E_INTEGRITY: fresh destination native stage lineage or exact interface admission changed".into());}
            distinct.insert(pin("control.native-skill.stage-input",&input)?);
            examples.push(json!({"input":input,"output":output,"sourceRowDigest":pin("control.native-skill.destination-example",&json!({"originProgramDigest":s["programDigest"],"actualOriginalInputWitness":row["originalInputWitness"],"actualStageReceipt":receipt}))?,
              "evidenceKind":"source-executable-prediction-replay","actualReplayReceipt":receipt}));
        }
        let input=shape(&examples.iter().map(|r|&r["input"]).collect::<Vec<_>>())?;
        let output=shape(&examples.iter().map(|r|&r["output"]).collect::<Vec<_>>())?;
        let sources=support.iter().map(|r|{let row=json!({"sourceId":r["sourceId"],"sourceSha256":r["sourceSha256"],"sourceScopeDigest":r["sourceScopeDigest"],"originalIndependentWitnessSha256s":r["originalIndependentWitnessSha256s"],"supportKind":if r["partition"]=="construction-replay"{"construction"}else{"independent-assessment"}});evidence_support(&row)}).collect::<Result<Vec<_>,String>>()?;
        let carried=super::goal_competence_acquisition::rebase_historical_abstraction(s,origin,origin_lease_digest,historical)?;
        let carried_behavior=super::goal_competence_acquisition::rebase_historical_behavioral_operator(s,origin,origin_lease_digest,historical)?;
        let mut rebased_stage=json!({"id":id,"sourceRoot":source,"sourceObjective":objective,"sourceCandidateDigest":pin("control.native-skill.destination-program",&json!({"originProgramDigest":s["programDigest"],"destinationSource":source,"freshSourceEvidence":sources}))?,
            "program":s["program"],"programDigest":s["programDigest"],"inputShape":input,"outputShape":output,"sourceInputPaths":s["sourceInputPaths"],
            "sourceExamples":examples,"sourceExamplesReplayed":fresh.len(),"sourceExamplesAreExecutablePredictions":true,
            "predictionReplayEstablishesMeasuredObservation":false,"independentQualificationEstablished":false,"originalEvidenceSources":sources,
            "distinctFreshStageInputCount":distinct.len()});if carried.is_object(){rebased_stage["actualHistoricalQualifiedAbstractionCarrier"]=carried;}if carried_behavior.is_object(){rebased_stage["actualHistoricalQualifiedBehavioralOperatorManifest"]=carried_behavior;}stages.push(rebased_stage);
    }
    let mut links=Vec::new();
    for link in original["links"].as_array().unwrap(){links.push(link_record(&stages,link,"requalified-destination-original-program-link")?);}
    validate_links(&stages,&links)?;
    let external=derived_inputs(&stages,&links)?;
    let output=json!({"kind":"record","fields":stages.iter().map(|s|(s["id"].as_str().unwrap().to_owned(),s["outputShape"].clone())).collect::<BTreeMap<_,_>>()});
    let digest=pin("control.native-skill.destination-rebase",&json!([origin["digest"],source,objective]))?;
    let body=json!({"schema":CAPSULE,"name":format!("destination-requalified-{}",&digest[..24]),"originalObjective":objective,"creationSource":source,
      "stages":stages,"links":links,"externalInputShape":external,"outputShape":output,"derivedSkillSources":support.iter().filter_map(|r|r["sourceId"].as_str()).collect::<BTreeSet<_>>(),
      "originProgramArtifactDigest":origin["digest"],"originalSourceContentPins":inherited,"historicalSourceExampleValuesRetained":false,"portableStandaloneExecution":true,"ambientCapabilitiesAllowed":false,
      "externalEffectsAuthorized":false,"publicationAuthorized":false,"independentQualificationEstablished":false});
    let out=json!({"body":body,"digest":pin("control.native-skill.capsule",&body)?});validate_capsule(&out)?;Ok(out)
}
