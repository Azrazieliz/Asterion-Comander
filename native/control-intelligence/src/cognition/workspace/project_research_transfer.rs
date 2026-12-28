//! Reuse a retained explanatory *method*, not its old findings. Current
//! original documents and observations establish new role correspondences
//! and new rival predictions. Only exact, non-ambiguous typed bindings may
//! enter an automatic local exploratory comparison.
use super::*;
use crate::cognition::research_explanatory_agenda;
pub(super) fn plan(s:&Interaction,q:&Value,base_preview:&Value,c:&AtomicBool)->Result<Option<(Value,Value)>,String>{
    let mut methods=s.project_competence_catalog["methods"].as_object().cloned().unwrap_or_default();
    let mut observed_origins=BTreeMap::<String,Value>::new();let current_pins=q["sourceObservations"].as_array().into_iter().flatten().flat_map(|r|std::iter::once(r["sourceSha256"].as_str()).flatten().chain(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str))).collect::<BTreeSet<_>>();
    for task in s.discourse["sourceSemanticTaskContinuity"].as_array().into_iter().flatten(){let mut unsigned=task.clone();if let Some(o)=unsigned.as_object_mut(){o.remove("digest");}
        if task["schema"]!="asterion.control.source-semantic-task-continuity/1"||task["digest"].as_str()!=digest("control.source-task-continuity",&unsigned).ok().as_deref()||task["externalEffectsAuthorized"]!=false{continue;}
        let experience=&task["actualObservedReusableProcedure"];let b=&experience["body"];let method=&b["portableResearchMethod"];if b["schema"]!="asterion.control.actual-source-research-procedure-experience/1"||experience["digest"].as_str()!=Some(asterion_store::persistence::hash(b.to_string().as_bytes()).as_str())||
            b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||b["actualIndependentOutcomeNotUsedToSelectCandidate"]!=true||b["actualIndependentAssessmentCount"].as_u64().unwrap_or(0)<3||b["actualQualifiedProcedureLoss"].as_f64().zip(b["actualBaselineLoss"].as_f64()).is_none_or(|(x,z)|x>=z){continue;}
        let prior=b["fitSourcePins"].as_array().into_iter().flatten().chain(b["independentAssessmentSourcePins"].as_array().into_iter().flatten()).filter_map(Value::as_str).collect::<BTreeSet<_>>();if prior.is_empty()||current_pins.is_empty()||!prior.is_disjoint(&current_pins){continue;}
        let Some(id)=method["digest"].as_str()else{continue;};if id!=asterion_store::persistence::hash(method["body"].to_string().as_bytes())||method["body"]["historicalValuesRetained"]!=false||method["body"]["authorityRetained"]!=false{continue;}
        let alias=format!("observed-research-{}",&id[..12]);if methods.values().any(|m|m["digest"]==id){continue;}methods.insert(alias,method.clone());observed_origins.insert(id.into(),experience.clone());
    }
    let objective=q["objective"].as_str().unwrap_or("");
    let intent=objective.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).map(str::to_owned).collect::<Vec<_>>();
    let mut work=q["grant"]["work"].as_u64().unwrap_or(10000)/4;let mut candidates=Vec::new();let mut progress=Vec::new();
    if base_preview["state"]!="review-original-explanatory-evidence"{return Ok(None);}
    for(name,method)in &methods{
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: native retained research role transfer".into());}if work==0{break;}work-=1;
        if method["body"]["schema"]!="asterion.control.reusable-explanatory-research-skill/1"||method["digest"].as_str()!=Some(asterion_store::persistence::hash(method["body"].to_string().as_bytes()).as_str())||method["body"]["historicalValuesRetained"]!=false||method["body"]["authorityRetained"]!=false{continue;}
        let phrase=name.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).map(str::to_owned).collect::<Vec<_>>();let explicit=!phrase.is_empty()&&intent.windows(phrase.len()).any(|w|w==phrase.as_slice());
        let mut mapped=Vec::new();let mut proofs=Vec::new();for view in base_preview["views"].as_array().into_iter().flatten(){
            if let Some((mapping,proof))=super::research_cohort_partition::unique_role_mapping(view,method,explicit,&mut work,c)?{
                proofs.push(json!({"actualOriginalViewDigest":view["viewDigest"],"actualUniqueTypedCorrespondence":proof}));mapped.push((view.clone(),mapping));
            }
        }
        let target=method["body"]["targetRole"].as_str().unwrap_or("");let partition=super::research_cohort_partition::partition(&mapped,target);
        progress.push(json!({"actualMethodDigest":method["digest"],"actualCompleteTypedMappingCount":mapped.len(),"actualFrozenPartitionAvailable":partition.is_some(),"actualExplicitMethodMention":explicit}));
        if let Some(partition)=partition{if !mapped.is_empty(){candidates.push((explicit,name.clone(),method.clone(),partition,proofs));}}
    }
    if candidates.is_empty(){return Ok(None);}
    let explicit=candidates.iter().any(|r|r.0);if explicit{candidates.retain(|r|r.0);}
    let mut unique=BTreeMap::new();for candidate in candidates{
        let key=json!([candidate.2["body"]["modelFamily"],candidate.2["body"]["orientationRule"],candidate.2["body"]["observationSelection"],candidate.3]).to_string();unique.entry(key).or_insert(candidate);
    }
    if unique.len()!=1||work==0{return Ok(Some((json!({"state":"review-retained-project-research-method-correspondence","actualMethodAlternatives":unique.values().map(|r|json!({"alias":r.1,"methodDigest":r.2["digest"],"actualFrozenOriginalSourcePartition":r.3,"actualRoleProofs":r.4})).collect::<Vec<_>>(),"actualMethodCorrespondenceProgress":progress,"actualSearchResourceDeferred":work==0,"oldResearchFindingsReused":false,"externalEffectsAuthorized":false}),Value::Null)));}
    let(_,name,method,partition,proofs)=unique.into_values().next().unwrap();
    let mut query=q.clone();query["researchSkill"]=method.clone();query["freshResearchObjectiveTransferReviewed"]=json!(true);
    let preview=research_explanatory_agenda::study(&query,c)?;
    let pin=s.project_competence_catalog["methodPins"].as_array().into_iter().flatten().find(|p|p["artifactDigest"]==method["digest"]);
    let local=method["digest"].as_str().and_then(|id|observed_origins.get(id));if pin.is_none()&&local.is_none(){return Err("E_INTEGRITY: retained project research method has no current original evidence pin".into());}
    let binding=json!({"project":s.project_competence_catalog["project"],"selectedProjectMethod":name,"methodDigest":method["digest"],
        "selectedProjectMethodPin":pin,"actualObservedSharedContinuityMethod":local.map(|v|&v["digest"]),"sourceDependencies":if let Some(pin)=pin{pin["sourceDependencies"].clone()}else{local.unwrap()["body"]["sourceDependencies"].clone()},"historicalValuesReused":false,"externalEffectsAuthorized":false});
    if preview["state"]!="review-original-explanatory-evidence"{return Ok(Some((preview,binding)));}
    query["scopeDigest"]=preview["scopeDigest"].clone();query["selectedStudy"]=partition;
    let mut binding=binding;binding["actualFreshUniqueTypedRoleCorrespondence"]=json!(proofs);binding["actualMethodCorrespondenceProgress"]=json!(progress);
    let result=match research_explanatory_agenda::study(&query,c){
        Ok(a)=>a,
        Err(e) if e.starts_with("E_SCOPE")||e.starts_with("E_EVIDENCE")=>{
            let mut r=preview;r["automaticFreshRoleBindingBlocker"]=json!(e);r
        }
        Err(e)=>return Err(e)
    };
    Ok(Some((result,binding)))
}
