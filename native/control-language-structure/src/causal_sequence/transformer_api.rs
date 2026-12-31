//! Same native Work protocol for an independently reviewed transformer
//! candidate. Original source acquisition, exact checkpoint identity,
//! renewable assessment, and independent reference remain distinct.
use super::*;
use std::io::Read;
fn packed_transformer(q:&Value)->bool{let Some(encoded)=q["checkpointPacked"].as_str()else{return false;};let mut magic=[0u8;8];packed::Decoder::new(encoded).read_exact(&mut magic).is_ok()&&matches!(&magic,b"ASTTRF01"|b"ASTTRF02")}
pub(super) fn selected(q:&Value)->bool{q["config"]["nativeArchitectureKind"]=="owned-causal-transformer"||packed_transformer(q)}
fn candidate(q:&Value,memory:u64,c:&AtomicBool)->Result<(transformer_candidate::Model,String)>{
 let encoded=q["checkpointPacked"].as_str().ok_or("E_INPUT: exact original transformer checkpoint")?;let pin=q["checkpointSha256"].as_str().ok_or("E_INPUT: native transformer checkpoint pin")?;
 let available=memory.checked_sub(encoded.len()as u64).ok_or("E_RESOURCE: native transformer checkpoint transport")?;let(m,actual)=transformer_candidate::read(packed::Decoder::new(encoded),available,c)?;if actual!=pin{return Err("E_INTEGRITY: original native transformer checkpoint pin changed".into());}Ok((m,actual))
}
fn study(q:&Value)->Result<transformer_candidate::Study>{let cfg=&q["config"];let num=|key:&str|cfg[key].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or_else(||format!("E_INPUT: exact native transformer {key}"));
 let adaptive_source_prior=match cfg.get("adaptive_source_prior"){None|Some(Value::Null)=>false,Some(raw)=>raw.as_bool().ok_or("E_INPUT: adaptive original-source prior configuration")?};
 let architecture=transformer_candidate::Architecture{width:num("width")?,layers:num("depth")?,heads:num("attention_heads")?,feed_forward:num("feed_forward")?,context:num("context")?,vocabulary:num("vocabulary")?,adaptive_source_prior,hierarchical_output:match cfg.get("hierarchical_output"){None|Some(Value::Null)=>false,Some(raw)=>raw.as_bool().ok_or("E_INPUT: native hierarchical output configuration")?}};
 let learning_rate=q["learningRate"].as_f64().filter(|v|v.is_finite()&&*v>0.&&*v<=0.1).ok_or("E_INPUT: exact transformer learning rate")?as f32;
 let context_alignment_weight=match cfg.get("context_alignment_weight"){None|Some(Value::Null)=>0.,Some(raw)=>raw.as_f64().filter(|v|v.is_finite()&&*v>=0.&&(*v as f32).is_finite()).ok_or("E_INPUT: original source context alignment weight")?as f32};
 Ok(transformer_candidate::Study{architecture,seed:q["seed"].as_u64().unwrap_or(307127011),epochs:q["epochs"].as_u64().filter(|v|*v>0).ok_or("E_INPUT: original transformer epochs")?,learning_rate,context_alignment_weight,balanced_original_source_order:match cfg.get("balanced_original_source_order"){None|Some(Value::Null)=>false,Some(raw)=>raw.as_bool().ok_or("E_INPUT: balanced original source order configuration")?},exact_retained_context_training:match cfg.get("exact_retained_context_training"){None|Some(Value::Null)=>false,Some(raw)=>raw.as_bool().ok_or("E_INPUT: exact original retained context training configuration")?},adaptive_original_batch_span:match cfg.get("adaptive_original_batch_span"){None|Some(Value::Null)=>false,Some(raw)=>raw.as_bool().ok_or("E_INPUT: adaptive original supervised batch span configuration")?},batch_target_tokens:cfg["batch_target_tokens"].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v>0).ok_or("E_INPUT: native transformer batch target extent")?})
}
fn fit(q:&Value,work:u64,memory:u64,c:&AtomicBool)->Result<Value>{
 let rows:Vec<Example>=serde_json::from_value(q["rows"].clone()).map_err(|_|"E_INPUT: exact original transformer fitting rows")?;let study=study(q)?;
 let fit_memory=memory.saturating_sub(q["checkpointPacked"].as_str().map_or(0,|v|v.len()as u64));
 let(first,mut model)=if q.get("checkpointPacked").is_some(){let(mut m,_)=candidate(q,memory,c)?;if m.completed()&&q["beginFreshOriginalAcquisition"]==true{m.begin_fresh_original_acquisition(&rows,study,fit_memory,c)?;}else if !m.study_matches(&study){return Err("E_REVISION: original transformer study policy changed".into());}(false,m)}else{(true,transformer_candidate::Model::initialize(&rows,study,memory,work,c)?)};
 let residual=q["config"]["original_source_residual_prior"]==true;let prior_pending=residual&&!model.original_source_prior_current();
 let mut progress=if first{json!({"actualTargetsThisGrant":0,"actualOriginalVocabularyAcquisitionComplete":true,"actualOriginalSourceRetained":true})}else if prior_pending{
   let minimum=model.minimum_original_prior_work(&rows);if work<minimum{json!({"actualTargetsThisGrant":0,"actualOriginalSourceResidualPriorDeferred":true,"minimumNextWork":minimum})}else{let mut p=model.prepare_original_residual_prior(&rows,fit_memory,work,c)?;p["actualTargetsThisGrant"]=json!(0);p}
 }else{model.fit_quantum(&rows,fit_memory,work,c)?};
 let count=progress["actualTargetsThisGrant"].as_u64().unwrap_or(0);let required=if residual&&!model.original_source_prior_current(){model.minimum_original_prior_work(&rows)}else{model.minimum_fit_work(&rows)?};
 let mut encoder=packed::Encoder::new();let pin=transformer_candidate::write(&model,&mut encoder,c)?;let payload=encoder.finish();
 if (payload.len()as u64).saturating_mul(2).saturating_add((model.parameter_count()as u64).saturating_mul(12))>memory{return Err("E_RESOURCE: exact native transformer checkpoint transport extent".into());}
 progress["checkpointPacked"]=json!(payload);progress["checkpointSha256"]=json!(pin);progress["checkpointFormat"]=json!(model.checkpoint_format());progress["parameterCount"]=json!(model.parameter_count());progress["trainingInterruptedByWorkGrant"]=json!(!model.completed());progress["consumedTokensThisRun"]=json!(count);progress["trainedTokensThisRun"]=json!(count);progress["evaluatedTargetTokensThisRun"]=json!(count);progress["actualWeightConsistentSourceCarryThisRun"]=json!(true);progress["actualNativeFitStateCacheRetained"]=json!(false);progress["actualNativeFitMinimumNextWork"]=json!(required);progress["actualNativeFitSuggestedNextWork"]=json!(required.saturating_mul(4));progress["actualNativeFitMinimumNextMemory"]=json!(model.minimum_fit_memory(&rows));progress["actualNativeArchitecture"]=json!("owned-causal-transformer");progress["actualTrainingSourceDigest"]=json!(model.pin_source());progress["candidateActivated"]=json!(false);Ok(progress)
}
pub(super) fn execute(q:&Value,op:&str,work:u64,memory:u64,c:&AtomicBool)->Result<Value>{
 cancelled(c)?;
 if op.ends_with(".inspect"){let cfg=study(&json!({"config":q["config"],"learningRate":0.001,"epochs":1}))?;return cfg.architecture.inspect(memory,work);}
 if op.ends_with(".fit")||op.ends_with(".fit_cached"){return fit(q,work,memory,c);}
 if op.ends_with(".fit_original_response_preference"){
  let rows:Vec<transformer_candidate::preference::PreferenceExample>=serde_json::from_value(q["originalPreferenceRows"].clone()).map_err(|_|"E_INPUT: exact original reviewed response preferences")?;let(mut model,prior_pin)=candidate(q,memory,c)?;let available=memory.saturating_sub(q["checkpointPacked"].as_str().map_or(0,|v|v.len()as u64));
  let mut result=if q["beginOriginalResponsePreference"]==true{let weight=q["originalPreferenceWeight"].as_f64().filter(|v|v.is_finite()&&*v>0.&&(*v as f32).is_finite()).ok_or("E_INPUT: exact original preference objective weight")?as f32;let rate=q["originalPreferenceRateScale"].as_f64().filter(|v|v.is_finite()&&*v>0.&&*v<=1.).ok_or("E_INPUT: original preference acquisition scale")?as f32;model.begin_original_response_preference(&rows,weight,rate,available,c)?}else{model.fit_original_response_preference_quantum(&rows,available,work,c)?};
  let mut encoder=packed::Encoder::new();let pin=transformer_candidate::write(&model,&mut encoder,c)?;let payload=encoder.finish();if (payload.len()as u64).saturating_mul(2).saturating_add(model.parameter_count()as u64*12)>memory{return Err("E_RESOURCE: native response preference checkpoint transport".into())};result["actualExactPreviousNumericalCheckpointSha256"]=json!(prior_pin);result["checkpointPacked"]=json!(payload);result["checkpointSha256"]=json!(pin);result["checkpointFormat"]=json!(model.checkpoint_format());result["candidateActivated"]=json!(false);return Ok(result);
 }
 if op.ends_with(".consolidate_original"){
  let rows:Vec<Example>=serde_json::from_value(q["referenceFitRows"].clone()).map_err(|_|"E_INPUT: exact original fitting ledger for consolidation")?;
  let(mut model,_)=candidate(q,memory,c)?;let available=memory.saturating_sub(q["checkpointPacked"].as_str().map_or(0,|v|v.len()as u64));
  let requested=q["originalConsolidationTargets"].as_u64().filter(|v|*v>0).ok_or("E_INPUT: exact original replay extent")?;let scale=q["originalConsolidationRateScale"].as_f64().filter(|v|v.is_finite()&&*v>0.&&*v<=1.).ok_or("E_INPUT: original replay acquisition scale")?as f32;
  let mut result=model.consolidate_original(&rows,q.get("originalFitCohortRowCounts"),requested,scale,available,work,c)?;
  let mut encoder=packed::Encoder::new();let pin=transformer_candidate::write(&model,&mut encoder,c)?;let payload=encoder.finish();if (payload.len()as u64).saturating_mul(2).saturating_add(model.parameter_count()as u64*12)>memory{return Err("E_RESOURCE: native original replay checkpoint transport".into());}
  result["checkpointPacked"]=json!(payload);result["checkpointSha256"]=json!(pin);result["checkpointFormat"]=json!(model.checkpoint_format());result["actualNumericalCoefficients"]=json!(model.parameter_count());return Ok(result);
 }

 let(mut model,pin)=candidate(q,memory,c)?;if !model.completed(){return Err("E_SCOPE: exact fully fitted transformer required".into());}
 model.freeze_inference();
 if op.ends_with(".assess_original_response_preference"){let rows:Vec<transformer_candidate::preference::PreferenceExample>=serde_json::from_value(q["originalPreferenceRows"].clone()).map_err(|_|"E_INPUT: exact independent original response preferences")?;return model.assess_original_response_preference(&rows,memory,work,c);}
 if op.ends_with(".assess_reference"){let fit:Vec<Example>=serde_json::from_value(q["referenceFitRows"].clone()).map_err(|_|"E_INPUT: exact original reference source")?;let held:Vec<Example>=serde_json::from_value(q["rows"].clone()).map_err(|_|"E_INPUT: independent transformer reference rows")?;return model.assess_reference_with_ledger(&fit,&held,q.get("originalFitCohortRowCounts"),memory,work,c);}
 if op.ends_with(".assess"){let rows:Vec<Example>=serde_json::from_value(q["rows"].clone()).map_err(|_|"E_INPUT: exact independent transformer source")?;return model.assess_quantum(&pin,q,&rows,memory,work,c);}
 if op.ends_with(".generate_candidates"){let prompt=q["prompt"].as_str().ok_or("E_INPUT: exact transformer prompt")?;return model.propose(&pin,prompt,q.get("candidateDecodingCursor").map(|_|q),memory,work,q["maxNewTokens"].as_u64().unwrap_or(192),c);}
 Err("E_UNSUPPORTED: transformer mechanism has no declared evidence for this operation".into())
}
