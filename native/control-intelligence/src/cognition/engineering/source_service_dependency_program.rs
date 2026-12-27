//! Native pure readiness relation invented from the exact selected reviewed
//! service dependency graph. Each original stage is ready iff its actual
//! predecessor responses have been durably admitted. The relation has no
//! approval/execution capability; the existing journal still checks them.
use super::*;
type R<T>=Result<T,String>;
fn input(p:&str)->Value{json!({"op":"input","path":p})}
fn constant(v:Value)->Value{json!({"op":"const","value":v})}
fn eq(a:Value,z:Value)->Value{json!({"op":"compare","operator":"eq","args":[a,z]})}
pub(super) fn derive(stages:&[Value],b:&mut Budget,c:&AtomicBool)->R<Value>{
 let ids=stages.iter().map(|r|nonempty(r,"id")).collect::<R<BTreeSet<_>>>()?;if ids.len()!=stages.len(){return Err("E_INTEGRITY: duplicate source service stage identity".into());}
 let mut body=constant(json!(false));let mut graph=BTreeMap::<String,BTreeSet<String>>::new();for stage in stages.iter().rev(){let id=nonempty(stage,"id")?;let dependencies=stage["dependencies"].as_array().ok_or("E_SCOPE: original typed service source dependencies")?.iter().map(|v|v.as_str().map(str::to_owned).ok_or("E_SCOPE: original stage dependency identity".into())).collect::<R<BTreeSet<_>>>()?;
 if dependencies.contains(&id)||!dependencies.is_subset(&ids){return Err("E_INTEGRITY: invalid original service stage dependency".into());}
 let cond=if dependencies.is_empty(){constant(json!(true))}else{json!({"op":"and","items":dependencies.iter().map(|n|eq(input(&format!("/states/{}",ptr(n))),constant(json!("completed")))).collect::<Vec<_>>()})};body=json!({"op":"if","condition":eq(input("/stage"),constant(json!(id))),"then":cond,"else":body});graph.insert(id,dependencies);}
 let p=program(body,&BTreeMap::new());super::super::super::analysis::pure_closed(&p)?;let mut evidence=vec![];
 // Independent source-topology reference: enumerate each necessary
 // predecessor individually pending, and every unrelated stage pending.
 // No generated program output is used to formulate expected outcomes.
 for(stage,deps)in &graph{let all=ids.iter().map(|id|(id.clone(),"completed".to_owned())).collect::<BTreeMap<_,_>>();
 for changed in std::iter::once(None).chain(deps.iter().map(Some)).chain(ids.iter().find(|id|!deps.contains(*id)).map(Some)){let mut states=all.clone();if let Some(id)=changed{states.insert(id.clone(),"pending".into());}
 let expected=deps.iter().all(|d|states[d]=="completed");let actual=b.run(&p,&json!({"stage":stage,"states":states}),c)?;if actual["output"]!=json!(expected){return Err("E_INTEGRITY: generated source service readiness differs from original dependency relation".into());}evidence.push(json!({"actualOriginalStage":stage,"actualChangedSourceStage":changed,"actualOriginalDependencyReferenceReady":expected,"actualNativeReadiness":actual["output"],"actualNativeReceipt":actual["receipt"]}));}}
 let unknown=b.run(&p,&json!({"stage":"__unrecognized_original_stage","states":ids.iter().map(|id|(id,"completed")).collect::<BTreeMap<_,_>>()}),c)?;
 if unknown["output"]!=false{return Err("E_INTEGRITY: unknown native source service stage admitted".into());}
 let pin=digest("control.service.original-dependency-readiness",&json!({"originalDependencyGraph":graph,"program":p}))?;
 Ok(json!({"schema":"asterion.control.original-source-service-readiness/1","actualOriginalDependencies":graph,"program":p,"actualSourceDependencyProgramDigest":pin,"actualSourceTopologyIndependentReferenceReplays":evidence,"actualUnknownStageRejectionReceipt":unknown["receipt"],"actualSourceDependencyReadinessEstablished":true,"actualRequestApprovalEstablished":false,"actualNetworkExecutionAuthorized":false,"actualHostExecutionEstablished":false}))
}
