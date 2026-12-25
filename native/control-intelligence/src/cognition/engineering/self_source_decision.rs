//! Independently discover an original pure typed source function and derive a
//! new algorithm from its actual complete-domain behavior, without cloning
//! its source or requiring another function with the same implementation.
use super::{discover_min,file,import,sha,Site};
use super::super::{analysis,digest,nonempty,resident_bytes,source_symbolic_partition as symbolic,transfer_learning::Budget};
use serde_json::{json,Value};use std::sync::atomic::{AtomicBool,Ordering};
#[path="source_decision_synthesis.rs"]mod synthesis;
#[path="source_role_laws.rs"]pub(in super::super) mod role_laws;
#[path="source_output_recipes.rs"]mod recipes;
#[path="source_callable_contract.rs"]mod calls;
#[path="self_source_transducer.rs"]pub(in super::super) mod transducer;
fn source_types(original:&Value,names:&[String])->Result<Vec<Value>,String>{let binding=&original["binding"];
 if binding["parameters"]!=json!(names)||binding["originalDeclaredValueSignature"]["schema"]!="asterion.control.rust-declared-value-signature/1"{return Err("E_EVIDENCE: original root lacks its declared source value signature".into());}
 names.iter().map(|n|Ok(json!(match binding["originalDeclaredValueSignature"]["parameters"][n].as_str(){Some("Bool")=>"bool",Some("I64")=>"i64",Some("U64")=>"u64",Some("I32")=>"i32",Some("U32")=>"u32",Some("Usize")=>"usize",Some("Str")=>"&str",_=>return Err("E_UNSUPPORTED: complete source learning supports declared immutable scalar parameters only".into())}))).collect()
}
fn changed(snapshot:&Value,site:&Site,body:&str)->Result<(Value,Value),String>{
 if body.len()>131072{return Err("E_RESOURCE: native source decision proposal body extent".into());}let parsed=syn::parse_str::<syn::Block>(body).map_err(|_|"E_SOURCE: source decision replacement must be exactly one Rust block")?;if parsed.stmts.iter().any(|x|matches!(x,syn::Stmt::Item(_))){return Err("E_SCOPE: source decision proposal cannot add declarations outside the learned expression".into());}
 let source=file(snapshot,&site.path)?;let old=source.get(site.start..site.end).ok_or("E_SOURCE: decision learner original callable span changed")?;
 if old==body{return Err("E_EVIDENCE: independently inferred decision program is identical to original source".into());}
 let mut replacement=source.to_owned();replacement.replace_range(site.start..site.end,body);
 let pre=sha(source);let post=sha(&replacement);let mut next=snapshot.clone();let files=next["files"].as_array_mut().ok_or("E_SCOPE: original decision source inventory")?;let row=files.iter_mut().find(|r|r["path"]==site.path).ok_or("E_SCOPE: original decision source unit disappeared")?;
 row["source"]=json!(replacement);row["sha256"]=json!(post);let mut restore=replacement.clone();let end=site.start.checked_add(body.len()).ok_or("E_RESOURCE: reversible decision source extent")?;
 if restore.get(site.start..end)!=Some(body){return Err("E_INTEGRITY: inferred decision body not present at exact revised source range".into());}restore.replace_range(site.start..end,old);if restore!=source{return Err("E_INTEGRITY: inferred decision source replacement cannot be rolled back exactly".into());}
 Ok((next,json!({"schema":"asterion.control.complete-behavior-inferred-source-program/1","sourcePath":site.path,"originalCallable":site.symbol,"originalBody":old,"inferredBody":body,"beforeSha256":pre,"afterSha256":post,"replacementSource":replacement,"bodyStartByte":site.start,"originalBodyEndByte":site.end,"revisedBodyEndByte":end,"exactRollbackToOriginalSourceEstablished":true,"written":false,"publicationAuthorized":false})))
}
fn work(r:&Value)->Result<(u64,u64),String>{let r=&r["receipt"];Ok((r["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: decision source native steps")?,r["nativeWorkThisGrant"].as_u64().ok_or("E_EVIDENCE: decision source native primitive work")?))}
fn reduced(b:(u64,u64),a:(u64,u64))->bool{a.0<=b.0&&a.1<=b.1&&(a.0<b.0||a.1<b.1)}
fn ratio(before:u64,after:u64)->u64{if before==0{0}else{((before.saturating_sub(after)as u128*1_000_000)/before as u128)as u64}}
pub(in super::super) fn learn(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let snapshot=&q["snapshot"];let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 if resident_bytes(q)?.saturating_mul(4)>memory{return Err("E_RESOURCE: native complete-behavior decision source workspace".into());}
 let max=q["grant"]["maxOriginalRoots"].as_u64().unwrap_or(24).min(256)as usize;let cell_limit=q["grant"]["maxSymbolicCells"].as_u64().unwrap_or(512).min(4096)as usize;
 let mut budget=Budget::new(q)?;let sites=discover_min(snapshot,memory,true,24,cancel)?.into_iter().flatten().collect::<Vec<_>>();let source_count=sites.len();
 let mut attempted=vec![];let mut best:Option<((u64,u64),Value)>=None;
 for site in sites.into_iter().take(max){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native autonomous complete source decision invention".into());}
  let trial=(||->Result<(),String>{let original=import(snapshot,&site,memory/3,cancel)?;let types=source_types(&original,&site.parameters)?;
   let static_original=symbolic::admit(&original["program"],&site.parameters,&types,cancel)?;let d=symbolic::domain(std::slice::from_ref(&static_original),cell_limit,memory,cancel)?;
   let witnesses=d["actualPositionalCellWitnesses"].as_array().ok_or("E_EVIDENCE: original complete decision cases absent")?;
   let mut inputs=Vec::with_capacity(witnesses.len());let mut labels=Vec::with_capacity(witnesses.len());let mut totals=(0u64,0u64);
   for row in witnesses{let vs=row["representatives"].as_array().filter(|v|v.len()==site.parameters.len()).ok_or("E_SCOPE: typed source decision case formals")?;
    let input=Value::Object(site.parameters.iter().cloned().zip(vs.iter().cloned()).collect());let observed=budget.run(&original["program"],&input,cancel)?;let w=work(&observed)?;totals.0+=w.0;totals.1+=w.1;
    labels.push(observed["output"].as_bool().ok_or("E_TYPE: pure original decision source returned a non-Boolean result")?);inputs.push(input);}
   let remaining=q["grant"]["primitiveWork"].as_u64().unwrap_or(10000000).saturating_sub(budget.receipt()["nativePrimitiveWork"].as_u64().unwrap_or(0));let mut search_grant=q["grant"].clone();search_grant["maxDecisionSearchWork"]=json!(remaining.min(search_grant["maxDecisionSearchWork"].as_u64().unwrap_or(1500000)));let(models,search_work)=synthesis::programs(&d,&labels,&site.parameters,&json!({"grant":search_grant}),cancel)?;budget.spend(1,search_work)?;
   let site_id=json!({"language":"rust","path":site.path,"symbol":site.symbol});let before_nodes=analysis::inspect_nodes(&original["program"],None)?.0.len();
   let source_domain_identity=digest("control.engineering.decision-original-complete-typed-domain",&d)?;let mut seen_models=vec![];
   for model in models{let body=nonempty(&model,"nativeSynthesizedRustBody")?;let(next,candidate)=changed(snapshot,&site,&body)?;let new_site=Site{end:site.start+body.len(),..site.clone()};
    let generated=import(&next,&new_site,memory/3,cancel)?;let revised_types=source_types(&generated,&site.parameters)?;
    if types!=revised_types||original["binding"]["originalDeclaredValueSignature"]!=generated["binding"]["originalDeclaredValueSignature"]{return Err("E_EVIDENCE: independent source decision synthesis changed original interface".into());}
    let s=symbolic::admit(&generated["program"],&site.parameters,&revised_types,cancel)?;let union=symbolic::domain(&[static_original.clone(),s],cell_limit,memory,cancel)?;
    if union["actualPositionalCellWitnesses"]!=d["actualPositionalCellWitnesses"]{return Err("E_EVIDENCE: new decision predicate split unqualified original cells".into());}
    let mut after=(0u64,0u64);let mut outputs=Vec::with_capacity(inputs.len());for (inp,&expected) in inputs.iter().zip(&labels){let v=budget.run(&generated["program"],inp,cancel)?;
      if v["output"]!=expected{return Err("E_EVIDENCE: independently generated source decision failed original complete-domain replay".into());}let w=work(&v)?;after.0+=w.0;after.1+=w.1;outputs.push(expected);}
    let win=reduced(totals,after);let identity=digest("control.engineering.independent-decision-source-candidate",&candidate)?;seen_models.push(json!({"candidateDigest":identity,"actualTypedCellsReplayed":inputs.len(),"actualOriginalNativeSteps":totals.0,"actualRevisedNativeSteps":after.0,"actualOriginalPrimitiveWork":totals.1,"actualRevisedPrimitiveWork":after.1,"strictlyImprovedAtLeastOneNativeMetricWithNoRegressionInOther":win}));
    if win{let score=(ratio(totals.1,after.1),ratio(totals.0,after.0));if best.as_ref().is_none_or(|(a,_)|score>*a){
      let result=json!({"sourceEntry":site_id,"originalParameters":site.parameters,"originalFormalTypes":types,"candidate":candidate,"actualBehaviorInferredDecisionProgram":model,"actualOriginalProgramDigest":original["binding"]["programDigest"],"actualInferredProgramDigest":generated["binding"]["programDigest"],"actualOriginalCompleteDomainDigest":source_domain_identity,"actualIndependentGeneratedSourceCoverageProof":union["originalSourcePartitionProofs"],"actualCompleteOriginalSourceDomain":d,"actualOriginalAndRevisedBooleanOutputs":outputs,"actualNativeStepsBefore":totals.0,"actualNativeStepsAfter":after.0,"actualNativePrimitiveWorkBefore":totals.1,"actualNativePrimitiveWorkAfter":after.1,"actualOriginalSemanticNodes":before_nodes,"actualGeneratedSemanticNodes":analysis::inspect_nodes(&generated["program"],None)?.0.len(),"actualComparedTypedCellCount":inputs.len(),"inferredFromObservedOriginalBehaviorNotTransplantedImplementation":true});budget.memory(&result)?;best=Some((score,result));}}
   }
   attempted.push(json!({"sourceEntry":site_id,"actualCompleteSourceCells":witnesses.len(),"observedSourceOutputClasses":labels.iter().copied().collect::<std::collections::BTreeSet<_>>(),"actualFrozenInferredAlternatives":seen_models}));Ok(())
  })();if let Err(e)=trial{if e.starts_with("E_CANCELLED")||e.contains("exhausted grant")||e.contains("exceeded grant"){return Err(e);}attempted.push(json!({"sourceEntry":{"language":"rust","path":site.path,"symbol":site.symbol},"unqualified":e}));}
 }
 let winner=best.map(|(_,v)|v);let state=if winner.is_some(){"native-original-source-algorithm-independently-derived-and-improved"}else{"native-no-independently-derived-source-algorithm-improvement-qualified"};
 Ok(json!({"schema":"asterion.control.independently-derived-source-algorithm/1","state":state,"qualifiedSourceAlgorithm":winner,"actualOriginalSourceCandidatesDiscovered":source_count,"actualSourceInvestigations":attempted,"sourceExamplesProvidedByCaller":false,"originalRootNamesProvidedByCaller":false,"improvementScope":"actual native primitive and step totals over equally weighted complete symbolic cells; wall-clock or general workload improvement not established","completeRepositoryRedesignNotEstablished":true,"actualRustcOrTargetQualificationNotEstablished":true,"publicationAuthorized":false,"activationAuthorized":false,"receipt":budget.receipt()}))
}
