//! Goal-selective native proof across genuinely linked source coordinate domains.
//!
//! The ordinary scene engine used to build a separate ReasonState for each
//! raster, clock or document coordinate domain. Even when a joint interpretation
//! selected cross-modal associations, it could not use their facts together.
//! A connected source world retains each occurrence's original scope and adds
//! only selected, witnessed inter-domain semantic or structural premises. It
//! never identifies an occurrence with another, or transports spatial/temporal
//! measurements between coordinate systems.
use super::*;
use std::collections::VecDeque;

struct Bridge {
    fact: Atom,
    references: Vec<SourceRef>,
    witness: Value,
    scopes: Vec<Scope>,
    owner_sources:BTreeSet<String>,
}
struct Component {
    scopes: BTreeSet<Scope>,
    bridges: Vec<usize>,
    priority: usize,
}

fn selected(world: &Value, key: &str, flag: &str) -> BTreeSet<String> {
    world[key].as_array().into_iter().flatten()
        .filter(|r| r[flag] == true)
        .filter_map(|r| r["actualSourceRelationId"].as_str().map(str::to_owned))
        .collect()
}
fn membership(scene: &Scene, subjects: &[String]) -> Option<Vec<Scope>> {
    let scopes = subjects.iter().map(|id| {
        let o=scene.occurrences.get(id)?;
        (!o.source_facts.is_empty()).then_some(o.scope.clone())
    }).collect::<Option<BTreeSet<_>>>()?;
    (scopes.len()>1).then(||scopes.into_iter().collect())
}
fn complete_references(scene: &Scene, subjects: &[String], refs: &[SourceRef]) -> Vec<SourceRef> {
    let mut refs=refs.to_vec();
    for id in subjects {
        if let Some(o)=scene.occurrences.get(id){refs.extend(o.source_facts.iter().cloned());}
    }
    refs.sort();refs.dedup();refs
}
fn add_bridge(
    out: &mut Vec<Bridge>, scene:&Scene, subjects:&[String], p:&str, negative:bool,
    refs:&[SourceRef], witness:Value, vocabulary:&BTreeSet<String>,
) {
    if refs.is_empty() || !vocabulary.contains(p) {return;}
    let Some(scopes)=membership(scene,subjects) else{return;};
    let fact=atom(p,subjects.iter().map(|s|json!(s)).collect(),negative);
    if fact.validate(true).is_err(){return;}
    out.push(Bridge {
        fact, references:complete_references(scene,subjects,refs),
        witness:json!({"actualNativeCrossScopeSourcePremise":true,
            "actualOriginalSourceOccurrenceIds":subjects,
            "actualOriginalCoordinateScopes":scopes,
            "actualOriginalSourceAssociationWitness":witness,
            "noCrossCoordinateMeasurementOrPhysicalIdentityTransfer":true}),
        scopes,owner_sources:BTreeSet::new(),
    });
}

