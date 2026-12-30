//! Invent a missing executable intermediate representation by wiring actual
//! independent source-trained native procedures into a new dataflow.
//! The producer can return any supported typed role; only the consumer is
//! constrained to the original requested outcome. All bindings and
//! interventions use construction inputs exclusively. The frozen whole
//! procedure subsequently enters the existing independent assessment.
use super::{direct_search as graph,input_identity,engineering,grammar_type,esc,sha,st,R};
use crate::cognition::continuation;
use serde_json::{json,Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool,Ordering};

const SCHEMA:&str="asterion.control.cross-capsule-source-computation-frontier/1";
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native cross-capsule computation".into())}else{Ok(())}}
fn pins(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn hash(v:&Value)->String{sha(&v.to_string())}
fn seal(v:Value)->Value{json!({"body":v,"digest":hash(&v)})}
fn intermediate_role(mapping:&Value)->String{let mut name="__native_computed_intermediate_role".to_owned();while mapping["inputRoles"].as_array().into_iter().flatten().any(|r|r["role"]==name){name.push('_');}name}
fn producer_mapping(mapping:&Value,target:&Value)->R<Value>{let mut m=mapping.clone();m["outputShape"]=target["outputShape"].clone();m["outputType"]=json!(grammar_type(&target["outputShape"]).ok_or("E_TYPE: original intermediate output unavailable")?);Ok(m)}
fn consumer_mapping(mapping:&Value,target:&Value,role:&str)->R<Value>{let mut m=mapping.clone();let kind=grammar_type(&target["outputShape"]).ok_or("E_TYPE: original intermediate representation unavailable")?;m["inputRoles"].as_array_mut().ok_or("E_SCOPE: original typed goal input roles")?.push(json!({"role":role,"type":kind,"shape":target["outputShape"],"actualComputedIntermediateNotOriginalSourceField":true}));Ok(m)}
fn uses_intermediate(assignment:&Value,role:&str)->bool{let path=format!("/{}",esc(role));assignment["bindings"].as_object().into_iter().flatten().any(|(_,v)|v.as_str().is_some_and(|s|s==path||s.strip_prefix(&path).is_some_and(|p|p.starts_with('/'))))}
fn augmented(input:&Value,role:&str,value:&Value)->R<Value>{let mut o=input.as_object().cloned().ok_or("E_SCOPE: original source input record")?;if o.contains_key(role){return Err("E_INTEGRITY: invented intermediate role collides with original input".into());}o.insert(role.to_owned(),value.clone());Ok(Value::Object(o))}
pub(super) fn scope(q:&Value,mapping:&Value,corpus:&Value,fit:&Value)->String{hash(&json!([mapping,hash(&json!(corpus.as_array().into_iter().flatten().filter(|r|r["sourceRoot"].as_str().is_some_and(|s|s.starts_with("acquired-skill:"))).map(hash).collect::<Vec<_>>())),hash(fit),q["skills"].as_object().into_iter().flatten().map(|(k,v)|json!([k,v["digest"]])).collect::<Vec<_>>(),q["evaluationSourceIds"]]))}
pub(in super::super) fn available(q:&Value)->bool{q["skills"].as_object().is_some_and(|m|m.iter().filter(|(k,v)|(k.starts_with("project:")||k.starts_with("transient-study:"))&&v["digest"].is_string()).map(|(_,v)|v["digest"].to_string()).collect::<BTreeSet<_>>().len()>=2)}
fn compatible_sources(p:&Value,c:&Value)->bool{
 if p["capsuleDigest"]==c["capsuleDigest"]{return false;}
 let a=pins(&p["sourceContentLineage"]);let b=pins(&c["sourceContentLineage"]);
 let ar=pins(&p["sourceLineage"]);let br=pins(&c["sourceLineage"]);
 !a.is_empty()&&!b.is_empty()&&!ar.is_empty()&&!br.is_empty()&&a.is_disjoint(&b)&&ar.is_disjoint(&br)
}
fn report(v:&Value,plans:usize)->Value{json!({"actualOriginalProducerPlanCount":plans,"actualOriginalProducerPlanAt":v["producerAt"],"actualFreshProducerExecutions":v["producerExecutions"],"actualDifferentCapsuleConsumerAttempts":v["consumerAttempts"],"actualComputationContradictions":v["contradictions"],"actualNoInactiveOrExternalMechanismUsed":true,"actualIndependentOutcomeLabelsRead":false,"actualCurrentObjectiveCompletionEstablished":false,"externalEffectsAuthorized":false})}
fn suspend(v:&Value,plans:usize,reason:Value)->Value{json!({"state":"suspended","checkpoint":v,"reason":reason,"receipt":report(v,plans)})}
fn advance_consumer(v:&mut Value){v["consumerTargetAt"]=json!(v["consumerTargetAt"].as_u64().unwrap_or(0)+1);v["consumer"]=Value::Null;v["caseAt"]=json!(0);v["fitReceipts"]=json!([]);v["counterfactualAt"]=json!(0);v["counterfactualReceipts"]=json!([]);v["vm"]=Value::Null;}
fn advance_producer(v:&mut Value){v["producerTargetAt"]=json!(v["producerTargetAt"].as_u64().unwrap_or(0)+1);v["producer"]=Value::Null;v["producerReceipts"]=json!([]);v["consumerAt"]=json!(0);v["consumerBindingCursor"]=graph::empty_assignment();v["consumerAssignment"]=Value::Null;v["consumerTargetAt"]=json!(0);v["consumer"]=Value::Null;v["caseAt"]=json!(0);v["fitReceipts"]=json!([]);v["counterfactualAt"]=json!(0);v["counterfactualReceipts"]=json!([]);v["vm"]=Value::Null;}
// Exact native continuation, with no internal substitute evaluator and no
// unmetered re-execution of a partially completed source computation.
pub(super) fn run(vm:&mut Value,program:&Value,input:&Value,fuel:&mut u64,memory:u64,c:&AtomicBool)->R<Value>{
 if *fuel==0{return Ok(json!({"state":"frontier","blocker":{"kind":"work-grant"}}));}
 if vm.is_null(){*vm=continuation::start(program,input)?;}else if vm["state"]["program"]!=*program||vm["state"]["input"]!=*input{return Err("E_INTEGRITY: frozen cross-capsule execution input or program changed".into());}
 let vm_bytes=engineering::resident_bytes(vm)?.saturating_mul(2);
 if vm_bytes>=memory{return Ok(json!({"state":"frontier","blocker":{"kind":"memory","minimumMemoryBytes":vm_bytes.saturating_add(1)}}));}
 let actual=continuation::resume(vm,&json!({"steps":*fuel,"memoryBytes":memory-vm_bytes}),c)?;
 let used=actual["receipt"]["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: exact cross-capsule computation work receipt")?;if used>*fuel{return Err("E_RESOURCE: native intermediate computation work grant".into());}*fuel=fuel.saturating_sub(used.max(1));
 if actual["state"]=="suspended"{*vm=actual["checkpoint"].clone();return Ok(json!({"state":"frontier","blocker":actual["blocker"]}));}
 *vm=Value::Null;Ok(actual)
}
pub(super) fn original_case(r:&Value)->Value{json!({"id":r["id"],"sourceRoot":r["sourceRoot"],"partition":r["partition"],"input":r["input"]})}
fn wire(producer:&Value,consumer:&Value,role:&str)->R<Value>{
 let identity=hash(&json!([producer["program"],consumer["program"],role]));let(mut functions,p)=engineering::link_pure_mechanism(&producer["program"],&format!("cross-capsule-producer:{identity}"))?;
 let(extra,c)=engineering::link_pure_mechanism(&consumer["program"],&format!("cross-capsule-consumer:{identity}"))?;
 for(k,v)in extra{if functions.insert(k,v).is_some(){return Err("E_INTEGRITY: cross-capsule callable collision".into());}}
 let original=json!({"op":"input","path":""});let value=json!({"op":"var","name":"original_native_computed_intermediate"});
 let body=json!({"op":"let","bindings":[{"name":"original_native_computed_intermediate","value":{"op":"call","name":p,"args":[original]}}],"body":{"op":"call","name":c,"args":[{"op":"merge","replace":false,"args":[original,{"op":"record","fields":{(role):value}}]}]}});
 let program=engineering::program(body,&functions);engineering::validate_owned_execution(&program)?;Ok(program)
}
fn make_candidate(v:&Value,rows:&[Value],role:&str,target:&Value)->R<(Value,Value)>{
 let producer=&v["producer"];let consumer=&v["consumer"];let program=wire(producer,consumer,role)?;
 let mut roots=pins(&producer["sourceLineage"]);roots.extend(pins(&consumer["sourceLineage"]));let mut content=pins(&producer["sourceContentLineage"]);content.extend(pins(&consumer["sourceContentLineage"]));
 let mut support=producer["retainedSourceEvidence"].as_array().cloned().unwrap_or_default();support.extend(consumer["retainedSourceEvidence"].as_array().into_iter().flatten().cloned());let mut seen=BTreeSet::new();support.retain(|v|seen.insert(v.to_string()));
 let id=hash(&program);let source_root=format!("qualified-cross-capsule-computation:{id}");
 let producer_receipts=v["producerReceipts"].as_array().unwrap().iter().map(|r|json!({"originalCaseId":r["originalCaseId"],"actualIntermediateValueDigest":hash(&r["value"]),"actualNativeExecutionReceiptDigest":r["actualNativeExecutionReceiptDigest"]})).collect::<Vec<_>>();
 let proof=seal(json!({"schema":"asterion.control.cross-capsule-computed-intermediate/1","actualOriginalFitDigest":v["originalFitDigest"],"actualFrozenWholeProgramContentSha256":id,"actualOriginalProducer":producer,"actualOriginalConsumer":consumer,"actualInventedIntermediateRole":role,"actualIntermediateType":target["outputShape"],"actualFitIntermediateObservations":producer_receipts,"actualFitConsumerObservations":v["fitReceipts"],"actualCounterfactualFitInterventions":v["counterfactualReceipts"],"actualOriginalIndependentDonorLineagesDisjoint":true,"actualComputedIntermediateInputNotOriginalOutcomeOrAuthority":true,"actualIndependentOutcomeLabelsRead":false,"actualCompleteIndependentCompetenceEstablished":false,"externalEffectsAuthorized":false}));
 let donor=json!({"sourceRoot":source_root,"sourceLineage":roots,"sourceContentLineage":content,"retainedSourceEvidence":support,"program":program,"inputTypes":producer["inputTypes"],"actualFrozenCrossCapsuleComputation":proof});
 roots.extend(rows.iter().filter_map(|r|r["sourceRoot"].as_str()).map(str::to_owned));
 // The constituent executions are actual fit observations, but the
 // compiled wrapper receives its own complete original whole-fit replay.
 let candidate=json!({"program":program,"programDigest":engineering::digest("control.engineering.source",&program)?,"trainingRoots":roots,"fit":{"allObservedCasesMatched":false,"actualOriginalComponentFitObservationsMatched":true,"actualWholeCompiledProgramReplayStillRequired":true},"actualFrozenCrossCapsuleComputation":proof,"independentOutcomeLabelsConsulted":false});
 Ok((candidate,donor))
}

pub(in super::super) fn resume(q:&Value,mapping:&Value,corpus:&Value,fit:&Value,checkpoint:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 stop(c)?;let rows=fit.as_array().filter(|a|a.len()>=2).ok_or("E_SCOPE: original construction observations for new intermediate")?;
 if rows.iter().any(|r|r["partition"]!="fit"||!r["input"].is_object())||rows.iter().filter_map(|r|r["id"].as_str()).collect::<BTreeSet<_>>().len()!=rows.len(){return Err("E_SCOPE: fit-only exact original cross-capsule observations required".into());}
 if !available(q){return Ok(json!({"state":"exhausted","receipt":{"actualCompatibleSourceCapabilitiesAbsent":true,"actualIndependentOutcomeLabelsRead":false}}));}
 let role=intermediate_role(mapping);let original_scope=scope(q,mapping,corpus,fit);
 let plans=match graph::prepare(q,mapping,corpus,true,true,true,true,true,c){Ok(p)=>p,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(json!({"state":"suspended","checkpoint":checkpoint,"reason":{"kind":"resource","actualSourceRepresentationPlanBlocker":e},"receipt":{"actualProducerPlansDeferred":true,"actualIndependentOutcomeLabelsRead":false}})),Err(e)=>return Err(e)};
 let inventory=hash(&json!(plans));let original_fit=hash(fit);
 let mut v=if checkpoint.is_null(){json!({"schema":SCHEMA,"scope":original_scope,"originalFitDigest":original_fit,"producerInventoryDigest":inventory,"producerAt":0,"producerBindingCursor":graph::empty_assignment(),"producerAssignment":null,"producerTargetAt":0,"producer":null,"producerReceipts":[],"consumerAt":0,"consumerBindingCursor":graph::empty_assignment(),"consumerAssignment":null,"consumerTargetAt":0,"consumer":null,"caseAt":0,"fitReceipts":[],"counterfactualAt":0,"counterfactualReceipts":[],"producerExecutions":0,"consumerAttempts":0,"contradictions":0,"vm":null})}else{checkpoint.clone()};
 if v["schema"]!=SCHEMA||v["scope"]!=original_scope||v["originalFitDigest"]!=original_fit||v["producerInventoryDigest"]!=inventory{return Err("E_REVISION: original cross-capsule computation scope changed".into());}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut fuel=grant["steps"].as_u64().unwrap_or(0);
 let mut consumer_cache:Option<(usize,usize,u64,Vec<Value>)>=None;let producer_extent=engineering::resident_bytes(&json!(plans))?.saturating_mul(2);let mut verified_producer=String::new();let mut verified_consumer=String::new();
 while fuel>0{
  stop(c)?;let producer_at=v["producerAt"].as_u64().unwrap_or(u64::MAX)as usize;
  if producer_at>plans.len(){return Err("E_INTEGRITY: original intermediate producer frontier".into());}
  if producer_at==plans.len(){return Ok(json!({"state":"exhausted","receipt":report(&v,plans.len())}));}
  let plan=&plans[producer_at];let targets=plan["targets"].as_array().ok_or("E_INTEGRITY: producer output inventory")?;
  if v["producerAssignment"].is_null(){
   if let Some(a)=graph::next_assignment(plan,&mut v["producerBindingCursor"],&mut fuel)?{v["producerAssignment"]=a;v["producerTargetAt"]=json!(0);}
   else if v["producerBindingCursor"]["done"]==true{v["producerAt"]=json!(producer_at+1);v["producerBindingCursor"]=graph::empty_assignment();continue;}else{break;}
  }
  let target_at=v["producerTargetAt"].as_u64().unwrap_or(u64::MAX)as usize;if target_at>targets.len(){return Err("E_INTEGRITY: original intermediate target frontier".into());}
  if target_at==targets.len(){v["producerAssignment"]=Value::Null;continue;}
  let target=&targets[target_at];let cm=consumer_mapping(mapping,target,&role)?;
  // Use the ordinary source-qualified structural role inventory with the
  // new typed producer output as an available *computed* port.
  if consumer_cache.as_ref().is_none_or(|(p,t,_,_)|*p!=producer_at||*t!=target_at){
   let mut consumers=match graph::prepare(q,&cm,corpus,true,true,true,true,false,c){Ok(p)=>p,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(suspend(&v,plans.len(),json!({"kind":"resource","actualConsumerRepresentationPlanBlocker":e}))),Err(e)=>return Err(e)};
   consumers.retain(|p|compatible_sources(plan,p));let extent=engineering::resident_bytes(&json!(consumers))?.saturating_mul(2);consumer_cache=Some((producer_at,target_at,extent,consumers));
  }
  let consumers=&consumer_cache.as_ref().unwrap().3;if consumers.is_empty(){advance_producer(&mut v);continue;}
  let producer_key=hash(&json!([plan["capsuleDigest"],target,v["producerAssignment"]]));
  if v["producer"].is_null()||verified_producer!=producer_key{
   let expectation=graph::candidate(q,plan,&v["producerAssignment"],target,&producer_mapping(mapping,target)?);
   if v["producer"].is_null(){
    if fuel==0{break;}fuel-=1;match expectation{Ok(p)=>v["producer"]=p,Err(e)if e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{advance_producer(&mut v);continue;}}
   }else if expectation?!=v["producer"]{return Err("E_INTEGRITY: original producer hypothesis changed".into());}
   verified_producer=producer_key;
  }
  let at=v["producerReceipts"].as_array().ok_or("E_INTEGRITY: intermediate source fit receipt inventory")?.len();
  if at>rows.len(){return Err("E_INTEGRITY: original intermediate source observation position".into());}
  for(i,w)in v["producerReceipts"].as_array().unwrap().iter().enumerate(){if w["originalCaseId"]!=rows[i]["id"]||w["originalInputDigest"]!=hash(&rows[i]["input"])||!w["actualNativeExecutionReceiptDigest"].is_string(){return Err("E_INTEGRITY: exact producer fit observation changed".into());}}
  let held=producer_extent.saturating_add(consumer_cache.as_ref().unwrap().2).saturating_add(engineering::resident_bytes(&v)?.saturating_mul(2));
  if held>=memory{return Ok(suspend(&v,plans.len(),json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)})));}
  if at<rows.len(){
   let p=v["producer"]["program"].clone();let actual=run(&mut v["vm"],&p,&rows[at]["input"],&mut fuel,memory-held,c)?;
   if actual["state"]=="frontier"{return Ok(suspend(&v,plans.len(),actual["blocker"].clone()));}
   v["producerExecutions"]=json!(v["producerExecutions"].as_u64().unwrap_or(0)+1);
   if actual["state"]!="completed"{advance_producer(&mut v);continue;}
   v["producerReceipts"].as_array_mut().unwrap().push(json!({"originalCaseId":rows[at]["id"],"originalInputDigest":hash(&rows[at]["input"]),"value":actual["result"],"actualNativeExecutionReceiptDigest":hash(&actual["receipt"])}));continue;
  }
  if v["producerReceipts"].as_array().unwrap().iter().map(|r|hash(&r["value"])).collect::<BTreeSet<_>>().len()<2{advance_producer(&mut v);continue;}
  let consumer_at=v["consumerAt"].as_u64().unwrap_or(u64::MAX)as usize;if consumer_at>consumers.len(){return Err("E_INTEGRITY: original consumer frontier position".into());}
  if consumer_at==consumers.len(){advance_producer(&mut v);continue;}
  let cp=&consumers[consumer_at];let ct=cp["targets"].as_array().ok_or("E_INTEGRITY: original consumer target inventory")?;
  if v["consumerAssignment"].is_null(){
   if let Some(a)=graph::next_assignment(cp,&mut v["consumerBindingCursor"],&mut fuel)?{if !uses_intermediate(&a,&role){continue;}v["consumerAssignment"]=a;v["consumerTargetAt"]=json!(0);}
   else if v["consumerBindingCursor"]["done"]==true{v["consumerAt"]=json!(consumer_at+1);v["consumerBindingCursor"]=graph::empty_assignment();continue;}else{break;}
  }
  let ti=v["consumerTargetAt"].as_u64().unwrap_or(u64::MAX)as usize;if ti>ct.len(){return Err("E_INTEGRITY: original consumer output position".into());}
  if ti==ct.len(){v["consumerAssignment"]=Value::Null;continue;}
  if !uses_intermediate(&v["consumerAssignment"],&role){return Err("E_INTEGRITY: selected consumer omitted computed intermediate".into());}
  let consumer_key=hash(&json!([verified_producer,cp["capsuleDigest"],ct[ti],v["consumerAssignment"]]));
  if v["consumer"].is_null()||verified_consumer!=consumer_key{
   let expectation=graph::candidate(q,cp,&v["consumerAssignment"],&ct[ti],&cm);
   if v["consumer"].is_null(){
    if fuel==0{break;}fuel-=1;match expectation{Ok(a)=>{v["consumer"]=a;v["consumerAttempts"]=json!(v["consumerAttempts"].as_u64().unwrap_or(0)+1);},Err(e)if e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{advance_consumer(&mut v);continue;}}
   }else if expectation?!=v["consumer"]{return Err("E_INTEGRITY: original consumer hypothesis changed".into());}
   verified_consumer=consumer_key;
  }
  let held=producer_extent.saturating_add(consumer_cache.as_ref().unwrap().2).saturating_add(engineering::resident_bytes(&v)?.saturating_mul(2));
  if held>=memory{return Ok(suspend(&v,plans.len(),json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)})));}
  let at=v["caseAt"].as_u64().unwrap_or(u64::MAX)as usize;if at>rows.len()||v["fitReceipts"].as_array().is_none_or(|a|a.len()!=at){return Err("E_INTEGRITY: original consumer fit position".into());}
  for(i,w)in v["fitReceipts"].as_array().unwrap().iter().enumerate(){if w["originalCaseId"]!=rows[i]["id"]||w["actualOriginalConsumerInputDigest"]!=hash(&augmented(&rows[i]["input"],&role,&v["producerReceipts"][i]["value"])?)||w["actualOriginalOutputDigest"]!=hash(&rows[i]["output"])||!w["actualNativeReceiptDigest"].is_string(){return Err("E_INTEGRITY: original consumer fit evidence changed".into());}}
  let p=v["consumer"]["program"].clone();
  if at<rows.len(){
   let input=augmented(&rows[at]["input"],&role,&v["producerReceipts"][at]["value"])?;
   let actual=run(&mut v["vm"],&p,&input,&mut fuel,memory-held,c)?;
   if actual["state"]=="frontier"{return Ok(suspend(&v,plans.len(),actual["blocker"].clone()));}
   if actual["state"]!="completed"||actual["result"]!=rows[at]["output"]{v["contradictions"]=json!(v["contradictions"].as_u64().unwrap_or(0)+1);advance_consumer(&mut v);continue;}
   v["fitReceipts"].as_array_mut().unwrap().push(json!({"originalCaseId":rows[at]["id"],"actualOriginalConsumerInputDigest":hash(&input),"actualOriginalOutputDigest":hash(&actual["result"]),"actualNativeReceiptDigest":hash(&actual["receipt"])}));v["caseAt"]=json!(at+1);continue;
  }
  // An actual successful intervention on the computed value establishes
  // fit-time dependence, not merely a syntactic path or shape overlap.
  let ix=v["counterfactualAt"].as_u64().unwrap_or(u64::MAX)as usize;if ix>rows.len(){return Err("E_INTEGRITY: original intermediate intervention position".into());}
  if ix<rows.len(){
   let current=&v["producerReceipts"][ix]["value"];let Some(other)=v["producerReceipts"].as_array().unwrap().iter().position(|r|r["value"]!=*current)else{advance_consumer(&mut v);continue;};
   let input=augmented(&rows[ix]["input"],&role,&v["producerReceipts"][other]["value"])?;
   let actual=run(&mut v["vm"],&p,&input,&mut fuel,memory-held,c)?;
   if actual["state"]=="frontier"{return Ok(suspend(&v,plans.len(),actual["blocker"].clone()));}
   if actual["state"]=="completed"&&actual["result"]!=rows[ix]["output"]{let witness=json!({"originalCaseId":rows[ix]["id"],"originalContrastingFitCaseId":rows[other]["id"],"originalIntermediateDigest":hash(&v["producerReceipts"][ix]["value"]),"contrastingIntermediateDigest":hash(&v["producerReceipts"][other]["value"]),"actualCounterfactualOutputDigest":hash(&actual["result"]),"actualOriginalMatchedOutputDigest":hash(&rows[ix]["output"]),"actualNativeReceiptDigest":hash(&actual["receipt"])});v["counterfactualReceipts"].as_array_mut().unwrap().push(witness);}
   v["counterfactualAt"]=json!(ix+1);
   if v["counterfactualReceipts"].as_array().unwrap().len()<2{continue;}
  }
  if v["counterfactualReceipts"].as_array().unwrap().len()<2{advance_consumer(&mut v);continue;}
  let mut seen=BTreeSet::new();for w in v["counterfactualReceipts"].as_array().unwrap(){
   let a=rows.iter().position(|r|r["id"]==w["originalCaseId"]).ok_or("E_INTEGRITY: original intervention case unavailable")?;
   let b=rows.iter().position(|r|r["id"]==w["originalContrastingFitCaseId"]).ok_or("E_INTEGRITY: original intervention alternate unavailable")?;
   if !seen.insert(a)||a==b||w["originalIntermediateDigest"]!=hash(&v["producerReceipts"][a]["value"])||w["contrastingIntermediateDigest"]!=hash(&v["producerReceipts"][b]["value"])||w["originalIntermediateDigest"]==w["contrastingIntermediateDigest"]||w["actualOriginalMatchedOutputDigest"]!=hash(&rows[a]["output"])||w["actualCounterfactualOutputDigest"]==w["actualOriginalMatchedOutputDigest"]||!w["actualNativeReceiptDigest"].is_string(){return Err("E_INTEGRITY: original computed-intermediate intervention proof changed".into());}
  }
  match make_candidate(&v,rows,&role,target){
   Ok((candidate,donor))=>return Ok(json!({"state":"candidate","candidate":candidate,"actualCrossCapsuleDonor":donor,"receipt":report(&v,plans.len())})),
   Err(e)if e.starts_with("E_RESOURCE")=>return Ok(suspend(&v,plans.len(),json!({"kind":"resource","actualCrossCapsuleLinkBlocker":e}))),
   Err(e)if e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")||e.starts_with("E_CANCELLED")=>return Err(e),
   Err(_)=>{advance_consumer(&mut v);continue;}
  }
 }
 Ok(suspend(&v,plans.len(),json!({"kind":"work-grant","actualCrossCapsuleSourceComputationFrontierPending":true})))
}

