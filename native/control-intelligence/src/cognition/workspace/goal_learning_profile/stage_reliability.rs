//! Shared value-free actual native stage execution reliability. All current
//! eligible capability signatures can consume retained compact observations;
//! no fixed count of whole strategy bodies determines learned recall.
use super::*;
#[derive(Clone,Default,Serialize,Deserialize)]pub(super) struct Cohort{
    identities:BTreeSet<String>,witnesses:BTreeSet<String>,completed:bool,blocked:bool,
}
impl Cohort{
    pub(super) fn accumulate(rows:&mut Vec<Cohort>,identities:&BTreeSet<String>,witness:&str,completed:bool,blocked:bool){
        if identities.is_empty()||!completed&&!blocked{return;}
        let mut next=Cohort{identities:identities.clone(),witnesses:BTreeSet::from([witness.to_owned()]),completed,blocked};
        // A shared original source root OR shared source bytes binds the
        // records to one lineage. Retain both actual outcomes when present.
        let mut i=0;while i<rows.len(){if !rows[i].identities.is_disjoint(&next.identities){let prior=rows.swap_remove(i);next.identities.extend(prior.identities);next.witnesses.extend(prior.witnesses);next.completed|=prior.completed;next.blocked|=prior.blocked;}else{i+=1;}}
        rows.push(next);
    }
    pub(super) fn counts(rows:&[Cohort])->(usize,usize){
        (rows.iter().filter(|r|r.completed).count(),rows.iter().filter(|r|r.blocked).count())
    }
    fn witness_pins(rows:&[Cohort])->Vec<Value>{
        let mut pins=rows.iter().map(|r|json!({"actualLineageCohortDigest":sha(&json!(r.identities).to_string()),"retainedOutcomeWitnessDigests":r.witnesses,"actualCompletedObserved":r.completed,"actualBlockedObserved":r.blocked})).collect::<Vec<_>>();pins.sort_by_key(Value::to_string);pins
    }
}
pub(super) fn source_identity(body:&Value)->Option<BTreeSet<String>>{
    crate::cognition::goal_workflow_discovery::procedural_context_learning::strategy_source_cohort(&body["originalSourcePins"],&body["originalOwnerRequestLineage"])
}
pub(super) fn valid_profile(row:&Value)->Option<&Value>{
    let b=&row["body"];
    (matches!(b["schema"].as_str(),Some("asterion.control.actual-native-strategy-outcome-witness/1"|"asterion.control.actual-native-strategy-experience/1"))&&
        row["digest"].as_str()==Some(sha(&b.to_string()).as_str())&&
        b["historicalValuesRetained"]==false&&b["independentObjectiveFulfillmentEstablished"]==false&&b["externalEffectsAuthorized"]==false).then_some(b)
}
#[derive(Clone,Default,Serialize,Deserialize)]pub(super) struct Index{
 pub by_capability:BTreeMap<String,Vec<Cohort>>,pub work:u64,pub complete:bool,pub next_record:usize,
 pub minimum_next_work:u64,pub minimum_memory:u64,
}
pub(super) fn valid(index:&Index,count:usize,available:&BTreeMap<&str,Value>)->bool{
 index.next_record<=count&&(!index.complete||index.next_record==count)&&index.by_capability.keys().all(|d|available.contains_key(d.as_str()))
}
pub(super) fn advance(histories:&[Value],available:&BTreeMap<&str,Value>,current:&BTreeSet<String>,project:&Value,mut out:Index,work:u64,memory:u64,c:&AtomicBool)->Index{
    out.work=0;out.minimum_next_work=0;out.minimum_memory=0;out.complete=false;
    let budget=memory/8;
    let mut resident=super::super::serialized_extent(&out).unwrap_or(u64::MAX);
    if resident>budget{out.minimum_memory=resident.saturating_mul(8);return out;}
    while out.next_record<histories.len(){
        if c.load(Ordering::Acquire){return out;}
        let p=&histories[out.next_record];let mut matched=None;
        // Bound by the actual source record's stage count and currently
        // indexed lineage populations, before reopening its sealed body.
        let stages=p["body"]["stageRoles"].as_array().map_or(0,Vec::len)as u64;
        let relevant=p["body"]["stageRoles"].as_array().into_iter().flatten().filter_map(|r|r["observedMechanismDigest"].as_str().filter(|d|available.get(*d)==Some(&r["mechanismSignature"]))).collect::<BTreeSet<_>>();
        let possible=1u64.saturating_add(stages).saturating_add(relevant.iter().map(|d|out.by_capability.get(*d).map_or(0,Vec::len)as u64).fold(0u64,u64::saturating_add));
        if out.work.saturating_add(possible)>work{out.minimum_next_work=possible;return out;}
        let mut cost=1u64;
        if let Some(b)=valid_profile(p){cost=cost.saturating_add(b["stageRoles"].as_array().map_or(0,Vec::len)as u64);
            let owner=&b["originalOwnerRequestLineage"];
            if !owner.is_object()||owner["actualOriginalProjectIdentity"]==*project{
                if let(Some(ids),Some(witness))=(source_identity(b),p["digest"].as_str()){if ids.is_disjoint(current){
                    // Combine repeated roles in this exact native receipt.
                    let mut matching=BTreeMap::<String,(bool,bool)>::new();
                    for r in b["stageRoles"].as_array().into_iter().flatten(){
                        let Some(id)=r["observedMechanismDigest"].as_str()else{continue;};
                        if available.get(id)!=Some(&r["mechanismSignature"]){continue;}
                        if !matches!(r["actualStageState"].as_str(),Some("completed"|"blocked")){continue;}
                        let outcomes=matching.entry(id.to_owned()).or_default();outcomes.0|=r["actualStageState"]=="completed";outcomes.1|=r["actualStageState"]=="blocked";
                    }
                    cost=cost.saturating_add(matching.keys().map(|k|out.by_capability.get(k).map_or(0,Vec::len)as u64).fold(0u64,u64::saturating_add));
                    matched=Some((ids,witness,matching));
                }}
            }
        }
        if out.work.saturating_add(cost)>work{out.minimum_next_work=cost;return out;}
        if let Some((ids,witness,matching))=matched{
            // The bound is derived from this actual source identity,
            // not a fixed number of procedures. On tight grants, measure
            // the actual merged candidate before admitting the record.
            let extra=(super::super::serialized_extent(&ids).unwrap_or(u64::MAX).saturating_add(witness.len() as u64).saturating_add(256)).saturating_mul(matching.len()as u64);
            let restore=if resident.saturating_add(extra)>budget{Some(out.clone())}else{None};
            for(k,(completed,blocked))in matching{Cohort::accumulate(out.by_capability.entry(k).or_default(),&ids,witness,completed,blocked);}
            if let Some(old)=restore{
                let actual=super::super::serialized_extent(&out).unwrap_or(u64::MAX);
                if actual>budget{out=old;out.minimum_memory=actual.saturating_mul(8);return out;}resident=actual;
            }else{resident=resident.saturating_add(extra);}
        }
        out.work=out.work.saturating_add(cost);out.next_record+=1;
    }
    out.complete=true;out
}
pub(super) fn proposal(index:&Index,available:&BTreeMap<&str,Value>,verbose:bool)->Value{
    let mut roles=Vec::new();let mut source_witnesses=BTreeSet::new();
    if index.complete{for(d,cohorts)in &index.by_capability{
        let Some(shape)=available.get(d.as_str())else{continue;};let (support,blocked)=Cohort::counts(cohorts);
        let conflict=cohorts.iter().filter(|r|r.completed&&r.blocked).count();
        source_witnesses.extend(cohorts.iter().flat_map(|r|r.witnesses.iter().cloned()));
        roles.push(json!({"role":roles.len(),"actualCurrentCapabilityIndexRole":true,"mechanismSignature":shape,"terminalGoalRole":Value::Null,
            "actualSourceDisjointExecutionCohortCount":cohorts.len(),"actualConflictingOutcomeCohorts":conflict,
            "actualExecutionOutcomeCohortProofDigest":sha(&json!(Cohort::witness_pins(cohorts)).to_string()),
            "actualExecutionOutcomeCohortProofs":if verbose{json!(Cohort::witness_pins(cohorts))}else{Value::Null},
            "currentAnonymousMechanismAlternatives":[{"capabilityDigest":d,"sameObservedMechanism":true,
                "priorDisjointCompletedStageExperiences":support,"priorDisjointBlockedStageExperiences":blocked,
                "causalAttributionEstablished":false,"requiresFreshSemanticRoleAndEvidenceBinding":true}]}));
    }}
    let body=json!({"schema":"asterion.control.current-native-goal-strategy-proposal/1","actualCurrentStageReliabilityRecallComplete":index.complete,
        "actualStageRecallNextWitnessIndex":index.next_record,"actualStageRecallMinimumNextWork":index.minimum_next_work,
        "actualStageRecallMinimumMemoryBytes":index.minimum_memory,
        "actualRetainedOutcomeWitnessDigests":source_witnesses,"currentAbstractStageAlternatives":roles,"priorAbstractDependencyTopology":Value::Null,
        "actualCompactRetainedStageOutcomeRecall":true,"actualOriginalObjectiveFulfillmentNotInferred":true,"freshLogicalRoleBindingsEstablished":false,
        "freshOutcomeEstablished":false,"historicalValuesReused":false,"externalEffectsAuthorized":false});
    json!({"body":body,"digest":sha(&body.to_string())})
}
