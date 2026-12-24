//! Repository-level adapter for the admitted native Rust JSON function profile.
//! Every supplied source unit contributes its exact revision identity; only the
//! defining Rust module and its reached owned functions acquire semantics.
use super::{digest,nonempty,required,resident_bytes,rust_source,repository,python_source::raw_digest,evaluation};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};

fn manifest(snapshot:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
    let rows=snapshot["files"].as_array().filter(|v|!v.is_empty()).ok_or("E_SOURCE: supplied repository source units required")?;
    let mut files=BTreeMap::new();
    for row in rows{
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native Rust repository identity".into());}
        let path=nonempty(row,"path")?;if !repository::path_ok(&path){return Err("E_SCOPE: original repository path must be canonical".into());}
        let source=required(row,"source")?.as_str().ok_or("E_TYPE: exact repository source text")?;let sha=raw_digest(source);
        if row.get("sha256").is_some_and(|pin|pin!=&json!(sha)){return Err("E_REVISION: original repository source digest changed".into());}
        if files.insert(path.clone(),json!({"path":path,"module":row["module"],"sourceSha256":sha})).is_some(){return Err("E_SOURCE: duplicate original repository unit".into());}
    }Ok(files.into_values().collect())
}
fn available(input:&Value,memory:u64)->Result<u64,String>{memory.checked_sub(resident_bytes(input)?.saturating_mul(4)).filter(|n|*n>0).ok_or("E_RESOURCE: native Rust repository source memory admission".into())}
fn target_source<'a>(snapshot:&'a Value,path:&str)->Result<&'a str,String>{
    snapshot["files"].as_array().into_iter().flatten().find(|row|row["path"]==path).and_then(|row|row["source"].as_str()).ok_or("E_SOURCE: original Rust module absent".into())
}
pub(super) fn validate_inputs<'a>(snapshot:&Value,entry:&Value,inputs:impl IntoIterator<Item=&'a Value>)->Result<Value,String>{
    let path=nonempty(entry,"path")?;let symbol=nonempty(entry,"symbol")?;
    if entry["language"]!="rust"||!path.ends_with(".rs")||!repository::path_ok(&path){return Err("E_SCOPE: original Rust input requires an exact source entry".into());}
    rust_source::validate_inputs(target_source(snapshot,&path)?,&symbol,inputs)
}
pub(super) fn import(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let snapshot=required(q,"snapshot")?;let entry=required(q,"entry")?;
    let repo=nonempty(snapshot,"repositoryId")?;let revision=nonempty(snapshot,"revision")?;
    let path=nonempty(entry,"path")?;let symbol=nonempty(entry,"symbol")?;
    if entry["language"]!="rust"||!path.ends_with(".rs")||!repository::path_ok(&path){return Err("E_SCOPE: select an original Rust module and named function".into());}
    let memory=available(snapshot,q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20))?;
    let units=manifest(snapshot,cancel)?;let source=target_source(snapshot,&path)?;
    let (imported,linked)=if snapshot.get("rustBuildContext").is_some(){(super::rust_linker::import(snapshot,&path,&symbol,memory,cancel)?,true)}else{match rust_source::import(&json!({"source":source,"sourcePath":path,"entry":symbol,"grant":{"memoryBytes":memory}}),cancel){
        Ok(value)=>(value,false),
        Err(error) if error.starts_with("E_DEPENDENCY: unresolved Rust source callable")||error.starts_with("E_SCOPE: Rust callable is not a direct owned function")=>{
            (super::rust_linker::import(snapshot,&path,&symbol,memory,cancel)?,true)
        },
        Err(error)=>return Err(error),
    }};
    let mut identity=json!({"repositoryId":repo,"revision":revision,"sourceUnits":units,"entry":entry});if let Some(context)=snapshot.get("rustBuildContext"){identity["rustBuildContext"]=context.clone();}
    let closure=if linked{imported["sourceClosure"].as_array().ok_or("E_INVARIANT: linked Rust source closure")?.clone()}else{vec![json!({"path":path,"sourceSha256":imported["binding"]["sourceSha256"],"language":"rust"})]};
    let mut closure_identity=json!({"repositoryId":repo,"revision":revision,"sourceClosure":closure,"entry":entry});if let Some(context)=snapshot.get("rustBuildContext"){closure_identity["rustBuildContext"]=context.clone();}
    let mut result=json!({"state":"linked","schema":"asterion.control.repository-semantics/1","repositoryId":repo,"revision":revision,"entry":entry,
        "snapshotDigest":digest("control.engineering.rust-repository-snapshot",&identity)?,"closureDigest":digest("control.engineering.rust-repository-closure",&closure_identity)?,
        "sourceUnits":units,"sourceClosure":closure,"providedSourceUnits":units.len(),"semanticallyReachedSourceUnits":closure.len(),"identityOnlySourceUnits":units.len().saturating_sub(closure.len()),
        "originalEntryBinding":imported["binding"],"program":imported["program"],"programDigest":imported["binding"]["programDigest"],"semantics":imported["semantics"],
        "parserAuthority":imported["parserAuthority"],"singleModuleProfile":!linked,"resolvedSymbols":imported["resolvedSymbols"],"dependencyRoutes":imported["dependencyRoutes"],"crateRoot":imported["crateRoot"],"ambientModuleCodeExecuted":false,"repositoryIdentityAuthenticatedByThisOperation":false,
        "generalRepositoryComprehension":false,"publicationAuthorized":false,"limitations":["reached owned pure Rust functions; explicit original external module declarations and import aliases only","compiler-dependent dispatch, inline modules, custom module path attributes and macro expansion require additional qualification"]});if let Some(context)=imported.get("actualExplicitRustBuildContext"){result["actualExplicitRustBuildContext"]=context.clone();}Ok(result)
}
fn retained_symbols(old:&Value,new:&Value)->bool{
    let symbols=|value:&Value|value["resolvedSymbols"].as_array().into_iter().flatten().map(|row|json!({"module":row["module"],"symbol":row["symbol"],"path":row["path"]}).to_string()).collect::<BTreeSet<_>>();
    let paths=|value:&Value|value["sourceClosure"].as_array().into_iter().flatten().filter_map(|row|row["path"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
    symbols(old).is_subset(&symbols(new))&&paths(old).is_subset(&paths(new))
}
pub(super) fn propose(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let snapshot=required(q,"snapshot")?;let entry=required(q,"entry")?;let candidate=required(q,"candidate")?;
    let path=nonempty(entry,"path")?;let symbol=nonempty(entry,"symbol")?;
    let memory=available(q,q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20))?;
    let original=import(&json!({"snapshot":snapshot,"entry":entry,"grant":{"memoryBytes":memory}}),cancel)?;
    if original["snapshotDigest"]!=json!(nonempty(q,"snapshotDigest")?){return Err("E_REVISION: original Rust repository snapshot changed".into());}
    let checks=q["checks"].as_array().filter(|v|!v.is_empty()).ok_or("E_EVIDENCE: original Rust target and caller assessment cases required")?;
    let target=checks.iter().find(|row|row["entry"]==*entry).ok_or("E_EVIDENCE: independent exact Rust target observations required")?;
    let source=target_source(snapshot,&path)?;let linked=original["singleModuleProfile"]!=true;
    let mut patch=if linked{rust_source::linked_patch(snapshot,&original,candidate,cancel)?}else{
        rust_source::propose(&json!({"source":source,"sourcePath":path,"entry":symbol,"sourceSha256":original["originalEntryBinding"]["sourceSha256"],
            "candidate":candidate,"cases":target["cases"],"grant":{"memoryBytes":memory}}),cancel)?
    };
    let mut revised=snapshot.clone();let unit=revised["files"].as_array_mut().ok_or("E_SOURCE: Rust repository source units")?.iter_mut().find(|row|row["path"]==path).ok_or("E_SOURCE: revised Rust source unit")?;
    unit["source"]=patch["replacementSource"].clone();unit["sha256"]=patch["afterSha256"].clone();
    let revision=digest("control.engineering.rust-repository-proposed-revision",&json!({"base":original["snapshotDigest"],"path":path,"after":patch["afterSha256"]}))?;
    revised["revision"]=json!(format!("proposed:{revision}"));
    let after=import(&json!({"snapshot":revised,"entry":entry,"grant":{"memoryBytes":memory}}),cancel)?;
    if linked{
        if after["singleModuleProfile"]==true||!retained_symbols(&original,&after){return Err(super::repository_revision::candidate_error("E_SCOPE: linked Rust repair removed original owned source routes".into()));}
        patch["relinkedProgramDigest"]=after["programDigest"].clone();patch["nativeReconstructionReparsed"]=json!(true);
    }else if after["programDigest"]!=patch["relinkedProgramDigest"]{return Err("E_INVARIANT: Rust revised repository linkage diverged from reconstructed original module".into());}
    let mut jobs=Vec::new();let mut seen=BTreeSet::new();let roots=required(candidate,"trainingRoots")?;
    for check in checks{
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: Rust repository caller assessment preparation".into());}
        let target_entry=required(check,"entry")?;let cases=required(check,"cases")?;
        if target_entry["language"]=="rust"{
            let rows=super::observations(cases,false)?;
            validate_inputs(snapshot,target_entry,rows.iter().map(|row|&row.input))?;
        }
        if !seen.insert(digest("control.engineering.repository-check-entry",target_entry)?){return Err("E_EVIDENCE: duplicate Rust repository assessment entry".into());}
        let target=target_entry==entry;
        let old=if target{original.clone()}else{repository::import(&json!({"snapshot":snapshot,"entry":target_entry,"grant":{"memoryBytes":memory}}),cancel)?};
        let new=if target{after.clone()}else{repository::import(&json!({"snapshot":revised,"entry":target_entry,"grant":{"memoryBytes":memory}}),cancel)?};
        if old["originalEntryBinding"]["parameters"]!=new["originalEntryBinding"]["parameters"]||!retained_symbols(&old,&new){return Err("E_SCOPE: original repository caller signature or owned linkage changed unexpectedly".into());}
        let eval=|program:&Value|evaluation::start_evaluation(&json!({"program":program,"cases":cases,"trainingRoots":roots}));
        jobs.push(json!({"entry":target_entry,"originalProgramDigest":old["programDigest"],"revisedProgramDigest":new["programDigest"],
            "originalClosureDigest":old["closureDigest"],"revisedClosureDigest":new["closureDigest"],
            "originalBehavior":eval(&old["program"])?,"relinkedBehavior":eval(&new["program"])?,"constructedBehavior":if target{eval(&candidate["program"])?}else{Value::Null}}));
        if resident_bytes(&json!(jobs))?.saturating_mul(4)>memory{return Err("E_RESOURCE: native Rust repository assessment cursor admission".into());}
    }
    let mut source_patch=patch;source_patch.as_object_mut().unwrap().remove("assessmentJobs");
    Ok(json!({"schema":"asterion.control.repository-revision-proposal/1","state":"repository-revision-proposed","repositoryId":original["repositoryId"],
        "baseRevision":original["revision"],"baseSnapshotDigest":original["snapshotDigest"],"proposedRevision":revised["revision"],"proposedSnapshotDigest":after["snapshotDigest"],
        "originalEntry":entry,"patch":source_patch,"assessmentJobs":jobs,"assessmentState":"pending independent execution using cognition.engineering.evaluate.resume for each exact cursor",
        "nativeReconstructionReparsedFromOriginalModule":true,"originalSnapshotModified":false,"unselectedModulesModified":false,"generalRepositoryQualification":false,
        "qualificationScope":"admitted owned Rust source and explicit static module linkage; independent native execution, not host compiler or general Rust runtime qualification",
        "publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
