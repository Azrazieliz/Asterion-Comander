//! Learn an actual source-interface interpretation from independently
//! compared native procedures. A field's name is not its meaning: retain
//! whole typed correspondences, original scope, executable identity and
//! contrary outcomes, and propose the adapter only when the current
//! *complete* source context admits it. No historical values are used.
use super::{Capability,Port,Evidence,accepts,compatible,leaf,parts,esc,ev_ref,sha,named_role,R};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
#[path="goal_behavioral_role_projection.rs"] mod behavioral_projection;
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
/// Executable equality modulo a consistent alpha-renaming of the top
/// external role names only. Unlike a coarse architecture similarity
/// score, this preserves literals, operations, order, nested field names,
/// control flow, callable definitions and repeated role identity. It makes
/// no claim about programs with arbitrary equivalent algorithms.
fn exact_structural_roles(program:&Value)->Option<(String,BTreeMap<String,usize>)>{
 fn walk(v:&Value,slots:&mut BTreeMap<String,usize>)->Option<Value>{
  if v["op"]=="const"{return Some(v.clone());}
  if v["op"]=="input"{
   let path=v["path"].as_str()?;let segments=parts(path);let role=segments.first()?.clone();
   let next=slots.len();let id=*slots.entry(role).or_insert(next);let mut out=v.clone();
   let suffix=segments.iter().skip(1).map(|p|format!("/{}",esc(p))).collect::<String>();
   out["path"]=json!(format!("/__external_role_{id}{suffix}"));return Some(out);
  }
  match v{Value::Array(a)=>Some(json!(a.iter().map(|x|walk(x,slots)).collect::<Option<Vec<_>>>()?)),
   Value::Object(o)=>{let mut result=BTreeMap::new();for(k,x)in o{let x=if v["op"]=="match"&&k=="pattern"{x.clone()}else{walk(x,slots)?};result.insert(k.clone(),x);}Some(json!(result))},
   _=>Some(v.clone())}
 }
 let mut slots=BTreeMap::new();let tree=walk(program,&mut slots)?;
 if slots.is_empty(){return None;}Some((pin(&tree),slots))
}
fn structural_role_map(proof:&Value)->Option<BTreeMap<String,usize>>{
 let rows=proof["body"]["actualOriginalReadRoleCorrespondences"].as_array()?;let mut result=BTreeMap::new();let mut unique=BTreeSet::new();
 for r in rows{let role=r["nativeRole"].as_str()?.to_owned();let slot=usize::try_from(r["actualExternalStructuralRoleSlot"].as_u64()?).ok()?;if result.insert(role,slot).is_some()||!unique.insert(slot){return None;}}
 if result.is_empty(){None}else{Some(result)}
}
/// Only a real evaluated program with the actual frozen source mapping
/// can supply a transferable role interpretation. A program that never
/// reads the putatively mapped input cannot validate its correspondence.
pub(in crate::cognition) fn record(candidate:&Value,assessment:&Value,mapping:&Value,fit:&BTreeSet<String>,held:&BTreeSet<String>)->Value{
 if assessment["state"]!="evaluated"||assessment["programDigest"]!=candidate["programDigest"]||!assessment["passed"].is_boolean()||fit.is_empty()||held.is_empty()||!fit.is_disjoint(held)||mapping["requiresSeparateMappingReview"]!=true||mapping["separateAcquisitionAndAssessmentSources"]!=true||mapping["evaluationOutcomeValuesUsedInMapping"]!=false{return Value::Null;}
 let mut original=mapping.clone();let Some(digest)=original.as_object_mut().and_then(|o|o.remove("mappingDigest"))else{return Value::Null;};if digest!=pin(&original){return Value::Null;}
 let read=fields(&candidate["program"]);if read.is_empty()||read.contains(""){return Value::Null;}
 let Some((structural_identity,structural_roles))=exact_structural_roles(&candidate["program"])else{return Value::Null;};
 if structural_roles.keys().cloned().collect::<BTreeSet<_>>()!=read{return Value::Null;}
 let mut roles=Vec::new();let mut fit_names=BTreeSet::new();let mut held_names=BTreeSet::new();let mut read_names=BTreeSet::new();
 for r in mapping["inputRoles"].as_array().into_iter().flatten(){
  let(Some(role),Some(f),Some(h))=(r["role"].as_str(),r["fitField"].as_str(),r["evaluationField"].as_str())else{return Value::Null;};
  if !read.contains(role){continue;}
  let fs=&r["shape"];let hs=r.get("evaluationObservedShape").unwrap_or(fs);
  if fs["kind"].is_null()||hs["kind"].is_null()||fs["optional"]==true||hs["optional"]==true||hs["kind"]=="unobserved"||!read_names.insert(role.to_owned())||!fit_names.insert(f.to_owned())||!held_names.insert(h.to_owned()){return Value::Null;}
  roles.push(json!({"nativeRole":role,"fitRole":f,"observedIndependentRole":h,"fitShape":fs,"independentObservedShape":hs,"actualExternalStructuralRoleSlot":structural_roles.get(role)}));
 }
 if read_names!=read||roles.is_empty(){return Value::Null;}
 roles.sort_by_key(|r|r["nativeRole"].as_str().unwrap_or("").to_owned());
 let output=mapping["fieldRole"].as_str().unwrap_or("");let observed_output=mapping["evaluationOutputField"].as_str().unwrap_or("");
 if output.is_empty()||observed_output.is_empty()||mapping["structuredOutputBindings"].is_array(){return Value::Null;}
 let value=seal(json!({"schema":"asterion.control.independently-compared-source-procedure-role-map/1","actualOriginalSelectedMappingDigest":digest,"actualNativeProgramDigest":candidate["programDigest"],
   "actualIndependentAssessmentDigest":assessment["resultDigest"],"actualIndependentEvidenceDigest":assessment["evidenceDigest"],"actualCompleteNativeOutcomePassed":assessment["passed"],
   "actualExactExternalRoleAlphaNormalizedProgramIdentity":structural_identity,"actualStructuralIdentityPreservesLiteralsAndControlFlow":true,
   "actualOriginalReadRoleCorrespondences":roles,"actualNativeOutputRole":output,"actualIndependentOutputRole":observed_output,
   "actualNativeOutputShape":mapping["outputShape"],"actualIndependentOutputShape":mapping.get("evaluationOutputObservedShape").unwrap_or(&mapping["outputShape"]),
   "originalConstructionContentPins":fit,"originalIndependentContentPins":held,"historicalValuesRetained":false,"actualWholeInterfaceAssociationNotStandaloneSynonymTruth":true,"externalEffectsAuthorized":false}));
 value
}
#[derive(Clone)]
struct Prior{artifact:String,proof:Value,witness:Value,content:BTreeSet<String>,passed:bool}
#[derive(Clone)]
pub(super) struct Mapping{pub native_path:String,pub foreign:String,pub shape:Value}
#[derive(Clone)]
pub(super) struct Adapter{pub roles:Vec<Mapping>,pub proof:Value}
#[derive(Default)]
pub(super) struct Knowledge{priors:Vec<Prior>}
/// A retained behavioral carrier contributes a separate source-relative
/// role proposal, not a forged ordinary role-map qualification receipt.
pub(super) fn role_map(proof:&Value)->&Value{if proof["schema"]=="asterion.control.current-contextual-behavioral-role-projection/1"{&proof["actualBehavioralSourceRoleCorrespondence"]["body"]}else{&proof["actualIndependentSourceRoleMap"]["body"]}}
pub(super) fn structural_projection(proof:&Value)->bool{behavioral_projection::projected(proof)}
pub(super) fn adapter_source_dependencies(adapter:&Adapter)->BTreeSet<String>{adapter.proof["body"]["actualSourceDisjointOriginalSupportWitnesses"].as_array().into_iter().flatten().flat_map(|w|w["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect()}
pub(in crate::cognition) fn retained_behavioral_output_role_candidates(capsule:&Value)->Vec<String>{behavioral_projection::output_labels(capsule)}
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
 /// Frozen search semantics are the actual independently validated role
 /// mapping witnesses, including contradictory outcomes, not the changing
 /// size/recency of an unrelated conversational memory inventory.
 pub(super) fn search_identity(&self)->Value{let mut rows=self.priors.iter().map(|p|json!([p.artifact,p.proof["digest"],p.witness,p.content,p.passed])).collect::<Vec<_>>();rows.sort_by_key(Value::to_string);json!(rows)}
 pub(super) fn source_dependencies(&self)->BTreeSet<String>{self.priors.iter().flat_map(|p|p.witness["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect()}
 /// An equivalent unchanged executable is recognized by reconstructing its
 /// actual originally assessed body, not by shape alone. A differently
 /// named but type-compatible independent capability is not thereby equal.
 pub(super) fn adapters(&self,cap:&Capability,q:&Value)->Vec<Adapter>{
  let projected=behavioral_projection::adapters(cap,q);
  let capsule=&q["skills"][&cap.id];let Some(stages)=capsule["body"]["stages"].as_array().filter(|a|a.len()==1)else{return projected;};
  let stage=&stages[0];let Some(id)=stage["id"].as_str()else{return projected;};let mut unwrapped=stage["program"].clone();
  let Some(outputs)=unwrapped["body"]["fields"].as_object().filter(|m|m.len()==1)else{return projected;};
  let Some((output_role,inner))=outputs.iter().next()else{return projected;};let output_role=output_role.clone();let inner=inner.clone();if unwrapped["body"]["op"]!="record"{return projected;}unwrapped["body"]=inner;
  let Ok(program)=super::super::engineering::digest("control.engineering.source",&unwrapped)else{return projected;};
  let structure=exact_structural_roles(&unwrapped);
  let live_qualified=stage["actualIndependentObservedInterfaceExpansion"].is_object()&&super::super::native_skill::validate_capsule(capsule).is_ok();
  let mut live_content=pins(&capsule["body"]["originalSourceContentPins"]);for source in stage["originalEvidenceSources"].as_array().into_iter().flatten(){live_content.extend(source["sourceSha256"].as_str().filter(|s|hex(s)).map(str::to_owned));live_content.extend(pins(&source["originalIndependentWitnessSha256s"]));}
  let structural_inverse=structure.as_ref().map(|(_,slots)|slots.iter().map(|(r,i)|(*i,r.clone())).collect::<BTreeMap<_,_>>());
  // Accumulate whole interface associations only when the executable is
  // literally unchanged or differs solely by a proven external-role
  // renaming. In the latter case the destination must itself be an already
  // independently qualified current mechanism; this is not a new qualified
  // equivalence claim made from shape alone.
  let mut grouped=BTreeMap::<String,Vec<(&Prior,Vec<Mapping>,bool)>>::new();
  for p in &self.priors{
   let b=&p.proof["body"];let literal=b["actualNativeProgramDigest"]==program&&b["actualNativeOutputRole"]==output_role;
   let structurally_equal=live_qualified&&!live_content.is_empty()&&p.content.is_disjoint(&live_content)&&structure.as_ref().is_some_and(|(sig,_)|b["actualExactExternalRoleAlphaNormalizedProgramIdentity"]==*sig)&&b["actualStructuralIdentityPreservesLiteralsAndControlFlow"]==true&&structural_role_map(&p.proof).is_some();
   if !literal&&!structurally_equal{continue;}
   let Some(output)=cap.outputs.iter().find(|r|r.path==format!("/{}/{}",id,esc(&output_role)))else{continue;};
   if !compatible(&b["actualIndependentOutputShape"],&output.shape,0)&&!compatible(&output.shape,&b["actualIndependentOutputShape"],0){continue;}
   let Some(mapping)=b["actualOriginalReadRoleCorrespondences"].as_array()else{continue;};
   let mut roles=Vec::new();let mut used=BTreeSet::new();
   for r in mapping{
    let Some(original)=r["nativeRole"].as_str()else{break;};
    let native=if literal{original.to_owned()}else{
     let Some(slot)=r["actualExternalStructuralRoleSlot"].as_u64().and_then(|i|usize::try_from(i).ok())else{break;};
     let Some(name)=structural_inverse.as_ref().and_then(|m|m.get(&slot))else{break;};name.clone()
    };
    let Some(foreign)=r["observedIndependentRole"].as_str()else{break;};
    let native_path=format!("/{id}/{}",esc(&native));let Some(port)=cap.inputs.iter().chain(&cap.input_records).find(|p|p.path==native_path)else{break;};
    if !compatible(&r["independentObservedShape"],&port.shape,0)||!used.insert(native_path.clone()){break;}
    roles.push(Mapping{native_path,foreign:foreign.into(),shape:port.shape.clone()});
   }
   if roles.len()!=mapping.len()||roles.is_empty(){continue;}
   roles.sort_by_key(|r|r.native_path.clone());
   let signature=json!([roles.iter().map(|r|json!([r.native_path,r.foreign,r.shape])).collect::<Vec<_>>(),output_role,b["actualIndependentOutputRole"],output.shape]);
   grouped.entry(pin(&signature)).or_default().push((p,roles,literal));
  }
  // An unfamiliar vocabulary may be proposed only from at least two
  // source-disjoint witnessed complete vocabularies of this exact role
  // topology. A contrary whole association prevents this extrapolation.
  let mut topology_support=BTreeMap::<String,Vec<(&Prior,Vec<Mapping>)>>::new();
  let topology=|roles:&[Mapping]|pin(&json!(roles.iter().map(|r|json!([r.native_path,r.shape])).collect::<Vec<_>>()));
  for rows in grouped.values(){for (p,roles,_)in rows{topology_support.entry(topology(roles)).or_default().push((*p,roles.clone()));}}
  let mut out=vec![];
  for (mapping_digest,mut rows)in grouped{
   rows.sort_by_key(|(p,_,literal)|(!p.passed,!*literal,p.artifact!=cap.digest,p.proof["digest"].as_str().unwrap_or("").to_owned()));
   if rows.iter().any(|(p,_,_)|!p.passed){continue;}
   let(first,roles,literal)=&rows[0];
   let mut disjoint=vec![];let mut content=BTreeSet::new();
   for (row,_,_)in &rows{if content.is_disjoint(&row.content){content.extend(row.content.iter().cloned());disjoint.push(row.witness.clone());}}
   let mut structural_support=Vec::new();let mut structural_content=BTreeSet::new();let mut vocabularies=BTreeSet::new();
   if let Some(all)=topology_support.get(&topology(roles)){if !all.iter().any(|(p,_)|!p.passed){
    // Anchor the selected original exact association first. Other
    // vocabulary witnesses must also be independent of that anchor.
    let mut ranked=all.iter().collect::<Vec<_>>();ranked.sort_by_key(|(p,_)|p.proof["digest"]!=first.proof["digest"]);
    for (prior,layout)in ranked{let vocabulary=pin(&json!(layout.iter().map(|r|json!([r.native_path,r.foreign])).collect::<Vec<_>>()));
     if vocabularies.contains(&vocabulary)||!structural_content.is_disjoint(&prior.content){continue;}
     vocabularies.insert(vocabulary.clone());structural_content.extend(prior.content.iter().cloned());
     structural_support.push(json!({"actualIndependentRoleMap":prior.proof,"actualWholeRoleVocabularyDigest":vocabulary,"witness":prior.witness}));
    }
   }}
   if vocabularies.len()<2{structural_support.clear();}else{disjoint=structural_support.iter().map(|r|r["witness"].clone()).collect();}
   out.push(Adapter{roles:roles.clone(),proof:seal(json!({"schema":"asterion.control.current-contextual-source-procedure-adapter/1","actualCurrentCapabilityDigest":cap.digest,"actualUnchangedEvaluatedProgramDigest":if *literal{json!(program)}else{Value::Null},"actualCurrentNativeProgramDigest":program,"actualCurrentNativeOutputRole":output_role,"actualExactStructuralExternalRoleEquivalence":!literal,"actualCurrentStructuralProgramIdentity":structure.as_ref().map(|(sig,_)|sig),"actualRetainedMappingIdentity":mapping_digest,"actualIndependentSourceRoleMap":first.proof,"actualSourceDisjointOriginalSupportWitnesses":disjoint,"actualIndependentWholeTypedVocabularyTransferWitnesses":structural_support,"actualUnfamiliarVocabularyIsHypothesisOnly":true,"historicalValuesReused":false,"currentRoleInterpretationRequiresReview":true,"actualCurrentOutcomeEstablished":false,"externalEffectsAuthorized":false}))});
  }for proposal in projected{if !out.iter().any(|a|a.proof==proposal.proof){out.push(proposal);}}out
 }
}
/// Current source contexts retain all fields under the same exact original
/// record pointer. A single familiar alias cannot be borrowed from an
/// unrelated document or combined with a plausible same-typed sibling.
#[derive(Clone)]
pub(super) struct SourceBundle{pub adapter:Adapter,pub bindings:Vec<(Mapping,Evidence)>}
pub(super) fn sources(adapters:&[Adapter],evidence:&[Evidence],c:&AtomicBool)->R<Vec<SourceBundle>>{
 let mut groups=BTreeMap::<(String,String),Vec<&Evidence>>::new();for e in evidence{if e.path.is_empty(){continue;}let parent=e.path.rsplit_once('/').map(|(p,_)|p).unwrap_or("");groups.entry((e.source.clone(),parent.into())).or_default().push(e);}
 let mut out=behavioral_projection::source_bundles(adapters,evidence,c)?;for adapter in adapters.iter().filter(|a|!behavioral_projection::projected(&a.proof)){for rows in groups.values(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: current acquired interface role transfer".into());}
  let mut bound=Vec::new();let mut seen=BTreeSet::new();
  for r in &adapter.roles{let found=rows.iter().copied().filter(|e|leaf(&e.path)==r.foreign&&accepts(&e.value,&r.shape,0)).collect::<Vec<_>>();let [e]=found.as_slice()else{break;};
   if !seen.insert(e.path.clone()){break;}bound.push((r.clone(),(*e).clone()));
  }
  if bound.len()!=adapter.roles.len(){
   // Unknown names need a unique complete structural assignment, not a
   // guessed synonym or a favourable output. Prefer exact local anchors;
   // infer an unlabelled role only when no alternative full assignment
   // survives the original typed value correspondence.
   if adapter.proof["body"]["actualIndependentWholeTypedVocabularyTransferWitnesses"].as_array().is_none_or(|a|a.len()<2){continue;}
   let mut candidates=Vec::<Vec<usize>>::new();
   for role in &adapter.roles{
    let typed=rows.iter().enumerate().filter(|(_,r)|accepts(&r.value,&role.shape,0)).map(|(i,_)|i).collect::<Vec<_>>();
    let exact=typed.iter().copied().filter(|i|leaf(&rows[*i].path)==role.foreign||named_role(&rows[*i].path,&role.native_path)).collect::<Vec<_>>();
    candidates.push(if exact.is_empty(){typed}else{exact});
   }
   if candidates.iter().any(Vec::is_empty){continue;}
   // Unique perfect matching by checking every selected edge can be
   // removed only at the cost of the full mapping. Nonchosen extras may
   // be unrelated fields; they never become inferred inputs.
   fn perfect(candidates:&[Vec<usize>],extent:usize,skip:Option<(usize,usize)>,c:&AtomicBool)->Option<Vec<usize>>{
    fn augment(role:usize,edges:&[Vec<usize>],owners:&mut[Option<usize>],seen:&mut[bool],skip:Option<(usize,usize)>,c:&AtomicBool)->bool{
     for &i in &edges[role]{if c.load(Ordering::Acquire){return false;}if skip==Some((role,i))||seen[i]{continue;}seen[i]=true;
      if let Some(old)=owners[i]{if !augment(old,edges,owners,seen,skip,c){continue;}}
      owners[i]=Some(role);return true;
     }false
    }
    let mut owners=vec![None;extent];for role in 0..candidates.len(){if !augment(role,candidates,&mut owners,&mut vec![false;extent],skip,c){return None;}}
    let mut assignment=vec![usize::MAX;candidates.len()];for(i,owner)in owners.into_iter().enumerate(){if let Some(role)=owner{assignment[role]=i;}}Some(assignment)
   }
   let assignment=perfect(&candidates,rows.len(),None,c);
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: current acquired complete structural role matching".into());}
   let Some(assignment)=assignment else{continue;};
   let ambiguous=assignment.iter().enumerate().any(|(role,&i)|perfect(&candidates,rows.len(),Some((role,i)),c).is_some());
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: current acquired complete structural correspondence ambiguity".into());}
   if ambiguous{continue;}
   bound=assignment.iter().enumerate().map(|(role,&i)|{let mut mapped=adapter.roles[role].clone();let original=rows[i];mapped.foreign=leaf(&original.path);(mapped,(*original).clone())}).collect();
  }
  if bound.len()!=adapter.roles.len()||bound.iter().all(|(r,e)|named_role(&e.path,&r.native_path)){continue;}
  // Exact current schema labels, even if they happen to have equal values,
  // remain a competing interpretation, rather than disappearing behind
  // a historical prior.
  if bound.iter().any(|(r,e)|evidence.iter().any(|other|named_role(&other.path,&r.native_path)&&accepts(&other.value,&r.shape,0)&&(other.source!=e.source||other.path!=e.path))){continue;}
  out.push(SourceBundle{adapter:adapter.clone(),bindings:bound});
 }}Ok(out)
}
pub(super) fn proof(bundle:&SourceBundle)->Value{let unfamiliar=bundle.bindings.iter().any(|(r,_)|bundle.adapter.roles.iter().find(|old|old.native_path==r.native_path).is_some_and(|old|old.foreign!=r.foreign));seal(json!({"schema":"asterion.control.current-complete-source-procedure-role-binding/1","actualReviewedHistoricalInterfaceHypothesis":bundle.adapter.proof,"actualCompleteCurrentSourceRoleBindings":bundle.bindings.iter().map(|(r,e)|json!({"nativeInputPath":r.native_path,"currentOriginalFieldRole":r.foreign,"source":ev_ref(e)})).collect::<Vec<_>>(),"actualAsYetUnfamiliarStructuralVocabularyHypothesis":unfamiliar,"actualCompleteUniqueTypedCorrespondenceNotStandaloneSynonymTruth":unfamiliar,"actualAllHistoricallyMappedReadRolesPresentInSameCurrentSourceRecord":true,"historicalValuesReused":false,"actualCurrentMeaningRequiresConfirmation":true,"actualCurrentOutcomeEstablished":false,"externalEffectsAuthorized":false}))}
/// A complete learned interface may be supplied by a different native
/// computation, not only a selected document field. Every linked output
/// belongs to the SAME actual independently qualified producer record.
#[derive(Clone)]
pub(super) struct ProducerBundle{pub adapter:Adapter,pub producer_id:String,pub producer_digest:String,pub bindings:Vec<(Mapping,Port)>,pub source_qualification:Value,pub producer_output_role_proofs:BTreeMap<String,Vec<Value>>}
fn producer_qualification(producer:&Capability,q:&Value)->Option<(Value,BTreeSet<String>)>{
 let cap=&q["skills"][&producer.id];let body=&cap["body"];
 if cap["digest"]!=producer.digest||super::super::native_skill::validate_capsule(cap).is_err(){return None;}
 let stages=body["stages"].as_array()?;let mut support=Vec::new();
 if body["wholeGraphIndependentAssessmentSource"].is_object(){support.push(body["wholeGraphIndependentAssessmentSource"].clone());}
 else if stages.len()==1{support.extend(stages[0]["originalEvidenceSources"].as_array().into_iter().flatten().filter(|r|r["supportKind"]=="independent-assessment").cloned());}
 else{return None;} // an observed stage interface does not qualify a new graph
 if support.is_empty()||support.iter().any(|r|r["supportKind"]!="independent-assessment"||!r["sourceSha256"].as_str().is_some_and(hex)||!r["sourceScopeDigest"].as_str().is_some_and(hex)||r["sourceSupportRequiresHostRevalidation"]!=true){return None;}
 let mut content=pins(&body["originalSourceContentPins"]);
 let mut roots=BTreeSet::new();
 for r in stages.iter().flat_map(|s|s["originalEvidenceSources"].as_array().into_iter().flatten()).chain(&support){if let Some(root)=r["sourceId"].as_str(){roots.insert(root.to_owned());}if let Some(p)=r["sourceSha256"].as_str().filter(|p|hex(p)){content.insert(p.into());}content.extend(pins(&r["originalIndependentWitnessSha256s"]));}
 // Active project capsules must still carry the host-authenticated
 // original retained Work/source lease, not merely a user-supplied shape.
 let lease=q["actualCurrentRetainedProjectCapabilityPins"].as_array().or_else(||q["catalog"]["capsulePins"].as_array()).into_iter().flatten().find(|r|r["artifactDigest"]==producer.digest);
 if producer.id.starts_with("project:")&&lease.is_none(){return None;}
 if !producer.id.starts_with("project:")&&!producer.id.starts_with("transient-study:"){return None;}
 if let Some(lease)=lease{
  if !lease["recordPin"].as_str().is_some_and(hex)||!lease["originResultPin"].as_str().is_some_and(hex){return None;}
  roots.extend(lease["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
  content.extend(pins(&lease["originalSourceContentPins"]));
 }
 if content.is_empty(){return None;}
 Some((json!({"actualProducerCapabilityIdentity":producer.id,"actualProducerCapsuleDigest":producer.digest,"actualIndependentOriginalProducerAssessmentSources":support,"actualProducerOriginalSourceDependencies":roots,"actualProducerOriginalContentPins":content,"actualCurrentlyReviewedProducerWorkLease":lease,"producerCurrentOutputValueNotYetExecuted":true,"externalEffectsAuthorized":false}),content))
}
pub(super) fn producer_bundles(adapters:&[Adapter],producer:&Capability,producer_adapters:&[Adapter],q:&Value,c:&AtomicBool)->R<Vec<ProducerBundle>>{
 let Some((qualification,producer_content))=producer_qualification(producer,q)else{return Ok(vec![]);};
 let mut groups=BTreeMap::<String,Vec<&Port>>::new();
 for p in &producer.outputs{if let Some((parent,_))=p.path.rsplit_once('/'){groups.entry(parent.into()).or_default().push(p);}}
 let mut out=behavioral_projection::producer_bundles(adapters,producer,&qualification,&producer_content,c)?;
 for adapter in adapters.iter().filter(|a|!behavioral_projection::projected(&a.proof)){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native acquired inter-procedure role transfer".into());}
  let original=role_map(&adapter.proof["body"]);
  let mut prior=pins(&original["originalConstructionContentPins"]);prior.extend(pins(&original["originalIndependentContentPins"]));
  for w in adapter.proof["body"]["actualSourceDisjointOriginalSupportWitnesses"].as_array().into_iter().flatten(){prior.extend(pins(&w["originalEvidenceContentPins"]));}
  if prior.is_empty()||!prior.is_disjoint(&producer_content){continue;}
  for ports in groups.values(){
   let mut bound=Vec::new();let mut used=BTreeSet::new();let mut output_role_proofs=BTreeMap::<String,Vec<Value>>::new();
   for role in &adapter.roles{
    let mut found=Vec::new();
    for port in ports.iter().copied(){
     if !compatible(&port.shape,&role.shape,0){continue;}
     if leaf(&port.path)==role.foreign{found.push((port,Vec::new()));continue;}
     // The producer's independently compared complete source interface
     // may establish that its actual named output is the consumer's
     // independently observed foreign role. Compose the TWO whole role
     // proofs, not a textual synonym or a same-shape guess.
     let mut witnesses=Vec::new();for candidate in producer_adapters{
      let proof=&candidate.proof["body"];let mapped=role_map(proof);
      if proof["actualCurrentCapabilityDigest"]!=producer.digest||proof["actualCurrentNativeOutputRole"].as_str().or_else(||mapped["actualNativeOutputRole"].as_str())!=Some(leaf(&port.path).as_str())||
       mapped["actualIndependentOutputRole"].as_str()!=Some(role.foreign.as_str())||!compatible(&port.shape,&mapped["actualIndependentOutputShape"],0){continue;}
      let mut content=pins(&mapped["originalConstructionContentPins"]);content.extend(pins(&mapped["originalIndependentContentPins"]));
      for w in proof["actualSourceDisjointOriginalSupportWitnesses"].as_array().into_iter().flatten(){content.extend(pins(&w["originalEvidenceContentPins"]));}
      if !content.is_empty()&&content.is_disjoint(&prior){witnesses.push(candidate.proof.clone());}
     }
     witnesses.sort_by_key(|r|r["digest"].as_str().unwrap_or("").to_owned());witnesses.dedup();
     if !witnesses.is_empty(){found.push((port,witnesses));}
    }
    let [(port,witnesses)]=found.as_slice()else{break;};
    if !used.insert(port.path.clone()){break;}if !witnesses.is_empty(){output_role_proofs.insert(role.native_path.clone(),witnesses.clone());}bound.push((role.clone(),(*port).clone()));
   }
   if bound.len()!=adapter.roles.len()||bound.iter().all(|(role,port)|named_role(&port.path,&role.native_path)){continue;}
   out.push(ProducerBundle{adapter:adapter.clone(),producer_id:producer.id.clone(),producer_digest:producer.digest.clone(),bindings:bound,source_qualification:qualification.clone(),producer_output_role_proofs:output_role_proofs});
  }
 }
 Ok(out)
}
pub(super) fn producer_proof(bundle:&ProducerBundle)->Value{
 let mut dependencies=bundle.source_qualification["actualProducerOriginalSourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 for source in std::iter::once(&bundle.adapter.proof).chain(bundle.producer_output_role_proofs.values().flatten()){
  dependencies.extend(source["body"]["actualSourceDisjointOriginalSupportWitnesses"].as_array().into_iter().flatten().flat_map(|w|w["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned));
 }
 seal(json!({
 "schema":"asterion.control.current-complete-source-procedure-role-binding/1",
 "actualReviewedHistoricalInterfaceHypothesis":bundle.adapter.proof,
 "actualProducerOutputBundle":true,"actualProducerCapabilityIdentity":bundle.producer_id,"actualProducerCapsuleDigest":bundle.producer_digest,
 "actualProducerIndependentSourceQualification":bundle.source_qualification,
 "actualAllProducerAndAdapterSourceDependencies":dependencies,
 "actualCompleteCurrentSourceRoleBindings":bundle.bindings.iter().map(|(r,p)|json!({"nativeInputPath":r.native_path,"currentOriginalFieldRole":r.foreign,"actualQualifiedProducerOutputPath":p.path,"actualGuaranteedProducerShape":p.shape,"actualRequiredConsumerShape":r.shape,"actualIndependentProducerOutputRoleWitnesses":bundle.producer_output_role_proofs.get(&r.native_path)})).collect::<Vec<_>>(),
 "actualAllHistoricallyMappedReadRolesPresentInSameCurrentSourceRecord":true,"historicalValuesReused":false,"actualCurrentMeaningRequiresConfirmation":true,"actualCurrentOutcomeEstablished":false,"externalEffectsAuthorized":false
 }))
}
/// Reconstruct the exact proposed complete schema adapter from currently
/// admitted memory, executable and source bytes. A prior confirmation
/// cannot authorize a different value, scope, capability or mapping.
pub(crate) fn validate_current(q:&Value,draft:&Value,c:&AtomicBool)->R<()>{
 let body=&draft["body"];let declared=body["actualCompleteAcquiredRoleTransfers"].as_array().cloned().unwrap_or_default();
 let invoked=body["inputBindings"].as_array().into_iter().flatten().chain(body["links"].as_array().into_iter().flatten()).filter_map(|b|b["actualCompleteAcquiredRoleTransferDigest"].as_str()).collect::<BTreeSet<_>>();
 let targets=body["selectedOriginalGoalScopes"].as_array().filter(|v|!v.is_empty()).map(|v|v.iter().collect::<Vec<_>>()).unwrap_or_else(||vec![&body["selectedGoal"]]);
 let acquired_outputs=targets.into_iter().filter(|r|r["selectionWitness"]["actualAcquiredOutputRoleAssociations"].as_array().is_some_and(|v|!v.is_empty())).collect::<Vec<_>>();
 if declared.is_empty()&&invoked.is_empty()&&acquired_outputs.is_empty(){return Ok(());}
 if body["actualAcquiredRoleTransferMeaningReviewRequired"]!=true||q["reviewedDraftDigest"]!=draft["digest"]{return Err("E_SCOPE: exact proposed current source role interpretation must be reviewed".into());}
 let prior=Knowledge::from(q);
 for target in acquired_outputs{
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: current acquired output role verification".into());}
    let witness=&target["selectionWitness"];if witness["actualOriginalOutputMeaningReviewRequired"]!=true||witness["literalOutputRoleEstablished"]!=false{return Err("E_SCOPE: original acquired output interpretation review changed".into());}
    let node=body["nodes"].as_array().into_iter().flatten().find(|r|r["id"]==target["node"]).ok_or("E_SCOPE: exact current acquired output node absent")?;
    let name=node["capabilityId"].as_str().ok_or("E_SCOPE: acquired output capability identity")?;let capsule=&q["skills"][name];super::super::native_skill::validate_capsule(capsule)?;let cap=super::capability(name,capsule)?;
    if node["capabilityDigest"]!=cap.digest||target["capabilityId"]!=cap.id{return Err("E_INTEGRITY: exact acquired output capability changed".into());}
    let port=cap.outputs.iter().find(|r|target["outputPath"]==r.path&&target["shape"]==r.shape).ok_or("E_SCOPE: exact current acquired output typed role")?;
    let original=q["objective"].as_str().ok_or("E_SCOPE: exact original goal objective")?;
    let role_text=if target["actualOriginalScope"].is_object(){let scope=&target["actualOriginalScope"];let a=usize::try_from(scope["originalSpan"][0].as_u64().ok_or("E_SCOPE: acquired output clause span")?).map_err(|_|"E_SCOPE: acquired output clause span")?;let b=usize::try_from(scope["originalSpan"][1].as_u64().ok_or("E_SCOPE: acquired output clause span")?).map_err(|_|"E_SCOPE: acquired output clause span")?;let raw=original.get(a..b).filter(|v|scope["originalClause"]==*v&&scope["originalClauseSha256"]==sha(v)).ok_or("E_SCOPE: original acquired output clause changed")?;raw}else{original};
    let goal=super::terms(role_text.split(" with {").next().unwrap_or(role_text));let mut union=BTreeSet::new();let fresh=prior.adapters(&cap,q);
    for association in witness["actualAcquiredOutputRoleAssociations"].as_array().into_iter().flatten(){
      if !sealed(association)||!fresh.iter().any(|a|a.proof==*association){return Err("E_SCOPE: independently qualified original output role correspondence unavailable or opposed".into());}
      let b=&association["body"];let mapped=role_map(b);
      if b["actualCurrentCapabilityDigest"]!=cap.digest||b["actualCurrentNativeOutputRole"]!=leaf(&port.path)||!compatible(&port.shape,&mapped["actualIndependentOutputShape"],0){return Err("E_INTEGRITY: acquired output role source changed".into());}
      let role=mapped["actualIndependentOutputRole"].as_str().ok_or("E_SCOPE: exact acquired original output vocabulary")?;let words=super::terms(role);if words.is_empty()||!words.is_subset(&goal){return Err("E_SCOPE: original requested output role changed".into());}union.extend(words);
    }
    let recorded=witness["actualAcquiredOriginalOutputRoleTerms"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if recorded!=union{return Err("E_INTEGRITY: acquired output original role inventory changed".into());}
 }
 if declared.is_empty()&&invoked.is_empty(){return Ok(());}
 let evidence=super::evidence(q,c)?;let mut verified=BTreeSet::new();
 for row in &declared{
  if !sealed(row){return Err("E_INTEGRITY: current acquired interface binding changed".into());}
  let id=row["digest"].as_str().ok_or("E_INTEGRITY: acquired interface transfer identity")?;
  let proof=&row["body"]["actualReviewedHistoricalInterfaceHypothesis"];if !sealed(proof){return Err("E_INTEGRITY: original acquired interface hypothesis changed".into());}
  let node=body["dependencySelectionWitnesses"].as_array().into_iter().flatten().find(|r|r["actualCompleteAcquiredRoleTransfer"]==*row).and_then(|r|r["targetNode"].as_str()).ok_or("E_SCOPE: exact current acquired interface plan node")?;
  let n=body["nodes"].as_array().into_iter().flatten().find(|r|r["id"]==node).ok_or("E_SCOPE: exact current acquired native capability")?;
  let name=n["capabilityId"].as_str().ok_or("E_SCOPE: current acquired native capability identity")?;
  let capsule=&q["skills"][name];super::super::native_skill::validate_capsule(capsule)?;let cap=super::capability(name,capsule)?;
  if n["capabilityDigest"]!=cap.digest||proof["body"]["actualCurrentCapabilityDigest"]!=cap.digest{return Err("E_INTEGRITY: acquired source capability changed".into());}
  let adapters=prior.adapters(&cap,q);
  if row["body"]["actualProducerOutputBundle"]==true{
   let producer_id=row["body"]["actualProducerCapabilityIdentity"].as_str().ok_or("E_SCOPE: acquired producer identity")?;
   let original=body["nodes"].as_array().into_iter().flatten().find(|r|r["capabilityId"]==producer_id&&r["capabilityDigest"]==row["body"]["actualProducerCapsuleDigest"]).ok_or("E_SCOPE: exact currently retained producer node absent")?;
   let producer_node=original["id"].as_str().ok_or("E_SCOPE: exact producer node identity")?;
   let producer_cap=super::capability(producer_id,&q["skills"][producer_id])?;
   let producer_adapters=prior.adapters(&producer_cap,q);
   let matched=producer_bundles(&adapters,&producer_cap,&producer_adapters,q,c)?.into_iter().find(|b|producer_proof(b)==*row).ok_or("E_SCOPE: qualified original producer output role bundle unavailable")?;
   let bound=body["links"].as_array().into_iter().flatten().filter(|b|b["actualCompleteAcquiredRoleTransferDigest"]==id).collect::<Vec<_>>();
   if bound.len()!=matched.bindings.len()||bound.iter().any(|b|b["toNode"]!=node||b["fromNode"]!=producer_node)||matched.bindings.iter().any(|(r,p)|!bound.iter().any(|b|b["toPath"]==r.native_path&&b["fromPath"]==p.path))||
      body["inputBindings"].as_array().into_iter().flatten().any(|b|b["actualCompleteAcquiredRoleTransferDigest"]==id){return Err("E_INTEGRITY: acquired complete producer role mapping was split or changed".into());}
  }else{
   let matched=sources(&adapters,&evidence,c)?.into_iter().find(|b|self::proof(b)==*row).ok_or("E_SCOPE: original independently assessed source correspondence or current complete record unavailable")?;
   let bound=body["inputBindings"].as_array().into_iter().flatten().filter(|b|b["actualCompleteAcquiredRoleTransferDigest"]==id&&b["node"]==node).collect::<Vec<_>>();
   if bound.len()!=matched.bindings.len()||matched.bindings.iter().any(|(r,e)|!bound.iter().any(|b|b["inputPath"]==r.native_path&&b["source"]==ev_ref(e)))||
      body["links"].as_array().into_iter().flatten().any(|b|b["actualCompleteAcquiredRoleTransferDigest"]==id){return Err("E_INTEGRITY: current complete original role mapping was split or changed".into());}
  }
  verified.insert(id);
 }
 if invoked!=verified{return Err("E_SCOPE: unreviewed acquired source role mapping".into());}Ok(())
}
