//! Assemble nonoverlapping assessed native source proposals against the same
//! immutable repository snapshot, then re-link and re-execute the original
//! contracts against the actual combined source. This is a draft, not a
//! repository write, host compiler result, or publication authorization.
use super::{digest,required,nonempty,repository,python_source,evaluation,resident_bytes};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};

fn binding(q:&Value)->Result<String,String>{
    digest("control.engineering.repository-assembly-input",&json!({"snapshot":required(q,"snapshot")?,"maintenance":required(q,"maintenance")?,"selectedEntries":q["selectedEntries"]}))
}
fn suspended(state:&Value,blocker:Value)->Result<Value,String>{
    Ok(json!({"state":"suspended","complete":false,"objectiveComplete":false,"checkpoint":{"state":state,
        "digest":digest("control.engineering.repository-assembly-cursor",state)?},"blocker":blocker,
        "progress":{"stage":state["phase"],"entriesProcessed":state["index"],"entriesTotal":state["entriesTotal"]},
        "publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
fn assembly_source<'a>(snapshot:&'a Value,path:&str)->Result<&'a str,String>{
    let mut rows=snapshot["files"].as_array().ok_or("E_SOURCE: combined source units")?.iter().filter(|row|row["path"]==path);
    let row=rows.next().ok_or("E_SOURCE: combined source path absent")?;
    if rows.next().is_some(){return Err("E_SCOPE: duplicate original source path".into());}
    row["source"].as_str().ok_or("E_SOURCE: exact original source text".into())
}
struct Edit{start:usize,end:usize,text:String,entry:Value}
fn assemble(q:&Value,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let snapshot=&q["snapshot"];let maintenance=&q["maintenance"];
    if maintenance["schema"]!="asterion.control.repository-maintenance/1"||maintenance["state"]!="maintenance-assessment-completed"||
        maintenance["publicationAuthorized"]!=false||maintenance["independentEntryProposalsCombined"]!=false{
        return Err("E_SCOPE: settled original maintenance assessment required".into());
    }
    let entries=maintenance["entries"].as_array().ok_or("E_EVIDENCE: original maintenance entries")?;
    let selected=q.get("selectedEntries").map(|v|v.as_array().ok_or("E_TYPE: selected original proposal entries")).transpose()?;
    let mut found=BTreeSet::new();let mut edits=BTreeMap::<String,Vec<Edit>>::new();
    for row in entries{
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: source draft assembly".into());}
        let entry=&row["entry"];if selected.is_some_and(|s|!s.contains(entry)){continue;}
        if row["state"]!="revision-proposed-and-assessed"{if selected.is_some(){return Err("E_EVIDENCE: selected entry has no assessed source proposal".into());}continue;}
        let key=digest("control.engineering.repository-entry",entry)?;
        if !found.insert(key){return Err("E_SCOPE: duplicate selected source proposal".into());}
        let detail=&row["detail"];let proposal=&detail["proposal"];let patch=&proposal["patch"];
        if detail["detail"]["declaredCasesPassed"]!=true||detail["publicationAuthorized"]!=false||
            proposal["baseRevision"]!=snapshot["revision"]||proposal["repositoryId"]!=snapshot["repositoryId"]||
            proposal["originalEntry"]!=*entry||patch["publicationAuthorized"]!=false||patch["helperInsertion"].is_object(){
            return Err("E_REVISION: assessed source proposal identity or scope changed".into());
        }
        let linked=repository::import(&json!({"snapshot":snapshot,"entry":entry,"grant":grant}),cancel)?;
        if linked["snapshotDigest"]!=proposal["baseSnapshotDigest"]||linked["originalEntryBinding"]["sourcePath"]!=patch["sourcePath"]{
            return Err("E_REVISION: assessed proposal original repository binding changed".into());
        }
        let path=nonempty(patch,"sourcePath")?;let source=assembly_source(snapshot,&path)?;
        if python_source::raw_digest(source)!=nonempty(patch,"beforeSha256")?{return Err("E_REVISION: original patch source changed".into());}
        let edit=&patch["patch"];
        let start=usize::try_from(edit["startByte"].as_u64().ok_or("E_SOURCE: original patch start")?).map_err(|_|"E_SOURCE: patch extent")?;
        let end=usize::try_from(edit["endByte"].as_u64().ok_or("E_SOURCE: original patch end")?).map_err(|_|"E_SOURCE: patch extent")?;
        let before=source.get(start..end).ok_or("E_SOURCE: original patch UTF-8 byte extent")?;
        let text=edit["after"].as_str().ok_or("E_SOURCE: replacement patch text")?;
        if edit["before"]!=before||start==end{return Err("E_REVISION: original replacement span differs".into());}
        let replacement=format!("{}{text}{}",&source[..start],&source[end..]);
        if patch["replacementSource"]!=replacement||patch["afterSha256"]!=python_source::raw_digest(&replacement){
            return Err("E_INTEGRITY: assessed replacement differs from its original byte patch".into());
        }
        edits.entry(path).or_default().push(Edit{start,end,text:text.into(),entry:entry.clone()});
    }
    if found.is_empty()||selected.is_some_and(|s|s.len()!=found.len()){return Err("E_EVIDENCE: nonempty distinct assessed proposals required".into());}
    let mut changes=vec![];
    for (path,mut patches) in edits{
        patches.sort_by_key(|edit|edit.start);
        if patches.windows(2).any(|p|p[0].end>p[1].start){
            return Ok(json!({"state":"overlapping-proposals","path":path,"entries":patches.iter().map(|edit|&edit.entry).collect::<Vec<_>>(),
                "reason":"separate assessed edits overlap in original source coordinates; no combined draft created"}));
        }
        let original=assembly_source(snapshot,&path)?;let mut replacement=original.to_owned();
        for patch in patches.iter().rev(){replacement.replace_range(patch.start..patch.end,&patch.text);}
        changes.push(json!({"path":path,"beforeSha256":python_source::raw_digest(original),"afterSha256":python_source::raw_digest(&replacement),
            "replacementSource":replacement,"entries":patches.iter().map(|edit|&edit.entry).collect::<Vec<_>>() }));
    }
    let revision=digest("control.engineering.assembled-repository-revision",&json!({"repository":snapshot["repositoryId"],"base":snapshot["revision"],
        "changes":changes.iter().map(|c|json!({"path":c["path"],"beforeSha256":c["beforeSha256"],"afterSha256":c["afterSha256"]})).collect::<Vec<_>>() }))?;
    Ok(json!({"state":"assembled","revision":format!("draft:{revision}"),"changes":changes,"proposals":found.len()}))
}
fn revised(snapshot:&Value,draft:&Value)->Result<Value,String>{
    let mut out=snapshot.clone();out["revision"]=draft["revision"].clone();
    let files=out["files"].as_array_mut().ok_or("E_SOURCE: draft original files")?;
    for change in draft["changes"].as_array().ok_or("E_CHECKPOINT: combined source edits")?{
        let file=files.iter_mut().find(|row|row["path"]==change["path"]).ok_or("E_SOURCE: draft change path no longer present")?;
        let source=file["source"].as_str().ok_or("E_SOURCE: exact original source bytes")?;
        let replacement=nonempty(change,"replacementSource")?;
        if change["beforeSha256"]!=python_source::raw_digest(source)||change["afterSha256"]!=python_source::raw_digest(&replacement){
            return Err("E_REVISION: combined exact source edit changed".into());
        }
        file["source"]=json!(replacement);file["sha256"]=change["afterSha256"].clone();
    }
    Ok(out)
}
fn closure_paths(value:&Value)->BTreeSet<String>{
    value["sourceClosure"].as_array().into_iter().flatten().filter_map(|row|row["path"].as_str().map(str::to_owned)).collect()
}
fn owned_symbols(value:&Value)->BTreeSet<String>{
    value["resolvedSymbols"].as_array().into_iter().flatten().map(|r|json!({"module":r["module"],"path":r["path"],"symbol":r["symbol"],"type":r["type"],"parameterTypes":r["parameterTypes"]}).to_string()).collect()
}
fn cases(snapshot:&Value,row:&Value)->Result<Vec<Value>,String>{
    let mut cases=vec![];
    for contract in row["contracts"].as_array().into_iter().flatten(){
        let path=nonempty(contract,"sourcePath")?;let source=assembly_source(snapshot,&path)?;
        let sha=python_source::raw_digest(source);
        let start=usize::try_from(contract["startByte"].as_u64().ok_or("E_EVIDENCE: original contract start")?).map_err(|_|"E_EVIDENCE: contract extent")?;
        let end=usize::try_from(contract["endByte"].as_u64().ok_or("E_EVIDENCE: original contract end")?).map_err(|_|"E_EVIDENCE: contract extent")?;
        let span=source.get(start..end).ok_or("E_EVIDENCE: original contract span")?;
        if contract["entry"]!=row["entry"]||contract["sourceSha256"]!=sha||contract["sourceRoot"]!=format!("sha256:{sha}")||
            contract["assertionSha256"]!=python_source::raw_digest(span)||contract["observedPass"]!=false{
            return Err("E_INTEGRITY: original compatibility contract identity changed".into());
        }
        cases.push(json!({"id":contract["id"],"sourceRoot":contract["sourceRoot"],"partition":"evaluation","input":contract["input"],"output":contract["output"]}));
    }
    Ok(cases)
}
fn resource(error:&str)->bool{error.starts_with("E_RESOURCE:")||error.starts_with("E_CANCELLED:")}
fn blocker(error:&str,memory:u64)->Value{if error.starts_with("E_CANCELLED:"){json!({"kind":"interrupted"})}else{json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":error})}}
fn settle(state:&mut Value,receipt:Value)->Result<(),String>{
    state["receipts"].as_array_mut().ok_or("E_CHECKPOINT: assembly receipts")?.push(receipt);
    state["index"]=json!(state["index"].as_u64().ok_or("E_CHECKPOINT: draft entry index")?+1);
    state["phase"]=json!("link");state.as_object_mut().unwrap().remove("inner");Ok(())
}
pub(super) fn run(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let pin=binding(q)?;let entries=q["maintenance"]["entries"].as_array().ok_or("E_EVIDENCE: original maintenance entries")?;
    let mut state=if let Some(cursor)=q.get("checkpoint"){
        let s=required(cursor,"state")?;
        if cursor["digest"]!=digest("control.engineering.repository-assembly-cursor",s)?||s["binding"]!=pin||s["schema"]!="asterion.control.repository-assembly-cursor/1"{return Err("E_REVISION: combined source draft continuation changed".into());}
        s.clone()
    }else{json!({"schema":"asterion.control.repository-assembly-cursor/1","binding":pin,"phase":"assemble","index":0,"entriesTotal":entries.len(),"receipts":[]})};
    if cancel.load(Ordering::Acquire){return suspended(&state,json!({"kind":"interrupted"}));}
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
    let reserve=resident_bytes(q)?.saturating_mul(3).saturating_add(resident_bytes(&state)?.saturating_mul(3));
    let Some(available)=memory.checked_sub(reserve).filter(|v|*v>0)else{return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(1)}));};
    let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(available);
    if state["phase"]=="assemble"{
        let draft=match assemble(q,&grant,cancel){Ok(draft)=>draft,Err(e) if resource(&e)=>return suspended(&state,blocker(&e,memory)),Err(e)=>return Err(e)};
        if draft["state"]!="assembled"{
            return Ok(json!({"schema":"asterion.control.repository-assembly/1","state":draft["state"],"detail":draft,"complete":true,"objectiveComplete":false,
                "independentEntryProposalsCombined":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));
        }
        state["draft"]=draft;state["phase"]=json!("link");return suspended(&state,Value::Null);
    }
    let index=state["index"].as_u64().ok_or("E_CHECKPOINT: draft entry index")? as usize;
    if index==entries.len(){
        let receipts=state["receipts"].as_array().ok_or("E_CHECKPOINT: combined source receipts")?;
        let passed=receipts.iter().filter(|r|r["state"]=="contracts-passed").count();
        let failures=receipts.iter().filter(|r|r["state"]=="contracts-failed"||r["state"]=="relink-regression").count();
        return Ok(json!({"schema":"asterion.control.repository-assembly/1","state":if failures==0&&passed>0{"draft-contracts-assessed"}else{"draft-rejected-or-unresolved"},
            "complete":true,"objectiveComplete":false,"draft":state["draft"],"entries":receipts,"assessedEntries":passed,"failedEntries":failures,
            "unassessedEntries":receipts.len()-passed-failures,"compatibilityChecksPassed":failures==0&&passed>0,
            "independentEntryProposalsCombined":true,"independentGeneralizationEstablished":false,"generalRepositoryQualification":false,
            "originalSnapshotModified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));
    }
    let row=entries.get(index).ok_or("E_CHECKPOINT: draft index outside original entries")?;let entry=&row["entry"];
    if state["phase"]=="link"{
        let old=match repository::import(&json!({"snapshot":q["snapshot"],"entry":entry,"grant":grant}),cancel){
            Ok(v)=>v,Err(e) if resource(&e)=>return suspended(&state,blocker(&e,memory)),
            Err(e)=>{settle(&mut state,json!({"entry":entry,"state":"original-source-unresolved","reason":e}))?;return suspended(&state,Value::Null);}
        };
        let snapshot=revised(&q["snapshot"],&state["draft"])?;
        let new=match repository::import(&json!({"snapshot":snapshot,"entry":entry,"grant":grant}),cancel){
            Ok(v)=>v,Err(e) if resource(&e)=>return suspended(&state,blocker(&e,memory)),
            Err(e)=>{settle(&mut state,json!({"entry":entry,"state":"relink-regression","reason":e}))?;return suspended(&state,Value::Null);}
        };
        let a=&old["originalEntryBinding"];let b=&new["originalEntryBinding"];
        if a["signature"]!=b["signature"]||a["parameters"]!=b["parameters"]||!owned_symbols(&old).is_subset(&owned_symbols(&new))||!closure_paths(&old).is_subset(&closure_paths(&new)){
            settle(&mut state,json!({"entry":entry,"state":"relink-regression","reason":"original owned source signature or dependency was lost"}))?;
            return suspended(&state,Value::Null);
        }
        let cases=cases(&q["snapshot"],row)?;
        if cases.is_empty(){settle(&mut state,json!({"entry":entry,"state":"linked-no-contracts","programDigest":new["programDigest"]}))?;return suspended(&state,Value::Null);}
        if entry["language"]=="rust"{super::rust_repository::validate_inputs(&snapshot,entry,cases.iter().map(|case|&case["input"]))?;}
        if entry["language"]=="java"{for case in &cases{crate::reasoning::source::java_values::validate_input(&new["originalEntryBinding"],&case["input"])?;}}
        if entry["language"]=="kotlin"{
            if a["inputProjection"]!=b["inputProjection"]{settle(&mut state,json!({"entry":entry,"state":"relink-regression","reason":"original Kotlin input projection changed"}))?;return suspended(&state,Value::Null);}
            for case in &cases{if !super::source_projection::matches(&a["inputProjection"],&case["input"])?||!super::source_projection::matches(&b["inputProjection"],&case["input"])?{return Err("E_SCOPE: Kotlin assembled independent input does not match the original source projection".into());}}
        }
        // This is compatibility with original source requirements, including
        // earlier fit and held roots. It is not a new independent trial.
        state["inner"]=evaluation::start_evaluation(&json!({"program":new["program"],"cases":cases,"trainingRoots":[]}))?;
        state["phase"]=json!("evaluate");return suspended(&state,Value::Null);
    }
    if state["phase"]!="evaluate"{return Err("E_CHECKPOINT: draft assessment phase".into());}
    let result=evaluation::resume_evaluation(&state["inner"],&grant,cancel)?;
    if result["complete"]==true{
        settle(&mut state,json!({"entry":entry,"state":if result["passed"]==true{"contracts-passed"}else{"contracts-failed"},"assessment":result,
            "originalContractCompatibilityOnly":true}))?;suspended(&state,Value::Null)
    }else{
        state["inner"]=result["checkpoint"].clone();let mut blocked=result["blocker"].clone();
        super::include_parent_memory(&mut blocked,reserve);
        suspended(&state,blocked)
    }
}
