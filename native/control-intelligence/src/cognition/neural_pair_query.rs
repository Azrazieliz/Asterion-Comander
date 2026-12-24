//! Native owned learned pair ranking, explicit research candidate only.
//! The caller supplies the exact source-trained model; no external model
//! is loaded and a tentative classification is not confirmed meaning.
use control_language_structure::neural_pair::{NeuralModel,Weights,LABELS};
use serde_json::{json,Value};use std::sync::atomic::{AtomicBool,Ordering};
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|v|v.is_ascii_hexdigit())}
pub(super) fn query(q:&Value,c:&AtomicBool)->Result<Value,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: native learned neural pair ranking".into());}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 let resident=super::engineering::resident_bytes(q)?.saturating_mul(2);
 let model:NeuralModel=serde_json::from_value(q["model"].clone()).map_err(|_|"E_INPUT: exact original neural representation candidate")?;
 let held=resident.saturating_add((model.parameter_bits.len()as u64).saturating_mul(12)).saturating_add(4<<20);
 if held>memory{return Err(format!("E_RESOURCE: native neural representation needs {held} bytes"));}
 if !hex(&model.source_digest)||!hex(&model.selection_digest)||model.training_rows==0||model.selection_rows==0||model.selected_epoch==0||model.selected_epoch>model.epochs{return Err("E_INTEGRITY: original native learning provenance".into());}
 let bytes=model.parameter_bits.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>();let pin=asterion_store::persistence::hash(&bytes);
 if q.get("modelParameterSha256").is_some_and(|v|v!=&json!(pin)){return Err("E_REVISION: owned neural parameter bytes changed".into());}
 let w=Weights::load(&model)?;let p=q["premise"].as_str().ok_or("E_INPUT: original premise text")?;let h=q["hypothesis"].as_str().ok_or("E_INPUT: original hypothesis text")?;
 let scores=w.classify(p,h)?;if c.load(Ordering::Acquire){return Err("E_CANCELLED: native learned neural pair ranking".into());}
 let mut order=[0usize,1,2];order.sort_by(|&a,&b|scores[b].total_cmp(&scores[a]).then(a.cmp(&b)));
 Ok(json!({"schema":"asterion.control.owned-neural-pair-hypotheses/1","state":"ranked","modelParameterSha256":pin,"modelSourceDigest":model.source_digest,"originalSelectionDigest":model.selection_digest,"trainingRows":model.training_rows,"selectedEpoch":model.selected_epoch,"rankedRelationHypotheses":order.iter().map(|&i|json!({"relation":LABELS[i],"relativeNetworkScore":scores[i]})).collect::<Vec<_>>(),"sourceTrainedRawSentenceRepresentation":true,"externalModel":false,"candidateActivated":false,"confirmedMeaningEstablished":false,"generalLanguageQualified":false}))
}