/// Native premises must be admitted by the same joint interpretation. A source
/// relation may license a contextual association without licensing equivalence,
/// interaction, causation, or even a common clock.
fn bridges(
    scene:&Scene, world:&Value, vocabulary:&BTreeSet<String>,
    grounding:&source_native_relation_concepts::Grounding,
    remaining:&mut u64, c:&AtomicBool,
)->Result<(Vec<Bridge>,bool),String>{
    let recurrence=selected(world,"actualConditionalSourceRecurrenceAssignments","conditionalSharedSourceRecurrenceSelected");
    let association=selected(world,"actualConditionalCrossModalAssignments","conditionalSourceAssociationSelected");
    let mut out=vec![];
    for id in recurrence.iter().chain(association.iter()){
        stop(c)?;if *remaining==0{return Ok((out,false));}*remaining-=1;
        let Some(r)=scene.relations.get(id) else{continue;};
        let subjects=[r.from.clone(),r.to.clone()];
        if membership(scene,&subjects).is_none()||r.source_facts.is_empty(){continue;}
        let predicate=match r.relation {
            RelationKind::RoleRecurrence if recurrence.contains(id)=>"source_scene_role_correspondence",
            RelationKind::EventParticipation if association.contains(id)=>"source_scene_event_participant",
            RelationKind::SourceConnection if association.contains(id)=>"source_scene_connection_edge",
            RelationKind::SemanticProposition if association.contains(id)=>"source_scene_cross_modal_association",
            _=>continue,
        };
        let witness=json!({"actualSelectedOriginalSourceRelationId":id,
            "actualOriginalSourceRelationKind":r.relation,
            "actualOriginalSourceRelationAuthority":r.status,
            "actualOriginalSourceRelationMeaning":r.source_relation,
            "actualOriginalSourceRelationDerivation":r.derivation,
            "actualSelectionRequiresCurrentConditionalWorld":true,
            "actualSceneInterpretationId":world["conditionalSceneInterpretationId"]});
        add_bridge(&mut out,scene,&subjects,predicate,false,&r.source_facts,witness.clone(),vocabulary);
        if matches!(r.relation,RelationKind::RoleRecurrence|RelationKind::SemanticProposition){
            add_bridge(&mut out,scene,&[r.to.clone(),r.from.clone()],predicate,false,&r.source_facts,witness,vocabulary);
        }
    }
    // Direct semantic content, not merely a generic association receipt. The
    // selected original native proposition and every required relation must
    // remain present and selected. Independently grounded predicate alternatives
    // can then participate in the ordinary native rule engine.
    let hypotheses=scene.hypotheses.iter().map(|h|(h.id.as_str(),h)).collect::<BTreeMap<_,_>>();
    for row in world["actualConditionalMeaningAssignments"].as_array().into_iter().flatten(){
        stop(c)?;if *remaining==0{return Ok((out,false));}*remaining-=1;
        let Some(h)=row["conditionalChosenSemanticHypothesisId"].as_str().and_then(|id|hypotheses.get(id).copied()) else{continue;};
        if membership(scene,&h.subjects).is_none()||
            !h.conditional_reference_relations.iter().all(|id|recurrence.contains(id)&&scene.relations.contains_key(id))||
            !h.model_source_evidence_relations.iter().all(|id|association.contains(id)&&scene.relations.contains_key(id))||
            !h.counter_relations.is_empty(){continue;}
        let mut refs=h.source_facts.clone();
        for id in h.conditional_reference_relations.iter().chain(h.model_source_evidence_relations.iter()){
            refs.extend(scene.relations[id].source_facts.iter().cloned());
        }
        let witness=json!({"actualSelectedOriginalSourceSemanticHypothesis":h,
            "actualRequiredOriginalSourceRoleRelationIds":h.conditional_reference_relations,
            "actualRequiredOriginalSourceAssociationIds":h.model_source_evidence_relations,
            "actualSceneInterpretationId":world["conditionalSceneInterpretationId"]});
        add_bridge(&mut out,scene,&h.subjects,&h.predicate,h.negative,&refs,witness.clone(),vocabulary);
        for b in grounding.by_hypothesis.get(&h.id).into_iter().flatten(){
            if *remaining==0{return Ok((out,false));}*remaining-=1;
            if b["conditionalNativeRelationConceptPremiseQualified"]!=true{continue;}
            let Some(p)=b["actualConditionalTargetNativeRulePredicate"].as_str() else{continue;};
            let Ok(mut extra)=serde_json::from_value::<Vec<SourceRef>>(b["actualOriginalSourceFactReferences"].clone()) else{continue;};
            if extra.is_empty(){continue;}
            extra.extend(refs.iter().cloned());
            add_bridge(&mut out,scene,&h.subjects,p,h.negative,&extra,json!({
                "actualOriginalSourceProposition":witness,"actualIndependentNativeRelationConceptBridge":b
            }),vocabulary);
        }
    }
    Ok((out,true))
}

