//! General relational reasoning over actual admitted JSON tool observations.
//! Discover rows and scalar fields from original payloads, infer filters,
//! groups and numeric roles from the owner's question. All computed values
//! are anchored to exact observed field/count facts, not service-specific
//! response templates or a second external invocation.
use super::*;
use super::super::relational_observation::{Source,EvidenceFact,ratio_query,collection_query};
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
pub(super) fn answer(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !s.meaning.is_null(){return Ok(false);}let q=s.text.trim();
 if !["how many","number of","count ","average","mean ","sum ","highest","lowest","largest","smallest","maximum","minimum","percentage","ratio"].iter().any(|x|q.to_lowercase().contains(x)){return Ok(false);}
 if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: observed relational reasoning".into());}
 let mut candidates=Vec::new();for source in sources(s){let facts=facts_for(s,&source.root,&source.id).into_iter().map(|f|EvidenceFact{id:f.id.clone(),predicate:f.atom.predicate.clone(),arguments:f.atom.arguments.clone(),sources:f.sources.clone()}).collect::<Vec<_>>();let result=ratio_query(q,&source,&facts)?.or(collection_query(q,&source,&facts)?);if let Some((plan,answer,witnesses))=result{
  if (witnesses.len()as u64).saturating_mul(512)>grant["memoryBytes"].as_u64().unwrap_or(64<<20){continue;}candidates.push((source,plan,answer,witnesses));}}
 if candidates.len()!=1{return Ok(false);}let (source,plan,answer,witnesses)=candidates.remove(0);
 s.meaning=json!({"act":"observed-relational-query","composition":"actual-tool-observation-relational-reasoning/1","utteranceSource":s.source,"operandSources":[source.root]});
 s.answers=json!({"status":"observed-relational-query-result","schema":"asterion.control.observed-relational-query/1","sourceRoot":source.root,"requestId":source.id,"originalReceiptSha256":source.sha,"capability":source.capability,"derivedQuery":plan,"observationWitnesses":witnesses,"sourceTruthIndependentlyEstablished":false,"additionalToolInvocation":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":answer}));s.phase="done".into();s.blocker=Value::Null;experience(s,"integration.observed-relational-reasoning",1,Some(true),Value::Null);Ok(true)
}


