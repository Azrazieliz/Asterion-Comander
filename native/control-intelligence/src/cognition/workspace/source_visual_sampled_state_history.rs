//! Present the common native sampled state history in ordinary context.
//! Reopen the original signed source facts and selected spans; a retained
//! history is evidence about the sampled source, not a physical story.
use super::*;

pub(super) fn available(scene:&Value,cl:&Clause)->bool{
    if cl.negative||!source_episode_intent(cl)&&!cl.qualified.contains_key(&Need::Compare){return false;}
    scene["actualSourceConditionedHigherOrderReasoning"]["actualNativeOriginalSourceMultiviewStateTrajectory"]["actualConditionalMultiviewSourceStateTrajectoryWorlds"].as_array().into_iter().flatten().any(|w|w["actualOriginalSampledStateHistories"].as_array().is_some_and(|v|!v.is_empty()))
}
pub(super) fn answer(s:&Interaction,scene:&Value,cl:&Clause,contract:&Value,grant:&Value,c:&AtomicBool)->Result<Option<(Value,String)>,String>{
    if !available(scene,cl)||s.text.get(cl.start..cl.end)!=Some(cl.text.as_str()){return Ok(None);}
    let trajectory=&scene["actualSourceConditionedHigherOrderReasoning"]["actualNativeOriginalSourceMultiviewStateTrajectory"];
    let Some(worlds)=trajectory["actualConditionalMultiviewSourceStateTrajectoryWorlds"].as_array()else{return Ok(None);};
    if !worlds.iter().any(|w|w["actualOriginalSampledStateHistories"].as_array().is_some_and(|v|!v.is_empty())){return Ok(None);}
    let roots=s.evidence.roots().map(str::to_owned).collect::<BTreeSet<_>>();
    let selected_worlds=scene["actualJointSceneInference"]["actualCompetingWholeSceneInterpretations"].as_array().into_iter().flatten().filter_map(|w|w["conditionalSceneInterpretationId"].as_str()).collect::<BTreeSet<_>>();
    let mut focus=source_visual_explanatory_context::explicit_refs(scene,cl);
    for (_,rows) in source_visual_explanatory_context::exact_deictic_reference_candidates(s,scene,cl,contract){for (id,w) in rows{focus.entry(id).or_default().push(w);}}
    for a in cl.native["atoms"].as_array().into_iter().flatten(){for id in a["arguments"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|id|exact(&scene["occurrences"][*id],&roots)){
        focus.entry(id.into()).or_default().push(json!({"actualOriginalNativeSourceAtom":a,"actualExactOriginalSourceOccurrenceId":id}));
    }}
    let mut domains=Vec::<BTreeSet<String>>::new();
    for participant in cl.native["sourceRoleParticipants"].as_array().into_iter().flatten(){
        let Some(term)=participant["entity"].as_str().filter(|v|!v.is_empty())else{continue;};
        let mut d=BTreeSet::new();
        for (id,rows) in &focus{let mut stack=rows.iter().collect::<Vec<_>>();while let Some(v)=stack.pop(){
            if v["actualOriginalNativeRole"]["actualNativeArgumentSourceText"]==term||v["actualOriginalNativeRole"]["originalText"]==term||v["actualExactOriginalSourceOccurrenceId"]==term{d.insert(id.clone());break;}
            match v{Value::Array(a)=>stack.extend(a),Value::Object(o)=>stack.extend(o.values()),_=>{}}
        }}
        if !d.is_empty()&&!domains.contains(&d){domains.push(d);}
    }
    let predicates=relevant_native(cl);
    let mut original=BTreeMap::<(&str,&str),&Fact>::new();
    for (root,rows) in s.evidence.original_visual_facts(){for f in rows{
        if !f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root{original.insert((root,f.id.as_str()),f);}
    }}
    let docs=s.evidence.selected_document_witnesses()?;let mut digests=BTreeMap::<String,bool>::new();
    let mut valid_refs=|refs:&Value|refs.as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|r|{
        let key=hash(r);if let Some(v)=digests.get(&key){return *v;}
        let accepted=if let Some(root)=r["sourceRoot"].as_str().filter(|root|roots.contains(*root)){
            if let(Some(id),Some(d))=(r["sourceFactId"].as_str(),r["sourceFactDigest"].as_str()){
                original.get(&(root,id)).is_some_and(|f|asterion_store::persistence::hash(&serde_json::to_vec(f).unwrap_or_default())==d)
            }else if let(Some(pin),Some(scope),Some(a),Some(b),Some(d))=(r["sourceArtifactSha256"].as_str(),r["sourceSelectedScopeDigest"].as_str(),r["sourceByteSpan"][0].as_u64().and_then(|v|usize::try_from(v).ok()),r["sourceByteSpan"][1].as_u64().and_then(|v|usize::try_from(v).ok()),r["sourceByteSpanDigest"].as_str()){
                a<b&&docs.iter().any(|(x,p,k,t)|*x==root&&*p==pin&&k==scope&&t.get(a..b).is_some_and(|t|asterion_store::persistence::hash(t.as_bytes())==d))
            }else{false}
        }else{false};digests.insert(key,accepted);accepted
    }));
    let mut work=grant["work"].as_u64().unwrap_or(10000)/6;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;
    let mut candidates=Vec::new();let mut deferred=false;
    for w in worlds{
        let Some(wid)=w["actualConditionalSceneInterpretationId"].as_str().filter(|v|selected_worlds.contains(*v)||selected_worlds.is_empty()&&*v=="measured-source-only")else{continue;};
        for r in w["actualOriginalSampledStateHistories"].as_array().into_iter().flatten(){
            if c.load(Ordering::Acquire){return Err("E_CANCELLED: current original sampled history answer".into());}
            if work==0{deferred=true;break;}work-=1;
            if r["schema"]!="asterion.control.native-original-sampled-state-history/1"||r["actualConditionalSceneInterpretationId"]!=wid||r["actualStateRunsNotContinuousUnobservedStateOrPhysicalCausalProof"]!=true{continue;}
            let ids=strings(&r["actualOriginalHistoryRoleOccurrences"]);if ids.is_empty()||ids.iter().any(|id|!exact(&scene["occurrences"][id],&roots)){continue;}
            let checked=ids.iter().filter(|id|focus.contains_key(*id)).cloned().collect::<BTreeSet<_>>();
            if !focus.is_empty()&&checked.is_empty()||domains.len()>1&&domains.iter().any(|d|ids.is_disjoint(d)){continue;}
            let Some(pred)=r["actualOriginalSourceStateKey"]["predicate"].as_str()else{continue;};
            let Some(mapping)=r["actualOriginalSourceRoleTrajectoryMappings"].as_array().filter(|v|!v.is_empty())else{continue;};
            if mapping.iter().any(|m|!w["actualConditionalSourceRoleTrajectoryComponents"].as_array().into_iter().flatten().any(|p|p["actualConditionalSourceRoleTrajectoryComponentId"]==m["actualConditionalRoleTrajectoryComponentId"]&&p["actualCurrentSourceRoleMappingDigest"]==m["actualOriginalRoleMappingDigest"]&&p["actualAllConditionalSourceRoleRecurrenceWitnessIds"]==m["actualOriginalRoleRecurrenceRelationIds"]&&p["actualCompetingSameDepictionRoleReferences"]==false)){continue;}
            let named=predicates.contains(pred)||predicates.contains("source_ordered_role_state_history")||predicates.contains("source_ordered_role_state_comparison")||
                crate::cognition::workspace::visual_context_graph::source_observation_relation_semantics::state_predicates(pred).iter().any(|p|predicates.contains(*p));
            let changes=r["actualOriginalAdjacentKnownSampleStateChangeCount"].as_u64().unwrap_or(0);
            let broad=cl.qualified.contains_key(&Need::Overview)||cl.qualified.contains_key(&Need::Semantics)||cl.qualified.contains_key(&Need::Compare);
            if !named&&(!broad&&focus.is_empty()||changes==0){continue;}
            let rels=strings(&r["actualOriginalSourceStateAndRecurrenceRelationIds"]);
            if rels.iter().any(|id|relation(scene,id,&roots).is_none())||!valid_refs(&r["actualOriginalSourceFactReferences"]){continue;}
            if r["actualOriginalAdmittedSampleHistoryCompleteWithinGrant"]!=true||r["actualOriginalStateAndRecurrenceCollectionComplete"]!=true{deferred=true;}
            let rank=(named,!checked.is_empty(),changes,r["actualOriginalResolvedConditionalSampleCount"].as_u64().unwrap_or(0));
            candidates.push((rank,wid,r,ids,rels,checked));
        }
    }
    candidates.sort_by_key(|r|std::cmp::Reverse(r.0));
    let mut rows=vec![];let mut text=vec![];let mut selected_occurrences=BTreeSet::<String>::new();let mut selected_relations=BTreeSet::<String>::new();let mut seen=BTreeSet::new();let mut resident=0u64;
    for (_,world,r,ids,rels,checked) in candidates{
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: original sampled state history presentation".into());}
        if work==0{deferred=true;break;}work-=1;
        let sample=r["actualOriginalSampledStateWitnesses"].as_array().into_iter().flatten().find(|row|row["actualCurrentSourceState"].is_string());
        let Some(sample)=sample else{continue;};
        let tuple=sample["actualOriginalConditionalRoleOccurrenceAssignments"].as_array().filter(|v|v.len()==1).map(|v|&v[0]);
        let Some(tuple)=tuple.and_then(Value::as_array)else{continue;};
        let names=tuple.iter().filter_map(Value::as_str).map(|id|format!("{} (source {})",source_visual_explanatory_context::name(scene,id),id.chars().take(10).collect::<String>())).collect::<Vec<_>>().join(" and ");
        let mut segments=vec![];
        for run in r["actualOriginalSampledStateRuns"].as_array().into_iter().flatten(){
            if work==0{deferred=true;break;}work-=1;
            let (Some(a),Some(b))=(run["first"].as_u64(),run["last"].as_u64())else{continue;};
            let n=run["admittedSamples"].as_array().map_or(0,Vec::len);
            let state=run["state"].as_str().map(|x|x.replace(['-','_']," ")).unwrap_or_else(||match run["observationState"].as_str(){
                Some("role-unlocalized-in-admitted-original-sample")=>"role localization unresolved".into(),
                Some("role-conditional-state-not-observed")=>"state not observed".into(),
                _=>"competing source state or role interpretations".into()
            });
            segments.push(format!("{a}–{b} ({n} sampled view{}): {state}",if n==1{""}else{"s"}));
        }
        if segments.is_empty(){continue;}
        let identity=hash(&json!([world,r["actualOriginalSourceStateKey"],r["actualOriginalSampledClock"],r["actualOriginalSampledStateWitnesses"]]));
        if !seen.insert(identity){continue;}
        let pred=r["actualOriginalSourceStateKey"]["predicate"].as_str().unwrap_or("state").replace(['-','_']," ");
        let line=format!("Under retained source interpretation {}, for conditionally corresponding {names}, the original sampled {pred} history in {} is: {}.",world.chars().take(10).collect::<String>(),r["actualOriginalSampledClock"]["units"].as_str().unwrap_or("source-clock units"),segments.join("; "));
        let witness=json!({"actualOriginalSourceSampledStateHistory":r,"actualExactOriginalHistoryQuestionRoleWitnesses":checked.iter().map(|id|(id,&focus[id])).collect::<BTreeMap<_,_>>(),"actualOriginalSourceWorld":world,"actualNoContinuousUnobservedStateOrPhysicalCauseEstablished":true});
        let cost=crate::cognition::engineering::resident_bytes(&witness)?.saturating_mul(2).saturating_add(line.len()as u64*2);
        if resident.saturating_add(cost)>memory{deferred=true;continue;}resident+=cost;
        selected_occurrences.extend(ids);selected_relations.extend(rels);rows.push(witness);text.push(line);
    }
    if rows.is_empty(){return Ok(None);}
    text.push("These are source samples under retained role interpretations; missing or competing samples do not establish absence, continuous physical state, or cause. Alternative world interpretations are not merged.".into());
    if deferred{text.push("Some source history evidence or alternatives remain unresolved or resource-deferred.".into());}
    Ok(Some((json!({"actualOriginalSampledStateEpisodeWitnesses":rows,"actualSelectedSourceOccurrenceIds":selected_occurrences,"actualSelectedSourceRelationIds":selected_relations,"actualSampledStateHistoryDeferred":deferred,"actualOriginalNativeClauseSpan":[cl.start,cl.end],"actualOriginalSourceClauseSha256":asterion_store::persistence::hash(cl.text.as_bytes()),"actualNoContinuousUnobservedStateOrPhysicalCauseEstablished":true}),text.join(" "))))
}