fn components(scene:&Scene, links:&[Bridge], objective:&str, c:&AtomicBool)->Result<Vec<Component>,String>{
    let mut adjacency=BTreeMap::<Scope,Vec<usize>>::new();
    for(i,b)in links.iter().enumerate(){for scope in &b.scopes{adjacency.entry(scope.clone()).or_default().push(i);}}
    let mut visited=BTreeSet::<Scope>::new();let mut result=vec![];
    let q=terms0(objective);
    let mut scope_words=BTreeMap::<Scope,BTreeSet<String>>::new();
    for o in scene.occurrences.values(){
        if !adjacency.contains_key(&o.scope){continue;}
        let words=scope_words.entry(o.scope.clone()).or_default();
        for cue in &o.source_cues{words.extend(terms0(&cue.text));}
    }
    for seed in adjacency.keys(){
        stop(c)?;
        if !visited.insert(seed.clone()){continue;}
        let mut scopes=BTreeSet::from([seed.clone()]);
        let mut edges=BTreeSet::new();let mut queue=VecDeque::from([seed.clone()]);
        while let Some(scope)=queue.pop_front(){
            stop(c)?;
            for i in &adjacency[&scope]{
                if !edges.insert(*i){continue;}
                for neighbor in &links[*i].scopes{
                    if visited.insert(neighbor.clone()){scopes.insert(neighbor.clone());queue.push_back(neighbor.clone());}
                }
            }
        }
        let mut words=BTreeSet::new();
        for scope in &scopes{if let Some(row)=scope_words.get(scope){words.extend(row.iter().cloned());}}
        for i in &edges{words.extend(terms0(&links[*i].fact.predicate.replace('_'," ")));}
        result.push(Component{priority:words.intersection(&q).count(),scopes,bridges:edges.into_iter().collect()});
    }
    // Relevance chooses what can run within the current grant, not which
    // evidence is true. Unfinished components remain visibly deferred.
    result.sort_by_key(|r|(std::cmp::Reverse(r.priority),r.scopes.len(),r.bridges.len()));
    Ok(result)
}
fn contains_bridge(v:&Value)->bool{
    v["actualCanonicalSceneWitness"]["actualNativeCrossScopeSourcePremise"]==true
}
fn row_uses_bridge(v:&Value)->bool{
    v["actualOriginalSourceConditionedPremises"].as_array().into_iter().flatten()
        .any(|r|contains_bridge(&r["actualSceneProofReference"]))
}
fn row_uses_local_cross_source(scene:&Scene,v:&Value)->bool{
    // A genuinely combined proof can join local facts through a common native
    // event or another explicitly present literal, without an extra relation
    // premise. The proof must actually depend on original premises in at
    // least two scopes, not just reside in a cross-source ReasonState.
    let mut scopes=BTreeSet::new();
    for r in v["actualOriginalSourceConditionedPremises"].as_array().into_iter().flatten(){
        let mut values=vec![&r["actualNativeAtom"]["arguments"]];
        while let Some(x)=values.pop(){
            if let Some(id)=x.as_str(){if let Some(o)=scene.occurrences.get(id){scopes.insert(&o.scope);}}
            else if let Some(a)=x.as_array(){values.extend(a);}
            else if let Some(o)=x.as_object(){values.extend(o.values());}
        }
    }
    scopes.len()>1
}

type Signature=(String,usize);
fn signature(a:&Atom)->Signature{(a.predicate.clone(),a.arguments.len())}

