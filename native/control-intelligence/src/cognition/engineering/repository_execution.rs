//! Execute an original, source-linked repository function in the shared pure
//! WP09 runtime. No host language initialization, filesystem, network,
//! process execution, or source mutation is admitted.
use super::{analysis,digest,repository,required,resident_bytes};
use crate::cognition::continuation;
use serde_json::{json,Value};
use std::sync::atomic::{AtomicBool,Ordering};

fn binding(q:&Value)->Result<String,String>{
    digest("control.engineering.repository-execution-input",&json!({"snapshot":required(q,"snapshot")?,"entry":required(q,"entry")?,"input":required(q,"input")?}))
}
fn suspended(state:&Value,blocker:Value)->Result<Value,String>{
    Ok(json!({"state":"suspended","complete":false,"objectiveComplete":false,"blocker":blocker,
        "checkpoint":{"state":state,"digest":digest("control.engineering.repository-execution-cursor",state)?},
        "progress":{"stage":state["phase"],"nativeStepsTotal":state["nativeSteps"]},
        "externalEffectsAuthorized":false,"ambientCodeExecuted":false}))
}
pub(super) fn run(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let pin=binding(q)?;
    let mut state=if let Some(cursor)=q.get("checkpoint"){
        let state=required(cursor,"state")?;
        if cursor["digest"]!=digest("control.engineering.repository-execution-cursor",state)?||
            !matches!(state["schema"].as_str(),Some("asterion.control.repository-execution-cursor/1"|"asterion.control.repository-execution-cursor/2"))||state["binding"]!=pin{
            return Err("E_REVISION: original repository execution input or cursor changed".into());
        }state.clone()
    }else{
        if q["snapshot"]["files"].as_array().ok_or("E_SOURCE: repository snapshot required")?.iter().any(|f|f.get("syntax").is_some()){
            return Err("E_SCOPE: source execution requires native linkage from original bytes".into());}
        json!({"schema":"asterion.control.repository-execution-cursor/2","binding":pin,"phase":"link","nativeSteps":0})
    };
    state["schema"]=json!("asterion.control.repository-execution-cursor/2");
    if cancel.load(Ordering::Acquire){return suspended(&state,json!({"kind":"interrupted"}));}
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
    let held=resident_bytes(q)?.saturating_mul(2).saturating_add(resident_bytes(&state)?.saturating_mul(2));
    let Some(available)=memory.checked_sub(held).filter(|m|*m>0)else{return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)}));};
    if q["entry"]["language"]=="rust"&&state.get("rustInputProjection").is_none(){
        match super::rust_repository::validate_inputs(&q["snapshot"],&q["entry"],std::iter::once(required(q,"input")?)){
            Ok(profile)=>state["rustInputProjection"]=profile,
            Err(error)=>return Ok(json!({"schema":"asterion.control.repository-source-execution/1","state":"repository-computation-unresolved",
                "complete":true,"objectiveComplete":false,"blocked":true,"blocker":{"kind":"original-input-projection","detail":error},
                "sourceExecutionObserved":false,"ambientCodeExecuted":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"generalEngineeringQualified":false})),
        }
    }
    if state["phase"]=="link"{
        let linked=match repository::import(&json!({"snapshot":q["snapshot"],"entry":q["entry"],"grant":{"memoryBytes":available}}),cancel){
            Ok(linked)=>linked,
            Err(error) if error.starts_with("E_CANCELLED")=>return suspended(&state,json!({"kind":"interrupted"})),
            Err(error) if error.starts_with("E_RESOURCE")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":error})),
            Err(error)=>return Ok(json!({"schema":"asterion.control.repository-source-execution/1","state":"repository-computation-unresolved",
                "complete":true,"objectiveComplete":false,"blocked":true,"blocker":{"kind":"source-linkage","detail":error},
                "sourceExecutionObserved":false,"ambientCodeExecuted":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"generalEngineeringQualified":false})),
        };
        if q["entry"]["language"]=="java"{
            match crate::reasoning::source::java_values::validate_input(&linked["originalEntryBinding"],required(q,"input")?){
                Ok(profile)=>state["javaInputProjection"]=profile,
                Err(error)=>return Ok(json!({"schema":"asterion.control.repository-source-execution/1","state":"repository-computation-unresolved","complete":true,"objectiveComplete":false,"blocked":true,"blocker":{"kind":"original-input-projection","detail":error},"sourceExecutionObserved":false,"ambientCodeExecuted":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"generalEngineeringQualified":false})),
            }
        }
        if q["entry"]["language"]=="kotlin"{
            let projection=linked["originalEntryBinding"]["inputProjection"].clone();
            if !super::source_projection::matches(&projection,required(q,"input")?)?{
                return Ok(json!({"schema":"asterion.control.repository-source-execution/1","state":"repository-computation-unresolved","complete":true,"objectiveComplete":false,"blocked":true,
                    "blocker":{"kind":"original-input-projection","detail":"input falls outside exact Kotlin source value parameter types"},"sourceExecutionObserved":false,"ambientCodeExecuted":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"generalEngineeringQualified":false}));
            }
            state["kotlinInputProjection"]=projection;
        }
        if matches!(q["entry"]["language"].as_str(),Some("typescript"|"c"|"cpp")){
            let projection=linked["originalEntryBinding"]["inputProjection"].clone();
            if !super::source_projection::matches(&projection,required(q,"input")?)?{
                return Ok(json!({"schema":"asterion.control.repository-source-execution/1","state":"repository-computation-unresolved","complete":true,"objectiveComplete":false,"blocked":true,"blocker":{"kind":"original-input-projection","detail":"input falls outside exact original typed source value projection"},"sourceExecutionObserved":false,"ambientCodeExecuted":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"generalEngineeringQualified":false}));}
            state["typedOriginalInputProjection"]=projection;state["typedOriginalReturnProjection"]=linked["originalEntryBinding"]["returnProjection"]["shape"].clone();
        }
        analysis::pure_closed(&linked["program"])?;
        if q["entry"]["language"]=="rust"{state["rustReturnProjection"]=linked["originalEntryBinding"]["returnProjection"].clone();}
        state["identity"]=json!({"snapshotDigest":linked["snapshotDigest"],"closureDigest":linked["closureDigest"],"programDigest":linked["programDigest"],
            "entry":q["entry"],"sourceClosure":linked["sourceClosure"],"resolvedSymbols":linked["resolvedSymbols"]});
        state["vm"]=continuation::start(&linked["program"],required(q,"input")?)?;
        state["phase"]=json!("execute");
        return suspended(&state,Value::Null);
    }
    if state["phase"]!="execute"{return Err("E_CHECKPOINT: repository source execution phase".into());}
    let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(available);
    let result=continuation::resume(required(&state,"vm")?,&grant,cancel)?;
    state["nativeSteps"]=result["receipt"]["totalSteps"].clone();
    if result["state"]=="suspended"{
        state["vm"]=result["checkpoint"].clone();let mut blocker=result["blocker"].clone();
        super::include_parent_memory(&mut blocker,held);
        return suspended(&state,blocker);
    }
    let scalar_compatible=(state["rustReturnProjection"]!="boolean"||result["result"].is_boolean())&&(state["typedOriginalReturnProjection"].is_null()||result["state"]!="completed"||super::source_projection::matches_value_shape(&state["typedOriginalReturnProjection"],&result["result"])?);
    let complete=result["state"]=="completed"&&scalar_compatible;
    let blocker=if !scalar_compatible&&result["state"]=="completed"{json!({"kind":"original-return-projection","detail":"native result does not satisfy original declared source return projection"})}else{result["blocker"].clone()};
    Ok(json!({"schema":"asterion.control.repository-source-execution/1","state":if complete{"repository-computed"}else{"repository-computation-unresolved"},
        "complete":true,"objectiveComplete":complete,"blocked":!complete,"identity":state["identity"],
        "result":result["result"],"receipt":result["receipt"],"blocker":blocker,"sourceExecutionObserved":complete,"rustReturnProjection":state["rustReturnProjection"],"rustInputProjection":state["rustInputProjection"],"javaInputProjection":state["javaInputProjection"],"kotlinInputProjection":state["kotlinInputProjection"],"typedOriginalInputProjection":state["typedOriginalInputProjection"],"typedOriginalReturnProjection":state["typedOriginalReturnProjection"],
        "scope":"original source-linked pure native program; no host-language runtime equivalence or publication",
        "ambientCodeExecuted":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"generalEngineeringQualified":false,
        "progress":{"stage":"complete","nativeStepsTotal":state["nativeSteps"]}}))
}
