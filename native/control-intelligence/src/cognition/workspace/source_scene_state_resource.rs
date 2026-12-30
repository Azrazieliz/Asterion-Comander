//! Resource-aware original-source scene output. Optional duplicated proof
//! presentations and learning diagnostics must not erase the canonical
//! scene or imply that an unadmitted region/relationship is absent. If the
//! original core itself exceeds its current lease, preserve a coherent
//! exact source subgraph and explicitly defer unavailable proof scope.
use super::*;
use std::collections::VecDeque;
fn size(v:&Value)->Result<u64,String>{crate::cognition::engineering::resident_bytes(v)}
fn summary(key:&str,v:&Value)->Value{
 let counts=v.as_object().into_iter().flatten().filter_map(|(k,r)|r.as_array().map(|rows|(k.clone(),rows.len()))).collect::<BTreeMap<_,_>>();
 json!({"actualResourceDeferredSourceAnalysis":key,"actualOriginalDeferredAnalysisSchema":v["schema"],"actualOriginalDeferredSourceAnalysisDigest":fingerprint(v),"actualOriginalDeferredSourceAnalysisListCounts":counts,"actualResourceDeferredSourcePresentationNotNegativeEvidence":true,"actualPriorValidatedSourceMemoryNotReplacedByThisDeferredPresentation":true})
}
fn take_map(state:&mut Value,key:&str)->serde_json::Map<String,Value>{state.as_object_mut().and_then(|o|o.remove(key)).and_then(|v|match v{Value::Object(o)=>Some(o),_=>None}).unwrap_or_default()}
fn take_rows(state:&mut Value,key:&str)->Vec<Value>{state.as_object_mut().and_then(|o|o.remove(key)).and_then(|v|match v{Value::Array(a)=>Some(a),_=>None}).unwrap_or_default()}
fn source_ids(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn observation_priority(v:&Value,selected:&BTreeSet<String>)->(bool,usize,usize){
 (v["id"].as_str().is_some_and(|id|selected.contains(id)),v["sourceCues"].as_array().into_iter().flatten().filter(|row|row["text"].as_str().is_some_and(|t|!t.trim().is_empty())).count(),v["sourceAttributes"].as_array().map_or(0,Vec::len))
}
/// Compact only optional presentation payloads whose exact source
/// occurrences/relations remain in the canonical graph. No stale memory or
/// incomplete learned replacement is written for a deferred payload.
pub(super) fn fit(mut state:Value,memory:u64,c:&AtomicBool)->Result<Value,String>{
 let limit=memory/2;if size(&state)?<=limit{return Ok(state);}
 let mut deferred=Vec::<Value>::new();
 // First defer bulky duplicated diagnostics or learning presentations,
 // retaining core actual original source references and native proof.
 let optional=[
  "actualNativeVisualExplanationAssembly","actualNativeMultimodalContextRevision",
  "actualNativeAnchorFreeStructuralAnalogy","actualNativeCrossFormatVisualConceptLearning",
  "actualNativeVisualExperienceConceptLearning","actualNativeAttributedJointVisualLearning",
  "actualNativeRelationalExperienceConceptLearning","actualNativeSourceConceptGraphCoherence",
  "actualNativeSourceMeasuredRuleSemanticAcquisition","actualSameOriginalSourceModelSemanticFusion",
  "actualSameOriginalRasterPanelCorrespondence","actualCrossMediaHierarchicalSourceReferences",
  "actualCrossMediaTopologicalRoleAlignment","actualCrossMediaNativeRelationalProof",
  "actualCrossModalRelationConceptContinuity","actualUnifiedSourceSequenceContext",
  "actualNativeVisualDefinitionGrounding","actualNativeVisualOrganization",
  "actualNativeOriginalSceneOrderConstraintModel",
 ];
 let mut measured=optional.iter().filter(|key|state[**key].is_object()||state[**key].is_array()).map(|key|Ok((*key,size(&state[*key])?))).collect::<Result<Vec<_>,String>>()?;
 measured.sort_by_key(|(_,bytes)|std::cmp::Reverse(*bytes));
 let mut current=size(&state)?;
 for (key,bytes) in measured{stop(c)?;if current<=limit{break;}if bytes==0{continue;}
  let Some(v)=state.as_object_mut().and_then(|m|m.remove(key))else{continue;};let item=summary(key,&v);current=current.saturating_sub(bytes).saturating_add(size(&item)?);deferred.push(item);
 }
 if !deferred.is_empty(){state["actualResourceDeferredOptionalSourceAnalyses"]=json!(deferred);}
 if size(&state)?<=limit{return Ok(state);}
 // Retain a coherent original-source subgraph when even its core does not
 // fit. Exact role evidence is selected across original source scopes with
 // current actual objective focus and original source role cues first.
 // Conditional higher-order/world proofs that need omitted evidence are
 // deliberately not reused as complete proof over this smaller subgraph.
 let old_selected=source_ids(&state["objectiveInterpretation"]["selectedOccurrenceIds"]);let roots=state["actualSourceRoots"].clone();let candidate=state["candidateProjectionOnly"]==true;let candidate_count=state["actualCandidateSourceFactIdentityCount"].clone();
 let old_relation_deferred=state["actualDeferredSourceRelationCount"].as_u64().unwrap_or(0);let old_role_deferred=state["actualDeferredSourceRoleConceptCount"].as_u64().unwrap_or(0);
 let source_admission=state["actualAdaptiveOriginalSourceAdmission"].clone();
 let mut occurrences=take_map(&mut state,"occurrences");let mut relations=take_map(&mut state,"relations");let mut concepts=take_rows(&mut state,"conceptCandidates");let mut hypotheses=take_rows(&mut state,"semanticHypotheses");let contexts=take_rows(&mut state,"actualNativeOriginalUnlocalizedSourceNodeContexts");
 let totals=(occurrences.len(),relations.len(),concepts.len(),hypotheses.len(),contexts.len());
 // Dropping the other state bodies frees their actual resident duplicate
 // memory before building an independent partial canonical source output.
 drop(state);
 let mut scopes=BTreeMap::<String,Vec<String>>::new();for(id,o)in &occurrences{stop(c)?;scopes.entry(fingerprint(&o["scope"])).or_default().push(id.clone());}
 let mut queue=VecDeque::new();for(_,mut ids)in scopes{ids.sort_by_key(|id|std::cmp::Reverse(observation_priority(&occurrences[id],&old_selected)));queue.push_back(VecDeque::from(ids));}
 let mut original_occurrences=serde_json::Map::new();let mut original_relations=serde_json::Map::new();let mut role_ids=BTreeSet::<String>::new();let mut relation_ids=BTreeSet::<String>::new();let mut saved_concepts=Vec::new();let mut saved_hypotheses=Vec::new();let mut saved_contexts=Vec::new();let mut deferred_attrs=0usize;
 let mut used=0u64;let occurrence_budget=limit*3/5;let relation_budget=limit*4/5;
 while let Some(mut rows)=queue.pop_front(){stop(c)?;let Some(id)=rows.pop_front()else{continue;};let Some(mut o)=occurrences.remove(&id)else{continue;};
  let attrs=take_rows(&mut o,"sourceAttributes");o["sourceAttributes"]=json!([]);let core=size(&o)?.saturating_add(384);
  if used.saturating_add(core)<=occurrence_budget{
   used+=core;let mut admitted=Vec::new();for a in attrs{stop(c)?;let cost=size(&a)?.saturating_add(96);if used.saturating_add(cost)<=occurrence_budget{used+=cost;admitted.push(a);}else{deferred_attrs+=1;}}
   o["sourceAttributes"]=json!(admitted);role_ids.insert(id.clone());original_occurrences.insert(id,o);
  }else{deferred_attrs=deferred_attrs.saturating_add(attrs.len());}
  if !rows.is_empty(){queue.push_back(rows);}
 }
 // Preserve each exact original relation with its complete original
 // witness. A conditional raw arrow/link must never survive after its
 // evidence body has been removed.
 let mut order=relations.keys().filter(|id|{let r=&relations[*id];r["from"].as_str().is_some_and(|x|role_ids.contains(x))&&r["to"].as_str().is_some_and(|x|role_ids.contains(x))}).cloned().collect::<Vec<_>>();
 order.sort_by_key(|id|{let r=&relations[id];std::cmp::Reverse((r["from"].as_str().is_some_and(|x|old_selected.contains(x))||r["to"].as_str().is_some_and(|x|old_selected.contains(x)),matches!(r["relation"].as_str(),Some("sourceConnection"|"sourcePart"|"eventParticipation"|"semanticProposition")),r["status"]=="measured"))});
 for id in order{stop(c)?;let Some(r)=relations.remove(&id)else{continue;};let cost=size(&r)?.saturating_add(192);if used.saturating_add(cost)>relation_budget{continue;}used+=cost;relation_ids.insert(id.clone());original_relations.insert(id,r);}
 // Role descriptions and source-attributed semantic hypotheses may remain
 // conditional even though the entire joint world was not reconstructed.
 concepts.sort_by_key(|v|std::cmp::Reverse(v["occurrence"].as_str().is_some_and(|x|old_selected.contains(x))));
 let residual=limit*9/10;
 for role in concepts{stop(c)?;if !role["occurrence"].as_str().is_some_and(|x|role_ids.contains(x)){continue;}let cost=size(&role)?.saturating_add(128);if used.saturating_add(cost)>residual{continue;}used+=cost;saved_concepts.push(role);}
 hypotheses.sort_by_key(|h|std::cmp::Reverse((h["status"]=="attributed",h["subjects"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|x|old_selected.contains(*x)).count())));
 for h in hypotheses{stop(c)?;let subjects=source_ids(&h["subjects"]);if subjects.is_empty()||!subjects.is_subset(&role_ids){continue;}let dependencies=["supportRelations","counterRelations","conditionalReferenceRelations","modelSourceEvidenceRelations"].into_iter().flat_map(|key|source_ids(&h[key])).collect::<BTreeSet<_>>();if !dependencies.is_subset(&relation_ids){continue;}let cost=size(&h)?.saturating_add(128);if used.saturating_add(cost)>residual{continue;}used+=cost;saved_hypotheses.push(h);}
 for mut context in contexts{stop(c)?;let related=source_ids(&context["relatedOriginalProjectedOccurrenceIds"]).intersection(&role_ids).cloned().collect::<BTreeSet<_>>();context["relatedOriginalProjectedOccurrenceIds"]=json!(related);let cost=size(&context)?.saturating_add(128);if used.saturating_add(cost)>residual{continue;}used+=cost;saved_contexts.push(context);}
 let selected=old_selected.intersection(&role_ids).cloned().collect::<BTreeSet<_>>();
 let dropped_relations=totals.1.saturating_sub(original_relations.len())as u64;let dropped_concepts=totals.2.saturating_sub(saved_concepts.len())as u64;
 let mut original_source_admission=json!({"schema":"asterion.control.resource-partial-original-scene-admission/1","actualCanonicalSceneProjectionResourceIncomplete":true,"actualOriginalOccurrenceInventoryCount":totals.0,"actualRetainedOriginalOccurrenceCount":original_occurrences.len(),"actualDeferredOriginalOccurrenceCount":totals.0.saturating_sub(original_occurrences.len()),"actualResourceDeferredExactSourceAttributeBodyCount":deferred_attrs,"actualResourceDeferredOriginalRelationCount":dropped_relations,"actualResourceDeferredOriginalConceptCount":dropped_concepts,"actualResourceDeferredOriginalSemanticHypothesisCount":totals.3.saturating_sub(saved_hypotheses.len()),"actualResourceDeferredOriginalUnlocalizedContextCount":totals.4.saturating_sub(saved_contexts.len()),"unadmittedOriginalSourceObservationsNotNegativeEvidence":true,"continuationRequiresCurrentOriginalSourceRevalidation":true});
 // The earlier admission receipt may contain a large deferred inventory;
 // preserve its digest and aggregate metadata, not another complete body.
 original_source_admission["actualPriorExactSourceAdmissionDigest"]=json!(fingerprint(&source_admission));
 Ok(json!({"schema":"asterion.control.native-unified-perceptual-scene/1","candidateProjectionOnly":candidate,"actualCandidateOriginalSourceOnly":candidate,"existingHostSourceReviewRequiredBeforeSharedGoalDialogueAdmission":candidate,"actualCandidateSourceFactIdentityCount":candidate_count,"actualSourceRoots":roots,"occurrences":original_occurrences,"relations":original_relations,"conceptCandidates":saved_concepts,"semanticHypotheses":saved_hypotheses,"actualNativeOriginalUnlocalizedSourceNodeContexts":saved_contexts,"actualAdaptiveOriginalSourceAdmission":original_source_admission,"actualDeferredSourceRelationCount":old_relation_deferred.saturating_add(dropped_relations).saturating_add(usize::from(totals.0>role_ids.len())as u64),"actualDeferredSourceRoleConceptCount":old_role_deferred.saturating_add(dropped_concepts),"objectiveInterpretation":{"selectedOccurrenceIds":selected,"actualOriginalSourceScopeResourceIncomplete":true},"actualOriginalSourceSceneResourceProjectionIncomplete":true,"actualWholeSceneWorldInferenceDeferredForOriginalScopeCompleteness":true,"actualResourceDeferredOptionalSourceAnalyses":deferred,"sourceScopePreserved":true,"physicalIdentityOrCauseNotEstablished":true,"newCaptureOrExecutionAuthorized":false}))
}
