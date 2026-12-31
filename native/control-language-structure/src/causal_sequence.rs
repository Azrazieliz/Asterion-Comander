//! Owned trainable causal multilingual sequence model. Tied input/output
//! embeddings and stacked recurrent context provide variable width,
//! depth and bounded context without quadratic attention memory. Byte-piece
//! vocabulary is learned from original text, with lossless UTF-8 fallback.
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::AtomicBool};
use crate::{Result,hash,cancelled};
mod assessment;
mod empirical_reference;
mod adaptive_optimizer;
pub use adaptive_optimizer::AdaptiveOptimizerState;
mod candidate_decoding;
pub mod conversation_runtime;
mod attention_cache;
mod training_attention;
mod numerics;
pub mod mixed_precision;
pub mod context_adapter;
mod indexed_vocabulary;
pub mod transformer_candidate;
mod transformer_source_prior;
mod transformer_api;
mod vocabulary_growth;
mod indexed_tokenizer;
mod recurrent_memory;
mod factored_output;
mod gradient_storage;
mod structural_supervision;
mod source_semantic_initialization;
mod local_fit_cache;
mod adaptive_fit_span;
mod context_expert;
mod consistent_prefix;
mod context_contrast;
mod contrast_head;
mod observed_context_learning;
pub(crate) mod source_curriculum;
pub fn retire_local_fit(request:&str){local_fit_cache::retire_request(request);}
pub fn retire_idle_local_fit(){local_fit_cache::retire_idle();}
pub use structural_supervision::StructuralRoleTarget;
fn zero_usize(v:&usize)->bool{*v==0}
fn zero_u64(v:&u64)->bool{*v==0}
fn zero_f64(v:&f64)->bool{*v==0.}
use gradient_storage::Sink;
fn false_value(v:&bool)->bool{!*v}
const BOS:usize=256;const EOS:usize=257;const BASE:usize=258;
#[derive(Clone,Serialize,Deserialize)]pub struct Config{pub width:usize,pub depth:usize,pub context:usize,pub vocabulary:usize,#[serde(default)]pub attention_heads:usize,#[serde(default,skip_serializing_if="false_value")]pub gated_memory:bool,#[serde(default,skip_serializing_if="false_value")]pub normalized_recurrent:bool,#[serde(default,skip_serializing_if="false_value")]pub factored_output:bool,#[serde(default,skip_serializing_if="zero_usize")]pub factored_group_width:usize,#[serde(default,skip_serializing_if="false_value")]pub adaptive_optimizer:bool,#[serde(default,skip_serializing_if="zero_usize")]pub structural_role_classes:usize}
#[derive(Clone,Serialize,Deserialize)]pub struct Checkpoint{pub config:Config,pub pieces:Vec<Vec<u8>>,pub merges:Vec<(usize,usize)>,pub weights:Vec<f32>,#[serde(default,skip_serializing_if="Option::is_none")]pub quantized:Option<Quantized>,#[serde(default,skip_serializing_if="Option::is_none")]pub context_adapter:Option<context_adapter::Adapter>,#[serde(default,skip_serializing_if="Option::is_none")]context_expert:Option<context_expert::Expert>,pub updates:u64,pub tokens:u64,pub source_digest:String,pub training_loss:f64,#[serde(default)]pub source_ids:BTreeSet<String>,#[serde(default)]pub source_text_digests:BTreeSet<String>,#[serde(default)]pub source_inventory_complete:bool,#[serde(default,skip_serializing_if="Option::is_none")]pub fit_cursor:Option<FitCursor>,#[serde(default,skip_serializing_if="Option::is_none")]pub optimizer_state:Option<AdaptiveOptimizerState>,#[serde(default,skip_serializing_if="Vec::is_empty")]pub role_labels:Vec<String>,#[serde(default,skip_serializing_if="zero_u64")]pub structural_target_tokens:u64,#[serde(default,skip_serializing_if="zero_f64")]pub structural_training_loss:f64,#[serde(default,skip_serializing_if="false_value")]structural_subspan_features:bool,#[serde(default,skip_serializing_if="false_value")]structural_context_features:bool,#[serde(default,skip_serializing_if="Option::is_none")]pub source_initialization_receipt:Option<Value>,#[serde(default,skip_serializing_if="Option::is_none")]training_carry_evidence:Option<consistent_prefix::Evidence>}
#[derive(Clone,Serialize,Deserialize)]pub struct Quantized{pub values:Vec<i8>,pub scales:Vec<f32>,#[serde(default,skip_serializing_if="BTreeMap::is_empty")]pub exact_blocks:BTreeMap<usize,Vec<f32>>}
const BLOCK:usize=64;
#[derive(Clone,Serialize,Deserialize)]pub struct Example{pub source:String,pub text:String,#[serde(default)]pub prefix:String,#[serde(default)]pub record:String,#[serde(default)]pub language:String,#[serde(default,skip_serializing_if="Vec::is_empty")]pub structural_roles:Vec<StructuralRoleTarget>,#[serde(default,skip_serializing_if="String::is_empty")]pub context_kind:String}
#[derive(Clone,Serialize,Deserialize)]pub struct FitCursor{source_digest:String,epochs:u64,epoch:u64,row:usize,next_token:usize,recurrent_state:Vec<Vec<f32>>,#[serde(default,skip_serializing_if="Option::is_none")]attention_history:Option<Vec<Vec<f32>>>,learning_rate:f32,#[serde(default,skip_serializing_if="zero_probability")]selective_target_probability:f32,#[serde(default,skip_serializing_if="Option::is_none")]original_language_target_counts:Option<BTreeMap<String,u64>>,#[serde(default,skip_serializing_if="Option::is_none")]source_context_curriculum:Option<source_curriculum::Plan>,#[serde(default,skip_serializing_if="false_value")]locally_stable_source_steps:bool,#[serde(default,skip_serializing_if="false_value")]per_update_learning_rate:bool,#[serde(default,skip_serializing_if="Option::is_none")]state_weights_revision:Option<u64>,#[serde(default,skip_serializing_if="Option::is_none")]rebase_token:Option<usize>,#[serde(default,skip_serializing_if="false_value")]adaptive_training_span:bool,#[serde(default,skip_serializing_if="false_value")]retains_differentiable_source_prefix:bool,#[serde(default,skip_serializing_if="false_value")]learns_context_margin_decoder:bool,#[serde(default,skip_serializing_if="false_value")]learns_observed_context:bool,#[serde(default,skip_serializing_if="Option::is_none")]original_context_divergence:Option<context_contrast::FitPlan>,#[serde(default,skip_serializing_if="Option::is_none")]renewable_context_divergence:Option<context_contrast::StreamPlan>}
fn zero_probability(p:&f32)->bool{*p==0.}
#[derive(Clone,Default)]struct RecurrentActivationProfile{positions:u64,coefficients:u64,saturated:u64,derivative_sum:f64}
impl RecurrentActivationProfile{
 fn observe(&mut self,candidate:&[f32]){self.positions+=1;self.coefficients=self.coefficients.saturating_add(candidate.len()as u64);for &v in candidate{self.saturated+=u64::from(v.abs()>0.95);self.derivative_sum+=f64::from(1.-v*v);}}
 fn merge(&mut self,other:&Self){self.positions=self.positions.saturating_add(other.positions);self.coefficients=self.coefficients.saturating_add(other.coefficients);self.saturated=self.saturated.saturating_add(other.saturated);self.derivative_sum+=other.derivative_sum;}
 fn report(&self,layer:usize)->Value{json!({"layer":layer,"actualOriginalForwardPositions":self.positions,"actualCandidateCoordinates":self.coefficients,"actualSaturatedCandidateFraction":(self.coefficients>0).then(||self.saturated as f64/self.coefficients as f64),"actualMeanCandidateTanhDerivative":(self.coefficients>0).then(||self.derivative_sum/self.coefficients as f64)})}
}
struct TrainingChunkOutcome{recurrent_activation:Vec<RecurrentActivationProfile>,loss:f64,supervised:usize,adjusted:usize,reverse_steps_skipped:usize,role_supervised:usize,role_adjusted:usize,role_loss:f64,role_subspan_supervised:usize,contextual_rival_updates:u64,contextual_ablation_updates:u64,contextual_decoder_margin_updates:u64,observed_context_targets:u64,observed_context_derivative_targets:u64,observed_context_reverse_steps:u64,observed_context_role_targets:u64,observed_context_loss:f64}
/// Frozen row context kind explicitly records when a storage cut is not
/// an observed termination. Old profiles keep their exact previous objective.
pub(crate) const NONTERMINAL_SOURCE_CUT:&str=";original-nonterminal-storage-cut";
impl Example{
/// Source profile 5 labels actually retained prior conversation history
/// separately from the current input-role delimiter. A context ablation
/// must keep the same owner/assistant role; removing the role itself would
/// falsely attribute role discrimination to contextual understanding.
pub(crate) fn ablated_prefix(&self)->&str{
 if self.context_kind.contains("|mixed-original-turn-span/1|matched-current-role-baseline/1"){
  let Some((_,tail))=self.record.rsplit_once("#mixed-turn-span:")else{return "";};let Some((_,offset))=tail.rsplit_once(':')else{return "";};let Ok(offset)=offset.parse::<usize>()else{return "";};
  let Some(part)=self.prefix.get(offset..)else{return "";};if ["\n[assistant]\n","\n[owner-language]\n"].iter().any(|marker|part.starts_with(*marker)){return part;}return "";
 }
 // Parallel original source pairs retain the requested output language in
 // the matched baseline. The contextual comparison must not mistake mere
 // language-label selection for understanding the original sentence.
 if self.context_kind.ends_with("|parallel-original-context/1|matched-current-role-baseline/1"){
  let marker=format!("\n[parallel-target:{}]\n[assistant]\n",self.language);
  return self.prefix.strip_suffix(&marker).map(|p|&self.prefix[p.len()..]).unwrap_or("");
 }
 if !self.context_kind.ends_with("|matched-current-role-baseline/1"){return "";}
 for marker in ["\n[assistant]\n","\n[owner-language]\n"]{if self.prefix.ends_with(marker){return &self.prefix[self.prefix.len()-marker.len()..];}}
 ""
}
pub(crate) fn has_original_context(&self)->bool{
 if self.context_kind.ends_with("|matched-current-role-baseline/1")||self.context_kind.contains("|mixed-original-turn-span/1|matched-current-role-baseline/1"){
  let role=self.ablated_prefix();
  return !role.is_empty()&&self.prefix.strip_suffix(role).is_some_and(|s|!s.trim().is_empty());
 }
 !self.prefix.is_empty()
}
pub(crate) fn original_terminal_target(&self)->bool{!self.context_kind.ends_with(NONTERMINAL_SOURCE_CUT)}
fn target_end(&self)->Option<usize>{self.original_terminal_target().then_some(EOS)}
fn size(&self)->usize{self.source.len()+self.text.len()+self.prefix.len()+self.record.len()+self.language.len()+self.context_kind.len()+self.structural_roles.iter().map(StructuralRoleTarget::size).sum::<usize>()}fn content_digest(&self)->String{let mut b=Vec::new();for v in [&self.prefix,&self.text]{b.extend((v.len()as u64).to_le_bytes());b.extend(v.as_bytes());}hash(&b)}}
impl Config{
 fn output_group_width(&self,v:usize)->usize{if self.factored_group_width==0{factored_output::group_width(v)}else{self.factored_group_width}}
 fn output_groups(&self,v:usize)->usize{v.div_ceil(self.output_group_width(v))}
 fn output_group_extent(&self,v:usize)->usize{self.output_groups(v).saturating_add(self.output_group_width(v))}
 fn checked_layer_coefficients(&self)->Option<usize>{let d=self.width;d.checked_mul(d)?.checked_mul(2)?.checked_add(d)?.checked_add(if self.gated_memory{d.checked_mul(3)?}else{0})}
 fn layer_coefficients(&self)->usize{self.checked_layer_coefficients().expect("validated physical native sequence dimensions")}
 pub fn parameters(&self,v:usize)->Result<usize>{if self.width<8||self.depth<1||self.context<2||self.vocabulary<BASE||self.attention_heads>self.width||(self.attention_heads>0&&self.width%self.attention_heads!=0)||v>self.vocabulary||v<BASE||self.factored_group_width>0&&(!self.factored_output||self.factored_group_width>factored_output::group_width(v)){return Err("E_INPUT: causal sequence dimensions".into());}let extent=||->Option<usize>{let d=self.width;let d1=d.checked_add(1)?;v.checked_mul(d)?.checked_add(self.depth.checked_mul(self.checked_layer_coefficients()?)?)?.checked_add(v)?.checked_add(if self.attention_heads>0{d.checked_mul(d)?.checked_mul(4)?}else{0})?.checked_add(if self.factored_output{self.output_groups(v).checked_mul(d1)?}else{0})?.checked_add(self.structural_role_classes.checked_mul(d1)?)};extent().ok_or_else(||"E_RESOURCE: native causal sequence parameter extent overflow".into())}
 fn check(&self,v:usize,memory:u64,work:u64,training:bool)->Result<usize>{self.check_storage(v,memory,work,training,false)}
 /// The adaptive in-place fitter admits a single actual gradient span,
 /// not a fictitious second full FP32 model or a mandatory maximum
 /// context-sized gradient. The scheduler separately budgets its actual
 /// longer span, detached history, current source and transport.
 fn check_adaptive_fit(&self,v:usize,memory:u64,work:u64,prior:usize)->Result<usize>{
  let n=self.parameters(v)?;let resident=adaptive_fit_span::resident_extent(self,v,prior,1);
  if resident>memory{return Err(format!("E_RESOURCE: native adaptive sequence requires {resident} bytes for the smallest currently admitted fit span"));}
  let forward=(self.depth as u64).saturating_mul((self.width as u64).saturating_mul(self.width as u64).saturating_mul(4).saturating_add((self.width as u64).saturating_mul((if self.gated_memory{26}else{8})+if self.normalized_recurrent{12}else{0}))).saturating_add((self.width as u64).saturating_mul(2));
  if forward>work{return Err(format!("E_RESOURCE: native adaptive sequence requires {forward} units for one exact source forward step"));}Ok(n)
 }

