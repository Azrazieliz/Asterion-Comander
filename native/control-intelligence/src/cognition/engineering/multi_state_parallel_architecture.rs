//! Derive explicit parallel source operation frontiers from exact generated
//! state access and actual separately executed source transition commutation.
//! Neither source role similarity nor successful independent calls alone
//! permits reordering or merging state.
use super::*;
fn disjoint(a:&Operation,z:&Operation)->bool{
 !a.writes.keys().any(|k|z.reads.values().any(|v|v==k)||z.writes.contains_key(k))&&
 !z.writes.keys().any(|k|a.reads.values().any(|v|v==k)||a.writes.contains_key(k))
}
fn merge(state:&Value,a:&Operation,after_a:&Value,z:&Operation,after_z:&Value)->Value{let mut result=state.clone();for(k,_)in &a.writes{result[k]=after_a[k].clone();}for(k,_)in &z.writes{result[k]=after_z[k].clone();}result}
pub(super) fn derive(q:&Value,objective:&str,ops:&[Operation],p:&Value,histories:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 let terms=words(objective);if !terms.iter().any(|w|matches!(w.as_str(),"concurrent"|"concurrently"|"parallel"|"parallelism"|"simultaneous"|"simultaneously")){return Ok(None);}
 let receipt=b.receipt();let steps=q["grant"]["steps"].as_u64().unwrap_or(100000).saturating_sub(receipt["nativeSteps"].as_u64().unwrap_or(0))/2;let primitive=q["grant"]["primitiveWork"].as_u64().unwrap_or(10000000).saturating_sub(receipt["nativePrimitiveWork"].as_u64().unwrap_or(0))/2;
 let mut request=q.clone();request["grant"]["steps"]=json!(steps);request["grant"]["primitiveWork"]=json!(primitive);if steps<128||primitive<2048{return Ok(Some(json!({"actualOriginalParallelSourceOperationPairs":[],"actualParallelSourceDiscoveryUnresolved":"remaining source replay grant","actualExternalEffectsAuthorized":false})));}
 let mut child=Budget::new(&request)?;
 let result=(||->Result<Value,String>{let mut pairs=vec![];let mut pending=vec![];let mut contradictory=vec![];let mut seen=BTreeSet::new();
  for(i,a)in ops.iter().enumerate(){for z in &ops[i+1..]{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source parallel state derivation".into());}if !disjoint(a,z)||a.writes.is_empty()&&z.writes.is_empty(){continue;}
   let mut observations=vec![];let mut blocked=false;for history in histories.as_array().into_iter().flatten(){let rows=history["actualComposedSourceStateTrajectory"].as_array().map(Vec::as_slice).unwrap_or(&[]);let Some(ar)=rows.iter().find(|r|r["actualCommand"]==a.command&&r["input"]["event"].is_object())else{continue;};let Some(zr)=rows.iter().find(|r|r["actualCommand"]==z.command&&r["input"]["event"].is_object())else{continue;};let state=&history["actualOriginalTypedInitialStateProbe"];let aa=&ar["input"]["event"]["arguments"];let za=&zr["input"]["event"]["arguments"];let key=digest("control.actual-source-parallel-case",&json!([a.command,z.command,state,aa,za]))?;if !seen.insert(key.clone()){continue;}
    let probe=(||->Result<Option<Value>,String>{
     let Some((_,a1,ra,arec))=oracle(a,state,aa,&mut child,c)?else{return Ok(None);};let Some((_,z1,rz,zrec))=oracle(z,state,za,&mut child,c)?else{return Ok(None);};
     let Some((_,az,rz_after,azrec))=oracle(z,&a1,za,&mut child,c)?else{return Ok(None);};let Some((_,za_state,ra_after,zarec))=oracle(a,&z1,aa,&mut child,c)?else{return Ok(None);};let merged=merge(state,a,&a1,z,&z1);
     let ma=child.run(p,&json!({"state":state,"event":{"operation":a.command,"arguments":aa}}),c)?;let mz=child.run(p,&json!({"state":state,"event":{"operation":z.command,"arguments":za}}),c)?;
     let checked=az==merged&&za_state==merged&&ra==ra_after&&rz==rz_after&&ma["output"]==json!({"state":a1,"result":ra})&&mz["output"]==json!({"state":z1,"result":rz});
     Ok(Some(json!({"actualOriginalSourceObservationDigest":key,"actualOriginalSourceReplayReceipts":[arec,zrec,azrec,zarec],"actualGeneratedReducerReceipts":[ma["receipt"],mz["receipt"]],"actualBothOrderedSourceReplaysAndMergedSnapshotMatched":checked})))
    })();match probe{Ok(Some(v))=>{if v["actualBothOrderedSourceReplaysAndMergedSnapshotMatched"]!=true{contradictory.push(json!({"operations":[a.command,z.command],"actualCommutationContradicted":v}));blocked=true;break;}observations.push(v);},Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{pending.push(json!({"operations":[a.command,z.command],"actualSourceReplayFrontierPending":true}));blocked=true;break;},Err(e)=>return Err(e)}
   }
   if !blocked&&observations.len()>=2{pairs.push(json!({"operations":[a.command,z.command],"actualExactDisjointStateReadWriteProof":{"firstReads":a.reads,"firstWrites":a.writes,"secondReads":z.reads,"secondWrites":z.writes},"actualOriginalSourceCommutationReplays":observations,"actualSourceParallelExecutionEligible":true,"actualOriginalOwnerConcurrencySemanticsIndependentlyEstablished":false}));}else if !blocked{pending.push(json!({"operations":[a.command,z.command],"actualOriginalSourceCommutationObservationExtent":observations.len(),"actualMoreOriginalSourceBehaviorRequired":true}));}
  }}
  Ok(json!({"schema":"asterion.control.source-derived-parallel-state-scheduling/1","originalObjectiveSha256":hash(objective),"actualGeneratedReducerDigest":digest("control.target-source-program",p)?,"actualOriginalParallelSourceOperationPairs":pairs,"actualUnresolvedParallelSourcePairs":pending,"actualContradictedParallelSourcePairs":contradictory,"actualParallelAdmission":"explicit caller-granted worker width, conflict-free contiguous queued prefix only; snapshot version and queue prefix atomically rechecked before ordered commit","actualOriginalExternalEffectsAuthorized":false,"actualParallelHostExecutionEstablished":false}))
 })();let used=child.receipt();b.spend(used["nativeSteps"].as_u64().unwrap_or(0),used["nativePrimitiveWork"].as_u64().unwrap_or(0))?;match result{Ok(mut report)=>{report["actualSourceCommutationDiscoveryReceipt"]=used;Ok(Some(report))},Err(e)=>Err(e)}
}
