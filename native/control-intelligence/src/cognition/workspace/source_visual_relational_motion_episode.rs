//! Deliver exact original sampled relative-motion evidence through an
//! ordinary original episode question. Current role references select
//! matching source trajectories, not the first observed motion.
use super::*;

pub(super) fn available(scene:&Value,cl:&Clause)->bool{
 if cl.negative{return false;}
 let temporal=source_episode_intent(cl)||cl.qualified.contains_key(&Need::Compare)||cl.native["atoms"].as_array().into_iter().flatten().filter_map(|a|a["predicate"].as_str()).any(|p|p.starts_with("source_original_role_pair_")||p=="source_original_projected_role_formation_relative_motion"||p=="source_original_role_relative_motion_with_observed_relation_transition");
 temporal&&scene["actualSourceConditionedHigherOrderReasoning"]["actualNativeOriginalSourceMultiviewStateTrajectory"]["actualConditionalMultiviewSourceStateTrajectoryWorlds"].as_array().into_iter().flatten().any(|w|w["actualNativeOriginalRelationalKinematics"]["actualOriginalRelativeRoleKinematicTransitions"].as_array().is_some_and(|r|!r.is_empty()))
}
pub(super) fn answer(s:&Interaction,scene:&Value,cl:&Clause,contract:&Value,grant:&Value,c:&AtomicBool)->Result<Option<(Value,String)>,String>{
 if !available(scene,cl)||s.text.get(cl.start..cl.end)!=Some(cl.text.as_str()){return Ok(None);}
 let state=&scene["actualSourceConditionedHigherOrderReasoning"]["actualNativeOriginalSourceMultiviewStateTrajectory"];let live=s.evidence.roots().map(str::to_owned).collect::<BTreeSet<_>>();
 let mut focus=source_visual_explanatory_context::explicit_refs(scene,cl);for (_,rows)in source_visual_explanatory_context::exact_deictic_reference_candidates(s,scene,cl,contract){for(id,p)in rows{focus.entry(id).or_default().push(p);}}
 for a in cl.native["atoms"].as_array().into_iter().flatten(){for id in a["arguments"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|id|exact(&scene["occurrences"][*id],&live)){focus.entry(id.into()).or_default().push(json!({"actualOriginalNativeSourceAtom":a,"actualExactOriginalSourceOccurrenceId":id}));}}
 // Source-role references from the actual original native grammatical
 // participant record remain distinct. When several requested role
 // domains were independently acquired, a two-role relative answer must
 // cover them jointly rather than answering a nearby unrelated pair.
 let mut requested_domains=Vec::<BTreeSet<String>>::new();
 for participant in cl.native["sourceRoleParticipants"].as_array().into_iter().flatten(){
    let Some(term)=participant["entity"].as_str().filter(|v|!v.is_empty())else{continue;};
    let mut domain=BTreeSet::new();
    for(id,rows)in &focus{
        let mut stack=rows.iter().collect::<Vec<_>>();while let Some(v)=stack.pop(){
            if v["actualOriginalNativeRole"]["actualNativeArgumentSourceText"]==term||v["actualOriginalNativeRole"]["originalText"]==term||v["actualExactOriginalSourceOccurrenceId"]==term{domain.insert(id.clone());break;}
            match v{Value::Array(a)=>stack.extend(a),Value::Object(o)=>stack.extend(o.values()),_=>{}}
        }
    }
    if !domain.is_empty()&&!requested_domains.contains(&domain){requested_domains.push(domain);}
 }
 let mut original=BTreeMap::<(&str,&str),&Fact>::new();for(root,rows)in s.evidence.original_visual_facts(){for f in rows{if !f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root{original.insert((root,f.id.as_str()),f);}}}
 let docs=s.evidence.selected_document_witnesses()?;let mut digests=BTreeMap::<String,bool>::new();
 let mut valid_refs=|refs:&Value|refs.as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|r|{
    let key=hash(r);if let Some(v)=digests.get(&key){return *v;}
    let accepted=if let Some(root)=r["sourceRoot"].as_str().filter(|root|live.contains(*root)){
        if let(Some(id),Some(d))=(r["sourceFactId"].as_str(),r["sourceFactDigest"].as_str()){original.get(&(root,id)).is_some_and(|f|asterion_store::persistence::hash(&serde_json::to_vec(f).unwrap_or_default())==d)}
        else if let(Some(pin),Some(scope),Some(a),Some(b),Some(d))=(r["sourceArtifactSha256"].as_str(),r["sourceSelectedScopeDigest"].as_str(),r["sourceByteSpan"][0].as_u64().and_then(|v|usize::try_from(v).ok()),r["sourceByteSpan"][1].as_u64().and_then(|v|usize::try_from(v).ok()),r["sourceByteSpanDigest"].as_str()){a<b&&docs.iter().any(|(x,p,k,t)|*x==root&&*p==pin&&k==scope&&t.get(a..b).is_some_and(|text|asterion_store::persistence::hash(text.as_bytes())==d))}
        else{false}
    }else{false};digests.insert(key,accepted);accepted
 }));
 let selected_worlds=scene["actualJointSceneInference"]["actualCompetingWholeSceneInterpretations"].as_array().into_iter().flatten().filter_map(|w|w["conditionalSceneInterpretationId"].as_str()).collect::<BTreeSet<_>>();
 let mut work=grant["work"].as_u64().unwrap_or(10000)/3;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;let mut bytes=0u64;let mut deferred=false;
 let mut rows=vec![];let mut lines=vec![];let mut occ=BTreeSet::<String>::new();let mut rels=BTreeSet::<String>::new();let mut seen=BTreeSet::new();
 for w in state["actualConditionalMultiviewSourceStateTrajectoryWorlds"].as_array().into_iter().flatten(){let Some(wid)=w["actualConditionalSceneInterpretationId"].as_str().filter(|w|selected_worlds.contains(*w)||selected_worlds.is_empty()&&*w=="measured-source-only")else{continue;};
    let relative=&w["actualNativeOriginalRelationalKinematics"];if relative["schema"]!="asterion.control.native-original-relational-kinematics/1"||relative["actualConditionalSceneInterpretationId"]!=wid{continue;}
    deferred|=relative["actualOriginalRelativeKinematicsInventoryCompleteWithinGrant"]!=true;
    for r in relative["actualOriginalRelativeRoleKinematicTransitions"].as_array().into_iter().flatten(){
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: current original source relative episode answer".into());}if work==0{deferred=true;break;}work-=1;
        if r["actualConditionalSceneInterpretationId"]!=wid||r["actualNoPhysicalIdentityContactCouplingOrCauseEstablished"]!=true{continue;}
        let a=&r["actualEarlierOriginalRelativeRoleSample"];let b=&r["actualLaterOriginalRelativeRoleSample"];
        let early=a["actualOriginalSourceRoleOccurrenceGroups"].as_array().into_iter().flatten().map(strings).collect::<Vec<_>>();let late=b["actualOriginalSourceRoleOccurrenceGroups"].as_array().into_iter().flatten().map(strings).collect::<Vec<_>>();
        if early.len()!=2||late.len()!=2||early.iter().chain(&late).any(BTreeSet::is_empty)||!early[0].is_disjoint(&early[1])||!late[0].is_disjoint(&late[1]){continue;}
        let ids=early.iter().chain(&late).flatten().cloned().collect::<BTreeSet<_>>();
        if ids.iter().any(|id|!exact(&scene["occurrences"][id],&live)){continue;}
        let matched=ids.iter().filter(|id|focus.contains_key(*id)).cloned().collect::<BTreeSet<_>>();
        if !focus.is_empty()&&matched.is_empty(){continue;}if requested_domains.len()>1&&requested_domains.iter().any(|d|ids.is_disjoint(d)){continue;}
        if !valid_refs(&r["actualOriginalSourceFactReferences"]){continue;}
        let original_relations=strings(&r["actualOriginalSourceRoleRecurrenceRelationIds"]);if original_relations.iter().any(|id|relation(scene,id,&live).is_none()){continue;}
        let id=r["actualConditionalOriginalRelativeMotionTransitionId"].as_str().unwrap_or("");if id.is_empty()||!seen.insert((wid.to_owned(),id.to_owned())){continue;}
        let conflicting=state["actualCompetingOriginalRelationalKinematicsAlternatives"].as_array().into_iter().flatten().any(|v|v["actualCompetingCurrentSourceWorldRelativeMotionAlternatives"].as_array().is_some_and(|a|a.iter().any(|p|p["actualOriginalRelativeMotionTransitionId"]==id)));
        let name=|i:usize|{let ids=early[i].iter().chain(&late[i]).cloned().collect::<BTreeSet<_>>();let labels=ids.iter().map(|id|source_visual_explanatory_context::name(scene,id)).collect::<BTreeSet<_>>();format!("{} (original observations {})",labels.into_iter().collect::<Vec<_>>().join(" / "),ids.iter().map(|id|id.chars().take(10).collect::<String>()).collect::<Vec<_>>().join(", "))};
        let mut parts=vec![];
        if r["actualBothOriginalRolesHaveCommonProjectedDisplacementStrongerThanDifferentialMotion"]==true{parts.push("Both guarded projected role movements exceeded their differential displacement, supporting common projected movement.".to_owned());}
        match r["actualGuardedOriginalRelativeProjectedSeparationState"].as_str(){Some("guarded-projected-relative-separation-decreased")=>parts.push("Their guarded original image-projected center separation decreased.".into()),Some("guarded-projected-relative-separation-increased")=>parts.push("Their guarded projected separation increased.".into()),_=>{}}
        let box_states=&r["actualOriginalRelativeProjectedBoxOverlapTransition"];if box_states[0]!=box_states[1]&&!box_states.as_array().into_iter().flatten().any(|v|v=="projected-box-overlap-unresolved-within-guard"){parts.push(format!("Their estimated projected region relationship changed from {} to {}; physical contact is not established.",box_states[0].as_str().unwrap_or("unknown"),box_states[1].as_str().unwrap_or("unknown")));}
        let model_rows=r["actualCompetingIndependentlyHeldOriginalRelativeMotionModels"].as_array().into_iter().flatten().filter(|m|m["actualHeldOriginalRelativeSampleGuardCompatible"]==true).collect::<Vec<_>>();let models=model_rows.iter().filter_map(|m|m["actualConditionalRelativeSourceMotionModel"].as_str().map(|p|format!("{}: {}",p.replace('-'," "),if m["actualObservedLaterRelativeSourceGuardCompatible"]==true{"compatible with later observation"}else{"opposed by later observation"}))).collect::<Vec<_>>();
        if !models.is_empty(){parts.push(format!("Earlier independently held original relative source models: {}.",models.join("; ")));}
        let contexts=&r["actualEarlierAndLaterQualifiedOriginalPairObserverRelationContexts"];let context_labels=|v:&Value|v.as_array().into_iter().flatten().filter_map(|r|r["actualIndependentlyQualifiedSourceObserverRelationPredicate"].as_str()).collect::<Vec<_>>().join(" / ");
        let(c1,c2)=(context_labels(&contexts[0]),context_labels(&contexts[1]));if !c1.is_empty()&&!c2.is_empty()&&c1!=c2{parts.push(format!("The separately qualified original observer relations changed from {} to {}.",c1.replace('_'," "),c2.replace('_'," ")));}
        match r["actualOriginalRelativeRegistrationComparisonState"].as_str(){Some("relative-change-compatible-with-at-least-one-retained-registration")=>parts.push("An independently supported shared image-plane transform remains compatible with that relative movement.".into()),Some("relative-change-not-explained-by-retained-registrations-within-observed-residual-guards")=>parts.push("The retained shared registration alternatives do not explain the relative change within their actual reserved-observation residual guards.".into()),_=>{}}
        if parts.is_empty(){continue;}if conflicting{parts.push("Competing original role mappings or relative event interpretations remain.".into());}
        let text=format!("Original samples {} to {}, conditionally corresponding roles {} and {}: {}",a["actualOriginalSameSourceSampleOrdinal"],b["actualOriginalSameSourceSampleOrdinal"],name(0),name(1),parts.join(" "));
        let witness=json!({"actualOriginalSourceRelativeRoleMotionTransition":r,"actualExactRelativeEpisodeClauseReferenceWitnesses":matched.iter().map(|id|(id,&focus[id])).collect::<BTreeMap<_,_>>(),"actualOriginalSourceOccurrenceIds":ids,"actualResourceOriginalRelativeMotionWorldAlternativeRetained":conflicting,"actualOriginalSourceWorld":wid,"actualNoPhysicalCauseOrInteractionEstablished":true});
        let cost=crate::cognition::engineering::resident_bytes(&witness)?.saturating_mul(2).saturating_add(text.len()as u64*2);if bytes.saturating_add(cost)>memory{deferred=true;continue;}bytes+=cost;occ.extend(ids);rels.extend(original_relations);for p in contexts.as_array().into_iter().flatten().flat_map(|x|x.as_array().into_iter().flatten()){if let Some(rid)=p["actualOriginalSourceRelationId"].as_str().filter(|x|relation(scene,x,&live).is_some()){rels.insert(rid.into());}}
        rows.push(witness);lines.push(text);
    }
    for g in relative["actualOriginalProjectedRelationalFormationCandidates"].as_array().into_iter().flatten(){if work==0{deferred=true;break;}work-=1;
        if g["actualAllFormationRolePairsIndependentlySupportedWithinSameOriginalSamplePair"]!=true||!valid_refs(&g["actualOriginalSourceFactReferences"]){continue;}
        let ids=g["actualOriginalSourceProjectedFormationRoleSamples"].as_array().into_iter().flatten().flat_map(|r|strings(&r["actualEarlierOriginalRoleOccurrenceGroup"]).into_iter().chain(strings(&r["actualLaterOriginalRoleOccurrenceGroup"]))).collect::<BTreeSet<_>>();if ids.is_empty()||ids.iter().any(|id|!exact(&scene["occurrences"][id],&live))||!focus.is_empty()&&!ids.iter().any(|id|focus.contains_key(id))||requested_domains.len()>1&&requested_domains.iter().any(|d|ids.is_disjoint(d)){continue;}
        let text=format!("Across the same original sampled views, {} conditionally distinct source roles support a jointly recurring projected movement formation; every pair has a held original sample and compatible later relative motion model, not an independently established rigid physical body.",g["actualOriginalSourceProjectedFormationRoleSamples"].as_array().map_or(0,Vec::len));
        let cost=crate::cognition::engineering::resident_bytes(g)?.saturating_mul(2).saturating_add(text.len()as u64*2);if bytes.saturating_add(cost)>memory{deferred=true;continue;}bytes+=cost;occ.extend(ids);rows.push(json!({"actualOriginalSourceProjectedFormationEvidence":g,"actualConditionalSourceWorld":wid,"actualPhysicalIdentityCouplingCauseEstablished":false}));lines.push(text);
    }
 }
 if rows.is_empty(){return Ok(None);}
 let mut text=lines.join(" ");if deferred{text.push_str(" Additional original relative source comparisons or world alternatives remain unresolved or resource-deferred.");}text.push_str(" These are conditional original sampled image relationships, not physical identity, contact, cause, or an extrapolated unobserved event.");
 Ok(Some((json!({"actualOriginalSourceRelativeMotionEpisodeWitnesses":rows,"actualSelectedSourceOccurrenceIds":occ,"actualSelectedSourceRelationIds":rels,"actualOriginalRelativeMotionEpisodeResourceDeferred":deferred,"actualOriginalNativeClauseSpan":[cl.start,cl.end],"actualOriginalSourceClauseSha256":asterion_store::persistence::hash(cl.text.as_bytes()),"actualNoPhysicalIdentityContactOrCauseEstablished":true}),text)))
}
pub(super) fn only(cl:&Clause,relative:(Value,String))->(Value,String){
 let (r,text)=relative;(json!({"schema":"asterion.control.native-multimodal-source-episode-explanation/1","actualOriginalObjectiveSpan":[cl.start,cl.end],"actualOriginalObjectiveClause":cl.text,"actualOriginalObjectiveClauseSha256":asterion_store::persistence::hash(cl.text.as_bytes()),"actualOriginalNativeClauseMeaning":cl.native,"actualAcquiredObligationKind":"source-episode-multimodal-contextual-explanation","actualIntentAdmissionQualification":"actual-native-original-source-relative-motion-episode","actualEvidenceQualification":"conditional-exact-original-sampled-relative-projection-dynamics","actualSourceObligationState":"conditional-source-contextual-explanation","actualSelectedSourceOccurrenceIds":r["actualSelectedSourceOccurrenceIds"],"actualSelectedSourceRelationIds":r["actualSelectedSourceRelationIds"],"actualOriginalSourceWitnesses":r["actualOriginalSourceRelativeMotionEpisodeWitnesses"],"actualOriginalSourceRelativeMotionEpisodeReceipt":r,"physicalWorldTruthEstablished":false}),text)
}
pub(super) fn merge(mut row:Value,mut text:String,relative:Option<(Value,String)>)->(Value,String){
 if let Some((r,t))=relative{
    let mut occ=strings(&row["actualSelectedSourceOccurrenceIds"]);occ.extend(strings(&r["actualSelectedSourceOccurrenceIds"]));let mut rels=strings(&row["actualSelectedSourceRelationIds"]);rels.extend(strings(&r["actualSelectedSourceRelationIds"]));row["actualSelectedSourceOccurrenceIds"]=json!(occ);row["actualSelectedSourceRelationIds"]=json!(rels);
    let mut witnesses=row["actualOriginalSourceWitnesses"].as_array().cloned().unwrap_or_default();witnesses.push(r["actualOriginalSourceRelativeMotionEpisodeWitnesses"].clone());row["actualOriginalSourceWitnesses"]=json!(witnesses);row["actualOriginalSourceRelativeMotionEpisodeReceipt"]=r;text.push_str("\n\n");text.push_str(&t);
 }(row,text)
}
