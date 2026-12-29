//! Lower a backward-derived original typed dependency architecture into
//! actual cooperating source-language workers, using the existing canonical
//! component ABI. Physical original declarations are the boundaries. The
//! search does not need example answers or a domain-specific module recipe.
use super::*;
use super::super::repository_system_invention::{self,OriginalArchitectureBoundary};

pub(super) fn requested(q:&Value,objective:&str)->bool{
 matches!(q["targetLanguage"].as_str(),Some("polyglot"|"polyglot-local"))||repository_system_invention::source_role_polyglot_requested(objective)
}
/// Exact role phrase followed by an explicit language relation. Keep
/// competing assignments rather than letting an arbitrary first word in a
/// source symbol force its worker language. The joint compiler subsequently
/// resolves still-unassigned roles over the actual admitted backend domains.
fn explicit_role_language(objective:&str,symbol:&str)->Result<Option<String>,String>{
 let prose=objective.split('{').next().unwrap_or(objective);
 let mut assignments=BTreeSet::new();
 for (_,end) in role_hits(prose,symbol){
  let rest=prose[end..].trim_start();
  let Some(relation_end)=rest.find(|c:char|!c.is_alphabetic())else{continue;};
  if !matches!(rest[..relation_end].to_ascii_lowercase().as_str(),"in"|"using"|"with"){continue;}
  let language=rest[relation_end..].trim_start();let end=language.find(|c:char|!(c.is_ascii_alphanumeric()||c=='+')).unwrap_or(language.len());
  if let Some(target)=super::super::source_backends::canonical(&language[..end]){assignments.insert(target.to_owned());}
 }
 if assignments.len()>1{return Err(format!("E_SCOPE: competing exact original component language assignments for {symbol}: {}",json!(assignments)));}
 Ok(assignments.into_iter().next())
}

