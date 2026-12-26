//! Bridge objective-backward synthesis to the existing owned language, native
//! skill and hybrid Work compiler. No new executor or connector authority.
use serde_json::{json,Value};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool,Ordering};
use super::{goal_workflow_discovery as discovery,hybrid_workflow,integration,native_skill};
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.trim().is_empty()).ok_or_else(||format!("E_TYPE: goal workflow {k}"))}
fn catalog(q:&Value)->R<Value>{
    if q["catalog"].is_null(){
        // A purely local skill graph has no worker catalog. An empty
        // descriptive catalog does not assert any available remote service.
        let mut body=json!({"schema":"asterion.control.integration-catalog/1","provider":"native-local-no-connectors",
            "descriptors":[],"delegated":[],"externalEffectsAuthorized":false,"catalogDoesNotAuthorizeExecution":true});
        body["catalogRevision"]=json!(sha(&body.to_string()));return Ok(body);
    }
    integration::compose_catalog(&json!({"worker":q["catalog"],"partners":[]}))?;
    Ok(q["catalog"].clone())
}
fn analysis(objective:&str,caps:&[discovery::Capability],memory:u64,c:&AtomicBool)->R<Value>{
    if caps.is_empty(){return Ok(Value::Null);}
    let descriptors:Vec<_>=caps.iter().take(96).map(|cap|json!({"id":cap.id,"title":cap.title,
        "description":format!("{} Produces typed roles {}.",cap.purpose,cap.outputs.iter().map(|p|p.path.as_str()).collect::<Vec<_>>().join(", ")),
        "inputFields":["objective"],"sourceKind":"exact-reviewed-native-skill","pure":true,"publicationAuthorized":false})).collect();
    let model=control_language_structure::embedded::model(memory)?;
    let semantic=control_language_structure::embedded_semantic::model(model,memory)?;
    let boundary=control_language_structure::embedded_boundary::model(memory)?;
    control_language_structure::objective::formulate_document(model,Some(semantic),Some(boundary),objective,&descriptors,memory,c)
}
/// Materialize only the selected pure native nodes. The existing hybrid
/// compiler independently validates each capsule, exact typed edges, source
/// contracts and graph order. Read mechanisms remain acquisition proposals
/// until their actual reviewed source output exists.
fn materialize(draft:&Value,skills:&BTreeMap<String,Value>)->R<Value>{
    let mut nodes=Vec::new();
    for n in draft["body"]["nodes"].as_array().ok_or("E_TYPE: discovered workflow nodes")?{
        let cap=skills.get(st(n,"capabilityId")?).ok_or("E_SCOPE: discovered native skill not retained")?;
        if cap["digest"]!=n["capabilityDigest"]{return Err("E_INTEGRITY: discovered native skill changed".into());}
        nodes.push(json!({"id":n["id"],"kind":"native","capsule":cap,"inputs":n["inputs"],"after":[]}));
    }
    Ok(json!({"nodes":nodes,"links":draft["body"]["links"]}))
}
pub(super) fn discover(q:&Value,c:&AtomicBool,allow_local_compile:bool)->R<Value>{
    let objective=st(q,"objective")?;
    let catalog=catalog(q)?;
    let mut skills=BTreeMap::new();let mut caps=Vec::new();
    for(name,cap)in q["skills"].as_object().into_iter().flatten().take(96){
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: native goal synthesis".into());}
        // Retained capsules are authenticated by the existing actual skill
        // validator, not a caller-declared abstract capability signature.
        native_skill::validate_capsule(cap)?;
        caps.push(discovery::capability(name,cap)?);skills.insert(name.clone(),cap.clone());
    }
    let mut input=q.clone();
    input["readMechanisms"]=catalog["descriptors"].clone();
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
    input["nativeObjectiveAnalysis"]=match analysis(objective,&caps,memory,c){
        Ok(a)=>a,
        Err(e) if c.load(Ordering::Acquire)=>return Err(e),
        // A weak/missing linguistic model cannot fabricate a semantic match.
        // Exact typed output-role witnesses still allow a reviewable proposal.
        Err(_)=>Value::Null,
    };
    let mut draft=discovery::synthesize(&input,&caps,c)?;
    super::goal_source_discovery::attach(&input,&mut draft,c)?;
    let graph=materialize(&draft,&skills)?;
    let ready=draft["state"]=="review-source-derived-workflow";
    let reviewed=q["reviewedDraftDigest"].as_str()==draft["digest"].as_str();
    let actual_sources=q["sourceObservations"].as_array().is_some_and(|o|!o.is_empty());
    let unresolved_constraints=input["nativeObjectiveAnalysis"]["constraintClauses"].as_array().is_some_and(|a|!a.is_empty());
    if ready&&(reviewed||allow_local_compile&&!actual_sources&&!unresolved_constraints){
        if unresolved_constraints&&q["originalObjectiveConstraintsReviewed"]!=true{
            return Ok(json!({"state":"workflow-original-constraints-review-required","draft":draft,"partialGraph":graph,
                "unresolvedClauses":input["nativeObjectiveAnalysis"]["constraintClauses"],"externalEffectsAuthorized":false}));
        }
        let result=hybrid_workflow::compile(&json!({"catalog":catalog,"objective":objective,"nodes":graph["nodes"],"links":graph["links"],"grant":q["grant"]}),c)?;
        return Ok(json!({"state":result["state"],"definition":result["definition"],"nativeObjectivePlan":{"originalObjective":objective,
            "graphNodeCount":graph["nodes"].as_array().map(Vec::len).unwrap_or(0),"graphLinkCount":graph["links"].as_array().map(Vec::len).unwrap_or(0),
            "sourceContractsUsed":true,"userSuppliedGraph":false,"goalBackwardDraft":draft,"noValuesInvented":true},
            "noConnectorExecuted":true,"externalEffectsAuthorized":false}));
    }
    let missing=draft["body"]["missingEvidence"].clone();
    let state=draft["state"].as_str().unwrap_or("workflow-competence-unresolved");
    // Match the existing dialogue's focused-input contract only when the
    // target and producer choices are uniquely established.
    if allow_local_compile&&state=="workflow-evidence-unresolved"&&!actual_sources{
        let ambiguous=missing.as_array().into_iter().flatten().any(|m|m["reason"]!="no established producer or original observation");
        let reqs=missing.as_array().into_iter().flatten().map(|m|{
            let contract=draft["body"]["nodes"].as_array().into_iter().flatten().find(|n|n["id"]==m["node"]).map(|n|&n["capabilityDigest"]);
            json!({"node":m["node"],"inputPath":m["inputPath"],"originalSourceContract":contract,"acquisitionObjective":m["acquisitionObjective"]})
        }).collect::<Vec<_>>();
        return Ok(json!({"state":"workflow-objective-inputs-unresolved","originalObjective":objective,"partialGraph":graph,"missingInputs":reqs,
            "unresolvedClauses":if ambiguous||unresolved_constraints{json!([{"reason":"Original producer or objective constraint requires separate review"}])}else{json!([])},
            "selectionWitnesses":draft["body"]["alternativeGoals"],"bindingWitnesses":draft["body"]["inputBindings"],
            "goalBackwardDraft":draft,"noValuesInvented":true,"externalEffectsAuthorized":false}));
    }
    Ok(json!({"state":state,"draft":draft,"partialGraph":graph,"missingInputs":missing,"unresolvedClauses":input["nativeObjectiveAnalysis"]["constraintClauses"],
        "externalEffectsAuthorized":false,"ownerReviewRequired":true}))
}
