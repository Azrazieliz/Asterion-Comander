use super::{nonempty,source_projection,transfer_learning::Budget};
use serde_json::{json,Value};use std::{collections::BTreeSet,sync::atomic::AtomicBool};
/// Exercise actual original multi-operation histories against the frozen
/// integrated program. A failed operation does not mutate prior state; the
/// next operation must consume the exact last committed state.
pub(super) fn qualify(q:&Value,objective:&str,state:Option<&str>,input:&Value,program:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 let Some(doc)=q.get("independentStateWorkflowDocument").filter(|x|!x.is_null())else{return Ok(None);};let state=state.ok_or("E_SCOPE: original state workflow needs uniquely inferred durable state port")?;
 let text=nonempty(doc,"text")?;let sha=asterion_store::persistence::hash(text.as_bytes());let root=nonempty(doc,"sourceRoot")?;
 if doc["sha256"]!=sha||root==q["sourceRoot"].as_str().unwrap_or("")||sha==asterion_store::persistence::hash(objective.as_bytes()){return Err("E_PROVENANCE: separately authored original state workflow required".into());}
 for k in ["independentEvaluationDocument","reviewedServiceContractDocument","independentEffectWorkflowDocument"]{if q[k]["sourceRoot"]==root||q[k]["sha256"]==sha{return Err("E_PROVENANCE: state workflow evidence overlaps other assessment".into());}}
 for r in q["reviewedSourceRepositories"].as_array().into_iter().flatten(){if r["sourceRoot"]==root{return Err("E_PROVENANCE: state workflow evidence overlaps original source".into());}}
 for r in q["reviewedInventedAlgorithms"].as_array().into_iter().flatten(){if r["artifact"]["sourceRoot"]==root||r["independentEvaluationDocument"]["sourceRoot"]==root||r["originalObjectiveDocument"]["sourceRoot"]==root{return Err("E_PROVENANCE: state workflow overlaps subsystem source evidence".into());}}
 let d:Value=serde_json::from_str(&text).map_err(|_|"E_EVIDENCE: original independently authored state histories")?;if d["schema"]!="asterion.control.independent-state-workflows/1"||d["originalObjective"]!=objective{return Err("E_EVIDENCE: state workflow original objective changed".into());}
 let mut histories=vec![];let mut all=true;let mut distinct=BTreeSet::new();let mut error_count=0;let mut operations=BTreeSet::new();
 for row in d["cases"].as_array().filter(|x|(2..=32).contains(&x.len())).ok_or("E_EVIDENCE: independently authored complete state workflow cases")?{
 let mut current=row.get("initialState").ok_or("E_EVIDENCE: explicit original initial state")?.clone();let mut steps=vec![];
 let history=row["steps"].as_array().filter(|x|(2..=64).contains(&x.len())).ok_or("E_EVIDENCE: independently authored consecutive original operations")?;
 if !distinct.insert(json!([current,history]).to_string()){return Err("E_PROVENANCE: repeated identical state history".into());}
 for action in history{let mut full=action["input"].as_object().ok_or("E_EVIDENCE: exact original operation input record")?.clone();if full.insert(state.into(),current.clone()).is_some(){return Err("E_SCOPE: original workflow step may not replace committed state".into());}let x=Value::Object(full);
 if let Some(fields)=action["input"].as_object(){for(k,v)in fields{if v.is_string()||v.is_boolean(){operations.insert(json!([k,v]).to_string());}}}
 let before=current.clone();let wants_error=action["expectRejection"]==true;let actual=if !source_projection::matches_value_shape(input,&x)?{Err("E_TYPE: inferred complete input interface".to_owned())}else{b.run(program,&x,c)};
 let (matched,observed)=match actual{Ok(r)=>{let expected=if wants_error{None}else{Some(action.get("expectedOutput").ok_or("E_EVIDENCE: independently authored complete expected output")?)};let next=r["output"].get(state).ok_or("E_INTEGRITY: state output missing")?;current=next.clone();(!wants_error&&expected==Some(&r["output"]),json!({"output":r["output"],"rejected":false}))},Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>{error_count+=1;(wants_error&&current==before,json!({"rejected":true,"nativeFailure":e}))},Err(e)=>return Err(e)};
 all&=matched;steps.push(json!({"originalOperation":action,"observed":observed,"beforeState":before,"afterState":current,"matched":matched}));}
 histories.push(json!({"steps":steps,"finalState":current}));}
 Ok(Some(json!({"schema":"asterion.control.independent-state-workflow-evaluation/1","originalWorkflowSourceRoot":root,"originalWorkflowSha256":sha,"stateField":state,"actualConsecutiveNativeOperationHistories":histories,"actualRejectedOperations":error_count,"distinctOriginalScalarOperationInputs":operations.len(),"allOriginalWorkflowObservationsMatched":all,"nativeProgramExecuted":true,"actualHostRestartOrPersistenceEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false})))
}
