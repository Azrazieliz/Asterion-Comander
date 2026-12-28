//! Learn an executable anonymous operator from the *behavior* of
//! independently qualified, heterogeneous original source procedures.
//! Structural typing proposes correspondences; cross-family native
//! execution establishes their observed semantic overlap; pooled original
//! construction behavior constrains new symbolic program invention. No
//! historical or current held outcome enters the learner.
use super::{sha,esc,st,R,engineering,native_skill,inverse_lift,program_abstraction};
use crate::cognition::continuation;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: cross-family behavioral abstraction".into())}else{Ok(())}}
fn input(path:&str)->Value{json!({"op":"input","path":path})}
fn unesc(s:&str)->String{s.replace("~1","/").replace("~0","~")}
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn possible(a:&Value,b:&Value)->bool{native_skill::compatible(a,b)||native_skill::compatible(b,a)}
fn assessment_pins(stage:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();for r in stage["originalEvidenceSources"].as_array().into_iter().flatten().filter(|r|r["supportKind"]=="independent-assessment"){
 out.extend(r["sourceSha256"].as_str().map(str::to_owned));out.extend(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}out}
fn eligible(cap:&Value)->Option<(&Value,&str)>{
 let [stage]=cap["body"]["stages"].as_array()?.as_slice()else{return None;};
 if !inverse_lift::complete_forward_qualified(cap)||!stage["actualIndependentObservedInterfaceExpansion"].is_object()||assessment_pins(stage).is_empty()||stage["sourceExamples"].as_array()?.len()<2{return None;}
 let output=stage["outputShape"]["fields"].as_object()?;if output.len()!=1||stage["program"]["body"]["op"]!="record"{return None;}
 let (role,_)=output.iter().next()?;if stage["program"]["body"]["fields"].as_object()?.len()!=1||!stage["program"]["body"]["fields"].as_object()?.contains_key(role){return None;}Some((stage,role))
}
pub(super) fn available(q:&Value,mapping:&Value)->bool{let inputs=mapping["inputRoles"].as_array().map_or(0,Vec::len);inputs>0&&q["skills"].as_object().into_iter().flatten().filter(|(_,cap)|eligible(cap).is_some()).take(2).count()>=2}
fn role_assignments(stage:&Value,mapping:&Value,limit:u64,c:&AtomicBool)->R<Vec<(BTreeMap<String,String>,u64)>>{
 let Some(fields)=stage["inputShape"]["fields"].as_object().filter(|f|!f.is_empty()&&f.values().all(|v|v["optional"]!=true))else{return Ok(vec![]);};
 let mut choices=vec![];for(role,shape)in fields{
  let mut options=mapping["inputRoles"].as_array().into_iter().flatten().filter(|r|r["shape"]["optional"]!=true&&possible(&r["shape"],shape)).filter_map(|r|Some((r["role"].as_str()?.to_owned(),if canon(r["role"].as_str()?)==canon(role){20}else{0}))).collect::<Vec<_>>();
  options.sort_by_key(|r|(std::cmp::Reverse(r.1),r.0.clone()));if options.is_empty(){return Ok(vec![]);}choices.push((role.clone(),options));
 }choices.sort_by_key(|r|(r.1.len(),r.0.clone()));
 fn dfs(choices:&[(String,Vec<(String,u64)>)],at:usize,chosen:&mut BTreeMap<String,String>,score:u64,out:&mut Vec<(BTreeMap<String,String>,u64)>,bytes:&mut u64,limit:u64,c:&AtomicBool)->R<()>{
  stop(c)?;if at==choices.len(){let n=engineering::resident_bytes(&json!(chosen))?.saturating_mul(2);*bytes=bytes.saturating_add(n);if *bytes>limit{return Err(format!("E_RESOURCE: cross-family anonymous role correspondence needs at least {} physical bytes",bytes.saturating_mul(4)));}out.push((chosen.clone(),score));return Ok(());}
  let(role,options)=&choices[at];for (current,rank)in options{if chosen.contains_key(current){continue;}chosen.insert(current.clone(),role.clone());dfs(choices,at+1,chosen,score.saturating_add(*rank),out,bytes,limit,c)?;chosen.remove(current);}Ok(())
 }
 let mut out=vec![];let mut bytes=0u64;dfs(&choices,0,&mut BTreeMap::new(),0,&mut out,&mut bytes,limit,c)?;Ok(out)
}
#[derive(Clone)]struct Donor{basis:Value,slots:BTreeMap<String,String>,score:u64,pins:BTreeSet<String>,family:String,program:String}
fn inventory(q:&Value,mapping:&Value,corpus:&Value,c:&AtomicBool)->R<Vec<Value>>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let mut bytes=0u64;let mut groups=BTreeMap::<String,Vec<Donor>>::new();
 for(name,cap)in q["skills"].as_object().into_iter().flatten(){
  stop(c)?;if !name.starts_with("project:")&&!name.starts_with("transient-study:"){continue;}let Some((stage,output))=eligible(cap)else{continue;};
  if !possible(&stage["outputShape"]["fields"][output],&mapping["outputShape"]){continue;}
  let source=format!("acquired-skill:{name}:{}:{}",cap["digest"],stage["id"]);let Some(admitted)=corpus.as_array().into_iter().flatten().find(|r|r["sourceRoot"]==source&&r["program"]==stage["program"])else{continue;};
  native_skill::validate_capsule(cap)?;let pins=assessment_pins(stage);let family=sha(&stage["sourceObjective"].to_string());let program=stage["programDigest"].as_str().unwrap_or("").to_owned();
  let basis=json!({"capabilityId":name,"capsuleDigest":cap["digest"],"stageProgramDigest":program,"actualSourceInventoryDigest":sha(&admitted.to_string()),"originalSourceExampleDigest":sha(&stage["sourceExamples"].to_string()),"originalOutputRole":output,"actualIndependentOutcomeContentPins":pins,"actualOriginalSourceFamily":family});
  for(slots,score)in role_assignments(stage,mapping,memory/4,c)?{
   let key=json!(slots.keys().collect::<Vec<_>>()).to_string();let row=Donor{basis:basis.clone(),slots,score,pins:pins.clone(),family:family.clone(),program:program.clone()};
   bytes=bytes.saturating_add(engineering::resident_bytes(&json!([row.basis,row.slots]))?.saturating_mul(2));if bytes>memory/3{return Err(format!("E_RESOURCE: cross-family anonymous source inventory needs at least {} physical bytes",bytes.saturating_mul(3)));}groups.entry(key).or_default().push(row);
  }
 }
 let mut plans=vec![];for group in groups.into_values(){for i in 0..group.len(){for j in i+1..group.len(){
  stop(c)?;let a=&group[i];let b=&group[j];if a.program==b.program||a.family==b.family||!a.pins.is_disjoint(&b.pins){continue;}
  let body=json!({"first":a.basis,"second":b.basis,"firstOriginalRolesByCurrentRole":a.slots,"secondOriginalRolesByCurrentRole":b.slots,"literalRolePreference":a.score+b.score});
  bytes=bytes.saturating_add(engineering::resident_bytes(&body)?.saturating_mul(2));if bytes>memory/2{return Err(format!("E_RESOURCE: cross-family paired role inventory needs at least {} physical bytes",bytes.saturating_mul(2)));}
  let digest=sha(&body.to_string());plans.push(json!({"body":body,"digest":digest}));
 }}}
 plans.sort_by_key(|p|(std::cmp::Reverse(p["body"]["literalRolePreference"].as_u64().unwrap_or(0)),p["digest"].as_str().unwrap_or("").to_owned()));Ok(plans)
}
fn rename_inputs(program:&Value,slots:&BTreeMap<String,String>,output:&str)->R<Value>{
 let mut program=program.clone();let body=program["body"]["fields"].get(output).cloned().ok_or("E_INTEGRITY: exact original behavioral operator output")?;program["body"]=body;
 let semantics=engineering::analyze_program(&program,None)?;
 let donor_to_slot=slots.iter().enumerate().map(|(i,(_,donor))|(donor.clone(),format!("/p{i}"))).collect::<BTreeMap<_,_>>();
 for n in semantics["nodes"].as_array().into_iter().flatten().filter(|n|n["operation"]=="input"){
  let ptr=st(n,"path")?;let expr=program.pointer_mut(ptr).ok_or("E_INTEGRITY: original native source operand span")?;let value=expr["path"].as_str().unwrap_or("");
  if value.is_empty(){*expr=json!({"op":"record","fields":donor_to_slot.iter().map(|(name,path)|(name.clone(),input(path))).collect::<BTreeMap<_,_>>()});}
  else{let tail=value.strip_prefix('/').ok_or("E_TYPE: original native input pointer")?;let(head,rest)=tail.split_once('/').unwrap_or((tail,""));let target=donor_to_slot.get(&unesc(head)).ok_or("E_SCOPE: original behavioral program reads an unbound external role")?;let new=if rest.is_empty(){target.clone()}else{format!("{target}/{rest}")};*expr=input(&new);}
 }
 engineering::validate_owned_execution(&program)?;Ok(program)
}
fn projected_input(v:&Value,slots:&BTreeMap<String,String>,historical:bool)->Option<Value>{
 let mut record=BTreeMap::new();for(i,(current,donor))in slots.iter().enumerate(){record.insert(format!("p{i}"),v.get(if historical{donor}else{current})?.clone());}Some(json!(record))
}
fn donor(q:&Value,basis:&Value,slots:&BTreeMap<String,String>,corpus:&Value)->R<(Value,Vec<Value>,Value)>{
 let cap=&q["skills"][st(basis,"capabilityId")?];let(stage,role)=eligible(cap).ok_or("E_SCOPE: original independently qualified behavioral carrier unavailable")?;
 if cap["digest"]!=basis["capsuleDigest"]||stage["programDigest"]!=basis["stageProgramDigest"]||basis["originalOutputRole"]!=role||basis["originalSourceExampleDigest"]!=sha(&stage["sourceExamples"].to_string())||json!(assessment_pins(stage))!=basis["actualIndependentOutcomeContentPins"]{return Err("E_INTEGRITY: original independently qualified behavioral source changed".into());}
 let source=corpus.as_array().into_iter().flatten().find(|r|basis["actualSourceInventoryDigest"]==sha(&r.to_string())).ok_or("E_INTEGRITY: original admitted behavioral carrier source changed")?;
 let program=rename_inputs(&stage["program"],slots,role)?;let mut cases=Vec::new();let root=st(stage,"sourceRoot")?;
 for row in stage["sourceExamples"].as_array().into_iter().flatten(){
  let Some(value)=projected_input(&row["input"],slots,true)else{return Err("E_EVIDENCE: original mandatory behavioral role absent".into());};
  let Some(output)=row["output"].get(role)else{return Err("E_EVIDENCE: exact original behavioral carrier output absent".into());};
  let id=sha(&json!([basis["capsuleDigest"],row["sourceRowDigest"],slots]).to_string());
  cases.push(json!({"id":id,"sourceRoot":root,"partition":"fit","input":value,"output":output}));
 }
 if cases.iter().map(|r|r["input"].to_string()).collect::<BTreeSet<_>>().len()<2||cases.iter().map(|r|r["output"].to_string()).collect::<BTreeSet<_>>().len()<2{return Err("E_EVIDENCE: original behavioral carrier lacks distinct observed input and output variation".into());}
 Ok((program,cases,source.clone()))
}
fn consistent(rows:&[Value])->bool{
 let mut known=BTreeMap::new();for r in rows{let key=sha(&r["input"].to_string());if known.insert(key,&r["output"]).is_some_and(|v|v!=&r["output"]){return false;}}true
}
fn prepare(q:&Value,plan:&Value,mapping:&Value,corpus:&Value,fit:&[Value])->R<Option<Value>>{
 let b=&plan["body"];let slots=|v:&Value|->R<BTreeMap<String,String>>{serde_json::from_value(v.clone()).map_err(|_|"E_INTEGRITY: original typed anonymous role selection".into())};
 let a=slots(&b["firstOriginalRolesByCurrentRole"])?;let z=slots(&b["secondOriginalRolesByCurrentRole"])?;
 if a.keys().ne(z.keys()){return Err("E_INTEGRITY: behavior abstraction current slot identities changed".into());}
 let (first,first_cases,first_source)=match donor(q,&b["first"],&a,corpus){Ok(r)=>r,Err(e)if !e.starts_with("E_INTEGRITY")=>return Ok(None),Err(e)=>return Err(e)};
 let (second,second_cases,second_source)=match donor(q,&b["second"],&z,corpus){Ok(r)=>r,Err(e)if !e.starts_with("E_INTEGRITY")=>return Ok(None),Err(e)=>return Err(e)};
 let mut current=vec![];for r in fit{let Some(value)=projected_input(&r["input"],&a,false)else{return Ok(None);};current.push(json!({"id":r["id"],"sourceRoot":r["sourceRoot"],"partition":"fit","input":value,"output":r["output"]}));}
 let all=first_cases.iter().chain(&second_cases).chain(&current).cloned().collect::<Vec<_>>();if !consistent(&all){return Ok(None);}
 let canonical_roles=a.keys().enumerate().map(|(i,name)|{
  let shape=native_skill::shape(&all.iter().filter_map(|r|r["input"].get(&format!("p{i}"))).collect::<Vec<_>>())?;
  Ok(json!({"role":format!("p{i}"),"shape":shape,"type":super::grammar_type(&shape).ok_or("E_TYPE: anonymous operator role type")?,"actualCurrentRole":name}))
 }).collect::<R<Vec<_>>>()?;
 let mut canonical=mapping.clone();canonical["inputRoles"]=json!(canonical_roles);
 let mut source_rows=vec![];for (program,source)in [(&first,&first_source),(&second,&second_source)]{
  let root=format!("anonymous-original-carrier:{}",sha(&json!([source["sourceRoot"],program]).to_string()));let mut source=json!({"sourceRoot":root,"sourceLineage":source["sourceLineage"],"sourceContentLineage":source["sourceContentLineage"],"retainedSourceEvidence":source["retainedSourceEvidence"],"program":program});let shapes=json!({"kind":"record","fields":canonical_roles.iter().map(|r|(r["role"].as_str().unwrap_or("").to_owned(),r["shape"].clone())).collect::<BTreeMap<_,_>>()});source["inputTypes"]=program_abstraction::input_types(&shapes);source_rows.push(source);
 }
 // Anonymous operand projections are dataflow declarations, not sample
 // values or an algorithm template.
 for r in &canonical_roles{let path=format!("/{}",st(r,"role")?);let root=format!("source-behavioral-abstraction-slot:{}",sha(&json!([plan["digest"],path,r["shape"]]).to_string()));source_rows.push(json!({"sourceRoot":root,"program":engineering::program(input(&path),&BTreeMap::new()),"inputTypes":{(path):r["type"]}}));}
 Ok(Some(json!({"firstProgram":first,"secondProgram":second,"firstCases":first_cases,"secondCases":second_cases,"currentCases":current,"pooledFit":all,"canonicalMapping":canonical,"canonicalRoleMap":a.keys().enumerate().map(|(i,name)|(format!("p{i}"),name.clone())).collect::<BTreeMap<_,_>>(),"sourceCorpus":source_rows})))
}
fn literal_set(program:&Value)->BTreeSet<String>{
 fn pattern(v:&Value,out:&mut BTreeSet<String>){match v{Value::Array(a)=>for x in a{pattern(x,out)},Value::Object(o)=>{if !o.contains_key("$var"){for x in o.values(){pattern(x,out)}}},_=>{out.insert(v.to_string());}}}
 fn walk(v:&Value,out:&mut BTreeSet<String>){if v["op"]=="const"{out.insert(v["value"].to_string());return;}match v{Value::Array(a)=>for x in a{walk(x,out)},Value::Object(o)=>for(k,x)in o{if v["op"]=="match"&&k=="pattern"{pattern(x,out)}else{walk(x,out)}},_=>{}}}let mut out=BTreeSet::new();walk(program,&mut out);out
}
fn restricted_grammar(grammar:&Value,prepared:&Value)->R<Value>{
 let a=literal_set(&prepared["firstProgram"]);let z=literal_set(&prepared["secondProgram"]);let mut allowed=a.intersection(&z).cloned().collect::<BTreeSet<_>>();
 for v in [json!(0),json!(1),json!(-1),json!(true),json!(false),Value::Null,json!([]),json!({})]{allowed.insert(v.to_string());}
 let mut out=grammar.clone();let good=|p:&Value|literal_set(p).is_subset(&allowed);
 fn calls(v:&Value,out:&mut BTreeSet<String>){if v["op"]=="const"{return;}if v["op"]=="call"{if let Some(n)=v["name"].as_str(){out.insert(n.into());}}
  match v{Value::Array(a)=>for x in a{calls(x,out)},Value::Object(o)=>for(k,x)in o{if v["op"]!="match"||k!="pattern"{calls(x,out)}},_=>{}}}
 let functions=out["functions"].as_object_mut().ok_or("E_INTEGRITY: anonymous source grammar functions")?;functions.retain(|_,f|good(f));
 loop{let names=functions.keys().cloned().collect::<BTreeSet<_>>();let old=functions.len();functions.retain(|_,f|{let mut deps=BTreeSet::new();calls(f,&mut deps);deps.is_subset(&names)});if old==functions.len(){break;}}
 let names=functions.keys().cloned().collect::<BTreeSet<_>>();let productions=out["productions"].as_array_mut().ok_or("E_INTEGRITY: anonymous source grammar productions")?;
 productions.retain(|p|{let mut deps=BTreeSet::new();calls(&p["template"],&mut deps);good(&p["template"])&&deps.is_subset(&names)});
 let out=super::augment_structural_grammar(&out,&prepared["canonicalMapping"])?;super::super::intrinsic_grammar::augment(&out,&prepared["canonicalMapping"])
}
fn adapted(anonymous:&Value,plan:&str,role_map:&Value)->R<Value>{
 let (functions,entry)=engineering::link_pure_mechanism(anonymous,&format!("new-cross-family-behavior-principle:{plan}"))?;
 let args=role_map.as_object().ok_or("E_INTEGRITY: anonymous current source operand map")?.iter().map(|(slot,role)|Ok((slot.clone(),input(&format!("/{}",esc(role.as_str().ok_or("E_INTEGRITY: concrete current role")?)))))).collect::<R<BTreeMap<_,_>>>()?;
 let program=engineering::program(json!({"op":"call","name":entry,"args":[{"op":"record","fields":args}]}),&functions);engineering::validate_owned_execution(&program)?;Ok(program)
}
fn report(s:&Value,plans:usize)->Value{json!({"actualCrossFamilyBehavioralAbstractionPlanCount":plans,"actualCompletedPlanCount":s["at"],"actualSourceFamilyExecutableContradictions":s["crossFailed"],"actualOriginalCrossFamilyCounterexampleWitnesses":s["negative"],"actualOriginalCrossFamilyCounterexampleWitnessTransportComplete":s["crossFailed"].as_u64().unwrap_or(0)==s["negative"].as_array().map_or(0,Vec::len)as u64,"actualCrossFamilyBehavioralCorrespondencesVerified":s["crossPassed"],"actualPooledSymbolicConstructionFailures":s["searchFailed"],"actualIndependentOutcomeLabelsConsulted":false,"actualHistoricalHeldExampleValuesReused":false,"externalEffectsAuthorized":false})}
fn advance(s:&mut Value){let next=s["at"].as_u64().unwrap_or(0)+1;let failed=s["crossFailed"].clone();let passed=s["crossPassed"].clone();let search=s["searchFailed"].clone();let basis=s["basis"].clone();let negative=s["negative"].clone();
 *s=json!({"schema":"asterion.control.cross-family-behavioral-abstraction-cursor/1","basis":basis,"at":next,"phase":"prepare","crossAt":0,"crossVm":null,"crossWitnesses":[],"crossFailed":failed,"crossPassed":passed,"searchFailed":search,"negative":negative,"child":null,"pooledCandidate":null,"wholeReplay":null});}
