//! Independent exact source materialization for native structural Rust
//! candidates spanning multiple original owned declarations. Convert the
//! frozen helper's actual lexical formal captures to original named entry
//! projections, independently re-link each owner, reconstruct its new typed
//! body through original call routes, then combine non-overlapping original
//! source spans. The caller must independently verify the entire edited
//! repository closure and execute prospective evidence before publication.
use super::{analysis,digest,nonempty,repository,resident_bytes,rust_source};
use serde_json::{json,Value};
use std::{collections::BTreeMap,sync::atomic::{AtomicBool,Ordering}};
fn prefix(path:&str,root:&str)->bool{path==root||path.strip_prefix(root).is_some_and(|p|p.starts_with('/'))}
fn root_form(program:&Value,owner:&str)->Result<Value,String>{
 let function=program["functions"].get(owner).ok_or("E_SCOPE: original structural Rust callable missing")?;let parameters=function["parameters"].as_array().ok_or("E_SCOPE: structural Rust callable formal parameters")?;let root=format!("/functions/{}/body",analysis::escape(owner));let parameter_root=format!("/functions/{}/parameters/",analysis::escape(owner));let mut body=function["body"].clone();
 let (nodes,_)=analysis::inspect_nodes(program,None)?;for node in nodes.iter().filter(|n|prefix(&n.path,&root)){
  if node.operation=="input"{return Err("E_SCOPE: structural Rust reached callable depends on implicit ambient input".into());}if node.operation!="var"{continue;}
  let original=program.pointer(&node.path).ok_or("E_INVARIANT: structural Rust lexical source variable path")?;let name=nonempty(original,"name")?;let definition=node.lexical_definitions.get(&name).ok_or("E_SCOPE: structural Rust variable lacks exact lexical definition")?;
  if let Some(index)=definition.strip_prefix(&parameter_root).and_then(|v|v.parse::<usize>().ok()){
   if parameters.get(index).and_then(Value::as_str)!=Some(name.as_str())||name.contains('/')||name.contains('~'){return Err("E_EVIDENCE: structural Rust formal capture identity changed".into());}
   let path=node.path.strip_prefix(&root).ok_or("E_INVARIANT: structural Rust formal source path")?;*body.pointer_mut(path).ok_or("E_INVARIANT: structural Rust formal capture location")?=json!({"op":"input","path":format!("/{name}")});
  }else if !prefix(definition,&root){return Err("E_SCOPE: structural Rust callable lexical reference outside formal or local declaration".into());}
 }
 Ok(body)
}
fn owner_link(snapshot:&Value,symbol:&Value,local:bool,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
 let path=nonempty(symbol,"path")?;let entry=nonempty(symbol,"symbol")?;let e=json!({"language":"rust","path":path,"symbol":entry});
 if local{return repository::import(&json!({"snapshot":snapshot,"entry":e,"grant":{"memoryBytes":memory}}),cancel);}
 let linked=super::rust_linker::import(snapshot,&path,&entry,memory,cancel)?;
 if linked["binding"]["module"]!=symbol["module"]||linked["binding"]["sourceSha256"]!=symbol["sourceSha256"]{return Err("E_INTEGRITY: independently linked structural Rust owner source identity changed".into());}
 Ok(json!({"state":"linked","entry":e,"originalEntryBinding":linked["binding"],"program":linked["program"],"programDigest":linked["binding"]["programDigest"],"resolvedSymbols":linked["resolvedSymbols"],"dependencyRoutes":linked["dependencyRoutes"],"singleModuleProfile":false}))
}
fn sha(v:&str)->String{asterion_store::persistence::hash(v.as_bytes())}
pub(super) fn materialize(snapshot:&Value,original:&Value,program:&Value,memory:u64,cancel:&AtomicBool)->Result<Option<(Value,Value)>,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native structural Rust multi-source reification".into());}
 if original["entry"]["language"]!="rust"{return Ok(None);}let old=original["program"]["functions"].as_object().ok_or("E_SCOPE: original Rust callable closure")?;let new=program["functions"].as_object().ok_or("E_SCOPE: candidate Rust callable closure")?;
 if old.len()!=new.len()||old.keys().ne(new.keys()){return Ok(None);}let changed=old.iter().filter(|(k,v)|new.get(*k)!=Some(*v)).map(|(k,_)|k.as_str()).collect::<Vec<_>>();if changed.is_empty(){return Ok(None);}if changed.len()>64{return Err("E_RESOURCE: native structural Rust changed declaration extent".into());}
 let symbols=original["resolvedSymbols"].as_array().ok_or("E_EVIDENCE: structural Rust original source declaration closure")?;let local=original["singleModuleProfile"]==true;let mut patches=BTreeMap::<String,Vec<Value>>::new();let mut ownership=vec![];
 // A frozen candidate may replace the root body and reached helper bodies in
 // one coordinated revision. Reconstruct each from exactly original source.
 if original["program"]["body"]!=program["body"]{let mut target=original["program"].clone();target["body"]=program["body"].clone();let patch=rust_source::structural_root_patch(snapshot,original,&target,cancel)?;patches.entry(nonempty(&patch,"sourcePath")?).or_default().push(patch);}
 for id in changed{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native structural Rust changed owner iteration".into());}
  if old[id]["parameters"]!=new[id]["parameters"]{return Ok(None);}let symbol=symbols.iter().find(|r|r["qualifiedSymbol"]==id).ok_or("E_SCOPE: structural Rust reached original owner source absent")?;
  let owner=owner_link(snapshot,symbol,local,memory/2,cancel)?;if owner["state"]!="linked"||owner["program"]["functions"].get(id).is_some(){return Err("E_UNSUPPORTED: structural Rust recursive/self-reached owner".into());}
  let before=root_form(&original["program"],id)?;let after=root_form(program,id)?;if owner["program"]["body"]!=before||owner["originalEntryBinding"]["parameters"]!=old[id]["parameters"]{return Err("E_EVIDENCE: original independently linked Rust owner does not reproduce exact reached declaration body".into());}
  // Every referenced original callable must preserve its actual pre-edit
  // identity; other changed dependencies are reconstructed independently.
  for (name,definition) in owner["program"]["functions"].as_object().ok_or("E_SCOPE: structural Rust owner linked closure")?{if original["program"]["functions"].get(name)!=Some(definition){return Err("E_EVIDENCE: independently linked original Rust owner dependency meaning changed".into());}}
  let mut target=owner["program"].clone();target["body"]=after;analysis::pure_closed(&target)?;let patch=rust_source::structural_root_patch(snapshot,&owner,&target,cancel)?;ownership.push(json!({"originalQualifiedSymbol":id,"exactOriginalSourceOwner":symbol,"actualOwnerSourceRelinkedBeforeDigest":owner["programDigest"],"candidateOwnerSemanticDigest":digest("control.engineering.source",&target)?,"captureAvoidingNamedInputProjection":true,"originalFormalSignaturePreserved":true}));patches.entry(nonempty(&patch,"sourcePath")?).or_default().push(patch);
 }
 let mut revised=snapshot.clone();let mut edits=vec![];for (path,mut units) in patches{let file=revised["files"].as_array_mut().ok_or("E_SCOPE: native structural Rust source units")?.iter_mut().find(|f|f["path"]==path).ok_or("E_SCOPE: structural Rust original source file missing")?;let original_source=file["source"].as_str().ok_or("E_SCOPE: structural Rust original source bytes")?;let pin=sha(original_source);let mut text=original_source.to_owned();units.sort_by_key(|r|std::cmp::Reverse(r["patch"]["startByte"].as_u64().unwrap_or(u64::MAX)));let mut last=text.len();let mut witnessed=vec![];
  for p in units{let patch=&p["patch"];let start=patch["startByte"].as_u64().ok_or("E_SOURCE: structural Rust original byte start")? as usize;let end=patch["endByte"].as_u64().ok_or("E_SOURCE: structural Rust original byte end")? as usize;let before=patch["before"].as_str().ok_or("E_SCOPE: structural Rust original body bytes")?;let after=patch["after"].as_str().ok_or("E_SCOPE: structural Rust candidate body bytes")?;
   if p["beforeSha256"]!=pin||start>end||end>last||original_source.get(start..end)!=Some(before)||text.get(start..end)!=Some(before){return Err("E_INTEGRITY: overlapping or changed structural Rust original source spans".into());}text.replace_range(start..end,after);last=start;witnessed.push(json!({"entry":p["entry"],"patch":patch,"nativeStructuralRootReconstruction":true}));
  }
  if text==original_source{return Err("E_EVIDENCE: structural Rust source set is unchanged".into());}let after=sha(&text);file["source"]=json!(text);if file.get("sha256").is_some(){file["sha256"]=json!(after);}edits.push(json!({"path":path,"beforeSha256":pin,"afterSha256":after,"replacementSource":text,"exactOriginalBodyPatches":witnessed}));
 }
 if resident_bytes(&json!(edits))?.saturating_mul(4)>memory{return Err("E_RESOURCE: native structural Rust proposed source set workspace".into());}
 revised["revision"]=json!(format!("isolated-rust-structural:{}",digest("control.engineering.structural-rust-source-set",&json!({"original":snapshot["revision"],"edits":edits}))?));
 let proposal=json!({"schema":"asterion.control.interprocedural-source-set/1","state":"source-proposed","language":"rust","sourceEdits":edits,"nativeAuthoredSource":true,"interproceduralExactHelperEdit":true,"nativeStructuralMultiDeclarationReconstruction":true,"originalOwnedSignatureClosurePreserved":true,"actualChangedOriginalOwners":ownership,"originalRootBodyAlsoConstructed":original["program"]["body"]!=program["body"],"entireOriginalRustRepositoryClosureRelinked":false,"written":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});Ok(Some((revised,proposal)))
}
