//! Learn an actual source-interface interpretation from independently
//! compared native procedures. A field's name is not its meaning: retain
//! whole typed correspondences, original scope, executable identity and
//! contrary outcomes, and propose the adapter only when the current
//! *complete* source context admits it. No historical values are used.
use super::{Capability,Evidence,accepts,compatible,leaf,parts,esc,ev_ref,sha,named_role,R};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn pin(v:&Value)->String{sha(&v.to_string())}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn pins(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).filter(|s|hex(s)).map(str::to_owned).collect()}
fn sealed(v:&Value)->bool{v["digest"].as_str()==Some(pin(&v["body"]).as_str())}
fn seal(body:Value)->Value{json!({"digest":pin(&body),"body":body})}
fn fields(p:&Value)->BTreeSet<String>{
 fn walk(v:&Value,r:&mut BTreeSet<String>){if v["op"]=="const"{return;}if v["op"]=="input"{if let Some(role)=v["path"].as_str().and_then(|p|parts(p).first().cloned()){r.insert(role);}else{r.insert(String::new());}}
  match v{Value::Array(a)=>for x in a{walk(x,r)},Value::Object(o)=>for(k,x)in o{if v["op"]!="match"||k!="pattern"{walk(x,r)}},_=>{}}
 }let mut r=BTreeSet::new();walk(p,&mut r);r
}
/// Only a real evaluated program with the actual frozen source mapping
/// can supply a transferable role interpretation. A program that never
/// reads the putatively mapped input cannot validate its correspondence.
pub(in crate::cognition) fn record(candidate:&Value,assessment:&Value,mapping:&Value,fit:&BTreeSet<String>,held:&BTreeSet<String>)->Value{
 if assessment["state"]!="evaluated"||assessment["programDigest"]!=candidate["programDigest"]||!assessment["passed"].is_boolean()||fit.is_empty()||held.is_empty()||!fit.is_disjoint(held)||mapping["requiresSeparateMappingReview"]!=true||mapping["separateAcquisitionAndAssessmentSources"]!=true||mapping["evaluationOutcomeValuesUsedInMapping"]!=false{return Value::Null;}
 let mut original=mapping.clone();let Some(digest)=original.as_object_mut().and_then(|o|o.remove("mappingDigest"))else{return Value::Null;};if digest!=pin(&original){return Value::Null;}
 let read=fields(&candidate["program"]);if read.is_empty()||read.contains(""){return Value::Null;}
 let mut roles=Vec::new();let mut fit_names=BTreeSet::new();let mut held_names=BTreeSet::new();let mut read_names=BTreeSet::new();
 for r in mapping["inputRoles"].as_array().into_iter().flatten(){
  let(Some(role),Some(f),Some(h))=(r["role"].as_str(),r["fitField"].as_str(),r["evaluationField"].as_str())else{return Value::Null;};
  if !read.contains(role){continue;}
  let fs=&r["shape"];let hs=r.get("evaluationObservedShape").unwrap_or(fs);
  if fs["kind"].is_null()||hs["kind"].is_null()||fs["optional"]==true||hs["optional"]==true||hs["kind"]=="unobserved"||!read_names.insert(role.to_owned())||!fit_names.insert(f.to_owned())||!held_names.insert(h.to_owned()){return Value::Null;}
  roles.push(json!({"nativeRole":role,"fitRole":f,"observedIndependentRole":h,"fitShape":fs,"independentObservedShape":hs}));
 }
 if read_names!=read||roles.is_empty()||roles.len()>32{return Value::Null;}
 roles.sort_by_key(|r|r["nativeRole"].as_str().unwrap_or("").to_owned());
 let output=mapping["fieldRole"].as_str().unwrap_or("");let observed_output=mapping["evaluationOutputField"].as_str().unwrap_or("");
 if output.is_empty()||observed_output.is_empty()||mapping["structuredOutputBindings"].is_array(){return Value::Null;}
 if !roles.iter().any(|r|r["fitRole"]!=r["observedIndependentRole"]){return Value::Null;}
 let value=seal(json!({"schema":"asterion.control.independently-compared-source-procedure-role-map/1","actualOriginalSelectedMappingDigest":digest,"actualNativeProgramDigest":candidate["programDigest"],
   "actualIndependentAssessmentDigest":assessment["resultDigest"],"actualIndependentEvidenceDigest":assessment["evidenceDigest"],"actualCompleteNativeOutcomePassed":assessment["passed"],
   "actualOriginalReadRoleCorrespondences":roles,"actualNativeOutputRole":output,"actualIndependentOutputRole":observed_output,
   "actualNativeOutputShape":mapping["outputShape"],"actualIndependentOutputShape":mapping.get("evaluationOutputObservedShape").unwrap_or(&mapping["outputShape"]),
   "originalConstructionContentPins":fit,"originalIndependentContentPins":held,"historicalValuesRetained":false,"actualWholeInterfaceAssociationNotStandaloneSynonymTruth":true,"externalEffectsAuthorized":false}));
 if value.to_string().len()>8192{Value::Null}else{value}
}
#[derive(Clone)]
struct Prior{artifact:String,proof:Value,witness:Value,content:BTreeSet<String>,passed:bool}
#[derive(Clone)]
pub(super) struct Mapping{pub native_path:String,pub foreign:String,pub shape:Value}
#[derive(Clone)]
pub(super) struct Adapter{pub roles:Vec<Mapping>,pub proof:Value}
#[derive(Default)]
pub(super) struct Knowledge{priors:Vec<Prior>}
fn memory_rows(q:&Value)->Vec<&Value>{let mem=&q["actualContinualExperienceMemory"];let mut out=Vec::new();if sealed(mem)&&mem["body"]["schema"]=="asterion.control.source-unified-continual-experience/1"&&mem["body"]["externalEffectsAuthorized"]==false{out.extend(mem["body"]["witnesses"].as_array().into_iter().flatten());}
 out.extend(q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().into_iter().flatten());out
}
fn current_content(q:&Value)->BTreeSet<String>{q["sourceObservations"].as_array().into_iter().flatten().filter(|r|r["originalSourceSelected"]==true).flat_map(|r|r["sourceSha256"].as_str().into_iter().chain(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str))).filter(|s|hex(s)).map(str::to_owned).collect()}
impl Knowledge{
 pub(super) fn from(q:&Value)->Self{
  let current=current_content(q);let mut priors=vec![];let mut seen=BTreeSet::new();
  for w in memory_rows(q){let mut raw=w.clone();let Some(digest)=raw.as_object_mut().and_then(|r|r.remove("witnessDigest"))else{continue;};
   if digest!=pin(&raw)||w["kind"]!="native-executable-outcome"||w["independentQualificationEstablished"]!=true||w["historicalValuesRetained"]!=false||w["externalEffectsAuthorized"]!=false{continue;}
   let e=&w["originalEvidenceReceipt"];let proof=&e["actualAcquiredSourceProcedureRoleMap"];let b=&proof["body"];let fit=pins(&b["originalConstructionContentPins"]);let held=pins(&b["originalIndependentContentPins"]);let content=fit.union(&held).cloned().collect::<BTreeSet<_>>();
   let Some(artifact)=w["artifactIdentity"].as_str()else{continue;};let Some(passed)=b["actualCompleteNativeOutcomePassed"].as_bool()else{continue;};
   if !sealed(proof)||b["schema"]!="asterion.control.independently-compared-source-procedure-role-map/1"||b["historicalValuesRetained"]!=false||b["actualWholeInterfaceAssociationNotStandaloneSynonymTruth"]!=true||b["externalEffectsAuthorized"]!=false||
    fit.is_empty()||held.is_empty()||!fit.is_disjoint(&held)||!content.is_disjoint(&current)||fit!=pins(&e["constructionContentPins"])||held!=pins(&e["independentHeldContentPins"])||b["actualIndependentAssessmentDigest"]!=e["actualAssessmentDigest"]||b["actualIndependentEvidenceDigest"]!=e["actualFrozenAssessmentEvidenceDigest"]||
    (passed&&w["epistemicState"]!="independent-native-success")||(!passed&&w["epistemicState"]!="independent-native-counterexample")||!seen.insert(pin(proof)){continue;}
   priors.push(Prior{artifact:artifact.into(),proof:proof.clone(),witness:json!({"witnessDigest":w["witnessDigest"],"sourceDependencies":w["sourceDependencies"],"originalEvidenceContentPins":content}),content,passed});
  }Self{priors}
 }
 /// An equivalent unchanged executable is recognized by reconstructing its
 /// actual originally assessed body, not by shape alone. A differently
 /// named but type-compatible independent capability is not thereby equal.
 pub(super) fn adapters(&self,cap:&Capability,q:&Value)->Vec<Adapter>{
  let capsule=&q["skills"][&cap.id];let Some(stages)=capsule["body"]["stages"].as_array().filter(|a|a.len()==1)else{return vec![];};
  let stage=&stages[0];let Some(id)=stage["id"].as_str()else{return vec![];};let mut unwrapped=stage["program"].clone();
  let Some(outputs)=unwrapped["body"]["fields"].as_object().filter(|m|m.len()==1)else{return vec![];};
  let Some((output_role,inner))=outputs.iter().next()else{return vec![];};let output_role=output_role.clone();let inner=inner.clone();if unwrapped["body"]["op"]!="record"{return vec![];}unwrapped["body"]=inner;
  let Ok(program)=super::super::engineering::digest("control.engineering.source",&unwrapped)else{return vec![];};
  let mut grouped=BTreeMap::<String,Vec<&Prior>>::new();
  for p in &self.priors{let b=&p.proof["body"];if b["actualNativeProgramDigest"]!=program||b["actualNativeOutputRole"]!=output_role{continue;}
   let signature=json!([b["actualOriginalReadRoleCorrespondences"],b["actualNativeOutputRole"],b["actualIndependentOutputRole"],b["actualNativeOutputShape"],b["actualIndependentOutputShape"]]);grouped.entry(pin(&signature)).or_default().push(p);}
  let mut out=vec![];for (mapping_digest,mut rows)in grouped{rows.sort_by_key(|p|(!p.passed,p.artifact!=cap.digest,p.proof["digest"].as_str().unwrap_or("").to_owned()));
   // A negative whole-interface outcome is not proof of a name mismatch.
   // Preserve it as a contextual counterexample to using this complete
   // mechanism+mapping without fresh review; do not hide it as a synonym.
   if rows.iter().any(|p|!p.passed){continue;}
   let first=rows[0];let b=&first.proof["body"];let mut roles=vec![];
   let Some(mapping)=b["actualOriginalReadRoleCorrespondences"].as_array()else{continue;};
   for r in mapping{let Some(role)=r["nativeRole"].as_str()else{continue;};let Some(foreign)=r["observedIndependentRole"].as_str()else{continue;};
    let native_path=format!("/{id}/{}",esc(role));let Some(port)=cap.inputs.iter().chain(&cap.input_records).find(|p|p.path==native_path)else{continue;};
    if !compatible(&r["independentObservedShape"],&port.shape,0){continue;}
    roles.push(Mapping{native_path,foreign:foreign.into(),shape:port.shape.clone()});
   }
   if roles.len()!=mapping.len(){continue;}
   let mut disjoint=vec![];let mut content=BTreeSet::new();for row in rows{if content.is_disjoint(&row.content){content.extend(row.content.iter().cloned());disjoint.push(row.witness.clone());}}
   out.push(Adapter{roles,proof:seal(json!({"schema":"asterion.control.current-contextual-source-procedure-adapter/1","actualCurrentCapabilityDigest":cap.digest,"actualUnchangedEvaluatedProgramDigest":program,"actualRetainedMappingIdentity":mapping_digest,"actualIndependentSourceRoleMap":first.proof,"actualSourceDisjointOriginalSupportWitnesses":disjoint,"historicalValuesReused":false,"currentRoleInterpretationRequiresReview":true,"actualCurrentOutcomeEstablished":false,"externalEffectsAuthorized":false}))});
  }out
 }
}
/// Current source contexts retain all fields under the same exact original
/// record pointer. A single familiar alias cannot be borrowed from an
/// unrelated document or combined with a plausible same-typed sibling.
#[derive(Clone)]
pub(super) struct SourceBundle{pub adapter:Adapter,pub bindings:Vec<(Mapping,Evidence)>}
pub(super) fn sources(adapters:&[Adapter],evidence:&[Evidence],c:&AtomicBool)->R<Vec<SourceBundle>>{
 let mut groups=BTreeMap::<(String,String),Vec<&Evidence>>::new();for e in evidence{if e.path.is_empty(){continue;}let parent=e.path.rsplit_once('/').map(|(p,_)|p).unwrap_or("");groups.entry((e.source.clone(),parent.into())).or_default().push(e);}
 let mut out=vec![];for adapter in adapters{for rows in groups.values(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: current acquired interface role transfer".into());}
  let mut bound=Vec::new();let mut seen=BTreeSet::new();
  for r in &adapter.roles{let found=rows.iter().copied().filter(|e|leaf(&e.path)==r.foreign&&accepts(&e.value,&r.shape,0)).collect::<Vec<_>>();let [e]=found.as_slice()else{break;};
   if !seen.insert(e.path.clone()){break;}bound.push((r.clone(),(*e).clone()));
  }
  if bound.len()!=adapter.roles.len()||bound.iter().all(|(r,e)|named_role(&e.path,&r.native_path)){continue;}
  // Exact current schema labels, even if they happen to have equal values,
  // remain a competing interpretation, rather than disappearing behind
  // a historical prior.
  if bound.iter().any(|(r,e)|evidence.iter().any(|other|named_role(&other.path,&r.native_path)&&accepts(&other.value,&r.shape,0)&&(other.source!=e.source||other.path!=e.path))){continue;}
  out.push(SourceBundle{adapter:adapter.clone(),bindings:bound});
 }}Ok(out)
}
pub(super) fn proof(bundle:&SourceBundle)->Value{seal(json!({"schema":"asterion.control.current-complete-source-procedure-role-binding/1","actualReviewedHistoricalInterfaceHypothesis":bundle.adapter.proof,"actualCompleteCurrentSourceRoleBindings":bundle.bindings.iter().map(|(r,e)|json!({"nativeInputPath":r.native_path,"currentOriginalFieldRole":r.foreign,"source":ev_ref(e)})).collect::<Vec<_>>(),"actualAllHistoricallyMappedReadRolesPresentInSameCurrentSourceRecord":true,"historicalValuesReused":false,"actualCurrentMeaningRequiresConfirmation":true,"actualCurrentOutcomeEstablished":false,"externalEffectsAuthorized":false}))}
/// Reconstruct the exact proposed complete schema adapter from currently
/// admitted memory, executable and source bytes. A prior confirmation
/// cannot authorize a different value, scope, capability or mapping.
pub(super) fn validate_current(q:&Value,draft:&Value,c:&AtomicBool)->R<()>{
 let body=&draft["body"];let declared=body["actualCompleteAcquiredRoleTransfers"].as_array().cloned().unwrap_or_default();
 let invoked=body["inputBindings"].as_array().into_iter().flatten().filter_map(|b|b["actualCompleteAcquiredRoleTransferDigest"].as_str()).collect::<BTreeSet<_>>();
 if declared.is_empty()&&invoked.is_empty(){return Ok(());}
 if body["actualAcquiredRoleTransferMeaningReviewRequired"]!=true||q["reviewedDraftDigest"]!=draft["digest"]{return Err("E_SCOPE: exact proposed current source role interpretation must be reviewed".into());}
 let prior=Knowledge::from(q);let evidence=super::evidence(q,c)?;let mut verified=BTreeSet::new();
 for row in &declared{
  if !sealed(row){return Err("E_INTEGRITY: current acquired interface binding changed".into());}
  let id=row["digest"].as_str().ok_or("E_INTEGRITY: acquired interface transfer identity")?;
  let proof=&row["body"]["actualReviewedHistoricalInterfaceHypothesis"];if !sealed(proof){return Err("E_INTEGRITY: original acquired interface hypothesis changed".into());}
  let node=body["dependencySelectionWitnesses"].as_array().into_iter().flatten().find(|r|r["actualCompleteAcquiredRoleTransfer"]==*row).and_then(|r|r["targetNode"].as_str()).ok_or("E_SCOPE: exact current acquired interface plan node")?;
  let n=body["nodes"].as_array().into_iter().flatten().find(|r|r["id"]==node).ok_or("E_SCOPE: exact current acquired native capability")?;
  let name=n["capabilityId"].as_str().ok_or("E_SCOPE: current acquired native capability identity")?;
  let capsule=&q["skills"][name];super::super::native_skill::validate_capsule(capsule)?;let cap=super::capability(name,capsule)?;
  if n["capabilityDigest"]!=cap.digest||proof["body"]["actualCurrentCapabilityDigest"]!=cap.digest{return Err("E_INTEGRITY: acquired source capability changed".into());}
  let adapters=prior.adapters(&cap,q);let matched=sources(&adapters,&evidence,c)?.into_iter().find(|b|self::proof(b)==*row).ok_or("E_SCOPE: original independently assessed source correspondence or current complete record unavailable")?;
  let bound=body["inputBindings"].as_array().into_iter().flatten().filter(|b|b["actualCompleteAcquiredRoleTransferDigest"]==id&&b["node"]==node).collect::<Vec<_>>();
  if bound.len()!=matched.bindings.len()||matched.bindings.iter().any(|(r,e)|!bound.iter().any(|b|b["inputPath"]==r.native_path&&b["source"]==ev_ref(e))){return Err("E_INTEGRITY: current complete original role mapping was split or changed".into());}
  verified.insert(id);
 }
 if invoked!=verified{return Err("E_SCOPE: unreviewed acquired source role mapping".into());}Ok(())
}
