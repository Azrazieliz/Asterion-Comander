//! Exact independently source-attributed object and functional role
//! propositions for the shared native visual property learner. This opens
//! the existing measured-feature acquisition path to source semantics even
//! when no dense visual class label/crop enrollment exists. A projected
//! role's own recognition hypothesis cannot supervise its semantic class.
use super::*;
use crate::cognition::semantic::Atom;

pub(super) struct Claim{pub target:Target,pub role:String,pub negative:bool,pub digest:String,pub refs:Vec<SourceRef>,pub owner_sources:BTreeSet<String>}
fn observed_name(c:&Cue,n:&str)->bool{
 matches!(c.authority.as_str(),"exact-selected-serialized-source-text"|"attributed-original-document-text"|"original-document-text-geometry")
 &&token(&c.text).join(" ")==token(n).join(" ")&&!c.source_facts.is_empty()
}
fn exact_name(scene:&Scene,id:&str,name:&str,refs:&[SourceRef])->bool{
 let Some(o)=scene.occurrences.get(id)else{return false;};
 if o.source_cues.iter().any(|c|observed_name(c,name)&&c.source_facts.iter().all(|r|refs.contains(r))){return true;}
 // An independently printed label and its actual structural attachment may
 // name the projected target. A prior learned class or guessed OCR text
 // never becomes its own independent class supervision.
 for c in scene.concepts.iter().filter(|c|c.occurrence==id&&c.authority=="conditional-original-text-and-structural-region-association"&&c.qualified_prior_reference.is_none()&&token(&c.phrase).join(" ")==token(name).join(" ")&&c.source_facts.iter().all(|r|refs.contains(r))){
  for r in scene.relations.values().filter(|r|r.from==id||r.to==id){let other=if r.from==id{&r.to}else{&r.from};let Some(t)=scene.occurrences.get(other)else{continue;};if o.scope!=t.scope||!r.source_facts.iter().all(|x|c.source_facts.contains(x)){continue;}
   if t.source_cues.iter().any(|q|observed_name(q,name)&&q.source_facts.iter().all(|x|c.source_facts.contains(x)))&&source_unified_scene_reasoning::structural_role_context_authority(scene,r).is_some(){return true;}
  }
 }
 false
}
fn original_edge(scene:&Scene,id:&str)->bool{
 let Some(r)=scene.relations.get(id)else{return false;};if r.source_facts.is_empty(){return false;}
 observed_relation_meaning(scene,r).is_some_and(|x|!x.cross_scope)
 ||source_unified_scene_reasoning::structural_role_context_authority(scene,r).is_some()
 ||r.status==Status::Attributed&&r.derivation.is_empty()&&r.source_relation=="source-attributed-native-prose-relation"&&r.source_attributes.iter().any(|v|v["actualNativeRoleExtractionSharedAcrossRetainedInterpretations"]==true&&v["actualSourceStatementConditionalOrModal"]==false)
}
fn independent_mapping(scene:&Scene,id:&str,visiting:&mut BTreeSet<String>,memo:&mut BTreeMap<String,bool>,work:&mut u64,c:&AtomicBool)->Result<Option<bool>,String>{
 stop(c)?;if let Some(v)=memo.get(id){return Ok(Some(*v));}if *work==0{return Ok(None);}*work-=1;if !visiting.insert(id.into()){return Ok(Some(false));}
 let result=(||->Result<Option<bool>,String>{
  let Some(r)=scene.relations.get(id)else{return Ok(Some(false));};if r.relation!=RelationKind::RoleRecurrence||r.status!=Status::Conditional||r.source_facts.is_empty(){return Ok(Some(false));}
  let(Some(a),Some(b))=(scene.occurrences.get(&r.from),scene.occurrences.get(&r.to))else{return Ok(Some(false));};if a.scope==b.scope||a.source_root==b.source_root{return Ok(Some(false));}
  if matches!(r.source_relation.as_str(),"source-conditional-cross-media-hierarchical-role-reference"|"source-conditional-cross-media-name-reference"){
   let Some(w)=r.source_attributes.iter().find(|x|x["conditionalMutuallyLeadingNameReference"]==true&&x["conditionalHierarchicallyCorroboratedCrossSourceReference"]==true&&x["actualCompleteCandidateScopeComparison"]==true&&x["actualConflictingLocalRelationPairs"].as_array().is_some_and(Vec::is_empty))else{return Ok(Some(false));};
   // Exact original source identifiers have different semantics from
   // case-folded natural language cues. Reopen current source identifier
   // attachment and signed relation proofs before the existing independent
   // supervision gates. A provisional role reference alone is not training
   // authority and cannot weaken any of the earlier learning evidence.
   if w["actualOpaqueOriginalRoleIdentifierReference"]==true&&(!source_cross_media_structure::current_identifier_reference(scene,r,w)||
       !w["actualIndependentOriginalHierarchicalContextPathAlignments"].as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|row|row["actualUniqueConditionalContextAnchorCorrespondence"]==true&&row["actualOriginalContextPathAgreement"]==true&&source_cross_media_structure::current_context_relation_comparison(scene,r,row)))){return Ok(Some(false));}
   let(Some(name),Some(anchors),Some(pairs))=(w["actualSharedNormalizedSourceName"].as_str(),w["actualIndependentSourceNameAnchors"].as_array().filter(|x|x.len()==2),w["actualCorroboratingLocalRelationPairs"].as_array())else{return Ok(Some(false));};
   let valid_names=anchors.iter().all(|v|v.as_str().is_some_and(|id|exact_name(scene,id,name,&r.source_facts)));
   let valid_pairs=!pairs.is_empty()&&pairs.iter().all(|x|x.as_array().filter(|x|x.len()==2).is_some_and(|x|x.iter().all(|id|id.as_str().is_some_and(|id|original_edge(scene,id)))));
   return Ok(Some(valid_names&&valid_pairs));
  }
  if r.source_relation!="source-conditional-cross-media-relational-reference"{return Ok(Some(false));}
  let Some(w)=r.source_attributes.iter().find(|w|w["conditionalMutuallyLeadingStructuralReference"]==true&&w["actualCompleteCandidateScopeComparison"]==true)else{return Ok(Some(false));};
  let(Some(base),Some(links))=(w["actualRequiredAnchorRoleReferenceIds"].as_array(),w["actualSourceStructuralNeighborhoodComparisons"].as_array())else{return Ok(Some(false));};
  if base.is_empty()||links.is_empty()||!links.iter().all(|x|x["conditionalPresentationStructureAnalogyOnly"]==false&&["actualFirstSourceNeighborRelationId","actualSecondSourceNeighborRelationId"].iter().all(|k|x[*k].as_str().is_some_and(|id|original_edge(scene,id)))){return Ok(Some(false));}
  for x in base{let Some(k)=x.as_str()else{return Ok(Some(false));};match independent_mapping(scene,k,visiting,memo,work,c)?{Some(true)=>{},false_or_deferred=>return Ok(false_or_deferred)}}
  Ok(Some(true))
 })();visiting.remove(id);if let Ok(Some(v))=&result{memo.insert(id.into(),*v);}result
}
fn typed_target(p:&str,arity:u64,literal:Option<&str>)->Option<Target>{
 // The native type and instance_of predicates are already one schema in
 // common scene reasoning. All other functional/property meanings retain
 // their exact original typed predicate and argument form.
 let predicate=if p=="type"{"instance_of"}else{p};
 let literal=if arity==1{predicate}else if arity==2{literal?}else{return None;};
 let a=Atom{predicate:predicate.into(),arguments:if arity==1{vec![json!("source-typed-role")]}else{vec![json!("source-typed-role"),json!(literal)]},negative:false};if a.validate(true).is_err(){return None;}property(predicate,arity,literal)
}
fn original_role(o:&Occurrence)->bool{o.normalized_bounds.is_some()&&!source_role_identity::original_prose_content(o)&&matches!(&o.scope,Scope::Raster{..}|Scope::Artifact{..})&&!o.source_cues.iter().any(|q|source_role_identity::cue_can_name(o,q)&&(matches!(q.authority.as_str(),"exact-selected-serialized-source-text"|"attributed-original-document-text"|"original-document-text-geometry")||q.authority.contains("ocr-hypothesis")))}
pub(super) fn acquire(scene:&Scene,s:&Interaction,live:&Live<'_>,profiles:&BTreeMap<String,source_native_composition_features::Profile>,work:&mut u64,c:&AtomicBool)->Result<(Vec<Claim>,usize),String>{
 let mut out=Vec::new();let mut deferred=0usize;let mut memo=BTreeMap::new();
 for id in profiles.keys(){stop(c)?;let Some(o)=scene.occurrences.get(id).filter(|o|original_role(o))else{continue;};for w in o.source_attributes.iter().filter_map(|a|a.get("actualSourceAttributedNativePropertyContext")){stop(c)?;if *work==0{deferred+=1;break;}*work-=1;
  if w["actualCurrentSourcePropertyRoleOccurrenceId"]!=id.as_str()||w["actualCurrentSourcePropertyRoleScope"]!=json!(o.scope)||w["actualSourceStatementConditionalOrModal"]!=false||w["actualOriginalSourceStatementNotObservedTargetClassOrProperty"]!=true{continue;}
  let(Some(rid),Some(subject),Some(p),Some(n))=(w["actualOriginalSourceClassOrPropertyClaimRelationId"].as_str(),w["actualOriginalAttributedSourceSubjectOccurrenceId"].as_str(),w["actualSourceAttributedNativePredicate"].as_str(),w["actualSourceAttributedNativePropertyArity"].as_u64())else{continue;};
  let Some(r)=scene.relations.get(rid).filter(|r|r.source_relation=="source-attributed-native-prose-property"&&r.status==Status::Attributed&&r.from==subject)else{continue;};
  let Some(original)=r.source_attributes.iter().find(|a|**a==w["actualOriginalAttributedSourceStatement"]&&a["actualNativeSourcePredicate"]==p&&a["actualNativeSourcePropertyArity"]==n&&a["actualNativeRoleExtractionSharedAcrossRetainedInterpretations"]==true&&a["actualSourceStatementConditionalOrModal"]==false&&a["actualNativeSourceNegativePolarity"]==w["actualSourceAttributedNativeNegativePolarity"]&&a["actualNativeSourcePropertyLiteral"]==w["actualSourceAttributedNativeClassOrRoleLiteral"])else{continue;};
  let Some(t)=typed_target(p,n,original["actualNativeSourcePropertyLiteral"].as_str())else{continue;};
  let Ok(refs)=serde_json::from_value::<Vec<SourceRef>>(w["actualOriginalSourcePropertyFactReferences"].clone())else{continue;};if !r.source_facts.iter().all(|x|refs.contains(x))||!o.source_facts.iter().all(|x|refs.contains(x))||!refs.iter().all(|x|live.valid(x)){continue;}
  let Some(deps)=w["actualRequiredCrossSourceRoleReferenceRelations"].as_array()else{continue;};let(mut mapped,mut valid)=(subject.to_owned(),true);
  for x in deps{let Some(rid)=x.as_str()else{valid=false;break;};let Some(link)=scene.relations.get(rid)else{valid=false;break;};if !link.source_facts.iter().all(|x|refs.contains(x)){valid=false;break;}let next=if link.from==mapped{&link.to}else if link.to==mapped{&link.from}else{valid=false;break;};match independent_mapping(scene,rid,&mut BTreeSet::new(),&mut memo,work,c)?{Some(true)=>mapped=next.clone(),Some(false)=>{valid=false;break;},None=>{deferred+=1;valid=false;break;}}}
  if !valid||mapped!=*id{continue;}out.push(Claim{target:t,role:id.clone(),negative:original["actualNativeSourceNegativePolarity"]==true,digest:fingerprint(&(rid,original,subject,id,deps,&refs)),refs,owner_sources:BTreeSet::new()});
 }}
 for r in source_scene_owner_roles::validated_revision_rows(s){stop(c)?;if *work==0{deferred+=1;break;}*work-=1;
  let(Some(id),Some(src),Some(d))=(r["actualOriginalSourceOccurrenceId"].as_str(),r["actualOriginalOwnerUtteranceSource"].as_str(),r["actualSourceRoleCorrectionId"].as_str())else{continue;};if !profiles.contains_key(id)||!valid_pin(d){continue;}
  let Some(o)=scene.occurrences.get(id).filter(|o|original_role(o))else{continue;};if r["actualExactOriginalSourceOccurrenceDigest"]!=fingerprint(&json!([o.source_root,o.source_node,o.scope,o.source_facts,o.normalized_bounds,o.source_interval]))||r["actualSourceRoleReferenceWasUniqueWithinAdmittedContext"]!=true{continue;}
  let Ok(a)=serde_json::from_value::<Atom>(r["actualOriginalNativeSourceRoleAtom"].clone())else{continue;};if a.validate(false).is_err()||a.negative!=(r["actualOwnerAttributedRoleNegativePolarity"]==true){continue;}
  let arity=a.arguments.len()as u64;let Some(t)=typed_target(&a.predicate,arity,a.arguments.get(1).and_then(Value::as_str))else{continue;};
  let Ok(mut refs)=serde_json::from_value::<Vec<SourceRef>>(r["actualExactOriginalSourceFactReferences"].clone())else{continue;};
  let support=r["actualIndependentOriginalSourceStructureWitnesses"].as_array().into_iter().flatten().flat_map(|x|x["actualIndependentSourceStructureFactReferences"].as_array().into_iter().flatten()).filter_map(|x|serde_json::from_value::<SourceRef>(x.clone()).ok()).collect::<Vec<_>>();
  if support.is_empty()||!support.iter().all(|x|live.valid(x)){continue;}refs.extend(support);let refs=proof(refs);if !o.source_facts.iter().all(|x|refs.contains(x))||!refs.iter().all(|x|live.valid(x)){continue;}
  out.push(Claim{target:t,role:id.into(),negative:a.negative,digest:d.into(),refs,owner_sources:BTreeSet::from([src.into()])});
 }
 Ok((out,deferred))
}
