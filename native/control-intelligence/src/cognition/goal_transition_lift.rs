//! Autonomous structural lifting of a previously independently observed
//! local transition into an arbitrary-length pure state procedure. The
//! new task need provide only actual source input sequences and terminal
//! outcomes; a manually authored algorithm or a full labeled trajectory is
//! not needed. Construction never receives the protected outcome partition.
use super::{sha,esc,st,R,engineering,native_skill};
use crate::cognition::continuation;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native transition procedure lifting".into())}else{Ok(())}}
fn var(s:&str)->Value{json!({"op":"var","name":s})}
fn input(p:&str)->Value{json!({"op":"input","path":p})}
fn get(v:Value,p:&str)->Value{if p.is_empty(){v}else{json!({"op":"get","value":v,"path":p})}}
fn record(fields:BTreeMap<String,Value>)->Value{json!({"op":"record","fields":fields})}
fn array(items:Vec<Value>)->Value{json!({"op":"array","items":items})}
fn push(a:Value,b:Value)->Value{json!({"op":"concat","args":[a,array(vec![b])]})}
fn leaf(p:&str)->String{p.rsplit('/').next().unwrap_or("").replace("~1","/").replace("~0","~")}
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
#[derive(Clone)]struct Port{path:String,shape:Value}
fn ports(s:&Value,p:&str,out:&mut Vec<Port>,depth:usize,c:&AtomicBool)->R<()>{
 stop(c)?;if depth>64{return Err("E_RESOURCE: native transition role nesting".into());}
 if s["optional"]==true||s["kind"]=="unobserved"{return Ok(());}
 out.push(Port{path:p.into(),shape:s.clone()});
 if s["nullable"]!=true{for key in native_skill::common_record_keys(s){if let Some(role)=native_skill::total_port_shape(s,&[key.clone()]){ports(&role,&format!("{p}/{}",esc(&key)),out,depth+1,c)?;}}}
 Ok(())
}
fn current_ports(mapping:&Value,c:&AtomicBool)->R<Vec<Port>>{
 let mut out=vec![];for r in mapping["inputRoles"].as_array().into_iter().flatten(){ports(&r["shape"],&format!("/{}",esc(st(r,"role")?)),&mut out,0,c)?;}Ok(out)
}
fn options(ports:&[Port],shape:&Value,name:&str,collection:bool)->Vec<Value>{
 let mut out=ports.iter().filter(|p|if collection{p.shape["kind"]=="array"&&p.shape["nullable"]!=true&&native_skill::compatible(&p.shape["item"],shape)}else{native_skill::compatible(&p.shape,shape)})
 .map(|p|{
  let a=canon(&leaf(&p.path));let b=canon(&leaf(name));let rank=if a==b{20}else if collection&&(a.strip_suffix('s')==Some(b.as_str())||a.strip_suffix("list")==Some(b.as_str())){15}else{0};
  json!({"path":p.path,"literalRolePreference":rank})
 }).collect::<Vec<_>>();
 out.sort_by_key(|r|(std::cmp::Reverse(r["literalRolePreference"].as_u64().unwrap_or(0)),r["path"].as_str().unwrap_or("").to_owned()));out
}
fn ctx_fields(shape:&Value,path:&str,out:&mut Vec<(String,Value)>)->Option<()>{
 if shape["optional"]==true{return Some(());}
 if shape["kind"]=="record"&&shape["nullable"]!=true{let fields=shape["fields"].as_object()?;if fields.is_empty(){return Some(());}for(k,s)in fields{ctx_fields(s,&format!("{path}/{}",esc(k)),out)?;}return Some(());}
 out.push((path.into(),shape.clone()));Some(())
}
fn output_modes(state:&Value,desired:&Value,c:&AtomicBool)->R<Vec<Value>>{
 let mut out=vec![];let mut target=vec![];ports(state,"",&mut target,0,c)?;
 for p in target{
  if native_skill::compatible(&p.shape,desired)||native_skill::compatible(desired,&p.shape){out.push(json!({"mode":"final","projection":p.path}));}
  if desired["kind"]=="array"&&(native_skill::compatible(&p.shape,&desired["item"])||native_skill::compatible(&desired["item"],&p.shape)){
   out.push(json!({"mode":"post-event-history","projection":p.path}));out.push(json!({"mode":"complete-history","projection":p.path}));
  }
 }
 Ok(out)
}
pub(super) fn available(q:&Value,mapping:&Value)->bool{
 q["skills"].as_object().into_iter().flatten().any(|(_,cap)|cap["body"]["originalObservedTransitionInterface"]["body"]["actualIndependentOriginalTransitionsPassed"]==true)&&
 mapping["inputRoles"].as_array().into_iter().flatten().any(|r|contains_collection(&r["shape"]))
}
fn contains_collection(shape:&Value)->bool{shape["kind"]=="array"||shape["fields"].as_object().into_iter().flatten().any(|(_,v)|contains_collection(v))}
fn inventory(q:&Value,mapping:&Value,corpus:&Value,c:&AtomicBool)->R<Vec<Value>>{
 let ports=current_ports(mapping,c)?;let mut plans=vec![];
 for(name,cap)in q["skills"].as_object().into_iter().flatten(){
  stop(c)?;if !name.starts_with("project:")&&!name.starts_with("transient-study:"){continue;}
  let body=&cap["body"];let interface=&body["originalObservedTransitionInterface"];let b=&interface["body"];
  if b["actualIndependentOriginalTransitionsPassed"]!=true||b["freshDestinationSequenceOutcomeEstablished"]!=false{continue;}
  let Some([stage])=body["stages"].as_array().map(Vec::as_slice)else{continue;};
  let source=format!("acquired-skill:{name}:{}:{}",cap["digest"],stage["id"]);
  let Some(admitted)=corpus.as_array().into_iter().flatten().find(|r|r["sourceRoot"]==source&&r["program"]==stage["program"])else{continue;};
  native_skill::validate_capsule(cap)?;let roles=&b["roles"];
  let sequences=options(&ports,&roles["orderedElementInputShape"],"event",true);let states=options(&ports,&roles["stateInputShape"],"state",false);
  if sequences.is_empty()||states.is_empty(){continue;}
  let modes=output_modes(&roles["stateOutputShape"],&mapping["outputShape"],c)?;if modes.is_empty(){continue;}
  let base=vec![json!({"role":"sequence","options":sequences}),json!({"role":"initial","options":states})];let mut contexts=vec![];
  if roles["unchangedContextInputPath"].is_string(){
   let shape=&stage["inputShape"]["fields"]["context"];
   let direct=options(&ports,shape,"context",false);if !direct.is_empty(){let mut x=base.clone();x.push(json!({"role":"context","options":direct}));contexts.push(("whole",x));}
   // Optional context fields are not invented. A fixed record may also
   // be assembled from arbitrary separately named actual source fields.
   let mut leaves=vec![];if ctx_fields(shape,"",&mut leaves).is_some()&&leaves.iter().all(|(p,_)|!p.is_empty()){
    let mut x=base.clone();let mut complete=true;for(p,s)in leaves{let choices=options(&ports,&s,&p,false);if choices.is_empty(){complete=false;break;}x.push(json!({"role":format!("context{p}"),"options":choices}));}
    if complete{contexts.push(("assembled",x));}
   }
  }else{contexts.push(("none",base));}
  for(mode,mut bindings)in contexts{bindings.sort_by_key(|r|(r["options"].as_array().map_or(0,Vec::len),r["role"].as_str().unwrap_or("").to_owned()));
   for output in &modes{let basis=json!({"capabilityId":name,"capsuleDigest":cap["digest"],"interfaceDigest":interface["digest"],"actualOriginalStageInventoryDigest":sha(&admitted.to_string()),"bindings":bindings,"contextMode":mode,"output":output});
    plans.push(json!({"body":basis,"digest":sha(&basis.to_string())}));}}
 }
 plans.sort_by_key(|p|{
  let preferred=p["body"]["bindings"].as_array().into_iter().flatten().map(|r|r["options"].as_array().and_then(|a|a.first()).and_then(|v|v["literalRolePreference"].as_u64()).unwrap_or(0)).sum::<u64>();
  (std::cmp::Reverse(preferred),p["body"]["contextMode"]=="assembled",p["body"]["output"]["mode"]!="final",p["digest"].as_str().unwrap_or("").to_owned())
 });Ok(plans)
}
pub(super) fn choices(plan:&Value,indices:&[usize])->Option<(BTreeMap<String,String>,u64)>{
 let roles=plan["body"]["bindings"].as_array()?;if roles.len()!=indices.len(){return None;}
 let mut map=BTreeMap::new();let mut score=0u64;for(r,i)in roles.iter().zip(indices){let option=r["options"].as_array()?.get(*i)?;let path=option["path"].as_str()?;let role=r["role"].as_str()?;
  // Repeated reads and nested fan-out are legitimate hypotheses. The
  // fresh complete fit and frozen independent assessment, not an arbitrary
  // one-to-one naming assumption, decide whether they implement the goal.
  map.insert(role.into(),path.into());score=score.saturating_add(option["literalRolePreference"].as_u64().unwrap_or(0));}
 Some((map,score))
}
fn next_indices(plan:&Value,indices:&mut Vec<usize>)->bool{
 let Some(roles)=plan["body"]["bindings"].as_array()else{return false;};for i in (0..indices.len()).rev(){indices[i]+=1;if indices[i]<roles[i]["options"].as_array().map_or(0,Vec::len){return true;}indices[i]=0;}false
}
fn ctx_record(map:&BTreeMap<String,String>,prefix:&str)->Value{
 if let Some(path)=map.get(prefix){return input(path);}
 let fields=map.keys().filter_map(|r|r.strip_prefix(&format!("{prefix}/")).and_then(|tail|tail.split('/').next())).collect::<BTreeSet<_>>();
 record(fields.into_iter().map(|f|(leaf(f),ctx_record(map,&format!("{prefix}/{f}")))).collect())
}
fn make(q:&Value,plan:&Value,indices:&[usize],corpus:&Value)->R<Option<Value>>{
 let Some((bindings,score))=choices(plan,indices)else{return Ok(None);};let b=&plan["body"];let cap=&q["skills"][st(b,"capabilityId")?];
 if cap["digest"]!=b["capsuleDigest"]||cap["body"]["originalObservedTransitionInterface"]["digest"]!=b["interfaceDigest"]{return Err("E_INTEGRITY: original native transition donor changed".into());}
 let stage=&cap["body"]["stages"][0];let Some(admitted)=corpus.as_array().into_iter().flatten().find(|r|sha(&r.to_string())==b["actualOriginalStageInventoryDigest"].as_str().unwrap_or(""))else{return Err("E_INTEGRITY: exact native transition source inventory changed".into());};
 let interface=&cap["body"]["originalObservedTransitionInterface"]["body"];let roles=&interface["roles"];let identity=sha(&json!([plan["digest"],bindings]).to_string());
 let(functions,entry)=engineering::link_pure_mechanism(&stage["program"],&format!("acquired-transition-lift:{identity}"))?;
 let state="source_lift_carried_state";let item="source_lift_element";let index="source_lift_index";let next="source_lift_next";
 let initial=input(&bindings["initial"]);let output_path=st(&b["output"],"projection").or_else(|_|b["output"]["projection"].as_str().ok_or("E_INTEGRITY: lifted state output projection"))?;
 let history=b["output"]["mode"]!="final";let prefix=roles["precedingSequenceInputPath"].is_string();
 let mut init=BTreeMap::from([("state".into(),initial.clone())]);
 let mut argument=BTreeMap::from([("state".into(),get(var(state),"/state")),("event".into(),var(item))]);
 let mut result=BTreeMap::from([("state".into(),var(next))]);
 if roles["sequenceIndexInputPath"].is_string(){argument.insert("index".into(),var(index));}
 if prefix{argument.insert("prefix".into(),get(var(state),"/prefix"));init.insert("prefix".into(),array(vec![]));result.insert("prefix".into(),push(get(var(state),"/prefix"),var(item)));}
 if roles["unchangedContextInputPath"].is_string(){let bound=if b["contextMode"]=="whole"{input(&bindings["context"])}else{ctx_record(&bindings,"context")};argument.insert("context".into(),bound);}
 if history{init.insert("history".into(),if b["output"]["mode"]=="complete-history"{array(vec![get(initial,output_path)])}else{array(vec![])});result.insert("history".into(),push(get(var(state),"/history"),get(var(next),output_path)));}
 // Validate every exact original transition input and output contract,
 // including invocation inside the synthesized recurrence, not merely
 // the terminal result of a conveniently matching fit example.
 let step=engineering::guard_original_native_stage_call(stage,&entry,record(argument))?;
 let fold=json!({"op":"fold","value":input(&bindings["sequence"]),"initial":record(init),"itemName":item,"indexName":index,"accumulatorName":state,
  "body":{"op":"let","bindings":[{"name":next,"value":get(step,"/state")}],"body":record(result)}});
 let body=if history{get(fold,"/history")}else{get(get(fold,"/state"),output_path)};let program=engineering::program(body,&functions);engineering::validate_owned_execution(&program)?;
 let proof=json!({"schema":"asterion.control.derived-native-source-transition-lift/1","actualOriginalCapsuleDigest":cap["digest"],"actualOriginalIndependentlyObservedTransitionInterfaceDigest":b["interfaceDigest"],"actualOriginalTransitionProgramDigest":stage["programDigest"],"actualOriginalStepIndependentQualificationDigest":interface["actualIndependentLocalResultDigest"],"actualFrozenTypedCurrentRoleBindings":bindings,"actualFrozenResultInterpretation":b["output"],"actualOriginalTransitionContextMode":b["contextMode"],"actualDynamicOrderedFoldInsteadOfExpandedInstances":true,"actualOriginalStateTransitionContractsGuarded":true,"actualCompleteOriginalFitAndIndependentOutcomeStillRequired":true,"actualNoHistoricalExampleValuesEmbedded":true,"historicalValuesReused":false,"externalEffectsAuthorized":false});
 Ok(Some(json!({"sourceRoot":format!("acquired-transition-lift:{identity}"),"sourceLineage":admitted["sourceLineage"],"sourceContentLineage":admitted["sourceContentLineage"],"retainedSourceEvidence":admitted["retainedSourceEvidence"],"program":program,"actualFrozenTransitionLift":proof,"actualCurrentRolePreference":score})))
}
fn report(s:&Value,n:usize)->Value{
 if s["schema"]=="asterion.control.native-higher-order-lift-fit-cursor/1"{return json!({"actualOriginalTypedHigherOrderCompositionPlanCount":n,"actualCompletedPlanCount":s["planAt"],"actualComparedExecutableInterpretations":s["compared"],"actualFitCounterexamples":s["failed"],"actualConstructionBlockers":s["blocked"],"actualFitMatchingInterpretations":s["matched"],"actualSelectionUsesOnlyOriginalFitSourceOutcomes":true,"actualIndependentOutcomeLabelsConsulted":false,"actualCurrentIndependentTerminalQualification":false,"externalEffectsAuthorized":false});}
 if s["schema"]=="asterion.control.native-inverse-lift-fit-cursor/1"{return json!({"actualOriginalTypedInverseLiftPlanCount":n,"actualCompletedPlanCount":s["planAt"],"actualComparedExecutableInterpretations":s["compared"],"actualFitCounterexamples":s["failed"],"actualConstructionBlockers":s["blocked"],"actualFitMatchingInterpretations":s["matched"],"actualSelectionUsesOnlyOriginalFitSourceOutcomes":true,"actualIndependentOutcomeLabelsConsulted":false,"actualCurrentIndependentInverseQualification":false,"externalEffectsAuthorized":false});}
 json!({"actualOriginalTypedTransitionLiftPlanCount":n,"actualCompletedPlanCount":s["planAt"],"actualComparedExecutableInterpretations":s["compared"],"actualFitCounterexamples":s["failed"],"actualConstructionBlockers":s["blocked"],"actualFitMatchingInterpretations":s["matched"],"actualSelectionUsesOnlyOriginalFitSourceOutcomes":true,"actualIndependentOutcomeLabelsConsulted":false,"actualCurrentIndependentWholeSequenceQualification":false,"externalEffectsAuthorized":false})}
