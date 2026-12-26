//! Reify an actual native source role into the same local callable ABI used by
//! executed source imports. This is a new candidate, not a prior host receipt.
use super::*;
use super::super::{Owned,analysis};
fn relation(graph:&Value,left:&Value,right:&Value)->bool{
 if left.is_null()||right.is_null()||left==right{return false;}
 graph["candidateRequirementRelations"].as_array().into_iter().flatten().any(|r|
 (r["fromRequirement"]==*left&&r["toRequirement"]==*right)||(r["fromRequirement"]==*right&&r["toRequirement"]==*left))
}
fn linkable(a:&Value,b:&Value)->bool{
 let Some(fs)=b["observedInputInterface"]["fields"].as_object()else{return false;};
 let mut outputs=vec![];projected(&a["observedOutputInterface"],"","",&mut outputs);
 fs.iter().any(|(n,t)|outputs.iter().any(|(name,_,s)|name==n&&compatible(s,t)))
}
pub(super) fn candidates(catalog:&[Owned],objective:&str,graph:&Value,prior:&[Value],b:&mut Budget,c:&AtomicBool)->Result<(Vec<Value>,Vec<Value>),String>{
 let mut selected=vec![];let mut evidence=vec![];let mut excluded=BTreeSet::new();
 let mut covered=prior.iter().map(|p|role_match(p,objective,graph)["uniqueRoleHypothesis"].clone()).filter(|v|!v.is_null()).collect::<Vec<_>>();
 let mut alternatives=BTreeMap::<String,Vec<(u64,&Owned,Value,Value)>>::new();
 for source in catalog{
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: mixed source architecture".into());}
   b.spend(1,1)?;
   let p=&source.port;
   let input=&p.signature["inputProjection"]["shape"];let output=&p.signature["returnProjection"]["shape"];
   if input["kind"]!="record"||input["fields"].as_object().is_none_or(|f|f.is_empty())||output["kind"]=="any"||analysis::pure_closed(&p.program).is_err(){continue;}
   let probe=json!({"symbol":p.declaration.entry["symbol"],"observedInputInterface":input,"observedOutputInterface":output});
   let role=role_match(&probe,objective,graph);let id=&role["uniqueRoleHypothesis"];
   if id.is_null()||covered.contains(id){continue;}
   let score=role["rankedRequirementRoles"][0]["score"].as_u64().unwrap_or(0);
   if score==0{continue;}
   alternatives.entry(id.to_string()).or_default().push((score,source,probe,role));
 }
 for options in alternatives.values_mut(){options.sort_by_key(|(score,source,_,_)|(std::cmp::Reverse(*score),source.port.program_digest.clone()));}
 for _ in 0..6{
   if selected.len()+prior.len()>=6{break;}
   let mut adjacent=vec![];
   for (id,opts) in &alternatives{
     if opts.is_empty()||excluded.contains(id){continue;}
     let (score,source,probe,role)=&opts[0];
     if covered.contains(&role["uniqueRoleHypothesis"]){continue;}
     if opts.get(1).is_some_and(|p|p.0==*score){continue;}
     if !prior.iter().chain(selected.iter()).any(|p| {
       let other=role_match(p,objective,graph);
       relation(graph,&role["uniqueRoleHypothesis"],&other["uniqueRoleHypothesis"])&&(linkable(p,probe)||linkable(probe,p))
     }){continue;}
     adjacent.push((*score,id.clone(),*source,probe.clone(),role.clone()));
   }
   adjacent.sort_by_key(|(score,id,source,_,_)|(std::cmp::Reverse(*score),id.clone(),source.port.program_digest.clone()));
   let Some((_,candidate_id,source,mut probe,role))=adjacent.into_iter().next()else{break;};
   let p=&source.port;
   let emitted=super::super::super::source_backends::emit(&json!({"program":p.program,"language":"python"}))?;
   // The backend explicitly declares whether solve accepts the exact native
   // root record or the historical /problem payload. Adapt only that ABI;
   // never substitute an inferred field or synthesize missing input.
   let body=match emitted["pythonInputAbi"].as_str(){
     Some("exact complete native input value")=>"record",
     Some("historical logical problem payload") if p.signature["inputProjection"]["shape"]["fields"].get("problem").is_some()=>"record['problem']",
     _=>{excluded.insert(candidate_id);continue;}
   };
   let mut files=emitted["generatedFiles"].as_array().cloned().ok_or("E_INTEGRITY: native generated source absent")?;
   files.push(file("mixed_native_entry.py",format!("from source_program import solve\ndef invoke_native_record(record):\n    return solve({body})\n")));
   let manifest=files.iter().map(|f|Ok((nonempty(f,"path")?,nonempty(f,"sha256")?))).collect::<Result<BTreeMap<_,_>,String>>()?;
   probe["module"]=json!("mixed_native_entry");probe["argumentMode"]=json!("record");probe["nativeExecutionSymbol"]=json!("invoke_native_record");
   probe["nativeSourceFiles"]=json!(files);probe["exactCandidateSourceManifest"]=json!(manifest);
   probe["sourceProgramDigest"]=json!(p.program_digest);probe["nativeCandidateSourceRoot"]=json!(source.root);
   probe["nativeSourceRoleEvidence"]=role.clone();probe["sourceRoleProgramClosure"]=p.actual_source_binding["actualSourceClosure"].clone();
   probe["actualNativeProgramPureClosed"]=json!(true);probe["originalObjective"]=json!("");
   covered.push(role["uniqueRoleHypothesis"].clone());
   evidence.push(json!({"sourceKind":"newly-lowered-actual-native-source-role","sourceRoot":source.root,"programDigest":p.program_digest,"sourceManifest":manifest,"roleEvidence":role,"actualPriorWorkerHostAuthenticationRevalidatedByNative":false,"actualPriorHostReceiptExists":false,"actualNativeSourceLowered":true}));
   selected.push(probe);
 }
 for opts in alternatives.values(){if let Some((score,_,_,role))=opts.first(){if !covered.contains(&role["uniqueRoleHypothesis"]){evidence.push(json!({"sourceKind":"unselected-native-role-candidate","roleEvidence":role,"reason":if opts.get(1).is_some_and(|p|p.0==*score){"competing equally supported actual native source mechanisms"}else{"no actual typed requirement adjacency to selected procedures"},"alternatives":opts.iter().map(|(_,s,_,_)|s.port.program_digest.clone()).collect::<Vec<_>>() }));}}}
 Ok((selected,evidence))
}