 fn check_storage(&self,v:usize,memory:u64,work:u64,training:bool,quantized:bool)->Result<usize>{let n=self.parameters(v)?;let d=self.width as u64;let t=self.context as u64;let l=self.depth as u64;let n64=n as u64;let minimum=if quantized{n64}else{n64.saturating_mul(4)};if minimum>memory{return Err(format!("E_RESOURCE: native causal sequence parameter extent requires {minimum} bytes"));}let packed=if quantized{n64.saturating_add(n64.div_ceil(BLOCK as u64).saturating_mul(4))}else if training{n64.saturating_mul(8).saturating_add(gradient_storage::gradient_extent(n,v,self.width,self.context,self.factored_output))}else{n64.saturating_mul(4)};let context_memory=if training{t.saturating_add(1).saturating_mul(l).saturating_mul(d.saturating_mul(8).saturating_add(48)).saturating_add(t.saturating_mul(d.saturating_mul(16).saturating_add(96))).saturating_add(if self.gated_memory{t.saturating_mul(l).saturating_mul(d.saturating_mul(8).saturating_add(96))}else{0}).saturating_add(if self.normalized_recurrent{t.saturating_mul(l).saturating_mul(d.saturating_mul(4).saturating_add(96))}else{0}).saturating_add(if self.attention_heads>0{t.saturating_mul(2).saturating_mul(d.saturating_mul(24).saturating_add((self.attention_heads as u64).saturating_mul(8)).saturating_add(192)).saturating_add(t.saturating_mul(d).saturating_mul(8)).saturating_add(d.saturating_mul(64))}else{0})}else{l.saturating_mul(d).saturating_mul(16).saturating_add(t.saturating_mul(d).saturating_mul(32)).saturating_add(t.saturating_mul(self.attention_heads as u64).saturating_mul(4)).saturating_add(d.saturating_mul(64))};let reside=packed.saturating_add(context_memory).saturating_add((v as u64).saturating_mul(24)).saturating_add((self.structural_role_classes as u64).saturating_mul(180)).saturating_add(if training&&self.adaptive_optimizer{adaptive_optimizer::extent(n)}else{0});if reside>memory{return Err(format!("E_RESOURCE: causal sequence requires {reside} bytes"));}let operations=cost(self,v,1,training);if operations>work{return Err(format!("E_RESOURCE: causal sequence requires {operations} work units per context"));}Ok(n)}
}
// A retained detached causal prefix contributes current exact projection
// work and key/value gradients. Never charge only the latest chunk or treat
// the preceding original source as absent at a renewable quantum boundary.
fn detached_attention_work(cfg:&Config,prior:usize,steps:usize)->u64{if cfg.attention_heads==0||steps==0{return 0;}let d=cfg.width as u64;let prior=prior as u64;let steps=steps as u64;let square=d.saturating_mul(d);prior.saturating_mul(square).saturating_mul(8).saturating_add(prior.saturating_mul(steps).saturating_mul(d.saturating_mul(4).saturating_add(cfg.attention_heads as u64))).saturating_mul(4)}
fn merge_row(row:&mut Vec<usize>,a:usize,b:usize,new:usize){let mut k=0;let mut r=0;while r<row.len(){if r+1<row.len()&&row[r]==a&&row[r+1]==b{row[k]=new;r+=2;}else{row[k]=row[r];r+=1;}k+=1;}row.truncate(k);}
fn vocab_scan(rows:&[Example],limit:usize,work:&mut u64,c:&AtomicBool)->Result<(Vec<Vec<u8>>,Vec<(usize,usize)>)>{
 let mut pieces=(0..256).map(|i|vec![i as u8]).chain([vec![],vec![]]).collect::<Vec<_>>();let mut merges=vec![];let language_weights=indexed_vocabulary::language_weights(rows);let mut tokenized=rows.iter().map(|r|(language_weights[&r.language],r.text.bytes().map(usize::from).collect::<Vec<_>>())).collect::<Vec<_>>();
 while pieces.len()<limit{cancelled(c)?;let mut counts=BTreeMap::<(usize,usize),(usize,u128)>::new();for(weight,row)in &tokenized{for pair in row.windows(2){if *work==0{return Err("E_RESOURCE: complete original scan vocabulary acquisition needs renewed source work; partial vocabulary not frozen".into());}*work-=1;if pieces[pair[0]].len()+pieces[pair[1]].len()<=32{let entry=counts.entry((pair[0],pair[1])).or_default();entry.0+=1;entry.1+=*weight as u128;}}}
 let Some(((a,b),_))=counts.into_iter().filter(|(_,count)|count.0>=2).max_by(|(a,x),(b,y)|x.1.cmp(&y.1).then(b.cmp(a)))else{break;};let id=pieces.len();let mut p=pieces[a].clone();p.extend(&pieces[b]);pieces.push(p);merges.push((a,b));for(_,row)in &mut tokenized{merge_row(row,a,b,id);}}
 Ok((pieces,merges))
}
fn vocab(rows:&[Example],limit:usize,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<Vec<u8>>,Vec<(usize,usize)>)>{
 if let Some(result)=indexed_vocabulary::acquire(rows,limit,work,memory,c)?{return Ok(result);}
 vocab_scan(rows,limit,work,c)
}
struct Attention{q:Vec<f32>,k:Vec<Vec<f32>>,v:Vec<Vec<f32>>,mix:Vec<f32>,prob:Vec<Vec<f32>>,output:Vec<f32>}
impl Checkpoint{
 fn encoder(&self,max_bytes:usize,memory:u64,work:u64,training:bool)->indexed_tokenizer::Encoder<'_>{
   let reserve=indexed_tokenizer::Encoder::estimate(self.merges.len(),max_bytes);
   let admitted=reserve<=memory/8&&self.config.check_storage(self.pieces.len(),memory.saturating_sub(reserve).saturating_sub(self.quantized.as_ref().map(mixed_precision::extra_resident).unwrap_or(0)).saturating_sub(self.context_adapter.as_ref().map(context_adapter::Adapter::resident_bytes).unwrap_or(0)).saturating_sub(self.expert_resident()),work,training,self.quantized.is_some()).is_ok();
   indexed_tokenizer::Encoder::new(&self.merges,max_bytes,admitted)
 }
 fn valid(&self,memory:u64,work:u64,train:bool)->Result<()> {if (self.structural_subspan_features||self.structural_context_features)&&self.config.structural_role_classes==0{return Err("E_INTEGRITY: structural subspan representation without native roles".into());}if self.training_carry_evidence.as_ref().is_some_and(|e|!e.valid(self.updates)){return Err("E_INTEGRITY: native original training forward-carry provenance".into());}if self.context_expert.as_ref().is_some_and(|e|train||!e.valid(self)){return Err("E_INTEGRITY: frozen original sparse context expert".into());}if let Some(r)=&self.source_initialization_receipt{if r["schema"]!="asterion.control.native-original-semantic-initialization/1"||r["actualInitialFitSourceDigest"].as_str().is_none_or(|v|v.len()!=64||!v.bytes().all(|b|b.is_ascii_hexdigit()))||r["actualObservedFitTargets"].as_u64().unwrap_or(0)==0||r["actualOriginalSourceEmbeddingRowsInitialized"].as_u64().is_none_or(|v|v>self.pieces.len()as u64)||r["externalModelUsed"]!=false||r["independentEvaluationSourceConsulted"]!=false||r["generalLanguageCompetencyEstablished"]!=false{return Err("E_INTEGRITY: exact native source semantic initialization receipt".into());}}if self.context_adapter.as_ref().is_some_and(|a|train||!a.valid(self.config.width)){return Err("E_SCOPE: context adapter requires frozen-base selective evolution, not legacy full-model fitting".into());}if self.role_labels.len()!=self.config.structural_role_classes||self.role_labels.windows(2).any(|x|x[0]>=x[1])||self.role_labels.iter().any(|r|r.is_empty()||r.len()>160)||!self.structural_training_loss.is_finite()||self.structural_training_loss<0.{return Err("E_INTEGRITY: original structural role inventory".into());}if !self.config.adaptive_optimizer&&self.optimizer_state.is_some()||self.config.adaptive_optimizer&&train&&self.optimizer_state.is_none(){return Err("E_INTEGRITY: native adaptive optimizer architecture".into());}if let Some(state)=&self.optimizer_state{if !state.valid(self.parameter_count()){return Err("E_INTEGRITY: native adaptive optimizer history".into());}}if let Some(cursor)=&self.fit_cursor{if cursor.epoch>=cursor.epochs||cursor.source_digest.len()!=64||cursor.source_context_curriculum.as_ref().is_some_and(|p|!p.valid(&cursor.source_digest)||cursor.original_language_target_counts.is_none())||cursor.original_context_divergence.as_ref().is_some_and(|p|!p.valid(&cursor.source_digest,self.pieces.len()))||cursor.renewable_context_divergence.as_ref().is_some_and(|p|!p.valid(&cursor.source_digest,self.pieces.len(),cursor.epoch,cursor.row)||cursor.next_token>0&&!p.covers_current(cursor.epoch,cursor.row))||cursor.renewable_context_divergence.is_some()&&cursor.original_context_divergence.is_some()||cursor.state_weights_revision.is_some_and(|r|r>self.updates)||cursor.rebase_token.is_some_and(|at|at>cursor.next_token||cursor.next_token==0||cursor.state_weights_revision!=Some(self.updates))||!cursor.learning_rate.is_finite()||cursor.learning_rate<=0.||!cursor.selective_target_probability.is_finite()||!(0.0..=1.0).contains(&cursor.selective_target_probability)||cursor.selective_target_probability>0.&&cursor.selective_target_probability<0.90||cursor.recurrent_state.len()!=self.config.depth||cursor.recurrent_state.iter().any(|r|r.len()!=self.config.width||r.iter().any(|v|!v.is_finite()||v.abs()>1.))||cursor.attention_history.as_ref().is_some_and(|h|h.len()>self.config.context.saturating_sub(1)||cursor.next_token==0&&!h.is_empty()||self.config.attention_heads==0&&!h.is_empty()||h.iter().any(|r|r.len()!=self.config.width||r.iter().any(|v|!v.is_finite()||v.abs()>1.))){return Err("E_INTEGRITY: sequence fit cursor".into());}}let available=memory.saturating_sub(self.quantized.as_ref().map(mixed_precision::extra_resident).unwrap_or(0)).saturating_sub(self.context_adapter.as_ref().map(context_adapter::Adapter::resident_bytes).unwrap_or(0)).saturating_sub(self.expert_resident());
 let adaptive=train&&self.quantized.is_none()&&self.fit_cursor.as_ref().is_none_or(|cursor|cursor.adaptive_training_span);
 let n=if adaptive{self.config.check_adaptive_fit(self.pieces.len(),available,work,self.fit_cursor.as_ref().and_then(|c|c.attention_history.as_ref()).map_or(0,Vec::len))?}else{self.config.check_storage(self.pieces.len(),available,work,train,self.quantized.is_some())?};if (self.quantized.as_ref().is_some_and(|q|train||!self.weights.is_empty()||q.values.len()!=n||q.scales.len()!=(n+BLOCK-1)/BLOCK||q.scales.iter().any(|x|!x.is_finite()||*x<=0.)||!mixed_precision::valid_exact_blocks(q,n))||self.quantized.is_none()&&(self.weights.len()!=n||self.weights.iter().any(|w|!w.is_finite())))||self.pieces.len()!=BASE+self.merges.len()||self.source_digest.len()!=64||!self.training_loss.is_finite(){return Err("E_INTEGRITY: sequence checkpoint".into());}for i in 0..BASE{if self.pieces[i]!=(if i<256{vec![i as u8]}else{vec![]}){return Err("E_INTEGRITY: byte vocabulary".into());}}for(i,&(a,b))in self.merges.iter().enumerate(){let id=BASE+i;if a>=id||b>=id||a==BOS||a==EOS||b==BOS||b==EOS||self.pieces[id]!=[self.pieces[a].as_slice(),self.pieces[b].as_slice()].concat()||self.pieces[id].len()>32{return Err("E_INTEGRITY: learned merge vocabulary".into());}}Ok(())}
 fn layer(&self,l:usize)->usize{self.pieces.len()*self.config.width+l*self.config.layer_coefficients()}
 fn parameter_count(&self)->usize{self.quantized.as_ref().map(|q|q.values.len()).unwrap_or(self.weights.len())}
 fn weight(&self,i:usize)->f32{if let Some(q)=&self.quantized{if q.exact_blocks.is_empty(){f32::from(q.values[i])*q.scales[i/BLOCK]}else{q.exact_blocks.get(&(i/BLOCK)).map(|b|b[i%BLOCK]).unwrap_or_else(||f32::from(q.values[i])*q.scales[i/BLOCK])}}else{self.weights[i]}}
 fn bias(&self)->usize{self.parameter_count()-self.pieces.len()}
 fn dot_weights(&self,o:usize,x:&[f32])->f32{if let Some(q)=&self.quantized{let end=o+x.len();let mut at=o;let mut total=0.;while at<end{let next=((at/BLOCK+1)*BLOCK).min(end);let block=at/BLOCK;let weights=q.exact_blocks.get(&block);total+=if let Some(values)=weights{numerics::dot(&values[at%BLOCK..at%BLOCK+next-at],&x[at-o..next-o])}else{numerics::dot_i8(&q.values[at..next],&x[at-o..next-o])*q.scales[block]};at=next;}total}else{numerics::dot(&self.weights[o..o+x.len()],x)}}

 fn attention_offset(&self)->usize{self.layer(self.config.depth)}
 fn transform(&self,o:usize,x:&[f32])->Vec<f32>{let d=self.config.width;(0..d).map(|i|self.dot_weights(o+i*d,x)).collect()}
 fn attention(&self,top:&[Vec<f32>])->Attention{let d=self.config.width;let heads=self.config.attention_heads;let mut result=Attention{q:vec![],k:vec![],v:vec![],mix:vec![],prob:vec![],output:top.last().unwrap().clone()};if heads==0{return result;}let o=self.attention_offset();result.q=self.transform(o,top.last().unwrap());result.k=top.iter().map(|x|self.transform(o+d*d,x)).collect();result.v=top.iter().map(|x|self.transform(o+2*d*d,x)).collect();result.mix=vec![0.;d];let dim=d/heads;let scale=(dim as f32).sqrt();for h in 0..heads{let start=h*dim;let end=start+dim;let mut p=result.k.iter().map(|k|result.q[start..end].iter().zip(&k[start..end]).map(|(a,b)|a*b).sum::<f32>()/scale).collect::<Vec<_>>();let max=p.iter().copied().fold(f32::NEG_INFINITY,f32::max);let z=p.iter_mut().map(|x|{*x=(*x-max).exp();*x}).sum::<f32>();for x in &mut p{*x/=z;}for(i,&a)in p.iter().enumerate(){for j in start..end{result.mix[j]+=a*result.v[i][j];}}result.prob.push(p);}for (y,v) in result.output.iter_mut().zip(self.transform(o+3*d*d,&result.mix)){*y+=v;}result}
 fn backward_transform<G:Sink+?Sized>(&self,o:usize,x:&[f32],dy:&[f32],grad:&mut G)->Vec<f32>{let d=self.config.width;let mut dx=vec![0.;d];for i in 0..d{let start=o+i*d;numerics::axpy(grad.range_mut(start,d),x,dy[i]);numerics::axpy(&mut dx,&self.weights[start..start+d],dy[i]);}dx}
 #[cfg(test)]
 fn backward_attention(&self,a:&Attention,top:&[Vec<f32>],dy:&[f32],grad:&mut[f32],future:&mut[Vec<f32>]){let d=self.config.width;let heads=self.config.attention_heads;let t=top.len()-1;for j in 0..d{future[t][j]+=dy[j];}if heads==0{return;}let o=self.attention_offset();let dm=self.backward_transform(o+3*d*d,&a.mix,dy,grad);let mut dq=vec![0.;d];let mut dk=vec![vec![0.;d];top.len()];let mut dv=dk.clone();let dim=d/heads;let scale=(dim as f32).sqrt();for h in 0..heads{let start=h*dim;let end=start+dim;let p=&a.prob[h];let da=a.v.iter().map(|v|dm[start..end].iter().zip(&v[start..end]).map(|(a,b)|a*b).sum::<f32>()).collect::<Vec<_>>();let avg=p.iter().zip(&da).map(|(x,y)|x*y).sum::<f32>();for i in 0..top.len(){let ds=p[i]*(da[i]-avg)/scale;for j in start..end{dq[j]+=ds*a.k[i][j];dk[i][j]+=ds*a.q[j];dv[i][j]+=p[i]*dm[j];}}}let dx=self.backward_transform(o,&top[t],&dq,grad);for j in 0..d{future[t][j]+=dx[j];}for i in 0..top.len(){let x=self.backward_transform(o+d*d,&top[i],&dk[i],grad);let y=self.backward_transform(o+2*d*d,&top[i],&dv[i],grad);for j in 0..d{future[i][j]+=x[j]+y[j];}}}
 fn step(&self,id:usize,prev:&[Vec<f32>])->Vec<Vec<f32>>{self.step_with_trace(id,prev,None)}
 fn step_with_trace(&self,id:usize,prev:&[Vec<f32>],mut trace:Option<&mut Vec<recurrent_memory::Trace>>)->Vec<Vec<f32>>{
   let d=self.config.width;let mut levels=Vec::with_capacity(self.config.depth);let mut x=(id*d..(id+1)*d).map(|i|self.weight(i)).collect::<Vec<_>>();
   for(l,h)in prev.iter().enumerate(){let o=self.layer(l);let gate_offset=o+2*d*d+d;let mut y=vec![0.;d];
     let mut saved=if (self.config.gated_memory||self.config.normalized_recurrent)&&trace.is_some(){Some(recurrent_memory::Trace{candidate:Vec::with_capacity(d),gate:Vec::with_capacity(if self.config.gated_memory{d}else{0}),normalized_logits:Vec::new(),inverse_rms:1.})}else{None};
     let raw=|i:usize|self.weight(o+2*d*d+i)+self.dot_weights(o+i*d,&x)+self.dot_weights(o+d*d+i*d,h);
     let mut normalized=Vec::new();
     if self.config.normalized_recurrent{normalized=(0..d).map(|i|raw(i)).collect();let inverse=recurrent_memory::normalize_logits(&mut normalized);if let Some(record)=saved.as_mut(){record.inverse_rms=inverse;record.normalized_logits=normalized.clone();}}
     for i in 0..d{let candidate=if self.config.normalized_recurrent{normalized[i].tanh()}else{raw(i).tanh()};
       if self.config.gated_memory{let(value,gate)=recurrent_memory::forward(candidate,x[i],h[i],self.weight(gate_offset+i),self.weight(gate_offset+d+i),self.weight(gate_offset+2*d+i));y[i]=value;
         if let Some(record)=saved.as_mut(){record.candidate.push(candidate);record.gate.push(gate);}
       }else{y[i]=candidate;if let Some(record)=saved.as_mut(){record.candidate.push(candidate);}}
     }
     if let (Some(dst),Some(record))=(trace.as_deref_mut(),saved){dst.push(record);}
     levels.push(y.clone());x=y;
   }levels
 }
 /// The same recurrent derivative is used for causal generation learning and
 /// observed bidirectional source representation learning. Normalization is
 /// not an inference-only transformation or a detached derivative.
 fn backward_recurrent_layer<G:Sink+?Sized>(&self,l:usize,x:&[f32],prev:&[f32],state:&[f32],dy:&[f32],trace:Option<&recurrent_memory::Trace>,grad:&mut G)->Result<(Vec<f32>,Vec<f32>)>{
   let d=self.config.width;let o=self.layer(l);let mut dx=vec![0.;d];let mut dh=vec![0.;d];let mut logits_derivative=vec![0.;d];
   for i in 0..d{let dz=if self.config.gated_memory{
     let gate=o+2*d*d+d;let trace=trace.ok_or("E_INTEGRITY: recurrent gate derivative trace missing")?;
     let rev=recurrent_memory::backward(dy[i],trace.candidate[i],trace.gate[i],x[i],prev[i],self.weights[gate+i],self.weights[gate+d+i]);
     grad.add(gate+i,rev.a);grad.add(gate+d+i,rev.b);grad.add(gate+2*d+i,rev.bias);dx[i]+=rev.input;dh[i]+=rev.previous;rev.candidate_logit
   }else{dy[i]*(1.-state[i]*state[i])};
     if self.config.normalized_recurrent{logits_derivative[i]=dz;}else{
       // Retain original arithmetic order for the unchanged predecessor.
       grad.add(o+2*d*d+i,dz);let xo=o+i*d;let ho=o+d*d+i*d;numerics::axpy(grad.range_mut(xo,d),x,dz);numerics::axpy(grad.range_mut(ho,d),prev,dz);numerics::axpy(&mut dx,&self.weights[xo..xo+d],dz);numerics::axpy(&mut dh,&self.weights[ho..ho+d],dz);
     }
   }
   if self.config.normalized_recurrent{let trace=trace.ok_or("E_INTEGRITY: normalized source recurrence derivative trace missing")?;recurrent_memory::normalize_backward(&mut logits_derivative,&trace.normalized_logits,trace.inverse_rms)?;
     for (i,dz) in logits_derivative.into_iter().enumerate(){grad.add(o+2*d*d+i,dz);let xo=o+i*d;let ho=o+d*d+i*d;numerics::axpy(grad.range_mut(xo,d),x,dz);numerics::axpy(grad.range_mut(ho,d),prev,dz);numerics::axpy(&mut dx,&self.weights[xo..xo+d],dz);numerics::axpy(&mut dh,&self.weights[ho..ho+d],dz);}
   }Ok((dx,dh))
 }
 fn probs(&self,h:&[f32])->Vec<f32>{self.output_probabilities(h)}
 fn initial(&self)->Vec<Vec<f32>>{vec![vec![0.;self.config.width];self.config.depth]}
 fn has_observed_context_learning(&self)->bool{self.training_carry_evidence.as_ref().is_some_and(consistent_prefix::Evidence::has_observed_context)}
 fn has_observed_role_context_learning(&self)->bool{self.structural_context_features&&self.training_carry_evidence.as_ref().is_some_and(consistent_prefix::Evidence::has_observed_role_context)}
 fn train_chunk(&mut self,ids:&[usize],target:&[usize],original_row_ids:&[usize],source_start:usize,original_target_start:usize,role_targets:&[Vec<structural_supervision::AlignedRole>],contextual_rivals:&[Vec<context_contrast::Rival>],learn_from:usize,learn_token_end:usize,lr:f32,selective_probability:f32,context_margin_head:bool,observed_context:bool,initial:&mut Vec<Vec<f32>>,history:&mut Vec<Vec<f32>>,c:&AtomicBool)->Result<TrainingChunkOutcome>{let d=self.config.width;let depth=self.config.depth;let mut states=vec![initial.clone()];let mut memory_traces=Vec::new();for &id in ids{cancelled(c)?;
 if self.config.gated_memory||self.config.normalized_recurrent{let mut step_trace=Vec::with_capacity(depth);states.push(self.step_with_trace(id,states.last().unwrap(),Some(&mut step_trace)));memory_traces.push(step_trace);}
 else{states.push(self.step(id,states.last().unwrap()));}}
 let mut recurrent_activation=vec![RecurrentActivationProfile::default();depth];
 for (position,levels) in states.iter().skip(1).enumerate(){for(l,level)in levels.iter().enumerate(){let candidate=memory_traces.get(position).and_then(|row|row.get(l)).map_or(level.as_slice(),|trace|trace.candidate.as_slice());recurrent_activation[l].observe(candidate);}}
 let keep=self.config.context.saturating_sub(1);let mut tops=if self.config.attention_heads>0{history[history.len().saturating_sub(keep)..].to_vec()}else{Vec::new()};let detached_prefix=tops.len();tops.extend(states[1..].iter().map(|s|s[depth-1].clone()));let mut projections=training_attention::Projections::new(self,&tops,c)?;let mut future=vec![vec![0.;d];ids.len()];// Only allocate dense update state when actual target deficiency is
 // observed. A fully acquired selective chunk does not allocate or sweep
 // a model-sized zero gradient just to preserve unchanged weights.
 let gradient_steps=observed_context_learning::extra(self,original_row_ids,source_start,ids.len(),learn_from,original_target_start,role_targets,contextual_rivals,context_margin_head,observed_context).2;
 let mut observed=observed_context_learning::Fit::new(self,original_row_ids,source_start,ids.len(),learn_from,original_target_start,role_targets,observed_context,c)?;let mut gradient:Option<gradient_storage::Buffer>=None;let mut carry=self.initial();let mut loss=0.;let mut role_loss=0.;let mut role_supervised=0usize;let mut role_subspan_supervised=0usize;let mut role_adjusted=0usize;let mut contextual_rival_updates=0u64;let mut contextual_ablation_updates=0u64;let mut contextual_decoder_margin_updates=0u64;let mut adjusted=0usize;let mut reverse_steps_skipped=0usize;for t in (0..ids.len()).rev(){cancelled(c)?;if t>=learn_from{let position=detached_prefix+t;let a=projections.query(self,&tops[position],position);let top=&a.output;let mut dy=vec![0.;d];let mut changed=false;if t<learn_token_end{let output=self.exact_target(top,target[t]);let confidence=output.confidence;loss-=f64::from(confidence.max(1e-20).ln());let update_token=selective_probability==0.||confidence<selective_probability;
 if update_token{let grad=gradient.get_or_insert_with(||gradient_storage::Buffer::new(self.weights.len(),self.pieces.len(),d,gradient_steps,self.config.factored_output));adjusted+=1;dy=self.exact_target_backward(top,target[t],output,grad);changed=true;
 }
 // Learn the observed contextual preference relative to the same actual
 // shared lexical suffix without its earlier context. Detach that exact
 // current-weight baseline rather than worsening ordinary lexical meaning.
 if let Some(rivals)=contextual_rivals.get(t).filter(|r|!r.is_empty()){
  let shared=rivals[0].shared_original_history;
  if update_token||shared>0{
   let baseline=if shared>0{if rivals.iter().any(|r|r.shared_original_history!=shared){return Err("E_INTEGRITY: divergent original shared suffix identity".into());}
    Some(context_contrast::actual_shared_suffix_output(self,original_row_ids,source_start+t,shared,c)?)
   }else{None};
   let full=contrast_head::Head::new(self,top,target[t],rivals,c)?;
   let detached=baseline.as_ref().map(|h|contrast_head::Head::new(self,h,target[t],rivals,c)).transpose()?;
   let reference_true=detached.as_ref().map(|h|h.confidence(target[t]));let mut head_rivals=Vec::new();
   for rival in rivals{
    let p=full.confidence(rival.target);
    let relative=if let Some(h)=&detached{
     let reference_rival=h.confidence(rival.target);
     let conditional_log_odds=confidence.max(1e-20).ln()-p.max(1e-20).ln();
     let detached_lexical_log_odds=reference_true.unwrap().max(1e-20).ln()-reference_rival.max(1e-20).ln();
     let margin=(conditional_log_odds-detached_lexical_log_odds).clamp(-40.,40.);
     0.25*rival.weight/(1.+margin.exp())
    }else{0.25*rival.weight*p/(p+confidence).max(1e-20)};
    if !relative.is_finite(){return Err("E_NUMERIC: original contextual divergence gradient".into());}
    if relative>0.{let nonzero=full.hidden_difference(target[t],rival.target,relative,&mut dy);
     let head=context_margin_head&&baseline.as_deref().is_some_and(|h|h!=top.as_slice());
     if nonzero||shared==0||head{
      if !changed{gradient.get_or_insert_with(||gradient_storage::Buffer::new(self.weights.len(),self.pieces.len(),d,gradient_steps,self.config.factored_output));changed=true;
       // A confident causal target may still have a real contextual
       // deficiency. Count actual adjusted targets once, not each rival.
       if !update_token{adjusted+=1;}
      }
      if head{head_rivals.push((rival.target,relative));contextual_decoder_margin_updates=contextual_decoder_margin_updates.saturating_add(1);}
      contextual_rival_updates=contextual_rival_updates.saturating_add(1);contextual_ablation_updates=contextual_ablation_updates.saturating_add(u64::from(shared>0));
     }
    }
   }
   if !head_rivals.is_empty(){let h=detached.as_ref().ok_or("E_INTEGRITY: original context margin ablation missing")?;let grad=gradient.as_mut().ok_or("E_INTEGRITY: original native contextual gradient missing")?;full.paired_backward(h,target[t],&head_rivals,grad);}
  }
 }
 if let Some(aux)=observed.mask(self,original_row_ids,source_start+t+1,top,target[t],confidence)?{
  if !changed{gradient.get_or_insert_with(||gradient_storage::Buffer::new(self.weights.len(),self.pieces.len(),d,gradient_steps,self.config.factored_output));changed=true;}
  for(j,g)in aux.into_iter().enumerate(){dy[j]+=g;}
 }
 }
 for role in role_targets.get(t).into_iter().flatten(){let base=self.exact_role_representation(top,&role.subspan,&original_row_ids[role.following.clone()]);let right=if observed_context&&self.structural_context_features{observed.right(self,original_row_ids,source_start+t)}else{None};let right_available=right.is_some();let representation=observed_context_learning::merge_right(base,right);let p=self.role_probabilities(&representation);let score=p[role.label];role_loss-=f64::from(score.max(1e-20).ln());role_supervised+=1;role_subspan_supervised+=usize::from(!role.subspan.is_empty());
  if selective_probability==0.||score<selective_probability{let grad=gradient.get_or_insert_with(||gradient_storage::Buffer::new(self.weights.len(),self.pieces.len(),d,gradient_steps,self.config.factored_output));role_adjusted+=1;let aux=self.role_backward(&representation,role.label,p,grad);self.role_subspan_backward(&role.subspan,&aux,grad);if right_available{observed.derivative(self,original_row_ids,source_start+t,&aux,1.);observed.role_targets+=1;}for(out,change)in dy.iter_mut().zip(aux){*out+=change;}changed=true;}
 }
 if changed{let grad=gradient.as_mut().expect("native actual gradient initialized");projections.accumulate(self,&a,&tops[position],position,&dy,grad,&mut future[t]);}}let Some(grad)=gradient.as_mut()else{reverse_steps_skipped+=1;continue;};let position=detached_prefix+t;projections.finish_position(self,&tops[position],position,grad,&mut future[t]);for j in 0..d{carry[depth-1][j]+=future[t][j];}if carry.iter().flatten().all(|v|*v==0.){reverse_steps_skipped+=1;continue;}for l in (0..depth).rev(){let state=&states[t+1][l];let prev=&states[t][l];let x=if l==0{&self.weights[ids[t]*d..(ids[t]+1)*d]}else{&states[t+1][l-1]};let trace=memory_traces.get(t).and_then(|row|row.get(l));let (dx,dh)=self.backward_recurrent_layer(l,x,prev,state,&carry[l],trace,grad)?;carry[l]=dh;if l==0{for j in 0..d{grad.add(ids[t]*d+j,dx[j]);}}else{for j in 0..d{carry[l-1][j]+=dx[j];}}}}let supervised=learn_token_end.saturating_sub(learn_from);let observed_context_targets=observed.masks;let observed_context_derivative_targets=observed.mask_derivatives;let observed_context_role_targets=observed.role_targets;let observed_context_loss=observed.mask_loss;let mut observed_context_reverse_steps=0u64;
 if let Some(mut grad)=gradient{observed_context_reverse_steps=observed.backward(self,original_row_ids,&mut grad,c)?;for i in (0..detached_prefix).rev(){cancelled(c)?;let mut detached_gradient=vec![0.;d];projections.finish_position(self,&tops[i],i,&mut grad,&mut detached_gradient);}let norm=grad.squared_norm().sqrt();let clip=1.0f64.min(5.*supervised.max(1)as f64/norm.max(1e-12))as f32;if self.config.adaptive_optimizer{let state=self.optimizer_state.as_mut().ok_or("E_INTEGRITY: native optimizer history missing")?;adaptive_optimizer::apply(grad,&mut self.weights,state,clip/(supervised.max(1)as f32),lr)?;}else{let scale=lr/(supervised.max(1)as f32)*clip;grad.apply(&mut self.weights,scale);}self.tokens+=adjusted as u64;self.updates+=1;}if self.config.attention_heads>0{*history=tops[tops.len().saturating_sub(keep)..].to_vec();}else{history.clear();}*initial=states.pop().unwrap();Ok(TrainingChunkOutcome{recurrent_activation,loss,supervised,adjusted,reverse_steps_skipped,role_supervised,role_adjusted,role_loss,role_subspan_supervised,contextual_rival_updates,contextual_ablation_updates,contextual_decoder_margin_updates,observed_context_targets,observed_context_derivative_targets,observed_context_reverse_steps,observed_context_role_targets,observed_context_loss})}
}
fn digest_rows(rows:&[Example])->String{use sha2::{Digest,Sha256};let mut b=Sha256::new();for r in rows{for v in [&r.source,&r.record,&r.language,&r.prefix,&r.text]{b.update((v.len()as u64).to_le_bytes());b.update(v.as_bytes());}if !r.structural_roles.is_empty(){b.update(u64::MAX.to_le_bytes());b.update((r.structural_roles.len() as u64).to_le_bytes());for x in &r.structural_roles{b.update((x.byte_start as u64).to_le_bytes());b.update((x.byte_end as u64).to_le_bytes());for v in [&x.original_text,&x.role]{b.update((v.len()as u64).to_le_bytes());b.update(v.as_bytes());}}}if !r.context_kind.is_empty(){b.update((u64::MAX-1).to_le_bytes());b.update((r.context_kind.len()as u64).to_le_bytes());b.update(r.context_kind.as_bytes());}}format!("{:x}",b.finalize())}
fn pin(m:&Checkpoint)->Result<String>{use sha2::{Digest,Sha256};use std::io::Write;struct Sink(Sha256);impl Write for Sink{fn write(&mut self,b:&[u8])->std::io::Result<usize>{self.0.update(b);Ok(b.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}let mut sink=Sink(Sha256::new());serde_json::to_writer(&mut sink,m).map_err(|e|e.to_string())?;Ok(format!("{:x}",sink.0.finalize()))}
fn checkpoint_format(m:&Checkpoint,quantize:bool)->&'static str{match(m.context_expert.is_some(),m.context_adapter.is_some(),quantize||m.quantized.is_some(),m.quantized.as_ref().is_some_and(|q|!q.exact_blocks.is_empty())){(true,true,false,_)=>"ASTSEQ01-context-adapter-expert-f32",(true,true,true,true)=>"ASTSEQ01-context-adapter-expert-mixed-int8-f32-block64",(true,true,true,false)=>"ASTSEQ01-context-adapter-expert-int8-block64",(true,false,false,_)=>"ASTSEQ01-context-expert-f32",(true,false,true,true)=>"ASTSEQ01-context-expert-mixed-int8-f32-block64",(true,false,true,false)=>"ASTSEQ01-context-expert-int8-block64",(false,true,false,_)=>"ASTSEQ01-context-f32",(false,true,true,true)=>"ASTSEQ01-context-mixed-int8-f32-block64",(false,true,true,false)=>"ASTSEQ01-context-int8-block64",(false,false,false,_)=>"ASTSEQ01-f32",(false,false,true,true)=>"ASTSEQ01-mixed-int8-f32-block64",(false,false,true,false)=>"ASTSEQ01-int8-block64"}}
fn pack_response(m:&Checkpoint,quantized:bool,memory:u64,c:&AtomicBool)->Result<(String,String)>{
 let n=m.parameter_count()as u64;let quantized=quantized||m.quantized.is_some();
 let extra=m.quantized.as_ref().map(mixed_precision::extra_resident).unwrap_or(0);
 let payload=if quantized{n.saturating_add(n.div_ceil(BLOCK as u64).saturating_mul(4)).saturating_add(extra)}else{n.saturating_mul(4)};
 let resident=if m.quantized.is_some(){n.saturating_add(n/16).saturating_add(4).saturating_add(extra)}else{n.saturating_mul(4)};
 let adapter_extent=m.context_adapter.as_ref().map(context_adapter::Adapter::resident_bytes).unwrap_or(0).saturating_add(m.expert_resident());
 // Count the exact borrowed header, including the detached causal history,
 // source receipts, role labels and adaptive optimizer. Never clone it into
 // a second owned checkpoint just to estimate or encode the response.
 let metadata=packed::metadata_extent(m,quantized,c)?;
 let envelope=payload.saturating_add(metadata).saturating_add(65).div_ceil(3).saturating_mul(4);
 let metadata_resident=metadata.saturating_mul(2);
 if envelope.saturating_mul(2).saturating_add(resident).saturating_add(adapter_extent).saturating_add(metadata_resident)>memory{return Err("E_RESOURCE: packed response including exact metadata and transport exceeds memory grant; use native streamed Write checkpoint".into());}
 let mut out=packed::Encoder::with_capacity(envelope)?;let sha=packed::write_checkpoint(m,&mut out,quantized,c)?;Ok((out.finish(),sha))
}
fn cost(cfg:&Config,v:usize,t:usize,train:bool)->u64{let d=cfg.width as u64;let l=cfg.depth as u64;let t=t as u64;let output_width=if cfg.factored_output{if train{cfg.output_group_extent(v)as u64}else{(v as u64).saturating_add(cfg.output_groups(v)as u64)}}else{v as u64};let square=d.saturating_mul(d);let base=output_width.saturating_mul(d).saturating_add((cfg.structural_role_classes as u64).saturating_mul(d)).saturating_add(l.saturating_mul(square).saturating_mul(2)).saturating_add(if cfg.gated_memory{l.saturating_mul(d).saturating_mul(12)}else{0}).saturating_add(if cfg.normalized_recurrent{l.saturating_mul(d).saturating_mul(12)}else{0}).saturating_mul(t);let attention=if cfg.attention_heads>0{if train{square.saturating_mul(8).saturating_mul(t).saturating_add(d.saturating_mul(4).saturating_add(cfg.attention_heads as u64).saturating_mul(t).saturating_mul(t.saturating_add(1)))}else{square.saturating_mul(4).saturating_add(d).saturating_mul(t).saturating_mul(t.saturating_add(1))}}else{0};base.saturating_add(attention).saturating_mul(if train{4}else{1}).saturating_add(if train&&cfg.factored_output{cfg.parameters(v).ok().map(|n|gradient_storage::update_extent(n,v,cfg.width,t as usize,true).saturating_mul(4)).unwrap_or(u64::MAX)}else{0}).saturating_add(if train&&cfg.adaptive_optimizer{cfg.parameters(v).ok().map(|n|adaptive_optimizer::work_extent(n,gradient_storage::update_extent(n,v,cfg.width,t as usize,cfg.factored_output))).unwrap_or(u64::MAX)}else{0})}

fn take_work(work:&mut u64,n:u64)->Result<()> {if *work<n{return Err(format!("E_RESOURCE: causal sequence needs {n} additional work units"));}*work-=n;Ok(())}
/// Actual native acquisition independent of JSON/packed transport. A host
/// session owns its immutable source rows and validated predecessor, retaining
/// exact native weights/cursor between renewable work intervals.
/// Account an actual incoming transport only while it is still resident.
/// Cached native and streamed-file fitting do not reserve a nonexistent
/// second full model. Legacy JSON transport has larger actual object
/// extent and is treated separately from packed FP32 bytes.
fn checkpoint_transport_resident(q:&Value)->u64{
 if let Some(s)=q["checkpointPacked"].as_str(){return s.len()as u64;}
 let checkpoint=&q["checkpoint"];if checkpoint.is_null(){return 0;}
 fn extent(v:&Value)->u64{let children=match v{
  Value::String(s)=>s.len()as u64,
  Value::Array(a)=>a.iter().map(extent).fold(0u64,u64::saturating_add),
  Value::Object(o)=>o.iter().map(|(k,v)|(k.len()as u64+48).saturating_add(extent(v))).fold(0u64,u64::saturating_add),
  _=>0
 };32u64.saturating_add(children)}
 extent(checkpoint)
}
fn source_resident_bytes(rows:&[Example])->u64{let text=rows.iter().map(|r|r.size()as u64).fold(0u64,u64::saturating_add);let roles=rows.iter().map(|r|r.structural_roles.len()as u64).fold(0u64,u64::saturating_add);text.saturating_mul(3).saturating_add((rows.len()as u64).saturating_mul(256)).saturating_add(roles.saturating_mul(128))}
fn fit_from_validated(q:&Value,rows:&[Example],prior:Option<Checkpoint>,mut work:u64,memory:u64,c:&AtomicBool,known_digest:Option<&str>)->Result<(Checkpoint,Value)>{
  for row in rows{structural_supervision::validate_row(row)?;}if rows.is_empty()||rows.iter().any(|r|r.source.is_empty()||r.text.is_empty()){return Err("E_INPUT: original source rows empty".into());}let source_resident=source_resident_bytes(rows);let Some(memory)=memory.checked_sub(source_resident).filter(|v|*v>0)else{return Err(format!("E_RESOURCE: original native source rows require {source_resident} resident bytes before model execution"));};let source_digest=known_digest.map(str::to_owned).unwrap_or_else(||digest_rows(rows));let epochs=q["epochs"].as_u64().unwrap_or(1);let lr=q["learningRate"].as_f64().unwrap_or(0.01)as f32;if epochs==0||!lr.is_finite()||lr<=0.||lr>0.1{return Err("E_INPUT: sequence fit hyperparameters".into());}
  let continuing=prior.as_ref().is_some_and(|m|m.fit_cursor.is_some()&&m.source_inventory_complete);let prior_balance=prior.as_ref().and_then(|m|m.fit_cursor.as_ref()).map(|cursor|cursor.original_language_target_counts.is_some());let balance=q["balanceOriginalLanguageContribution"].as_bool().unwrap_or(prior_balance.unwrap_or(true));if prior_balance.is_some_and(|v|v!=balance){return Err("E_REVISION: original language contribution policy changed during pending fit".into());}
  let mut m=if let Some(mut m)=prior{if let Some(cursor)=&m.fit_cursor{if cursor.source_digest!=source_digest{return Err("E_REVISION: pending fit requires same ordered source corpus".into());}}else if m.source_digest!=source_digest{m.source_digest=hash(format!("{}:{}",m.source_digest,source_digest).as_bytes());}m}else{let cfg:Config=serde_json::from_value(q["config"].clone()).map_err(|_|"E_INPUT: sequence config")?;if q["adaptiveContiguousTrainingSpan"].as_bool().unwrap_or(true){cfg.check_adaptive_fit(cfg.vocabulary,memory,work,0)?;}else{cfg.check(cfg.vocabulary,memory,work,true)?;}let reserve_step=cost(&cfg,cfg.vocabulary,1,true);let source_bytes=rows.iter().map(|r|r.text.len()as u64+r.prefix.len()as u64).fold(0u64,u64::saturating_add);let reserve_initialization=source_bytes.saturating_mul(96).saturating_add((cfg.vocabulary as u64).saturating_mul(cfg.width as u64).saturating_mul(4));let reserved=reserve_step.saturating_add(reserve_initialization);let Some(mut vocab_work)=work.checked_sub(reserved).filter(|n|*n>0)else{return Err(format!("E_RESOURCE: native source vocabulary and semantic initialization need work beyond {reserved}"));};let initial=vocab_work;let(pieces,merges)=vocab(rows,cfg.vocabulary,&mut vocab_work,memory,c)?;work-=initial-vocab_work;let n=if q["adaptiveContiguousTrainingSpan"].as_bool().unwrap_or(true){cfg.check_adaptive_fit(pieces.len(),memory,work,0)?}else{cfg.check(pieces.len(),memory,work,true)?};let labels=structural_supervision::vocabulary(rows,cfg.structural_role_classes)?;let mut rng=q["seed"].as_u64().unwrap_or(0x4153544552494f4e);let scale=1./(cfg.width as f32).sqrt();let mut weights=(0..n).map(|_|{rng=rng.wrapping_add(0x9e3779b97f4a7c15);let mut z=rng;z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);let z=z^(z>>31);((z>>40) as f32/(1u32<<24)as f32*2.-1.)*scale}).collect::<Vec<_>>();let end=weights.len();weights[end-pieces.len()..].fill(0.);if cfg.factored_output{let groups=cfg.output_groups(pieces.len());let role_start=end-pieces.len()-cfg.structural_role_classes*(cfg.width+1);weights[role_start-groups..role_start].fill(0.);}if cfg.structural_role_classes>0{let role_end=end-pieces.len();weights[role_end-cfg.structural_role_classes..role_end].fill(0.);}if cfg.gated_memory{let d=cfg.width;for l in 0..cfg.depth{let offset=pieces.len()*d+l*cfg.layer_coefficients()+2*d*d+d;weights[offset..offset+3*d].fill(0.);}}let initialized=source_semantic_initialization::initialize(&cfg,&pieces,&merges,&labels,rows,&mut weights,&source_digest,balance,memory,&mut work,c)?;Checkpoint{optimizer_state:cfg.adaptive_optimizer.then(||AdaptiveOptimizerState::new(n)),config:cfg,pieces,merges,weights,quantized:None,context_adapter:None,context_expert:None,updates:0,tokens:0,source_digest:source_digest.clone(),training_loss:0.,source_ids:BTreeSet::new(),source_text_digests:BTreeSet::new(),source_inventory_complete:true,fit_cursor:None,role_labels:labels,structural_target_tokens:0,structural_training_loss:0.,structural_subspan_features:false,structural_context_features:false,source_initialization_receipt:Some(initialized),training_carry_evidence:None}};
  let mut structural_growth=Value::Null;
  let requested_classes=q["config"]["structural_role_classes"].as_u64().and_then(|n|usize::try_from(n).ok()).unwrap_or(m.config.structural_role_classes);
  if requested_classes!=m.config.structural_role_classes{
   if continuing||m.fit_cursor.is_some(){return Err("E_REVISION: structural inventory cannot change during a pending original fit".into());}
   let requested:Config=serde_json::from_value(q["config"].clone()).map_err(|_|"E_INPUT: exact expanded native role configuration")?;
   let mut compatible=m.config.clone();compatible.structural_role_classes=requested_classes;
   if serde_json::to_value(&requested).map_err(|e|e.to_string())?!=serde_json::to_value(&compatible).map_err(|e|e.to_string())?{return Err("E_REVISION: requested structural expansion also changes unrelated architecture".into());}
   let labels=structural_supervision::expanded_vocabulary(&m,rows,requested_classes)?;
   structural_growth=structural_supervision::grow(&mut m,labels,memory,&mut work,c)?;
  }
  if !continuing&&m.fit_cursor.is_none()&&m.config.structural_role_classes>0&&rows.iter().any(|r|!r.structural_roles.is_empty()){m.structural_subspan_features=true;m.structural_context_features=true;}
  if m.config.structural_role_classes>0&&rows.iter().flat_map(|r|&r.structural_roles).any(|role|m.role_labels.binary_search(&role.role).is_err()){return Err("E_SCOPE: new original fitting role requires exact expanded union and reviewed physical extent".into());}
  if !continuing{for row in rows{m.source_ids.insert(hash(row.source.as_bytes()));m.source_text_digests.insert(hash(row.text.as_bytes()));if row.has_original_context(){m.source_text_digests.insert(hash(row.prefix.as_bytes()));}m.source_text_digests.insert(row.content_digest());}}
  let selective=q.get("selectiveTargetProbability").and_then(Value::as_f64).map(|p|p as f32).unwrap_or_else(||m.fit_cursor.as_ref().map(|c|c.selective_target_probability).unwrap_or(0.985));if !selective.is_finite()||selective!=0.&&!(0.90..=1.).contains(&selective){return Err("E_INPUT: selective target confidence threshold".into());}let prior_span=m.fit_cursor.as_ref().map(|cursor|cursor.adaptive_training_span);
  let adaptive_span=q["adaptiveContiguousTrainingSpan"].as_bool().unwrap_or(prior_span.unwrap_or(true));
  if prior_span.is_some_and(|p|p!=adaptive_span){return Err("E_REVISION: original contiguous training span policy changed during pending fit".into());}
  if !adaptive_span{m.config.check(m.pieces.len(),memory,work,true)?;}
  let prior_trust=m.optimizer_state.as_ref().is_some_and(AdaptiveOptimizerState::active_gradient_trust);
  let active_gradient_trust=q["adaptiveActiveGradientTrust"].as_bool().unwrap_or(prior_trust);
  if active_gradient_trust&&!m.config.adaptive_optimizer||prior_trust&&!active_gradient_trust||m.fit_cursor.is_some()&&prior_trust!=active_gradient_trust{return Err("E_REVISION: original active-gradient optimizer policy changed within numerical fit".into());}
  if active_gradient_trust&&!prior_trust{m.optimizer_state.as_mut().ok_or("E_INTEGRITY: active gradient optimizer state missing")?.upgrade_active_gradient_trust();}
  let prior_observed=m.fit_cursor.as_ref().map(|cursor|cursor.learns_observed_context);
  let observed_context=q["learnObservedBidirectionalContext"].as_bool().unwrap_or(prior_observed.unwrap_or(m.has_observed_context_learning()||m.has_observed_role_context_learning()));
  if prior_observed.is_some_and(|p|p!=observed_context)||m.has_observed_role_context_learning()&&!observed_context{return Err("E_REVISION: original learned observed-context objective changed during fitting".into());}
  if observed_context&&!adaptive_span{return Err("E_SCOPE: learned observed-context fitting requires the renewable physical span allocator".into());}
  let prior_curriculum=m.fit_cursor.as_ref().map(|cursor|cursor.source_context_curriculum.is_some());
  let curriculum=q["balanceOriginalSourceContextContribution"].as_bool().unwrap_or(prior_curriculum.unwrap_or(false));
  if prior_curriculum.is_some_and(|v|v!=curriculum)||curriculum&&(!balance||!adaptive_span){return Err("E_REVISION: original source-context contribution requires exact balanced adaptive fit policy".into());}
  // Legacy pending candidates retain their exact prior update schedule.
  // New reviewed studies may use a locally stable fit-only allocation.
  let prior_local_steps=m.fit_cursor.as_ref().map(|cursor|cursor.locally_stable_source_steps);
  let local_source_steps=q["locallyStableSourceLearningSteps"].as_bool().unwrap_or(prior_local_steps.unwrap_or(false));
  if prior_local_steps.is_some_and(|v|v!=local_source_steps)||local_source_steps&&(!balance||!adaptive_span){return Err("E_REVISION: local source learning-step allocation requires exact balanced adaptive fit policy".into());}
  // The actual gradient is already averaged over supervised observations.
  // A new reviewed fit can specify a per-update rate independent of the
  // maximum attention window. Resume preserves the exact original policy.
  let prior_rate_mode=m.fit_cursor.as_ref().map(|cursor|cursor.per_update_learning_rate);
  let per_update_learning_rate=q["perUpdateLearningRate"].as_bool().unwrap_or(prior_rate_mode.unwrap_or(false));
  if prior_rate_mode.is_some_and(|mode|mode!=per_update_learning_rate){return Err("E_REVISION: original learning-rate normalization policy changed during pending fit".into());}
  let mut cursor=m.fit_cursor.take().unwrap_or_else(||FitCursor{source_digest:source_digest.clone(),epochs,epoch:0,row:0,next_token:0,recurrent_state:m.initial(),attention_history:Some(Vec::new()),learning_rate:lr,selective_target_probability:selective,original_language_target_counts:None,source_context_curriculum:None,locally_stable_source_steps:local_source_steps,per_update_learning_rate,state_weights_revision:Some(m.updates),rebase_token:None,adaptive_training_span:adaptive_span,retains_differentiable_source_prefix:adaptive_span,learns_context_margin_decoder:adaptive_span,learns_observed_context:observed_context,original_context_divergence:None,renewable_context_divergence:Some(context_contrast::StreamPlan::new(&source_digest))});if cursor.source_digest!=source_digest||cursor.epochs!=epochs||cursor.learning_rate.to_bits()!=lr.to_bits()||cursor.selective_target_probability.to_bits()!=selective.to_bits(){return Err("E_REVISION: resume requires same corpus, epochs, learning rate and target selection policy".into());}
  let encoding_merges=m.merges.clone();let encoding_max=rows.iter().map(|r|r.text.len().max(r.prefix.len())).max().unwrap_or(0);
  let encoding_reserve=indexed_tokenizer::Encoder::estimate(encoding_merges.len(),encoding_max);
  let prior_context=cursor.attention_history.as_ref().map_or(0,Vec::len);
  let encoding_admitted=encoding_reserve<=memory/8&&(if adaptive_span{m.config.check_adaptive_fit(m.pieces.len(),memory.saturating_sub(encoding_reserve),work,prior_context)}else{m.config.check_storage(m.pieces.len(),memory.saturating_sub(encoding_reserve),work,true,false)}).is_ok();
  let encoder=indexed_tokenizer::Encoder::new(&encoding_merges,encoding_max,encoding_admitted);
  if curriculum&&cursor.source_context_curriculum.is_none(){cursor.source_context_curriculum=Some(source_curriculum::Plan::acquire(rows,&source_digest,&encoder,memory/8,&mut work,c)?);}
  if cursor.original_language_target_counts.is_none(){if let Some(plan)=&cursor.source_context_curriculum{cursor.original_language_target_counts=Some(plan.language_counts());}}
  if balance&&cursor.original_language_target_counts.is_none(){if let Some(receipt)=m.source_initialization_receipt.as_ref().filter(|r|r["actualInitialFitSourceDigest"]==source_digest&&r["actualLanguageBalancedSourcePrior"]==true){let counts:BTreeMap<String,u64>=serde_json::from_value(receipt["actualOriginalLanguageEncodedTargetCounts"].clone()).map_err(|_|"E_INTEGRITY: original initialization language target inventory")?;cursor.original_language_target_counts=Some(counts);}}
  if balance&&cursor.original_language_target_counts.is_none(){let mut counts=BTreeMap::<String,u64>::new();for row in rows{cancelled(c)?;take_work(&mut work,encoder.work_extent(row.text.len()))?;let n=encoder.encode(&row.text).len()as u64+u64::from(row.original_terminal_target());let count=counts.entry(row.language.clone()).or_default();*count=count.checked_add(n).ok_or("E_RESOURCE: native language target extent overflow")?;}cursor.original_language_target_counts=Some(counts);}
  let language_counts=cursor.original_language_target_counts.clone();let mut language_reference=language_counts.as_ref().filter(|counts|counts.len()>1).map(|counts|{let total=counts.values().copied().map(|n|n as f64).sum::<f64>();let average=total/counts.len()as f64;let rare=counts.values().copied().min().unwrap_or(1)as f64;average.min(rare*0.1/f64::from(lr))});let mut language_effective_steps=BTreeMap::<String,(u64,f64,u64,f64)>::new();let mut context_effective_steps=BTreeMap::<(String,String),(u64,f64,u64,f64)>::new();let mut observed_context_language=BTreeMap::<String,(u64,u64,u64,u64,u64,u64,f64)>::new();
  if language_counts.as_ref().is_some_and(|counts|counts.is_empty()||counts.values().any(|n|*n==0)||rows.iter().any(|row|!counts.contains_key(&row.language))){return Err("E_INTEGRITY: native original language target extent changed".into());}
  if let Some(plan)=&mut cursor.source_context_curriculum{plan.reconcile()?;let counts=language_counts.as_ref().ok_or("E_INTEGRITY: missing native language curriculum inventory")?;if !plan.matches_counts(counts){return Err("E_INTEGRITY: exact native source context exposure inventory changed".into());}if !local_source_steps{let reference=language_reference.unwrap_or_else(||counts.values().copied().sum::<u64>()as f64);language_reference=Some(plan.stable_reference(reference,counts,lr));}}
  let local_steps=if local_source_steps{
   let counts=language_counts.as_ref().ok_or("E_INTEGRITY: local source learning-step language extent absent")?;
   language_reference=None;
   Some(source_curriculum::LocalSteps::acquire(counts,cursor.source_context_curriculum.as_ref(),lr,memory/8,&mut work,c)?)
  }else{None};
  let context_extent=m.config.context;let rate_denominator=if cursor.per_update_learning_rate{1}else{context_extent};
  let step_for=|row:&Example,context_weight:f64|{
   if let Some(plan)=&local_steps{plan.step(language_counts.as_ref().expect("local steps require exact counts")[&row.language],context_weight,rate_denominator)}
   else{(if let(Some(reference),Some(counts))=(language_reference,&language_counts){f64::from(lr)*reference/counts[&row.language]as f64/rate_denominator as f64}else{f64::from(lr)/rate_denominator as f64})*context_weight}
  };
  if cursor.original_context_divergence.as_ref().is_some_and(|p|!p.valid_source_rows(rows.len()))||cursor.renewable_context_divergence.as_ref().is_some_and(|p|!p.valid_source_rows(rows.len())){return Err("E_INTEGRITY: original contextual divergence fitting row inventory changed".into());}
  let incoming_transport=checkpoint_transport_resident(q);
  let base_metadata_reservation=cursor.source_context_curriculum.as_ref().map_or(0,|p|p.resident_bytes().saturating_mul(4)).saturating_add(((m.source_ids.len()+m.source_text_digests.len())as u64).saturating_mul(128).saturating_add(m.role_labels.iter().map(|r|r.len()as u64+64).sum::<u64>()).saturating_add((encoding_max as u64).saturating_mul(64)).saturating_add(if m.structural_subspan_features{(m.config.width as u64).saturating_mul(4).saturating_add(192).saturating_mul(256)}else{0}).saturating_add(cursor.original_context_divergence.as_ref().map_or(0,|p|p.resident_bytes().saturating_mul(2))));
  let minimum=adaptive_fit_span::resident_extent(&m.config,m.pieces.len(),prior_context,1);
  let stream_limit=if cursor.renewable_context_divergence.is_some(){memory.saturating_sub(minimum).saturating_sub(context_contrast::ablated_resident(&m)).saturating_sub(incoming_transport).saturating_sub(base_metadata_reservation).saturating_sub(if encoding_admitted{encoding_reserve}else{0})/16}else{0};
  if let Some(plan)=&mut cursor.renewable_context_divergence{plan.trim_for_grant(stream_limit,&mut work,&m);}
  let stream_reserve=cursor.renewable_context_divergence.as_ref().map_or(0,|p|p.resident_bytes().max(stream_limit).saturating_mul(4).saturating_add(context_contrast::ablated_resident(&m)));
  let metadata_reservation=base_metadata_reservation.saturating_add(stream_reserve);
  let span_memory=memory.saturating_sub(incoming_transport).saturating_sub(if encoding_admitted{encoding_reserve}else{0}).saturating_sub(metadata_reservation);
  let mut max_actual_span=0usize;let mut extended_spans=0u64;let mut longest_differentiable_prefix=0usize;let mut extended_prefix_spans=0u64;let retained_prefix_policy=cursor.retains_differentiable_source_prefix;let context_margin_head=cursor.learns_context_margin_decoder;let mut forward_only_tokens=0u64;let mut minimum_next_memory=0u64;
  let initial_updates=m.updates;let continuous_attention_training=cursor.attention_history.is_some();let mut trained=0u64;let mut role_trained=0u64;let mut role_supervised=0u64;let mut role_subspan_supervised=0u64;let mut contextual_rival_updates=0u64;let mut contextual_ablation_updates=0u64;let mut contextual_decoder_margin_updates=0u64;let mut observed_context_targets=0u64;let mut observed_context_derivative_targets=0u64;let mut observed_context_reverse_steps=0u64;let mut observed_context_role_targets=0u64;let mut observed_context_loss=0f64;let mut role_total=0.;let mut supervised=0u64;let mut skipped_reverse_steps=0u64;let mut activation_profile=vec![RecurrentActivationProfile::default();m.config.depth];let mut consumed=0u64;let mut prefix_replayed=0u64;let mut prefix_rebases=0u64;let mut minimum_next_work=0u64;let mut total=0.;let mut exhausted=false; 'train:while cursor.epoch<cursor.epochs{while cursor.row<rows.len(){let row=&rows[cursor.row];cancelled(c)?;let encode_charge=encoder.work_extent(row.text.len()).saturating_add(encoder.work_extent(row.prefix.len()));if work<encode_charge{minimum_next_work=encode_charge.saturating_add(consistent_prefix::step_work(&m));exhausted=true;break 'train;}work-=encode_charge;let prefix=encoder.encode(&row.prefix);let prefix_targets=prefix.len();let ids=std::iter::once(BOS).chain(prefix).chain(encoder.encode(&row.text)).chain([EOS]).collect::<Vec<_>>();let roles=structural_supervision::align(&m,row,&ids,prefix_targets)?;let rivals=if let Some(plan)=&mut cursor.renewable_context_divergence{plan.row(&m,row,cursor.epoch,cursor.row,prefix_targets,&ids,stream_limit,&mut work,c)?}else if let Some(plan)=&cursor.original_context_divergence{plan.row(cursor.row,prefix_targets,&ids)?}else{vec![Vec::new();ids.len()-1]};if cursor.next_token>=ids.len()-1{return Err("E_INTEGRITY: resumed token position outside source row".into());}let context_weight=cursor.source_context_curriculum.as_ref().map_or(Ok(1.),|p|p.weight(row))?;let current_context_kind=source_curriculum::context_kind(row);while cursor.next_token<ids.len()-1{
    if adaptive_span{
      let projected_history=if m.config.attention_heads>0{(ids.len().saturating_sub(1)).min(m.config.context.saturating_sub(1))}else{0};
      let forward_extent=adaptive_fit_span::forward_resident_extent(&m.config,m.pieces.len(),projected_history);
      if forward_extent>span_memory{
       minimum_next_work=encode_charge.saturating_add(consistent_prefix::step_work(&m));minimum_next_memory=forward_extent.saturating_add(source_resident).saturating_add(incoming_transport).saturating_add(metadata_reservation).saturating_add(if encoding_admitted{encoding_reserve}else{0});exhausted=true;break 'train;
      }
    }
    let (fresh,replayed,started)=consistent_prefix::refresh(&m,&mut cursor,&ids,&mut work,c)?;
    prefix_replayed=prefix_replayed.saturating_add(replayed);prefix_rebases=prefix_rebases.saturating_add(if started{1}else{0});
    if !fresh{minimum_next_work=encode_charge.saturating_add(consistent_prefix::step_work(&m));exhausted=true;break 'train;}
    let start=cursor.next_token;let prior_context=cursor.attention_history.as_ref().map_or(0,Vec::len);
    // Prefix tokens too early to enter the next differentiable target
    // span only advance exact current-weight recurrent state. Charge that
    // actual forward computation, not a fictional gradient/update.
    let leading=prefix_targets.saturating_sub(start);
    let per_supervised_step=step_for(row,context_weight);
    let forward_only=if adaptive_span&&retained_prefix_policy&&leading>0{
      let first_target=start.saturating_add(leading);let tail=if first_target<ids.len()-1{
        let observed=observed_context_learning::extra(&m,&ids,start,leading+1,leading,prefix_targets+1,&roles[start..=first_target],&rivals[start..=first_target],context_margin_head,observed_context);
        let extra=structural_supervision::role_work(&m,&roles[start..=first_target]).saturating_add(context_contrast::fit_work(&m,&rivals[start..=first_target],context_margin_head)).saturating_add(observed.0);
        adaptive_fit_span::contextual_prefix_tail(&m.config,m.pieces.len(),prior_context,leading,per_supervised_step,consistent_prefix::step_work(&m),extra,span_memory.saturating_sub(context_contrast::additional_gradient_memory(&m,&rivals[start..=first_target],context_margin_head)).saturating_sub(observed.1),work)
      }else{0};leading-tail
    }else if adaptive_span{leading.saturating_sub(m.config.context.saturating_sub(1))}else{0};
    if forward_only>0{
      let step=consistent_prefix::step_work(&m);let available=(work/step).min(usize::MAX as u64)as usize;let count=forward_only.min(available).min(ids.len()-1-start);
      if count==0{minimum_next_work=encode_charge.saturating_add(step);exhausted=true;break 'train;}
      for &id in &ids[start..start+count]{cancelled(c)?;consistent_prefix::append_state(&m,&mut cursor,id);}
      work-=step.saturating_mul(count as u64);cursor.next_token=start+count;consumed+=count as u64;forward_only_tokens+=count as u64;continue;
    }
    let mut n=if adaptive_span{
      adaptive_fit_span::max_span(&m.config,m.pieces.len(),prior_context,ids.len()-1-start,leading,per_supervised_step,per_update_learning_rate,span_memory,work)
    }else{
      let mut end=start.saturating_add(m.config.context).min(ids.len()-1);while end>start&&work<cost(&m.config,m.pieces.len(),end-start,true).saturating_add(detached_attention_work(&m.config,prior_context,end-start)){end=start+(end-start)/2;}end-start
    };
    let admitted_span=|n:usize|{
      let base=if adaptive_span{adaptive_fit_span::work_extent(&m.config,m.pieces.len(),prior_context,n)}else{cost(&m.config,m.pieces.len(),n,true).saturating_add(detached_attention_work(&m.config,prior_context,n))};
      let observed=observed_context_learning::extra(&m,&ids,start,n,leading.min(n),prefix_targets+1,&roles[start..start+n],&rivals[start..start+n],context_margin_head,observed_context);
      base.saturating_add(structural_supervision::role_work(&m,&roles[start..start+n])).saturating_add(context_contrast::fit_work(&m,&rivals[start..start+n],context_margin_head)).saturating_add(observed.0)<=work&&(!(context_margin_head||observed_context)||adaptive_fit_span::resident_extent(&m.config,m.pieces.len(),prior_context,n).saturating_add(context_contrast::additional_gradient_memory(&m,&rivals[start..start+n],context_margin_head)).saturating_add(observed.1)<=span_memory)
    };
    if retained_prefix_policy{
      // Halving a failed large span can discard the already affordable
      // first contextual target. Exact monotone admission finds the
      // largest real training interval under this grant instead.
      let mut low=0usize;let mut high=n;while low<high{let mid=low+(high-low+1)/2;if admitted_span(mid){low=mid;}else{high=mid-1;}}n=low;
    }else{while n>0&&!admitted_span(n){n/=2;}}
    if n==0{
      let observed=observed_context_learning::extra(&m,&ids,start,1,leading.min(1),prefix_targets+1,&roles[start..start+1],&rivals[start..start+1],context_margin_head,observed_context);
      minimum_next_work=encode_charge.saturating_add(structural_supervision::role_work(&m,&roles[start..start+1])).saturating_add(context_contrast::fit_work(&m,&rivals[start..start+1],context_margin_head)).saturating_add(if adaptive_span{adaptive_fit_span::work_extent(&m.config,m.pieces.len(),prior_context,1)}else{cost(&m.config,m.pieces.len(),1,true).saturating_add(detached_attention_work(&m.config,prior_context,1))}).saturating_add(observed.0);
      minimum_next_memory=if adaptive_span{adaptive_fit_span::resident_extent(&m.config,m.pieces.len(),prior_context,1).saturating_add(context_contrast::additional_gradient_memory(&m,&rivals[start..start+1],context_margin_head)).saturating_add(observed.1).saturating_add(source_resident).saturating_add(incoming_transport).saturating_add(metadata_reservation).saturating_add(if encoding_admitted{encoding_reserve}else{0})}else{0};exhausted=true;break 'train;
    }
    let end=start+n;let learn_from=leading.min(n);
    let charge=if adaptive_span&&learn_from==n{consistent_prefix::step_work(&m).saturating_mul(n as u64)}else if adaptive_span{adaptive_fit_span::work_extent(&m.config,m.pieces.len(),prior_context,n)}else{cost(&m.config,m.pieces.len(),n,true).saturating_add(detached_attention_work(&m.config,prior_context,n))};
    let observed=observed_context_learning::extra(&m,&ids,start,n,learn_from,prefix_targets+1,&roles[start..end],&rivals[start..end],context_margin_head,observed_context);
    let charge=charge.saturating_add(structural_supervision::role_work(&m,&roles[start..end])).saturating_add(context_contrast::fit_work(&m,&rivals[start..end],context_margin_head)).saturating_add(observed.0);
    if charge>work{return Err("E_RESOURCE: native causal span exceeded granted actual work".into());}work-=charge;
    if learn_from==n{for &id in &ids[start..end]{consistent_prefix::append_state(&m,&mut cursor,id);}forward_only_tokens+=n as u64;}else{
    max_actual_span=max_actual_span.max(n);if n>m.config.context{extended_spans+=1;}longest_differentiable_prefix=longest_differentiable_prefix.max(learn_from);if learn_from>=m.config.context{extended_prefix_spans+=1;}
    let mut legacy_history=Vec::new();let history=cursor.attention_history.as_mut().unwrap_or(&mut legacy_history);let learn_token_end=if !row.original_terminal_target()&&end==ids.len()-1{n-1}else{n};let supervised_chunk=learn_token_end.saturating_sub(learn_from);let update_normalizer=supervised_chunk.max(1);
    // Preserve target contribution relative to the original configured
    // context, rather than silently giving a long row fewer effective
    // updates per observed target. Existing pending fits keep their
    // exact prior numerical schedule.
    let effective_lr=if per_update_learning_rate{per_supervised_step as f32}else if adaptive_span{(per_supervised_step*update_normalizer as f64)as f32}else if let(Some(reference),Some(counts))=(language_reference,&language_counts){(f64::from(lr)*reference/counts[&row.language]as f64*update_normalizer as f64/m.config.context as f64)as f32}else{lr};
    if !effective_lr.is_finite()||effective_lr<=0.||effective_lr>0.100001{return Err("E_RESOURCE: balanced native language update step outside numeric range".into());}let metric=language_effective_steps.entry(row.language.clone()).or_default();metric.0=metric.0.saturating_add(supervised_chunk as u64);metric.1+=f64::from(effective_lr);let context_metric=context_effective_steps.entry((row.language.clone(),current_context_kind.clone())).or_default();context_metric.0=context_metric.0.saturating_add(supervised_chunk as u64);context_metric.1+=f64::from(effective_lr);let outcome=m.train_chunk(&ids[start..end],&ids[start+1..end+1],&ids,start,prefix_targets+1,&roles[start..end],&rivals[start..end],learn_from,learn_token_end,effective_lr,selective,context_margin_head,observed_context,&mut cursor.recurrent_state,history,c)?;if outcome.adjusted>0||outcome.role_adjusted>0||outcome.contextual_rival_updates>0||outcome.observed_context_derivative_targets>0{metric.2=metric.2.saturating_add(1);metric.3+=f64::from(effective_lr);context_metric.2=context_metric.2.saturating_add(1);context_metric.3+=f64::from(effective_lr);}for(a,b)in activation_profile.iter_mut().zip(&outcome.recurrent_activation){a.merge(b);}total+=outcome.loss;role_total+=outcome.role_loss;role_supervised+=outcome.role_supervised as u64;role_subspan_supervised+=outcome.role_subspan_supervised as u64;contextual_rival_updates=contextual_rival_updates.saturating_add(outcome.contextual_rival_updates);contextual_ablation_updates=contextual_ablation_updates.saturating_add(outcome.contextual_ablation_updates);contextual_decoder_margin_updates=contextual_decoder_margin_updates.saturating_add(outcome.contextual_decoder_margin_updates);observed_context_targets=observed_context_targets.saturating_add(outcome.observed_context_targets);observed_context_derivative_targets=observed_context_derivative_targets.saturating_add(outcome.observed_context_derivative_targets);observed_context_reverse_steps=observed_context_reverse_steps.saturating_add(outcome.observed_context_reverse_steps);observed_context_role_targets=observed_context_role_targets.saturating_add(outcome.observed_context_role_targets);observed_context_loss+=outcome.observed_context_loss;
 if outcome.observed_context_targets>0||outcome.observed_context_role_targets>0{let stat=observed_context_language.entry(row.language.clone()).or_default();stat.0=stat.0.saturating_add(outcome.observed_context_targets);stat.1=stat.1.saturating_add(outcome.observed_context_derivative_targets);stat.2=stat.2.saturating_add(outcome.observed_context_reverse_steps);stat.3=stat.3.saturating_add(outcome.observed_context_role_targets);if row.has_original_context(){stat.4=stat.4.saturating_add(outcome.observed_context_targets);stat.5=stat.5.saturating_add(outcome.observed_context_derivative_targets);}stat.6+=outcome.observed_context_loss;}
 role_trained+=outcome.role_adjusted as u64;supervised+=outcome.supervised as u64;trained+=outcome.adjusted as u64;skipped_reverse_steps+=outcome.reverse_steps_skipped as u64;}cursor.next_token=end;consumed+=n as u64;}cursor.row+=1;cursor.next_token=0;consistent_prefix::reset(&m,&mut cursor);}cursor.epoch+=1;cursor.row=0;}
  // Request one useful renewable target span, not merely one token after
  // a complete prefix rebase. This is sized by the exact current source,
  // current-weight replay debt, real memory reservation and stable step.
  let suggested_next_work=if exhausted&&adaptive_span{if let Some(row)=rows.get(cursor.row){
   let rebase_remaining=if cursor.state_weights_revision!=Some(m.updates){cursor.next_token}else{cursor.rebase_token.map_or(0,|at|cursor.next_token.saturating_sub(at))};
   let prefix_work=(rebase_remaining as u64).saturating_mul(consistent_prefix::step_work(&m));
   let prior=cursor.attention_history.as_ref().map_or(0,Vec::len).max(cursor.next_token.min(m.config.context.saturating_sub(1)));
   let per_step=step_for(row,cursor.source_context_curriculum.as_ref().map_or(Ok(1.),|p|p.weight(row))?);
   let desired=m.config.context.min(row.text.len().saturating_add(1)).max(1);
   let useful=adaptive_fit_span::max_span(&m.config,m.pieces.len(),prior,desired,0,per_step,per_update_learning_rate,span_memory,u64::MAX);
   if useful==0{minimum_next_work}else{encoder.work_extent(row.text.len()).saturating_add(encoder.work_extent(row.prefix.len())).saturating_add(prefix_work).saturating_add(adaptive_fit_span::work_extent(&m.config,m.pieces.len(),prior,useful)).max(minimum_next_work)}
  }else{minimum_next_work}}else{0};
  if consumed==0&&prefix_replayed==0&&prefix_rebases==0&&!exhausted{return Err("E_INTEGRITY: completed native source fit without actual progress".into());}let context_objective=cursor.renewable_context_divergence.as_ref().map(context_contrast::StreamPlan::report).or_else(||cursor.original_context_divergence.as_ref().map(context_contrast::FitPlan::report)).unwrap_or(Value::Null);let curriculum_report=cursor.source_context_curriculum.as_ref().map(source_curriculum::Plan::report);if exhausted{m.fit_cursor=Some(cursor);}if supervised>0{m.training_loss=total/supervised as f64;}if role_supervised>0{m.structural_training_loss=role_total/role_supervised as f64;m.structural_target_tokens+=role_supervised;}let evidence=m.training_carry_evidence.get_or_insert_with(||consistent_prefix::Evidence::new(initial_updates));evidence.retain(m.updates,supervised,prefix_replayed,prefix_rebases);evidence.retain_observed_context(observed_context_targets,observed_context_derivative_targets,observed_context_reverse_steps,observed_context_role_targets,observed_context_loss);let mut result=json!({"parameterCount":m.parameter_count(),"actualBalancedOriginalLanguageContribution":balance,"actualFitOnlySourceContextCurriculum":curriculum_report,"actualEffectiveSourceContextStepsThisRun":context_effective_steps.into_iter().map(|((language,kind),(tokens,scheduled,updates,applied))|json!({"language":language,"contextKind":kind,"actualSupervisedTargets":tokens,"actualScheduledStepSum":scheduled,"actualNonzeroUpdateChunks":updates,"actualAppliedStepSum":applied})).collect::<Vec<_>>(),"actualOriginalLanguageEncodedTargetCountsPerEpoch":language_counts,"actualBalancedReferenceTargetExtent":language_reference,"actualLocalSourceLearningStepAllocation":local_steps.as_ref().map(source_curriculum::LocalSteps::report),"actualEffectiveLanguageUpdateStepsThisRun":language_effective_steps.into_iter().map(|(language,(tokens,step,updates,actual))|json!({"language":language,"supervisedTargets":tokens,"scheduledEffectiveStepSum":step,"actualNonzeroUpdateChunks":updates,"actualAppliedEffectiveStepSum":actual})).collect::<Vec<_>>(),"actualSourceSemanticInitialization":m.source_initialization_receipt,"actualContinuousSourceAttentionTrainingAcrossRenewableChunks":continuous_attention_training,"actualWeightConsistentSourceCarryThisRun":true,"actualAdaptiveContiguousTrainingSpan":adaptive_span,"actualOriginalPrefixDerivativeAdmissionByPhysicalGrant":retained_prefix_policy,"actualLongestDifferentiableOriginalPrefixThisRun":longest_differentiable_prefix,"actualOriginalPrefixDerivativeSpansBeyondAttentionWindowThisRun":extended_prefix_spans,"actualLongestDifferentiableSourceSpanThisRun":max_actual_span,"actualSpansLongerThanAttentionWindowThisRun":extended_spans,"actualConfiguredAttentionWindow":m.config.context,"actualAttentionWindowUnchangedByAdaptiveTrainingSpan":true,"actualForwardOnlyOriginalPrefixTokensThisRun":forward_only_tokens,"actualNativeFitMinimumNextMemory":minimum_next_memory,"actualOriginalTrainingCarryEvidence":m.training_carry_evidence,"actualOriginalSourcePrefixReplayTokensThisRun":prefix_replayed,"actualOriginalSourcePrefixRebasesThisRun":prefix_rebases,"minimumNativePrefixReplayWork":consistent_prefix::step_work(&m),"actualNativeFitMinimumNextWork":minimum_next_work,"actualNativeFitSuggestedNextWork":suggested_next_work,"replayedPrefixTokensNotTrainingOrOptimizerUpdates":true,"originalStructuralRoleTargetsThisRun":role_supervised,"actualInteriorCanonicalPieceStructuralRoleTargetsThisRun":role_subspan_supervised,"actualExactStructuralSubspanRepresentation":m.structural_subspan_features,"actualOriginalObservedRoleRightContextRepresentation":m.structural_context_features,"actualSourceRoleCompositionalMarginalObjective":m.structural_context_features,"roleOnlyRightContextExcludedFromCausalTokenPrediction":true,"actualOriginalFitContextualDivergenceObjective":context_objective,"actualOriginalFitContextualRivalDerivativeContributionsThisRun":contextual_rival_updates,"actualOriginalSharedSuffixAblationMarginDerivativesThisRun":contextual_ablation_updates,"actualSharedSuffixBaselineDetached":!context_margin_head,"actualSharedSuffixBaselineHiddenStateDetached":true,"actualSourceContextMarginDecoderTraining":context_margin_head,"actualLearnObservedBidirectionalContextObjective":observed_context,"actualObservedContextTargetsThisRun":observed_context_targets,"actualObservedContextDerivativeTargetsThisRun":observed_context_derivative_targets,"actualObservedContextRecurrentReverseStepsThisRun":observed_context_reverse_steps,"actualObservedContextRoleDerivativeTargetsThisRun":observed_context_role_targets,"actualObservedContextMeanTargetLossThisRun":if observed_context_targets>0{Some(observed_context_loss/observed_context_targets as f64)}else{None},"actualMaskedTargetWithheldFromBothDirections":observed_context_targets>0,"actualObservedContextFitExposureByOriginalLanguageThisRun":observed_context_language.into_iter().map(|(language,(targets,derivatives,reverse,roles,contextual,contextual_derivatives,loss))|json!({"language":language,"actualObservedContextTargets":targets,"actualDerivativeTargets":derivatives,"actualRecurrentReverseSteps":reverse,"actualRoleDerivativeTargets":roles,"actualOriginalPrecedingContextTargets":contextual,"actualOriginalPrecedingContextDerivativeTargets":contextual_derivatives,"actualObservedTargetLossSum":loss})).collect::<Vec<_>>(),"causalGenerationUsesNoFutureSource":true,"actualOriginalSharedSuffixContextDecoderDerivativeContributionsThisRun":contextual_decoder_margin_updates,"adjustedStructuralRoleTargetsThisRun":role_trained,"structuralRoleLossThisRun":if role_supervised>0{Some(role_total/role_supervised as f64)}else{None},"adaptiveBlockwiseOptimizer":m.config.adaptive_optimizer,"actualActiveGradientTrustOptimizer":active_gradient_trust,"actualLegacyGradientMomentEstimatorRestarted":active_gradient_trust&&!prior_trust,"actualOptimizerActiveBlocks":m.optimizer_state.as_ref().map(AdaptiveOptimizerState::active_block_count),"trainedTokensThisRun":trained,"evaluatedTargetTokensThisRun":supervised,"actualFitMeanTargetCrossEntropyThisRun":if supervised>0{Some(total/supervised as f64)}else{None},"actualNormalizedRecurrentPreactivation":m.config.normalized_recurrent,"actualLearningRatePerAveragedUpdate":per_update_learning_rate,"actualLearningRateAttentionWindowDivisor":rate_denominator,"actualFitRecurrentActivationProfile":activation_profile.iter().enumerate().map(|(i,a)|a.report(i)).collect::<Vec<_>>(),"confidentTargetsWithoutGradientThisRun":supervised-trained,"zeroGradientReverseStepsSkipped":skipped_reverse_steps,"selectiveTargetProbability":selective,"numericalTokenSelectionNotGeneralCapabilityQualification":true,"consumedTokensThisRun":consumed,"fitContinuation":if q["compactLocalFitProgress"]==true{Value::Null}else{json!(&m.fit_cursor)},"trainingInterruptedByWorkGrant":exhausted,"heldoutQualified":false,"candidateActivated":false,"remainingWork":work});
  if q["compactLocalFitProgress"]==true{if let Some(cursor)=&m.fit_cursor{
   result["fitContinuationSummary"]=json!({"sourceDigest":cursor.source_digest,"epoch":cursor.epoch,"epochs":cursor.epochs,"row":cursor.row,"nextToken":cursor.next_token,"stateWeightsRevision":cursor.state_weights_revision,"actualRenewableContextInventoryBytes":cursor.renewable_context_divergence.as_ref().map(context_contrast::StreamPlan::resident_bytes),"actualNativeContinuationRetainedInBinary":true});
  }}
  if !structural_growth.is_null(){result["actualNativeStructuralInventoryGrowth"]=structural_growth;}
  Ok((m,result))
}
/// Source rows never change during an in-process fitting study. Its emitted
/// binary checkpoints remain candidates; the caller owns independent source
/// partition assessment and any subsequent owner-authorized retention.
pub struct LocalFitSession{rows:Vec<Example>,configuration:Value,source_digest:String,checkpoint:Option<Checkpoint>,complete:bool,memory:u64}
impl LocalFitSession{
 pub fn new(rows:Vec<Example>,configuration:Value,prior:Option<Checkpoint>,memory:u64,work:u64,c:&AtomicBool)->Result<Self>{
  cancelled(c)?;if rows.is_empty(){return Err("E_INPUT: original source rows required".into());}
  let requested:Config=serde_json::from_value(configuration["config"].clone()).map_err(|_|"E_INPUT: exact local native sequence configuration")?;
  if let Some(model)=&prior{model.valid(memory,work,true)?;
    let mut compatible=model.config.clone();
    if requested.structural_role_classes>compatible.structural_role_classes&&model.fit_cursor.is_none(){
      structural_supervision::expanded_vocabulary(model,&rows,requested.structural_role_classes)?;
      compatible.structural_role_classes=requested.structural_role_classes;
    }
    if serde_json::to_value(&requested).map_err(|e|e.to_string())?!=serde_json::to_value(&compatible).map_err(|e|e.to_string())?{return Err("E_REVISION: local fit predecessor architecture differs from exact study configuration".into());}}
  else if configuration["adaptiveContiguousTrainingSpan"].as_bool().unwrap_or(true){requested.check_adaptive_fit(requested.vocabulary,memory,work,0)?;}
  else{requested.check(requested.vocabulary,memory,work,true)?;}
  let source_digest=digest_rows(&rows);Ok(Self{rows,configuration,source_digest,checkpoint:prior,complete:false,memory})
 }
 pub fn source_digest(&self)->&str{&self.source_digest}
 pub fn source_resident_bytes(&self)->u64{source_resident_bytes(&self.rows)}
 pub fn advance(&mut self,work:u64,c:&AtomicBool)->Result<Value>{self.advance_with_input_reservation(work,0,c)}
 pub(super) fn advance_with_input_reservation(&mut self,work:u64,input_resident:u64,c:&AtomicBool)->Result<Value>{
  if self.complete{return Err("E_SCOPE: native fitting study already completed".into());}
  let available=self.memory.checked_sub(input_resident).filter(|m|*m>0).ok_or("E_RESOURCE: actual incoming native fit transport occupies the current reservation")?;
  let prior=self.checkpoint.take();
  let (m,result)=fit_from_validated(&self.configuration,&self.rows,prior,work,available,c,Some(&self.source_digest))?;
  self.complete=!result["trainingInterruptedByWorkGrant"].as_bool().unwrap_or(true);
  self.checkpoint=Some(m);Ok(result)
 }
 pub fn checkpoint(&self)->Result<&Checkpoint>{self.checkpoint.as_ref().ok_or_else(||"E_EVIDENCE: no completed native fit quantum".into())}
 pub fn complete(&self)->bool{self.complete}
}