pub(super) fn emit(q:&Value,objective:&str,p:&Plan,ports:&[&Port],layers:&[Vec<usize>],b:&mut Budget,c:&AtomicBool)->Result<(Vec<Value>,Value,String),String>{
 let (native,input,output,roles)=linked_architecture_program(p,ports,layers,b,c)?;
 let role_rows=roles.as_array().ok_or("E_INTEGRITY: original linked source architecture role inventory")?;
 let mut specs=BTreeMap::<usize,OriginalArchitectureBoundary>::new();
 for role in role_rows{
  let i=role["actualOriginalSourceRoleIndex"].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_INTEGRITY: original source role index")?;
  let port=ports.get(i).ok_or("E_INTEGRITY: original source role disappeared")?;
  let name=nonempty(role,"actualLinkedNativeRoot")?;let symbol=nonempty(&port.declaration.entry,"symbol")?;
  if !p.nodes.contains_key(&i)||role["actualOriginalSourceProgramDigest"]!=port.program_digest{return Err("E_INTEGRITY: linked original source boundary identity changed".into());}
  let spec=OriginalArchitectureBoundary{name,role:symbol.clone(),input:port.signature["inputProjection"]["shape"].clone(),output:port.signature["returnProjection"]["shape"].clone(),samples:Vec::new(),source_language:port.declaration.language.clone(),explicit_target_language:explicit_role_language(objective,&symbol)?};
  if specs.insert(i,spec).is_some(){return Err("E_INTEGRITY: duplicate original source role boundary".into());}
 }
 // Public boundary probes are selected from the exact declared input shape
 // alone, not from externally authored held outputs or invented desired
 // answers. Replay the individual original source units under the actual
 // candidate wiring; only arguments actually delivered across those edges
 // can become source component observations.
 let (development,reserved,finite)=super::super::whole_project_goal::declared_architecture_input_cases(&input);
 let mut observed=Vec::new();let mut rejected=Vec::new();
 for probe in &development{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original polyglot source-boundary development observation".into());}
  let separate=match actual_source_result(p,ports,layers,probe,b,c){Ok(v)=>v,Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>{rejected.push(json!({"input":probe,"originalSourceExecutionUnresolved":e}));continue;},Err(e)=>return Err(e)};
  let combined=b.run(&native,probe,c)?;
  if combined["output"]!=separate["output"]{return Err("E_INTEGRITY: original polyglot source dependency composition changed separate source behavior".into());}
  for (i,spec) in &mut specs{
   let key=i.to_string();let argument=separate["actualSeparateSourceNodeInputs"].get(&key).ok_or("E_INTEGRITY: actual original source role input witness missing")?;
   let result=separate["actualSeparateSourceNodeOutputs"].get(&key).ok_or("E_INTEGRITY: actual original source role output witness missing")?;
   if !source_projection::matches_value_shape(&spec.input,argument)?||!source_projection::matches_value_shape(&spec.output,result)?{return Err("E_INTEGRITY: reached source role declared type changed".into());}
   if let Some((_,prior))=spec.samples.iter().find(|(old,_)|old==argument){if prior!=result{return Err("E_INTEGRITY: conflicting exact pure original source observations".into());}}else{spec.samples.push((argument.clone(),result.clone()));}
  }
  observed.push(json!({"originalDeclaredPublicInput":probe,"actualSeparateOriginalSourceRoleReplay":separate,"actualLinkedNativeResult":combined["output"],"actualLinkedNativeReceipt":combined["receipt"]}));
 }
 if observed.is_empty()||specs.values().any(|s|s.samples.is_empty()){return Err(format!("E_EVIDENCE: original source architecture has no complete reachable typed boundary witnesses: {}",json!(rejected)));}
 let spec_report=specs.iter().map(|(i,s)|json!({"sourceRoleIndex":i,"actualLinkedNativeRoot":s.name,"actualOriginalRole":s.role,"actualOriginalDeclaredInput":s.input,"actualOriginalDeclaredOutput":s.output,"actualOriginalSourceLanguage":s.source_language,"actualExactExplicitTargetLanguage":s.explicit_target_language,"distinctReachedTypedArgumentCount":s.samples.len()})).collect::<Vec<_>>();
 b.memory(&json!({"actualDevelopmentSourceRoleReplay":observed,"actualBoundaryInventory":spec_report}))?;
 let (mut files,target,guarded)=repository_system_invention::compile_reviewed_source_role_graph(&native,specs.into_values().collect(),&input,&output,objective,b,c)?;
 let manifest=&target["sourceComponentManifest"];
 // A structured selected target from the original caller cannot disappear
 // merely because another backend compiled first. The target may be owned
 // by either the public coordinator or an actual original worker.
 if let Some(selected)=q["targetLanguage"].as_str().and_then(super::super::source_backends::canonical){
  if manifest["actualCoordinatorLanguage"]!=selected&&!manifest["actualSelectedWorkerLanguages"].as_array().is_some_and(|v|v.iter().any(|l|l==selected)){return Err(format!("E_SCOPE: original selected target {selected} was not materialized by any admitted source component"));}
 }
 let pin=digest("control.target-source-program",&guarded)?;
 let mut guarded_rows=Vec::new();for row in &observed{
  let comparison=b.run(&guarded,&row["originalDeclaredPublicInput"],c)?;
  if comparison["output"]!=row["actualLinkedNativeResult"]{return Err("E_INTEGRITY: canonical cross-runtime typed guards changed original architecture result".into());}
  guarded_rows.push(json!({"input":row["originalDeclaredPublicInput"],"actualGuardedOriginalResult":comparison["output"],"actualGuardedNativeReceipt":comparison["receipt"]}));
 }
 let mut genuine_original_bindings=Vec::new();let worker_ports=manifest["ports"].as_object().ok_or("E_INTEGRITY: generated original polyglot source port manifest")?;
 for role in role_rows{
  let name=nonempty(role,"actualLinkedNativeRoot")?;
  let matches=worker_ports.iter().filter(|(_,r)|r["originalNativeComponent"]==name).collect::<Vec<_>>();
  if let [(port,entry)]=matches.as_slice(){genuine_original_bindings.push(json!({"actualOriginalSourceRole":role,"actualGeneratedWorkerPort":port,"actualGeneratedWorkerPackage":entry["package"],"actualGeneratedWorkerTarget":entry["actualTargetLanguage"],"actualExactGeneratedWorkerSourceManifest":entry["actualGeneratedWorkerSourceManifest"]}));}
  else{return Err("E_INTEGRITY: original physical source boundary not uniquely materialized".into());}
 }
 let identity=digest("control.original-source.backward-architecture",&json!({"objective":objective,"plan":plan_value(p),"actualLinkedOriginalProgramDigest":digest("control.target-source-program",&native)?,"actualGuardedProgramDigest":pin,"actualOriginalSourceBindings":genuine_original_bindings,"actualTargetArchitecture":target,"actualGeneratedFileManifest":files.iter().map(|v|json!({"path":v["path"],"sha256":v["sha256"]})).collect::<Vec<_>>() }))?;
 let source_trace=json!({"schema":"asterion.control.source-derived-polyglot-architecture/1","identity":identity,"actualOriginalObjectiveSha256":hash(objective),"actualOriginalTypedDependencyArchitecture":plan_value(p),"actualOriginalSourceWorkerBindings":genuine_original_bindings,"actualComponentManifestDigest":files.iter().find(|v|v["path"]=="component_graph.json").and_then(|v|v["sha256"].as_str()).ok_or("E_INTEGRITY: original generated component graph absent")?,"actualExternalEffectsAuthorized":false,"actualHostExecutionEstablished":false});
 if files.iter().any(|v|v["path"]=="original_source_architecture.json"){return Err("E_INTEGRITY: generated original architecture provenance path collision".into());}
 add_file(&mut files,"original_source_architecture.json",source_trace.to_string());
 let entry=match manifest["actualCoordinatorLanguage"].as_str(){Some("python")=>json!({"language":"python","path":"engine.py","module":"engine","symbol":"solve"}),Some("javascript")=>json!({"language":"javascript","path":"engine.mjs","module":"engine","symbol":"solve"}),_=>return Err("E_INTEGRITY: generated original architecture coordinator language".into())};
 let metadata=json!({"actualOriginalSourceRoleBindings":genuine_original_bindings,"actualLinkedTypedArchitectureProgram":guarded,"actualUnguardedLinkedOriginalArchitectureProgram":native,"actualDerivedPublicInputInterface":input,"actualDerivedPublicOutputInterface":output,"actualOrdinaryTargetEntry":entry,"actualSourceComponentBoundaryInventory":spec_report,"actualTargetLanguageArchitecture":target,"actualDeclaredInputDevelopmentPartition":{"development":development,"reservedInputsNotUsedInConstruction":reserved,"entireDeclaredFiniteDomainEnumerated":finite},"actualOriginalSourceRoleDevelopmentObservations":observed,"actualGuardedWholeArchitectureDevelopmentReplays":guarded_rows,"actualUnresolvedDeclaredDevelopmentInputs":rejected,"actualTargetSourceCompositionEmitted":true,"actualGeneratedSourceRuntimeObserved":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false});
 b.memory(&metadata)?;Ok((files,metadata,identity))
}
