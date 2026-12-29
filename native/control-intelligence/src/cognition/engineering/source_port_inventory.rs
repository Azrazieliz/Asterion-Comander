//! Shared value/architecture boundary for independently acquired source in
//! different languages. Original exact declarations and actual source
//! importers establish input/output projections; unknown types stay unknown.
//! No external compiler, source execution authority or language-specific
//! application operation vocabulary is acquired by this shared representation.
use super::{analysis,digest,nonempty,resident_bytes,repository,repository_autodiscovery,rust_linker,source_project_surface,source_projection,transfer_learning::Budget};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone)]pub(super) struct Declaration{pub name:String,pub language:String,pub entry:Value,pub indexed:Value}
#[derive(Clone)]pub(super) struct Port{pub declaration:Declaration,pub signature:Value,pub program:Value,pub actual_source_binding:Value,pub program_digest:String}
fn canonical_name(e:&Value)->Result<String,String>{let lang=nonempty(e,"language")?;let path=nonempty(e,"path")?;let symbol=nonempty(e,"symbol")?;let pin=digest("control.source-port.declaration-identity",&json!({"language":lang,"path":path,"symbol":symbol,"type":e["type"],"module":e["module"],"parameterTypes":e["parameterTypes"]}))?;Ok(format!("{lang}:{path}::{symbol}:{}",&pin[..12]))}
pub(super) fn declarations(snapshot:&Value,grant:&Value,b:&mut Budget,c:&AtomicBool)->Result<Vec<Declaration>,String>{
 let m=grant["memoryBytes"].as_u64().unwrap_or(128<<20);let files=snapshot["files"].as_array().ok_or("E_SCOPE: original exact repository source extent")?;let rust_roots=files.iter().filter(|v|v["path"].as_str().is_some_and(|p|p=="lib.rs"||p.ends_with("/lib.rs"))).count();
 let foreign=files.iter().any(|r|r["path"].as_str().is_some_and(|p|[".go",".java",".kt",".kts",".py",".ts",".tsx",".js",".jsx",".c",".h",".cc",".cpp",".hpp"].iter().any(|ext|p.ends_with(*ext))));
 let mut out=vec![];let mut names=BTreeSet::new();let mut resident=0u64;let mut entries=BTreeSet::new();
 // Preserve exact existing Rust library exported-name identity. In a mixed
 // repository also discover ordinary typed owned non-Rust callable roles.
 let mut exact_rust_surface=false;
 if rust_roots==1{b.spend(1,(files.len()as u64).max(1))?;match source_project_surface::ports(snapshot,m/4,c){Ok(ports)=>{exact_rust_surface=true;for(n,e)in ports{entries.insert((e["path"].to_string(),e["symbol"].to_string()));names.insert(n.clone());resident=resident.saturating_add(resident_bytes(&e)?.saturating_mul(2)).saturating_add(n.len()as u64+std::mem::size_of::<Declaration>()as u64);if resident>m{return Err("E_RESOURCE: shared source declaration inventory memory".into());}b.spend(1,1)?;out.push(Declaration{name:n,language:"rust".into(),entry:e,indexed:Value::Null});}},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{/* complex original crate: local exact typed declaration discovery below is not a public surface claim */}}}
 if foreign||!exact_rust_surface{
  let available=b.remaining_primitive();let work=grant["maxSourceIndexWork"].as_u64().unwrap_or(available).min(available);if work==0{return Err("E_RESOURCE: shared source declaration inventory work".into());}
  // Index exactly this reviewed original repository. Charge actual completed
  // source work, not the entire upper bound indiscriminately for each source.
  let index=repository::index(&json!({"snapshot":snapshot,"grant":{"memoryBytes":m,"work":work}}),c)?;
  let spent=index["progress"]["workThisGrant"].as_u64().ok_or("E_EVIDENCE: original index work receipt missing")?;b.spend(1,spent)?;
  if index["state"]!="indexed"{return Err(format!("E_RESOURCE: shared source declaration inventory incomplete: {}",index["blocker"]));}
  repository::validate_completed_index(snapshot,&index,c)?;
  for unit in index["units"].as_array().ok_or("E_SCOPE: exact source index units")?{if c.load(Ordering::Acquire){return Err("E_CANCELLED: multilingual source inventory".into());}if unit["status"]!="indexed"{continue;}let(rows,_unsupported)=repository_autodiscovery::unit_candidates(unit);for mut row in rows{let e=row["entry"].clone();let lang=nonempty(&e,"language")?;if lang=="rust"&&exact_rust_surface{continue;}row["actualIndexedLocalDeclarationPublicSurfaceNotEstablished"]=json!(true);let name=canonical_name(&e)?;if !names.insert(name.clone()){return Err("E_SCOPE: ambiguous original typed callable identity".into());}
   resident=resident.saturating_add(resident_bytes(&row)?.saturating_mul(2)).saturating_add(resident_bytes(&e)?).saturating_add((name.len()+lang.len()+std::mem::size_of::<Declaration>())as u64);if resident>m{return Err("E_RESOURCE: shared source declaration inventory memory".into());}b.spend(1,1)?;out.push(Declaration{name,language:lang,entry:e,indexed:row});}}
 }
 Ok(out)
}
pub(super) fn declared(d:&Declaration)->Option<Value>{let s=&d.indexed["declaredValueSignature"];if s["inputProjection"].is_object()&&s["returnProjection"]["shape"].is_object(){Some(json!({"inputProjection":s["inputProjection"],"returnProjection":s["returnProjection"],"originalDeclarationAuthority":"exact retained source index declaration","sourceLanguage":d.language}))}else{None}}
fn declared_kotlin_shape(name:&str,depth:usize)->Option<Value>{if depth>32{return None;}if name=="Nothing?"{return Some(json!({"kind":"null"}));}if let Some(inner)=name.strip_suffix('?'){return Some(json!({"kind":"union","options":[{"kind":"null"},declared_kotlin_shape(inner,depth+1)?]}));}if let Some(inner)=name.strip_prefix("List<").and_then(|v|v.strip_suffix('>')){return Some(json!({"kind":"array","items":declared_kotlin_shape(inner,depth+1)?}));}Some(match name{"String"=>json!({"kind":"string"}),"Boolean"=>json!({"kind":"boolean"}),"Int"=>json!({"kind":"integer","minimum":i32::MIN,"maximum":i32::MAX}),_=>return None})}
/// Acquire exact declared typed coordinates independently of whether the
/// implementation body currently lowers. The original source parser/module
/// resolver remains the authority; no observed result guesses a missing
/// type, and no isolated signature is admitted as executable behavior.
pub(super) fn declared_from_source(snapshot:&Value,d:&Declaration,grant:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 if let Some(v)=declared(d){return Ok(Some(v));}if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source declaration type acquisition".into());}let memory=grant["memoryBytes"].as_u64().unwrap_or(128<<20);let path=nonempty(&d.entry,"path")?;let symbol=nonempty(&d.entry,"symbol")?;let row=snapshot["files"].as_array().into_iter().flatten().find(|r|r["path"]==path).ok_or("E_SCOPE: original typed declaration source file")?;let source=row["source"].as_str().ok_or("E_SCOPE: exact original typed declaration source bytes")?;let pin=asterion_store::persistence::hash(source.as_bytes());if row.get("sha256").is_some_and(|v|v!=&json!(pin))||d.indexed["originalSourceSha256"].is_string()&&d.indexed["originalSourceSha256"]!=pin{return Err("E_INTEGRITY: original declaration source changed".into());}b.spend(1,(source.len()as u64).max(1))?;
 let (signature,binding,authority)=match d.language.as_str(){
  "typescript"=>{let response=match control_source_compiler::typescript::signature_only(&crate::reasoning::source::c_values::NativeSourceHost,&json!({"snapshot":snapshot,"entry":d.entry,"grant":{"memoryBytes":memory}}),c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")||e.starts_with("E_REVISION")=>return Err(e),_=>return Ok(None)};if response["state"]!="original-typed-declaration-observed"||response["sourceSha256"]!=pin{return Ok(None);}let signature=response["originalDeclaredValueSignature"].clone();(signature,response,"exact original TypeScript import-linked type-only declaration")},
  "c"|"cpp"=>{let response=match control_source_compiler::c_values::signature_only(&crate::reasoning::source::c_values::NativeSourceHost,&json!({"snapshot":snapshot,"entry":d.entry,"grant":{"memoryBytes":memory}}),c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")||e.starts_with("E_REVISION")=>return Err(e),_=>return Ok(None)};if response["state"]!="original-typed-declaration-observed"||response["sourceSha256"]!=pin{return Ok(None);}let signature=response["originalDeclaredValueSignature"].clone();(signature,response,"exact original C/C++ header-linked and ABI-resolved type-only declaration")},
  "rust"=>{if (source.len()as u64).saturating_mul(64)>memory/2{return Err("E_RESOURCE: original Rust type-only declaration admission".into());}let parsed=match syn::parse_file(source){Ok(v)=>v,Err(_)=>return Ok(None)};let profiles=super::rust_source::declaration_profiles(&parsed,c)?;let Some(signature)=profiles.get(&symbol).cloned()else{return Ok(None);};(signature,json!({"sourcePath":path,"sourceSha256":pin,"entry":d.entry,"actualOriginalBodyBehaviorEstablished":false}),"exact original Rust type declaration independent of body lowering")},
  "java"=>{let declared=&d.indexed["declaredValueSignature"];let input=match source_projection::java(declared){Ok(v)=>v,Err(_)=>return Ok(None)};let shape=match declared["returnType"].as_str(){Some("String")=>json!({"kind":"string"}),Some("boolean")=>json!({"kind":"boolean"}),Some("int")=>json!({"kind":"integer","minimum":i32::MIN,"maximum":i32::MAX}),_=>return Ok(None)};(json!({"inputProjection":input,"returnProjection":{"shape":shape}}),declared.clone(),"exact original Java parser-attested named parameter and primitive return declaration")},
  "kotlin"=>{let response=match crate::reasoning::source::kotlin::signature_only(&json!({"snapshot":snapshot,"entry":d.entry,"grant":{"memoryBytes":memory}}),c){Ok(v)=>Some(v),Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")||e.starts_with("E_REVISION")=>return Err(e),_=>None};if let Some(response)=response{if response["state"]!="original-typed-declaration-observed"||response["sourceSha256"]!=pin{return Ok(None);}let signature=response["originalDeclaredValueSignature"].clone();(signature,response,"exact original Kotlin import-linked primitive and record type-only declaration")}else{let declaration=&d.indexed["declaredValueSignature"];if declaration["topLevel"]!=true{return Ok(None);}let Some(params)=declaration["parameters"].as_array()else{return Ok(None);};let mut fields=serde_json::Map::new();for p in params{let Some(name)=p["name"].as_str()else{return Ok(None);};let Some(shape)=p.get("valueShape").cloned().or_else(||p["type"].as_str().and_then(|n|declared_kotlin_shape(n,0)))else{return Ok(None);};if fields.insert(name.into(),shape).is_some(){return Ok(None);}}let Some(output)=declaration.get("returnShape").cloned().or_else(||declaration["returnType"].as_str().and_then(|n|declared_kotlin_shape(n,0)))else{return Ok(None);};let input=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"kotlin","shape":{"kind":"record","fields":fields,"additional":false}});(json!({"inputProjection":input,"returnProjection":{"shape":output}}),declaration.clone(),"exact original Kotlin parser-attested primitive, nullable, list and catalog-resolved record type declaration")}},
  _=>return Ok(None),
 };if source_projection::validate(&signature["inputProjection"]).is_err()||!signature["returnProjection"]["shape"].is_object()||source_projection::matches_value_shape(&signature["returnProjection"]["shape"],&Value::Null).is_err(){return Ok(None);}Ok(Some(json!({"inputProjection":signature["inputProjection"],"returnProjection":signature["returnProjection"],"originalDeclarationAuthority":authority,"sourceLanguage":d.language,"actualOriginalSourceTypeOnlyBinding":binding,"actualOriginalBodyBehaviorEstablished":false})))
}
fn neutral_signature(d:&Declaration,binding:&Value)->Result<Value,String>{
 let native=&binding["originalDeclaredValueSignature"];let indexed=&d.indexed["declaredValueSignature"];
 let (input,output,authority)=match d.language.as_str(){
  "go"|"rust"|"typescript"|"c"|"cpp"=>(native["inputProjection"].clone(),native["returnProjection"].clone(),"exact original source declaration plus native original linker"),
  "java"=>(source_projection::java(binding)?,binding["returnProjection"].clone(),"exact original Java callable declaration and resolved static source"),
  "kotlin"=>(binding["inputProjection"].clone(),binding["returnProjection"].clone(),"exact original Kotlin resolved value and record declaration"),
  "python"=>{
   // Only the original owned declaration annotation, not a result type
   // guessed from the observed output or a donor field name, supplies the
   // cross-language contract.
   let p=if native["inputProjection"].is_object(){native}else{indexed};
   (p["inputProjection"].clone(),p["returnProjection"].clone(),"exact original Python annotation; runtime enforcement not asserted")
  },_=>return Err("E_UNSUPPORTED: language has no exact typed native source projection".into())
 };
 source_projection::validate(&input)?;if input["shape"]["kind"]!="record"||!output["shape"].is_object(){return Err("E_TYPE: exact original named scalar/record/array source signature required".into());}
 // Shape validation is separate from semantic admission; a malformed output
 // type cannot become a guessed domain simply because no examples exist.
 source_projection::matches_value_shape(&output["shape"],&Value::Null)?;
 Ok(json!({"schema":"asterion.control.shared-source-value-signature/1","sourceLanguage":d.language,"inputProjection":input,"returnProjection":output,"originalDeclarationAuthority":authority}))
}
pub(super) fn link(snapshot:&Value,d:&Declaration,grant:&Value,b:&mut Budget,c:&AtomicBool)->Result<Port,String>{let m=grant["memoryBytes"].as_u64().unwrap_or(128<<20);b.spend(1,1)?;
 let linked=if d.language=="rust"{rust_linker::import(snapshot,&nonempty(&d.entry,"path")?,&nonempty(&d.entry,"symbol")?,m/4,c)?}else{repository::import(&json!({"snapshot":snapshot,"entry":d.entry,"grant":{"memoryBytes":m/4}}),c)?};
 if linked["state"]!="linked"{let state=linked["state"].as_str().unwrap_or("unresolved");let blocker=linked.get("blocker").or_else(||linked.get("reason")).cloned().unwrap_or(Value::Null);let reported=blocker.to_string();if matches!(state,"suspended"|"resource-exhausted")||reported.contains("E_RESOURCE"){return Err(format!("E_RESOURCE: original source closure needs renewed representation or work: {state}: {blocker}"));}return Err(format!("E_SCOPE: original source closure did not link: {state}: {blocker}"));}let binding=if d.language=="rust"{&linked["binding"]}else{&linked["originalEntryBinding"]};
 let sig=neutral_signature(d,binding)?;let p=linked["program"].clone();analysis::pure_closed(&p)?;
 // These linked mechanisms share the checked native reference semantics;
 // differing top-level numeric policies cannot silently be rebased.
 if p["numericPolicy"]!="strict-reference-v1"{return Err("E_TYPE: original source numeric policy requires an explicit compatible neutral lowering".into());}
 let pin=digest("control.target-source-program",&p)?;
 Ok(Port{declaration:d.clone(),signature:sig,program:p,actual_source_binding:json!({"originalEntryBinding":binding,"actualSourceClosure":linked["sourceClosure"],"actualResolvedSymbols":linked["resolvedSymbols"],"actualDependencyRoutes":linked["dependencyRoutes"],"snapshotDigest":linked["snapshotDigest"],"closureDigest":linked["closureDigest"],"sourceLanguage":d.language}),program_digest:pin})
}
pub(super) fn manifest(snapshot:&Value)->Result<BTreeMap<String,String>,String>{let mut out=BTreeMap::new();for row in snapshot["files"].as_array().ok_or("E_SCOPE: original source files")?{let path=nonempty(row,"path")?;let sha=asterion_store::persistence::hash(row["source"].as_str().ok_or("E_SCOPE: exact source bytes")?.as_bytes());if row.get("sha256").is_some()&&row["sha256"]!=sha||out.insert(path,sha).is_some(){return Err("E_INTEGRITY: original multilingual source manifest changed".into());}}Ok(out)}

/// Reuse exact original multilingual source declarations and lowering as
/// operator construction evidence for the common native goal learner. A
/// linked callable supplies mechanism, not independent outcome labels.
pub fn acquisition_operators(snapshot:&Value,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 let mut b=Budget::new(&json!({"grant":grant}))?;b.memory(snapshot)?;let manifest=manifest(snapshot)?;let mut result=Vec::new();let mut retained=0u64;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 fn types(shape:&Value,path:&str,out:&mut BTreeMap<String,String>){if let Some(kind)=shape["kind"].as_str(){let kind=match kind{"record"=>"object",k=>k};if matches!(kind,"object"|"array"|"integer"|"number"|"boolean"|"string"){if !path.is_empty(){out.insert(path.into(),kind.into());}}}if let Some(fields)=shape["fields"].as_object(){for(k,v)in fields{if v["optional"]!=true&&v["nullable"]!=true{types(v,&format!("{path}/{}",k.replace('~',"~0").replace('/',"~1")),out);}}}}
 for d in declarations(snapshot,grant,&mut b,c)?{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source acquisition".into());}
  match link(snapshot,&d,grant,&mut b,c){
   Ok(port)=>{let mut map=BTreeMap::new();types(&port.signature["inputProjection"]["shape"],"",&mut map);
    let row=json!({"entry":port.declaration.entry,"declaredTypedInterface":port.signature,"program":port.program,"inputTypes":map,"actualLinkedSourceProgramDigest":port.program_digest,"actualSourceBinding":port.actual_source_binding,"originalSourceFilePins":manifest,"sourceClosureExecutionNotYetAssessed":true});retained=retained.saturating_add(resident_bytes(&row)?.saturating_mul(2));if retained>memory{return Err("E_RESOURCE: exact retained original callable operator memory".into());}result.push(row);},
   Err(e) if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(_)=>{} // unsupported source is not an executable operator
  }
 }Ok(result)
}