/// A backwards, polarity-independent predicate dependency cone is a sound
/// first-stage relevance filter for an exact native goal. Every rule which
/// could entail the requested predicate or its opposite remains in the cone.
/// Argument-sensitive relevance then handles acquired knowledge and bindings.
/// No parse or recognized native goal means no such restriction.
fn goal_cone(rules:&[Rule],goals:&[Atom],remaining:&mut u64,c:&AtomicBool)
    ->Result<Option<BTreeSet<Signature>>,String>{
    if goals.is_empty(){return Ok(None);}
    let mut incoming=BTreeMap::<Signature,Vec<&Rule>>::new();
    for r in rules{incoming.entry(signature(&r.conclusion)).or_default().push(r);}
    let mut seen=goals.iter().map(signature).collect::<BTreeSet<_>>();
    let mut todo=seen.iter().cloned().collect::<VecDeque<_>>();
    while let Some(k)=todo.pop_front(){
        stop(c)?;if *remaining==0{return Ok(None);}*remaining-=1;
        for r in incoming.get(&k).into_iter().flatten(){
            if *remaining==0{return Ok(None);}*remaining-=1;
            for premise in &r.premises{let key=signature(premise);if seen.insert(key.clone()){todo.push_back(key);}}
        }
    }
    Ok(Some(seen))
}
pub(super) fn analyze<F>(
    scene:&Scene,s:&Interaction,world:&Value,objective:&str,prepared:&Value,
    concepts:&source_native_role_concepts::Grounding,
    grounding:&source_native_relation_concepts::Grounding,
    vocabulary:&BTreeSet<String>, all_rules:&[Rule], goal_atoms:&[Atom],current_goal_atoms:&[Atom],prior_goal_atoms:&[Atom],prior_functional_observations:&Value, current_native_goal_exists:bool,
    prior:&source_native_continuing_goal_activation::WorldActivation,
    mechanism:&source_native_spatiotemporal_mechanism::Grounding,
    context_rules:&source_native_revision_sensitive_context_rules::Grounding,
    functional_concepts:&mut source_native_functional_concept_acquisition::Acquirer,functional_measurement_demands:&[Rule],role_transport_receipt:&Value,
    memory:u64, remaining:&mut u64, c:&AtomicBool, mut local:F,
)->Result<(Vec<Value>,Vec<Value>,Vec<Value>,Vec<Value>),String>
where F:FnMut(&Scope)->BTreeMap<String,(Fact,Value)> {
    if *remaining<128{return Ok((vec![],vec![],vec![],vec![]));}
    let world_id=world["conditionalSceneInterpretationId"].as_str().unwrap_or("measured-source-only");
    let mut lexicon=vocabulary.clone();
    lexicon.extend(["source_scene_role_correspondence","source_scene_cross_modal_association",
        "source_scene_event_participant","source_scene_connection_edge","source_scene_event_context_member","source_scene_contextual_relation_through_parts","source_scene_attributed_document_event_context","source_scene_multirole_relation_with_contexts"].into_iter().map(str::to_owned));
    let (mut links,mut all_bridges)=bridges(scene,world,&lexicon,grounding,remaining,c)?;
    for (fact,subjects,refs,witness) in super::super::source_native_hierarchical_scene_units::cross_scope_premises(scene,world,&lexicon){stop(c)?;if *remaining==0{all_bridges=false;break;}*remaining-=1;if fact.validate(true).is_err()||refs.is_empty(){continue;}let Some(scopes)=membership(scene,&subjects)else{continue;};links.push(Bridge{fact,references:complete_references(scene,&subjects,&refs),scopes:scopes.clone(),owner_sources:BTreeSet::new(),witness:json!({"actualNativeCrossScopeSourcePremise":true,"actualOriginalSourceOccurrenceIds":subjects,"actualOriginalCoordinateScopes":scopes,"actualOriginalHierarchicalSourceContextWitness":witness,"noCrossCoordinateMeasurementOrPhysicalIdentityTransfer":true})});}
    // Exact guarded boundary constraints may link distinct ordinal and
    // presentation domains without converting their numerical coordinates.
    for p in mechanism.cross.get(world_id).into_iter().flatten(){
        stop(c)?;if *remaining==0{all_bridges=false;break;}*remaining-=1;
        if p.refs.is_empty()||!lexicon.contains(&p.atom.predicate)||p.atom.validate(true).is_err(){continue;}
        let Some(scopes)=membership(scene,&p.subjects)else{continue;};
        links.push(Bridge{fact:p.atom.clone(),references:complete_references(scene,&p.subjects,&p.refs),scopes:scopes.clone(),owner_sources:BTreeSet::new(),witness:json!({"actualNativeCrossScopeSourcePremise":true,"actualOriginalSourceOccurrenceIds":p.subjects,"actualOriginalCoordinateScopes":scopes,"actualOriginalGuardedSourceSpatiotemporalAssociationWitness":p.witness,"conditionalClockBoundariesNotNumericalTimeConversionOrPhysicalCausalProof":true})});
    }
    for p in context_rules.cross.get(world_id).into_iter().flatten(){stop(c)?;if *remaining==0{all_bridges=false;break;}*remaining-=1;if p.refs.is_empty()||!lexicon.contains(&p.atom.predicate)||p.atom.validate(true).is_err(){continue;}let Some(scopes)=membership(scene,&p.subjects)else{continue;};links.push(Bridge{fact:p.atom.clone(),references:complete_references(scene,&p.subjects,&p.refs),scopes:scopes.clone(),owner_sources:p.owner_sources.clone(),witness:json!({"actualNativeCrossScopeSourcePremise":true,"actualOriginalSourceOccurrenceIds":p.subjects,"actualOriginalCoordinateScopes":scopes,"actualOriginalSourceRevisionSensitiveContextRule":p.witness,"actualCurrentSourceRuleAntecedentAtomWitnesses":p.witness["actualCurrentSourceContextRuleRequiredAtoms"],"actualCurrentSourceRuleSemanticHypothesisWitnesses":p.witness["actualCurrentSourceContextRuleSemanticHypothesisIds"],"conditionalSourceRuleNotPhysicalRoleOrIdentity":true})});}
    let mut rows=vec![]; let mut pending=vec![]; let mut cursors=vec![];let mut explanation_cursors=vec![];let mut explanation_cursor_bytes=0u64;
    if !all_bridges{pending.push(json!({"actualSceneInterpretationId":world_id,
        "actualCrossScopeOriginalPremiseAdmissionDeferred":true}));}
    if links.is_empty(){return Ok((rows,pending,cursors,explanation_cursors));}
    let components=components(scene,&links,objective,c)?;
    let weight=|component:&Component| 1u64.saturating_add(component.priority as u64);
    let mut remaining_weight=components.iter().map(weight).fold(0u64,u64::saturating_add).max(1);
    let mut cursor_bytes=0u64;
    for component in components{
        stop(c)?;
        let bridge_ids=component.bridges.iter().map(|i|fingerprint(&links[*i].witness)).collect::<Vec<_>>();
        let composite_scope=json!({"kind":"linkedOriginalSourceCoordinateScopes",
            "actualOriginalScopes":component.scopes,
            "actualSelectedSourceAssociationWitnessDigests":bridge_ids,
            "coordinateDomainsNotMerged":true});
        let component_weight=weight(&component);
        let mut budget=remaining.saturating_mul(component_weight)/remaining_weight;
        remaining_weight=remaining_weight.saturating_sub(component_weight).max(1);
        let before=budget;
        if budget<64{pending.push(json!({"actualSceneInterpretationId":world_id,"actualSourceScope":composite_scope,
            "actualCrossScopeProofWorkDeferred":true}));continue;}
        let mut seeds=BTreeMap::new();
        // Keep local premises' original witnesses intact. A rule can relate
        // their independently bound occurrence IDs, never replace one ID by
        // another (unlike an unrestricted cross-source alias expansion).
        let mut goal_activation=None;
        let mut scoped_rules=all_rules.to_vec();
        let mut seed_bytes=0u64;let mut admitted=true;let mut observation_complete=all_bridges&&scene.deferred_relation_count==0&&scene.deferred_concept_count==0&&scene.admission["actualResourceDeferredOriginalGraphProjectionCount"].as_u64().unwrap_or(0)==0&&scene.admission["actualResourceDeferredOriginalSourceWitnessCount"].as_u64().unwrap_or(0)==0;let mut functional_measurement_rules=all_rules.to_vec();functional_measurement_rules.extend(functional_measurement_demands.iter().cloned());
        for scope in &component.scopes{
            stop(c)?;
            if budget==0{admitted=false;break;}budget-=1;
            let source_seeds=local(scope);
            for (id,pair)in source_seeds{
                if seeds.contains_key(&id){continue;}
                let need=crate::cognition::engineering::resident_bytes(&json!(pair))?.saturating_mul(2);
                if need>memory/12||seed_bytes.saturating_add(need)>memory/12{admitted=false;break;}
                seed_bytes+=need;seeds.insert(id,pair);
            }
            if !admitted{break;}
            let mut measure_budget=budget/(component.scopes.len().max(1)as u64).saturating_mul(4);
            let start=measure_budget;
            source_native_goal_disambiguation::reopen_functional_observations(scene,s,scope,prior_functional_observations,current_goal_atoms,prior_goal_atoms,&mut seeds);let measurement_context=source_native_measured_property_meaning::apply(scene,scope,&functional_measurement_rules,goal_atoms,&mut seeds,&mut measure_budget,memory/24,c)?;observation_complete&=measure_budget>0&&measurement_context["actualResourceDeferredMeasurementMeaningComparisons"].as_u64().unwrap_or(0)==0&&measurement_context["actualUnresolvedMeasuredSourceCriteria"].as_u64().unwrap_or(0)==0;
            budget=budget.saturating_sub(start.saturating_sub(measure_budget));
            let next=source_native_goal_proof_activation::goal(scene,s,world,scope,concepts,prepared,objective);
            if let Some(g)=goal_activation.as_mut(){source_native_goal_proof_activation::Goal::merge_cross_scope(g,next);}else{goal_activation=Some(next);}
            scoped_rules.extend(algebra(scene,scope));
        }
        if !admitted{pending.push(json!({"actualSceneInterpretationId":world_id,"actualSourceScope":composite_scope,
            "actualCrossScopeOriginalPremiseMemoryOrWorkDeferred":true}));*remaining=remaining.saturating_sub(before.saturating_sub(budget));continue;}
        for i in &component.bridges{
            if budget==0{admitted=false;break;}budget-=1;
            let b=&links[*i];seed_with_dependencies(b.fact.clone(),b.references.clone(),&b.owner_sources,"conditional selected original cross-scope association or independently understood source proposition",b.witness.clone(),&mut seeds);
        }
        if !admitted{pending.push(json!({"actualSceneInterpretationId":world_id,"actualSourceScope":composite_scope,
            "actualCrossScopeSelectedAssociationWorkDeferred":true}));*remaining=remaining.saturating_sub(before.saturating_sub(budget));continue;}
        let Some(goal_activation)=goal_activation else{continue;};let acquired=functional_concepts.apply(scene,s,world_id,&mut seeds,vocabulary,role_transport_receipt,observation_complete,c)?;let mut current_world_rules=all_rules.to_vec();current_world_rules.extend(acquired.iter().cloned());scoped_rules.extend(acquired);
        let mut direct=source_native_goal_proof_activation::direct(&goal_activation,&seeds,memory/32,c)?;
        direct.retain(|v|contains_bridge(&v["actualOriginalSourceConditionedPremiseWitness"]));
        let mut prior_direct=prior.direct(scene,&seeds,memory/48,c)?;
        prior_direct.retain(|v|contains_bridge(&v["actualOriginalSourceConditionedPremiseWitness"])||row_uses_local_cross_source(scene,v));
        let original_seed_count=seeds.len();
        let original_rule_count=scoped_rules.len();
        let mut cone_work=budget/8;
        let original_cone_work=cone_work;
        let cone=if current_native_goal_exists{goal_cone(&scoped_rules,goal_atoms,&mut cone_work,c)?}else{None};
        budget=budget.saturating_sub(original_cone_work.saturating_sub(cone_work));
        if let Some(cone)=&cone{
            scoped_rules.retain(|r|cone.contains(&signature(&r.conclusion)));
            seeds.retain(|_,p|cone.contains(&signature(&p.0.atom)));
        }
        let reduced_bases=cone.as_ref().map(|k|s.knowledge.bases.iter().filter(|f|k.contains(&signature(&f.atom))).cloned().collect::<Vec<_>>());
        let bases=reduced_bases.as_deref().unwrap_or(&s.knowledge.bases);
        let cone_receipt=json!({"actualExactNativeGoalDependencyConeApplied":cone.is_some(),
            "actualOriginalSourcePremiseCountBeforeGoalCone":original_seed_count,
            "actualGoalConeSourcePremiseCount":seeds.len(),
            "actualNativeRuleCountBeforeGoalCone":original_rule_count,
            "actualGoalConeRuleCount":scoped_rules.len(),
            "actualGoalConeAcquiredBackgroundFactCount":bases.len(),
            "actualExcludedPredicateSignaturesCannotEntailRecognizedGoalByCurrentRules":cone.is_some()});
        // Argument-sensitive selection joins background knowledge only where
        // it actually unifies with source-bound native premises.
        let selection_budget=budget/2;
        let selection=source_native_knowledge_relevance::select(&seeds,&scoped_rules,bases,s.time,selection_budget,memory/12,c)?;
        budget=budget.saturating_sub(selection_budget);
        let Some(selection)=selection else {
            if !direct.is_empty()||!prior_direct.is_empty(){rows.push(json!({"actualConditionalSceneInterpretationId":world_id,"actualSourceScope":composite_scope,
                "actualCurrentGoalConditionedNativePremiseProofs":direct,"actualRetainedPriorGoalSourceProofs":prior_direct,"actualConditionalHigherOrderConclusions":[],
                "actualCrossScopeJointSourceReasoning":true,"exactConditionalClosureComplete":false}));}
            pending.push(json!({"actualSceneInterpretationId":world_id,"actualSourceScope":composite_scope,
                "actualCrossScopeArgumentSensitiveKnowledgeSelectionDeferred":true}));
            *remaining=remaining.saturating_sub(before.saturating_sub(budget));continue;
        };
        let mut facts=seeds.values().map(|p|p.0.clone()).collect::<Vec<_>>();
        facts.extend(selection.bases);
        let exact=fingerprint(&(world_id,&composite_scope,&facts,&selection.rules,&s.knowledge.revision,s.time));
        let mut state=if let Some(v)=live_cursor(s,&exact,&facts,&selection.rules){v}else{ReasonState::new(facts,selection.rules)?};
        let mut functional_work=budget/6;budget=budget.saturating_sub(functional_work);let mut explanation_work=functional_work/2;functional_work=functional_work.saturating_sub(explanation_work);
        let initial=state.work;let mut current=crate::cognition::engineering::resident_bytes(&serde_json::to_value(&state).map_err(|e|e.to_string())?)?.saturating_mul(2);
        while budget>0&&!state.complete()&&current<=memory/9{
            stop(c)?;if !state.step()?{break;}budget-=1;
            if (state.work-initial)%64==0{current=crate::cognition::engineering::resident_bytes(&serde_json::to_value(&state).map_err(|e|e.to_string())?)?.saturating_mul(2);}
        }
        let mut all_consequences=selected_consequences_with_prior(&state,&seeds,scene,s.time,objective,&goal_activation,Some(prior));
        all_consequences.retain(|v|row_uses_bridge(v)||row_uses_local_cross_source(scene,v));
        let mut consequences=partition_prior_consequences(all_consequences,&mut prior_direct,memory/32)?;
        while !consequences.is_empty()&&crate::cognition::engineering::resident_bytes(&json!(consequences))?.saturating_mul(2)>memory/24{consequences.pop();}
        let functional_prediction=super::source_scene_explanation_search::prospective(scene,s,world_id,&seeds,&current_world_rules,&state,&goal_activation,prepared,objective,&mut functional_work,memory,c)?;explanation_work=explanation_work.saturating_add(functional_work);let prior_abduction=s.discourse[KEY]["actualSourceSceneExplanationContinuations"].as_array().into_iter().flatten().find(|r|r["actualSourceWorldInputDigest"]==exact).map(|r|&r["checkpoint"]).unwrap_or(&Value::Null);let(abduction,abduction_cursor)=super::source_scene_explanation_search::analyze(scene,s,world_id,&seeds,&current_world_rules,&state,&goal_activation,prepared,objective,prior_abduction,&mut explanation_work,memory,c)?;budget=budget.saturating_add(explanation_work);if abduction_cursor.is_object(){let n=crate::cognition::engineering::resident_bytes(&abduction_cursor)?.saturating_mul(2);if explanation_cursor_bytes.saturating_add(n)<=memory/12{explanation_cursor_bytes+=n;explanation_cursors.push(json!({"actualSourceWorldInputDigest":exact,"checkpoint":abduction_cursor}));}}
        if !direct.is_empty()||!consequences.is_empty()||!prior_direct.is_empty()||functional_prediction.is_object()||abduction.is_object(){
            rows.push(json!({"actualConditionalSceneInterpretationId":world_id,"actualSourceScope":composite_scope,
                "actualSourceWorldInputDigest":exact,"actualSourceBaseSemanticDependencyIndex":super::source_base_semantic_dependency_index(&seeds),"actualOriginalSourceConditionedPremiseCount":seeds.len(),
                "actualNativeRuleCount":state.rules.len(),"actualNativeStepsThisGrant":state.work.saturating_sub(initial),
                "actualOriginalSourceKnowledgeRelevance":selection.receipt,
                "actualExactGoalDependencyCone":cone_receipt,
                "actualCrossScopeJointSourceReasoning":true,
                "actualCurrentGoalConditionedNativePremiseProofs":direct,
                "actualRetainedPriorGoalSourceProofs":prior_direct,
                "actualConditionalHigherOrderConclusions":consequences,
                "actualNativeSourceConditionalExplanationSearch":abduction,
                "actualNativeSourceFunctionalConsequenceSearch":functional_prediction,
                "exactConditionalClosureComplete":state.complete(),
                "actualExactLocalCoordinateDomainsNotMerged":true,"closureIncompleteNotFalse":true}));
        }
        // Preserve the exact completed or unfinished native proof when the
        // existing reasoning continuation grant can hold it.
        let checkpoint=serde_json::to_value(&state).map_err(|e|e.to_string())?;
        let need=crate::cognition::engineering::resident_bytes(&checkpoint)?.saturating_mul(2);
        if cursor_bytes.saturating_add(need)<=memory/12{
            cursor_bytes+=need;
            cursors.push(json!({"actualSourceWorldInputDigest":exact,"checkpointDigest":fingerprint(&checkpoint),"checkpoint":checkpoint}));
        }
        if !state.complete(){pending.push(json!({"actualSceneInterpretationId":world_id,"actualSourceScope":composite_scope,
            "actualPendingSourceWorldIdentity":exact,"actualCrossScopeConditionalClosureIncomplete":true}));}
        *remaining=remaining.saturating_sub(before.saturating_sub(budget));
    }
    Ok((rows,pending,cursors,explanation_cursors))
}