fn suspend(s:&Value,plans:usize,blocker:Value)->Value{json!({"state":"suspended","checkpoint":s,"reason":blocker,"receipt":report(s,plans)})}
/// First establish cross-family behavior, then synthesize a fresh program
/// to satisfy *all* source-family cases plus fresh current fit. The actual
/// protected current assessment remains in the existing parent evaluator.
pub(super) fn resume(q:&Value,mapping:&Value,corpus:&Value,fit:&Value,checkpoint:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 let rows=fit.as_array().filter(|r|r.len()>=2&&r.iter().all(|x|x["partition"]=="fit")).ok_or("E_SCOPE: behavioral abstraction current fit partition")?;
 let plans=match inventory(q,mapping,corpus,c){Ok(p)=>p,Err(e)if e.starts_with("E_RESOURCE")=>{let minimum=e.split_whitespace().find_map(|x|x.parse::<u64>().ok()).unwrap_or_else(||grant["memoryBytes"].as_u64().unwrap_or(64<<20).saturating_mul(2));return Ok(json!({"state":"suspended","checkpoint":checkpoint,"reason":{"kind":"memory","minimumMemoryBytes":minimum,"actualSourceFamilyRoleInventoryResourceFrontier":e}}));},Err(e)=>return Err(e)};
 let basis=sha(&json!([plans,fit]).to_string());let mut s=if checkpoint.is_null(){json!({"schema":"asterion.control.cross-family-behavioral-abstraction-cursor/1","basis":basis,"at":0,"phase":"prepare","crossAt":0,"crossVm":null,"crossWitnesses":[],"crossFailed":0,"crossPassed":0,"searchFailed":0,"negative":[],"child":null,"pooledCandidate":null,"wholeReplay":null})}else{checkpoint.clone()};
 if s["schema"]!="asterion.control.cross-family-behavioral-abstraction-cursor/1"||s["basis"]!=basis{return Err("E_INTEGRITY: original cross-family behavioral source extent changed".into());}
 let mut skipped=0u64;let work_limit=grant["steps"].as_u64().unwrap_or(4096);
 let (at,prepared)=loop{
  let at=s["at"].as_u64().unwrap_or(u64::MAX)as usize;if at>plans.len(){return Err("E_INTEGRITY: behavioral abstraction plan frontier".into());}
  if at==plans.len(){return Ok(json!({"state":"exhausted","receipt":report(&s,plans.len())}));}
  stop(c)?;if let Some(prepared)=prepare(q,&plans[at],mapping,corpus,rows)?{break (at,prepared);}
  if s["phase"]!="prepare"{return Err("E_INTEGRITY: previously prepared original behavioral alignment unavailable".into());}
  advance(&mut s);skipped=skipped.saturating_add(1);if skipped>=work_limit{return Ok(suspend(&s,plans.len(),json!({"kind":"work-grant"})));}
 };
 let pin=sha(&prepared.to_string());let additional=engineering::resident_bytes(&json!([plans,prepared]))?.saturating_mul(2);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 if additional>=memory{return Ok(suspend(&s,plans.len(),json!({"kind":"memory","minimumMemoryBytes":additional.saturating_add(1)})));}
 let mut local_grant=grant.clone();local_grant["memoryBytes"]=json!(memory-additional);local_grant["steps"]=json!(work_limit.saturating_sub(skipped));
 if s["phase"]=="prepare"{s["preparedDigest"]=json!(pin);s["phase"]=json!("cross-check");}
 if s["preparedDigest"]!=pin{return Err("E_INTEGRITY: exact original pooled behavioral construction changed".into());}
 // Cross-check each prior original construction row against the other
 // independently qualified executable. Source qualification is distinct
 // from this observed shared conditional behavior.
 let comparisons=prepared["firstCases"].as_array().unwrap().iter().map(|r|(&prepared["secondProgram"],r,"second-program-on-first-source-family",true))
 .chain(prepared["secondCases"].as_array().unwrap().iter().map(|r|(&prepared["firstProgram"],r,"first-program-on-second-source-family",true)))
 .chain(prepared["currentCases"].as_array().unwrap().iter().map(|r|(&prepared["firstProgram"],r,"first-program-on-fresh-current-construction",false)))
 .chain(prepared["currentCases"].as_array().unwrap().iter().map(|r|(&prepared["secondProgram"],r,"second-program-on-fresh-current-construction",false))).collect::<Vec<_>>();
 match s["phase"].as_str(){
 Some("cross-check")=>{
  let mut work=local_grant["steps"].as_u64().unwrap_or(4096);
  while work>0{
   stop(c)?;let i=s["crossAt"].as_u64().unwrap_or(u64::MAX)as usize;
   if i>comparisons.len()||s["crossWitnesses"].as_array().is_none_or(|a|a.len()!=i||a.iter().zip(&comparisons).any(|(w,(_,r,direction,strict))|w["actualOriginalCaseId"]!=r["id"]||w["actualDirection"]!=*direction||w["actualOriginalSourceRoot"]!=r["sourceRoot"]||w["actualAbstractInputDigest"]!=sha(&r["input"].to_string())||w["actualExpectedAbstractOutputDigest"]!=sha(&r["output"].to_string())||w["actualSourceFamilyComparisonRequired"]!=*strict||!w["actualObservedCrossFamilyBehaviorMatched"].is_boolean()||*strict&&w["actualObservedCrossFamilyBehaviorMatched"]!=true||w["actualNativeReceiptDigest"].as_str().is_none_or(|d|d.len()!=64))){return Err("E_INTEGRITY: behavioral cross-family comparison frontier".into());}
   if i==comparisons.len(){
    // Historical agreement alone is insufficient relevance to a new
    // objective. Require observed current fit support, but allow a new
    // generalized law to correct other current source counterexamples.
    if !s["crossWitnesses"].as_array().unwrap().iter().any(|r|r["actualSourceFamilyComparisonRequired"]==false&&r["actualObservedCrossFamilyBehaviorMatched"]==true){s["searchFailed"]=json!(s["searchFailed"].as_u64().unwrap_or(0)+1);advance(&mut s);return Ok(suspend(&s,plans.len(),Value::Null));}
    s["crossPassed"]=json!(s["crossPassed"].as_u64().unwrap_or(0)+1);s["phase"]=json!("acquire-grammar");return Ok(suspend(&s,plans.len(),Value::Null));}
   let (program,case,family,strict)=comparisons[i];
   if s["crossVm"].is_null(){s["crossVm"]=continuation::start(program,&case["input"])?;}else if s["crossVm"]["state"]["program"]!=*program||s["crossVm"]["state"]["input"]!=case["input"]{return Err("E_INTEGRITY: original cross-family execution continuation changed".into());}
   let held=engineering::resident_bytes(&s)?.saturating_mul(2);let memory=local_grant["memoryBytes"].as_u64().unwrap_or(64<<20);
   if held>=memory{return Ok(suspend(&s,plans.len(),json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(additional).saturating_add(1)})));}
   let actual=continuation::resume(&s["crossVm"],&json!({"steps":work,"memoryBytes":memory-held}),c)?;
   let used=actual["receipt"]["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: actual source behavior comparison work")?;if used>work{return Err("E_RESOURCE: cross-family behavior exceeded work grant".into());}work-=used.max(1);
   if actual["state"]=="suspended"{s["crossVm"]=actual["checkpoint"].clone();return Ok(suspend(&s,plans.len(),actual["blocker"].clone()));}
   let matched=actual["state"]=="completed"&&actual["result"]==case["output"];
   if strict&&!matched{
    let counter=json!({"actualOriginalTypedRoleMappingDigest":plans[at]["digest"],"actualOriginalSourceFamilyBasis":plans[at]["body"],"actualOriginalCaseId":case["id"],"actualSourceRoot":case["sourceRoot"],"actualDirection":family,"actualFrozenAnonymousCarrierProgramDigest":engineering::digest("control.engineering.source",program)?,"actualInputDigest":sha(&case["input"].to_string()),"actualExpectedOutputDigest":sha(&case["output"].to_string()),"actualObservedOutputDigest":if actual["state"]=="completed"{json!(sha(&actual["result"].to_string()))}else{Value::Null},"actualNativeReceiptDigest":sha(&actual["receipt"].to_string()),"actualCrossFamilyBehaviorContradicted":true,"globalSemanticEquivalenceDisproved":false,"historicalValuesRetained":false});
    if s["negative"].to_string().len().saturating_add(counter.to_string().len())as u64<=memory/8{if let Some(a)=s["negative"].as_array_mut(){a.push(counter);}}
    s["crossFailed"]=json!(s["crossFailed"].as_u64().unwrap_or(0)+1);advance(&mut s);return Ok(suspend(&s,plans.len(),Value::Null));}
   s["crossWitnesses"].as_array_mut().unwrap().push(json!({"actualOriginalCaseId":case["id"],"actualDirection":family,"actualOriginalSourceRoot":case["sourceRoot"],"actualAbstractInputDigest":sha(&case["input"].to_string()),"actualExpectedAbstractOutputDigest":sha(&case["output"].to_string()),"actualAbstractOutputDigest":if actual["state"]=="completed"{json!(sha(&actual["result"].to_string()))}else{Value::Null},"actualNativeReceiptDigest":sha(&actual["receipt"].to_string()),"actualSourceFamilyComparisonRequired":strict,"actualObservedCrossFamilyBehaviorMatched":matched}));
   s["crossAt"]=json!(i+1);s["crossVm"]=Value::Null;
  }Ok(suspend(&s,plans.len(),json!({"kind":"work-grant"})))
 },
 Some("acquire-grammar")=>{
  let mut req=json!({"corpus":prepared["sourceCorpus"],"start":mapping["outputType"],"retainWholePrograms":false,"retainClosedSubplans":false,"grant":local_grant});
  if s["child"].is_object(){req["checkpoint"]=s["child"].clone();}
  let acquired=engineering::acquire_grammar(&req,c)?;
  if acquired["state"]=="suspended"{s["child"]=acquired["checkpoint"].clone();return Ok(suspend(&s,plans.len(),acquired["blocker"].clone()));}
  if acquired["state"]!="acquired"{s["searchFailed"]=json!(s["searchFailed"].as_u64().unwrap_or(0)+1);advance(&mut s);return Ok(suspend(&s,plans.len(),Value::Null));}
  let grammar=restricted_grammar(&acquired["grammar"],&prepared)?;s["child"]=engineering::start_search(&json!({"grammar":grammar,"observations":prepared["pooledFit"]}),false)?;s["constructionGrammar"]=grammar;super::reset_acquired_fit_priority(&mut s);s["phase"]=json!("synthesize");Ok(suspend(&s,plans.len(),Value::Null))
 },
 Some("synthesize")=>{
  let grammar=s["constructionGrammar"].clone();let result=super::resume_acquired_fit_search(&mut s,&grammar,&prepared["pooledFit"],&local_grant,c)?;
  if result["state"]=="suspended"{s["child"]=result["checkpoint"].clone();return Ok(suspend(&s,plans.len(),result["reason"].clone()));}
  if result["state"]!="candidate"{s["searchFailed"]=json!(s["searchFailed"].as_u64().unwrap_or(0)+1);advance(&mut s);return Ok(suspend(&s,plans.len(),Value::Null));}
  let anonymous=&result["candidate"];if anonymous["fit"]["allObservedCasesMatched"]!=true||anonymous["programDigest"]!=engineering::digest("control.engineering.source",&anonymous["program"])?{return Err("E_INTEGRITY: original anonymous pooled construction candidate changed".into());}let uses=engineering::analyze_program(&anonymous["program"],None)?;if uses["inputPaths"].as_array().is_none_or(Vec::is_empty){s["searchFailed"]=json!(s["searchFailed"].as_u64().unwrap_or(0)+1);advance(&mut s);return Ok(suspend(&s,plans.len(),Value::Null));}
  let program=adapted(&anonymous["program"],st(&plans[at],"digest")?,&prepared["canonicalRoleMap"])?;
  s["pooledCandidate"]=json!({"anonymous":anonymous,"adaptedProgram":program});s["phase"]=json!("replay-current-fit");s["child"]=Value::Null;Ok(suspend(&s,plans.len(),Value::Null))
 },
 Some("replay-current-fit")=>{
  let program=s["pooledCandidate"]["adaptedProgram"].clone();let replay=super::resume_whole_fit_replay(&mut s["wholeReplay"],&program,rows,&local_grant,c)?;
  if replay["state"]=="suspended"{return Ok(suspend(&s,plans.len(),replay["blocker"].clone()));}
  if replay["state"]!="replayed"{s["searchFailed"]=json!(s["searchFailed"].as_u64().unwrap_or(0)+1);advance(&mut s);return Ok(suspend(&s,plans.len(),Value::Null));}
  let anonymous=&s["pooledCandidate"]["anonymous"];let mut roots=rows.iter().filter_map(|r|r["sourceRoot"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
  for source in corpus.as_array().into_iter().flatten(){roots.extend(source["sourceRoot"].as_str().map(str::to_owned));roots.extend(source["sourceLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
  let new_law=anonymous["program"]!=prepared["firstProgram"]&&anonymous["program"]!=prepared["secondProgram"];
  roots.extend(anonymous["trainingRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
  let receipt=json!({"schema":"asterion.control.cross-family-behavior-induced-native-operator/1","actualOriginalDistinctQualifiedSourceFamilies":plans[at]["body"],"actualAnonymousPlanDigest":plans[at]["digest"],"actualAnonymousCurrentRoleMap":prepared["canonicalRoleMap"],"actualAnonymousTypedRoleContract":prepared["canonicalMapping"]["inputRoles"],"actualCrossFamilyExecutableBehaviorComparisons":s["crossWitnesses"],
   "actualPooledOriginalConstructionSourceBehaviorDigest":sha(&prepared["pooledFit"].to_string()),"actualPooledSourceBehaviorCaseCount":prepared["pooledFit"].as_array().unwrap().len(),"actualAnonymousSourceProgramDigest":anonymous["programDigest"],"actualAnonymousProgramDiffersFromBothAdaptedSourceImplementations":new_law,"actualNewWholeCurrentFitReplay":replay,
   "actualPriorConstructionBehaviorNotIndependentHeldTruth":true,"actualNoHistoricalHeldOutcomesFedIntoSynthesis":true,"actualAlgorithmLiteralAdmission":"shared original executable literals and generic native/typed interface primitives","historicalValuesRetained":false,"actualIndependentCurrentTerminalQualificationStillRequired":true,"externalEffectsAuthorized":false});
  let candidate=json!({"schema":"asterion.control.constructed-procedure/1","program":program,"programDigest":engineering::digest("control.engineering.source",&program)?,"constructedBy":"cross-family-behavior-induced-anonymous-native-operator","trainingRoots":roots,"fit":{"allObservedCasesMatched":true,"actualCurrentWholeFitReplay":replay},"actualFrozenBehavioralAbstraction":receipt,"actualAnonymousBehavioralProgram":anonymous["program"],"independentOutcomeLabelsConsulted":false,"activationAuthorized":false});
  Ok(json!({"state":"candidate","candidate":candidate,"receipt":report(&s,plans.len())}))
 },
 _=>Err("E_INTEGRITY: cross-family behavioral abstraction phase changed".into())
 }
}

/// Bind the new executable anonymous operator to the exact independently
/// assessed current carrier. Prior source-family replay is not a new held
/// success; the current independently observed whole objective qualifies
/// this carrier. No original historical case values are retained.
pub(super) fn manifest(stage:&Value,candidate:&Value,assessment:&Value)->R<Value>{
 let proof=&candidate["actualFrozenBehavioralAbstraction"];if !proof.is_object(){return Ok(Value::Null);}
 let operator=&candidate["actualAnonymousBehavioralProgram"];let digest=engineering::digest("control.engineering.source",operator)?;
 if assessment["state"]!="evaluated"||assessment["passed"]!=true||assessment["programDigest"]!=candidate["programDigest"]||proof["actualAnonymousSourceProgramDigest"]!=digest||proof["actualNoHistoricalHeldOutcomesFedIntoSynthesis"]!=true||proof["historicalValuesRetained"]!=false{return Err("E_INTEGRITY: actual independently qualified anonymous behavioral operator changed".into());}
 let prior=&proof["actualOriginalDistinctQualifiedSourceFamilies"];
 let body=json!({"schema":"asterion.control.independently-qualified-anonymous-behavioral-native-operator/1","operatorProgram":operator,"actualAnonymousOperatorProgramDigest":digest,"actualCanonicalRoleContract":proof["actualAnonymousTypedRoleContract"],"actualCurrentRoleMap":proof["actualAnonymousCurrentRoleMap"],"actualOriginalAnonymousPlanDigest":proof["actualAnonymousPlanDigest"],"actualOriginalBehavioralAbstractionStudyDigest":sha(&proof.to_string()),"actualOriginalSourceFamilyBasis":prior,"actualQualifiedCarrierStageProgramDigest":stage["programDigest"],
   "actualQualifiedUnwrappedCarrierProgramDigest":candidate["programDigest"],"actualIndependentWholeOutcomeResultDigest":assessment["resultDigest"],"actualIndependentWholeOutcomeEvidenceDigest":assessment["evidenceDigest"],"actualIndependentWholeCarrierOutcomePassed":true,"standaloneUniversalOperatorQualificationEstablished":false,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
 let manifest=json!({"digest":sha(&body.to_string()),"body":body});validate_manifest(stage,&manifest)?;Ok(manifest)
}
pub(super) fn validate_manifest(stage:&Value,m:&Value)->R<()>{
 let b=&m["body"];let frozen_interface=&stage["actualIndependentObservedInterfaceExpansion"];let interface=&frozen_interface["body"];
 if frozen_interface["digest"]!=asterion_store::operative::digest("control.native-skill.goal-evaluator-observed-interface",interface).map_err(|e|e.to_string())?{return Err("E_INTEGRITY: original qualified behavioral carrier interface seal changed".into());}
 if m["digest"]!=sha(&b.to_string())||b["schema"]!="asterion.control.independently-qualified-anonymous-behavioral-native-operator/1"||b["actualQualifiedCarrierStageProgramDigest"]!=stage["programDigest"]||b["actualIndependentWholeCarrierOutcomePassed"]!=true||b["standaloneUniversalOperatorQualificationEstablished"]!=false||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||
  interface["schema"]!="asterion.control.independently-observed-goal-skill-interface/1"||b["actualQualifiedUnwrappedCarrierProgramDigest"]!=interface["actualEvaluatedOriginalProgramDigest"]||b["actualIndependentWholeOutcomeResultDigest"]!=interface["actualIndependentAssessmentResultDigest"]||b["actualIndependentWholeOutcomeEvidenceDigest"]!=interface["actualIndependentEvidenceDigest"]{return Err("E_INTEGRITY: exact behavior-induced native carrier qualification changed".into());}
 let operator=&b["operatorProgram"];engineering::validate_owned_execution(operator)?;
 if engineering::digest("control.engineering.source",operator)?!=b["actualAnonymousOperatorProgramDigest"]||b["actualOriginalAnonymousPlanDigest"]!=sha(&b["actualOriginalSourceFamilyBasis"].to_string()){return Err("E_INTEGRITY: original anonymous behavioral mechanism or source-family map changed".into());}
 let role_map=b["actualCurrentRoleMap"].as_object().ok_or("E_INTEGRITY: anonymous current role mapping")?;
 let rows=b["actualCanonicalRoleContract"].as_array().ok_or("E_INTEGRITY: anonymous typed operand roles")?;
 let mut seen=BTreeSet::new();for row in rows{let slot=st(row,"role")?;let native=st(row,"actualCurrentRole")?;
  if !seen.insert(slot)||role_map.get(slot).and_then(Value::as_str)!=Some(native)||super::grammar_type(&row["shape"])!=row["type"].as_str(){return Err("E_INTEGRITY: canonical anonymous operand contract changed".into());}}
 if seen.len()!=role_map.len(){return Err("E_INTEGRITY: original anonymous role mapping incomplete".into());}
 let fit_input=&interface["originalFitInputShape"]["fields"];for row in rows{let native=st(row,"actualCurrentRole")?;let actual=fit_input.get(native).ok_or("E_INTEGRITY: original native fit role absent from behavioral abstraction")?;
  if !native_skill::compatible(actual,&row["shape"]){return Err("E_INTEGRITY: canonical behavioral type fails original carrier role".into());}}
 let support=stage["originalEvidenceSources"].as_array().into_iter().flatten().filter(|r|r["supportKind"]!="independent-assessment").flat_map(|r|r["sourceSha256"].as_str().into_iter().chain(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str))).collect::<BTreeSet<_>>();
 let prior=b["actualOriginalSourceFamilyBasis"].as_object().ok_or("E_INTEGRITY: original behavioral source family basis")?;
 let pins=|key:&str|prior.get(key).into_iter().flat_map(|r|r["actualIndependentOutcomeContentPins"].as_array().into_iter().flatten()).filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 let a=pins("first");let z=pins("second");
 let held=interface["originalIndependentSourcePins"].as_array().into_iter().flatten().flat_map(|r|r["sourceSha256"].as_str().into_iter().chain(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str))).collect::<BTreeSet<_>>();
 let first=prior.get("first").ok_or("E_INTEGRITY: original first behavioral family")?;let second=prior.get("second").ok_or("E_INTEGRITY: original second behavioral family")?;
 if first["stageProgramDigest"]==second["stageProgramDigest"]||first["actualOriginalSourceFamily"]==second["actualOriginalSourceFamily"]||a.is_empty()||z.is_empty()||held.is_empty()||!a.is_disjoint(&z)||a.iter().chain(&z).any(|p|!support.contains(p.as_str())||held.contains(p.as_str())){return Err("E_INTEGRITY: original independent source-family evidence outside current carrier".into());}
 let mut wrapped=adapted(operator,st(b,"actualOriginalAnonymousPlanDigest")?,&b["actualCurrentRoleMap"])?;
 if engineering::digest("control.engineering.source",&wrapped)?!=b["actualQualifiedUnwrappedCarrierProgramDigest"]{return Err("E_INTEGRITY: anonymous native operator adaptation changed".into());}
 let role=st(interface,"actualOutputRecordRole")?;let body=wrapped["body"].take();wrapped["body"]=json!({"op":"record","fields":{(role):body}});
 if wrapped!=stage["program"]{return Err("E_INTEGRITY: exact original behavioral abstraction wrapper changed".into());}Ok(())
}
fn evidence_content(rows:&Value)->BTreeSet<String>{rows.as_array().into_iter().flatten().flat_map(|r|r["sourceSha256"].as_str().into_iter().chain(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str))).map(str::to_owned).collect()}
fn inherited_pins(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
/// Reopen an exact originally qualified anonymous operator after a portable
/// cross-project transfer. The prior independent interface is historical
/// evidence only; the destination still needs its own real assessment.
pub(super) fn rebase_manifest(stage:&Value,origin:&Value,lease:&str,authorized:&Value)->R<Value>{
 let (manifest,interface,sources,first_origin)=if let Some(m)=stage.get("actualQualifiedBehavioralOperatorManifest"){
  validate_manifest(stage,m)?;(m,&stage["actualIndependentObservedInterfaceExpansion"],&stage["originalEvidenceSources"],origin["digest"].clone())
 }else if let Some(h)=stage.get("actualHistoricalQualifiedBehavioralOperatorManifest"){
  validate_historical_manifest(stage,&origin["body"],h)?;let b=&h["body"];(&b["originalQualifiedOperatorManifest"],&b["originalQualifiedCarrierInterface"],&b["originalQualifiedCarrierSourceEvidence"],b["actualFirstQualifiedCarrierCapsuleDigest"].clone())
 }else{return Ok(Value::Null);};
 let content=evidence_content(sources);if content.is_empty()||!content.is_subset(&inherited_pins(authorized)){return Ok(Value::Null);}
 let body=json!({"schema":"asterion.control.historical-qualified-native-behavioral-operator/1","originalQualifiedOperatorManifest":manifest,"originalQualifiedCarrierInterface":interface,"originalQualifiedCarrierSourceEvidence":sources,"actualFirstQualifiedCarrierCapsuleDigest":first_origin,"actualImmediateAuthorizedOriginCapsuleDigest":origin["digest"],"actualImmediateAuthorizedOriginLeaseDigest":lease,"actualUnchangedCarrierProgramDigest":stage["programDigest"],"actualOriginalHistoricalSourceContentPins":content,"actualHistoricalQualificationOnly":true,"actualFreshDestinationQualificationEstablished":false,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
 Ok(json!({"digest":sha(&body.to_string()),"body":body}))
}
pub(super) fn validate_historical_manifest(stage:&Value,capsule:&Value,h:&Value)->R<()>{
 let b=&h["body"];let pins=evidence_content(&b["originalQualifiedCarrierSourceEvidence"]);
 if h["digest"]!=sha(&b.to_string())||b["schema"]!="asterion.control.historical-qualified-native-behavioral-operator/1"||b["actualUnchangedCarrierProgramDigest"]!=stage["programDigest"]||b["actualHistoricalQualificationOnly"]!=true||b["actualFreshDestinationQualificationEstablished"]!=false||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||pins.is_empty()||pins!=inherited_pins(&b["actualOriginalHistoricalSourceContentPins"])||!pins.is_subset(&inherited_pins(&capsule["originalSourceContentPins"]))||
  ["actualFirstQualifiedCarrierCapsuleDigest","actualImmediateAuthorizedOriginCapsuleDigest","actualImmediateAuthorizedOriginLeaseDigest"].iter().any(|k|b[*k].as_str().is_none_or(|p|p.len()!=64||!p.bytes().all(|x|x.is_ascii_hexdigit()))){return Err("E_INTEGRITY: historical qualified native behavioral operator origin changed".into());}
 let mut original=stage.clone();original["actualIndependentObservedInterfaceExpansion"]=b["originalQualifiedCarrierInterface"].clone();original["originalEvidenceSources"]=b["originalQualifiedCarrierSourceEvidence"].clone();validate_manifest(&original,&b["originalQualifiedOperatorManifest"])
}
/// Ordinary acquisition receives a real typed production. New problems can
/// fill its operands with arbitrary synthesized source expressions, not
/// old field names, example values or a recorded answer.
pub(super) fn augment(grammar:&Value,corpus:&Value)->R<(Value,Value)>{
 let mut out=grammar.clone();let mut study=BTreeMap::<String,Value>::new();
 for row in corpus.as_array().into_iter().flatten(){
  let m=&row["actualRetainedBehavioralOperatorManifest"];if !m.is_object(){continue;}let b=&m["body"];
  if m["digest"]!=sha(&b.to_string())||b["actualIndependentWholeCarrierOutcomePassed"]!=true||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false{continue;}
  let operator=&b["operatorProgram"];let (functions,entry)=engineering::link_pure_mechanism(operator,&format!("historically-qualified-behavioral-operator:{}",b["actualAnonymousOperatorProgramDigest"]))?;
  let mut args=BTreeMap::new();for r in b["actualCanonicalRoleContract"].as_array().into_iter().flatten(){let slot=st(r,"role")?;let kind=st(r,"type")?;args.insert(slot.to_owned(),json!({"$hole":slot,"type":kind,"bind":{}}));}
  if args.is_empty(){continue;}
  let Some(result)=row["actualRetainedBehavioralOperatorResultType"].as_str()else{continue;};
  let template=json!({"op":"call","name":entry,"args":[{"op":"record","fields":args}]});let id=engineering::digest("control.engineering.production",&json!({"type":result,"template":template,"requires":{}}))?;
  let mut roots=row["sourceLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();roots.extend(row["sourceRoot"].as_str().map(str::to_owned));if roots.is_empty(){continue;}
  let available=out["functions"].as_object_mut().ok_or("E_INTEGRITY: retained behavioral operator grammar functions")?;
  for(k,v)in functions{if available.get(&k).is_some_and(|p|p!=&v){return Err("E_INTEGRITY: retained behavioral callable namespace collision".into());}available.insert(k,v);}
  let productions=out["productions"].as_array_mut().ok_or("E_INTEGRITY: retained behavioral operator grammar productions")?;
  if let Some(old)=productions.iter_mut().find(|r|r["id"]==id){if old["template"]!=template||old["resultType"]!=result{return Err("E_INTEGRITY: retained behavioral production identity changed".into());}roots.extend(old["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));old["sourceRoots"]=json!(roots);}
  else{let production=json!({"id":id,"resultType":result,"template":template,"requires":{},"sourceRoots":roots});if result==grammar["start"].as_str().unwrap_or(""){productions.insert(0,production);}else{productions.push(production);}}
  study.insert(id.clone(),json!({"actualReusableBehavioralProductionDigest":id,"actualOriginalIndependentlyQualifiedManifestDigest":m["digest"],"actualReusableAnonymousProgramDigest":b["actualAnonymousOperatorProgramDigest"],"actualNewWholeCarrierQualificationRequired":true,"historicalValuesRetained":false}));
 }
 Ok((out,json!({"actualRetainedAnonymousExecutableProductions":study.into_values().collect::<Vec<_>>(),"actualNewTaskCompetenceEstablished":false,"externalEffectsAuthorized":false})))
}
