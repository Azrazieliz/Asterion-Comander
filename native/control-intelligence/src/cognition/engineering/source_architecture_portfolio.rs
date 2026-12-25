//! Reconstruct candidate source and its evidence from measured native work.
//! All construction and rollback here use owned in-memory snapshot bytes;
//! nothing can write a repository, sign a successor or activate a runtime.
use super::{digest,nonempty,source_pin};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn rust_path(s:&str)->bool{s.ends_with(".rs")&&!s.starts_with('/')&&!s.contains('\\')&&s.split('/').all(|c|!matches!(c,""|"."|".."))}
fn inventory(snapshot:&Value)->Result<BTreeMap<String,Value>,String>{
    let mut files=BTreeMap::new();for row in snapshot["files"].as_array().ok_or("E_SCOPE: architecture exact original source inventory")?{
        let p=nonempty(row,"path")?;let s=row["source"].as_str().ok_or("E_SCOPE: architecture exact source bytes")?;
        if row.get("sha256").is_some()&&row["sha256"]!=hash(s)||files.insert(p,row.clone()).is_some(){return Err("E_INTEGRITY: duplicate or changed architecture source unit".into());}
    }Ok(files)
}
fn snapshot(base:&Value,files:BTreeMap<String,Value>)->Result<Value,String>{
    let mut next=base.clone();next["files"]=json!(files.values().collect::<Vec<_>>());let manifest=files.iter().map(|(p,r)|Ok((p,hash(r["source"].as_str().ok_or("E_SCOPE: architecture revision source bytes")?)))).collect::<Result<BTreeMap<_,_>,String>>()?;
    next["revision"]=json!(digest("control.engineering.in-memory-architecture-source-succession",&json!({"repository":base["repositoryId"],"sources":manifest,"rustBuildContext":base["rustBuildContext"]}))?);Ok(next)
}
fn edits(c:&Value)->Result<Vec<Value>,String>{if let Some(v)=c["sourceEdits"].as_array(){if v.is_empty(){return Err("E_SCOPE: no actual native architecture source edits".into());}return Ok(v.clone());}
    if c["sourcePath"].is_string(){return Ok(vec![json!({"path":c["sourcePath"],"replacementSource":c["replacementSource"],"beforeSha256":c["beforeSha256"],"afterSha256":c["afterSha256"]})]);}
    Err("E_SCOPE: qualified native architecture candidate lacks replayable source edits".into())
}
pub(super) fn reconstruct(base:&Value,construction:&Value)->Result<(Value,Value),String>{
    let c=&construction["candidate"];if c["publicationAuthorized"]!=false||c["written"]!=false||construction["activationAuthorized"]!=false{return Err("E_SCOPE: only exact unactivated native source proposals may enter architecture planning".into());}
    let mut files=inventory(base)?;let mut touched=BTreeSet::new();let mut delta=0i64;let mut changed=vec![];
    for e in edits(c)?{let p=nonempty(&e,"path")?;if !rust_path(&p)||!touched.insert(p.clone()){return Err("E_SCOPE: architecture proposal duplicated or escaped a Rust source unit".into());}
        let row=files.get_mut(&p).ok_or("E_SCOPE: source architecture proposal modified a nonexistent original unit")?;let old=row["source"].as_str().ok_or("E_SCOPE: architecture preimage source")?;let new=e["replacementSource"].as_str().ok_or("E_SCOPE: architecture proposed source body")?;
        let pre=hash(old);let post=hash(new);if e["beforeSha256"]!=pre||e["afterSha256"]!=post||old==new{return Err("E_INTEGRITY: source architecture reversible pre/postimage pins did not match".into());}
        delta=delta.saturating_add(old.len()as i64-new.len()as i64);changed.push(json!({"path":p,"beforeSha256":pre,"afterSha256":post}));row["source"]=json!(new);row["sha256"]=json!(post);
    }
    if let Some(new)=c["newSourceUnit"].as_object(){let p=new.get("path").and_then(Value::as_str).ok_or("E_SCOPE: proposed new architecture unit path")?;let s=new.get("source").and_then(Value::as_str).ok_or("E_SCOPE: proposed new architecture unit bytes")?;
        let post=hash(s);if !rust_path(p)||!touched.insert(p.to_owned())||files.contains_key(p)||new.get("sha256")!=Some(&json!(post)){return Err("E_INTEGRITY: native proposed new architecture unit is not fresh and pinned".into());}
        delta=delta.saturating_sub(s.len()as i64);files.insert(p.to_owned(),json!({"path":p,"source":s,"sha256":post}));changed.push(json!({"path":p,"beforeSha256":null,"afterSha256":post}));
    }
    let next=snapshot(base,files)?;let content_id=next["revision"].clone();Ok((next,json!({"actualReconstructedChangedUnits":changed,"actualWholeSnapshotSourceByteReduction":delta,"actualDistinctChangedSourceUnits":touched.len(),"qualifiedCandidateSourceContentIdentity":content_id})))
}
pub(super) fn measured(construction:&Value,proof:&Value,patch:&Value,entry:&Value,steps:u64,work:u64)->Value{
    let mut owners=BTreeSet::new();let mut demanded=false;let mut reached=0usize;
    for row in proof["actualPublicSurfaceQualifications"].as_array().into_iter().flatten().filter(|v|v["passed"]==true&&v["newSharedHelperActuallyReached"]==true)
        .chain(construction["actualIndependentOriginalRootQualifications"].as_array().into_iter().flatten()){
        let e=&row["entry"];owners.insert((e["path"].as_str().unwrap_or("").to_owned(),e["symbol"].as_str().unwrap_or("").to_owned()));
        if !entry.is_null()&&e["path"]==entry["path"]&&e["symbol"]==entry["symbol"]{demanded=true;}reached+=1;
    }
    let nodes=construction["actualStructuralNodeReduction"].as_i64();json!({"originalRequestedEntryIndependentlyQualified":demanded,"actualDistinctReachedOriginalInterfaces":owners.len(),"actualReachedSourceQualifications":reached,"actuallyEstablishedSourcePrimitiveReductionPpm":construction["actualNativePrimitiveReductionPpm"],"actuallyEstablishedSourceStepReductionPpm":construction["actualNativeStepReductionPpm"],"actualWholeSnapshotSourceByteReduction":patch["actualWholeSnapshotSourceByteReduction"],"actualEvaluatedOriginalNodeReduction":nodes,"qualifiedCandidateSourceContentIdentity":patch["qualifiedCandidateSourceContentIdentity"],"chargedNativeSteps":steps,"chargedNativePrimitiveWork":work})
}
pub(super) fn better(a:&Value,b:&Value)->bool{
    fn key(x:&Value)->(bool,u64,u64,i64,i64,std::cmp::Reverse<u64>,std::cmp::Reverse<u64>){(x["originalRequestedEntryIndependentlyQualified"]==true,x["actualDistinctReachedOriginalInterfaces"].as_u64().unwrap_or(0),x["actuallyEstablishedSourcePrimitiveReductionPpm"].as_u64().unwrap_or(0).max(x["actuallyEstablishedSourceStepReductionPpm"].as_u64().unwrap_or(0)),x["actualWholeSnapshotSourceByteReduction"].as_i64().unwrap_or(i64::MIN),x["actualEvaluatedOriginalNodeReduction"].as_i64().unwrap_or(0),std::cmp::Reverse(x["chargedNativePrimitiveWork"].as_u64().unwrap_or(u64::MAX)),std::cmp::Reverse(x["chargedNativeSteps"].as_u64().unwrap_or(u64::MAX)))}key(a)>key(b)
}
/// Produce reversible net source bytes and verify a reconstruction in each
/// direction from independently pinned input and output states. File metadata
/// of unrelated units is untouched; claim is exact source content, not config
/// publication or possession of the user's worktree.
pub(super) fn transaction(original:&Value,last:&Value)->Result<Value,String>{
    if original["repositoryId"]!=last["repositoryId"]||original["rustBuildContext"]!=last["rustBuildContext"]{return Err("E_INTEGRITY: architecture succession changed owning repository or Rust context".into());}
    let before=inventory(original)?;let after=inventory(last)?;let names=before.keys().chain(after.keys()).collect::<BTreeSet<_>>();let mut patches=vec![];
    for p in names{let old=before.get(p).and_then(|r|r["source"].as_str());let new=after.get(p).and_then(|r|r["source"].as_str());if old==new{continue;}if !rust_path(p)||new.is_none(){return Err("E_SCOPE: architecture succession cannot remove an original unit".into());}
        patches.push(json!({"path":p,"beforeSource":old,"beforeSha256":old.map(hash),"afterSource":new,"afterSha256":new.map(hash)}));}
    let raw=|m:&BTreeMap<String,Value>|->BTreeMap<String,String>{m.iter().map(|(p,r)|(p.clone(),r["source"].as_str().unwrap().to_owned())).collect()};
    let forward=raw(&before);let end=raw(&after);let mut f=forward.clone();let mut rev=end.clone();
    for p in &patches{let name=nonempty(p,"path")?;let old=p["beforeSource"].as_str();let new=p["afterSource"].as_str().ok_or("E_SCOPE: architecture net proposed source bytes")?;
        if f.get(&name).map(String::as_str)!=old||rev.get(&name).map(String::as_str)!=Some(new){return Err("E_INTEGRITY: architecture net patch cannot be replayed".into());}
        f.insert(name.clone(),new.to_owned());if let Some(o)=old{rev.insert(name,o.to_owned());}else{rev.remove(&name);}
    }if f!=end||rev!=forward{return Err("E_INTEGRITY: net architecture succession failed exact bidirectional source reconstruction".into());}
    Ok(json!({"originalOwnerReviewedSourceIdentity":source_pin(original)?,"selectedInMemorySourceIdentity":source_pin(last)?,"sourceEdits":patches,"forwardSourceInventoryReconstructedExactly":true,"reverseSourceInventoryReconstructedExactly":true,"ownerReviewedSourceBytesChanged":false,"sourcePublicationAuthorized":false,"productionActivationAuthorized":false}))
}
pub(super) fn origin_members(snapshot:&Value)->Result<BTreeSet<(String,String)>,String>{let mut out=BTreeSet::new();
    for (p,row) in inventory(snapshot)?{if !rust_path(&p){continue;}
        // Unparseable or unsupported original declarations remain in inventory
        // but cannot be credited as a verified original owner.
        if let Ok(unit)=syn::parse_file(row["source"].as_str().unwrap()){for item in unit.items{if let syn::Item::Fn(f)=item{out.insert((p.clone(),f.sig.ident.to_string()));}}}
    }Ok(out)
}
pub(super) fn changed_owners(c:&Value)->Result<BTreeSet<(String,String)>,String>{
    let mut keys=BTreeSet::new();
    for v in c["inventedSharedDeclaration"]["actualSelectedOriginalSites"].as_array().into_iter().flatten().map(|r|&r["sourceOwner"])
        .chain(c["actualIndependentOriginalRootQualifications"].as_array().into_iter().flatten().map(|r|&r["entry"])){
        keys.insert((nonempty(v,"path")?,nonempty(v,"symbol")?));
    }Ok(keys)
}