/// Independently assess a caller-verified native checkpoint directly, with no
/// base64 transport or weight copy. The input must be frozen and completed;
/// ordinary free-form communication remains a separate qualification.
pub fn assess_frozen_local(q:&Value,model:&Checkpoint,work:u64,memory:u64,c:&AtomicBool)->Result<Value>{
 if model.fit_cursor.is_some()||model.updates==0||model.tokens==0{return Err("E_SCOPE: independent assessment requires a completed, actually fitted native candidate".into());}
 if q["checkpointSha256"].as_str().is_none_or(|x|x.len()!=64){return Err("E_INTEGRITY: exact locally verified frozen checkpoint required".into());}
 assessment::run(q,model,work,memory,c)
}

/// Create a distinct candidate with exactly the predecessor's acquired numerical coefficients. Added optimization history starts empty; quality requires subsequent fitting and independent novel source assessment.
pub fn prepare_original_vocabulary_candidate(model:Checkpoint,rows:&[Example],requested:Config,pin:&str,memory:u64,work:u64,c:&AtomicBool)->Result<(Checkpoint,Value)>{
 vocabulary_growth::expand(model,rows,requested,pin,memory,work,c)
}

pub fn prepare_adaptive_optimizer_candidate(mut model:Checkpoint,predecessor_pin:&str,memory:u64,work:u64,c:&AtomicBool)->Result<(Checkpoint,Value)>{
 cancelled(c)?;if model.context_adapter.is_some()||model.config.adaptive_optimizer||model.quantized.is_some()||model.fit_cursor.is_some()||model.updates==0{return Err("E_INPUT: complete legacy FP32 predecessor required".into());}model.valid(memory,work,false)?;if predecessor_pin.len()!=64{return Err("E_INTEGRITY: exact native predecessor identity required".into());}let retained_expert=model.context_expert.take().is_some();let n=model.parameter_count();model.config.adaptive_optimizer=true;model.config.check_storage(model.pieces.len(),memory,work,true,false)?;model.optimizer_state=Some(AdaptiveOptimizerState::new(n));model.valid(memory,work,true)?;Ok((model,json!({"state":"predecessor-preserving-adaptive-optimizer-candidate","predecessorCheckpointSha256":predecessor_pin,"priorValidatedRevisionUnchanged":true,"originalLearnedCoefficientsPreserved":n,"newAdaptivePreconditionerHistoryInitialized":true,"priorSparseExpertRetainedInExactPredecessor":retained_expert,"actualNewOptimizerLearningEstablished":false,"independentAssessmentRequired":true,"candidateActivated":false})))
}

