//! Preserve multiple actually source-relinked, evidence-compatible hypotheses.
//! A differentiating behavior is a question, not an automatically granted
//! specification or permission to apply the first candidate.
use super::{digest,resident_bytes,source_projection};
use crate::cognition::continuation;
use serde_json::{json,Value};use std::collections::BTreeSet;use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
pub(super) fn policy(q:&Value)->R<(bool,u64,usize,usize)>{
 let v=&q["comparePlausibleRepairs"];let authored=q["repairFromOriginalAuthoredEvidence"]==true;
 if v.is_null(){return Ok((authored,8,3,12));}if let Some(b)=v.as_bool(){return Ok((b&&authored,8,3,12));}
 if !v.is_object(){return Err("E_TYPE: source comparison policy must be a Boolean or explicit budget object".into());}
 let get=|key:&str,default:u64,max:u64|->R<u64>{if let Some(x)=v.get(key){x.as_u64().filter(|n|*n>0&&*n<=max).ok_or_else(||format!("E_INPUT: invalid source comparison budget {key}"))}else{Ok(default)}};
 Ok((authored,get("candidateAttempts",8,128)?,get("viableCandidates",3,6)? as usize,get("novelInputs",12,64)? as usize))
}
pub(super) fn at_stop(s:&Value)->bool{
 let a=&s["comparison"];if !a.is_object(){return false;}let at=s["at"].as_u64().unwrap_or(0);
 a["viable"].as_array().is_some_and(|v|v.len()>=a["maxViable"].as_u64().unwrap_or(3)as usize)||at>=s["frontier"].as_array().map_or(0,Vec::len)as u64||at>a["firstIndex"].as_u64().unwrap_or(0).saturating_add(a["attemptBudget"].as_u64().unwrap_or(8))
}
pub(super) fn viable(s:&mut Value,mut result:Value,settings:(bool,u64,usize,usize),unknown:usize,forced:bool)->R<bool>{
 if !settings.0||(!forced&&unknown==0&&s["comparison"].is_null()){return Ok(false);}
 if s["comparison"].is_null(){
  if let Some(obj)=result.as_object_mut(){obj.remove("originalObjectiveEvidence");}
  s["comparison"]=json!({"firstIndex":s["at"],"attemptBudget":settings.1,"maxViable":settings.2,"newBudget":settings.3,"primary":result,"viable":[]});
 }
 let target=s["target"].as_u64().unwrap_or(0)as usize;let target_entry=&s["report"]["sourceEntries"][target]["entry"];
 let mut observed=serde_json::Map::new();for row in s["assessment"].as_array().into_iter().flatten(){
  if row["phase"]!="final"||&row["entry"]!=target_entry{continue;}if let Some(id)=row["originalProbeId"].as_str(){
   observed.insert(id.into(),json!({"state":row["observedExecutionState"],"value":row["observed"]}));
  }
 }
 if !s["comparisonProgram"].is_object(){return Err("E_CHECKPOINT: actual re-linked competing source program missing".into());}
 let program=s["comparisonProgram"].take();let id=digest("control.repository.competition.source-program",&program)?;
 let proposal=s["proposal"].clone();let patch_id=digest("control.repository.competition.candidate-source",&proposal)?;
 let original=&s["original"]["program"];let mut delta=control_source_compiler::competition::program_delta(original,&program);
 let roundtrip=control_source_compiler::competition::materialize_program_delta(original,&delta)?;
 if digest("control.repository.competition.source-program",&roundtrip)?!=id{delta=json!({"mode":"complete-source-program","program":program});}
 let contender=json!({"id":id,"originalSourceProposalDigest":patch_id,"sourceProposal":proposal,"selectedSourceEdits":s["selectedEdits"],"programRepresentation":delta,"observed":observed,"actuallySourceRelinked":true,"passedAllMandatoryEvidence":true});
 let list=s["comparison"]["viable"].as_array_mut().ok_or("E_CHECKPOINT: competition candidate population")?;
 if !list.iter().any(|v|v["id"]==contender["id"]){list.push(contender);}Ok(true)
}
fn finish(s:&Value,rows:&[Value])->R<Value>{
 let a=&s["comparison"];let viable=a["viable"].as_array().ok_or("E_CHECKPOINT: viable source hypotheses")?;let mut r=a["primary"].clone();r["originalObjectiveEvidence"]=s["report"].clone();
 let ranked=control_source_compiler::competition::rank(rows,viable.len(),4);let disputed=ranked["observationallyDistinguishedPairs"].as_u64().unwrap_or(0)>0;
 if disputed{r["state"]=json!("objective-derived-isolated-repair-needs-evidence");r["candidateIsOnlyAnUnresolvedHypothesis"]=json!(true);}
 let candidates=viable.iter().map(|v|json!({"candidateId":v["id"],"sourceProposalDigest":v["originalSourceProposalDigest"],"sourceProposal":v["sourceProposal"],"selectedEdits":v["selectedSourceEdits"],"checkpointRepresentation":v["programRepresentation"]["mode"],"actuallySourceRelinked":true,"passedMandatoryObservedRequirements":true})).collect::<Vec<_>>();
 r["competingSourceRepairs"]=json!({"schema":"asterion.control.competing-source-repairs/1","viableCandidates":candidates,"attemptsBeyondFirst":s["at"].as_u64().unwrap_or(0).saturating_sub(a["firstIndex"].as_u64().unwrap_or(0)).saturating_sub(1),"attemptBudget":a["attemptBudget"],"sameEditDepthOnly":true,"sourceCandidatesNotExhaustivelySearched":true,"independentlyExecutedCounterfactualHostCode":false,"actualNativeComparedNovelInputs":rows.iter().filter(|x|x["origin"]=="new-original-projection-admitted-counterfactual").count(),"observedDisagreement":ranked,"ownerExpectedOutputFabricated":false,"automaticPublication":false});
 Ok(r)
}
pub(super) fn begin(s:&mut Value,memory:u64,c:&AtomicBool)->R<Option<Value>>{
 let a=&s["comparison"];let viable=a["viable"].as_array().ok_or("E_CHECKPOINT: source candidate hypotheses")?;
 if viable.len()<2{return Ok(Some(finish(s,&[])?));}let target=s["target"].as_u64().unwrap_or(0)as usize;let report=&s["report"]["sourceEntries"][target];
 let cases=report["cases"].as_array().ok_or("E_SOURCE: original source observations missing")?;
 let mut held=0u64;let mut prior=vec![];let mut seeds=vec![];let mut keys=BTreeSet::new();for x in cases{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: source comparison history".into());}let Some(probe)=x["id"].as_str()else{continue};if !x["input"].is_null()&&keys.insert(x["input"].to_string()){held=held.saturating_add(resident_bytes(&x["input"])?.saturating_mul(2));if held>memory/3{return Err("E_RESOURCE: source competition retained inputs".into());}seeds.push(x["input"].clone());}
  let outs=viable.iter().map(|v|if v["observed"][probe].is_object(){let mut o=v["observed"][probe].clone();o["candidateId"]=v["id"].clone();o}else{json!({"state":"unknown","candidateId":v["id"]})}).collect::<Vec<_>>();
  let distinct=outs.iter().filter(|o|o["state"]=="completed").map(|o|o["value"].to_string()).collect::<BTreeSet<_>>();
  if distinct.len()>1{held=held.saturating_add(resident_bytes(&json!(outs))?.saturating_mul(2));if held>memory/3{return Err("E_RESOURCE: source competition retained behavior".into());}prior.push(json!({"input":x["input"],"origin":"previously-observed-original-source-input","outcomes":outs}));}
 }
 let ps=viable.iter().map(|v|control_source_compiler::competition::materialize_program_delta(&s["original"]["program"],&v["programRepresentation"])).collect::<R<Vec<_>>>()?;let p=&report["inputProjection"]["shape"];
 let rows=control_source_compiler::competition::design(&seeds,&ps,a["newBudget"].as_u64().unwrap_or(12)as usize,memory,|v|source_projection::matches_value_shape(p,v),c)?;
 s["comparison"]["experiment"]=json!({"new":rows,"rows":prior,"case":0,"candidate":0,"outcomes":[],"vm":null});s["phase"]=json!("compare-source-repairs");Ok(None)
}
pub(super) fn tick(s:&mut Value,grant:&Value,c:&AtomicBool)->R<(Option<Value>,Value)>{
 let mut left=grant["steps"].as_u64().unwrap_or(4096);let mut work=grant["primitiveWork"].as_u64().unwrap_or(1000000);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 while left>0&&work>0{
  if c.load(Ordering::Acquire){return Ok((None,json!({"kind":"interrupted"})));}
  let a=&s["comparison"];let e=&a["experiment"];let i=e["case"].as_u64().unwrap_or(0)as usize;let j=e["candidate"].as_u64().unwrap_or(0)as usize;
  let cases=e["new"].as_array().ok_or("E_CHECKPOINT: source competition input list")?;if i>=cases.len(){return Ok((Some(finish(s,e["rows"].as_array().ok_or("E_CHECKPOINT: competition rows")?)?),Value::Null));}
  let viable=a["viable"].as_array().ok_or("E_CHECKPOINT: source hypothesis list")?;
  if j>=viable.len(){let mut row=cases[i].clone();row["outcomes"]=e["outcomes"].clone();let e=&mut s["comparison"]["experiment"];e["rows"].as_array_mut().unwrap().push(row);e["case"]=json!(i+1);e["candidate"]=json!(0);e["outcomes"]=json!([]);left=left.saturating_sub(1);continue;}
  let mut g=grant.clone();g["steps"]=json!(left);g["primitiveWork"]=json!(work);
  if e["vm"].is_null(){let program=control_source_compiler::competition::materialize_program_delta(&s["original"]["program"],&viable[j]["programRepresentation"])?;let vm=continuation::start(&program,&cases[i]["input"])?;let cost=resident_bytes(&vm)?.saturating_mul(2);if cost>memory{return Ok((None,json!({"kind":"memory","minimumMemoryBytes":cost})));}s["comparison"]["experiment"]["vm"]=vm;left=left.saturating_sub(1);continue;}
  let actual=continuation::resume(&e["vm"],&g,c)?;left=left.saturating_sub(actual["receipt"]["stepsThisGrant"].as_u64().unwrap_or(1).max(1));work=work.saturating_sub(actual["receipt"]["nativeWorkThisGrant"].as_u64().unwrap_or(1));
  if actual["state"]=="suspended"{let b=actual["blocker"].clone();s["comparison"]["experiment"]["vm"]=actual["checkpoint"].clone();return Ok((None,b));}
  let note=json!({"candidateId":viable[j]["id"],"state":actual["state"],"value":actual["result"]});let cost=resident_bytes(&note)?.saturating_mul(2);if cost>memory{return Ok((None,json!({"kind":"memory","minimumMemoryBytes":cost})));}
  let e=&mut s["comparison"]["experiment"];e["outcomes"].as_array_mut().unwrap().push(note);e["vm"]=Value::Null;e["candidate"]=json!(j+1);
 }Ok((None,Value::Null))
}
