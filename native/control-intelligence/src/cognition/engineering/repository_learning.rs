//! Acquire multiple independently checked executable concepts from the
//! original repository's own source contracts. Assign every test source a
//! repository-wide role *before* executing any candidate. The same file
//! cannot be fitting evidence for one mechanism and held evidence for another.
use super::{digest,required,nonempty,repository_contracts,repository_grounding,python_source,resident_bytes};
use crate::cognition::language;
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};

fn binding(q:&Value,base:&Value)->Result<String,String>{
    let mut identity=json!({"snapshot":required(q,"snapshot")?,"entries":required(q,"entries")?,
        "base":base["revision"],"language":q["language"],"sourceDependencies":q["sourceDependencies"]});
    // No extra field for predecessor cursors that did not have an original goal.
    if let Some(goal)=q.get("reviewedGoal"){identity["reviewedGoal"]=goal.clone();}
    digest("control.engineering.repository-learning-input",&identity)
}
fn original_goal(q:&Value,base:&Value)->Result<Option<Value>,String>{
    let Some(goal)=q.get("reviewedGoal")else{return Ok(None);};
    if goal["schema"]!="asterion.control.reviewed-goal-replay-request/1"||goal["predecessorRevision"]!=base["revision"]||
        goal["sourceRoot"].as_str().is_none_or(str::is_empty)||
        goal.as_object().is_none_or(|fields|fields.keys().any(|k|!matches!(k.as_str(),"schema"|"predecessorRevision"|"sourceRoot"|"objective"))){
        return Err("E_EVIDENCE: exact original reviewed goal and predecessor required".into());
    }
    let objective=&goal["objective"];
    if objective["inputs"].as_array().is_none()||
        objective.as_object().is_none_or(|fields|fields.keys().any(|k|!matches!(k.as_str(),"inputs"|"target"|"targets"|"criterion"|"criteria"))){
        return Err("E_EVIDENCE: reviewed goal contains non-value operation or no input set".into());
    }
    Ok(Some(goal.clone()))
}
fn suspend(s:&Value,b:Value)->Result<Value,String>{
    Ok(json!({"state":"suspended","complete":false,"objectiveComplete":false,"blocker":b,
        "checkpoint":{"state":s,"digest":digest("control.engineering.repository-learning-cursor",s)?},
        "progress":{"stage":if s.get("goalReplayCursor").is_some(){json!("reviewed-goal-replay")}else{s["phase"].clone()},
            "entry":s["cursor"],"entriesTotal":s["jobs"].as_array().map_or(0,Vec::len),"acquired":s["acquired"],
            "reviewedGoalProgress":s["goalReplayProgress"]},
        "externalEffectsAuthorized":false,"activationAuthorized":false}))
}
fn unavailable(e:&str)->bool{
    ["E_UNSUPPORTED:","E_SCOPE:","E_DEPENDENCY:","E_SOURCE:","E_TYPE:","E_EVIDENCE:","E_SYNTAX:","E_INPUT:"].iter().any(|prefix|e.starts_with(prefix))
}
fn resource(e:&str,available:u64)->Value{
    if e.starts_with("E_CANCELLED:"){json!({"kind":"interrupted"})}
    else{json!({"kind":"memory","minimumMemoryBytes":available.saturating_mul(2),"detail":e})}
}
fn roles(jobs:&[Value],base:&Value,cancel:&AtomicBool)->Result<BTreeMap<String,String>,String>{
    let mut groups=Vec::<BTreeSet<String>>::new();let mut incidence=BTreeMap::<String,Vec<usize>>::new();
    let mut forced_fit=base["evidence"].as_array().into_iter().flatten().filter_map(|row|row.as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
    for job in jobs{
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: prospective original source partition".into());}
        forced_fit.extend(job["sourceClosure"].as_array().into_iter().flatten()
            .filter_map(|row|row["sourceSha256"].as_str().map(|sha|format!("sha256:{sha}"))));
        let mut roots=BTreeSet::new();
        for row in job["contracts"].as_array().into_iter().flatten(){
            let root=nonempty(row,"sourceRoot")?;
            if row["sourceSha256"].as_str().map(|sha|format!("sha256:{sha}"))!=Some(root.clone())||row["entry"]!=job["entry"]||row["observedPass"]!=false{
                return Err("E_INTEGRITY: original contract root or ownership changed".into());
            }
            roots.insert(root);
        }
        let index=groups.len();
        if roots.len()>1{for root in &roots{incidence.entry(root.clone()).or_default().push(index);}}
        groups.push(roots);
    }
    let mut ordered=incidence.keys().cloned().collect::<Vec<_>>();
    ordered.sort_by(|a,b|incidence[b].len().cmp(&incidence[a].len()).then_with(||a.cmp(b)));
    let mut assignment=BTreeMap::<String,String>::new();
    let mut counts=vec![(0usize,0usize);groups.len()];let mut total_fit=0usize;let mut total_held=0usize;
    for root in ordered{
        // Satisfy as many source-separated entry groups as possible using
        // only source membership, never behavioral values or executions.
        let fit_gain=incidence[&root].iter().filter(|&&i|counts[i].0==0&&counts[i].1>0).count();
        let held_gain=incidence[&root].iter().filter(|&&i|counts[i].1==0&&counts[i].0>0).count();
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: prospective original source partition".into());}
        let fit=forced_fit.contains(&root)||fit_gain>held_gain||fit_gain==held_gain&&total_fit<=total_held;
        for &i in &incidence[&root]{if fit{counts[i].0+=1;}else{counts[i].1+=1;}}
        if fit{total_fit+=1;}else{total_held+=1;}
        assignment.insert(root,if fit{"fit"}else{"evaluation"}.into());
    }
    // Improve the structural coverage monotonically. This finite greedy
    // partition is not a claim of optimal coverage over arbitrary incidence.
    loop{
        let mut improved=false;
        for (root,role) in assignment.iter_mut(){
            if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: prospective original source partition".into());}
            if forced_fit.contains(root){continue;}
            let fit=*role=="fit";let mut gain=0isize;
            for &i in &incidence[root]{
                let (a,b)=counts[i];let (na,nb)=if fit{(a-1,b+1)}else{(a+1,b-1)};
                gain+=isize::from(na>0&&nb>0)-isize::from(a>0&&b>0);
            }
            if gain>0{
                for &i in &incidence[root]{let (a,b)=counts[i];counts[i]=if fit{(a-1,b+1)}else{(a+1,b-1)};}
                *role=if fit{"evaluation"}else{"fit"}.into();improved=true;
            }
        }
        if !improved{break;}
    }
    Ok(assignment)
}
fn source_label(q:&Value,job:&Value)->Result<Value,String>{
    let entry=&job["entry"];let symbol=nonempty(entry,"symbol")?;
    let files=q["snapshot"]["files"].as_array().ok_or("E_SOURCE: repository learning source units")?;
    let mut units=files.iter().filter(|row|if matches!(entry["language"].as_str(),Some("rust"|"java")){row["path"]==entry["path"]}else{row["module"]==entry["module"]});
    let source=units.next().ok_or("E_SOURCE: original named source entry missing")?;
    if units.next().is_some(){return Err("E_SCOPE: ambiguous original named source entry".into());}
    let sha=python_source::raw_digest(source["source"].as_str().ok_or("E_SOURCE: original source label provenance")?);
    let root=format!("sha256:{sha}");
    let lang=q["language"].as_str().unwrap_or("und");
    if !(2..=3).contains(&lang.len())||!lang.bytes().all(|c|c.is_ascii_lowercase()){return Err("E_INPUT: acquired source identifier language code".into());}
    let lexeme=format!("repository-concept:{}",digest("control.engineering.repository-learned-lexeme",&json!({"entry":entry,"snapshotDigest":job["snapshotDigest"],"symbol":symbol,"language":lang}))?);
    Ok(json!([{"sourceWork":root,"sourceRoots":[root],"text":symbol,"lexicalSpan":[0,symbol.chars().count()],"lexeme":lexeme,
        "lemma":symbol.to_lowercase(),"language":lang,"category":"utterance","features":{"language":lang},"sourceIdentifierOnly":true}]))
}
fn observations(job:&Value,partition:&Value)->Result<(Vec<Value>,Vec<Value>),String>{
    let mut fit=vec![];let mut held=vec![];
    for row in job["contracts"].as_array().into_iter().flatten(){
        let root=nonempty(row,"sourceRoot")?;let Some(role)=partition[&root].as_str()else{continue;};
        let case=json!({"id":row["id"],"sourceRoot":root,"partition":role,"input":row["input"],"output":row["output"]});
        match role{"fit"=>fit.push(case),"evaluation"=>held.push(case),_=>return Err("E_CHECKPOINT: unknown original contract role".into())}
    }
    Ok((fit,held))
}
pub(crate) fn run(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let bootstrap;
    let base=match q.get("model"){Some(v)=>v,None=>{
        bootstrap=language::execute_cancelable(&json!({"operation":"cognition.language.bootstrap"}),cancel)?["model"].clone();&bootstrap}};
    let reviewed_goal=original_goal(q,base)?;
    let pin=binding(q,base)?;
    let mut s=if let Some(cursor)=q.get("checkpoint"){
        let state=required(cursor,"state")?;
        if cursor["digest"]!=digest("control.engineering.repository-learning-cursor",state)?||state["binding"]!=pin||state["schema"]!="asterion.control.repository-learning-cursor/1"{
            return Err("E_REVISION: original repository learning inputs changed".into());
        }state.clone()
    }else{
        let mut jobs=vec![];let mut seen=BTreeSet::new();
        for entry in q["entries"].as_array().filter(|r|!r.is_empty()).ok_or("E_INPUT: original mapped repository function entries")?{
            if seen.insert(digest("control.engineering.repository-entry",entry)?){jobs.push(json!({"entry":entry,"phase":"scan"}));}
        }
        json!({"schema":"asterion.control.repository-learning-cursor/1","binding":pin,"phase":"scan","cursor":0,"acquired":0,"jobs":jobs})
    };
    if cancel.load(Ordering::Acquire){return suspend(&s,json!({"kind":"interrupted"}));}
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
    // The supplied model is already resident inside q. Borrow it rather
    // than cloning it and charging the same base twice per cooperative slice.
    let owned_base=if q.get("model").is_none(){resident_bytes(base)?.saturating_mul(2)}else{0};
    let reserve=resident_bytes(q)?.saturating_mul(2).saturating_add(resident_bytes(&s)?.saturating_mul(2)).saturating_add(owned_base);
    let Some(available)=memory.checked_sub(reserve).filter(|m|*m>0)else{return suspend(&s,json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(1)}));};
    let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(available);
    let jobs=s["jobs"].as_array().ok_or("E_CHECKPOINT: repository learning jobs")?;let total=jobs.len();
    let cursor=s["cursor"].as_u64().ok_or("E_CHECKPOINT: repository learning entry cursor")? as usize;
    if total==0||cursor>total{return Err("E_CHECKPOINT: repository learning entry extent".into());}
    if s["phase"]=="scan"{
        let active=(0..total).map(|offset|(cursor+offset)%total).filter(|&i|jobs[i]["phase"]=="scan").collect::<Vec<_>>();
        if active.is_empty(){
            let partition=match roles(jobs,base,cancel){Ok(v)=>v,Err(e) if e.starts_with("E_CANCELLED:")=>return suspend(&s,json!({"kind":"interrupted"})),Err(e)=>return Err(e)};
            s["partition"]=json!(partition);s["phase"]=json!("acquire");s["cursor"]=json!(0);return suspend(&s,Value::Null);
        }
        let available_primitive=grant["primitiveWork"].as_u64().unwrap_or(1_000_000);
        let selected=active.iter().copied().find(|&i|super::memory_need(&jobs[i]["blocker"]).is_none_or(|m|m<=available)&&
            jobs[i]["blocker"]["requestedPrimitiveWork"].as_u64().is_none_or(|m|m<=available_primitive));
        let Some(index)=selected else{
            let memory_blocker=active.iter().filter_map(|&i|super::memory_need(&jobs[i]["blocker"]).map(|need|(need,&jobs[i]["blocker"])))
                .min_by_key(|(need,_)|*need);
            let work=active.iter().filter_map(|&i|jobs[i]["blocker"]["requestedPrimitiveWork"].as_u64()).min();
            let mut blocker=memory_blocker.map(|(_,b)|b.clone()).unwrap_or_else(||json!({"kind":"primitive-grant"}));
            super::include_parent_memory(&mut blocker,reserve);
            if let Some(work)=work{blocker["requestedPrimitiveWork"]=json!(work);}
            return suspend(&s,blocker);
        };
        let mut job=jobs[index].clone();job.as_object_mut().unwrap().remove("blocker");
        let mut request=json!({"snapshot":q["snapshot"],"entry":job["entry"],"grant":grant});
        if let Some(inner)=job.get("inner"){request["checkpoint"]=inner.clone();}
        match repository_contracts::run(&request,cancel){
            Ok(result) if result["complete"]==true=>{
                for field in ["contracts","snapshotDigest","closureDigest","programDigest","sourceClosure"]{job[field]=result[field].clone();}
                job["phase"]=json!("ready");job.as_object_mut().unwrap().remove("inner");
            },
            Ok(result)=>{job["inner"]=result["checkpoint"].clone();job["blocker"]=result["blocker"].clone();},
            Err(e) if e.starts_with("E_RESOURCE:")||e.starts_with("E_CANCELLED:")=>job["blocker"]=resource(&e,available),
            Err(e) if unavailable(&e)=>{job["phase"]=json!("settled");job["state"]=json!("source-profile-unresolved");job["reason"]=json!(e);job.as_object_mut().unwrap().remove("inner");},
            Err(e)=>return Err(e),
        }
        let interrupted=job["blocker"]["kind"]=="interrupted";s["jobs"][index]=job;s["cursor"]=json!((index+1)%total);
        return suspend(&s,if interrupted{json!({"kind":"interrupted"})}else{Value::Null});
    }
    if s["phase"]!="acquire"{return Err("E_CHECKPOINT: unknown repository concept acquisition stage".into());}
    if cursor==total{
        let count=s["acquired"].as_u64().ok_or("E_CHECKPOINT: repository acquired count")?;
        let model=s.get("model").unwrap_or(base);
        // A suspended goal replay does not need a duplicate final report,
        // full model or original contract array resident beside its cursor.
        let mut goal_result=None;
        if let Some(goal)=reviewed_goal{
            // Replay the identical typed objective against the acquired
            // candidate, using the existing independent native goal solver.
            // Neither acquisition nor replay installs a model or grants any
            // action authority. The outer checkpoint retains the exact search.
            let mut query=goal["objective"].clone();query["operation"]=json!("cognition.language.solve_grounded_goal");
            query["model"]=model.clone();query["sourceRoot"]=goal["sourceRoot"].clone();query["grant"]=grant.clone();
            if let Some(cursor)=s.get("goalReplayCursor"){query["checkpoint"]=cursor.clone();}
            match language::execute_cancelable(&query,cancel){
                Ok(replay) if replay["state"]=="suspended"=>{
                    let mut blocker=replay["blocker"].clone();
                    super::include_parent_memory(&mut blocker,reserve);
                    s["goalReplayCursor"]=replay["checkpoint"].clone();s["goalReplayProgress"]=replay["progress"].clone();
                    return suspend(&s,blocker);
                },
                Ok(replay)=>{
                    let established=replay["state"]=="goal-achieved"&&replay["independentReplayVerified"]==true&&replay["externalEffectsAuthorized"]==false;
                    goal_result=Some(json!({"schema":"asterion.control.reviewed-goal-replay/1",
                        "sourceRoot":goal["sourceRoot"],"predecessorRevision":base["revision"],"evaluatedModelRevision":model["revision"],
                        "state":replay["state"],"goalEstablishedWithinCandidate":established,"result":if established{replay["result"].clone()}else{Value::Null},
                        "replayEvidence":replay["replayEvidence"],"sourceEvidence":replay["sourceEvidence"],
                        "acquisitionObjective":replay["acquisitionObjective"],"objective":goal["objective"],
                        "activationAuthorized":false,"externalEffectsAuthorized":false}));
                },
                Err(e) if e.starts_with("E_RESOURCE:")||e.starts_with("E_CANCELLED:")=>return suspend(&s,resource(&e,memory)),
                Err(e) if unavailable(&e)||e.starts_with("E_REVISION:")=>{
                    goal_result=Some(json!({"schema":"asterion.control.reviewed-goal-replay/1",
                        "sourceRoot":goal["sourceRoot"],"predecessorRevision":base["revision"],"evaluatedModelRevision":model["revision"],
                        "state":"unresolved","goalEstablishedWithinCandidate":false,"reason":e,"objective":goal["objective"],
                        "activationAuthorized":false,"externalEffectsAuthorized":false}));
                },
                Err(e)=>return Err(e),
            }
        }
        let mut result=json!({"schema":"asterion.control.repository-concept-acquisition/1","state":if count>0{"grounded-within-repository-contracts"}else{"unresolved"},
            "complete":true,"objectiveComplete":false,"model":model,"predecessorRevision":base["revision"],"entries":jobs,"acquiredConcepts":count,
            "sourcePartition":s["partition"],"sourceRolesAssignedBeforeCandidateExecution":true,"sourceIdentifiersNotNaturalLanguageQualification":true,
            "candidateDerivedFromOriginalSource":true,"generalLanguageQualified":false,"generalConceptualUnderstandingQualified":false,
            "externalEffectsAuthorized":false,"activationAuthorized":false});
        if let Some(replay)=goal_result{result["reviewedGoalReplay"]=replay;}
        return Ok(result);
    }
    let mut job=jobs[cursor].clone();
    if job["phase"]=="settled"{s["cursor"]=json!(cursor+1);return suspend(&s,Value::Null);}
    let (fit,held)=observations(&job,&s["partition"])?;
    if fit.is_empty()||held.is_empty(){
        job["phase"]=json!("settled");job["state"]=json!("source-separated-contract-evidence-required");
        s["jobs"][cursor]=job;s["cursor"]=json!(cursor+1);return suspend(&s,Value::Null);
    }
    let model=s.get("model").unwrap_or(base);
    let mut request=json!({"snapshot":q["snapshot"],"entry":job["entry"],"model":model,
        "expectedSourceIdentity":{"entry":job["entry"],"snapshotDigest":job["snapshotDigest"],"closureDigest":job["closureDigest"],"programDigest":job["programDigest"]},
        "lexicalEvidence":source_label(q,&job)?,"observations":fit,"evaluation":held,"grant":grant});
    if let Some(sources)=q.get("sourceDependencies"){request["sourceDependencies"]=sources.clone();}
    if let Some(inner)=job.get("inner"){request["checkpoint"]=inner.clone();}
    match repository_grounding::run(&request,cancel){
        Ok(result) if result["complete"]==true=>{
            job["phase"]=json!("settled");job["state"]=result["state"].clone();job["candidateResults"]=result["candidateResults"].clone();
            job["sourceIdentity"]=result["sourceIdentity"].clone();job["fitCases"]=json!(fit.len());job["heldCases"]=json!(held.len());
            if result["state"]=="grounded-within-observations"{
                if result["predecessorRevision"]!=model["revision"]||result["activationAuthorized"]!=false{return Err("E_INTEGRITY: original concept predecessor changed".into());}
                s["model"]=result["model"].clone();s["acquired"]=json!(s["acquired"].as_u64().unwrap_or(0)+1);
            }
            job.as_object_mut().unwrap().remove("inner");s["jobs"][cursor]=job;s["cursor"]=json!(cursor+1);suspend(&s,Value::Null)
        },
        Ok(result)=>{
            let mut blocker=result["blocker"].clone();
            super::include_parent_memory(&mut blocker,reserve);
            job["inner"]=result["checkpoint"].clone();s["jobs"][cursor]=job;suspend(&s,blocker)
        },
        Err(e) if e.starts_with("E_RESOURCE:")||e.starts_with("E_CANCELLED:")=>suspend(&s,resource(&e,memory)),
        Err(e) if unavailable(&e)=>{job["phase"]=json!("settled");job["state"]=json!("source-grounding-unresolved");job["reason"]=json!(e);job.as_object_mut().unwrap().remove("inner");
            s["jobs"][cursor]=job;s["cursor"]=json!(cursor+1);suspend(&s,Value::Null)},
        Err(e)=>Err(e),
    }
}
