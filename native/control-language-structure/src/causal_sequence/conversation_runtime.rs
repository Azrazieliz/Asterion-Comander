//! Process-local native learned language candidate, shared by ordinary
//! cognition. The exact frozen model is loaded once, not copied into every
//! turn or treated as a source of authority. Generation and source-grounded
//! reasoning remain different evidence dimensions.
use super::*;
use std::sync::{Arc,Mutex,OnceLock};
use std::io::Read;

enum NativeDialogueModel{Recurrent(Checkpoint),Transformer(transformer_candidate::Model)}
#[derive(Clone,Copy,PartialEq,Eq)]
enum ResponseObjective{CombinedOriginalPrior,IndependentLearned}
impl ResponseObjective{fn name(self)->&'static str{match self{Self::CombinedOriginalPrior=>"combined-original-prior",Self::IndependentLearned=>"independent-learned"}}}
struct Resident { pin:String, model:Arc<NativeDialogueModel>, grant:u64, response_objective:ResponseObjective }
static RESIDENT:OnceLock<Mutex<Option<Resident>>>=OnceLock::new();
fn resident()->&'static Mutex<Option<Resident>>{RESIDENT.get_or_init(||Mutex::new(None))}
fn valid_pin(pin:&str)->bool{pin.len()==64&&pin.bytes().all(|v|v.is_ascii_hexdigit())}
pub fn register(q:&Value,c:&AtomicBool)->Result<Value>{
    cancelled(c)?;
    if q["readOnlyNativeDialogueCandidate"]!=true||q["externalEffectsAuthorized"]!=false||
        q["productionActivationAuthorized"]!=false{return Err("E_SCOPE: explicit read-only frozen native dialogue candidate".into());}
    let pin=q["checkpointSha256"].as_str().filter(|v|valid_pin(v)).ok_or("E_INTEGRITY: exact native conversational model pin")?;
    // Bind the selected read-only response objective to the resident native
    // carrier, including the exact decoder's continuation identity. Legacy
    // callers preserve their original behavior. A proposal objective is not
    // model qualification or production activation.
    let objective=match q.get("nativeResponseObjective"){None=>ResponseObjective::CombinedOriginalPrior,Some(v)=>match v.as_str(){Some("combined-original-prior")=>ResponseObjective::CombinedOriginalPrior,Some("independent-learned")=>ResponseObjective::IndependentLearned,_=>return Err("E_SCOPE: exact supported native response objective required".into())}};
    let encoded=q["checkpointPacked"].as_str().ok_or("E_INPUT: exact frozen native conversational model")?;
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(0);
    let work=q["grant"]["work"].as_u64().unwrap_or(0);
    if memory==0||work==0||(encoded.len()as u64)>memory/2{return Err("E_RESOURCE: native conversational model admission".into());}
    // An exact already resident model is reused only after the new input's
    // serialized checkpoint was verified; an unverified caller cannot switch it.
    let available=memory.saturating_sub(encoded.len()as u64);
    let mut magic=[0u8;8];packed::Decoder::new(encoded).read_exact(&mut magic).map_err(|_|"E_INTEGRITY: native learned dialogue format")?;
    let(model,parameters,tokens,source,architecture)=if matches!(&magic,b"ASTTRF01"|b"ASTTRF02"|b"ASTTRF03"|b"ASTTRF06"|b"ASTTRF07"|b"ASTTRF08"){
      let(mut model,actual)=transformer_candidate::read(packed::Decoder::new(encoded),available,c)?;
      if actual!=pin||!model.completed()||model.target_count()==0||model.update_count()==0{return Err("E_INTEGRITY: complete exact original transformer did not bind".into());}
      let parameters=model.parameter_count();let tokens=model.target_count();let source=model.pin_source().to_owned();model.freeze_inference();
      (NativeDialogueModel::Transformer(model),parameters,tokens,source,"owned-causal-transformer")
    }else{
      if objective==ResponseObjective::IndependentLearned{return Err("E_SCOPE: independent learned response objective requires the native Transformer".into());}
      let(model,actual)=packed::read_checkpoint(packed::Decoder::new(encoded),available,work,false,c)?;
      if actual!=pin||model.fit_cursor.is_some()||model.tokens==0||model.updates==0||!model.source_inventory_complete{return Err("E_INTEGRITY: complete exact original learned candidate did not bind".into());}
      model.valid(available,work,false)?;let parameters=model.parameter_count();let tokens=model.tokens;let source=model.source_digest.clone();
      (NativeDialogueModel::Recurrent(model),parameters,tokens,source,"owned-recurrent-attention")
    };
    let mut slot=resident().lock().map_err(|_|"E_RESOURCE: native dialogue candidate lock")?;
    cancelled(c)?;*slot=Some(Resident{pin:pin.into(),model:Arc::new(model),grant:memory,response_objective:objective});
    Ok(json!({"schema":"asterion.control.resident-native-dialogue-candidate/1","checkpointSha256":pin,
      "actualNativeArchitecture":architecture,"actualNumericalCoefficients":parameters,"actualOriginalTrainedTokens":tokens,"actualTrainingSourceDigest":source,
      "actualReadOnlyNativeDialogueInferenceAvailable":true,"actualNativeResponseObjective":objective.name(),"productionActivationAuthorized":false,
      "independentConversationCompetenceEstablished":false,"externalEffectsAuthorized":false}))
}
pub fn retire(q:&Value)->Result<Value>{
    let pin=q["checkpointSha256"].as_str().filter(|v|valid_pin(v)).ok_or("E_INTEGRITY: exact retiring native conversational model")?;
    let mut slot=resident().lock().map_err(|_|"E_RESOURCE: native dialogue candidate lock")?;
    let retired=slot.as_ref().is_some_and(|m|m.pin==pin);
    if retired{*slot=None;}
    Ok(json!({"checkpointSha256":pin,"actualReadOnlyCandidateRetired":retired,"externalEffectsAuthorized":false}))
}
pub fn available(pin:&str)->bool{resident().lock().ok().is_some_and(|slot|slot.as_ref().is_some_and(|m|m.pin==pin))}
pub fn propose(pin:&str,prompt:&str,cursor:Option<&Value>,memory:u64,work:u64,max_tokens:u64,c:&AtomicBool)->Result<Value>{propose_ordinary(pin,prompt,cursor,memory,work,max_tokens,false,c)}
pub fn propose_ordinary(pin:&str,prompt:&str,cursor:Option<&Value>,memory:u64,work:u64,max_tokens:u64,renewable:bool,c:&AtomicBool)->Result<Value>{propose_ordinary_with_current(pin,prompt,None,cursor,memory,work,max_tokens,renewable,c)}
pub fn propose_ordinary_with_current(pin:&str,prompt:&str,current:Option<&str>,cursor:Option<&Value>,memory:u64,work:u64,max_tokens:u64,renewable:bool,c:&AtomicBool)->Result<Value>{propose_ordinary_with_current_and_alternatives(pin,prompt,current,cursor,memory,work,max_tokens,renewable,2,c)}
pub fn propose_ordinary_with_current_and_alternatives(pin:&str,prompt:&str,current:Option<&str>,cursor:Option<&Value>,memory:u64,work:u64,max_tokens:u64,renewable:bool,alternatives:u64,c:&AtomicBool)->Result<Value>{
    cancelled(c)?;
    let (model,admitted,objective)={
        let slot=resident().lock().map_err(|_|"E_RESOURCE: native dialogue candidate lock")?;
        let current=slot.as_ref().filter(|m|m.pin==pin).ok_or("E_STALE: selected native dialogue candidate no longer resident")?;
        (Arc::clone(&current.model),current.grant,current.response_objective)
    };
    let memory=memory.min(admitted);
    let model=match model.as_ref(){NativeDialogueModel::Transformer(model)=>return match objective{ResponseObjective::CombinedOriginalPrior=>model.propose_ordinary_with_current_and_alternatives(pin,prompt,current,cursor,memory,work,max_tokens,renewable,alternatives,c),ResponseObjective::IndependentLearned=>model.propose_ordinary_independent_with_current(pin,prompt,current,cursor,memory,work,max_tokens,renewable,alternatives,c)},NativeDialogueModel::Recurrent(model)=>model};
    let mut request=json!({"checkpointSha256":pin,"prompt":prompt,"beamWidth":2,"maxNewTokens":max_tokens,"actualOrdinaryDialogueDecoding":true});
    if let Some(cursor)=cursor{
        request["candidateDecodingCursor"]=cursor["candidateDecodingCursor"].clone();
        request["candidateDecodingCursorSha256"]=cursor["candidateDecodingCursorSha256"].clone();
    }
    candidate_decoding::run(&request,model,work,memory,c)
}

/// Estimate useful original context bytes from the actual learned attention
/// window. The full current utterance is never truncated by this estimate.
pub fn context_bytes(pin:&str)->Option<u64>{
    let slot=resident().lock().ok()?;let current=slot.as_ref().filter(|m|m.pin==pin)?;
    Some((match current.model.as_ref(){NativeDialogueModel::Recurrent(model)=>model.config.context,NativeDialogueModel::Transformer(model)=>model.context()}as u64).saturating_mul(24))
}

/// Architecture-specific exact attention inventory. Recurrent candidates
/// carry a persistent state and retain their existing context policy.
pub fn transformer_context_profile(pin:&str,text:&str,memory:u64,work:u64,c:&AtomicBool)->Result<Option<Value>>{
    cancelled(c)?;
    let (model,admitted)={let slot=resident().lock().map_err(|_|"E_RESOURCE: native dialogue candidate lock")?;
        let current=slot.as_ref().filter(|m|m.pin==pin).ok_or("E_STALE: selected native dialogue candidate no longer resident")?;
        (Arc::clone(&current.model),current.grant)};
    match model.as_ref(){NativeDialogueModel::Transformer(m)=>m.context_profile(text,memory.min(admitted),work,c).map(Some),NativeDialogueModel::Recurrent(_)=>Ok(None)}
}

pub fn status(q:&Value)->Result<Value>{let pin=q["checkpointSha256"].as_str().filter(|v|valid_pin(v)).ok_or("E_INTEGRITY: exact native conversational model")?;let slot=resident().lock().map_err(|_|"E_RESOURCE: native dialogue candidate lock")?;let selected=slot.as_ref().filter(|v|v.pin==pin);Ok(json!({"checkpointSha256":pin,"actualReadOnlyNativeDialogueInferenceAvailable":selected.is_some(),"actualNativeResponseObjective":selected.map(|v|v.response_objective.name()),"externalEffectsAuthorized":false}))}

/// Reuse the same actually learned recurrent/attention representation for
/// source relevance. This is a distributed numerical observation, not an
/// independently established semantic equivalence, event or owner intent.
/// Native exact causal representation with a renewable original-state cursor.
/// Legacy recurrent checkpoints retain their previous representation path.
pub fn represent_resumable(pin:&str,text:&str,cursor:Option<&Value>,memory:u64,work:u64,c:&AtomicBool)->Result<Value>{
 cancelled(c)?;let (model,admitted)={let slot=resident().lock().map_err(|_|"E_RESOURCE: native dialogue candidate lock")?;let current=slot.as_ref().filter(|m|m.pin==pin).ok_or("E_STALE: selected native dialogue candidate no longer resident")?;(Arc::clone(&current.model),current.grant)};match model.as_ref(){NativeDialogueModel::Transformer(model)=>model.represent_resumable(pin,text,cursor,memory.min(admitted),work,c),NativeDialogueModel::Recurrent(_)=>{if cursor.is_some(){return Err("E_INTEGRITY: recurrent candidate cannot consume transformer representation cursor".into());}represent(pin,text,memory.min(admitted),work,c)}}
}

pub fn represent(pin:&str,text:&str,memory:u64,mut work:u64,c:&AtomicBool)->Result<Value>{
    cancelled(c)?;
    let (model,admitted)={let slot=resident().lock().map_err(|_|"E_RESOURCE: native dialogue candidate lock")?;
     let current=slot.as_ref().filter(|m|m.pin==pin).ok_or("E_STALE: selected native dialogue candidate no longer resident")?;(Arc::clone(&current.model),current.grant)};
    let memory=memory.min(admitted);let model=match model.as_ref(){NativeDialogueModel::Transformer(model)=>return model.represent(pin,text,memory,work,c),NativeDialogueModel::Recurrent(model)=>model};model.valid(memory,work,false)?;
    let encoder=model.encoder(text.len(),memory,work,false);
    take_work(&mut work,encoder.work_extent(text.len()))?;
    let ids=encoder.encode(text);
    let mut state=model.initial();let mut cache=attention_cache::Cache::new();let width=model.config.width;let mut pooled=vec![0f64;width];let mut actual_positions=0u64;
    for (position,token) in std::iter::once(BOS).chain(ids.iter().copied()).enumerate(){cancelled(c)?;take_work(&mut work,attention_cache::Cache::consume_cost(model).saturating_add(width as u64*2))?;
      state=model.step(token,&state);let top=state.last().ok_or("E_INTEGRITY: native learned recurrent representation")?;cache.append(model,top);
      if position>0{for (sum,&coordinate) in pooled.iter_mut().zip(top){*sum+=f64::from(coordinate);}actual_positions+=1;}}
    take_work(&mut work,attention_cache::Cache::predict_cost(model,cache.len()).saturating_add(width as u64*8))?;
    let vector=cache.output(model,state.last().ok_or("E_INTEGRITY: native learned context state")?);
    // A final state alone may erase the first subject in a long original
    // message. Retain both the actual context-dependent final projection and
    // a pooled representation of every original token position. This is a
    // learned context retrieval observation, not a proof of semantic identity.
    let unit=|v:&[f64]|->Result<Vec<f32>>{let norm=v.iter().map(|&x|x*x).sum::<f64>().sqrt();if !norm.is_finite()||norm<=0.||v.iter().any(|x|!x.is_finite()){return Err("E_NUMERIC: unresolved native learned representation".into());}Ok(v.iter().map(|&x|(x/norm)as f32).collect())};
    let final_vector=unit(&vector.iter().map(|&x|f64::from(x)).collect::<Vec<_>>())?;
    let pooled_vector=unit(&pooled)?;
    let normalized=json!(final_vector.into_iter().chain(pooled_vector).collect::<Vec<_>>());let digest=hash(&serde_json::to_vec(&normalized).map_err(|e|e.to_string())?);
    Ok(json!({"schema":"asterion.control.native-learned-contextual-representation/2","checkpointSha256":pin,"originalTextSha256":hash(text.as_bytes()),
      "actualEncodedOriginalTokens":ids.len(),"actualOriginalPositionsRepresented":actual_positions,"actualFinalAndWholeSourcePooledComponents":true,"actualComponentWidth":width,
      "actualNativeStateVector":normalized,"actualNativeStateVectorSha256":digest,"actualNativeNumericalContextObserved":true,
      "actualSemanticEquivalenceEstablished":false,"actualExternalEffectAuthorityChanged":false,"remainingWork":work}))
}