/// Preserve the exact learned coefficient inventory while replacing the
/// saturated recurrent transition in a distinct challenger. Its previous
/// optimizer moments and latent suffix projections are not valid in the
/// changed representation. The old frozen checkpoint remains the incumbent
/// until matched independent assessment establishes an actual improvement.
pub fn prepare_normalized_recurrent_candidate(model:Checkpoint,predecessor_pin:&str,memory:u64,work:u64,c:&AtomicBool)->Result<(Checkpoint,Value)>{
 prepare_normalized_recurrent_transition(model,predecessor_pin,false,memory,work,c)
}
/// A directly diagnosed architecture failure need not waste another entire
/// acquisition cycle. Fork an unfinished exact study into a new, recoverable
/// challenger: preserve the original source cursor and numerical weights,
/// invalidate its transient old-architecture recurrent state, and resume the
/// same immutable source/epoch objective. This is not a completed model and
/// cannot be used for ordinary conversation until fitting and assessment end.
pub fn prepare_pending_normalized_recurrent_candidate(model:Checkpoint,predecessor_pin:&str,memory:u64,work:u64,c:&AtomicBool)->Result<(Checkpoint,Value)>{
 prepare_normalized_recurrent_transition(model,predecessor_pin,true,memory,work,c)
}
fn prepare_normalized_recurrent_transition(mut model:Checkpoint,predecessor_pin:&str,pending:bool,memory:u64,work:u64,c:&AtomicBool)->Result<(Checkpoint,Value)>{
 cancelled(c)?;if model.context_adapter.is_some()||model.config.normalized_recurrent||model.quantized.is_some()||model.fit_cursor.is_some()!=pending||model.updates==0||model.tokens==0||!model.source_inventory_complete{return Err("E_INPUT: exact original FP32 recurrent predecessor and declared completion state required".into());}
 if predecessor_pin.len()!=64||!predecessor_pin.bytes().all(|b|b.is_ascii_hexdigit()){return Err("E_INTEGRITY: exact native recurrent predecessor identity required".into());}
 model.valid(memory,work,pending)?;let n=model.parameter_count();let retained_expert=model.context_expert.take().is_some();let active=model.optimizer_state.as_ref().is_some_and(AdaptiveOptimizerState::active_gradient_trust);
 model.config.normalized_recurrent=true;
 if model.config.adaptive_optimizer{let mut state=AdaptiveOptimizerState::new(n);if active{state.upgrade_active_gradient_trust();}model.optimizer_state=Some(state);}
 let mut preserved_cursor=Value::Null;
 if let Some(mut cursor)=model.fit_cursor.take(){
    preserved_cursor=json!({"exactOriginalFitSourceDigest":cursor.source_digest,"epoch":cursor.epoch,"epochs":cursor.epochs,"row":cursor.row,"nextToken":cursor.next_token,"actualOldArchitectureTransientStateWithdrawn":true});
    consistent_prefix::reset(&model,&mut cursor);cursor.state_weights_revision=None;
    model.fit_cursor=Some(cursor);
 }
 model.valid(memory,work,true)?;let actual_vocab=model.pieces.len();
 Ok((model,json!({"state":if pending{"pending-original-fit-forked-to-normalized-recurrent-candidate"}else{"predecessor-preserving-normalized-recurrent-candidate"},"predecessorCheckpointSha256":predecessor_pin,"originalLearnedCoefficientsPreserved":n,"actualNativeVocabularyPieces":actual_vocab,
   "actualRecurrentActivationNormalizationEnabled":true,"actualNormalizedCausalAndObservedContextDerivativeShared":true,"actualNewOptimizerHistoryInitialized":true,
   "actualOriginalPendingFitCursorPreserved":preserved_cursor,"actualPendingFitStillIncomplete":pending,"priorSparseExpertRetainedInExactPredecessor":retained_expert,"priorValidatedRevisionUnchanged":true,"actualNewArchitectureLearningEstablished":false,
   "independentAssessmentRequired":true,"candidateActivated":false})))
}