fn advance(s:&mut Value,plans:&[Value],at:usize,mut indices:Vec<usize>){
 if next_indices(&plans[at],&mut indices){s["indices"]=json!(indices);}else{s["planAt"]=json!(at+1);s["indices"]=Value::Null;}
 s["donor"]=Value::Null;s["caseAt"]=json!(0);s["vm"]=Value::Null;s["witnesses"]=json!([]);s["fitSteps"]=json!(0);s["fitNativeWork"]=json!(0);
}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Family{Transition,Inverse,HigherOrder}
fn build_family(family:Family,q:&Value,plan:&Value,indices:&[usize],corpus:&Value)->R<Option<Value>>{
 match family{Family::Transition=>make(q,plan,indices,corpus),Family::Inverse=>super::inverse_lift::make(q,plan,indices,corpus),Family::HigherOrder=>super::higher_order_lift::make(q,plan,indices,corpus)}
}
fn selected(family:Family,q:&Value,s:&Value,plans:&[Value],fit:&[Value],corpus:&Value,why:&str)->R<Value>{
 let best=&s["best"];let row=&best["donor"];
 let at=best["planAt"].as_u64().ok_or("E_INTEGRITY: selected original transition plan index")? as usize;
 let plan=plans.get(at).ok_or("E_INTEGRITY: selected original transition plan unavailable")?;
 let indices=best["indices"].as_array().ok_or("E_INTEGRITY: selected original transition role indices")?.iter().map(|v|v.as_u64().map(|n|n as usize).ok_or("E_INTEGRITY: selected original transition role index".into())).collect::<R<Vec<_>>>()?;
 if build_family(family,q,plan,&indices,corpus)?.as_ref()!=Some(row)||best["witnesses"].as_array().is_none_or(|a|a.len()!=fit.len()||a.iter().zip(fit).any(|(w,r)|w["originalFitCaseId"]!=r["id"]||w["originalSourceRoot"]!=r["sourceRoot"]||w["actualOriginalFitResultDigest"]!=sha(&r["output"].to_string())||w["actualCompleteOriginalFitOutcomeMatched"]!=true||w["actualNativeReceipt"].is_null())){return Err("E_INTEGRITY: selected actual complete transition mechanism fit changed".into());}
let mut roots=fit.iter().filter_map(|r|r["sourceRoot"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();for r in corpus.as_array().into_iter().flatten(){roots.extend(r["sourceRoot"].as_str().map(str::to_owned));roots.extend(r["sourceLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
 let proof=report(s,plans.len());let program=&row["program"];let digest=engineering::digest("control.engineering.source",program)?;
 let mut candidate=json!({"schema":"asterion.control.constructed-procedure/1","program":program,"programDigest":digest,"constructedBy":match family{Family::Transition=>"autonomous-native-transition-procedure-lifting",Family::Inverse=>"autonomous-native-inverse-procedure-lifting",Family::HigherOrder=>"autonomous-native-higher-order-cross-family-procedure-lifting"},"trainingRoots":roots,"fit":{"allObservedCasesMatched":true,"actualOriginalFitObservationCount":fit.len(),"actualOriginalFitReceipts":best["witnesses"]},"independentOutcomeLabelsConsulted":false,"activationAuthorized":false});
 let mut response=json!({"state":"candidate","receipt":proof,"selectionReason":why});
 match family{
 Family::Inverse=>{candidate["actualFrozenInverseLift"]=row["actualFrozenInverseLift"].clone();candidate["actualWholeInverseFitSelection"]=proof;response["actualInverseLiftDonor"]=row.clone();},
 Family::Transition=>{candidate["actualFrozenTransitionLift"]=row["actualFrozenTransitionLift"].clone();candidate["actualWholeSequenceFitSelection"]=proof;response["actualTransitionLiftDonor"]=row.clone();},
 Family::HigherOrder=>{candidate["actualFrozenHigherOrderLift"]=row["actualFrozenHigherOrderLift"].clone();candidate["actualWholeHigherOrderFitSelection"]=proof;response["actualHigherOrderLiftDonor"]=row.clone();}
 }
 response["candidate"]=candidate;Ok(response)
}
/// Recompute the same typed plans from exact original role metadata on each
/// continuation. The renewable frontier stores only the active assignment,
/// native VM and strongest measured complete original fit.
pub(super) fn resume(q:&Value,mapping:&Value,corpus:&Value,fit:&Value,checkpoint:&Value,grant:&Value,c:&AtomicBool)->R<Value>{resume_family(Family::Transition,q,mapping,corpus,fit,checkpoint,grant,c)}
pub(super) fn resume_inverse(q:&Value,mapping:&Value,corpus:&Value,fit:&Value,checkpoint:&Value,grant:&Value,c:&AtomicBool)->R<Value>{resume_family(Family::Inverse,q,mapping,corpus,fit,checkpoint,grant,c)}
pub(super) fn resume_higher_order(q:&Value,mapping:&Value,corpus:&Value,fit:&Value,checkpoint:&Value,grant:&Value,c:&AtomicBool)->R<Value>{resume_family(Family::HigherOrder,q,mapping,corpus,fit,checkpoint,grant,c)}
fn resume_family(family:Family,q:&Value,mapping:&Value,corpus:&Value,fit:&Value,checkpoint:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 let rows=fit.as_array().filter(|a|a.len()>=2&&a.iter().all(|r|r["partition"]=="fit")).ok_or("E_SCOPE: original fit-only transition lift")?;
 let proposed=match family{Family::Inverse=>super::inverse_lift::inventory(q,mapping,corpus,c),Family::HigherOrder=>super::higher_order_lift::inventory(q,mapping,corpus,c),Family::Transition=>inventory(q,mapping,corpus,c)};
 let plans=match proposed{Ok(plans)=>plans,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(json!({"state":"suspended","checkpoint":checkpoint,"reason":{"kind":"memory","actualSourceRoleInventoryResourceFrontier":e},"receipt":{"actualExecutableRoleInventoryIncomplete":true,"actualIndependentOutcomeLabelsConsulted":false,"externalEffectsAuthorized":false}})),Err(e)=>return Err(e)};
 let schema=match family{Family::Transition=>"asterion.control.native-transition-lift-fit-cursor/1",Family::Inverse=>"asterion.control.native-inverse-lift-fit-cursor/1",Family::HigherOrder=>"asterion.control.native-higher-order-lift-fit-cursor/1"};let basis=sha(&json!([plans,fit]).to_string());
 let mut s=if checkpoint.is_null(){json!({"schema":schema,"basis":basis,"planAt":0,"indices":null,"donor":null,"caseAt":0,"vm":null,"witnesses":[],"fitSteps":0,"fitNativeWork":0,"compared":0,"failed":0,"blocked":0,"matched":0,"best":null})}else{checkpoint.clone()};
 if s["schema"]!=schema||s["basis"]!=basis{return Err("E_INTEGRITY: original transition lift source scope changed".into());}
 let mut work=grant["steps"].as_u64().unwrap_or(4096);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let plan_resident=engineering::resident_bytes(&json!(plans))?.saturating_mul(2);let mut verified:Option<String>=None;
 loop{
  stop(c)?;let at=s["planAt"].as_u64().unwrap_or(u64::MAX)as usize;if at>plans.len(){return Err("E_INTEGRITY: transition lift search position".into());}
  if at==plans.len(){if s["best"].is_object(){return selected(family,q,&s,&plans,rows,corpus,"source-role-frontier-compared");}return Ok(json!({"state":"exhausted","receipt":report(&s,plans.len())}));}
  if work==0{if s["best"].is_object(){return selected(family,q,&s,&plans,rows,corpus,"best-actual-complete-fit-at-work-grant");}break;}
  let plan=&plans[at];if s["indices"].is_null(){s["indices"]=json!(vec![0usize;plan["body"]["bindings"].as_array().unwrap().len()]);}
  let indices=s["indices"].as_array().ok_or("E_INTEGRITY: typed transition role frontier")?.iter().map(|v|v.as_u64().map(|n|n as usize).ok_or("E_INTEGRITY: typed transition role choice".into())).collect::<R<Vec<_>>>()?;
  if s["donor"].is_null(){
   work-=1;let candidate=match build_family(family,q,plan,&indices,corpus){Ok(x)=>x,Err(e)if e.starts_with("E_INTEGRITY")||e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{s["blocked"]=json!(s["blocked"].as_u64().unwrap_or(0)+1);s["lastConstructionBlocker"]=json!(e);advance(&mut s,&plans,at,indices);continue;}};
   if let Some(row)=candidate{verified=Some(sha(&row.to_string()));s["donor"]=row;s["compared"]=json!(s["compared"].as_u64().unwrap_or(0)+1);}else{advance(&mut s,&plans,at,indices);continue;}
  }else{let digest=sha(&s["donor"].to_string());if verified.as_ref()!=Some(&digest){if build_family(family,q,plan,&indices,corpus)?.as_ref()!=Some(&s["donor"]){return Err("E_INTEGRITY: frozen transition lift candidate changed".into());}verified=Some(digest);}}
  let ix=s["caseAt"].as_u64().unwrap_or(u64::MAX)as usize;
  if ix>=rows.len()||s["witnesses"].as_array().is_none_or(|a|a.len()!=ix||a.iter().zip(rows).any(|(w,r)|w["originalFitCaseId"]!=r["id"]||w["actualOriginalFitResultDigest"]!=sha(&r["output"].to_string())||w["actualCompleteOriginalFitOutcomeMatched"]!=true)){return Err("E_INTEGRITY: original transition lift native fit witness changed".into());}
  if work==0{continue;}
  let program=s["donor"]["program"].clone();if s["vm"].is_null(){s["vm"]=continuation::start(&program,&rows[ix]["input"])?;}else if s["vm"]["state"]["program"]!=program||s["vm"]["state"]["input"]!=rows[ix]["input"]{return Err("E_INTEGRITY: original transition lift continuation changed".into());}
  let retained=engineering::resident_bytes(&s)?.saturating_mul(2).saturating_add(plan_resident);
  if retained>=memory{if s["best"].is_object(){return selected(family,q,&s,&plans,rows,corpus,"best-actual-complete-fit-at-memory-grant");}return Ok(json!({"state":"suspended","checkpoint":s,"reason":{"kind":"memory","minimumMemoryBytes":retained.saturating_add(1)},"receipt":report(&s,plans.len())}));}
  let actual=continuation::resume(&s["vm"],&json!({"steps":work,"memoryBytes":memory-retained}),c)?;let used=actual["receipt"]["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: original transition lift native work")?;
  if used>work{return Err("E_RESOURCE: transition lift exceeded native work grant".into());}work-=used.max(1);
  s["fitSteps"]=json!(s["fitSteps"].as_u64().unwrap_or(0).saturating_add(used));s["fitNativeWork"]=json!(s["fitNativeWork"].as_u64().unwrap_or(0).saturating_add(actual["receipt"]["nativeWorkThisGrant"].as_u64().unwrap_or(0)));
  if actual["state"]=="suspended"{s["vm"]=actual["checkpoint"].clone();
   if s["best"].is_object(){return selected(family,q,&s,&plans,rows,corpus,"best-actual-complete-fit-at-renewable-execution-frontier");}
   return Ok(json!({"state":"suspended","checkpoint":s,"reason":actual["blocker"],"receipt":report(&s,plans.len())}));}
  if actual["state"]!="completed"||actual["result"]!=rows[ix]["output"]{s["failed"]=json!(s["failed"].as_u64().unwrap_or(0)+1);advance(&mut s,&plans,at,indices);continue;}
  s["witnesses"].as_array_mut().unwrap().push(json!({"originalFitCaseId":rows[ix]["id"],"originalSourceRoot":rows[ix]["sourceRoot"],"actualOriginalFitResultDigest":sha(&actual["result"].to_string()),"actualCompleteOriginalFitOutcomeMatched":true,"actualNativeReceipt":actual["receipt"]}));
  s["caseAt"]=json!(ix+1);s["vm"]=Value::Null;
  if ix+1==rows.len(){s["matched"]=json!(s["matched"].as_u64().unwrap_or(0)+1);
   let score=|r:&Value|(std::cmp::Reverse(r["donor"]["actualCurrentRolePreference"].as_u64().unwrap_or(0)),r["fitSteps"].as_u64().unwrap_or(u64::MAX),r["fitNativeWork"].as_u64().unwrap_or(u64::MAX),r["donor"]["program"].to_string().len(),sha(&r["donor"]["program"].to_string()));
   let proposal=json!({"donor":s["donor"],"planAt":at,"indices":indices,"fitSteps":s["fitSteps"],"fitNativeWork":s["fitNativeWork"],"witnesses":s["witnesses"]});
   if s["best"].is_null()||score(&proposal)<score(&s["best"]){s["best"]=proposal;}advance(&mut s,&plans,at,indices);
  }
 }
 Ok(json!({"state":"suspended","checkpoint":s,"reason":{"kind":"work-grant"},"receipt":report(&s,plans.len())}))
}
