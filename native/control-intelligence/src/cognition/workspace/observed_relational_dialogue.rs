//! General relational reasoning over actual admitted JSON tool observations.
//! Discover rows and scalar fields from original payloads, infer filters,
//! groups and numeric roles from the owner's question. All computed values
//! are anchored to exact observed field/count facts, not service-specific
//! response templates or a second external invocation.
use super::*;
#[path="observed_procedure_transfer.rs"] mod observed_procedure_transfer;
use super::super::relational_observation::{Source,EvidenceFact,ratio_query,collection_query,relational_operation_requested};
fn facts_for<'a>(s:&'a Interaction,root:&str,id:&str)->Vec<&'a Fact>{s.knowledge.bases.iter().filter(|f|f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.valid.contains(s.time)&&f.sources.iter().any(|v|v==root)&&f.atom.arguments.first().and_then(Value::as_str)==Some(id)&&f.atom.predicate.starts_with("tool_observed_")).collect()}
fn admitted(s:&Interaction,root:&str,r:&Value)->Option<Source>{
 let id=r["requestId"].as_str()?;let raw=r["payloadJson"].as_str()?;let sha=r["payloadSha256"].as_str()?;
 if r["schema"]!="asterion.control.integration-observation/1"||r["observedOnly"]!=true||r["externalEffectsAuthorized"]!=false||r["generalTruthEstablished"]!=false||asterion_store::persistence::hash(raw.as_bytes())!=sha||facts_for(s,root,id).is_empty(){return None;}
 let payload:Value=serde_json::from_str(raw).ok()?;if r["payload"]!=payload{return None;}
 Some(Source{root:root.into(),id:id.into(),sha:sha.into(),capability:r["capability"].as_str()?.into(),payload})
}
fn sources(s:&Interaction)->Vec<Source>{
 if s.discourse["lastEvidenceObservationKind"]=="skill"{
  let saved=&s.discourse["lastIntegrationSkillRun"];let roots=saved["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>();let mut result=Vec::new();
  for v in saved["run"]["observations"].as_array().into_iter().flatten(){let r=&v["observation"];let admitted=roots.iter().filter_map(|root|admitted(s,root,r)).collect::<Vec<_>>();if admitted.len()==1{result.extend(admitted);}}
  return result
 }
 let v=&s.discourse["lastIntegrationObservation"];v["sourceRoot"].as_str().and_then(|root|admitted(s,root,&v["receipt"])).into_iter().collect()
}
/// Reuse the exact existing observed receipt and fact admission for a
/// cross-capability project source method; no second provider invocation.
pub(super) fn actual_inputs(s:&Interaction,contextual:bool)->Vec<(Source,Vec<EvidenceFact>)>{
 let mut actual=sources(s);
 let p=&s.discourse["projectSourceAcquisition"];let b=&p["body"];
 if b.is_object()&&p["digest"].as_str()==Some(asterion_store::persistence::hash(b.to_string().as_bytes()).as_str()){
  let current=s.text.trim().trim_end_matches(['.','!','?']).to_ascii_lowercase();
  let same_objective=b["originalObjective"].as_str().is_some_and(|o|o.trim().eq_ignore_ascii_case(s.text.trim()));
  if contextual||same_objective||matches!(current.as_str(),"continue"|"continue with the evidence"|"answer now"|"continue the original objective"|"answer the original question"|"use the new evidence"){
   for row in s.discourse["projectSourceAcquisitionObservations"].as_array().into_iter().flatten().take(12){
    if row["originalSource"]!=b["originalSource"]||row["sourceObjective"]!=b["originalObjective"]{continue;}
    if let Some(root)=row["sourceRoot"].as_str(){if let Some(source)=admitted(s,root,&row["receipt"]){
      if !actual.iter().any(|r|r.root==source.root&&r.id==source.id){actual.push(source);}
    }}
   }
  }
 }
 actual.into_iter().map(|source|{
  let facts=facts_for(s,&source.root,&source.id).into_iter().map(|f|EvidenceFact{id:f.id.clone(),predicate:f.atom.predicate.clone(),
    arguments:f.atom.arguments.clone(),sources:f.sources.clone()}).collect::<Vec<_>>();
  (source,facts)
 }).collect()
}
/// Shared actual source inputs for the ordinary objective; the source itself
/// is selected and immutable. No connector authority or original-world truth
/// follows from this exact-byte projection.
pub(super) fn analysis_inputs(s:&Interaction,contextual:bool,memory:u64)->Result<Vec<(Source,Vec<EvidenceFact>)>,String>{
 let mut inputs=actual_inputs(s,contextual);let (rows,_)=s.evidence.structured_relational_workflow_sources(memory)?;
 for row in rows.as_array().into_iter().flatten(){match super::super::relational_observation::exact_json_source(row,memory){
  Ok(Some((source,facts))) if !inputs.iter().any(|(r,_)|r.root==source.root||r.sha==source.sha)=>inputs.push((source,facts)),
  Ok(_)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{},Err(e)=>return Err(e)
 }}Ok(inputs)
}
/// A prior completed source computation is a reusable typed procedure, not
/// an authorization to query a connector again. Recognize it only when the
/// current query independently established its actual operation and role paths.
fn transferred_procedure(s:&Interaction,source:&Source,plan:&Value)->Value{
 let mut current=BTreeMap::new();for key in ["collectionPath","numeratorPath","denominatorPath","groupBy","measure"]{if let Some(p)=plan[key].as_str(){current.insert(key,p);}}
 let filters=plan["filters"].as_array().into_iter().flatten().map(|r|json!({"field":r["field"],"operator":r["operator"],"freshCriterionRequired":true})).collect::<Vec<_>>();let mut matching=Vec::new();
 for task in s.discourse["sourceSemanticTaskContinuity"].as_array().into_iter().flatten(){let mut unsigned=task.clone();if let Some(o)=unsigned.as_object_mut(){o.remove("digest");}
  if task["schema"]!="asterion.control.source-semantic-task-continuity/1"||task["digest"].as_str()!=digest("control.source-task-continuity",&unsigned).ok().as_deref()||task["externalEffectsAuthorized"]!=false{continue;}
  let p=&task["actualObservedReusableProcedure"];let b=&p["body"];if b["schema"]!="asterion.control.actual-original-connector-procedure-experience/1"||p["digest"].as_str()!=Some(asterion_store::persistence::hash(b.to_string().as_bytes()).as_str())||b["actualPureObservedComputationCompleted"]!=true||b["observedProcedureOperation"]!=plan["operation"]||b["connectorInvocationAuthorityRetained"]!=false||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||b["sourceReceiptSha256"]==source.sha||b["sourceDependencies"].as_array().into_iter().flatten().any(|r|r.as_str()==Some(source.root.as_str())){continue;}
  let Some(roles)=b["typedRolePaths"].as_array().filter(|v|v.len()==current.len())else{continue;};let mut bindings=Vec::new();let mut valid=true;for role in roles{let(Some(k),Some(old))=(role["roleKind"].as_str(),role["originalTypedRolePath"].as_str())else{valid=false;break;};let Some(fresh)=current.get(k)else{valid=false;break;};
   // A previous path is never substituted for an ambiguous new field. Path
   // depth and semantic role category are transferable; current query proof
   // independently selected the actual fresh field and witnesses.
   if old.matches('/').count()!=fresh.matches('/').count()&&k!="collectionPath"{valid=false;break;}bindings.push(json!({"abstractRoleKind":k,"currentOriginalRolePointer":fresh,"historicalFieldValueReused":false}));}
  if !valid||b["criterionRoles"].as_array().map(Vec::len)!=Some(filters.len()){continue;}
  let ops=|a:&Value|a.as_array().into_iter().flatten().filter_map(|r|r["operator"].as_str()).map(str::to_owned).collect::<Vec<_>>();if ops(&b["criterionRoles"])!=ops(&json!(filters)){continue;}
  matching.push(json!({"originalObservedProcedureDigest":p["digest"],"sourceDependencies":b["sourceDependencies"],"currentSourceRoot":source.root,"currentReceiptSha256":source.sha,"priorSourceKind":b["actualSourceObservationKind"],"currentSourceKind":if source.id.starts_with("original-json:"){"exact-selected-original-json"}else{"actual-admitted-connector-receipt"},"currentActualTypedRoleBindings":bindings,"freshActualObservedComputationCompleted":true,"historicalValuesReused":false,"independentSourceTruthEstablished":false,"newConnectorInvocationAuthorized":false,"externalEffectsAuthorized":false}));
 }
 if matching.len()==1{matching.remove(0)}else{json!({"candidatePriorProcedureMatches":matching.len(),"priorProcedureUniquelyMatched":false,"currentActualComputationUnaffected":true,"externalEffectsAuthorized":false})}
}
pub(super) fn answer(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !s.meaning.is_null(){return Ok(false);}let q=s.text.trim().to_owned();
 let ordinary=relational_operation_requested(&q);let retained=observed_procedure_transfer::available(s);
 if !ordinary&&!retained{return Ok(false);}
 if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: observed relational reasoning".into());}
 let inputs=analysis_inputs(s,false,grant["memoryBytes"].as_u64().unwrap_or(64<<20))?;
 let mut candidates=Vec::new();for (source,facts) in inputs.iter().filter(|_|ordinary){let result=match ratio_query(&q,source,facts).and_then(|r|if r.is_some(){Ok(r)}else{collection_query(&q,source,facts)}){Ok(r)=>r,Err(e)if e.starts_with("E_INPUT")=>continue,Err(e)=>return Err(e)};if let Some((plan,answer,witnesses))=result{
  if (witnesses.len()as u64).saturating_mul(512)>grant["memoryBytes"].as_u64().unwrap_or(64<<20){continue;}candidates.push((source.clone(),plan,answer,witnesses));}}
 let (source,plan,answer,witnesses,transferred)=if candidates.len()==1{let (source,plan,answer,witnesses)=candidates.remove(0);let proof=transferred_procedure(s,&source,&plan);(source,plan,answer,witnesses,proof)}
 else if candidates.is_empty()&&retained{let Some(result)=observed_procedure_transfer::execute(s,&inputs,grant,cancel)?else{return Ok(false);};result}
 else{return Ok(false);};
 s.meaning=json!({"act":"observed-relational-query","composition":"actual-original-observation-relational-reasoning/1","utteranceSource":s.source,"operandSources":[source.root]});
 s.answers=json!({"status":"observed-relational-query-result","schema":"asterion.control.observed-relational-query/1","sourceRoot":source.root,"requestId":source.id,"originalReceiptSha256":source.sha,"capability":source.capability,"actualSourceObservationKind":if source.id.starts_with("original-json:"){"exact-selected-original-json"}else{"actual-admitted-connector-receipt"},"derivedQuery":plan,"currentActualPriorProcedureTransfer":transferred,"observationWitnesses":witnesses,"sourceTruthIndependentlyEstablished":false,"additionalToolInvocation":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":answer}));s.phase="done".into();s.blocker=Value::Null;experience(s,"integration.observed-relational-reasoning",1,Some(true),Value::Null);Ok(true)
}


