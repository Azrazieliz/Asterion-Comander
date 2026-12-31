//! Bounded native multi-hypothesis sequence realization. The frozen learned
//! model proposes genuine competing continuations; exact semantic/world
//! meaning must still be established by the shared cognition. No model or
//! generated candidate is activated, and no prior factual context is edited.
use super::*;
#[derive(Clone,Serialize,Deserialize)]struct PackedHypothesis{tokens:Vec<usize>,log_probability:f64,#[serde(default,skip_serializing_if="zero_f64")]search_penalty:f64,recurrent:Vec<Vec<f32>>,cache:attention_cache::CacheBlob}
#[derive(Clone,Serialize,Deserialize)]struct Finished{tokens:Vec<usize>,log_probability:f64,#[serde(default,skip_serializing_if="zero_f64")]search_penalty:f64,ended:bool}
#[derive(Serialize,Deserialize)]struct Cursor{schema:String,request_digest:String,checkpoint:String,step:usize,#[serde(default,skip_serializing_if="Option::is_none")]prefill_at:Option<usize>,active:Vec<PackedHypothesis>,completed:Vec<Finished>,rows_scored:u64}
struct Hypothesis{tokens:Vec<usize>,score:f64,search_penalty:f64,utf8_tail:Vec<u8>,recurrent:Vec<Vec<f32>>,cache:attention_cache::Cache}
fn bytes(m:&Checkpoint,tokens:&[usize])->Vec<u8>{tokens.iter().flat_map(|&t|m.pieces[t].iter().copied()).collect()}
fn satisfied(raw:&[u8],anchors:&[String])->bool{anchors.iter().all(|a|raw.windows(a.len()).any(|x|x==a.as_bytes()))}
fn digest(cursor:&Cursor)->Result<String>{Ok(hash(&serde_json::to_vec(cursor).map_err(|e|e.to_string())?))}
fn valid_tokens(m:&Checkpoint,tokens:&[usize],step:usize)->bool{tokens.len()<=step&&tokens.iter().all(|&id|id<m.pieces.len()&&id!=BOS&&id!=EOS)}
fn normalized(f:&Finished)->f64{(f.log_probability-f.search_penalty)/(f.tokens.len().max(1)as f64).powf(0.7)}
fn dialogue_rate(f:&Finished)->f64{(f.log_probability-f.search_penalty)/(f.tokens.len()+usize::from(f.ended)).max(1)as f64}
fn retain_finished(rows:&mut Vec<Finished>,k:usize,ordinary:bool,m:&Checkpoint){
 if !ordinary{rows.sort_by(|a,b|normalized(b).total_cmp(&normalized(a)).then(a.tokens.cmp(&b.tokens)));rows.dedup_by(|a,b|a.tokens==b.tokens);rows.truncate(k);return;}
 // An immediate EOS or whitespace is evidence of a failed realization,
 // not a conversational response deserving one of the useful hypotheses.
 // Compare actual per-token conditional likelihood (including termination)
 // rather than a sublinear divisor that systematically rewards shorter
 // output. Keep a distinct longer hypothesis as evidence for joint meaning
 // evaluation; no minimum answer length or canned response is imposed.
 rows.retain(|f|std::str::from_utf8(&bytes(m,&f.tokens)).is_ok_and(|s|!s.trim().is_empty()));
 rows.sort_by(|a,b|dialogue_rate(b).total_cmp(&dialogue_rate(a)).then(b.ended.cmp(&a.ended)).then(a.tokens.cmp(&b.tokens)));
 rows.dedup_by(|a,b|a.tokens==b.tokens);
 if k>1&&rows.len()>k{let longest=rows.iter().enumerate().skip(k).max_by(|(_,a),(_,b)|a.tokens.len().cmp(&b.tokens.len()).then(dialogue_rate(a).total_cmp(&dialogue_rate(b)))).map(|(i,f)|(i,f.tokens.len()));
  if let Some((i,len))=longest.filter(|(_,len)|*len>rows[..k].iter().map(|f|f.tokens.len()).max().unwrap_or(0)){let witness=rows.remove(i);rows.truncate(k-1);rows.push(witness);}
 }
 rows.truncate(k);
}
/// BPE pieces are arbitrary byte sequences. Preserve valid incremental
/// Unicode, including an incomplete original character across token boundaries.
fn utf8_tail(prior:&[u8],piece:&[u8])->Option<Vec<u8>>{
 let mut bytes=Vec::with_capacity(prior.len()+piece.len());bytes.extend_from_slice(prior);bytes.extend_from_slice(piece);
 match std::str::from_utf8(&bytes){Ok(_)=>Some(vec![]),Err(e)if e.error_len().is_none()=>Some(bytes[e.valid_up_to()..].to_vec()),_=>None}
}
/// A recurring exact n-gram cycle in the *generated* surface is a decoding
/// pathology, not a content judgment. Penalize repeated closed continuations
/// without changing learned probabilities or excluding a requested word.
fn cycle_penalties(tokens:&[usize])->BTreeMap<usize,f64>{
 let mut out=BTreeMap::<usize,f64>::new();
 for n in 2usize..=5{
  if tokens.len()<=n{continue;}let suffix=&tokens[tokens.len()-n..];let mut counts=BTreeMap::<usize,u64>::new();
  for start in 0..tokens.len()-n{if &tokens[start..start+n]==suffix{*counts.entry(tokens[start+n]).or_default()+=1;}}
  for (token,count) in counts{*out.entry(token).or_default()+=(1.+count as f64).ln()*(0.16*n as f64);}
 }out
}
fn dialogue_top(m:&Checkpoint,h:&Hypothesis,output:&[f32],history:&[usize],k:usize)->(Vec<(usize,f32,f64)>,usize){
 let (probabilities,_)=m.contextual_probabilities(output,history);let count=probabilities.len();let penalties=cycle_penalties(&h.tokens);
 let mut best=Vec::<(usize,f32,f64)>::new();
 let rank=|(_,p,r):&(usize,f32,f64)|f64::from(*p)*(-*r).exp();
 for (id,p) in probabilities.into_iter().enumerate(){
  if id==BOS||p<=0.||!p.is_finite()||if id==EOS{!h.utf8_tail.is_empty()}else{utf8_tail(&h.utf8_tail,&m.pieces[id]).is_none()}{continue;}
  let r=penalties.get(&id).copied().unwrap_or(0.);let row=(id,p,r);
  if best.len()<k||best.last().is_some_and(|last|rank(&row)>rank(last)){
   best.push(row);best.sort_by(|a,b|rank(b).total_cmp(&rank(a)).then(a.0.cmp(&b.0)));best.truncate(k);
  }
 }(best,count)
}
fn consume(m:&Checkpoint,h:&mut Hypothesis,id:usize){h.recurrent=m.step(id,&h.recurrent);h.cache.append(m,h.recurrent.last().unwrap());}
pub(super) fn run(q:&Value,m:&Checkpoint,mut work:u64,memory:u64,c:&AtomicBool)->Result<Value>{
 if m.fit_cursor.is_some()||m.updates==0||m.tokens==0{return Err("E_SCOPE: complete fitted native candidate required".into());}
 let prompt=q["prompt"].as_str().ok_or("E_INPUT: exact original realization context")?;let pin=q["checkpointSha256"].as_str().ok_or("E_INPUT: exact frozen sequence identity")?;let width=q["beamWidth"].as_u64().unwrap_or(4)as usize;let limit=q["maxNewTokens"].as_u64().unwrap_or(64)as usize;
 if !(1..=16).contains(&width)||!(1..=4096).contains(&limit)||prompt.len()as u64>memory/32{return Err("E_INPUT: native generation hypothesis dimensions".into());}
 let anchors:Vec<String>=if q["exactSourceIdentityAnchors"].is_null(){vec![]}else{serde_json::from_value(q["exactSourceIdentityAnchors"].clone()).map_err(|_|"E_INPUT: exact original identity anchors")?};if anchors.len()>16||anchors.iter().any(|a|a.is_empty()||a.len()>512){return Err("E_INPUT: bounded exact identity witness extent".into());}
 let dialogue=q["actualOrdinaryDialogueDecoding"]==true;
 let binding=if dialogue{json!([prompt,pin,width,limit,anchors,"native-source-context-utf8-diverse-dialogue/1"])}else{json!([prompt,pin,width,limit,anchors])};
 let identity=hash(&serde_json::to_vec(&binding).map_err(|e|e.to_string())?);
 let state_bytes=(m.config.width as u64).saturating_mul((m.config.depth+2*m.config.context)as u64).saturating_mul(4).saturating_add((limit as u64)*64+2048);
 let scratch=state_bytes.saturating_mul(width as u64).saturating_mul(4);if scratch>memory/2||m.config.check_storage(m.pieces.len(),memory.saturating_sub(scratch).saturating_sub(m.quantized.as_ref().map(super::mixed_precision::extra_resident).unwrap_or(0)).saturating_sub(m.context_adapter.as_ref().map(super::context_adapter::Adapter::resident_bytes).unwrap_or(0)).saturating_sub(m.expert_resident()),work,false,m.quantized.is_some()).is_err(){return Err("E_RESOURCE: native beam plus frozen sequence reserve exceeds grant".into());}
 let encoder=m.encoder(prompt.len(),memory.saturating_sub(scratch),work,false);take_work(&mut work,encoder.work_extent(prompt.len()))?;let prompt_ids=encoder.encode(prompt);let prompt_positions=prompt_ids.len().saturating_add(1);
 let mut step=0;let mut completed=Vec::new();let mut active=Vec::new();let mut rows_scored=0u64;let mut prefill_at=Some(0usize);
 if let Some(value)=q.get("candidateDecodingCursor"){let cur:Cursor=serde_json::from_value(value.clone()).map_err(|_|"E_INPUT: native decoding cursor")?;if cur.schema!="asterion.control.causal-sequence-beam/1"||cur.checkpoint!=pin||cur.request_digest!=identity||cur.step>limit||cur.active.len()>width||cur.completed.len()>width||q["candidateDecodingCursorSha256"].as_str()!=Some(digest(&cur)?.as_str()){return Err("E_INTEGRITY: exact native beam continuation changed".into());}step=cur.step;rows_scored=cur.rows_scored;completed=cur.completed;prefill_at=cur.prefill_at;
  if prefill_at.is_some_and(|at|at>=prompt_positions||step!=0||cur.active.len()!=1||!completed.is_empty()){return Err("E_INTEGRITY: exact native source prompt prefill cursor".into());}

  if completed.iter().any(|f|!f.log_probability.is_finite()||f.log_probability>0.||!f.search_penalty.is_finite()||f.search_penalty<0.||!dialogue&&f.search_penalty!=0.||!valid_tokens(m,&f.tokens,step)||!f.ended||!satisfied(&bytes(m,&f.tokens),&anchors)){return Err("E_INTEGRITY: completed native candidate witness".into());}
  for h in cur.active{cancelled(c)?;if h.tokens.len()!=step||!valid_tokens(m,&h.tokens,step)||!h.log_probability.is_finite()||h.log_probability>0.||!h.search_penalty.is_finite()||h.search_penalty<0.||!dialogue&&h.search_penalty!=0.||h.recurrent.len()!=m.config.depth||h.recurrent.iter().any(|r|r.len()!=m.config.width||r.iter().any(|v|!v.is_finite()||v.abs()>1.)){return Err("E_INTEGRITY: native beam hypothesis state".into());}let cache=attention_cache::Cache::unpack(m,&h.cache,h.recurrent.last().unwrap(),&mut work,c)?;if cache.len()!=prefill_at.unwrap_or_else(||prompt_positions.saturating_add(step)).min(m.config.context){return Err("E_INTEGRITY: native beam projected context position differs from exact original prompt".into());}let tail=if dialogue{utf8_tail(&[],&bytes(m,&h.tokens)).ok_or("E_INTEGRITY: native original dialogue Unicode prefix")?}else{vec![]};active.push(Hypothesis{tokens:h.tokens,score:h.log_probability,search_penalty:h.search_penalty,utf8_tail:tail,recurrent:h.recurrent,cache});}
 }else{active.push(Hypothesis{tokens:vec![],score:0.,search_penalty:0.,utf8_tail:vec![],recurrent:m.initial(),cache:attention_cache::Cache::new()});}
 let mut prefilled_this_grant=0usize;
 if let Some(mut at)=prefill_at{
  let h=active.first_mut().ok_or("E_INTEGRITY: native source prompt prefill state")?;
  if !h.tokens.is_empty()||h.score!=0.||h.search_penalty!=0.{return Err("E_INTEGRITY: original native source prompt prefill output state".into());}
  // Long original messages renew exact native computation without replaying the
  // entire prior prompt or truncating its source. Carry the actual projected
  // cache and recurrent state across existing beam checkpoint boundaries.
  let cost=attention_cache::Cache::consume_cost(m);
  while at<prompt_positions&&work>=cost{
   cancelled(c)?;let id=if at==0{BOS}else{prompt_ids[at-1]};work-=cost;consume(m,h,id);at+=1;prefilled_this_grant+=1;
  }
  prefill_at=(at<prompt_positions).then_some(at);
 }
 let mut exhausted=prefill_at.is_some();let mut completed_this_grant=0;while prefill_at.is_none()&&step<limit&&!active.is_empty(){cancelled(c)?;
  // Reserve the entire iteration before advancing any branch. A suspended
  // beam resumes from its exact shared step rather than replaying candidates.
  let cost=active.iter().map(|h|attention_cache::Cache::predict_cost(m,h.cache.len())).fold(0u64,u64::saturating_add).saturating_add((width as u64).saturating_mul(attention_cache::Cache::consume_cost(m)));
  if work<cost{exhausted=true;break;}work-=cost;let mut choices=Vec::<(usize,usize,f64,f64)>::new();for (i,h) in active.iter().enumerate(){cancelled(c)?;let output=h.cache.output(m,h.recurrent.last().unwrap());let order=m.context_order();let mut history=Vec::new();if order>0{let take=h.tokens.len().min(order);let prompt_take=order-take;if prompt_take>0{if prompt_take>prompt_ids.len(){history.push(BOS);}history.extend_from_slice(&prompt_ids[prompt_ids.len().saturating_sub(prompt_take)..]);}history.extend_from_slice(&h.tokens[h.tokens.len()-take..]);}
  let (top,scored)=if dialogue{dialogue_top(m,h,&output,&history,width.saturating_add(1))}else{let(rows,n)=m.contextual_top_k(&output,&history,width.saturating_add(1),true);(rows.into_iter().map(|(id,p)|(id,p,0.)).collect(),n)};
  rows_scored=rows_scored.saturating_add(scored as u64);for (id,p,penalty) in top{if p<=0.||!p.is_finite(){continue;}let score=h.score+f64::from(p).ln();let search_penalty=h.search_penalty+penalty;
   if id==EOS{let raw=bytes(m,&h.tokens);if satisfied(&raw,&anchors)&&std::str::from_utf8(&raw).is_ok(){completed.push(Finished{tokens:h.tokens.clone(),log_probability:score,search_penalty,ended:true});}}
   else{choices.push((i,id,score,search_penalty));}}}

  retain_finished(&mut completed,width,dialogue,m);choices.sort_by(|a,b|(b.2-b.3).total_cmp(&(a.2-a.3)).then(a.0.cmp(&b.0)).then(a.1.cmp(&b.1)));choices.truncate(width);let mut next=Vec::new();for (parent,id,score,search_penalty) in choices{let old=&active[parent];let tail=if dialogue{utf8_tail(&old.utf8_tail,&m.pieces[id]).ok_or("E_INTEGRITY: generated native Unicode continuation changed")?}else{vec![]};let mut h=Hypothesis{tokens:old.tokens.clone(),score,search_penalty,utf8_tail:tail,recurrent:old.recurrent.clone(),cache:old.cache.clone()};h.tokens.push(id);consume(m,&mut h,id);next.push(h);}active=next;step+=1;completed_this_grant+=1;
 }
 let complete=prefill_at.is_none()&&(active.is_empty()||step==limit);let mut results=completed.clone();if complete{results.extend(active.iter().filter(|h|{let raw=bytes(m,&h.tokens);satisfied(&raw,&anchors)&&std::str::from_utf8(&raw).is_ok()}).map(|h|Finished{tokens:h.tokens.clone(),log_probability:h.score,search_penalty:h.search_penalty,ended:false}));retain_finished(&mut results,width,dialogue,m);}
 let mut result=json!({"schema":"asterion.control.frozen-native-sequence-hypotheses/1","candidateDecodingComplete":complete,"actualWorkGrantExhausted":exhausted,"actualNativeStepsThisGrant":completed_this_grant,"actualPromptPositionsPrefilledThisGrant":prefilled_this_grant,"actualWholeOriginalPromptPrefillComplete":prefill_at.is_none(),"actualPendingOriginalPromptPosition":prefill_at,"actualExactVocabularyRowsScored":rows_scored,"beamWidth":width,"actualIncrementalUnicodeValidity":dialogue,"actualExactRepeatedCycleSearchPenaltyApplied":dialogue,"actualOrdinaryNonEmptyRealizationAndMeanConditionalLikelihood":dialogue,"frozenCheckpointSha256":pin,"actualCandidateAlternatives":results.iter().map(|f|json!({"candidateText":String::from_utf8_lossy(&bytes(m,&f.tokens)),"logProbability":f.log_probability,"actualExactLearnedDistributionCycleSearchPenalty":f.search_penalty,"actualGeneratedTokens":f.tokens.len(),"endOfSequence":f.ended,"exactOriginalAnchorPresence":true,"meaningOrFactualTruthEstablished":false})).collect::<Vec<_>>(),"candidateActivated":false,"generalLanguageQualified":false,"externalEffectsAuthorized":false,"remainingWork":work});
 if !complete{let mut packed=Vec::new();for h in active{packed.push(PackedHypothesis{tokens:h.tokens,log_probability:h.score,search_penalty:h.search_penalty,cache:h.cache.pack(m,c)?,recurrent:h.recurrent});}let cur=Cursor{schema:"asterion.control.causal-sequence-beam/1".into(),request_digest:identity,checkpoint:pin.into(),step,prefill_at,active:packed,completed,rows_scored};result["candidateDecodingCursorSha256"]=json!(digest(&cur)?);result["candidateDecodingCursor"]=json!(cur);result["objectiveComplete"]=json!(false);}
 Ok(result)
}
