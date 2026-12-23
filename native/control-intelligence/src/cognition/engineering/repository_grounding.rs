//! Ground an executable concept in exact original repository source, not a
//! caller-supplied replacement program. The existing independent grounding
//! evaluator remains the authority for finite behavioral agreement.
use super::{digest,required,repository,resident_bytes};
use crate::cognition::language;
use serde_json::{json,Value};
use std::{collections::BTreeSet,sync::atomic::{AtomicBool,Ordering}};

fn binding(q:&Value,model:&Value)->Result<String,String>{
    digest("control.engineering.repository-grounding-input",&json!({
        "snapshot":required(q,"snapshot")?,"entry":required(q,"entry")?,"model":model["revision"],
        "lexicalEvidence":required(q,"lexicalEvidence")?,"observations":required(q,"observations")?,
        "evaluation":required(q,"evaluation")?,"sourceDependencies":q["sourceDependencies"],"expectedSourceIdentity":q["expectedSourceIdentity"]
    }))
}
fn suspended(state:&Value,blocker:Value)->Result<Value,String>{
    Ok(json!({"state":"suspended","complete":false,"objectiveComplete":false,"blocker":blocker,
        "checkpoint":{"state":state,"digest":digest("control.engineering.repository-grounding-cursor",state)?},
        "progress":{"stage":state["phase"],"quanta":state["quanta"]},"externalEffectsAuthorized":false,"activationAuthorized":false}))
}
pub(crate) fn run(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    if q.get("candidates").is_some(){return Err("E_SCOPE: original repository grounding constructs its candidate from exact source only".into());}
    let bootstrap;
    let model=match q.get("model"){
        Some(model)=>model,
        None=>{bootstrap=language::execute_cancelable(&json!({"operation":"cognition.language.bootstrap"}),cancel)?["model"].clone();&bootstrap}
    };
    let pin=binding(q,model)?;
    let mut state=if let Some(cursor)=q.get("checkpoint"){
        let state=required(cursor,"state")?;
        if cursor["digest"]!=digest("control.engineering.repository-grounding-cursor",state)?||state["binding"]!=pin||
            state["schema"]!="asterion.control.repository-grounding-cursor/1"{return Err("E_REVISION: original repository grounding source, evidence or cursor changed".into());}
        state.clone()
    }else{
        if q["snapshot"]["files"].as_array().ok_or("E_SOURCE: original repository snapshot")?.iter().any(|row|row.get("syntax").is_some()){
            return Err("E_SCOPE: repository grounding requires native linkage from original source bytes".into());}
        json!({"schema":"asterion.control.repository-grounding-cursor/1","binding":pin,"phase":"link","quanta":0})
    };
    if cancel.load(Ordering::Acquire){return suspended(&state,json!({"kind":"interrupted"}));}
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
    let owned_model=if q.get("model").is_none(){resident_bytes(model)?.saturating_mul(2)}else{0};
    let reserve=resident_bytes(q)?.saturating_mul(2).saturating_add(resident_bytes(&state)?.saturating_mul(2)).saturating_add(owned_model);
    let Some(available)=memory.checked_sub(reserve).filter(|v|*v>0)else{return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(1)}));};
    let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(available);
    state["quanta"]=json!(state["quanta"].as_u64().ok_or("E_CHECKPOINT: repository grounding progress")?.checked_add(1).ok_or("E_RESOURCE: repository grounding work counter")?);
    if state["phase"]=="link"{
        let fit=super::observations(required(q,"observations")?,true)?;
        let evaluation=super::observations(required(q,"evaluation")?,false)?;
        let rust_projection=if q["entry"]["language"]=="rust"{Some(super::source_projection::rust(&super::rust_repository::validate_inputs(&q["snapshot"],&q["entry"],fit.iter().chain(&evaluation).map(|row|&row.input))?)?)}else{None};
        let linked=match repository::import(&json!({"snapshot":q["snapshot"],"entry":q["entry"],"grant":grant}),cancel){
            Ok(linked)=>linked,
            Err(error) if error.starts_with("E_CANCELLED:")=>return suspended(&state,json!({"kind":"interrupted"})),
            Err(error) if error.starts_with("E_RESOURCE:")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":available.saturating_mul(2).saturating_add(reserve),"detail":error})),
            Err(error)=>return Err(error),
        };
        if let Some(expected)=q.get("expectedSourceIdentity"){
            if expected["entry"]!=q["entry"]||["snapshotDigest","closureDigest","programDigest"].iter().any(|field|expected[*field]!=linked[*field]){
                return Err("E_REVISION: original source grounding differs from the observed original execution".into());
            }
        }
        let mut roots=BTreeSet::new();
        roots.insert(format!("repository-closure:{}",linked["closureDigest"].as_str().ok_or("E_INVARIANT: original source closure pin")?));
        for row in linked["sourceClosure"].as_array().ok_or("E_INVARIANT: original source closure")?{
            roots.insert(format!("sha256:{}",row["sourceSha256"].as_str().ok_or("E_INVARIANT: original source byte pin")?));
        }
        if let Some(dependencies)=q.get("sourceDependencies"){
            for source in dependencies.as_array().ok_or("E_TYPE: retained source dependencies")?{
                roots.insert(source.as_str().filter(|v|!v.is_empty()).ok_or("E_SOURCE: retained source identity")?.to_owned());
            }
        }
        if evaluation.iter().any(|row|roots.contains(&row.source_root)){
            return Err("E_SCOPE: original repository source roots cannot be used as independent evaluation".into());
        }
        state["candidate"]=json!({"program":linked["program"],"trainingRoots":roots});
        state["sourceIdentity"]=json!({"entry":q["entry"],"snapshotDigest":linked["snapshotDigest"],"closureDigest":linked["closureDigest"],
            "programDigest":linked["programDigest"],"sourceClosure":linked["sourceClosure"],"sourceRoots":roots});
        if q["entry"]["language"]=="java"{
            let projection=super::source_projection::java(&linked["originalEntryBinding"])?;
            for row in fit.iter().chain(&evaluation){if !super::source_projection::matches(&projection,&row.input)?{return Err("E_SCOPE: original Java grounding evidence is outside source input projection".into());}}
            state["candidate"]["inputProjection"]=projection.clone();state["sourceIdentity"]["inputProjection"]=projection;
        }else if q["entry"]["language"]=="kotlin"{
            let projection=linked["originalEntryBinding"]["inputProjection"].clone();
            for row in fit.iter().chain(&evaluation){if !super::source_projection::matches(&projection,&row.input)?{return Err("E_SCOPE: original Kotlin grounding evidence is outside source input projection".into());}}
            state["candidate"]["inputProjection"]=projection.clone();state["sourceIdentity"]["inputProjection"]=projection;
        }else if let Some(projection)=rust_projection{state["candidate"]["inputProjection"]=projection.clone();state["sourceIdentity"]["inputProjection"]=projection;}
        state["phase"]=json!("ground");
        return suspended(&state,Value::Null);
    }
    if state["phase"]!="ground"{return Err("E_CHECKPOINT: repository grounding stage".into());}
    let mut request=json!({"operation":"cognition.language.ground","model":model,"lexicalEvidence":q["lexicalEvidence"],
        "candidates":[state["candidate"]],"observations":q["observations"],"evaluation":q["evaluation"],"grant":grant});
    if let Some(cursor)=state.get("inner"){request["checkpoint"]=cursor.clone();}
    let mut result=language::execute_cancelable(&request,cancel)?;
    if result["state"]=="suspended"{
        state["inner"]=result["checkpoint"].clone();let mut blocker=result["blocker"].clone();
        super::include_parent_memory(&mut blocker,reserve);
        return suspended(&state,blocker);
    }
    result["schema"]=json!("asterion.control.repository-grounded-concept/1");
    result["sourceIdentity"]=state["sourceIdentity"].clone();
    result["candidateDerivedFromOriginalSource"]=json!(true);
    result["activationAuthorized"]=json!(false);result["externalEffectsAuthorized"]=json!(false);
    result["objectiveComplete"]=json!(false);result["complete"]=json!(true);
    Ok(result)
}
