//! Reuse a retained explanatory *method*, not its old findings. Current
//! original documents and observations establish new role correspondences
//! and new rival predictions. Only exact, non-ambiguous typed bindings may
//! enter an automatic local exploratory comparison.
use super::*;
use crate::cognition::research_explanatory_agenda;
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn words(s:&str)->BTreeSet<String>{let mut a=String::new();let mut lower=false;for c in s.chars(){if lower&&c.is_uppercase(){a.push(' ');}a.push(if c.is_alphanumeric(){c.to_lowercase().next().unwrap_or(c)}else{' '});lower=c.is_lowercase();}a.split_whitespace().filter(|w|w.len()>2).map(str::to_owned).collect()}
fn exact_mapping(view:&Value,target:&str,objective:&str,explicit_method:bool)->Option<Value>{
    if view["sameEpisodeIdentityRequiresOwnerReview"]!=false{return None;}
    let choices=view["freshResearchRoleChoices"].as_array()?;
    if choices.is_empty()||choices.len()>9{return None;}
    let mut m=serde_json::Map::new();let mut fields=BTreeSet::new();let intent=words(objective);
    for role in choices{
        let name=role["logicalRole"].as_str()?;
        let options=role["compatibleFreshFields"].as_array()?;
        let mut ranked=options.iter().filter_map(Value::as_str).map(|p|{
            let lexical=words(name).intersection(&words(p)).count();
            let rank=if canon(name)==canon(p){100}else{lexical*10};
            (p,rank)
        }).filter(|(_,r)|*r>0).collect::<Vec<_>>();
        ranked.sort_by(|a,b|b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        let &(chosen,rank)=ranked.first()?;
        if ranked.get(1).is_some_and(|r|r.1==rank)||!fields.insert(chosen){return None;}
        if name==target&&!explicit_method&&intent.intersection(&words(chosen)).next().is_none()&&intent.intersection(&words(name)).next().is_none(){return None;}
        if !role["compatibleFreshFieldEvidence"].as_array().is_some_and(|rows|rows.iter().any(|r|r["field"]==chosen&&r["observedDistinctValues"].as_u64().unwrap_or(0)>1)){
            return None;
        }
        m.insert(name.into(),json!(chosen));
    }
    Some(Value::Object(m))
}
fn disjoint(a:&Value,b:&Value)->bool{
    let left_ids=a["sourceTables"].as_array().into_iter().flatten().filter_map(|r|r["sourceId"].as_str()).collect::<BTreeSet<_>>();
    let left_pins=a["sourceTables"].as_array().into_iter().flatten().filter_map(|r|r["sourceSha256"].as_str()).collect::<BTreeSet<_>>();
    b["sourceTables"].as_array().is_some_and(|rows|rows.iter().all(|r|
        r["sourceId"].as_str().is_some_and(|id|!left_ids.contains(id))&&r["sourceSha256"].as_str().is_some_and(|p|!left_pins.contains(p))))
}
pub(super) fn plan(s:&Interaction,q:&Value,c:&AtomicBool)->Result<Option<(Value,Value)>,String>{
    let mut methods=s.project_competence_catalog["methods"].as_object().cloned().unwrap_or_default();
    let mut observed_origins=BTreeMap::<String,Value>::new();let current_pins=q["sourceObservations"].as_array().into_iter().flatten().flat_map(|r|std::iter::once(r["sourceSha256"].as_str()).flatten().chain(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str))).collect::<BTreeSet<_>>();
    for task in s.discourse["sourceSemanticTaskContinuity"].as_array().into_iter().flatten().take(16){let mut unsigned=task.clone();if let Some(o)=unsigned.as_object_mut(){o.remove("digest");}
        if task["schema"]!="asterion.control.source-semantic-task-continuity/1"||task["digest"].as_str()!=digest("control.source-task-continuity",&unsigned).ok().as_deref()||task["externalEffectsAuthorized"]!=false{continue;}
        let experience=&task["actualObservedReusableProcedure"];let b=&experience["body"];let method=&b["portableResearchMethod"];if b["schema"]!="asterion.control.actual-source-research-procedure-experience/1"||experience["digest"].as_str()!=Some(asterion_store::persistence::hash(b.to_string().as_bytes()).as_str())||
            b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||b["actualIndependentAssessmentCount"].as_u64().unwrap_or(0)<3||b["actualQualifiedProcedureLoss"].as_f64().zip(b["actualBaselineLoss"].as_f64()).is_none_or(|(x,z)|x>=z){continue;}
        let prior=b["fitSourcePins"].as_array().into_iter().flatten().chain(b["independentAssessmentSourcePins"].as_array().into_iter().flatten()).filter_map(Value::as_str).collect::<BTreeSet<_>>();if prior.is_empty()||current_pins.is_empty()||!prior.is_disjoint(&current_pins){continue;}
        let Some(id)=method["digest"].as_str()else{continue;};if id!=asterion_store::persistence::hash(method["body"].to_string().as_bytes())||method["body"]["historicalValuesRetained"]!=false||method["body"]["authorityRetained"]!=false{continue;}
        let alias=format!("observed-research-{}",&id[..12]);if methods.values().any(|m|m["digest"]==id){continue;}methods.insert(alias,method.clone());observed_origins.insert(id.into(),experience.clone());
    }
    let objective=q["objective"].as_str().unwrap_or("");
    let intent=words(objective);
    let mut ranked_methods=Vec::new();
    for(name,method)in &methods{
        if method["body"]["schema"]!="asterion.control.reusable-explanatory-research-skill/1"{continue;}
        let target=method["body"]["targetRole"].as_str().unwrap_or("");
        let role_words=words(target);
        let mut score=intent.intersection(&role_words).count()*16;
        score+=method["body"]["typedExplanatoryRoles"].as_array().into_iter().flatten().filter_map(|r|r["role"].as_str())
            .map(|r|intent.intersection(&words(r)).count()).sum::<usize>();
        if intent.intersection(&words(name)).next().is_some(){score+=20;}
        ranked_methods.push((score,name,method));
    }
    ranked_methods.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.cmp(b.1)));
    let mut candidates=Vec::new();
    for(score,name,method)in ranked_methods.into_iter().take(3){
        let target=method["body"]["targetRole"].as_str().unwrap_or("");
        // A new physical field can be unfamiliar; exact current source
        // typed-role compatibility is the second evidence, not old labels.
        let mut query=q.clone();query["researchSkill"]=method.clone();query["freshResearchObjectiveTransferReviewed"]=json!(true);
        let preview=research_explanatory_agenda::study(&query,c)?;
        let mapped=preview["views"].as_array().into_iter().flatten()
            .filter_map(|v|exact_mapping(v,target,objective,intent.intersection(&words(name)).next().is_some()).map(|m|(v.clone(),m))).collect::<Vec<_>>();
        if mapped.is_empty()&&score==0{continue;}
        candidates.push((score+mapped.len()*4,name.clone(),method.clone(),query,preview,mapped));
    }
    candidates.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    if candidates.is_empty(){return Ok(None);}
    if candidates.get(1).is_some_and(|r|r.0==candidates[0].0){
        return Ok(Some((json!({"state":"review-retained-project-research-method-correspondence",
            "methodAlternatives":candidates.iter().take(6).map(|r|json!({"alias":r.1,"methodDigest":r.2["digest"],"freshSourcePreview":r.4})).collect::<Vec<_>>(),
            "oldResearchFindingsReused":false,"externalEffectsAuthorized":false}),Value::Null)));
    }
    let(_,name,method,mut query,preview,mut mapped)=candidates.remove(0);
    let pin=s.project_competence_catalog["methodPins"].as_array().into_iter().flatten().find(|p|p["artifactDigest"]==method["digest"]);
    let local=method["digest"].as_str().and_then(|id|observed_origins.get(id));if pin.is_none()&&local.is_none(){return Err("E_INTEGRITY: retained project research method has no current original evidence pin".into());}
    let binding=json!({"project":s.project_competence_catalog["project"],"selectedProjectMethod":name,"methodDigest":method["digest"],
        "selectedProjectMethodPin":pin,"actualObservedSharedContinuityMethod":local.map(|v|&v["digest"]),"sourceDependencies":if let Some(pin)=pin{pin["sourceDependencies"].clone()}else{local.unwrap()["body"]["sourceDependencies"].clone()},"historicalValuesReused":false,"externalEffectsAuthorized":false});
    if preview["state"]!="review-original-explanatory-evidence"||mapped.is_empty(){return Ok(Some((preview,binding)));}
    // The automatic choice uses exact source schema and immutable view
    // identity only. Outcomes and their errors do not select construction
    // versus independent assessment.
    mapped.sort_by(|a,b|a.0["viewDigest"].as_str().cmp(&b.0["viewDigest"].as_str()));
    if mapped.len()>1{
        let mut pairs=Vec::new();
        for(i,a)in mapped.iter().enumerate(){for b in mapped.iter().skip(i+1){if disjoint(&a.0,&b.0){pairs.push((a,b));}}}
        if pairs.len()!=1{return Ok(Some((preview,binding)));}
        let(fit,assessment)=pairs[0];
        query["scopeDigest"]=preview["scopeDigest"].clone();
        query["selectedStudy"]=json!({"fitViewDigest":fit.0["viewDigest"],"targetRole":method["body"]["targetRole"],
            "researchRoleBindings":fit.1,"assessmentViewDigest":assessment.0["viewDigest"],"assessmentRoleBindings":assessment.1});
    }else{
        let(fit,m)=&mapped[0];
        query["scopeDigest"]=preview["scopeDigest"].clone();
        query["selectedStudy"]=json!({"fitViewDigest":fit["viewDigest"],"targetRole":method["body"]["targetRole"],"researchRoleBindings":m});
    }
    let result=match research_explanatory_agenda::study(&query,c){
        Ok(a)=>a,
        Err(e) if e.starts_with("E_SCOPE")||e.starts_with("E_EVIDENCE")=>{
            let mut r=preview;r["automaticFreshRoleBindingBlocker"]=json!(e);r
        }
        Err(e)=>return Err(e)
    };
    Ok(Some((result,binding)))
}
