//! Durable repository engineering: acquire reusable structures from exact
//! source, fit a repair against observations, reconstruct and re-link the
//! original module, then assess independent target and caller observations.
//! All stages run without external effects or automatic publication.
use super::{digest,required,repository,repository_revision,grammar,search,evaluation,resident_bytes};
use serde_json::{json,Value};
use std::{collections::BTreeSet,sync::atomic::{AtomicBool,Ordering}};

fn binding(q:&Value)->Result<String,String>{
    digest("control.engineering.repository-workflow-input",&json!({"snapshot":required(q,"snapshot")?,"entry":required(q,"entry")?,
        "referenceEntries":q["referenceEntries"],"observations":required(q,"observations")?,"checks":required(q,"checks")?}))
}
fn suspended(state:&Value,blocker:Value)->Result<Value,String>{
    Ok(json!({"state":"suspended","complete":false,"objectiveComplete":false,"blocker":blocker,"progress":{"stage":state["phase"],"quanta":state["quanta"]},
        "checkpoint":{"state":state,"digest":digest("control.engineering.repository-workflow-checkpoint",state)?},"publicationAuthorized":false}))
}
fn completed(state:&Value,phase:&str,detail:Value)->Value{
    json!({"schema":"asterion.control.repository-repair-workflow/1","state":phase,"complete":true,"objectiveComplete":false,
        "detail":detail,"proposal":state["proposal"],"assessment":state["results"],"publicationAuthorized":false,"externalEffectsAuthorized":false,
        "generalRepositoryQualification":false,"progress":{"stage":"complete","quanta":state["quanta"]}})
}
pub(super) fn run(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let input_pin=binding(q)?;
    let mut state=if let Some(cursor)=q.get("checkpoint"){
        let state=required(cursor,"state")?;
        if cursor["digest"]!=digest("control.engineering.repository-workflow-checkpoint",state)?||state["binding"]!=input_pin||state["schema"]!="asterion.control.repository-repair-cursor/1"{
            return Err("E_REVISION: repository engineering cursor or original input changed".into());
        }state.clone()
    }else{
        super::observations(required(q,"observations")?,true)?;
        if q["snapshot"]["files"].as_array().ok_or("E_SOURCE: repository snapshot")?.iter().any(|row|row.get("syntax").is_some()){
            return Err("E_SCOPE: repository workflow requires native syntax from exact sources".into());
        }
        json!({"schema":"asterion.control.repository-repair-cursor/1","binding":input_pin,"phase":"link","quanta":0,"results":[]})
    };
    if cancel.load(Ordering::Acquire){return suspended(&state,json!({"kind":"interrupted"}));}
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
    let reserve=resident_bytes(q)?.saturating_mul(2).saturating_add(resident_bytes(&state)?.saturating_mul(2));
    let Some(available)=memory.checked_sub(reserve).filter(|m|*m>0)else{return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(1)}));};
    let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(available);
    let phase=state["phase"].as_str().ok_or("E_CHECKPOINT: repository workflow stage")?.to_owned();
    state["quanta"]=json!(state["quanta"].as_u64().ok_or("E_CHECKPOINT: repository workflow quantum")?.checked_add(1).ok_or("E_RESOURCE: repository workflow counter")?);
    let mut blocker=Value::Null;
    match phase.as_str(){
        "link"=>{
            let mut entries=vec![q["entry"].clone()];
            if let Some(refs)=q.get("referenceEntries"){entries.extend(refs.as_array().ok_or("E_TYPE: source reference entries")?.iter().cloned());}
            let mut seen=BTreeSet::new();let mut corpus=vec![];
            for entry in entries{
                if cancel.load(Ordering::Acquire){return suspended(&state,json!({"kind":"interrupted"}));}
                if !seen.insert(digest("control.engineering.repository-entry",&entry)?){continue;}
                let linked=repository::import(&json!({"snapshot":q["snapshot"],"entry":entry,"grant":grant}),cancel)?;
                if entry==q["entry"]{state["snapshotDigest"]=linked["snapshotDigest"].clone();state["baseProgram"]=linked["program"].clone();}
                corpus.push(json!({"sourceRoot":format!("repository-closure:{}",linked["closureDigest"].as_str().ok_or("E_INVARIANT: source closure digest")?),
                    "sourceDigest":linked["programDigest"],"sourceLineage":linked["sourceClosure"].as_array().into_iter().flatten().map(|u|format!("sha256:{}",u["sourceSha256"].as_str().unwrap_or(""))).collect::<Vec<_>>(),"program":linked["program"]}));
            }
            state["corpus"]=json!(corpus);state["phase"]=json!("acquire");
        },
        "acquire"=>{
            let request=if let Some(cursor)=state.get("inner"){json!({"checkpoint":cursor,"grant":grant})}else{json!({"corpus":state["corpus"],"start":"any","grant":grant})};
            let result=grammar::acquire_grammar(&request,cancel)?;
            if result["state"]=="acquired"{state["grammar"]=result["grammar"].clone();state.as_object_mut().unwrap().remove("inner");state.as_object_mut().unwrap().remove("corpus");state["phase"]=json!("repair");}
            else {state["inner"]=result["checkpoint"].clone();state.as_object_mut().unwrap().remove("corpus");blocker=result["blocker"].clone();}
        },
        "repair"=>{
            let cursor=if let Some(cp)=state.get("inner"){cp.clone()}else{search::start_search(&json!({"program":state["baseProgram"],"grammar":state["grammar"],"observations":q["observations"]}),true)?};
            let result=search::resume_search(&cursor,&grant,cancel)?;
            match result["state"].as_str().unwrap_or(""){
                "candidate"=>{state["candidate"]=result["candidate"].clone();state["phase"]=json!("propose");state.as_object_mut().unwrap().remove("baseProgram");state.as_object_mut().unwrap().remove("grammar");state.as_object_mut().unwrap().remove("inner");},
                "suspended"=>{state["inner"]=result["checkpoint"].clone();state.as_object_mut().unwrap().remove("baseProgram");state.as_object_mut().unwrap().remove("grammar");blocker=result["reason"].clone();},
                "already-satisfies-evidence"=>return Ok(completed(&state,"original-satisfies-fit",json!({"reason":"no repair supported by fit evidence","receipt":result["receipt"]}))),
                "grammar-exhausted"|"blocked"=>return Ok(completed(&state,"repository-repair-unresolved",json!({"reason":result["reason"],"receipt":result["receipt"],"moreEvidenceOrMechanismsRequired":true}))),
                _=>return Err("E_INVARIANT: repository repair search state".into()),
            }
        },
        "propose"=>{
            let proposal=repository_revision::propose(&json!({"snapshot":q["snapshot"],"entry":q["entry"],"snapshotDigest":state["snapshotDigest"],
                "candidate":state["candidate"],"checks":q["checks"],"grant":grant}),cancel)?;
            state["proposal"]=proposal;state.as_object_mut().unwrap().remove("candidate");state["assessmentIndex"]=json!(0);state["assessmentRole"]=json!(0);state["phase"]=json!("assess");
        },
        "assess"=>{
            let index=state["assessmentIndex"].as_u64().ok_or("E_CHECKPOINT: repository assessment index")? as usize;
            let role=state["assessmentRole"].as_u64().ok_or("E_CHECKPOINT: repository assessment role")? as usize;
            let fields=["originalBehavior","relinkedBehavior","constructedBehavior"];
            let jobs=state["proposal"]["assessmentJobs"].as_array().ok_or("E_CHECKPOINT: repository assessment jobs")?;
            if index>=jobs.len(){
                let results=state["results"].as_array().ok_or("E_CHECKPOINT: repository assessment results")?;
                let passes=results.iter().all(|r|if r["role"]=="originalBehavior"{r["results"].as_array().is_some_and(|rows|rows.iter().filter(|v|v["partition"]=="retention").all(|v|v["passed"]==true))}else{r["passed"]==true});
                state["proposal"]["assessmentState"]=json!(if passes{"declared independent cases passed"}else{"declared independent cases failed"});
                return Ok(completed(&state,if passes{"repository-revision-assessed"}else{"repository-revision-rejected"},json!({"declaredCasesPassed":passes,"qualification":"limited exact-source native program execution; no host Python equivalence or publication"})))
            }
            let role_name=*fields.get(role).ok_or("E_CHECKPOINT: repository assessment role")?;
            let current=jobs[index][role_name].clone();
            if current.is_null(){if role!=2{return Err("E_CHECKPOINT: missing original or revised evaluation cursor".into());}state["assessmentIndex"]=json!(index+1);state["assessmentRole"]=json!(0);}
            else{
                let result=evaluation::resume_evaluation(&current,&grant,cancel)?;
                if result["complete"]==true{
                    let summary=json!({"entry":jobs[index]["entry"],"role":role_name,"passed":result["passed"],"results":result["results"],"programDigest":result["programDigest"],"resultDigest":result["resultDigest"],"evidenceDigest":result["evidenceDigest"]});
                    state["results"].as_array_mut().ok_or("E_CHECKPOINT: repository assessment results")?.push(summary);
                    state["proposal"]["assessmentJobs"][index][role_name]=Value::Null;
                    if role==2{state["assessmentIndex"]=json!(index+1);state["assessmentRole"]=json!(0);}else{state["assessmentRole"]=json!(role+1);}
                }else{state["proposal"]["assessmentJobs"][index][role_name]=result["checkpoint"].clone();blocker=result["blocker"].clone();}
            }
        },
        _=>return Err("E_CHECKPOINT: unknown repository engineering stage".into()),
    }
    if let Some(needed)=blocker["minimumMemoryBytes"].as_u64(){blocker["minimumMemoryBytes"]=json!(needed.saturating_add(reserve));}
    suspended(&state,blocker)
}
