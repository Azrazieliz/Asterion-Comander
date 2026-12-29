//! Use independently learned applicability laws at the actual current
//! native invocation boundary. Choosing one pure algorithm for the same
//! fully bound obligation is different from deciding what the owner meant.
use super::{Capability,Plan,Port,Evidence,hex,sha,parts,esc,accepts};
use crate::cognition::experience_kernel::{self, executable_scope_learning};
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
fn pin(v:&Value)->String{sha(&v.to_string())}
fn pins(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).filter(|p|hex(p)).map(str::to_owned).collect()}
pub(super) struct ScopeCatalog{models:Value,pub digests:BTreeSet<String>,feature_cache:BTreeMap<String,BTreeSet<String>>,feature_bytes:u64}
/// Estimate traversal and cross-row role projection from the actual
/// incoming structure before running it. Resource exhaustion leaves a
/// scope prediction unknown; the ordinary exact planner still proceeds.
fn projection_work(input:&Value)->u64{
 let mut agenda=vec![input];let mut work=0u64;while let Some(v)=agenda.pop(){work=work.saturating_add(1);match v{
  Value::Object(o)=>agenda.extend(o.values()),Value::Array(a)=>{
   agenda.extend(a);if a.len()>1&&a.iter().all(Value::is_object){let width=a.first().and_then(Value::as_object).map_or(0,|o|o.len())as u64;
    work=work.saturating_add((a.len()as u64).saturating_mul(width.saturating_mul(width)));}},
  _=>{}
 }}work
}
impl ScopeCatalog{
 pub(super) fn empty()->Self{Self{models:json!([]),digests:BTreeSet::new(),feature_cache:BTreeMap::new(),feature_bytes:0}}
 pub(super) fn from(q:&Value,observed:&[Evidence])->Self{
  let protected=observed.iter().flat_map(|e|std::iter::once(e.sha.clone()).chain(e.upstream.iter().cloned())).chain(q["sourceObservations"].as_array().into_iter().flatten().flat_map(|r|r["sourceSha256"].as_str().map(str::to_owned).into_iter().chain(pins(&r["originalIndependentWitnessSha256s"])))).collect::<BTreeSet<_>>();
  let empty=Self::empty();
  if q["actualHostNativeCaseCoverageTransportComplete"]==false{return empty;}
  let memory=&q["actualContinualExperienceMemory"];let witnesses=memory["body"]["witnesses"].as_array().into_iter().flatten().chain(q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().into_iter().flatten());
  if !q["actualHostRevalidatedNativeOutcomeStudies"].as_array().is_some_and(|a|!a.is_empty())&&!witnesses.into_iter().any(|w|w["originalEvidenceReceipt"]["actualCompactIndependentExecutableCaseComparisons"].is_array()){return empty;}
  // Reuse a still-exact learned model, not repeated reconstruction.
  // Additional reopened Work studies require the shared case ledger to
  // recompute it so their actual counterevidence cannot be overlooked.
  let cached=&memory["body"]["actualSelectiveMechanismCompetition"];
  let known=memory["body"]["witnesses"].as_array().into_iter().flatten().filter_map(|w|w["experienceId"].as_str()).collect::<BTreeSet<_>>();
  let new_evidence=q["actualHostRevalidatedNativeOutcomeStudies"].as_array().is_some_and(|a|!a.is_empty())||
   q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().into_iter().flatten().any(|w|w["experienceId"].as_str().is_some_and(|id|!known.contains(id)));
  let cached_valid=memory["digest"]==pin(&memory["body"])&&cached["digest"]==pin(&cached["body"])&&cached["body"]["actualCoverageTransportIncomplete"]!=true&&cached["body"]["actualExecutableStructuralScopeModels"].as_array().is_some_and(|a|a.iter().all(|model|model["body"]["actualOriginalWorkWitnessIds"].as_array().into_iter().flatten().all(|id|id.as_str().is_some_and(|id|known.contains(id)))));
  let graph=&q["priorUnifiedExperienceGraph"];let retrieval=&graph["body"]["actualContinualMemoryRetrieval"];
  let graph_valid=graph["digest"]==pin(&graph["body"])&&graph["body"]["externalEffectsAuthorized"]==false&&retrieval["actualStructuralScopeWitnessInventoryDigest"]==experience_kernel::structural_scope_inventory_pin(q)&&retrieval["actualStructuralScopeCoverageIncomplete"]==false;
  let recomputed;let inventory=if graph_valid{&retrieval["actualExecutableStructuralScopeModels"]}else{
   if !cached_valid||new_evidence{recomputed=experience_kernel::structural_scope_prior_ledger(q,&protected);}else{recomputed=Value::Null;}
   let ledger=if recomputed.is_null(){cached}else{&recomputed};
   if ledger["digest"]!=pin(&ledger["body"])||ledger["body"]["actualCoverageTransportIncomplete"]==true{return empty;}
   &ledger["body"]["actualExecutableStructuralScopeModels"]
  };
  let models=inventory.as_array().into_iter().flatten().filter(|m|{
   let b=&m["body"];let fit=pins(&b["actualFitSourceContentPins"]);let held=pins(&b["actualIndependentHeldSourceContentPins"]);
   m["digest"]==pin(b)&&!fit.is_empty()&&!held.is_empty()&&fit.is_disjoint(&held)&&fit.is_disjoint(&protected)&&held.is_disjoint(&protected)
  }).cloned().collect::<Vec<_>>();
  let digests=models.iter().filter_map(|m|m["digest"].as_str()).map(str::to_owned).collect();Self{models:json!(models),digests,feature_cache:BTreeMap::new(),feature_bytes:0}
 }
 /// An ordinary source binding is eligible only when every required
 /// executable input has its actual value, and no upstream computation
 /// still has to produce it. A learned model cannot predict missing input.
 pub(super) fn evaluate(&mut self,q:&Value,cap:&Capability,p:&Plan,ix:usize,port:&Port,work:&mut u64,memory:u64)->Value{
  if self.digests.is_empty(){return Value::Null;}
  let Some(node)=p.nodes.get(&ix)else{return Value::Null;};if p.missing.iter().any(|m|m["node"]==node["id"]){return Value::Null;}let skill=&q["skills"][&cap.id];if skill["digest"]!=cap.digest{return Value::Null;}
  let Some([stage])=skill["body"]["stages"].as_array().map(Vec::as_slice)else{return Value::Null;};
  let Some(stage_id)=stage["id"].as_str()else{return Value::Null;};
  if p.links.iter().any(|l|l["toNode"]==node["id"]){return Value::Null;}
  let Some(actual)=node["inputs"].get(stage_id)else{return Value::Null;};if !accepts(actual,&stage["inputShape"],0){return Value::Null;}
  if !self.models.as_array().into_iter().flatten().any(|m|m["body"]["artifactIdentity"]==cap.digest){return Value::Null;}
  let input_pin=pin(actual);
  if !self.feature_cache.contains_key(&input_pin){
   let estimated=projection_work(actual);if estimated>*work||estimated.saturating_mul(64)>memory.saturating_sub(self.feature_bytes){return Value::Null;}*work-=estimated;
   let features=executable_scope_learning::features(actual);let bytes=(features.len()as u64).saturating_mul(128);
   if bytes>memory.saturating_sub(self.feature_bytes){return Value::Null;}self.feature_bytes+=bytes;self.feature_cache.insert(input_pin.clone(),features);
  }
  let Some(features)=self.feature_cache.get(&input_pin)else{return Value::Null;};let Some(prediction)=executable_scope_learning::strategy_disposition(&self.models,&cap.digest,features)else{return Value::Null;};
  let Some(output_role)=stage_path(&port.path,stage_id)else{return Value::Null;};
  let mut exact=BTreeMap::<String,Value>::new();
  let mut algorithm_equivalence=true;
  for b in p.bindings.iter().filter(|b|b["node"]==node["id"]){
   let Some(role)=b["inputPath"].as_str().and_then(|path|stage_path(path,stage_id))else{return Value::Null;};
   if !b["actualCompleteAcquiredRoleTransferDigest"].is_null(){algorithm_equivalence=false;}
   let source=match b["kind"].as_str(){Some("exact-observed-source-field")=>json!({"origin":b["source"],"corroboratingOwnerRole":b["corroboratingExplicitInput"]}),
    Some("explicit-owner-input")=>json!({"ownerRole":b["inputKey"],"valueDigest":b["valueSha256"]}),_=>return Value::Null};
   if exact.insert(role,source).is_some(){return Value::Null;}
  }
  let original=skill["body"]["originalObjective"].as_str().filter(|s|!s.trim().is_empty());
  let interface_identity=if p.nodes.len()==1&&p.links.is_empty()&&p.missing.is_empty()&&algorithm_equivalence&&!exact.is_empty()&&original.is_some(){
   Some(pin(&json!({"actualOriginalDeclaredObjective":original,"actualCurrentSourceObligationContract":q["nativeObjectiveAnalysis"]["sourceObligationContract"],"actualSameExternalInputShape":stage["inputShape"],"actualSameExternalOutputRole":output_role,"actualSameDeclaredOutputShape":port.shape,"actualSameExactCurrentRoleBindings":exact,"actualOriginalInputDigest":pin(actual)})))
  }else{None};
  let digests=self.models.as_array().into_iter().flatten().filter(|m|m["body"]["artifactIdentity"]==cap.digest).filter_map(|m|m["digest"].as_str()).collect::<BTreeSet<_>>();
  json!({"actualIndependentlyLearnedApplicableOnCurrentBoundSource":prediction,"actualQualifiedScopeModelDigests":digests,"actualCurrentInputDigest":pin(actual),"actualSamePureAlgorithmObjectiveAndBindingIdentity":interface_identity,"actualCurrentOutcomeEstablished":false,"actualCurrentMeaningEstablishedByScopePrior":false,"externalEffectsAuthorized":false})
 }
}
fn stage_path(path:&str,stage:&str)->Option<String>{
 let p=parts(path);if p.first()?.as_str()!=stage||p.len()<2{return None;}Some(p.iter().skip(1).map(|p|format!("/{}",esc(p))).collect())
}
/// This is only strategy selection for a demonstrably identical declared
/// pure algorithmic obligation. Different source bindings, goals, open
/// inputs, unqualified alternate scope, or semantic ambiguity may not be
/// resolved by learned applicability. The whole draft is still reviewed.
pub(super) fn distinct_equivalent_strategy(best:&Value,others:&[&Value])->bool{
 let Some(identity)=best["actualSamePureAlgorithmObjectiveAndBindingIdentity"].as_str().filter(|p|hex(p))else{return false;};
 best["actualIndependentlyLearnedApplicableOnCurrentBoundSource"]==true&&!others.is_empty()&&others.iter().all(|other|other["actualSamePureAlgorithmObjectiveAndBindingIdentity"]==identity&&other["actualIndependentlyLearnedApplicableOnCurrentBoundSource"]==false)
}
