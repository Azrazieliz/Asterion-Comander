//! Discover native executable machinery in selected source documents,
//! laboratory reports and reverse-engineering observations. A source
//! projection is evidence of code, not permission to load remote code.
//! Only the owned, pure reference language can enter the acquisition corpus.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
use super::engineering;
#[path="source_operator_projections.rs"] mod projections;
pub type R<T>=Result<T,String>;
pub fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_TYPE: operator source {k}"))}
pub fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn upstream(row:&Value,memory:u64)->R<BTreeSet<&str>>{let Some(pins)=row.get("originalIndependentWitnessSha256s").filter(|p|!p.is_null())else{return Ok(BTreeSet::new())};let rows=pins.as_array().ok_or("E_SCOPE: original operator upstream witness extent")?;if (rows.len()as u64).saturating_mul(128)>memory{return Err("E_RESOURCE: actual original operator witness inventory exceeds physical memory".into());}let mut result=BTreeSet::new();for p in rows{let p=p.as_str().filter(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("E_INTEGRITY: original operator upstream witness pin")?;if !result.insert(p){return Err("E_INTEGRITY: duplicate original operator upstream witness pin".into());}}Ok(result)}
pub fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: original operator inventory".into())}else{Ok(())}}
fn projected_extent(pointer:&str,program:&Value,evidence:&Value)->R<u64>{Ok((pointer.len()as u64).saturating_add(128).saturating_add(engineering::resident_bytes(program)?).saturating_add(engineering::resident_bytes(evidence)?).saturating_mul(2))}
fn paths(v:&Value,p:&str,out:&mut Vec<(String,Value,Value)>,grant:&Value,c:&AtomicBool)->R<()>{
    // Walk the original source iteratively; a fixed nesting depth or number
    // of discovered operators is not an evidence or intelligence boundary.
    // Retain every actual observation subject to the supplied physical
    // working memory, and stop with a real resource requirement if necessary.
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut retained=0u64;for(path,program,evidence)in out.iter(){retained=retained.saturating_add(projected_extent(path,program,evidence)?);}
    let mut pending=vec![(v,p.to_owned())];let mut pending_bytes=(p.len()as u64).saturating_add(64);
    macro_rules! push {($v:expr,$p:expr)=>{{let path=$p;let extent=(path.len()as u64).saturating_add(64);let needed=retained.saturating_add(pending_bytes).saturating_add(extent);if needed>memory{return Err(format!("E_RESOURCE: original source traversal needs {needed} physical bytes"));}pending_bytes=pending_bytes.saturating_add(extent);pending.push(($v,path));}};}
    while let Some((v,path))=pending.pop(){stop(c)?;pending_bytes=pending_bytes.saturating_sub((path.len()as u64).saturating_add(64));
        if v["schema"]=="asterion.program/1"{
            if engineering::validate_owned_execution(v).is_ok(){let extent=projected_extent(&path,v,&Value::Null)?;let needed=retained.saturating_add(pending_bytes).saturating_add(extent);if needed>memory{return Err(format!("E_RESOURCE: original executable source inventory needs {needed} physical bytes"));}retained=retained.saturating_add(extent);out.push((path,v.clone(),Value::Null));}continue;
        }
        let available=memory.saturating_sub(retained).saturating_sub(pending_bytes);let mut physical=grant.clone();physical["memoryBytes"]=json!(available);
        let actual=projections::discover(v,&path,&physical,c)?;if !actual.is_empty(){for(pointer,program,evidence)in actual{let extent=projected_extent(&pointer,&program,&evidence)?;let needed=retained.saturating_add(pending_bytes).saturating_add(extent);if needed>memory{return Err(format!("E_RESOURCE: original source projection inventory needs {needed} physical bytes"));}retained=retained.saturating_add(extent);out.push((pointer,program,evidence));}continue;}
        if let Some(m)=v.as_object(){for(k,v)in m.iter().rev(){push!(v,format!("{path}/{}",esc(k)));}}
        if let Some(a)=v.as_array(){for(i,v)in a.iter().enumerate().rev(){push!(v,format!("{path}/{i}"));}}
    }Ok(())
}
/// Collect only explicitly selected exact original source projections. An
/// evaluation source or its identical body cannot secretly contribute code.
pub fn discover(q:&Value,c:&AtomicBool)->R<Vec<Value>>{
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let mut retained=0u64;
    let eval:BTreeSet<_>=q["evaluationSourceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let mut eval_hashes=BTreeSet::new();
    let mut available=BTreeMap::new();
    for r in q["sourceObservations"].as_array().into_iter().flatten(){
        let id=st(r,"sourceId")?;
        if available.insert(id,r).is_some(){return Err("E_SCOPE: duplicate original source identity".into());}
        if eval.contains(id){eval_hashes.insert(st(r,"sourceSha256")?);for p in upstream(r,memory)?{eval_hashes.insert(p);}}
    }
    let mut selected=BTreeSet::new();let mut result=Vec::new();
    for id in q["operatorSourceIds"].as_array().into_iter().flatten(){
        let id=id.as_str().ok_or("E_TYPE: selected original operator source")?;
        if !selected.insert(id)||eval.contains(id){return Err("E_SCOPE: operator sources must not be independent evaluation sources".into());}
        let row=available.get(id).ok_or("E_SCOPE: selected original operator source missing")?;
        let raw=st(row,"sourceJson")?;let source_sha=st(row,"sourceSha256")?;let scope=st(row,"sourceScopeDigest")?;let upstream_pins=upstream(row,memory)?;
        if row["originalSourceSelected"]!=true||row["externalEffectsAuthorized"]!=false||source_sha!=sha(raw)||scope.len()!=64||!scope.bytes().all(|b|b.is_ascii_hexdigit())||
            eval_hashes.contains(source_sha)||upstream_pins.iter().any(|p|eval_hashes.contains(p)){
            return Err("E_SCOPE: exact separately selected original operator source required".into());
        }
        let compiler_revision=row["sourceKind"]=="reviewed-actual-compiler-revision-experience";
        if compiler_revision&&(row["originalSourceOperatorOnly"]!=true||row["actualPairedCompilerRevisionEvidenceRevalidated"]!=true||upstream_pins.is_empty()){
            return Err("E_SCOPE: exact authenticated original paired compiler revision operator source required".into());
        }
        let source_resident=(raw.len()as u64).saturating_mul(8).saturating_add(65536);let needed=retained.saturating_add(source_resident);if needed>=memory{return Err(format!("E_RESOURCE: actual selected original source needs {needed} physical bytes before projection"));}
        let mut physical=q["grant"].clone();if !physical.is_object(){physical=json!({});}physical["memoryBytes"]=json!(memory-needed);
        let doc:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: structured original operator source")?;
        if row["sourceKind"]=="reviewed-failed-competence-construction"{
            if row["originalSourceOperatorOnly"]!=true||row["actualFailedCompetenceConstructionRevalidated"]!=true||upstream_pins.is_empty()||doc["schema"]!="asterion.control.failed-competence-original-program-abstraction-source/1"||doc["historicalBehaviorLabelsIncluded"]!=false||doc["abstractCandidateOnly"]!=true||doc["externalEffectsAuthorized"]!=false||engineering::digest("control.engineering.source",&doc["program"])?!=doc["originalFailedProgramDigest"].as_str().unwrap_or(""){return Err("E_SCOPE: exact original failed competence abstraction source required".into());}
            let prior_held=doc["originalHeldSourceWitnessPins"].as_array().filter(|a|!a.is_empty()).ok_or("E_SCOPE: exact prior protected held source witnesses")?.iter().map(|p|p.as_str().ok_or("E_SCOPE: prior held source pin")).collect::<Result<BTreeSet<_>,_>>()?;
            if !prior_held.is_subset(&upstream_pins)||q["sourceObservations"].as_array().into_iter().flatten().filter(|r|q["fitSourceIds"].as_array().into_iter().flatten().any(|id|id==&r["sourceId"])).any(|r|r["sourceSha256"].as_str().is_some_and(|p|prior_held.contains(p))||r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|p|prior_held.contains(p))){return Err("E_SCOPE: protected historical held outcomes cannot supply current abstraction fit".into());}
            let program=&doc["program"];engineering::validate_owned_execution(program)?;let program_sha=sha(&program.to_string());let key=sha(&json!([id,scope,source_sha,program_sha]).to_string());let content=std::iter::once(source_sha).chain(upstream_pins.iter().copied()).collect::<BTreeSet<_>>();
            let record=json!({"sourceRoot":format!("source-operator:{key}"),"sourceLineage":[id],"sourceContentLineage":content,"program":program,"inputTypes":doc["inputTypes"],"originalComputationDomainIdentity":doc["originalGoalDomainIdentity"],"abstractCandidateOnly":true,"originalCodeIsNotIndependentOutcomeEvidence":true,"sourceProgramWitness":{"sourceId":id,"sourceKind":row["sourceKind"],"sourceScopeDigest":scope,"sourceSha256":source_sha,"programPointer":"/program","programSha256":program_sha,"originalIndependentWitnessSha256s":row["originalIndependentWitnessSha256s"],"actualFailedCompetenceConstructionRevalidated":true},"externalEffectsAuthorized":false});let extent=engineering::resident_bytes(&record)?.saturating_mul(2);retained=retained.saturating_add(extent);if retained.saturating_add(source_resident)>memory{return Err(format!("E_RESOURCE: original operator inventory needs {} physical bytes",retained.saturating_add(source_resident)));}result.push(record);continue;
        }
        let mut programs=Vec::new();
        if let Some(p)=row.get("selectedPointers"){
            for path in p.as_array().ok_or("E_SCOPE: original operator source pointers")?{
                let p=path.as_str().ok_or("E_TYPE: original operator pointer")?;
                paths(doc.pointer(p).ok_or("E_SCOPE: original operator pointer missing")?,p,&mut programs,&physical,c)?;
            }
        }else{paths(&doc,"",&mut programs,&physical,c)?;}
        let mut seen=BTreeSet::new();let mut pending_program_bytes=0u64;for(pointer,program,projection)in &programs{pending_program_bytes=pending_program_bytes.saturating_add(projected_extent(pointer,program,projection)?);}
        for(pointer,program,projection) in programs{pending_program_bytes=pending_program_bytes.saturating_sub(projected_extent(&pointer,&program,&projection)?);
            if compiler_revision&&projection["requiresExactPriorAndCurrentHostWorkerReceiptAuthentication"]!=true{continue;}
            if projection["requiresExactPriorAndCurrentHostWorkerReceiptAuthentication"]==true&&
                (row["sourceKind"]!="reviewed-actual-compiler-revision-experience"||row["originalSourceOperatorOnly"]!=true||row["actualPairedCompilerRevisionEvidenceRevalidated"]!=true||upstream_pins.is_empty()){
                return Err("E_SCOPE: exact authenticated original paired compiler revision operator source required".into());
            }
            let program_sha=sha(&program.to_string());
            let typed_identity=sha(&json!([program_sha,projection["inputTypes"]]).to_string());
            if !seen.insert(typed_identity.clone()){continue;}
            let key=if projection.is_null(){sha(&json!([id,scope,source_sha,pointer,program_sha]).to_string())}else{sha(&json!([id,scope,source_sha,pointer,program_sha,typed_identity]).to_string())};
            let extra=projection["additionalOriginalSourceContentPins"].as_array().into_iter().flatten().map(|p|p.as_str().filter(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("E_INTEGRITY: original revision operator content witness")).collect::<Result<BTreeSet<_>,_>>()?;
            if !extra.is_disjoint(&eval_hashes){return Err("E_SCOPE: original revision operator shares independent assessment source bytes".into());}
            let mut witness=json!({"sourceId":id,"sourceKind":row["sourceKind"],"sourceScopeDigest":scope,"sourceSha256":source_sha,"programPointer":pointer,"programSha256":program_sha,"exactSourceDerivedOperatorProjection":projection});
            witness["originalIndependentWitnessSha256s"]=row["originalIndependentWitnessSha256s"].clone();witness["additionalOriginalSourceContentPins"]=json!(extra);
            let record=json!({"sourceRoot":format!("source-operator:{key}"),"sourceLineage":[id],
              "program":program,"inputTypes":if projection["inputTypes"].is_object(){projection["inputTypes"].clone()}else{json!({})},"sourceProgramWitness":witness,"sourceContentLineage":std::iter::once(source_sha).chain(row["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str)).chain(extra.iter().copied()).collect::<BTreeSet<_>>(),
              "originalCodeIsNotIndependentOutcomeEvidence":true,"externalEffectsAuthorized":false});
            let extent=engineering::resident_bytes(&record)?.saturating_mul(2);retained=retained.saturating_add(extent);let needed=retained.saturating_add(source_resident).saturating_add(pending_program_bytes);if needed>memory{return Err(format!("E_RESOURCE: original operator inventory needs {needed} physical bytes"));}result.push(record);
        }
    }
    Ok(result)
}
