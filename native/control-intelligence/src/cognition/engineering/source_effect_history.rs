//! Independent whole-background-workflow semantics. The source-owned service
//! contract and original operator program receive actual previous committed
//! state in every separately authored job step. Expected complete outcomes
//! and expected exact requests come only from the original held document.
use super::{source_effect_architecture as effect,source_projection,transfer_learning::Budget};
use serde_json::{json,Value};use std::{collections::BTreeSet,sync::atomic::AtomicBool};
pub(super) fn qualify(document:&Value,network:&Value,state:Option<&str>,input:&Value,p:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 let Some(rows)=document.get("jobHistories")else{return Ok(None);};let state=state.ok_or("E_SCOPE: original background histories require uniquely inferred durable application state")?;
 let shape=&input["fields"][state];if shape.is_null(){return Err("E_TYPE: original durable input field is absent".into());}
 let mut all=true;let mut histories=vec![];let mut distinct=BTreeSet::new();let mut independent_successes=0;let mut independent_failures=0;
 for row in rows.as_array().filter(|x|(2..=32).contains(&x.len())).ok_or("E_EVIDENCE: independently authored original background job histories")?{
 let mut current=row.get("initialState").ok_or("E_EVIDENCE: actual original initial state required")?.clone();if !source_projection::matches_value_shape(shape,&current)?{return Err("E_TYPE: independently authored initial state incompatible with original input".into());}
 let events=row["steps"].as_array().filter(|x|(2..=64).contains(&x.len())).ok_or("E_EVIDENCE: independently authored consecutive background operations required")?;
 if !distinct.insert(json!([current,events]).to_string()){return Err("E_PROVENANCE: duplicate original background job history".into());}
 let mut steps=vec![];
 for event in events{let before=current.clone();let mut request=event["requestInput"].as_object().ok_or("E_EVIDENCE: original independently authored request input")?.clone();
 if request.insert(state.into(),current.clone()).is_some(){return Err("E_SCOPE: original background step cannot override previously committed state".into());}
 let request=Value::Object(request);let built=effect::bound_request(network,&request)?;let expected_request=event.get("expectedRequest").ok_or("E_EVIDENCE: independently authored concrete approved request required")?;
 let expected_rejection=event["expectRejection"]==true;let response=&event["serviceResponse"];let path=network["responseValuePath"].as_str().ok_or("E_SCOPE: original service response path")?;
 let projected=response.pointer(path).and_then(|v|effect::project(v,&network["targetInputProjection"]));let actual=if let Some(v)=projected{let mut full=request.clone();let target=network["targetOriginalInputField"].as_str().ok_or("E_SCOPE: original target input field")?;effect::set(&mut full,target,v).ok_or("E_SCOPE: original request cannot override network-bound value")?;
 if !source_projection::matches_value_shape(input,&full)?{Err("E_TYPE: bound original complete application interface".into())}else{b.run(p,&full,c)}}else{Err("E_TYPE: original response projection rejected".into())};
 let(matched,observed)=match actual{Ok(r)=>{let expected=event.get("expectedOutput");let next=r["output"].get(state).ok_or("E_INTEGRITY: inferred committed state output absent")?;current=next.clone();independent_successes+=1;(!expected_rejection&&expected==Some(&r["output"]),json!({"output":r["output"],"rejected":false}))},Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>{independent_failures+=1;(expected_rejection&&current==before,json!({"rejected":true,"nativeFailure":e}))},Err(e)=>return Err(e)};
 let matched=matched&&built==*expected_request;all&=matched;steps.push(json!({"originalRequestInput":event["requestInput"],"completeRequestInputWithPriorState":request,"independentExpectedRequest":expected_request,"actualConstructedReadRequest":built,"originalServiceResponse":response,"independentExpectedOutput":event["expectedOutput"],"independentExpectedRejection":expected_rejection,"actualObserved":observed,"beforeState":before,"afterState":current,"matched":matched}));}
 histories.push(json!({"initialState":row["initialState"],"steps":steps,"finalState":current}));}
 Ok(Some(json!({"schema":"asterion.control.independent-background-state-history-evaluation/1","originalInferredStateField":state,"originalIndependentHistories":histories,"actualNativeSuccessfulSteps":independent_successes,"actualNativeRejectedSteps":independent_failures,"allOriginalBackgroundHistoryObservationsMatched":all,"actualHostRestartOrNetworkEstablished":false,"externalEffectsAuthorized":false})))
}