/// Reopen the frozen whole program before inspecting independent input
/// identities. Neither the producer execution nor consumer binding proof is
/// allowed to read any target label from the held rows; a conflict cannot
/// select another candidate from that partition.
pub(in super::super) fn protect(q:&Value,candidate:&Value,fit:&Value,held:&Value,checkpoint:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 stop(c)?;let proof=&candidate["actualFrozenCrossCapsuleComputation"];let b=&proof["body"];let role=st(b,"actualInventedIntermediateRole")?;
 let producer=&b["actualOriginalProducer"];let consumer=&b["actualOriginalConsumer"];
 if proof["digest"]!=hash(b)||b["schema"]!="asterion.control.cross-capsule-computed-intermediate/1"||b["actualIndependentOutcomeLabelsRead"]!=false||b["externalEffectsAuthorized"]!=false||b["actualOriginalIndependentDonorLineagesDisjoint"]!=true||b["actualCompleteIndependentCompetenceEstablished"]!=false||b["actualFrozenWholeProgramContentSha256"]!=hash(&candidate["program"])||wire(producer,consumer,role)?!=candidate["program"]||candidate["programDigest"]!=engineering::digest("control.engineering.source",&candidate["program"])?{return Err("E_INTEGRITY: frozen original composed source computation changed".into());}
 let construction=fit.as_array().ok_or("E_SCOPE: original fit input rows")?.iter().map(original_case).collect::<Vec<_>>();let independent=held.as_array().ok_or("E_SCOPE: original independent input rows")?.iter().map(original_case).collect::<Vec<_>>();
 if construction.iter().any(|r|r["partition"]!="fit")||independent.iter().any(|r|r["partition"]!="evaluation"){return Err("E_SCOPE: original protected cross-capsule partitions changed".into());}
 let scope=hash(&json!([proof["digest"],construction,independent]));let mut cursor=if checkpoint.is_null(){json!({"scope":scope,"producerInputIdentity":null,"at":0,"augmentedInputs":[],"producerReceipts":[],"vm":null})}else{checkpoint.clone()};
 if cursor["scope"]!=scope{return Err("E_REVISION: frozen cross-capsule protected input partition changed".into());}
 if cursor["producerInputIdentity"].is_null(){
  let p=input_identity::verify(q,producer,&construction,&independent,c)?;
  if p["body"]["actualIndependentMappedInputsSourceNovelWithinRetainedWitnesses"]!=true{return Ok(json!({"state":"independent-input-unresolved","actualProducerInputIdentity":p,"actualNoAlternativeCandidateSelectedUsingHeldInputs":true,"externalEffectsAuthorized":false}));}
  cursor["producerInputIdentity"]=p;
 }else if cursor["producerInputIdentity"]["digest"]!=hash(&cursor["producerInputIdentity"]["body"])||cursor["producerInputIdentity"]["body"]["actualIndependentMappedInputsSourceNovelWithinRetainedWitnesses"]!=true||cursor["producerInputIdentity"]["body"]["exactFrozenAdapterProgramContentSha256"]!=hash(&producer["program"])||cursor["producerInputIdentity"]["body"]["independentOutcomeLabelsRead"]!=false{return Err("E_INTEGRITY: frozen producer input identity receipt changed".into());}
 let rows=construction.iter().chain(independent.iter()).collect::<Vec<_>>();let mut fuel=grant["steps"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let initial=cursor["at"].as_u64().unwrap_or(u64::MAX)as usize;
 if initial>rows.len()||cursor["augmentedInputs"].as_array().is_none_or(|a|a.len()!=initial)||cursor["producerReceipts"].as_array().is_none_or(|a|a.len()!=initial){return Err("E_INTEGRITY: protected original producer projection position changed".into());}
 for i in 0..initial{
  let augmented=&cursor["augmentedInputs"][i];let w=&cursor["producerReceipts"][i];
  if w["originalCaseId"]!=rows[i]["id"]||w["actualOriginalInputDigest"]!=hash(&rows[i]["input"])||w["actualAugmentedInputDigest"]!=hash(&augmented["input"])||!w["actualNativeReceiptDigest"].is_string()||augmented["id"]!=rows[i]["id"]||augmented["partition"]!=rows[i]["partition"]||augmented["sourceRoot"]!=rows[i]["sourceRoot"]{return Err("E_INTEGRITY: protected computed intermediate receipt changed".into());}
  let mut original=augmented["input"].as_object().cloned().ok_or("E_INTEGRITY: protected computed original input record")?;let value=original.remove(role).ok_or("E_INTEGRITY: protected computed input role")?;
  if Value::Object(original)!=rows[i]["input"]||w["actualIntermediateDigest"]!=hash(&value){return Err("E_INTEGRITY: protected current original computed input changed".into());}
 }
 while fuel>0{
  stop(c)?;let at=cursor["at"].as_u64().unwrap_or(0)as usize;if at==rows.len(){break;}
  let extent=engineering::resident_bytes(&cursor)?.saturating_mul(2);if extent>=memory{return Ok(json!({"state":"suspended","checkpoint":cursor,"blocker":{"kind":"memory","minimumMemoryBytes":extent.saturating_add(1)}}));}
  let row=rows[at];let actual=run(&mut cursor["vm"],&producer["program"],&row["input"],&mut fuel,memory-extent,c)?;
  if actual["state"]=="frontier"{return Ok(json!({"state":"suspended","checkpoint":cursor,"blocker":actual["blocker"]}));}
  if actual["state"]!="completed"{return Ok(json!({"state":"independent-input-unresolved","actualOriginalCaseId":row["id"],"actualOriginalPartition":row["partition"],"actualNativeProducerReceipt":actual["receipt"],"actualNoAlternativeCandidateSelectedUsingHeldInputs":true,"externalEffectsAuthorized":false}));}
  if row["partition"]=="fit"&&!b["actualFitIntermediateObservations"].as_array().into_iter().flatten().any(|w|w["originalCaseId"]==row["id"]&&w["actualIntermediateValueDigest"]==hash(&actual["result"])){return Err("E_INTEGRITY: producer intermediate changed between original fit and protected source projection".into());}
  let mut projected=(*row).clone();projected["input"]=augmented(&row["input"],role,&actual["result"])?;
  let witness=json!({"originalCaseId":row["id"],"originalPartition":row["partition"],"actualOriginalInputDigest":hash(&row["input"]),"actualIntermediateDigest":hash(&actual["result"]),"actualAugmentedInputDigest":hash(&projected["input"]),"actualNativeReceiptDigest":hash(&actual["receipt"])});
  cursor["augmentedInputs"].as_array_mut().unwrap().push(projected);cursor["producerReceipts"].as_array_mut().unwrap().push(witness);cursor["at"]=json!(at+1);
 }
 if cursor["at"].as_u64()!=Some(rows.len()as u64){return Ok(json!({"state":"suspended","checkpoint":cursor,"blocker":{"kind":"work-grant"}}));}
 let projected=cursor["augmentedInputs"].as_array().unwrap();let consumer_input=input_identity::verify(q,consumer,&projected[..construction.len()],&projected[construction.len()..],c)?;
 if consumer_input["body"]["actualIndependentMappedInputsSourceNovelWithinRetainedWitnesses"]!=true{return Ok(json!({"state":"independent-input-unresolved","actualProducerInputIdentity":cursor["producerInputIdentity"],"actualConsumerComputedInputIdentity":consumer_input,"actualNoAlternativeCandidateSelectedUsingHeldInputs":true,"externalEffectsAuthorized":false}));}
 let receipt=seal(json!({"schema":"asterion.control.protected-cross-capsule-computed-input-identity/1","actualOriginalFrozenComponentProofDigest":proof["digest"],"actualFrozenCompositeProgramContentSha256":hash(&candidate["program"]),"actualProducerInputIdentity":cursor["producerInputIdentity"],"actualConsumerComputedInputIdentity":consumer_input,"actualOriginalProducerProjectionWitnesses":cursor["producerReceipts"],"actualIndependentMappedInputsNovelForBothComponents":true,"actualOriginalHeldOutcomeLabelsRead":false,"actualNoAlternativeCandidateSelectedUsingHeldInputs":true,"historicalValuesRetained":false,"externalEffectsAuthorized":false}));
 Ok(json!({"state":"protected","proof":receipt}))
}

pub(in super::super) fn valid_protected(candidate:&Value,receipt:&Value)->bool{
 let b=&receipt["body"];let source=&candidate["actualFrozenCrossCapsuleComputation"];let original=&source["body"];
 receipt["digest"]==hash(b)&&source["digest"]==hash(original)&&b["schema"]=="asterion.control.protected-cross-capsule-computed-input-identity/1"&&b["actualOriginalFrozenComponentProofDigest"]==source["digest"]&&b["actualFrozenCompositeProgramContentSha256"]==hash(&candidate["program"])&&b["actualIndependentMappedInputsNovelForBothComponents"]==true&&b["actualOriginalHeldOutcomeLabelsRead"]==false&&b["actualNoAlternativeCandidateSelectedUsingHeldInputs"]==true&&b["historicalValuesRetained"]==false&&b["externalEffectsAuthorized"]==false&&[("actualProducerInputIdentity","actualOriginalProducer"),("actualConsumerComputedInputIdentity","actualOriginalConsumer")].iter().all(|(p,s)|{
  let r=&b[*p];let rb=&r["body"];r["digest"]==hash(rb)&&rb["actualIndependentMappedInputsSourceNovelWithinRetainedWitnesses"]==true&&rb["independentOutcomeLabelsRead"]==false&&rb["exactFrozenAdapterProgramContentSha256"]==hash(&original[*s]["program"])
 })
}
