//! Turn an evidence-driven native repair into a reviewable revision of the
//! original repository, then re-link downstream entries from the revised bytes.
//! Neither candidate code nor module initialization is executed by Python, and
//! no filesystem, network, commit or publication authority is granted here.
use super::{digest,nonempty,required,repository,python_source,evaluation,resident_bytes};
use serde_json::{json,Value};
use std::{collections::BTreeSet,sync::atomic::{AtomicBool,Ordering}};

fn link(snapshot:&Value,entry:&Value,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
    repository::import(&json!({"snapshot":snapshot,"entry":entry,"grant":{"memoryBytes":memory}}),cancel)
}
fn checkpoint(program:&Value,cases:&Value,roots:&Value)->Result<Value,String>{
    evaluation::start_evaluation(&json!({"program":program,"cases":cases,"trainingRoots":roots}))
}
fn symbols(link:&Value)->BTreeSet<String>{
    link["resolvedSymbols"].as_array().into_iter().flatten().filter_map(|row|{
        if link["entry"]["language"]=="java"{
            Some(json!([row["path"],row["type"],row["symbol"],row["parameterTypes"]]).to_string())
        }else if link["entry"]["language"]=="kotlin"{Some(json!([row["path"],row["package"],row["symbol"],row["parameterTypes"]]).to_string())}
        else{Some(json!([row["module"].as_str()?,row["symbol"].as_str()?]).to_string())}
    }).collect()
}

// A candidate-level source refusal is distinct from a stale revision,
// malformed independent evidence, or relinking invariant failure.
pub(super) const CANDIDATE_REJECTION:&str="E_UNSUPPORTED: candidate source reconstruction: ";
pub(super) fn candidate_error(error:String)->String{
    if error.starts_with("E_UNSUPPORTED:")||error.starts_with("E_SCOPE:"){format!("{CANDIDATE_REJECTION}{error}")}else{error}
}

