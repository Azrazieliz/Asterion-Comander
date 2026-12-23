//! Durable repository-scale maintenance over actual source-authored
//! expectations. Independent entries progress cooperatively; a resource
//! refusal or unsupported source does not erase the other objectives.
//! Patches are isolated proposals against the exact original snapshot.
use super::{digest,required,repository,repository_contracts,repository_execution,repository_workflow,evaluation,resident_bytes};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};

fn binding(q:&Value)->Result<String,String>{
    digest("control.engineering.repository-maintenance-input",&json!({"snapshot":required(q,"snapshot")?,"entries":required(q,"entries")?,
        "referenceEntries":q["referenceEntries"],"contractPaths":q["contractPaths"]}))
}
fn suspended(state:&Value,blocker:Value)->Result<Value,String>{
    let jobs=state["jobs"].as_array().ok_or("E_CHECKPOINT: repository maintenance jobs")?;
    let settled=jobs.iter().filter(|job|job["phase"]=="settled").count();
    Ok(json!({"state":"suspended","complete":false,"objectiveComplete":false,"blocker":blocker,
        "checkpoint":{"state":state,"digest":digest("control.engineering.repository-maintenance-cursor",state)?},
        "progress":{"entriesSettled":settled,"entriesTotal":jobs.len(),"quanta":state["quanta"],"nextEntry":state["cursor"]},
        "externalEffectsAuthorized":false,"publicationAuthorized":false}))
}
fn finish_job(job:&mut Value,status:&str,detail:Value){
    job["phase"]=json!("settled");job["state"]=json!(status);job["detail"]=detail;
    for field in ["inner","blocker","fit","checks","originalCases","candidate"]{job.as_object_mut().unwrap().remove(field);}
}
fn partition(contracts:&[Value])->Result<Option<(Value,Value,Value)>,String>{
    let mut groups=BTreeMap::<(String,String),Vec<&Value>>::new();
    let mut roots=BTreeSet::new();
    for row in contracts{
        let root=super::nonempty(row,"sourceRoot")?;let sha=super::nonempty(row,"sourceSha256")?;let path=super::nonempty(row,"sourcePath")?;
        if root!=format!("sha256:{sha}")||row["observedPass"]!=false{return Err("E_INTEGRITY: original contract provenance or observation boundary changed".into());}
        roots.insert(root.clone());groups.entry((path,root)).or_default().push(row);
    }
    if roots.len()<2{return Ok(None);}
    // Use original file identity order, never observed outcomes, to assign
    // disjoint partitions. Three sources permit separate candidate selection.
    let fit_root=groups.keys().next().unwrap().1.clone();
    let selection_root=if roots.len()>2{groups.keys().find(|(_,root)|*root!=fit_root).map(|(_,root)|root.clone())}else{None};
    let mut fit=vec![];let mut held=vec![];let mut original=vec![];
    for ((_,root),rows) in groups{
        for row in rows{
            let part=if root==fit_root{"fit"}else if selection_root.as_ref()==Some(&root){"selection"}else{"evaluation"};
            let case=json!({"id":row["id"],"sourceRoot":root,"partition":part,"input":row["input"],"output":row["output"]});
            if part=="fit"{fit.push(case);}else{
                let mut normalized=case.clone();if part=="selection"{normalized["partition"]=json!("evaluation");}
                original.push(normalized);held.push(case);
            }
        }
    }
    Ok(Some((json!(fit),json!(held),json!(original))))
}
// A caller is admitted only after the actual source linker reached the
// target's precise owned function, not merely a matching name or index edge.
// Other jobs' expected outputs are reserved as final assessment only.
fn linked_dependency(caller:&Value,target:&Value)->bool{
    caller["entry"]!=target["entry"]&&caller["resolvedSymbols"].as_array().is_some_and(|symbols|symbols.iter().any(|row|{
        let entry=&target["entry"];row["symbol"]==entry["symbol"]&&if entry["language"]=="rust"{row["path"]==entry["path"]}else if entry["language"]=="java"{row["path"]==entry["path"]&&row["type"]==entry["type"]&&row["parameterTypes"]==entry["parameterTypes"]}else if entry["language"]=="kotlin"{row["path"]==entry["path"]&&row["parameterTypes"]==entry["parameterTypes"]}else{row["module"]==entry["module"]}
    }))
}
fn caller_checks(job:&mut Value,jobs:&[Value],available:u64)->Result<(),String>{
    let estimate=jobs.iter().filter(|other|linked_dependency(other,job))
        .try_fold(0u64,|sum,other|Ok::<u64,String>(sum.saturating_add(resident_bytes(&other["contracts"])?.saturating_mul(4))))?;
    if estimate>available{return Err("E_RESOURCE: downstream contract projection admission".into());}
    let target=job["entry"].clone();
    let excluded=job["partitionPlan"]["fit"].as_array().into_iter().flatten()
        .chain(job["partitionPlan"]["selection"].as_array().into_iter().flatten())
        .filter_map(|root|root.as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
    let mut checks=job["checks"].as_array().ok_or("E_CHECKPOINT: target assessment plan")?.clone();
    let mut evidence=vec![];let mut unlinked=0usize;
    for other in jobs.iter().filter(|other|other["entry"]!=target){
        if !other["resolvedSymbols"].is_array(){unlinked+=1;continue;}
        if !linked_dependency(other,job){continue;}
        let mut cases=vec![];let mut excluded_count=0usize;
        for row in other["contracts"].as_array().into_iter().flatten(){
            let root=super::nonempty(row,"sourceRoot")?;let sha=super::nonempty(row,"sourceSha256")?;
            if row["entry"]!=other["entry"]||root!=format!("sha256:{sha}")||row["observedPass"]!=false{return Err("E_INTEGRITY: caller contract ownership changed".into());}
            if excluded.contains(&root){excluded_count+=1;continue;}
            cases.push(json!({"id":row["id"],"sourceRoot":root,"partition":"evaluation","input":row["input"],"output":row["output"]}));
        }
        let count=cases.len();
        if count>0{checks.push(json!({"entry":other["entry"],"cases":cases}));}
        evidence.push(json!({"entry":other["entry"],"closureDigest":other["closureDigest"],"independentCases":count,
            "fitOrSelectionCasesExcluded":excluded_count,"state":if count>0{"reserved-final-assessment"}else{"independent-caller-contract-required"}}));
    }
    job["checks"]=json!(checks);job["callerEvidence"]=json!(evidence);job["unlinkedOtherEntries"]=json!(unlinked);
    job["callerScope"]="actual reached owned source symbols only; unresolved and unindexed callers are not qualified".into();
    Ok(())
}
fn resource_blocker(error:&str,available:u64)->Value{
    if error.starts_with("E_CANCELLED:"){json!({"kind":"interrupted"})}
    else{json!({"kind":"memory","minimumMemoryBytes":available.saturating_mul(2),"detail":error})}
}
fn child(job:&mut Value,result:&Value){
    job["inner"]=result["checkpoint"].clone();job["blocker"]=result["blocker"].clone();job["progress"]=result["progress"].clone();
}
fn unavailable(error:&str)->bool{
    ["E_UNSUPPORTED:","E_SCOPE:","E_DEPENDENCY:","E_SOURCE:","E_TYPE:","E_EVIDENCE:","E_SYNTAX:","E_INPUT:"].iter().any(|prefix|error.starts_with(prefix))
}
pub(super) fn run(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let pin=binding(q)?;
    let mut state=if let Some(cursor)=q.get("checkpoint"){
        let state=required(cursor,"state")?;
        if cursor["digest"]!=digest("control.engineering.repository-maintenance-cursor",state)?||state["binding"]!=pin||
            state["schema"]!="asterion.control.repository-maintenance-cursor/1"{return Err("E_REVISION: original repository maintenance scope or cursor changed".into());}state.clone()
    }else{
        let entries=q["entries"].as_array().filter(|rows|!rows.is_empty()).ok_or("E_INPUT: nonempty exact indexed repository maintenance entries")?;
        let mut jobs=vec![];let mut seen=BTreeSet::new();
        for entry in entries{if !seen.insert(digest("control.engineering.repository-entry",entry)?){continue;}
            jobs.push(json!({"entry":entry,"phase":"contracts"}));}
        json!({"schema":"asterion.control.repository-maintenance-cursor/1","binding":pin,"jobs":jobs,"cursor":0,"quanta":0})
    };
    if cancel.load(Ordering::Acquire){return suspended(&state,json!({"kind":"interrupted"}));}
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
    let reserve=resident_bytes(q)?.saturating_mul(2).saturating_add(resident_bytes(&state)?.saturating_mul(2));
    let Some(available)=memory.checked_sub(reserve).filter(|m|*m>0)else{return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(1)}));};
    let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(available);
    let jobs=state["jobs"].as_array().ok_or("E_CHECKPOINT: repository maintenance jobs")?;
    let total=jobs.len();let cursor=state["cursor"].as_u64().ok_or("E_CHECKPOINT: repository maintenance cursor")? as usize;
    if total==0||cursor>=total{return Err("E_CHECKPOINT: repository maintenance entry extent".into());}
    let active=(0..total).map(|offset|(cursor+offset)%total).filter(|&i|jobs[i]["phase"]!="settled").collect::<Vec<_>>();
    if active.is_empty(){
        let assessed=jobs.iter().filter(|job|matches!(job["state"].as_str(),Some("original-contracts-assessed"|"revision-proposed-and-assessed"))).count();
        let proposals=jobs.iter().filter(|job|job["state"]=="revision-proposed-and-assessed").count();
        return Ok(json!({"schema":"asterion.control.repository-maintenance/1","state":"maintenance-assessment-completed","complete":true,"objectiveComplete":false,
            "entries":jobs,"entriesExamined":total,"entriesAssessed":assessed,"assessedRevisionProposals":proposals,
            "independentEntryProposalsCombined":false,"scope":"finite exact-source contract assessment of admitted entries; no host compiler or unrestricted repository qualification",
            "generalRepositoryQualification":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));
    }
    // A resource-starved entry cannot monopolize the queue. Try another
    // independent job under the same renewable grant.
    let primitive=grant["primitiveWork"].as_u64().unwrap_or(1_000_000);
    let runnable=|i:usize|super::memory_need(&jobs[i]["blocker"]).is_none_or(|needed|needed<=available)&&
        jobs[i]["blocker"]["requestedPrimitiveWork"].as_u64().is_none_or(|needed|needed<=primitive);
    // Gather all currently reachable caller contracts before fitting a
    // change. Resource-starved discovery still cannot stall other jobs.
    let scan_available=active.iter().copied().any(|i|jobs[i]["phase"]=="contracts"&&runnable(i));
    let selectable=|i:usize|runnable(i)&&!(scan_available&&jobs[i]["phase"]=="ready");
    let waiting_on_dependency=|i:usize|jobs[i]["phase"]=="ready"&&active.iter().copied().any(|j|j!=i&&runnable(j)&&linked_dependency(&jobs[i],&jobs[j]));
    // Prefer the actual owned prerequisite over searching for a workaround
    // in its callers. Cyclic or blocked dependencies must not deadlock work.
    let selected=active.iter().copied().find(|&i|selectable(i)&&!waiting_on_dependency(i))
        .or_else(||active.iter().copied().find(|&i|selectable(i)));
    let Some(index)=selected else{
        let memory_blocker=active.iter().filter_map(|&i|super::memory_need(&jobs[i]["blocker"]).map(|need|(need,&jobs[i]["blocker"])))
            .min_by_key(|(need,_)|*need);
        let work=active.iter().filter_map(|&i|jobs[i]["blocker"]["requestedPrimitiveWork"].as_u64()).min();
        let mut blocker=memory_blocker.map(|(_,b)|b.clone()).unwrap_or_else(||json!({"kind":"primitive-grant","detail":"every remaining independent entry needs a renewed grant"}));
        super::include_parent_memory(&mut blocker,reserve);
        if let Some(work)=work{blocker["requestedPrimitiveWork"]=json!(work);}
        return suspended(&state,blocker);
    };
    let mut job=jobs[index].clone();let entry=job["entry"].clone();
    job.as_object_mut().unwrap().remove("blocker");
    state["quanta"]=json!(state["quanta"].as_u64().ok_or("E_CHECKPOINT: maintenance quanta")?.checked_add(1).ok_or("E_RESOURCE: maintenance work counter")?);
    state["cursor"]=json!((index+1)%total);
    let stage=job["phase"].as_str().ok_or("E_CHECKPOINT: maintenance job stage")?.to_owned();
    match stage.as_str(){
        "contracts"=>{
            let mut request=json!({"snapshot":q["snapshot"],"entry":entry,"grant":grant});
            if let Some(paths)=q.get("contractPaths"){request["contractPaths"]=paths.clone();}
            if let Some(inner)=job.get("inner"){request["checkpoint"]=inner.clone();}
            match repository_contracts::run(&request,cancel){
                Ok(result) if result["complete"]==true=>{
                    job["contractCount"]=json!(result["contracts"].as_array().ok_or("E_INVARIANT: original source contract rows")?.len());
                    let contracts=result["contracts"].as_array().unwrap();
                    job["contracts"]=result["contracts"].clone();job["resolvedSymbols"]=result["resolvedSymbols"].clone();
                    job["closureDigest"]=result["closureDigest"].clone();
                    job["sourceClosure"]=result["sourceClosure"].clone();
                    if let Some((fit,held,original))=partition(contracts)?{
                        let roots=|rows:&Value,part:&str|rows.as_array().into_iter().flatten().filter(|row|row["partition"]==part)
                            .filter_map(|row|row["sourceRoot"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
                        job["partitionPlan"]=json!({"fit":roots(&fit,"fit"),"selection":roots(&held,"selection"),"held":roots(&held,"evaluation"),"assignedBeforeExecution":true});
                        job["fit"]=fit;
                        job["checks"]=json!([{"entry":entry,"cases":held}]);job["originalCases"]=original;
                        job["phase"]=json!("ready");job.as_object_mut().unwrap().remove("inner");
                    }else{finish_job(&mut job,"independent-contract-evidence-required",json!({"contracts":contracts,"reason":"separate original fitting and held test sources are required"}));}
                },
                Ok(result)=>child(&mut job,&result),
                Err(error) if error.starts_with("E_RESOURCE:")||error.starts_with("E_CANCELLED:")=>job["blocker"]=resource_blocker(&error,available),
                Err(error) if unavailable(&error)=>finish_job(&mut job,"source-profile-unresolved",json!({"reason":error})),
                Err(error)=>return Err(error),
            }
        },
        "ready"=>{
            match caller_checks(&mut job,state["jobs"].as_array().ok_or("E_CHECKPOINT: maintenance job catalog")?,available){
                Ok(())=>{job["phase"]=json!("original-fit");job["fitCursor"]=json!(0);job["originalFitObservations"]=json!([]);},
                Err(error) if error.starts_with("E_RESOURCE:")=>job["blocker"]=resource_blocker(&error,available),
                Err(error)=>return Err(error),
            }
        },
        // A source that already fits the declared fitting contracts does not
        // need to acquire or search a repair grammar. Execute only the fit
        // originals here; held labels still remain outside the fitting path.
        // Fall back to the existing repair workflow for genuine mismatches or
        // unresolved original execution, preserving all observed receipts.
        "original-fit"=>{
            let fit=job["fit"].as_array().ok_or("E_CHECKPOINT: original fit cases")?;
            let cursor=job["fitCursor"].as_u64().ok_or("E_CHECKPOINT: original fit cursor")? as usize;
            if cursor>=fit.len()||fit[cursor]["partition"]!="fit"||job["originalFitObservations"].as_array().is_none_or(|rows|rows.len()!=cursor){
                return Err("E_CHECKPOINT: original fit evidence extent".into());
            }
            let fit_count=fit.len();let case=fit[cursor].clone();
            let mut request=json!({"snapshot":q["snapshot"],"entry":entry,"input":case["input"],"grant":grant});
            if let Some(inner)=job.get("inner"){request["checkpoint"]=inner.clone();}
            match repository_execution::run(&request,cancel){
                Ok(result) if result["complete"]==true=>{
                    let observed=result["state"]=="repository-computed"&&result["sourceExecutionObserved"]==true&&
                        result["ambientCodeExecuted"]==false&&result["externalEffectsAuthorized"]==false&&result["publicationAuthorized"]==false&&result.get("result").is_some();
                    let passed=observed&&result["result"]==case["output"];
                    job["originalFitObservations"].as_array_mut().ok_or("E_CHECKPOINT: original fit receipts")?.push(json!({
                        "observation":case["id"],"sourceRoot":case["sourceRoot"],"partition":"fit","passed":passed,
                        "sourceExecutionObserved":observed,"actual":result["result"],"identity":result["identity"],"receipt":result["receipt"],"blocker":result["blocker"]}));
                    job.as_object_mut().unwrap().remove("inner");
                    if passed{
                        job["fitCursor"]=json!(cursor+1);
                        if cursor+1==fit_count{
                            job["fitAssessment"]=json!({"state":"original-satisfies-fit","receipt":job["originalFitObservations"],
                                "heldEvaluationOpened":false,"repairGrammarAcquired":false});
                            job["phase"]=json!("original-assessment");
                        }
                    }else{job["phase"]=json!("repair");}
                },
                Ok(result)=>child(&mut job,&result),
                Err(error) if error.starts_with("E_RESOURCE:")||error.starts_with("E_CANCELLED:")=>job["blocker"]=resource_blocker(&error,available),
                Err(error) if unavailable(&error)=>{
                    job["originalFitUnresolved"]=json!({"observation":case["id"],"reason":error});
                    job["phase"]=json!("repair");job.as_object_mut().unwrap().remove("inner");
                },
                Err(error)=>return Err(error),
            }
        },
        "repair"=>{
            let refs=q.get("referenceEntries").unwrap_or(&q["entries"]).as_array().ok_or("E_TYPE: maintenance source references")?.iter().filter(|v|**v!=entry).cloned().collect::<Vec<_>>();
            let mut request=json!({"snapshot":q["snapshot"],"entry":entry,"automaticReferenceEntries":refs,"observations":job["fit"],"checks":job["checks"],"grant":grant});
            if let Some(inner)=job.get("inner"){request["checkpoint"]=inner.clone();}
            match repository_workflow::run(&request,cancel){
                Ok(result) if result["complete"]==true=>{
                    let status=result["state"].as_str().ok_or("E_INVARIANT: repository repair terminal state")?.to_owned();
                    if status=="original-satisfies-fit"{
                        job["fitAssessment"]=result["detail"].clone();job["phase"]=json!("original-assessment");job.as_object_mut().unwrap().remove("inner");
                    }else{finish_job(&mut job,if status=="repository-revision-assessed"{"revision-proposed-and-assessed"}else{&status},result);}
                },
                Ok(result)=>child(&mut job,&result),
                Err(error) if error.starts_with("E_RESOURCE:")||error.starts_with("E_CANCELLED:")=>job["blocker"]=resource_blocker(&error,available),
                Err(error) if unavailable(&error)=>finish_job(&mut job,"repair-evidence-or-source-unresolved",json!({"reason":error})),
                Err(error)=>return Err(error),
            }
        },
        "original-assessment"=>{
            let result=(||->Result<Value,String>{
                let cursor=if let Some(inner)=job.get("inner"){inner.clone()}else{
                    let linked=repository::import(&json!({"snapshot":q["snapshot"],"entry":entry,"grant":grant}),cancel)?;
                    let mut roots=job["fit"].as_array().into_iter().flatten().filter_map(|row|row["sourceRoot"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
                    roots.extend(linked["sourceClosure"].as_array().into_iter().flatten().filter_map(|row|row["sourceSha256"].as_str().map(|sha|format!("sha256:{sha}"))));
                    evaluation::start_evaluation(&json!({"program":linked["program"],"cases":job["originalCases"],"trainingRoots":roots}))?
                };
                evaluation::resume_evaluation(&cursor,&grant,cancel)
            })();
            match result{
                Ok(result) if result["complete"]==true=>{
                    let passed=result["passed"]==true;
                    finish_job(&mut job,if passed{"original-contracts-assessed"}else{"original-held-contracts-rejected"},json!({"assessment":result,"fitSupportedOriginal":true,"heldOutcomeUsedToFit":false}));
                },
                Ok(result)=>child(&mut job,&result),
                Err(error) if error.starts_with("E_RESOURCE:")||error.starts_with("E_CANCELLED:")=>job["blocker"]=resource_blocker(&error,available),
                Err(error) if unavailable(&error)=>finish_job(&mut job,"original-assessment-unresolved",json!({"reason":error})),
                Err(error)=>return Err(error),
            }
        },
        _=>return Err("E_CHECKPOINT: repository maintenance job phase".into()),
    }
    let interrupted=job["blocker"]["kind"]=="interrupted";
    state["jobs"][index]=job;
    suspended(&state,if interrupted{json!({"kind":"interrupted"})}else{Value::Null})
}
