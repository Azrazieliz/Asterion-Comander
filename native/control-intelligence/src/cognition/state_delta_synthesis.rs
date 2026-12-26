//! Original state delta construction from actual adjacent fit observations.
//! Record fields proven unchanged in every original fit transition need not
//! be regenerated or guessed. Changed nested/collection roles are learned by
//! the existing pure typed source search, then assembled using explicit
//! native record replacement. Independent whole and local evaluation remain
//! required; observed preservation is never a universal causal assertion.
use super::{sha,esc,R};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::AtomicBool;
use super::super::{engineering,native_skill,structured_program_synthesis,goal_competence_acquisition};

fn delta_plan(pairs:&[(&Value,&Value)],path:&str,preserved:&mut Vec<String>,depth:u8)->Option<Value>{
 if depth>8||pairs.is_empty(){return None;}
 if pairs.iter().all(|(a,b)|a==b){preserved.push(path.to_owned());return Some(json!({"kind":"unchanged"}));}
 if !pairs.iter().all(|(a,b)|a.is_object()&&b.is_object()){return Some(json!({"kind":"replace"}));}
 let keys=pairs.iter().flat_map(|(a,b)|a.as_object().unwrap().keys().chain(b.as_object().unwrap().keys())).cloned().collect::<BTreeSet<_>>();
 if keys.len()>64{return None;}
 let before_count=preserved.len();let mut updates=BTreeMap::new();
 for key in keys{
  let child=format!("{path}/{}",esc(&key));
  if pairs.iter().all(|(a,b)|a.get(&key)==b.get(&key)){preserved.push(child);continue;}
  // Explicit field deletion is a different mechanism: a merge cannot
  // silently keep an actually removed role. Let whole transition search
  // discover the appropriate representation instead.
  if pairs.iter().any(|(_,b)|b.get(&key).is_none()){return None;}
  let children=pairs.iter().map(|(a,b)|a.get(&key).zip(b.get(&key))).collect::<Option<Vec<_>>>();
  let spec=if let Some(inner)=children{delta_plan(&inner,&child,preserved,depth+1)?}else{json!({"kind":"replace"})};
  if spec["kind"]!="unchanged"{updates.insert(key,spec);}
 }
 if updates.is_empty(){return Some(json!({"kind":"unchanged"}));}
 if preserved.len()==before_count{
  // No proven interior preservation: learn the complete changed subtree.
  Some(json!({"kind":"replace"}))
 }else{Some(json!({"kind":"merge","children":updates}))}
}
fn extract(spec:&Value,target:&Value)->Option<Value>{
 match spec["kind"].as_str()?{
  "replace"=>Some(target.clone()),
  "merge"=>Some(json!(spec["children"].as_object()?.iter().map(|(k,s)|Some((k.clone(),extract(s,target.get(k)?)?))).collect::<Option<BTreeMap<_,_>>>()?)),
  _=>None,
 }
}
fn projected(rows:&Value,spec:&Value)->R<Value>{
 let rows=rows.as_array().ok_or("E_SCOPE: original observed state delta rows")?;
 let mut out=Vec::new();for row in rows{
  if row["partition"]!="fit"{return Err("E_SCOPE: independent state delta labels cannot enter construction".into());}
  let mut copy=row.clone();copy["output"]=extract(spec,&row["output"]).ok_or("E_EVIDENCE: exact original changed state projection unavailable")?;out.push(copy);
 }Ok(json!(out))
}
fn seal(v:&Value)->Value{json!({"body":v,"digest":sha(&v.to_string())})}
fn open(v:&Value)->R<Value>{if v["digest"].as_str()!=Some(sha(&v["body"].to_string()).as_str()){return Err("E_INTEGRITY: original delta construction cursor".into());}Ok(v["body"].clone())}
fn reconstruct(spec:&Value,path:&str,delta:&str)->R<Value>{
 match spec["kind"].as_str(){
  Some("replace")=>Ok(if path.is_empty(){json!({"op":"var","name":delta})}else{json!({"op":"get","value":{"op":"var","name":delta},"path":path})}),
  Some("merge")=>{
   let fields=spec["children"].as_object().ok_or("E_INTEGRITY: original state delta merge roles")?.iter().map(|(k,s)|Ok((k.clone(),reconstruct(s,&format!("{path}/{}",esc(k)),delta)?))).collect::<R<BTreeMap<_,_>>>()?;
   Ok(json!({"op":"merge","replace":true,"args":[{"op":"input","path":format!("/state{path}")},{"op":"record","fields":fields}]}))
  },_=>Err("E_INTEGRITY: original state delta operation".into())
 }
}
fn read_role(v:&Value,role:&str)->bool{
 if v["op"]=="const"{return false;}
 if v["op"]=="input"{let path=v["path"].as_str().unwrap_or("");let prefix=format!("/{}",esc(role));return path.is_empty()||path==prefix||path.strip_prefix(prefix.as_str()).is_some_and(|s|s.starts_with('/'));}
 match v{Value::Array(a)=>a.iter().any(|x|read_role(x,role)),Value::Object(o)=>o.iter().any(|(k,x)|(v["op"]!="match"||k!="pattern")&&read_role(x,role)),_=>false}
}
fn candidate(state:&Value,changed:&Value,rows:&Value)->R<Value>{
 let program=&changed["program"];engineering::validate_owned_execution(program)?;
 let (functions,callable)=engineering::link_pure_mechanism(program,"original-observed-state-delta")?;
 let names=rows[0]["input"].as_object().ok_or("E_INTEGRITY: original state delta external role")?.keys().filter(|name|read_role(program,name)).cloned().collect::<Vec<_>>();
 let arg=json!({"op":"record","fields":names.iter().map(|n|(n.clone(),json!({"op":"input","path":format!("/{}",esc(n))}))).collect::<BTreeMap<_,_>>()});
 let delta_name=format!("original_state_delta_{}",&sha(&program.to_string())[..16]);
 let output=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,
  "body":{"op":"let","bindings":[{"name":delta_name,"value":{"op":"call","name":callable,"args":[arg]}}],"body":reconstruct(&state["deltaRolePlan"],"",&delta_name)?}});
 engineering::validate_owned_execution(&output)?;
 Ok(json!({"schema":"asterion.control.constructed-procedure/1","program":output,"programDigest":engineering::digest("control.engineering.source",&output)?,
  "constructedBy":"native-observed-state-delta-composition","actualChangedStateSourceCandidate":changed,"trainingRoots":changed["trainingRoots"],
  "actualObservedPreservedStateRolePaths":state["preservedOriginalPaths"],"actualChangedStateRolePlan":state["deltaRolePlan"],
  "actualDeltaFitMatched":true,"wholeOriginalTransitionFitReplayPending":true,"independentQualification":false,"activationAuthorized":false,"generalEngineeringQualified":false}))
}
pub(super) fn start(grammar:&Value,rows:&Value,mapping:&Value)->R<Option<Value>>{
 let Some(fit)=rows.as_array().filter(|r|r.len()>=4)else{return Ok(None);};
 let mut preserved=Vec::new();let pairs=fit.iter().map(|r|(&r["input"]["state"],&r["output"])).collect::<Vec<_>>();
 let Some(spec)=delta_plan(&pairs,"",&mut preserved,0)else{return Ok(None);};
 if spec["kind"]!="merge"||preserved.is_empty()||preserved.len()>128{return Ok(None);}
 let changed=projected(rows,&spec)?;
 let outputs=changed.as_array().unwrap().iter().map(|r|&r["output"]).collect::<Vec<_>>();
 let Ok(shape)=native_skill::shape(&outputs)else{return Ok(None);};
 let mut delta_mapping=mapping.clone();delta_mapping["outputShape"]=shape.clone();
 let mut local=grammar.clone();local["start"]=json!("object");
 let local=goal_competence_acquisition::augment_structural_grammar(&local,&delta_mapping)?;
 let structured=structured_program_synthesis::start(&local,&changed,&shape)?;
 let(phase,child)=if let Some(cursor)=structured{("structured-delta",cursor)}else{("whole-delta",engineering::start_search(&json!({"grammar":local,"observations":changed}),false)?)};
 Ok(Some(seal(&json!({"schema":"asterion.control.original-state-delta-construction/1","originalFitDigest":sha(&rows.to_string()),
  "deltaRolePlan":spec,"preservedOriginalPaths":preserved,"grammar":local,"phase":phase,"child":child}))))
}
pub(super) fn resume(cursor:&Value,rows:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 let mut v=open(cursor)?;
 if v["schema"]!="asterion.control.original-state-delta-construction/1"||v["originalFitDigest"]!=sha(&rows.to_string()){return Err("E_SCOPE: original observed delta fit changed".into());}
 let fit=projected(rows,&v["deltaRolePlan"])?;
 let actual=if v["phase"]=="structured-delta"{structured_program_synthesis::resume(&v["child"],&v["grammar"],&fit,grant,c)?}
  else{let grammar=v["grammar"].clone();goal_competence_acquisition::resume_acquired_fit_search(&mut v,&grammar,&fit,grant,c)?};
 if actual["state"]=="suspended"{v["child"]=actual["checkpoint"].clone();return Ok(json!({"state":"suspended","checkpoint":seal(&v)}));}
 if actual["state"]=="candidate"{return Ok(json!({"state":"candidate","candidate":candidate(&v,&actual["candidate"],rows)?}));}
 if v["phase"]=="structured-delta"{v["phase"]=json!("whole-delta");v["child"]=engineering::start_search(&json!({"grammar":v["grammar"],"observations":fit}),false)?;
  goal_competence_acquisition::reset_acquired_fit_priority(&mut v);return Ok(json!({"state":"suspended","checkpoint":seal(&v)}));}
 Ok(json!({"state":"original-delta-construction-unresolved","actualOriginalDeltaSearchDisposition":actual,"independentLabelsConsulted":false}))
}