pub(super) fn propose(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    if q["entry"]["language"]=="rust"{return super::rust_repository::propose(q,cancel);}
    let original=required(q,"snapshot")?;
    let entry=required(q,"entry")?;
    let candidate=required(q,"candidate")?;
    let proposal=required(candidate,"sourceProposal")?;
    let program=required(candidate,"program")?;
    let roots=required(candidate,"trainingRoots")?;
    let checks=q["checks"].as_array().filter(|v|!v.is_empty()).ok_or("E_EVIDENCE: explicit target and caller assessment cases required")?;
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
    let reserve=resident_bytes(q)?.saturating_mul(8);
    let remaining=memory.checked_sub(reserve).filter(|m|*m>0).ok_or("E_RESOURCE: repository revision admission")?;
    if original["files"].as_array().ok_or("E_SOURCE: original snapshot files")?.iter().any(|v|v.get("syntax").is_some()){
        return Err("E_SCOPE: repository revisions must derive syntax from the original source bytes".into());
    }
    let before=link(original,entry,remaining,cancel)?;
    if before["snapshotDigest"]!=json!(nonempty(q,"snapshotDigest")?)||
        proposal["beforeDigest"]!=before["programDigest"]||proposal["afterDigest"]!=candidate["programDigest"]||
        candidate["programDigest"]!=digest("control.engineering.source",program)?||proposal["replacementProgram"]!=*program||
        proposal["nativeAuthoredReplacement"]!=true||proposal["beforeDigest"]==proposal["afterDigest"]{
        return Err("E_REVISION: repair candidate is not bound to this exact original repository entry".into());
    }
    let binding=&before["originalEntryBinding"];
    let path=nonempty(binding,"sourcePath")?;
    let java=entry["language"]=="java";let kotlin=entry["language"]=="kotlin";
    let module=if java||kotlin{None}else{Some(nonempty(binding,"module")?)};
    let mut revised=original.clone();
    let files=revised["files"].as_array_mut().ok_or("E_SOURCE: revision source units")?;
    let file=files.iter_mut().find(|row|row["path"]==path&&module.as_ref().is_none_or(|module|row["module"]==*module)).ok_or("E_INVARIANT: original entry module missing")?;
    let source=nonempty(file,"source")?;
    let emitted=if java{crate::reasoning::source::java_values::emit(binding,&source,program,&before,entry)}else if kotlin{crate::reasoning::source::kotlin::emit(binding,&source,program,&before,entry)}else{python_source::emit(&json!({"binding":binding,"source":source,"program":program}))}.map_err(candidate_error)?;
    // The expression backend may inline selected dependencies. Do not silently
    // flatten a cross-file architecture: preserve reached source symbols and
    // modules below, or refuse to make this revision candidate.
    if emitted["helperInsertion"].is_object(){return Err(candidate_error("E_UNSUPPORTED: repository-level helper insertion requires module namespace and import ownership qualification".into()));}
    let replacement=nonempty(&emitted,"replacementSource")?;
    if replacement==source{return Err(candidate_error("E_UNSUPPORTED: source reconstruction made no change".into()));}
    file["source"]=json!(replacement);file["sha256"]=emitted["afterSha256"].clone();
    let proposed_revision=digest("control.engineering.repository-proposed-revision",&json!({"base":before["snapshotDigest"],"path":path,"after":emitted["afterSha256"]}))?;
    revised["revision"]=json!(format!("proposed:{proposed_revision}"));
    let after=link(&revised,entry,remaining,cancel).map_err(candidate_error)?;
    if binding["signature"]!=after["originalEntryBinding"]["signature"]||kotlin&&binding["returnType"]!=after["originalEntryBinding"]["returnType"]||
        !symbols(&before).is_subset(&symbols(&after)){
        return Err(candidate_error("E_SCOPE: native emission changed an original signature or removed a reached owned dependency".into()));
    }
    let mut jobs=Vec::new();let mut seen=BTreeSet::new();let mut target_evaluated=false;
    for check in checks{
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: repository revision preparation".into());}
        let observed_entry=required(check,"entry")?;let cases=required(check,"cases")?;
        let identity=digest("control.engineering.repository-check-entry",observed_entry)?;
        if !seen.insert(identity){return Err("E_EVIDENCE: repeated repository assessment entry".into());}
        let target=observed_entry==entry;
        let old=if target{before.clone()}else{link(original,observed_entry,remaining,cancel)?};
        let new=if target{after.clone()}else{link(&revised,observed_entry,remaining,cancel)?};
        if old["originalEntryBinding"]["signature"]!=new["originalEntryBinding"]["signature"]||!symbols(&old).is_subset(&symbols(&new)){
            return Err("E_SCOPE: downstream entry signature or reached source symbol changed unexpectedly".into());
        }
        if observed_entry["language"]=="java"{for case in super::observations(cases,false)?{crate::reasoning::source::java_values::validate_input(&old["originalEntryBinding"],&case.input)?;crate::reasoning::source::java_values::validate_input(&new["originalEntryBinding"],&case.input)?;}}
        if observed_entry["language"]=="kotlin"{for case in super::observations(cases,false)?{if !super::source_projection::matches(&old["originalEntryBinding"]["inputProjection"],&case.input)?||!super::source_projection::matches(&new["originalEntryBinding"]["inputProjection"],&case.input)?{return Err("E_SCOPE: Kotlin independent assessment input differs from original signature".into());}}}
        if target{target_evaluated=true;}
        let result=json!({"entry":observed_entry,"originalProgramDigest":old["programDigest"],"revisedProgramDigest":new["programDigest"],
            "originalClosureDigest":old["closureDigest"],"revisedClosureDigest":new["closureDigest"],
            "originalBehavior":checkpoint(&old["program"],cases,roots)?,"relinkedBehavior":checkpoint(&new["program"],cases,roots)?,
            "constructedBehavior":if target{checkpoint(program,cases,roots)?}else{Value::Null}});
        jobs.push(result);
        if resident_bytes(&json!(jobs))?.saturating_mul(4)>remaining{return Err("E_RESOURCE: repository assessment cursor admission".into());}
    }
    if !target_evaluated{return Err("E_EVIDENCE: the actual revised entry must have independent assessment cases".into());}
    Ok(json!({"schema":"asterion.control.repository-revision-proposal/1","state":"repository-revision-proposed","repositoryId":before["repositoryId"],
        "baseRevision":before["revision"],"baseSnapshotDigest":before["snapshotDigest"],"proposedRevision":revised["revision"],
        "proposedSnapshotDigest":after["snapshotDigest"],"originalEntry":entry,"patch":emitted,"assessmentJobs":jobs,
        "assessmentState":"pending independent execution using cognition.engineering.evaluate.resume for each exact cursor",
        "nativeReconstructionReparsedFromOriginalModule":true,"originalSnapshotModified":false,"unselectedModulesModified":false,
        "generalRepositoryQualification":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