/// Extend the shared learned head while preserving every old role row and
/// its learned shared representation. Qualification remains tied to the
/// exact new candidate, never inherited from predecessor measurements.
pub fn prepare_structural_role_candidate(mut model:Checkpoint,labels:Vec<String>,predecessor_pin:&str,memory:u64,mut work:u64,c:&AtomicBool)->Result<(Checkpoint,Value)>{
 if predecessor_pin.len()!=64||!predecessor_pin.bytes().all(|b|b.is_ascii_hexdigit()){return Err("E_INTEGRITY: exact native predecessor identity required".into());}
 model.valid(memory,work,false)?;let retired=model.context_expert.take().is_some();
 let mut report=structural_supervision::grow(&mut model,labels,memory,&mut work,c)?;
 report["predecessorCheckpointSha256"]=json!(predecessor_pin);report["priorSparseExpertRetainedInExactPredecessor"]=json!(retired);report["remainingWork"]=json!(work);
 Ok((model,report))
}
pub fn assess_structural_frozen_local(q:&Value,model:&Checkpoint,work:u64,memory:u64,c:&AtomicBool)->Result<Value>{model.valid(memory,work,false)?;structural_supervision::assess(q,model,work,memory,c)}

pub fn execute(q:&Value,c:&AtomicBool)->Result<Value>{
 if q["operation"]=="cognition.language.causal_sequence.register_dialogue_candidate"{return conversation_runtime::register(q,c);}
 if q["operation"]=="cognition.language.causal_sequence.retire_dialogue_candidate"{return conversation_runtime::retire(q);}
 if q["operation"]=="cognition.language.causal_sequence.dialogue_candidate_status"{return conversation_runtime::status(q);}

 let mut work=q["grant"]["work"].as_u64().unwrap_or(0);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(0);let op=q["operation"].as_str().ok_or("E_INPUT: sequence operation")?;cancelled(c)?;
 if transformer_api::selected(q){local_fit_cache::release()?;return transformer_api::execute(q,op,work,memory,c);}
 if op.ends_with(".fit_cached"){return local_fit_cache::run(q,work,memory,c);}local_fit_cache::release()?;
 if op.ends_with(".capacity"){
 let components=[("en-structure-distributional",11_314_576usize,crate::embedded::resident_coefficients()),("en-contextual-semantics",1_413_450,crate::embedded_semantic::resident_coefficients()),("en-discourse-boundary",21_838,crate::embedded_boundary::resident_coefficients()),("de-structure-distributional",5_923_087,crate::multilingual_pack::resident_coefficients("de")),("fr-structure-distributional",7_861_489,crate::multilingual_pack::resident_coefficients("fr")),("ja-structure-distributional",6_906_898,crate::multilingual_pack::resident_coefficients("ja")),("source-language-id",160_000,crate::language_id_runtime::resident_coefficients())];return Ok(json!({"coefficientInventoryBasis":"audited shipped decoded asset scalar lengths; resident counts read from actual loaded model arrays","components":components.iter().map(|(name,shipped,resident)|json!({"component":name,"shippedCoefficientSlots":shipped,"residentCoefficientSlots":resident})).collect::<Vec<_>>(),"shippedCoefficientSlots":components.iter().map(|x|x.1).sum::<usize>(),"residentCoefficientSlots":components.iter().map(|x|x.2).sum::<usize>(),"normalDialogueGenerationEngine":"source-bound compositional symbolic realization with separately learned structural and semantic components","activeTrainableSequenceGeneratorParameters":0,"sequenceCandidateActivation":"untrained/unqualified; explicit candidate operation only","researchPairClassifierArchitecturesParameterTotal":1_874_123,"researchPairClassifiersActive":false,"externalModel":false}));}
 if op.ends_with(".inspect"){let cfg:Config=serde_json::from_value(q["config"].clone()).map_err(|_|"E_INPUT: sequence config")?;let n=cfg.parameters(cfg.vocabulary)?;return Ok(json!({"architecture":"causal stacked recurrent sequence with optional trainable multi-head attention; tied learned multilingual byte-piece embeddings and full-vocabulary softmax","parameterCountAtVocabularyLimit":n,"inputAndStateConditionedGatedMemory":cfg.gated_memory,"exactFactorizedVocabularyDistribution":cfg.factored_output,"factorizedTrainingMaximumOutputRows":if cfg.factored_output{factored_output::group_extent(cfg.vocabulary)}else{cfg.vocabulary},"exactGradientStorageUpperBytes":gradient_storage::gradient_extent(n,cfg.vocabulary,cfg.width,cfg.context,cfg.factored_output),"gateCoefficientCount":if cfg.gated_memory{3*cfg.width*cfg.depth}else{0},"weightsBytesF32":n*4,"trainingBytesLowerBound":n.saturating_mul(12),"legacyFullContextTrainingBytesLowerBound":n.saturating_mul(12),"adaptiveInPlaceMinimumFitResidentBytes":adaptive_fit_span::resident_extent(&cfg,cfg.vocabulary,0,1),"adaptiveContiguousSourceSpanSupported":true,"actualAttentionWindowRetainedAcrossAdaptiveRecurrentSpan":true,"inferenceProjectedCacheBytes":if cfg.attention_heads>0{cfg.context*cfg.width*8}else{0},"inferenceIncrementalKeyValueProjection":true,"availableNativeCpuNumericBackend":numerics::available_backend(),"cpuThroughputIndependentlyMeasured":false,"configuredContext":cfg.context,"attentionHeads":cfg.attention_heads,"candidateActivated":false,"ordinaryDialoguePathPreserved":true}));}
 let prior=if let Some(encoded)=q["checkpointPacked"].as_str(){let transport=encoded.len()as u64;if transport>memory/2{return Err("E_RESOURCE: packed checkpoint transport exceeds memory grant".into());}let second=if op.ends_with(".qualify_mixed_precision"){q["candidateCheckpointPacked"].as_str().map(|s|s.len()as u64).unwrap_or(0)}else{0};let (m,sha)=packed::read_checkpoint(packed::Decoder::new(encoded),memory.saturating_sub(transport).saturating_sub(second),work,op.ends_with(".fit"),c)?;if q["checkpointSha256"].as_str()!=Some(sha.as_str()){return Err("E_INTEGRITY: exact packed checkpoint fingerprint required".into());}Some(m)}else if q.get("checkpoint").is_some(){let m:Checkpoint=serde_json::from_value(q["checkpoint"].clone()).map_err(|_|"E_INPUT: owned causal sequence checkpoint")?;m.valid(memory,work,op.ends_with(".fit"))?;if q["checkpointSha256"].as_str()!=Some(pin(&m)?.as_str()){return Err("E_INTEGRITY: exact checkpoint fingerprint required".into());}Some(m)}else{None};
 if op.ends_with(".fit"){
  let rows:Vec<Example>=Vec::<Example>::deserialize(&q["rows"]).map_err(|_|"E_INPUT: original source text rows")?;
  let (m,mut result)=fit_from_validated(q,&rows,prior,work,memory,c,None)?;
  if q["checkpointFormat"]=="packed-f32"||q.get("checkpointPacked").is_some(){let (packed,sha)=pack_response(&m,false,memory.saturating_sub(source_resident_bytes(&rows)).saturating_sub(checkpoint_transport_resident(q)),c)?;result["checkpointPacked"]=json!(packed);result["checkpointSha256"]=json!(sha);result["checkpointFormat"]=json!("ASTSEQ01-f32");}else{let sha=pin(&m)?;result["checkpoint"]=json!(m);result["checkpointSha256"]=json!(sha);}return Ok(result);
 }
 let m=prior.ok_or("E_INPUT: trained candidate checkpoint required")?;if m.updates==0||m.tokens==0{return Err("E_INPUT: no learned sequence weights".into());}
 if op.ends_with(".prepare_mixed_precision")||op.ends_with(".qualify_mixed_precision"){
  // The host reopens one exact owner-reviewed original partition at a time.
  // Selection is construction only; independent held values never enter the
  // precision learner or select a different candidate after assessment.
  if q["exactOriginalPrecisionPartitionRevalidated"]!=true||q["activationAuthorized"]!=false||q["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: reviewed isolated native precision trial required".into());}
  let primary=q["checkpointPacked"].as_str().ok_or("E_SCOPE: exact packed original FP32 predecessor")?;
  let predecessor_pin=q["checkpointSha256"].as_str().ok_or("E_INTEGRITY: exact native predecessor fingerprint")?;
  let rows:Vec<Example>=serde_json::from_value(q["rows"].clone()).map_err(|_|"E_INPUT: exact original precision rows")?;
  let tolerance=q["maximumMeanCrossEntropyIncrease"].as_f64().filter(|v|v.is_finite()&&*v>=0.).ok_or("E_INPUT: reviewed precision loss tolerance")?;
  if op.ends_with(".prepare_mixed_precision"){
   if q["precisionPartition"]!="selection"||q.get("candidateCheckpointPacked").is_some(){return Err("E_SCOPE: original precision selection partition exclusively required".into());}
   let available=memory.checked_sub(primary.len()as u64).ok_or("E_RESOURCE: native original precision transport")?;
   let extra=q["maximumExtraCoefficientBytes"].as_u64().filter(|v|*v>0).ok_or("E_INPUT: native mixed precision exception budget")?;
   let (candidate,mut report)=mixed_precision::prepare(&m,predecessor_pin,&rows,extra,tolerance,available,work,c)?;drop(m);
   if let Some(candidate)=candidate{let (encoded,sha)=pack_response(&candidate,true,available,c)?;report["checkpointPacked"]=json!(encoded);report["frozenCandidateCheckpointSha256"]=json!(sha);report["checkpointFormat"]=json!(checkpoint_format(&candidate,true));report["inferenceOnly"]=json!(true);}
   return Ok(report);
  }
  if q["precisionPartition"]!="heldout"||q["frozenCalibrationReceipt"]["frozenCandidateCheckpointSha256"]!=q["candidateCheckpointSha256"]{return Err("E_SCOPE: exact frozen precision candidate and independent original partition required".into());}
  let encoded=q["candidateCheckpointPacked"].as_str().ok_or("E_SCOPE: exact packed mixed precision candidate")?;
  let candidate_pin=q["candidateCheckpointSha256"].as_str().ok_or("E_INTEGRITY: exact frozen mixed precision candidate pin")?;
  let available=memory.checked_sub((primary.len()as u64).saturating_add(encoded.len()as u64)).ok_or("E_RESOURCE: paired packed native precision transport")?;
  let original_resident=(m.weights.len()as u64).saturating_mul(4).saturating_add(mixed_precision::inventory_bytes(&m));
  let (candidate,pin)=packed::read_checkpoint(packed::Decoder::new(encoded),available.saturating_sub(original_resident),work,false,c)?;if pin!=candidate_pin{return Err("E_INTEGRITY: frozen mixed precision payload fingerprint changed".into());}
  return mixed_precision::qualify(&m,&candidate,predecessor_pin,candidate_pin,&q["frozenCalibrationReceipt"],&rows,tolerance,available,work,c);
 }
 if op.ends_with(".assess_structural_roles"){return structural_supervision::assess(q,&m,work,memory,c);}
 if op.ends_with(".infer_structural_roles"){return structural_supervision::infer(q,&m,work,memory,c);}
 if op.ends_with(".prepare_original_vocabulary_upgrade"){
  let rows:Vec<Example>=serde_json::from_value(q["rows"].clone()).map_err(|_|"E_INPUT: exact original vocabulary fitting source")?;
  let requested:Config=serde_json::from_value(q["config"].clone()).map_err(|_|"E_INPUT: exact vocabulary growth configuration")?;
  let predecessor_pin=q["checkpointSha256"].as_str().ok_or("E_INPUT: exact predecessor fingerprint")?;
  let(candidate,mut result)=prepare_original_vocabulary_candidate(m,&rows,requested,predecessor_pin,memory,work,c)?;
  if q.get("checkpointPacked").is_some()||q["checkpointFormat"]=="packed-f32"{let(encoded,sha)=pack_response(&candidate,false,memory,c)?;result["checkpointPacked"]=json!(encoded);result["checkpointSha256"]=json!(sha);result["checkpointFormat"]=json!("ASTSEQ01-f32");}else{result["checkpointSha256"]=json!(pin(&candidate)?);result["checkpoint"]=json!(candidate);}
  return Ok(result);
 }
 if op.ends_with(".prepare_structural_role_upgrade"){
  let rows:Vec<Example>=serde_json::from_value(q["rows"].clone()).map_err(|_|"E_INPUT: original supervised role rows")?;let classes=q["structuralRoleClasses"].as_u64().ok_or("E_INPUT: exact original role inventory extent")? as usize;let labels=structural_supervision::expanded_vocabulary(&m,&rows,classes)?;
  let predecessor_pin=q["checkpointSha256"].as_str().ok_or("E_INPUT: exact predecessor fingerprint")?;let (candidate,report)=prepare_structural_role_candidate(m,labels,predecessor_pin,memory,work,c)?;let mut result=report;
  if q.get("checkpointPacked").is_some()||q["checkpointFormat"]=="packed-f32"{let (encoded,sha)=pack_response(&candidate,false,memory,c)?;result["checkpointPacked"]=json!(encoded);result["checkpointSha256"]=json!(sha);result["checkpointFormat"]=json!("ASTSEQ01-f32");}else{result["checkpointSha256"]=json!(pin(&candidate)?);result["checkpoint"]=json!(candidate);}return Ok(result);
 }
 if op.ends_with(".prepare_optimizer_upgrade"){
  let predecessor_pin=q["checkpointSha256"].as_str().ok_or("E_INPUT: exact predecessor fingerprint")?;let (candidate,report)=prepare_adaptive_optimizer_candidate(m,predecessor_pin,memory,work,c)?;let mut result=report;
  if q.get("checkpointPacked").is_some()||q["checkpointFormat"]=="packed-f32"{let (encoded,sha)=pack_response(&candidate,false,memory,c)?;result["checkpointPacked"]=json!(encoded);result["checkpointSha256"]=json!(sha);result["checkpointFormat"]=json!("ASTSEQ01-f32");}else{result["checkpointSha256"]=json!(pin(&candidate)?);result["checkpoint"]=json!(candidate);}return Ok(result);
 }
 if op.ends_with(".prepare_normalized_recurrent_upgrade"){
  let predecessor_pin=q["checkpointSha256"].as_str().ok_or("E_INPUT: exact predecessor fingerprint")?;let (candidate,report)=prepare_normalized_recurrent_candidate(m,predecessor_pin,memory,work,c)?;let mut result=report;
  if q.get("checkpointPacked").is_some()||q["checkpointFormat"]=="packed-f32"{let (encoded,sha)=pack_response(&candidate,false,memory,c)?;result["checkpointPacked"]=json!(encoded);result["checkpointSha256"]=json!(sha);result["checkpointFormat"]=json!("ASTSEQ01-f32");}else{result["checkpointSha256"]=json!(pin(&candidate)?);result["checkpoint"]=json!(candidate);}return Ok(result);
 }
 if op.ends_with(".prepare_memory_upgrade"){
  // A new architecture must not discard the already learned predecessor.
  // Produce a separate, unactivated candidate which exactly copies every
  // incumbent coefficient into its corresponding new offset. New gate
  // biases begin close to the legacy overwrite behavior, not as evidence
  // of already acquired long-term memory.
  if m.context_adapter.is_some()||m.config.gated_memory||m.quantized.is_some()||m.fit_cursor.is_some(){return Err("E_INPUT: complete unpacked ungated predecessor required".into());}
  let prior_pin=q["checkpointSha256"].as_str().ok_or("E_INPUT: exact predecessor fingerprint")?.to_owned();
  let old_count=m.parameter_count();let d=m.config.width;let depth=m.config.depth;let v=m.pieces.len();
  let old_stride=m.config.layer_coefficients();let old_attention=m.attention_offset();let old_bias=m.bias();
  let mut config=m.config.clone();config.gated_memory=true;
  let new_count=config.check_storage(v,memory.saturating_sub((old_count as u64).saturating_mul(4)),work,false,false)?;
  take_work(&mut work,(new_count as u64).saturating_add(old_count as u64))?;
  let mut weights=vec![0.;new_count];weights[..v*d].copy_from_slice(&m.weights[..v*d]);
  for l in 0..depth{cancelled(c)?;let before=v*d+l*old_stride;let after=v*d+l*config.layer_coefficients();
   weights[after..after+old_stride].copy_from_slice(&m.weights[before..before+old_stride]);
   // 0.995 update probability; finite gradients remain available.
   weights[after+old_stride+2*d..after+old_stride+3*d].fill((0.995f32/0.005).ln());
  }
  let new_attention=v*d+depth*config.layer_coefficients();let new_bias=new_count-v;
  weights[new_attention..new_bias].copy_from_slice(&m.weights[old_attention..old_bias]);
  weights[new_bias..].copy_from_slice(&m.weights[old_bias..]);
  let mut candidate=m;let retired_context_expert=candidate.context_expert.take().is_some();candidate.config=config;candidate.weights=weights;candidate.optimizer_state=candidate.config.adaptive_optimizer.then(||AdaptiveOptimizerState::new(new_count));candidate.valid(memory,work,false)?;
  let mut result=json!({"state":"native-memory-architecture-upgrade-candidate","predecessorCheckpointSha256":prior_pin,
    "originalLearnedCoefficientsCopied":old_count,"newUntrainedGateCoefficients":new_count-old_count,
    "originalTrainedTokensPreserved":candidate.tokens,"originalUpdatesPreserved":candidate.updates,"priorSparseExpertRetainedInExactPredecessor":retired_context_expert,
    "newArchitectureLearnedCapabilityEstablished":false,"requiresSeparateOriginalSourceAssessment":true,
    "priorValidatedRevisionUnchanged":true,"candidateActivated":false,"remainingWork":work});
  if q.get("checkpointPacked").is_some()||q["checkpointFormat"]=="packed-f32"{let (encoded,sha)=pack_response(&candidate,false,memory,c)?;result["checkpointPacked"]=json!(encoded);result["checkpointSha256"]=json!(sha);result["checkpointFormat"]=json!("ASTSEQ01-f32");}
  else{let sha=pin(&candidate)?;result["checkpoint"]=json!(candidate);result["checkpointSha256"]=json!(sha);}
  return Ok(result);
 }
 if op.ends_with(".pack"){let quantize=q["quantizeInt8"].as_bool().unwrap_or(true);let (data,sha)=pack_response(&m,quantize,memory,c)?;return Ok(json!({"checkpointPacked":data,"checkpointSha256":sha,"checkpointFormat":checkpoint_format(&m,quantize),"inferenceOnly":quantize||m.quantized.is_some(),"parameterCount":m.parameter_count(),"quantizationRequiresIndependentAssessment":quantize||m.quantized.is_some(),"candidateActivated":false}));}
 if op.ends_with(".prepare_context_expert"){
  let rows:Vec<Example>=serde_json::from_value(q["rows"].clone()).map_err(|_|"E_INPUT: exact original fitting rows")?;
  let pin=q["checkpointSha256"].as_str().ok_or("E_INPUT: exact numerical predecessor identity")?;if m.quantized.is_some()||q["checkpointPacked"].as_str().is_none(){return Err("E_SCOPE: exact packed original FP32 numerical predecessor required".into());}take_work(&mut work,(m.parameter_count()as u64).saturating_mul(4))?;if packed::numerical_without_expert_pin(&m,c)?!=pin{return Err("E_INTEGRITY: sparse expert original packed numerical predecessor differs".into());}
  let available=memory.saturating_sub(q["checkpointPacked"].as_str().map(|s|s.len()as u64).unwrap_or(0));
  let(expert,mut result)=context_expert::construct(&m,&rows,q.get("originalFitCohortRowCounts"),pin,available,work,q["additionalLatentContextWork"].as_u64().unwrap_or(0),c)?;let mut candidate=m;candidate.context_expert=Some(expert);
  let transport_memory=available.saturating_sub(source_resident_bytes(&rows));
  let paired=candidate.valid(available,work,false).and_then(|_|pack_response(&candidate,false,transport_memory,c));
  let (packed,sha)=match paired{Ok(v)=>v,Err(error)if error.starts_with("E_RESOURCE")&&candidate.context_expert.as_ref().is_some_and(|e|e.has_latent())=>{
   // Optional state abstraction must not prevent the exact source suffix
   // mechanism from surviving a physical transport boundary.
   candidate.context_expert.as_mut().unwrap().discard_latent();result["actualLatentContextCandidateAdmitted"]=json!(false);result["actualLatentContextResourceBoundary"]=json!(error);result["actualNativeResidentBytes"]=json!(candidate.expert_resident());
   candidate.valid(available,work,false)?;pack_response(&candidate,false,transport_memory,c)?
  },Err(error)=>return Err(error)};
  result["checkpointPacked"]=json!(packed);result["checkpointSha256"]=json!(sha);result["checkpointFormat"]=json!(checkpoint_format(&candidate,false));return Ok(result);
 }
 if op.ends_with(".discard_latent_context_expert"){
  let mut candidate=m;let expert=candidate.context_expert.as_mut().ok_or("E_SCOPE: exact source-derived context candidate required")?;
  if !expert.discard_latent(){return Err("E_SCOPE: no fitted latent context alternative".into());}
  let (transport,sha)=pack_response(&candidate,false,memory.saturating_sub(q["checkpointPacked"].as_str().map(|s|s.len()as u64).unwrap_or(0)),c)?;
  if q["exactSelectedSuffixCheckpointSha256"].as_str()!=Some(sha.as_str()){return Err("E_INTEGRITY: exact selected suffix-only candidate identity changed".into());}
  return Ok(json!({"state":"exact-original-suffix-component-without-latent","checkpointPacked":transport,"checkpointSha256":sha,"checkpointFormat":checkpoint_format(&candidate,false),"candidateActivated":false}));
 }
 if op.ends_with(".discard_context_expert"){
  let mut candidate=m;let expert=candidate.context_expert.take().ok_or("E_SCOPE: exact sparse context candidate required")?;
  let base=expert.base_pin().to_owned();drop(expert);let(transport,sha)=pack_response(&candidate,false,memory.saturating_sub(q["checkpointPacked"].as_str().map(|s|s.len()as u64).unwrap_or(0)),c)?;
  let original_restored=sha==base;if !original_restored&&q["exactCurrentNumericalComponentWithoutExpertRequested"]!=true{return Err("E_INTEGRITY: reconstructed numerical predecessor differs from original captured exact fingerprint".into());}
  return Ok(json!({"state":if original_restored{"exact-numerical-predecessor-restored"}else{"exact-current-numerical-component-without-expert"},"checkpointPacked":transport,"checkpointSha256":sha,"originalExpertConstructionPredecessorSha256":base,"checkpointFormat":checkpoint_format(&candidate,false),"candidateActivated":false}));
 }
 if op.ends_with(".assess"){return assessment::run(q,&m,work,memory,c);}
 if op.ends_with(".assess_reference"){return empirical_reference::run(q,&m,work,memory,c);}
 if op.ends_with(".generate_candidates"){return candidate_decoding::run(q,&m,work,memory,c);}

 if op.ends_with(".generate"){
  let text=q["prompt"].as_str().ok_or("E_INPUT: original prompt")?;if text.len()as u64>memory/16{return Err("E_RESOURCE: prompt exceeds memory grant".into());}let limit=q["maxNewTokens"].as_u64().unwrap_or(32).min(4096);take_work(&mut work,(text.len()as u64)*(m.merges.len()as u64+1))?;let sha=q["checkpointSha256"].as_str().ok_or("E_INPUT: exact generation checkpoint fingerprint")?.to_owned();let mut state=m.initial();let mut cache=attention_cache::Cache::new();let mut previous_tokens=0u64;let mut resumed=false;let mut expert_history=Vec::<usize>::new();
  if let Some(session)=q.get("conversationState"){let legacy=session.get("projectedAttentionCache").is_none();if session["checkpointSha256"].as_str()!=Some(sha.as_str())&&(!legacy||session["checkpointSha256"].as_str()!=Some(pin(&m)?.as_str())){return Err("E_REVISION: conversation state belongs to another checkpoint".into());}state=serde_json::from_value(session["recurrentState"].clone()).map_err(|_|"E_INPUT: recurrent conversation state")?;if state.len()!=m.config.depth||state.iter().any(|x|x.len()!=m.config.width||x.iter().any(|v|!v.is_finite()||v.abs()>1.)){return Err("E_INTEGRITY: conversation recurrent state shape or values".into());}previous_tokens=session["processedTokens"].as_u64().ok_or("E_INPUT: conversation position")?;
   if legacy{let tops:Vec<Vec<f32>>=serde_json::from_value(session["attentionWindow"].clone()).map_err(|_|"E_INPUT: legacy conversation attention window")?;if tops.len()>m.config.context||tops.iter().any(|x|x.len()!=m.config.width||x.iter().any(|v|!v.is_finite()||v.abs()>1.))||tops.last()!=state.last(){return Err("E_INTEGRITY: legacy conversation attention continuity".into());}cache=attention_cache::Cache::from_legacy(&m,&tops,&mut work,c)?;}else{if session["attentionWindow"].as_array().is_some_and(|x|!x.is_empty()){return Err("E_INTEGRITY: duplicate projected and raw conversation cache".into());}let blob:attention_cache::CacheBlob=serde_json::from_value(session["projectedAttentionCache"].clone()).map_err(|_|"E_INPUT: projected conversation cache")?;cache=attention_cache::Cache::unpack(&m,&blob,state.last().unwrap(),&mut work,c)?;}if cache.len()as u64!=previous_tokens.min(m.config.context as u64){return Err("E_INTEGRITY: conversation projected cache position".into());}if m.context_order()>0{expert_history=serde_json::from_value(session["contextExpertTokenHistory"].clone()).map_err(|_|"E_INPUT: exact sparse causal token history")?;if expert_history.len()!=usize::try_from(previous_tokens.min(m.context_order()as u64)).map_err(|_|"E_INTEGRITY: expert history extent")?||expert_history.iter().any(|&id|id>=m.pieces.len()||id==EOS){return Err("E_INTEGRITY: original sparse token history".into());}}resumed=true;}
  let mut processed=0u64;let mut bytes=Vec::new();let mut generated=0;let mut stopped=false;let mut output_rows_scored=0u64;let mut prompt=m.encoder(text.len(),memory,work,false).encode(text);if !resumed{prompt.insert(0,BOS);}
  let consume=|id:usize,state:&mut Vec<Vec<f32>>,cache:&mut attention_cache::Cache,work:&mut u64|->Result<()>{take_work(work,attention_cache::Cache::consume_cost(&m))?;*state=m.step(id,state);cache.append(&m,state.last().unwrap());Ok(())};
  for id in prompt{cancelled(c)?;consume(id,&mut state,&mut cache,&mut work)?;if m.context_order()>0{expert_history.push(id);if expert_history.len()>m.context_order(){expert_history.remove(0);}}processed+=1;}
  if cache.len()==0{return Err("E_INPUT: no causal context".into());}
  for _ in 0..limit{cancelled(c)?;take_work(&mut work,attention_cache::Cache::predict_cost(&m,cache.len()))?;let output=cache.output(&m,state.last().unwrap());let (top,scored)=m.contextual_top_k(&output,&expert_history,1,true);let id=top.first().ok_or("E_NUMERIC: no native candidate token")?.0;output_rows_scored=output_rows_scored.saturating_add(scored as u64);if id==EOS{stopped=true;break;}consume(id,&mut state,&mut cache,&mut work)?;if m.context_order()>0{expert_history.push(id);if expert_history.len()>m.context_order(){expert_history.remove(0);}}processed+=1;bytes.extend(&m.pieces[id]);generated+=1;}
  let projected=cache.pack(&m,c)?;return Ok(json!({"candidateText":String::from_utf8_lossy(&bytes),"byteExactUtf8":std::str::from_utf8(&bytes).is_ok(),"generatedTokens":generated,"exactVocabularyOutputRowsScored":output_rows_scored,"exactFactorizedVocabularyDistribution":m.config.factored_output,"endOfSequence":stopped,"parameterCount":m.parameter_count(),"quantizedInference":m.quantized.is_some(),"trainedTokens":m.tokens,"inputAndStateConditionedGatedMemory":m.config.gated_memory,"conversationState":{"checkpointSha256":sha,"recurrentState":state,"projectedAttentionCache":projected,"processedTokens":previous_tokens.saturating_add(processed),"contextExpertTokenHistory":expert_history},"incrementalProjectedKeyValueCache":true,"rawAttentionWindowPersisted":false,"remainingWork":work,"resumedConversationState":resumed,"candidateActivated":false,"confirmedMeaningEstablished":false,"generalLanguageQualified":false}));
 }
 Err("E_INPUT: unknown causal sequence operation".into())
}

