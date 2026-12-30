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
    let descriptors:Vec<_>=caps.iter().map(|cap|json!({"id":cap.id,"title":cap.title,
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
fn validate_multi_outputs(draft:&Value,graph:&Value,skills:&BTreeMap<String,Value>)->R<bool>{
    let body=&draft["body"];
    let owners=body["actualOriginalRequiredIndependentGoalScopes"].as_array();
    let outputs=body["selectedOriginalGoalScopes"].as_array();
    if owners.is_none_or(Vec::is_empty){return Ok(false);}
    let owners=owners.unwrap();let chosen=outputs.filter(|v|v.len()==owners.len()&&v.len()>1).ok_or("E_SCOPE: every independent original output must have its exact closure")?;
    let objective=st(body,"originalObjective")?;let mut seen=std::collections::BTreeSet::new();
    for output in chosen{
        let scope=&output["actualOriginalScope"];let id=st(scope,"scopeId")?;
        if !seen.insert(id)||!owners.iter().any(|r|r==scope){return Err("E_INTEGRITY: original independent output scope changed".into());}
        let a=scope["originalSpan"][0].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("E_INTEGRITY: original output scope span")?;
        let b=scope["originalSpan"][1].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("E_INTEGRITY: original output scope extent")?;
        let raw=objective.get(a..b).filter(|v|!v.is_empty()).ok_or("E_INTEGRITY: exact original output source")?;
        if scope["originalClause"]!=raw||scope["originalClauseSha256"]!=sha(raw){return Err("E_INTEGRITY: original output clause changed".into());}
        let name=st(output,"capabilityId")?;let cap=skills.get(name).ok_or("E_SCOPE: selected output native capability retired")?;
        let node=st(output,"node")?;let n=graph["nodes"].as_array().into_iter().flatten().find(|r|r["id"]==node).ok_or("E_INTEGRITY: original output node absent")?;
        if n["capsule"]["digest"]!=cap["digest"]||!discovery::capability(name,cap)?.outputs.iter().any(|p|output["outputPath"]==p.path&&output["shape"]==p.shape){return Err("E_INTEGRITY: independently selected native output declaration changed".into());}
    }
    Ok(true)
}
/// Compile an explicitly reviewed sealed source-derived draft without parsing
/// the original language again. Reconfirm exact data values from current
/// source bytes, retained skill identities and all typed dependency edges.
pub(super) fn compile_reviewed_goal(q:&Value,draft:&Value,c:&AtomicBool)->R<Value>{
    let body=&draft["body"];
    let objective=st(q,"objective")?;
    if draft["digest"]!=sha(&body.to_string())||body["originalObjective"]!=objective||
        body["status"]!="review-source-derived-workflow"||body["externalEffectsAuthorized"]!=false||
        !body["missingEvidence"].as_array().is_some_and(Vec::is_empty){
        return Err("E_SCOPE: exact complete source-derived workflow draft required".into());
    }
    if body["actualAcquiredRoleTransferMeaningReviewRequired"]==true&&q["reviewedDraftDigest"]!=draft["digest"]{
        return Ok(json!({"state":"workflow-acquired-role-meaning-review-required","draft":draft,"externalEffectsAuthorized":false}));
    }
    discovery::acquired_role_transfer::validate_current(q,draft,c)?;
    let audit=&body["independentOriginalObjectiveCoverageReview"];
    let critical=audit["candidateUnrepresentedModifierSignals"].as_array().into_iter().flatten()
        .any(|m|m["negativePolaritySignal"]==true||m["quantitySignal"]==true);
    if (critical||body["sharedObjectiveAnalysis"]["constraintClauses"].as_array().is_some_and(|v|!v.is_empty()))&&q["originalObjectiveConstraintsReviewed"]!=true{
        return Ok(json!({"state":"workflow-original-constraints-review-required","draft":draft,"externalEffectsAuthorized":false}));
    }
    let mut skills=BTreeMap::new();
    for(name,cap)in q["skills"].as_object().into_iter().flatten(){
        native_skill::validate_capsule(cap)?;skills.insert(name.clone(),cap.clone());
    }
    let graph=materialize(draft,&skills)?;
    let multi=validate_multi_outputs(draft,&graph,&skills)?;
    if multi&&body["actualMultiGoalOriginalInterpretationEstablished"]!=true&&q["reviewedDraftDigest"]!=draft["digest"]{
        return Ok(json!({"state":"workflow-original-multiple-scope-meaning-review-required","draft":draft,"externalEffectsAuthorized":false}));
    }
    let explicit=if q["publicInputsDeclared"]==true&&q["publicInputs"].is_object(){q["publicInputs"].clone()}
        else if let Some((_,tail))=objective.rsplit_once(" with "){serde_json::from_str::<Value>(tail.trim()).unwrap_or(json!({}))}
        else{json!({})};
    discovery::recurrence::validate_plan(q,draft,&graph,&explicit)?;
    let mut bound=std::collections::BTreeSet::new();
    for binding in body["inputBindings"].as_array().ok_or("E_TYPE: exact workflow input witnesses")?{
        let node=st(binding,"node")?;let path=st(binding,"inputPath")?;
        if !bound.insert((node,path)){return Err("E_INTEGRITY: duplicate source-derived input witness".into());}
        let n=graph["nodes"].as_array().unwrap().iter().find(|n|n["id"]==node).ok_or("E_INTEGRITY: selected workflow node absent")?;
        let actual=n["inputs"].pointer(path).ok_or("E_INTEGRITY: selected input absent")?;
        if binding["kind"]=="exact-observed-source-field"{
            let proof=&binding["source"];
            let source=q["sourceObservations"].as_array().into_iter().flatten().find(|r|r["sourceId"]==proof["sourceId"]&&r["sourceScopeDigest"]==proof["sourceScopeDigest"]&&r["sourceSha256"]==proof["sourceSha256"]&&r["originalSourceSelected"]==true&&r["externalEffectsAuthorized"]==false)
                .ok_or("E_SCOPE: original observed workflow field no longer selected")?;
            let pins=|r:&Value|r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<std::collections::BTreeSet<_>>();
            if pins(source)!=pins(proof){return Err("E_INTEGRITY: original selected source upstream witnesses changed".into());}
            let raw=st(source,"sourceJson")?;
            if sha(raw)!=st(proof,"sourceSha256")?{return Err("E_INTEGRITY: original selected source bytes changed".into());}
            let ptr=proof["originalPointer"].as_str().ok_or("E_TYPE: exact original field pointer")?;
            if source.get("selectedPointers").is_some_and(|p|!p.as_array().is_some_and(|p|p.iter().filter_map(Value::as_str).any(|s|ptr==s||ptr.strip_prefix(s).is_some_and(|tail|tail.starts_with('/'))))){
                return Err("E_SCOPE: selected original field scope narrowed".into());
            }
            let doc:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: original observed workflow document")?;
            if source["sourceKind"]==super::source_acoustic_workflow_fields::KIND{
                if super::source_acoustic_workflow_fields::checked(source,&doc).is_none()||proof["sourceKind"]!=source["sourceKind"]||proof["actualMeasurementSourceProjectionNotOriginalFullBytes"]!=true||
                    !source["selectedPointers"].as_array().is_some_and(|rows|rows.iter().any(|p|p.as_str()==Some(ptr)))||
                    proof["actualAcousticMeasurementOriginalLineage"]!=json!({"actualOriginalReviewedSourceSha256":source["actualOriginalReviewedSourceSha256"],"actualExactOriginalMeasurementFieldLineage":doc["actualExactOriginalMeasurementFieldLineage"][ptr]}){return Err("E_INTEGRITY: exact measured source field lineage or selected pointer changed".into());}
            }
            if ptr.is_empty(){
                let role=st(proof,"exactRootArrayRole")?;
                let explicit=proof["actualExplicitlySelectedWholeOriginalRoot"]==true&&source["selectedPointers"].as_array().is_some_and(|v|v.iter().any(|p|p.as_str()==Some("")))&&(doc.is_array()||doc.is_object());
                let legacy=proof["actualExplicitlySelectedWholeOriginalRoot"]!=true&&source.get("selectedPointers").is_none()&&doc.is_array();
                let exact_role=discovery::named_role(role,path)||binding["actualCompleteAcquiredRoleTransferDigest"].is_string()&&binding["actualCurrentAcquiredFieldRole"]==role;
                if !(explicit||legacy)||!exact_role||
                    q["sourceScopes"].as_array().into_iter().flatten().filter(|s|s["sourceId"]==proof["sourceId"]&&s["scopeDigest"]==proof["sourceScopeDigest"]&&s["sourceKind"]==proof["sourceKind"]&&s["name"]==role&&s["ownerSelected"]==true&&s["externalEffectsAuthorized"]==false).count()!=1{
                    return Err("E_SCOPE: exact selected original structured-root role changed".into());
                }
            }
            if doc.pointer(ptr)!=Some(actual)||sha(&actual.to_string())!=st(proof,"observedValueSha256")?{
                return Err("E_INTEGRITY: source-bound workflow value changed".into());}
        }else if binding["kind"]=="explicit-owner-input"{
            if explicit.get(st(binding,"inputKey")?)!=Some(actual)||sha(&actual.to_string())!=st(binding,"valueSha256")?{
                return Err("E_SCOPE: exact original explicit input changed".into());
            }
        }else if binding["kind"]=="exact-original-sequence-derived-input"{
            // The complete recurrence witness above revalidated every
            // actual original item/index/prefix and its exact stage edge.
            if body["originalObservedTransitionRecurrence"].is_null(){return Err("E_SCOPE: unreviewed recurrence-derived input".into());}
        }else{return Err("E_SCOPE: unknown discovered input provenance".into());}
    }
    // No embedded data leaf may appear without an exact selected input
    // witness. A whole array/record input may carry one ancestor pointer.
    fn covered(v:&Value,path:&str,node:&str,bound:&std::collections::BTreeSet<(&str,&str)>)->bool{
        if bound.iter().any(|(n,p)|*n==node&&(path==*p||path.strip_prefix(*p).is_some_and(|r|r.starts_with('/')))){return true;}
        if let Some(m)=v.as_object(){return m.iter().all(|(k,x)|covered(x,&format!("{path}/{}",k.replace('~',"~0").replace('/',"~1")),node,bound));}
        false
    }
    for n in graph["nodes"].as_array().unwrap(){
        if !covered(&n["inputs"],"",st(n,"id")?,&bound){return Err("E_SCOPE: unreviewed static data in source-derived workflow".into());}
    }
    let cat=catalog(q)?;
    let result=hybrid_workflow::compile(&json!({"catalog":cat,"objective":objective,"nodes":graph["nodes"],"links":graph["links"],"grant":q["grant"]}),c)?;
    Ok(json!({"state":result["state"],"definition":result["definition"],"nativeObjectivePlan":{"goalBackwardDraft":draft,
        "originalSourceContractReusedWithoutNewParse":true,"originalSourceCoverageReview":audit,"actualObjectiveFulfillmentEstablished":false},
        "noConnectorExecuted":true,"externalEffectsAuthorized":false}))
}
pub(super) fn discover(q:&Value,c:&AtomicBool,allow_local_compile:bool)->R<Value>{discover_inner(q,c,allow_local_compile,None,None)}
pub(super) fn discover_from_understood_objective(q:&Value,analysis:&Value,profiles:&Value,c:&AtomicBool)->R<Value>{
    let objective=st(q,"objective")?;
    if analysis["originalObjective"]!=objective||analysis["sourceObligationContract"]["originalSha256"].as_str()!=Some(sha(objective).as_str())||
        analysis["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: exact shared ordinary objective analysis required".into());}
    discover_inner(q,c,false,Some(analysis),Some(profiles))
}
pub(super) fn discover_with_source_profiles(q:&Value,c:&AtomicBool,allow_local_compile:bool,profiles:&Value)->R<Value>{
    discover_inner(q,c,allow_local_compile,None,Some(profiles))
}
fn discover_inner(q:&Value,c:&AtomicBool,allow_local_compile:bool,existing:Option<&Value>,profiles:Option<&Value>)->R<Value>{
    let objective=st(q,"objective")?;
    let catalog=catalog(q)?;
    let mut skills=BTreeMap::new();let mut caps=Vec::new();
    for(name,cap)in q["skills"].as_object().into_iter().flatten(){
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: native goal synthesis".into());}
        // Retained capsules are authenticated by the existing actual skill
        // validator, not a caller-declared abstract capability signature.
        native_skill::validate_capsule(cap)?;
        caps.push(discovery::capability(name,cap)?);skills.insert(name.clone(),cap.clone());
    }
    let mut input=q.clone();
    // Only the ordinary native conversation's validated live profile
    // projection can affect bounded search order. A caller-supplied prior
    // JSON body cannot create an asserted actual execution.
    if let Some(m)=input.as_object_mut(){m.remove("priorGoalExecutionProfiles");if profiles.is_none(){m.remove("priorStrategyPlanningChecks");m.remove("priorUnifiedExperienceGraph");m.remove("actualContinualExperienceMemory");m.remove("actualHostRevalidatedDurableExperienceWitnesses");}}
    if let Some(profiles)=profiles{input["priorGoalExecutionProfiles"]=profiles.clone();input["actualOwnerContextSearchContinuationVerified"]=json!(true);}else if let Some(o)=input.as_object_mut(){o.remove("actualOwnerContextSearchContinuationVerified");}
    input["readMechanisms"]=catalog["descriptors"].clone();
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
    input["nativeObjectiveAnalysis"]=if let Some(existing)=existing{existing.clone()}else{match analysis(objective,&caps,memory,c){
        Ok(a)=>a,
        Err(e) if c.load(Ordering::Acquire)=>return Err(e),
        // A weak/missing linguistic model cannot fabricate a semantic match.
        // Exact typed output-role witnesses still allow a reviewable proposal.
        Err(_)=>Value::Null,
    }};
    let mut draft=discovery::synthesize(&input,&caps,c)?;
    super::goal_source_discovery::attach(&input,&mut draft,c)?;
    let graph=materialize(&draft,&skills)?;
    let ready=draft["state"]=="review-source-derived-workflow";
    let multi=if ready{validate_multi_outputs(&draft,&graph,&skills)?}else{false};
    let reviewed=q["reviewedDraftDigest"].as_str()==draft["digest"].as_str();
    let actual_sources=q["sourceObservations"].as_array().is_some_and(|o|!o.is_empty());
    let literal_review=&draft["body"]["independentOriginalObjectiveCoverageReview"];
    let unrepresented_hard_modifiers=literal_review["candidateUnrepresentedModifierSignals"].as_array().into_iter().flatten()
        .any(|m|m["negativePolaritySignal"]==true||m["quantitySignal"]==true);
    let unresolved_constraints=input["nativeObjectiveAnalysis"]["constraintClauses"].as_array().is_some_and(|a|!a.is_empty())||unrepresented_hard_modifiers;
    if ready&&(!multi||draft["body"]["actualMultiGoalOriginalInterpretationEstablished"]==true||reviewed)&&(reviewed||allow_local_compile&&!actual_sources&&!unresolved_constraints&&draft["body"]["originalObservedTransitionRecurrence"].is_null()&&draft["body"]["actualAcquiredRoleTransferMeaningReviewRequired"]!=true){
        discovery::acquired_role_transfer::validate_current(&input,&draft,c)?;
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