pub(super) fn merge(row:Option<(Value,String)>,history:Option<(Value,String)>,cl:&Clause)->Option<(Value,String)>{
    let Some((r,t))=history else{return row;};
    let (mut row,mut text)=row.unwrap_or_else(||(json!({"schema":"asterion.control.native-multimodal-source-episode-explanation/1","actualOriginalObjectiveSpan":[cl.start,cl.end],"actualOriginalObjectiveClause":cl.text,"actualOriginalObjectiveClauseSha256":asterion_store::persistence::hash(cl.text.as_bytes()),"actualOriginalNativeClauseMeaning":cl.native,"actualAcquiredObligationKind":"source-episode-multimodal-contextual-explanation","actualIntentAdmissionQualification":"actual-native-original-source-sampled-state-history","actualEvidenceQualification":"conditional-exact-original-sampled-state-and-role-history","actualSourceObligationState":if cl.native["act"].is_string()||!cl.qualified.is_empty(){"conditional-source-contextual-explanation"}else{"provisional-intent-unresolved"},"physicalWorldTruthEstablished":false,"newCaptureOrExecutionAuthorized":false}),String::new()));
    let mut occ=strings(&row["actualSelectedSourceOccurrenceIds"]);occ.extend(strings(&r["actualSelectedSourceOccurrenceIds"]));row["actualSelectedSourceOccurrenceIds"]=json!(occ);
    let mut rels=strings(&row["actualSelectedSourceRelationIds"]);rels.extend(strings(&r["actualSelectedSourceRelationIds"]));row["actualSelectedSourceRelationIds"]=json!(rels);
    let mut witnesses=row["actualOriginalSourceWitnesses"].as_array().cloned().unwrap_or_default();witnesses.push(r["actualOriginalSampledStateEpisodeWitnesses"].clone());row["actualOriginalSourceWitnesses"]=json!(witnesses);
    row["actualOriginalSampledStateEpisodeReceipt"]=r;
    if !text.is_empty(){text.push_str("\n\n");}text.push_str(&t);Some((row,text))
}
