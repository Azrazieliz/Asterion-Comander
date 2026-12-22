//! Durable repository engineering: acquire reusable structures from exact
//! source, fit a repair against observations, reconstruct and re-link the
//! original module, then assess independent target and caller observations.
//! All stages run without external effects or automatic publication.
use super::{digest,required,repository,repository_revision,grammar,search,evaluation,resident_bytes};
use serde_json::{json,Value};
use std::{collections::BTreeSet,sync::atomic::{AtomicBool,Ordering}};

fn binding(q:&Value)->Result<String,String>{
    let mut value=json!({"snapshot":required(q,"snapshot")?,"entry":required(q,"entry")?,
        "referenceEntries":q["referenceEntries"],"observations":required(q,"observations")?,"checks":required(q,"checks")?});
    if let Some(entries)=q.get("automaticReferenceEntries"){value["automaticReferenceEntries"]=entries.clone();}
    digest("control.engineering.repository-workflow-input",&value)
}
fn suspended(state:&Value,blocker:Value)->Result<Value,String>{
    Ok(json!({"state":"suspended","complete":false,"objectiveComplete":false,"blocker":blocker,"progress":{"stage":state["phase"],"quanta":state["quanta"],"sourceReferencesProcessed":state["linkIndex"]},
        "checkpoint":{"state":state,"digest":digest("control.engineering.repository-workflow-checkpoint",state)?},"publicationAuthorized":false}))
}
fn completed(state:&Value,phase:&str,detail:Value)->Value{
    json!({"schema":"asterion.control.repository-repair-workflow/1","state":phase,"complete":true,"objectiveComplete":false,
        "detail":detail,"proposal":state["proposal"],"assessment":state["results"],"referenceDiscovery":state["referenceDiscovery"],"candidateSourceRejections":state.get("candidateSourceRejections").cloned().unwrap_or_else(||json!([])),"publicationAuthorized":false,"externalEffectsAuthorized":false,
        "generalRepositoryQualification":false,"progress":{"stage":"complete","quanta":state["quanta"]}})
}
fn expand_sources(state:&mut Value,cursor:u64,total:u64){
    // Fairly grow the acquisition batch after actual fit work; this is a
    // scheduling policy, not a ceiling or a reason to discard the frontier.
    let acquired=cursor.saturating_sub(state["manualReferenceCount"].as_u64().unwrap_or(cursor));
    state["linkLimit"]=json!(total.min(cursor.saturating_add(acquired.max(1))));
    state["phase"]=json!("link");
}
pub(super) fn run(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let input_pin=binding(q)?;
    let mut state=if let Some(cursor)=q.get("checkpoint"){
        let state=required(cursor,"state")?;
        if cursor["digest"]!=digest("control.engineering.repository-workflow-checkpoint",state)?||state["binding"]!=input_pin||!matches!(state["schema"].as_str(),Some("asterion.control.repository-repair-cursor/1"|"asterion.control.repository-repair-cursor/2")){
            return Err("E_REVISION: repository engineering cursor or original input changed".into());
        }state.clone()
    }else{
        super::observations(required(q,"observations")?,true)?;
        if q["snapshot"]["files"].as_array().ok_or("E_SOURCE: repository snapshot")?.iter().any(|row|row.get("syntax").is_some()){
            return Err("E_SCOPE: repository workflow requires native syntax from exact sources".into());
        }
        json!({"schema":"asterion.control.repository-repair-cursor/2","binding":input_pin,"phase":"link","quanta":0,"results":[]})
    };
    state["schema"]=json!("asterion.control.repository-repair-cursor/2");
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
            let mut entries=vec![("target",q["entry"].clone())];
            for (field,role) in [("referenceEntries","owner-selected"),("automaticReferenceEntries","discovered")]{
                if let Some(refs)=q.get(field){entries.extend(refs.as_array().ok_or("E_TYPE: source reference entries")?.iter().cloned().map(|entry|(role,entry)));}
            }
            let mut seen=BTreeSet::new();let mut unique=vec![];
            for (role,entry) in entries{if seen.insert(digest("control.engineering.repository-entry",&entry)?){unique.push((role,entry));}}
            let cursor=state["linkIndex"].as_u64().unwrap_or(0) as usize;
            let manual=unique.iter().take_while(|(role,_)|*role!="discovered").count();
            let limit=state["linkLimit"].as_u64().unwrap_or((manual+usize::from(manual<unique.len())) as u64) as usize;
            if cursor>limit||limit>unique.len()||limit<manual{return Err("E_CHECKPOINT: repository reference cursor".into());}
            state["linkLimit"]=json!(limit);state["linkTotal"]=json!(unique.len());state["manualReferenceCount"]=json!(manual);
            if cursor==limit{
                if state["corpus"].as_array().is_some_and(|rows|!rows.is_empty()){state["phase"]=json!("acquire");}
                else if cursor<unique.len(){expand_sources(&mut state,cursor as u64,unique.len() as u64);}
                else if let Some(saved)=state.as_object_mut().unwrap().remove("fitCursor"){state["inner"]=saved;state["phase"]=json!("repair");}
                else{return Err("E_INVARIANT: no original linked source corpus".into());}
            }
            else {
                let (role,entry)=&unique[cursor];
                let linked=repository::import(&json!({"snapshot":q["snapshot"],"entry":entry,"grant":grant}),cancel);
                match linked{
                    Ok(linked)=>{
                        if *role=="target"{state["snapshotDigest"]=linked["snapshotDigest"].clone();state["baseProgram"]=linked["program"].clone();}
                        let root=format!("repository-closure:{}",linked["closureDigest"].as_str().ok_or("E_INVARIANT: source closure digest")?);
                        let row=json!({"sourceRoot":root,"sourceDigest":linked["programDigest"],
                            "sourceLineage":linked["sourceClosure"].as_array().into_iter().flatten().map(|u|format!("sha256:{}",u["sourceSha256"].as_str().unwrap_or(""))).collect::<Vec<_>>(),
                            "program":linked["program"]});
                        if state["corpus"].is_null(){state["corpus"]=json!([]);}
                        if state["referenceDiscovery"].is_null(){state["referenceDiscovery"]=json!([]);}
                        let required=resident_bytes(&row)?.saturating_mul(3);
                        if required>available{blocker=json!({"kind":"memory","minimumMemoryBytes":required});}
                        else{
                            state["corpus"].as_array_mut().ok_or("E_CHECKPOINT: repository acquisition corpus")?.push(row);
                            state["referenceDiscovery"].as_array_mut().ok_or("E_CHECKPOINT: repository discovery receipt")?.push(json!({
                                "entry":entry,"role":role,"state":"linked","closureDigest":linked["closureDigest"],"programDigest":linked["programDigest"]}));
                            state["linkIndex"]=json!(cursor+1);
                        }
                    },
                    Err(error) if error.starts_with("E_CANCELLED")=>{blocker=json!({"kind":"interrupted"});},
                    Err(error) if error.starts_with("E_RESOURCE")=>{blocker=json!({"kind":"memory","minimumMemoryBytes":available.saturating_mul(2),"detail":error});},
                    Err(error) if *role=="discovered"&&!error.starts_with("E_REVISION")&&!error.starts_with("E_INTEGRITY")=>{
                        if state["referenceDiscovery"].is_null(){state["referenceDiscovery"]=json!([]);}
                        state["referenceDiscovery"].as_array_mut().ok_or("E_CHECKPOINT: repository discovery receipt")?.push(json!({
                            "entry":entry,"role":role,"state":"not-linked","detail":error}));
                        state["linkIndex"]=json!(cursor+1);
                    },
                    Err(error)=>return Err(error),
                }
            }
        },
        "acquire"=>{
            let request=if let Some(cursor)=state.get("inner"){json!({"checkpoint":cursor,"grant":grant})}
                else{let mut q=json!({"corpus":state["corpus"],"start":"any","grant":grant});
                    if let Some(prior)=state.get("grammar"){q["prior"]=prior.clone();}q};
            let result=grammar::acquire_grammar(&request,cancel)?;
            state.as_object_mut().unwrap().remove("corpus");
            if result["state"]=="acquired"{
                let next=result["grammar"].clone();
                state.as_object_mut().unwrap().remove("inner");
                if let Some(saved)=state.as_object_mut().unwrap().remove("fitCursor"){
                    let cursor=if state["grammar"]==next{saved}else{search::refine(&json!({"checkpoint":saved,"grammar":next}))?["checkpoint"].clone()};
                    state["inner"]=cursor;
                }
                state["grammar"]=next;state["phase"]=json!("repair");
            }else{state["inner"]=result["checkpoint"].clone();blocker=result["blocker"].clone();}
        },
        "repair"=>{
            let cursor=if let Some(cp)=state.get("inner"){cp.clone()}else{search::start_search(&json!({"program":state["baseProgram"],"grammar":state["grammar"],"observations":q["observations"]}),true)?};
            let acquired=state["linkIndex"].as_u64().unwrap_or(0);
            let total=state["linkTotal"].as_u64().unwrap_or(0);let more=acquired<total;
            let mut fit_grant=grant.clone();
            // While mechanisms remain available, keep each fit slice short
            // enough to interleave source acquisition with computation. The
            // scheduler can renew indefinitely; no lifetime search cap.
            if more{fit_grant["steps"]=json!(grant["steps"].as_u64().unwrap_or(4096).min(32));}
            let result=search::resume_search(&cursor,&fit_grant,cancel)?;
            match result["state"].as_str().unwrap_or(""){
                "candidate"=>{
                    // A fitting native expression is not necessarily a valid
                    // original-source revision. Preserve its unexamined fit
                    // frontier until source reconstruction has succeeded.
                    state["candidateSearch"]=result["checkpoint"].clone();
                    state["candidate"]=result["candidate"].clone();state["phase"]=json!("propose");
                    state.as_object_mut().unwrap().remove("baseProgram");state.as_object_mut().unwrap().remove("corpus");
                    if !more{state.as_object_mut().unwrap().remove("grammar");}
                    state.as_object_mut().unwrap().remove("inner");
                },
                "already-satisfies-evidence"=>return Ok(completed(&state,"original-satisfies-fit",json!({"reason":"no repair supported by fit evidence","receipt":result["receipt"]}))),
                status if more&&(status=="grammar-exhausted"||
                    status=="blocked"&&result["reason"]["kind"]=="runtime-capability-gap"||
                    status=="suspended"&&result["reason"]["kind"]=="work-grant")=>{
                    // Preserve the actual search frontier, previously rejected
                    // trials and fit observations when appending source grammar.
                    // Independent checks have not been opened at this stage.
                    state["fitCursor"]=result["checkpoint"].clone();state.as_object_mut().unwrap().remove("inner");
                    state.as_object_mut().unwrap().remove("baseProgram");
                    expand_sources(&mut state,acquired,total);
                },
                "suspended"=>{state["inner"]=result["checkpoint"].clone();state.as_object_mut().unwrap().remove("baseProgram");if !more{state.as_object_mut().unwrap().remove("grammar");}blocker=result["reason"].clone();},
                "grammar-exhausted"|"blocked"=>return Ok(completed(&state,"repository-repair-unresolved",json!({"reason":result["reason"],"receipt":result["receipt"],"moreEvidenceOrMechanismsRequired":true}))),
                _=>return Err("E_INVARIANT: repository repair search state".into()),
            }
        },
        "propose"=>{
            match repository_revision::propose(&json!({"snapshot":q["snapshot"],"entry":q["entry"],"snapshotDigest":state["snapshotDigest"],
                "candidate":state["candidate"],"checks":q["checks"],"grant":grant}),cancel){
                Ok(proposal)=>{
                    state["proposal"]=proposal;state.as_object_mut().unwrap().remove("candidate");
                    // Independent evidence is never used to restart fitting.
                    state.as_object_mut().unwrap().remove("candidateSearch");state.as_object_mut().unwrap().remove("grammar");
                    state["assessmentIndex"]=json!(0);state["assessmentRole"]=json!(0);state["phase"]=json!("assess");
                },
                Err(error) if error.starts_with(repository_revision::CANDIDATE_REJECTION)&&state.get("candidateSearch").is_some()=>{
                    let rejected=json!({"programDigest":state["candidate"]["programDigest"],"reason":error,"independentChecksExecuted":false});
                    if state["candidateSourceRejections"].is_null(){state["candidateSourceRejections"]=json!([]);}
                    state["candidateSourceRejections"].as_array_mut().ok_or("E_CHECKPOINT: rejected source candidates")?.push(rejected);
                    let cursor=state.as_object_mut().unwrap().remove("candidateSearch").ok_or("E_CHECKPOINT: missing unexamined fit frontier")?;
                    state.as_object_mut().unwrap().remove("candidate");state["inner"]=cursor;state["phase"]=json!("repair");
                },
                Err(error) if error.starts_with("E_CANCELLED:")=>{blocker=json!({"kind":"interrupted"});},
                Err(error) if error.starts_with("E_RESOURCE:")=>{blocker=json!({"kind":"memory","minimumMemoryBytes":available.saturating_mul(2),"detail":error});},
                Err(error)=>return Err(error),
            }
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
                return Ok(completed(&state,if passes{"repository-revision-assessed"}else{"repository-revision-rejected"},json!({"declaredCasesPassed":passes,"qualification":"limited exact-source native program execution; no host-language equivalence or publication"})))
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
