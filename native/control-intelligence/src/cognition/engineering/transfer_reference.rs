//! Independent-reference differential evidence for native learning/repair.
//! All inputs and expected values are computed from exact separately supplied
//! typed source programs. A reference is an observed comparator, never proof
//! that its behavior is correct. The target baseline stratifies partitions
//! before candidate generation, so each can expose change and preservation.
use super::{analysis,digest,nonempty,repository,repository_probes,source_projection,resident_bytes};
use crate::cognition::continuation;
use serde_json::{json,Map,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn project(snapshot:&Value,entry:&Value,linked:&Value)->Result<Value,String>{
 let projection=match entry["language"].as_str(){Some("java")=>source_projection::java(&linked["originalEntryBinding"]),Some("rust")=>super::rust_repository::validate_inputs(snapshot,entry,std::iter::empty::<&Value>()).and_then(|p|source_projection::rust(&p)),_=>Ok(linked["originalEntryBinding"]["inputProjection"].clone())}?;
 source_projection::validate(&projection)?;Ok(projection)
}
fn correspondence(target:&Value,reference:&Value,explicit:&Value)->Result<(BTreeMap<String,String>,String),String>{
 let a=target["shape"]["fields"].as_object().ok_or("E_TYPE: target original typed record interface")?;let b=reference["shape"]["fields"].as_object().ok_or("E_TYPE: reference original typed record interface")?;
 if target["shape"]["kind"]!="record"||reference["shape"]["kind"]!="record"||a.len()!=b.len(){return Err("E_SCOPE: original typed input interfaces require a checked complete correspondence".into());}
 let mut map=BTreeMap::<String,String>::new();let mut used=BTreeSet::<String>::new();
 if !explicit.is_null(){let e=explicit.as_object().ok_or("E_TYPE: declared target-to-reference parameter map")?;if e.len()!=a.len(){return Err("E_SCOPE: incomplete declared parameter map".into());}
  for (k,v) in e{let name=v.as_str().ok_or("E_TYPE: declared reference parameter")?;if a.get(k).is_none()||a.get(k)!=b.get(name)||!used.insert(name.into()){return Err("E_SCOPE: declared correspondence is not an exact one-to-one typed binding".into());}map.insert(k.clone(),name.into());}
  return Ok((map,"declared one-to-one exact source type correspondence".into()));}
 // First consume identical formal names with identical actual types. For a
 // differently named parameter use a unique unmatched exact source shape.
 // Multiple possible alignments are explicitly ambiguous, not guessed by
 // parameter order or requested outcome.
 for (k,v) in a{if b.get(k)==Some(v){map.insert(k.clone(),k.clone());used.insert(k.clone());}}
 for (k,v) in a{if map.contains_key(k){continue;}let possible=b.iter().filter(|(name,shape)|!used.contains(*name)&&*shape==v).map(|(name,_)|name.clone()).collect::<Vec<_>>();
  let [name]=possible.as_slice()else{return Err("E_EVIDENCE: ambiguous original reference parameter role; explicit correspondence required".into());};map.insert(k.clone(),name.clone());used.insert(name.clone());}
 Ok((map,"exact source names with unique remaining declared shapes".into()))
}
fn remap(input:&Value,map:&BTreeMap<String,String>)->Result<Value,String>{let fields=input.as_object().ok_or("E_TYPE: exact typed differential input")?;let mut result=Map::new();for (from,to) in map{result.insert(to.clone(),fields.get(from).ok_or("E_EVIDENCE: missing original typed field")?.clone());}Ok(Value::Object(result))}
fn run(program:&Value,input:&Value,steps:&mut u64,primitive:&mut u64,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native differential experiment".into());}if *steps==0||*primitive==0{return Err("E_RESOURCE: native differential experiment grant exhausted".into());}
 let result=continuation::run(program,input,&json!({"steps":*steps,"primitiveWork":*primitive,"memoryBytes":memory}),cancel)?;let receipt=&result["receipt"];
 *steps=steps.checked_sub(receipt["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: differential native execution receipt")?.max(1)).ok_or("E_RESOURCE: differential evaluation exceeded steps")?;
 *primitive=primitive.checked_sub(receipt["nativeWorkThisGrant"].as_u64().ok_or("E_EVIDENCE: differential primitive execution receipt")?).ok_or("E_RESOURCE: differential evaluation exceeded primitive work")?;
 match result["state"].as_str(){Some("completed")=>Ok(Some(json!({"output":result["result"],"receipt":receipt}))),Some("suspended")=>Err("E_RESOURCE: differential source evaluation needs a larger renewable grant".into()),_=>Ok(None)}
}
pub(super) fn strata(rows:Vec<Value>,out_a:&mut Vec<Value>,out_b:&mut Vec<Value>)->Result<Vec<Value>,String>{
 // Group observed original/reference output pairs, not just a single
 // mismatch bit. Distinct defect classes must not all land in one
 // partition merely because their input hashes happen to sort together.
 // Wherever at least two distinct inputs exhibit an outcome pair, reserve
 // evidence for BOTH selection and held-out verification before candidate.
 let mut groups=BTreeMap::<String,Vec<Value>>::new();for row in rows{let pin=digest("control.engineering.reference-outcome-stratum",&json!({"baseline":row["baselineOutput"],"reference":row["expected"]}))?;groups.entry(pin).or_default().push(row);}
 let mut report=vec![];for (pin,group) in groups{let a_start=out_a.len();let b_start=out_b.len();let first_a=a_start<=b_start;let original=group[0]["baselineOutput"].clone();let expected=group[0]["expected"].clone();
  for (i,row) in group.into_iter().enumerate(){if (i%2==0)==first_a{out_a.push(row);}else{out_b.push(row);}}
  report.push(json!({"stratumDigest":pin,"baselineOutput":original,"referenceOutput":expected,"selectionCount":out_a.len()-a_start,"evaluationCount":out_b.len()-b_start}));}
 Ok(report)
}
/// Source-disjoint expected values are executed from an original independent
/// reference, not hand-authored test expectations or candidate predictions.
/// Cases are explicitly native-generated, not claimed independent human tests.
pub(super) fn derive(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);if resident_bytes(q)?.saturating_mul(2)>memory{return Err("E_RESOURCE: differential source input exceeds memory grant".into());}
 let target_snapshot=&q["targetSnapshot"];let reference_snapshot=&q["referenceSnapshot"];let target_entry=&q["targetEntry"];let reference_entry=&q["referenceEntry"];
 let target_root=nonempty(q,"targetSourceRoot")?;let reference_root=nonempty(q,"referenceSourceRoot")?;
 if target_root==reference_root||nonempty(target_snapshot,"repositoryId")?==nonempty(reference_snapshot,"repositoryId")?{return Err("E_PROVENANCE: separately supplied original comparator repository required".into());}
 let target=repository::import(&json!({"snapshot":target_snapshot,"entry":target_entry,"grant":{"memoryBytes":memory/2}}),cancel)?;let reference=repository::import(&json!({"snapshot":reference_snapshot,"entry":reference_entry,"grant":{"memoryBytes":memory/2}}),cancel)?;
 if target["state"]!="linked"||reference["state"]!="linked"||target["programDigest"]==reference["programDigest"]||target["snapshotDigest"]==reference["snapshotDigest"]{return Err("E_PROVENANCE: exact source-disjoint comparator linkage required".into());}
 analysis::pure_closed(&target["program"])?;analysis::pure_closed(&reference["program"])?;
 let tp=project(target_snapshot,target_entry,&target)?;let rp=project(reference_snapshot,reference_entry,&reference)?;let(map,basis)=correspondence(&tp,&rp,&q["parameterMap"])?;
 let reverse=map.iter().map(|(a,b)|(b.clone(),a.clone())).collect::<BTreeMap<_,_>>();
 let mut inputs=BTreeMap::<String,Value>::new();let mut admit=|input:Value|->Result<(),String>{if source_projection::matches(&tp,&input)?&&source_projection::matches(&rp,&remap(&input,&map)?)?{inputs.insert(digest("control.engineering.reference-input",&input)?,input);}Ok(())};
 // Each original's own scalar boundaries and typed source domain contribute;
 // the reference is not probed only on a candidate-specific convenient fixture.
 for input in repository_probes::typed_input_samples(&tp,&target["program"],memory/4,cancel)?{admit(input)?;}
 for input in repository_probes::typed_input_samples(&rp,&reference["program"],memory/4,cancel)?{admit(remap(&input,&reverse)?)?;}
 // When the complete finite typed domain is small, enumerate it rather than
 // missing higher-order boolean interactions in pairwise boundary samples.
 let max=q["grant"]["maxProbes"].as_u64().unwrap_or(128);if !(4..=1024).contains(&max){return Err("E_RESOURCE: differential probe grant outside supported extent".into());}
 if let Some(fields)=tp["shape"]["fields"].as_object().filter(|f|f.len()<usize::BITS as usize&&f.values().all(|v|v["kind"]=="boolean")){
  let n=1usize<<fields.len();if n as u64<=max{let names=fields.keys().cloned().collect::<Vec<_>>();for bits in 0..n{admit(Value::Object(names.iter().enumerate().map(|(i,k)|(k.clone(),json!(bits&(1<<i)!=0))).collect()))?;}}
 }
 let total=inputs.len();if resident_bytes(&json!(inputs))?.saturating_mul(2)>memory/2{return Err("E_RESOURCE: differential generated input extent".into());}
 let mut steps=q["grant"]["steps"].as_u64().unwrap_or(100000);let mut primitive=q["grant"]["primitiveWork"].as_u64().unwrap_or(10000000);let start=(steps,primitive);
 let(mut mismatches,mut agreements,mut failed)=(vec![],vec![],vec![]);
 for (pin,input) in inputs.into_iter().take(max as usize){let ri=remap(&input,&map)?;let a=run(&target["program"],&input,&mut steps,&mut primitive,memory/4,cancel)?;let b=run(&reference["program"],&ri,&mut steps,&mut primitive,memory/4,cancel)?;
  let(Some(original),Some(comparator))=(a,b)else{failed.push(json!({"inputDigest":pin,"state":"source-comparison-blocked"}));continue;};
  let source=format!("reference-observation:{}",digest("control.engineering.reference-evidence",&json!({"referenceSourceRoot":reference_root,"referenceSnapshot":reference["snapshotDigest"],"targetSourceRoot":target_root,"targetSnapshot":target["snapshotDigest"],"inputDigest":pin}))?);
  let row=json!({"sourceRoot":source,"input":input,"referenceInput":ri,"expected":comparator["output"],"baselineOutput":original["output"],"baselineMatched":original["output"]==comparator["output"],"referenceReceipt":comparator["receipt"],"baselineReceipt":original["receipt"],"inputDigest":pin});
  if row["baselineMatched"]==true{agreements.push(row);}else{mismatches.push(row);}
 }
 let receipt=json!({"nativeSteps":start.0-steps,"nativePrimitiveWork":start.1-primitive,"generatedUniqueInputs":total,"actuallyCompared":agreements.len()+mismatches.len(),"blockedInputs":failed,"notEvaluatedDueToProbeGrant":total.saturating_sub(max as usize)});
 let identity=json!({"targetSourceRoot":target_root,"referenceSourceRoot":reference_root,"targetSnapshotDigest":target["snapshotDigest"],"referenceSnapshotDigest":reference["snapshotDigest"],"targetProgramDigest":target["programDigest"],"referenceProgramDigest":reference["programDigest"],"parameterMap":map,"correspondenceBasis":basis,"inputProjection":tp});
 if mismatches.len()<2||agreements.len()<2{return Ok(json!({"state":"independent-reference-evidence-insufficient","identity":identity,"actualDisagreements":mismatches,"actualAgreements":agreements,"receipt":receipt,"candidateConstructed":false,"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));}
 // No candidate has been constructed or run. Stratification uses only the
 // original target and independent reference, then immutable partition pins.
 let (mut selection,mut evaluation)=(vec![],vec![]);let mut outcome_strata=strata(mismatches,&mut selection,&mut evaluation)?;outcome_strata.extend(strata(agreements,&mut selection,&mut evaluation)?);
 let case=|rows:&[Value]|rows.iter().map(|r|json!({"sourceRoot":r["sourceRoot"],"input":r["input"],"expected":r["expected"]})).collect::<Vec<_>>();
 let sel=case(&selection);let eval=case(&evaluation);
 Ok(json!({"schema":"asterion.control.independent-reference-evidence/1","state":"native-generated-source-disjoint-reference-evidence","identity":identity,"selectionCases":sel,"evaluationCases":eval,"partitionDigest":digest("control.engineering.reference-partitions",&json!({"selection":sel,"evaluation":eval}))?,"observedOutcomeStrata":outcome_strata,"actualSelectionEvidence":selection,"actualHeldoutEvidence":evaluation,"receipt":receipt,"candidateConstructed":false,"nativeGeneratedInputs":true,"expectedFromActualOriginalReferenceExecution":true,"independentlyAuthoredCases":false,"referenceCorrectnessEstablished":false,"sourceIdentityAuthenticated":false,"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
