//! Candidate-independent original context-resolution case identities.
//! Original and evolved representations receive the same masked source
//! context and desired outcome. A genuine conflicting context is recorded
//! as computational non-resolution, never as a false world proposition.
//! Missing peer coverage cannot establish comparative dominance.
use serde_json::{json,Value};
use std::collections::BTreeSet;
const CASE:&str="asterion.control.exact-original-context-representation-case/1";
const BEHAVIOR:&str="asterion.control.actual-masked-source-context-resolution/1";
const KIND:&str="native-context-representation-case-comparison";
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn seal(body:Value)->Value{json!({"digest":hash(&body),"body":body})}
fn sealed(v:&Value)->bool{v["digest"]==hash(&v["body"])}
pub(in crate::cognition) fn baseline_artifact(rule:&str)->String{hash(&json!(["original-native-context-equality-resolution",rule]))}
fn unescape(raw:&str)->Option<String>{let mut decoded=String::new();let mut chars=raw.chars();while let Some(v)=chars.next(){if v!='~'{decoded.push(v);continue;}match chars.next(){Some('0')=>decoded.push('~'),Some('1')=>decoded.push('/'),_=>return None,}}Some(decoded)}
fn mask(value:&Value,output:&str)->Option<Value>{
 let (parent,leaf)=output.rsplit_once('/')?;let leaf=unescape(leaf)?;let mut masked=value.clone();
 let node=masked.pointer_mut(parent)?;
 if let Some(record)=node.as_object_mut(){record.remove(&leaf)?;}else if let Some(array)=node.as_array_mut(){let index=leaf.parse::<usize>().ok()?;let selected=array.get_mut(index)?;*selected=Value::Null;}else{return None;}
 Some(masked)
}
/// Neither the selected extra coordinate set nor prediction participates
/// in this identity. The available original source context, exact target
/// row/role and complete separately observed output define the task.
pub(in crate::cognition) fn original_case(source:&Value,rule:&str,row:&Value,ordinal:usize,output_path:&str,expected:&Value)->Option<Value>{
 let root=source["sourceRoot"].as_str().filter(|s|!s.is_empty())?;let pin=source["sourceSha256"].as_str().filter(|s|hex(s))?;
 let scope=source["sourceScopeDigest"].as_str().filter(|s|hex(s))?;let collection=source["originalCollectionPointer"].as_str()?;
 let pins=strings(&source["originalIndependentContentPins"]);
 if !hex(rule)||pins.is_empty()||!pins.contains(pin)||!pins.iter().all(|p|hex(p))||row.pointer(output_path)!=Some(expected){return None;}
 let masked=mask(row,output_path)?;
 Some(seal(json!({"schema":CASE,"originalIndependentSource":{"sourceRoot":root,"sourceSha256":pin,"sourceScopeDigest":scope,"originalIndependentContentPins":pins,"originalCollectionPointer":collection},"actualOriginalContextResolutionContract":rule,"actualOriginalTargetRowOrdinal":ordinal,"actualOriginalRequestedOutputRolePointer":output_path,"actualCompleteOriginalTargetInputDigestWithoutOutcome":hash(&masked),"actualObservedCompleteOutcomeDigest":hash(expected),"actualTargetOutcomeExcludedFromMechanismInputs":true,"historicalValuesRetained":false,"externalEffectsAuthorized":false})))
}
/// Peer groups carry only original row ordinals and value digests. The
/// target itself must be excluded from every group. Distinct supported
/// outcomes prove ambiguity; absent peers prove only missing coverage.
pub(in crate::cognition) fn behavior(case:&Value,artifact:&str,context_digest:&str,groups:Vec<Value>,actual:Option<&Value>)->Option<Value>{
 if !sealed(case)||!hex(artifact)||!hex(context_digest){return None;}
 let b=&case["body"];let ordinal=b["actualOriginalTargetRowOrdinal"].as_u64()?;
 let mut seen=BTreeSet::new();let mut peer_rows=BTreeSet::new();
 for group in &groups{let pin=group["actualPeerObservedOutcomeDigest"].as_str().filter(|p|hex(p))?;if !seen.insert(pin){return None;}let peers=group["actualOriginalPeerRows"].as_array().filter(|a|!a.is_empty())?;for p in peers{let p=p.as_u64()?;if p==ordinal||!peer_rows.insert(p){return None;}}}
 let actual=actual.map(hash);
 let state=if groups.len()==1{if actual.as_deref()!=seen.first().copied(){return None;}"completed-original-context-output"}else if groups.len()>1{if actual.is_some(){return None;}"contradictory-original-context-no-unique-output"}else{if actual.is_some(){return None;}"insufficient-original-context-coverage"};
 let matched=actual.as_ref().is_some_and(|p|b["actualObservedCompleteOutcomeDigest"]==*p);
 Some(seal(json!({"schema":BEHAVIOR,"actualOriginalCaseDigest":case["digest"],"actualMechanismArtifactIdentity":artifact,"actualExecutedRepresentationalContextDigest":context_digest,"actualMaskedOriginalPeerOutcomeGroups":groups,"actualNativeSourceResolutionState":state,"actualCompleteOutputObserved":actual.is_some(),"actualNativeObservedOutputDigest":actual,"actualCompleteOutcomeMatched":matched,"actualTargetOutcomeExcludedFromPrediction":true,"actualNoUniqueOutputIsNotWorldCounterclaim":true,"historicalValuesRetained":false,"externalEffectsAuthorized":false})))
}
pub(in crate::cognition) fn verified_pin(row:&Value,artifact:&str,fit:&BTreeSet<String>,held:&BTreeSet<String>)->Option<(String,BTreeSet<String>,bool)>{
 let case=&row["actualExactContextRepresentationCase"];let b=&case["body"];let source=&b["originalIndependentSource"];let proof=&row["actualContextResolutionBehavior"];let p=&proof["body"];
 if !sealed(case)||!sealed(proof)||b["schema"]!=CASE||p["schema"]!=BEHAVIOR||b["historicalValuesRetained"]!=false||p["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||p["externalEffectsAuthorized"]!=false||
    b["actualTargetOutcomeExcludedFromMechanismInputs"]!=true||p["actualTargetOutcomeExcludedFromPrediction"]!=true||p["actualNoUniqueOutputIsNotWorldCounterclaim"]!=true||p["actualOriginalCaseDigest"]!=case["digest"]||p["actualMechanismArtifactIdentity"]!=artifact||!hex(artifact)||
    !["actualOriginalContextResolutionContract","actualCompleteOriginalTargetInputDigestWithoutOutcome","actualObservedCompleteOutcomeDigest"].iter().all(|k|b[*k].as_str().is_some_and(hex))||!p["actualExecutedRepresentationalContextDigest"].as_str().is_some_and(hex)||
    source["sourceRoot"].as_str().is_none_or(str::is_empty)||!source["sourceScopeDigest"].as_str().is_some_and(hex)||!source["sourceSha256"].as_str().is_some_and(hex)||source["originalCollectionPointer"].as_str().is_none()||b["actualOriginalRequestedOutputRolePointer"].as_str().is_none_or(str::is_empty){return None;}
 let source_pins=strings(&source["originalIndependentContentPins"]);if fit.is_empty()||held.is_empty()||!fit.is_disjoint(held)||source_pins.is_empty()||!source_pins.is_subset(held)||!source_pins.contains(source["sourceSha256"].as_str()?)||!source_pins.iter().all(|p|hex(p)){return None;}
 let ordinal=b["actualOriginalTargetRowOrdinal"].as_u64()?;let mut outputs=BTreeSet::new();let mut peers=BTreeSet::new();for group in p["actualMaskedOriginalPeerOutcomeGroups"].as_array()?{
  let digest=group["actualPeerObservedOutcomeDigest"].as_str().filter(|p|hex(p))?;if !outputs.insert(digest){return None;}
  for index in group["actualOriginalPeerRows"].as_array().filter(|ids|!ids.is_empty())?{let i=index.as_u64()?;if i==ordinal||!peers.insert(i){return None;}}
 }
 let passed=match p["actualNativeSourceResolutionState"].as_str()?{
  "completed-original-context-output"=>{let out=p["actualNativeObservedOutputDigest"].as_str().filter(|p|hex(p))?;if outputs.len()!=1||!outputs.contains(out)||p["actualCompleteOutputObserved"]!=true{return None;}out==b["actualObservedCompleteOutcomeDigest"].as_str()?},
  "contradictory-original-context-no-unique-output"=>{if outputs.len()<2||p["actualCompleteOutputObserved"]!=false||!p["actualNativeObservedOutputDigest"].is_null(){return None;}false},
  // No actual peer computation was possible. Coverage is not failure.
  _=>return None,
 };
 if p["actualCompleteOutcomeMatched"]!=json!(passed){return None;}
 Some((case["digest"].as_str()?.to_owned(),source_pins,passed))
}
/// Reopen the compact original native comparison receipt transported
/// through the common continual ledger. Candidate-specific identities
/// and exact original partitions cannot change under a different wrapper.
pub(in crate::cognition) fn receipt(w:&Value)->Option<&Value>{
 let e=&w["originalEvidenceReceipt"];let r=&e["actualMechanismComparisonReceipt"];let b=&r["body"];let artifact=w["artifactIdentity"].as_str().filter(|v|hex(v))?;
 if !sealed(r)||b["schema"]!="asterion.control.actual-native-context-representation-case-receipt/1"||e["actualComparisonDigest"]!=r["digest"]||b["actualMechanismArtifactIdentity"]!=artifact||
    b["actualOriginalRepresentationContract"]!=w["typedFamily"]["predecessorRuleDigest"]||b["actualOriginalRepresentationHeldObservationDigest"]!=e["actualOriginalRepresentationHeldObservationDigest"]||
    !b["actualOriginalRepresentationHeldObservationDigest"].as_str().is_some_and(hex)||!b["actualExactFrozenRepresentationDigest"].as_str().is_some_and(hex)||b["constructionContentPins"]!=e["constructionContentPins"]||b["independentHeldContentPins"]!=e["independentHeldContentPins"]||
    b["actualIndependentHeldComparisonMode"]!=e["actualIndependentHeldComparisonMode"]||b["actualHistoricalCoverageComparisonOnly"]!=e["actualHistoricalCoverageComparisonOnly"]||b["actualHistoricalRetentionIsIndependentGain"]!=false||
    b["actualHistoricalPriorSourceComparisonDigests"]!=e["actualHistoricalPriorSourceComparisonDigests"]||b["actualRoleInstantiationUsedOutcomeLabels"]!=false||b["actualOriginalComparisonReceiptIsCandidateSelfReport"]!=false||b["externalEffectsAuthorized"]!=false||b["historicalValuesRetained"]!=false{return None;}
 let fit=strings(&b["constructionContentPins"]);let held=strings(&b["independentHeldContentPins"]);let content=strings(&w["originalEvidenceContentPins"]);
 if fit.is_empty()||held.is_empty()||!fit.is_disjoint(&held)||fit.union(&held).cloned().collect::<BTreeSet<_>>()!=content{return None;}
 let rows=b["actualCompactIndependentContextRepresentationCases"].as_array().filter(|a|!a.is_empty())?;
 if rows.iter().any(|r|r["actualExactContextRepresentationCase"]["body"]["actualOriginalContextResolutionContract"]!=b["actualOriginalRepresentationContract"]||verified_pin(r,artifact,&fit,&held).is_none()){return None;}
 Some(b)
}
pub(in crate::cognition) fn historical(w:&Value)->bool{
 if w["kind"]!=KIND||w["epistemicState"]!="historically-replayed-context-representation-case-coverage"||w["independentQualificationEstablished"]!=false{return false;}
 let e=&w["originalEvidenceReceipt"];let mut raw=w.clone();let Some(digest)=raw.as_object_mut().and_then(|r|r.remove("witnessDigest"))else{return false;};
 digest==hash(&raw)&&receipt(w).is_some()&&e["actualHistoricalCoverageComparisonOnly"]==true&&e["actualHistoricalRetentionIsIndependentGain"]==false&&e["actualHistoricalPriorSourceComparisonDigests"].as_array().is_some_and(|a|!a.is_empty())&&e["actualIndependentHeldComparisonMode"]=="historical-regression-only"
}
/// A fresh case witness must actually carry the exact comparable behavior
/// of the frozen representation or its original predecessor.
pub(in crate::cognition) fn fresh(w:&Value)->bool{
 if w["kind"]!=KIND||w["epistemicState"]!="independently-compared-context-representation-cases"||w["independentQualificationEstablished"]!=true{return false;}
 let e=&w["originalEvidenceReceipt"];let mut raw=w.clone();let Some(digest)=raw.as_object_mut().and_then(|r|r.remove("witnessDigest"))else{return false;};
 digest==hash(&raw)&&receipt(w).is_some()&&e["actualHistoricalCoverageComparisonOnly"]==false&&e["actualIndependentHeldComparisonMode"]=="fresh-source-disjoint"&&e["actualRoleInstantiationUsedOutcomeLabels"]==false&&e["actualOriginalComparisonReceiptIsCandidateSelfReport"]==false
}
/// Historical regression is not independent gain: each retained case must
/// be linked to an actually independently observed original context from
/// the earlier source comparison. Sharded case receipts share that source
/// identity without requiring that the old and new artifacts be identical.
pub(in crate::cognition) type FreshIndex=std::collections::BTreeMap<(String,String),BTreeSet<String>>;
pub(in crate::cognition) fn fresh_index(rows:&[Value])->FreshIndex{
 let mut result=FreshIndex::new();for w in rows.iter().filter(|w|fresh(w)){
  let Some(b)=receipt(w)else{continue;};let Some(id)=w["experienceId"].as_str().filter(|id|hex(id))else{continue;};let source=b["actualOriginalRepresentationHeldObservationDigest"].as_str().unwrap_or("").to_owned();
  for row in b["actualCompactIndependentContextRepresentationCases"].as_array().into_iter().flatten(){if let Some(case)=row["actualExactContextRepresentationCase"]["digest"].as_str().filter(|p|hex(p)){result.entry((source.clone(),case.into())).or_default().insert(id.into());}}
 }result
}
pub(in crate::cognition) fn historical_prerequisites(w:&Value,index:&FreshIndex)->Option<BTreeSet<String>>{
 if !historical(w){return None;}let body=receipt(w)?;let prior=strings(&body["actualHistoricalPriorSourceComparisonDigests"]);if prior.is_empty()||!prior.iter().all(|p|hex(p)){return None;}
 let mut required=BTreeSet::new();for row in body["actualCompactIndependentContextRepresentationCases"].as_array()?{
  let case=row["actualExactContextRepresentationCase"]["digest"].as_str().filter(|p|hex(p))?;
  let witness=prior.iter().filter_map(|source|index.get(&(source.clone(),case.to_owned()))).flat_map(|ids|ids.iter()).min()?;
  required.insert(witness.clone());
 }(!required.is_empty()).then_some(required)
}
/// A source may simultaneously reveal old strengths and old weaknesses.
/// A genuinely new source cohort compared both mechanisms before any case
/// from it was seen is independent of historical successful scopes, even
/// when some other rows from that *same new cohort* were successful.
pub(in crate::cognition) fn verified_fresh_cohort(w:&Value,row:&Value)->Option<String>{
 if !fresh(w){return None;}let b=receipt(w)?;if b["actualCurrentSourceCohortWasFreshToMechanism"]!=true{return None;}
 let fit=strings(&b["constructionContentPins"]);let held=strings(&b["independentHeldContentPins"]);let prior=strings(&b["actualPriorMechanismAssessmentContentPins"]);let prior_roots=strings(&b["actualPriorMechanismAssessmentSourceRoots"]);let source=&row["actualExactContextRepresentationCase"]["body"]["originalIndependentSource"];
 let root=source["sourceRoot"].as_str()?;let source_pins=strings(&source["originalIndependentContentPins"]);
 if prior.is_empty()||prior_roots.is_empty()||!fit.is_subset(&prior)||!prior.is_disjoint(&held)||prior_roots.contains(root)||!prior.iter().all(|p|hex(p)){return None;}
 let cohort=hash(&json!([json!([source["sourceRoot"],source["sourceSha256"],source["originalCollectionPointer"]]).to_string(),source["sourceScopeDigest"],source_pins]));
 if b["actualCurrentSourceCohortIdentity"]!=cohort{return None;}Some(cohort)
}