/// Portable compact checkpoint stream: versioned magic, typed metadata,
/// little-endian FP32 or block-scaled signed int8 payload, SHA-256 trailer.
/// Public Read/Write interfaces permit device storage without JSON copies.
pub mod packed {
 use super::*;use sha2::{Digest,Sha256};use std::io::{Read,Write};
 const MAGIC:&[u8;8]=b"ASTSEQ01";
 #[derive(Serialize,Deserialize)]struct Header{#[serde(default,skip_serializing_if="Option::is_none")]context_adapter:Option<context_adapter::Adapter>,#[serde(default,skip_serializing_if="Option::is_none")]context_expert:Option<context_expert::Expert>,config:Config,pieces:Vec<Vec<u8>>,merges:Vec<(usize,usize)>,updates:u64,tokens:u64,source_digest:String,training_loss:f64,source_ids:BTreeSet<String>,source_text_digests:BTreeSet<String>,source_inventory_complete:bool,#[serde(default,skip_serializing_if="Option::is_none")]fit_cursor:Option<FitCursor>,#[serde(default,skip_serializing_if="Option::is_none")]optimizer_state:Option<AdaptiveOptimizerState>,#[serde(default,skip_serializing_if="Vec::is_empty")]role_labels:Vec<String>,#[serde(default,skip_serializing_if="zero_u64")]structural_target_tokens:u64,#[serde(default,skip_serializing_if="zero_f64")]structural_training_loss:f64,#[serde(default,skip_serializing_if="false_value")]structural_subspan_features:bool,#[serde(default,skip_serializing_if="false_value")]structural_context_features:bool,#[serde(default,skip_serializing_if="Option::is_none")]source_initialization_receipt:Option<Value>,#[serde(default,skip_serializing_if="Option::is_none")]training_carry_evidence:Option<consistent_prefix::Evidence>}
 // The owned Header is used exclusively for decoding. A reference view uses
 // the same wire schema and fields while avoiding copies of the model's
 // source vocabulary, retained context and optimizer for each continuation.
 #[derive(Serialize)]struct HeaderRef<'a>{
  #[serde(skip_serializing_if="Option::is_none")]context_adapter:Option<&'a context_adapter::Adapter>,
  #[serde(skip_serializing_if="Option::is_none")]context_expert:Option<context_expert::ExpertRef<'a>>,
  config:&'a Config,pieces:&'a Vec<Vec<u8>>,merges:&'a Vec<(usize,usize)>,updates:u64,tokens:u64,
  source_digest:&'a String,training_loss:f64,source_ids:&'a BTreeSet<String>,source_text_digests:&'a BTreeSet<String>,
  source_inventory_complete:bool,#[serde(skip_serializing_if="Option::is_none")]fit_cursor:Option<&'a FitCursor>,
  #[serde(skip_serializing_if="Option::is_none")]optimizer_state:Option<&'a AdaptiveOptimizerState>,
  #[serde(skip_serializing_if="Vec::is_empty")]role_labels:&'a Vec<String>,
  #[serde(skip_serializing_if="zero_u64")]structural_target_tokens:u64,
  #[serde(skip_serializing_if="zero_f64")]structural_training_loss:f64,
  #[serde(skip_serializing_if="false_value")]structural_subspan_features:bool,
  #[serde(skip_serializing_if="false_value")]structural_context_features:bool,
  #[serde(skip_serializing_if="Option::is_none")]source_initialization_receipt:Option<&'a Value>,
  #[serde(skip_serializing_if="Option::is_none")]training_carry_evidence:Option<&'a consistent_prefix::Evidence>
 }
 fn header(m:&Checkpoint,quantize:bool,include_expert:bool,include_latent:bool)->HeaderRef<'_>{HeaderRef{
  context_adapter:m.context_adapter.as_ref(),context_expert:if include_expert{m.context_expert.as_ref().map(|e|e.view(include_latent))}else{None},config:&m.config,pieces:&m.pieces,merges:&m.merges,
  updates:m.updates,tokens:m.tokens,source_digest:&m.source_digest,training_loss:m.training_loss,
  source_ids:&m.source_ids,source_text_digests:&m.source_text_digests,source_inventory_complete:m.source_inventory_complete,
  fit_cursor:m.fit_cursor.as_ref(),optimizer_state:if quantize||m.quantized.is_some(){None}else{m.optimizer_state.as_ref()},
  role_labels:&m.role_labels,structural_target_tokens:m.structural_target_tokens,structural_training_loss:m.structural_training_loss,structural_subspan_features:m.structural_subspan_features,structural_context_features:m.structural_context_features,
  source_initialization_receipt:m.source_initialization_receipt.as_ref(),training_carry_evidence:m.training_carry_evidence.as_ref()
 }}
 struct Count<'a>{extent:u64,cancel:&'a AtomicBool}
 impl Write for Count<'_>{fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{if self.cancel.load(std::sync::atomic::Ordering::Relaxed){return Err(std::io::Error::new(std::io::ErrorKind::Other,"cancelled"));}self.extent=self.extent.checked_add(bytes.len()as u64).ok_or_else(||std::io::Error::other("checkpoint metadata extent overflow"))?;Ok(bytes.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}
 pub(super) fn metadata_extent(m:&Checkpoint,quantize:bool,c:&AtomicBool)->Result<u64>{metadata_extent_view(m,quantize,true,true,c)}
 fn metadata_extent_view(m:&Checkpoint,quantize:bool,include_expert:bool,include_latent:bool,c:&AtomicBool)->Result<u64>{let mut count=Count{extent:0,cancel:c};serde_json::to_writer(&mut count,&header(m,quantize,include_expert,include_latent)).map_err(|e|e.to_string())?;Ok(count.extent)}
 struct DigestWriter<'a,W>{out:&'a mut W,hash:&'a mut Sha256}
 impl<W:Write> Write for DigestWriter<'_,W>{fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{let n=self.out.write(bytes)?;self.hash.update(&bytes[..n]);Ok(n)}fn flush(&mut self)->std::io::Result<()>{self.out.flush()}}
 fn io(e:std::io::Error)->String{format!("E_IO: sequence checkpoint: {e}")}
 fn write(w:&mut impl Write,h:&mut Sha256,b:&[u8])->Result<()>{w.write_all(b).map_err(io)?;h.update(b);Ok(())}
 fn read(r:&mut impl Read,h:&mut Sha256,b:&mut[u8])->Result<()>{r.read_exact(b).map_err(io)?;h.update(&*b);Ok(())}
 pub fn write_checkpoint(m:&Checkpoint,out:impl Write,quantize:bool,c:&AtomicBool)->Result<String>{write_checkpoint_view(m,out,quantize,true,true,c)}
 /// The paired numerical distribution may be a newer adapted or quantized
 /// model. Its exact packed identity is computed without a model copy, not
 /// mislabeled as the original FP32 expert construction predecessor.
 pub(super) fn numerical_without_expert_pin(m:&Checkpoint,c:&AtomicBool)->Result<String>{write_checkpoint_view(m,std::io::sink(),m.quantized.is_some(),false,false,c)}
 pub(super) fn exact_suffix_without_latent_pin(m:&Checkpoint,c:&AtomicBool)->Result<String>{write_checkpoint_view(m,std::io::sink(),m.quantized.is_some(),true,false,c)}
 fn write_checkpoint_view(m:&Checkpoint,mut out:impl Write,quantize:bool,include_expert:bool,include_latent:bool,c:&AtomicBool)->Result<String>{
  let quantize=quantize||m.quantized.is_some();let mixed=m.quantized.as_ref().is_some_and(|q|!q.exact_blocks.is_empty());let n=m.parameter_count();let meta_len=metadata_extent_view(m,quantize,include_expert,include_latent,c)?;let mut h=Sha256::new();write(&mut out,&mut h,MAGIC)?;write(&mut out,&mut h,&[(if mixed{2}else if quantize{1}else{0})+(if m.context_adapter.is_some(){3}else{0})+(if include_expert&&m.context_expert.is_some(){6}else{0})])?;write(&mut out,&mut h,&meta_len.to_le_bytes())?;write(&mut out,&mut h,&(n as u64).to_le_bytes())?;serde_json::to_writer(DigestWriter{out:&mut out,hash:&mut h},&header(m,quantize,include_expert,include_latent)).map_err(|e|e.to_string())?;if mixed{let q=m.quantized.as_ref().unwrap();if !mixed_precision::valid_exact_blocks(q,n){return Err("E_INTEGRITY: exact mixed native precision blocks".into());}write(&mut out,&mut h,&(q.exact_blocks.len()as u64).to_le_bytes())?;}
  if quantize{for start in (0..n).step_by(BLOCK){cancelled(c)?;let end=(start+BLOCK).min(n);let mut bytes=[0u8;BLOCK];let scale=if let Some(q)=&m.quantized{for(i,&v)in q.values[start..end].iter().enumerate(){bytes[i]=v as u8;}q.scales[start/BLOCK]}else{let block=&m.weights[start..end];let scale=(block.iter().map(|w|w.abs()).fold(0.,f32::max)/127.).max(f32::MIN_POSITIVE);for(i,&v)in block.iter().enumerate(){bytes[i]=(v/scale).round().clamp(-127.,127.)as i8 as u8;}scale};write(&mut out,&mut h,&scale.to_le_bytes())?;write(&mut out,&mut h,&bytes[..end-start])?;}}
  else{let mut buf=[0u8;4096];for block in m.weights.chunks(1024){cancelled(c)?;for(i,v)in block.iter().enumerate(){buf[4*i..4*i+4].copy_from_slice(&v.to_le_bytes());}write(&mut out,&mut h,&buf[..block.len()*4])?;}}
  if mixed{for(&index,weights)in &m.quantized.as_ref().unwrap().exact_blocks{cancelled(c)?;write(&mut out,&mut h,&(index as u64).to_le_bytes())?;for weight in weights{write(&mut out,&mut h,&weight.to_le_bytes())?;}}}
  let digest=h.finalize();out.write_all(&digest).map_err(io)?;Ok(format!("{:x}",digest))
 }
 pub fn read_checkpoint(mut input:impl Read,memory:u64,work:u64,training:bool,c:&AtomicBool)->Result<(Checkpoint,String)>{let mut h=Sha256::new();let mut magic=[0;8];read(&mut input,&mut h,&mut magic)?;if &magic!=MAGIC{return Err("E_INTEGRITY: unknown sequence checkpoint format".into());}let mut kind=[0];read(&mut input,&mut h,&mut kind)?;if kind[0]>11||kind[0]>0&&training{return Err("E_INPUT: quantized or selectively adapted checkpoints require their native inference/evolution path".into());}let storage_kind=kind[0]%3;let has_context_adapter=kind[0]%6>=3;let has_context_expert=kind[0]>=6;let mut bytes=[0;8];read(&mut input,&mut h,&mut bytes)?;let len=u64::from_le_bytes(bytes);read(&mut input,&mut h,&mut bytes)?;let n=u64::from_le_bytes(bytes);if len>memory/8||n>usize::MAX as u64{return Err("E_RESOURCE: checkpoint metadata or parameter extent".into());}let mut meta=vec![0;len as usize];read(&mut input,&mut h,&mut meta)?;let header:Header=serde_json::from_slice(&meta).map_err(|_|"E_INTEGRITY: sequence checkpoint metadata")?;drop(meta);if has_context_adapter!=header.context_adapter.is_some()||has_context_expert!=header.context_expert.is_some(){return Err("E_INTEGRITY: native selective context checkpoint format and adapter metadata disagree".into());}let count=if storage_kind==2{read(&mut input,&mut h,&mut bytes)?;u64::from_le_bytes(bytes)}else{0};if storage_kind==2&&(count==0||count>n.div_ceil(BLOCK as u64)){return Err("E_INTEGRITY: mixed native precision block count".into());}let extra=count.saturating_mul((BLOCK*4+128)as u64);let available=memory.saturating_sub(len*4).saturating_sub(extra).saturating_sub(header.context_adapter.as_ref().map(context_adapter::Adapter::resident_bytes).unwrap_or(0)).saturating_sub(header.context_expert.as_ref().map(context_expert::Expert::resident_bytes).unwrap_or(0));let adaptive=training&&storage_kind==0&&header.fit_cursor.as_ref().is_none_or(|cursor|cursor.adaptive_training_span);let n_expected=if adaptive{header.config.check_adaptive_fit(header.pieces.len(),available,work,header.fit_cursor.as_ref().and_then(|c|c.attention_history.as_ref()).map_or(0,Vec::len))?}else{header.config.check_storage(header.pieces.len(),available,work,training,storage_kind>0)?};if n!=n_expected as u64{return Err("E_INTEGRITY: parameter extent does not match model architecture".into());}let n=n_expected;let mut weights=vec![];let mut quantized=None;if storage_kind>0{let mut values=Vec::with_capacity(n);let mut scales=Vec::with_capacity((n+BLOCK-1)/BLOCK);for start in (0..n).step_by(BLOCK){cancelled(c)?;let mut sb=[0;4];read(&mut input,&mut h,&mut sb)?;let mut buf=[0;BLOCK];let end=(n-start).min(BLOCK);read(&mut input,&mut h,&mut buf[..end])?;scales.push(f32::from_le_bytes(sb));values.extend(buf[..end].iter().map(|&v|v as i8));}let mut exact_blocks=BTreeMap::new();for _ in 0..count{cancelled(c)?;read(&mut input,&mut h,&mut bytes)?;let index=usize::try_from(u64::from_le_bytes(bytes)).map_err(|_|"E_INTEGRITY: mixed native precision block index")?;if index>=(n+BLOCK-1)/BLOCK||exact_blocks.keys().next_back().is_some_and(|&old|index<=old){return Err("E_INTEGRITY: unordered or duplicate mixed native precision block".into());}let mut exact=Vec::with_capacity(BLOCK.min(n-index*BLOCK));for _ in 0..BLOCK.min(n-index*BLOCK){let mut raw=[0;4];read(&mut input,&mut h,&mut raw)?;exact.push(f32::from_le_bytes(raw));}exact_blocks.insert(index,exact);}quantized=Some(Quantized{values,scales,exact_blocks});}else{weights.reserve_exact(n);let mut buf=[0;4096];for start in (0..n).step_by(1024){cancelled(c)?;let count=(n-start).min(1024);read(&mut input,&mut h,&mut buf[..count*4])?;for x in buf[..count*4].chunks_exact(4){weights.push(f32::from_le_bytes(x.try_into().unwrap()));}}}let digest=h.finalize();let mut received=[0;32];input.read_exact(&mut received).map_err(io)?;if digest[..]!=received[..]||input.read(&mut[0u8;1]).map_err(io)?!=0{return Err("E_INTEGRITY: sequence payload hash or trailing data".into());}let m=Checkpoint{config:header.config,pieces:header.pieces,merges:header.merges,weights,quantized,context_adapter:header.context_adapter,context_expert:header.context_expert,updates:header.updates,tokens:header.tokens,source_digest:header.source_digest,training_loss:header.training_loss,source_ids:header.source_ids,source_text_digests:header.source_text_digests,source_inventory_complete:header.source_inventory_complete,fit_cursor:header.fit_cursor,optimizer_state:header.optimizer_state,role_labels:header.role_labels,structural_target_tokens:header.structural_target_tokens,structural_training_loss:header.structural_training_loss,structural_subspan_features:header.structural_subspan_features,structural_context_features:header.structural_context_features,source_initialization_receipt:header.source_initialization_receipt,training_carry_evidence:header.training_carry_evidence};m.valid(memory,work,training)?;Ok((m,format!("{:x}",digest)))}
 // The API envelope transports compact bytes as base64 without a second full
 // decoded byte vector. Native callers can directly stream to durable files.
 const ALPHABET:&[u8;64]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
 pub struct Encoder{out:String,pending:[u8;3],len:usize}
 impl Encoder{
  pub fn new()->Self{Self{out:String::new(),pending:[0;3],len:0}}
  pub(super) fn with_capacity(capacity:u64)->Result<Self>{let mut out=Self::new();out.out.try_reserve_exact(usize::try_from(capacity).map_err(|_|"E_RESOURCE: packed capacity")?).map_err(|_|"E_RESOURCE: packed checkpoint allocation")?;Ok(out)}
  fn push_group(&mut self,a:u8,b:u8,c:u8,n:usize){for x in [ALPHABET[(a>>2)as usize],ALPHABET[((a&3)<<4|b>>4)as usize],if n>1{ALPHABET[((b&15)<<2|c>>6)as usize]}else{b'='},if n>2{ALPHABET[(c&63)as usize]}else{b'='}]{self.out.push(x as char);}}
  fn flush_group(&mut self,n:usize){let [a,b,c]=self.pending;self.push_group(a,if n>1{b}else{0},if n>2{c}else{0},n);}
  pub fn finish(mut self)->String{if self.len>0{self.flush_group(self.len);}self.out}
 }
 impl Write for Encoder{fn write(&mut self,b:&[u8])->std::io::Result<usize>{let mut at=0;if self.len>0{while self.len<3&&at<b.len(){self.pending[self.len]=b[at];self.len+=1;at+=1;}if self.len==3{self.flush_group(3);self.len=0;}}while at+3<=b.len(){self.push_group(b[at],b[at+1],b[at+2],3);at+=3;}while at<b.len(){self.pending[self.len]=b[at];self.len+=1;at+=1;}Ok(b.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}
 pub struct Decoder<'a>{source:&'a[u8],at:usize,buf:[u8;3],pos:usize,len:usize}
 impl<'a> Decoder<'a>{pub fn new(source:&'a str)->Self{Self{source:source.as_bytes(),at:0,buf:[0;3],pos:0,len:0}}fn group(&mut self)->std::io::Result<bool>{if self.at==self.source.len(){return Ok(false);}let fail=||std::io::Error::new(std::io::ErrorKind::InvalidData,"invalid base64 sequence checkpoint");let g=self.source.get(self.at..self.at+4).ok_or_else(fail)?;self.at+=4;let decode=|x:u8|match x{b'A'..=b'Z'=>Ok(x-b'A'),b'a'..=b'z'=>Ok(x-b'a'+26),b'0'..=b'9'=>Ok(x-b'0'+52),b'+'=>Ok(62),b'/'=>Ok(63),_=>Err(fail())};let a=decode(g[0])?;let b=decode(g[1])?;let c=if g[2]==b'='{0}else{decode(g[2])?};let d=if g[3]==b'='{0}else{decode(g[3])?};self.len=if g[2]==b'='{if g[3]!=b'='||b&15!=0{return Err(fail());}1}else if g[3]==b'='{if c&3!=0{return Err(fail());}2}else{3};if self.len<3&&self.at!=self.source.len(){return Err(fail());}self.buf=[a<<2|b>>4,b<<4|c>>2,c<<6|d];self.pos=0;Ok(true)}}
 impl Read for Decoder<'_>{fn read(&mut self,out:&mut[u8])->std::io::Result<usize>{let mut n=0;while n<out.len(){if self.pos==self.len&&!self.group()?{break;}out[n]=self.buf[self.pos];self.pos+=1;n+=1;}Ok(n)}}
}
