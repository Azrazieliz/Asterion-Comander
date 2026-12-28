//! Execute actual source-qualified independent pure native stages together.
//! Every branch has a separate renewable exact input/capsule cursor. Commit
//! only a contiguous dependency-valid prefix, independent of host timing;
//! no connector read or action is admitted by this computation frontier.
use super::*;
fn ready<'a>(ns:&'a[Value],links:&[Value],at:usize,outputs:&Value)->Result<Vec<&'a Value>,String>{
 let deps=hybrid_workflow_scheduling::dependencies(ns,links)?;let mut result=vec![];
 for node in ns.iter().skip(at){if node["kind"]!="native"{break;}let id=field(node,"id")?;if deps[id].iter().any(|d|outputs.get(d).is_none()){break;}result.push(node);}
 Ok(result)
}
fn source_binding(body:&Value,outputs:&Value,run:&str,node:&Value)->Result<(Value,String,String),String>{
 let inputs=input(body,outputs,node)?;let request=request_id(run,field(node,"id")?,&inputs)?;
 let digest=pin("control.native-skill.inputs",&inputs)?;Ok((inputs,request,digest))
}
fn child_matches(node:&Value,row:&Value,request:&str,inputs:&Value,input_digest:&str)->bool{
 if row["nodeId"]!=node["id"]||row["capsuleDigest"]!=node["capsule"]["digest"]||row["requestId"]!=request||row["externalInputDigest"]!=input_digest{return false;}
 if !row["checkpoint"].is_null(){let cp=&row["checkpoint"]["value"];if cp["requestId"]!=request||cp["capsule"]!=node["capsule"]||cp["externalInputs"]!=*inputs||cp["externalInputDigest"]!=input_digest{return false;}}
 if !row["result"].is_null(){let r=&row["result"];if r["requestId"]!=request||r["skillDigest"]!=node["capsule"]["digest"]||r["externalEffectsAuthorized"]!=false{return false;}
  if r["state"]=="completed"&&(r["externalInputDigest"]!=input_digest||r["executionEstablished"]!=true){return false;}
  if r["state"]=="blocked"&&r["executionEstablished"]!=false{return false;}
  if !matches!(r["state"].as_str(),Some("completed"|"blocked")){return false;}
 }true
}
struct Job{ordinal:usize,inputs:Value,node:Value,request:String,checkpoint:Value,memory:u64,work:u64}
fn execute(job:Job,c:&AtomicBool)->Result<(usize,Value),String>{
 let native=&job.node["capsule"];let cp=if job.checkpoint.is_null(){native_skill::start(&json!({"capsule":native,"inputs":job.inputs,"requestId":job.request,"grant":{"memoryBytes":job.memory}}),c)?["checkpoint"].clone()}else{job.checkpoint};
 let result=native_skill::resume(&json!({"checkpoint":cp,"grant":{"steps":job.work,"memoryBytes":job.memory}}),c)?;
 if result["stepsThisGrant"].as_u64().unwrap_or(u64::MAX)>job.work{return Err("E_RESOURCE: independent native workflow stage exceeded its actual work grant".into());}
 Ok((job.ordinal,result))
}
/// Preserve unchanged independent sibling work after an independently
/// qualified replacement of an earlier pure stage. Any changed capsule
/// gets a new exact child cursor; no historical sibling results are reused
/// against changed inputs or source.
pub(super) fn recover_frontier(v:&mut Value,prior:&Value)->Result<(),String>{
 if prior.is_null(){v["nativeBatch"]=Value::Null;return Ok(());}
 let body=v["definition"]["body"].clone();let ns=nodes(&body)?;let at=v["next"].as_u64().ok_or("E_INTEGRITY: actual recovery native frontier prefix")? as usize;
 let links=body["links"].as_array().ok_or("E_INTEGRITY: actual recovery native frontier source links")?;let current=ready(ns,links,at,&v["outputs"])?;
 let old=prior["children"].as_array().ok_or("E_INTEGRITY: actual prior native recovery child state")?;
 if old.len()>current.len()||old.is_empty()||prior["start"]!=json!(at){return Err("E_INTEGRITY: actual prior native recovery stage scope changed".into());}
 let run=field(v,"run")?.to_owned();let mut children=vec![];
 for(i,row)in old.iter().enumerate(){let n=current[i];if row["nodeId"]!=n["id"]{return Err("E_INTEGRITY: actual independent recovery source node changed".into());}
  let(inputs,request,digest)=source_binding(&body,&v["outputs"],&run,n)?;
  if row["capsuleDigest"]==n["capsule"]["digest"]{
   if !child_matches(n,row,&request,&inputs,&digest){return Err("E_INTEGRITY: actual retained independent recovery sibling changed".into());}children.push(row.clone());
  }else{children.push(json!({"nodeId":n["id"],"capsuleDigest":n["capsule"]["digest"],"requestId":request,"externalInputDigest":digest,"checkpoint":null,"result":null,"actualWorkConsumed":0}));}
 }
 v["nativeBatch"]=json!({"schema":"asterion.control.independent-native-workflow-frontier/1","definitionDigest":v["definition"]["digest"],"start":at,"children":children,"originalExternalEffectsAuthorized":false});Ok(())
}
pub(super) fn advance(q:&Value,v:&mut Value,body:&Value,ns:&[Value],at:usize,m:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 if body["executionFrontiers"].as_array().is_none()||!v["nativeCursor"].is_null(){return Ok(None);}
 let ready=ready(ns,body["links"].as_array().ok_or("E_INTEGRITY: native workflow source links")?,at,&v["outputs"])?;
 let had=!v["nativeBatch"].is_null();if ready.len()<2&&!had{return Ok(None);}
 if !q["observation"].is_null()||!q["observations"].is_null()||!v["pending"].is_null(){return Err("E_SCOPE: pure native frontier cannot consume external observations".into());}
 let run=field(v,"run")?.to_owned();let definition=v["definition"]["digest"].clone();
 if !had{
  let mut items=vec![];for node in &ready{let(_,request,digest)=source_binding(body,&v["outputs"],&run,node)?;
   items.push(json!({"nodeId":node["id"],"capsuleDigest":node["capsule"]["digest"],"requestId":request,"externalInputDigest":digest,"checkpoint":null,"result":null,"actualWorkConsumed":0}));}
  v["nativeBatch"]=json!({"schema":"asterion.control.independent-native-workflow-frontier/1","definitionDigest":definition,"start":at,"children":items,"originalExternalEffectsAuthorized":false});
 }
 let batch=&v["nativeBatch"];let children=batch["children"].as_array().ok_or("E_INTEGRITY: exact native batch children")?;
 if batch["schema"]!="asterion.control.independent-native-workflow-frontier/1"||batch["definitionDigest"]!=definition||batch["start"].as_u64()!=Some(at as u64)||batch["originalExternalEffectsAuthorized"]!=false||children.is_empty()||children.len()>ready.len(){return Err("E_INTEGRITY: independent native workflow frontier changed".into());}
 let mut jobs=Vec::new();for(i,row)in children.iter().enumerate(){stop(c)?;let node=ready[i];let(inputs,request,digest)=source_binding(body,&v["outputs"],&run,node)?;
  if !child_matches(node,row,&request,&inputs,&digest){return Err("E_INTEGRITY: native workflow child source, input or cursor changed".into());}
  if row["result"].is_null(){let needed=engineering::resident_bytes(&json!({"capsule":node["capsule"],"inputs":inputs,"checkpoint":row["checkpoint"]}))?.saturating_mul(4).max(1);
   jobs.push((i,needed,row["actualWorkConsumed"].as_u64().unwrap_or(0),inputs,request));}
 }
 if children[0]["result"]["state"]=="blocked"{
  return Ok(Some(json!({"state":"blocked","node":ready[0]["id"],"actualNativeBlocker":children[0]["result"],"completedReceipts":v["receipts"],"actualBlockedWorkAlreadyAccountedInCheckpoint":true,"externalEffectsAuthorized":false})));
 }
 // No blocked non-prefix child can manufacture a completed prefix.
 // A previously committed independent sibling remains in the normal
 // exact receipt ledger rather than being rerun on each remaining quantum.
 let held=engineering::resident_bytes(v)?.saturating_mul(2);let available=m.saturating_sub(held);
 let total=q["grant"]["steps"].as_u64().or_else(||q["grant"]["work"].as_u64()).unwrap_or(10000);
 let workers=std::thread::available_parallelism().map(|n|n.get()).unwrap_or(1);
 let requested=q["grant"]["parallelNativeWorkers"].as_u64().and_then(|n|usize::try_from(n).ok()).unwrap_or(workers).max(1).min(workers);
 let minimum_needed=jobs.iter().map(|r|r.1).min().unwrap_or(0);jobs.sort_by_key(|r|(r.2,r.0));
 let mut selected=vec![];let mut reserved=0u64;for job in jobs{if selected.len()>=requested||selected.len()as u64>=total{break;}if job.1>available.saturating_sub(reserved){continue;}reserved=reserved.saturating_add(job.1);selected.push(job);}
 let selected_count=selected.len();let mut consumed=0u64;let mut blockers=Vec::new();
 if !selected.is_empty(){
  let count=selected.len()as u64;let spare=available.saturating_sub(reserved)/count;let share=total/count;
  let tasks=selected.into_iter().map(|(i,needed,_,inputs,request)|Job{ordinal:i,inputs,node:(*ready[i]).clone(),request,checkpoint:v["nativeBatch"]["children"][i]["checkpoint"].clone(),memory:needed.saturating_add(spare),work:share}).collect::<Vec<_>>();
  let results=std::thread::scope(|scope|{let handles=tasks.into_iter().map(|job|{let ordinal=job.ordinal;scope.spawn(move||(ordinal,execute(job,c)))}).collect::<Vec<_>>();handles.into_iter().map(|h|h.join().map_err(|_|"E_INTERNAL: independent native workflow computation panicked".to_owned())).collect::<Result<Vec<_>,String>>()})?;
  for(i,result)in results{let result=match result{Ok((ordinal,result))if ordinal==i=>result,Ok(_)=>return Err("E_INTEGRITY: independent native child ordinal changed".into()),Err(e)if e.starts_with("E_RESOURCE")=>{blockers.push(json!({"node":ready[i]["id"],"kind":"child-resource","detail":e}));continue;},Err(e)=>return Err(e)};
   let used=result["stepsThisGrant"].as_u64().unwrap_or(u64::MAX);consumed=consumed.checked_add(used).ok_or("E_RESOURCE: independent native work accounting")?;
   if consumed>total{return Err("E_RESOURCE: summed independent native work exceeds grant".into());}
   let row=&mut v["nativeBatch"]["children"][i];row["actualWorkConsumed"]=json!(row["actualWorkConsumed"].as_u64().unwrap_or(0).saturating_add(used));
   match result["state"].as_str(){Some("suspended")=>{row["checkpoint"]=result["checkpoint"].clone();blockers.push(json!({"node":ready[i]["id"],"blocker":result["blocker"]}));},Some("completed"|"blocked")=>{row["result"]=result;row["checkpoint"]=Value::Null;},_=>return Err("E_INTEGRITY: independent native result state".into())}
  }
 }
 v["totalNativeWork"]=json!(v["totalNativeWork"].as_u64().unwrap_or(0).saturating_add(consumed));
 let mut committed=0usize;
 loop{
  let Some(row)=v["nativeBatch"]["children"].as_array().and_then(|r|r.first()).cloned()else{v["nativeBatch"]=Value::Null;break;};
  let index=v["next"].as_u64().ok_or("E_INTEGRITY: native workflow prefix")? as usize;let node=ns.get(index).ok_or("E_INTEGRITY: native workflow child position")?;
  let(inputs,request,digest)=source_binding(body,&v["outputs"],&run,node)?;
  if !child_matches(node,&row,&request,&inputs,&digest){return Err("E_INTEGRITY: actual independent child result source changed".into());}
  match row["result"]["state"].as_str(){
   Some("completed")=>{let result=row["result"].clone();completed(v,node,&inputs,result["results"].clone(),result)?;v["nativeBatch"]["children"].as_array_mut().unwrap().remove(0);v["nativeBatch"]["start"]=v["next"].clone();committed+=1;},
   Some("blocked")if committed==0&&consumed==0=>return Ok(Some(json!({"state":"blocked","node":node["id"],"actualNativeBlocker":row["result"],"completedReceipts":v["receipts"],"actualBlockedWorkAlreadyAccountedInCheckpoint":true,"externalEffectsAuthorized":false}))),
   _=>break
  }
 }
 let cp=checkpoint(v.clone())?;bound(&cp,m)?;
 Ok(Some(json!({"state":"suspended","checkpoint":cp,"actualNativeIndependentFrontier":{"actualAdmittedParallelWorkerCount":selected_count,"actualSummedChildWorkThisGrant":consumed,"actualCompletedDependencyPrefixThisGrant":committed,"actualPureSourceOnly":true},"blocker":if blockers.is_empty()&&consumed==0&&committed==0{json!({"kind":"native-frontier-resource","minimumMemoryBytes":held.saturating_add(minimum_needed),"actualIndependentStageWorkGrant":total})}else{json!({"kind":"native-frontier-continuation","actualChildBlockers":blockers})},"externalEffectsAuthorized":false})))
}
