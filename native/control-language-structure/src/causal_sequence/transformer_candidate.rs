//! Asterion-owned causal transformer challenger. Full-vocabulary softmax,
//! pre-normalized residual attention and feed-forward blocks, rotary source
//! positions, exact reverse derivatives and coefficient-wise AdamW.
//! Its predecessor remains recoverable and no model grants effect authority.
use super::*;
#[path="transformer_preference.rs"] pub mod preference;
use std::io::{Read,Write};
use sha2::{Digest,Sha256};
use super::transformer_source_prior::{self,Prior,Metadata as PriorMetadata};

#[derive(Clone,Serialize,Deserialize,PartialEq,Eq)]
pub struct Architecture{pub width:usize,pub layers:usize,pub heads:usize,pub feed_forward:usize,pub context:usize,pub vocabulary:usize,#[serde(default,skip_serializing_if="false_gate")]pub adaptive_source_prior:bool,#[serde(default,skip_serializing_if="false_gate")]pub hierarchical_output:bool}
fn false_gate(v:&bool)->bool{!*v}
#[derive(Clone,Serialize,Deserialize)]
pub struct Study{pub architecture:Architecture,pub seed:u64,pub epochs:u64,pub learning_rate:f32,pub batch_target_tokens:usize,#[serde(default,skip_serializing_if="zero_alignment")]pub context_alignment_weight:f32,#[serde(default,skip_serializing_if="false_gate")]pub exact_retained_context_training:bool,#[serde(default,skip_serializing_if="false_gate")]pub balanced_original_source_order:bool,#[serde(default,skip_serializing_if="false_gate")]pub adaptive_original_batch_span:bool}
fn zero_alignment(v:&f32)->bool{*v==0.}
fn correspondence_context(r:&Example)->&str{r.prefix.strip_suffix(r.ablated_prefix()).unwrap_or(&r.prefix)}
/// The exact original source builder supplies this byte boundary from its
/// observed parent-chain roles, not from text recognition or an evaluation
/// answer. The current utterance remains identical in every history rival.
fn original_history_partition(r:&Example)->Option<(&str,&str)>{
 if !r.context_kind.contains("|original-history-current-boundary/1|"){return None;}
 let (_,offset)=r.record.rsplit_once("#original-history-boundary:")?;let at=offset.split('#').next()?.parse::<usize>().ok()?;
 let history=r.prefix.get(..at)?;let current=r.prefix.get(at..)?;let role=r.ablated_prefix();
 (!history.trim().is_empty()&&current.starts_with("\n[user]\n")&&!role.is_empty()&&current.ends_with(role)&&current.len()>role.len()).then_some((history,current))
}

#[derive(Clone,Serialize,Deserialize)]
pub struct Cursor{pub epoch:u64,pub row:usize,pub next_target:usize}
#[derive(Clone,Serialize,Deserialize)]
struct Consolidation{ledger:String,plan:String,requested_targets:u64,replayed_targets:u64,cursor:usize,target_in_row:usize,rate_scale:f32,round:u64}
#[derive(Clone,Serialize,Deserialize)]
struct Identity{architecture:Architecture,pieces:Vec<Vec<u8>>,merges:Vec<(usize,usize)>,fitting_digest:String,#[serde(default,skip_serializing_if="Option::is_none")]active_fit_digest:Option<String>,source_ids:BTreeSet<String>,source_text_digests:BTreeSet<String>,trained_targets:u64,updates:u64,loss:f64,fit_complete:bool,study:Study,cursor:Cursor,#[serde(default,skip_serializing_if="Option::is_none")]source_prior:Option<PriorMetadata>,#[serde(default,skip_serializing_if="zero_pairs")]context_alignment_pairs:u64,#[serde(default,skip_serializing_if="zero_pairs")]context_response_pairs:u64,#[serde(default,skip_serializing_if="Option::is_none")]consolidation:Option<Consolidation>,#[serde(default,skip_serializing_if="zero_pairs")]lifetime_replayed_targets:u64,#[serde(default,skip_serializing_if="zero_width")]tied_output_base_width:usize,#[serde(default,skip_serializing_if="Option::is_none")]preference:Option<preference::PreferenceState>,#[serde(default,skip_serializing_if="BTreeSet::is_empty")]preference_source_digests:BTreeSet<String>}
fn zero_pairs(v:&u64)->bool{*v==0}
fn zero_width(v:&usize)->bool{*v==0}
pub struct Model{identity:Identity,weights:Vec<f32>,first:Vec<f32>,second:Vec<f32>,prior:Option<Prior>}
const MAGIC:&[u8;8]=b"ASTTRF01";
const PREFERENCE_MAGIC:&[u8;8]=b"ASTTRF02";

fn mem_error()->String{"E_RESOURCE: native causal transformer physical extent".into()}
impl Architecture{
 pub fn inspect(&self,memory:u64,work:u64)->Result<Value>{let n=self.count(self.vocabulary)?;Ok(json!({"architecture":"owned-native-causal-transformer","parameterCountAtVocabularyLimit":n,"actualNativeTransformer":true,"actualAdaptiveOriginalSourcePriorGate":self.adaptive_source_prior,"actualHierarchicalNormalizedOutput":self.hierarchical_output,"actualTargetOutputRows":if self.hierarchical_output{super::factored_output::group_extent(self.vocabulary)}else{self.vocabulary},"actualEstimatedTrainingReservationBytes":self.resident(self.vocabulary,self.context,true),"actualWorkGrant":work,"actualMemoryGrant":memory,"externalEffectsAuthorized":false,"candidateActivated":false}))}
 fn stride(&self)->Option<usize>{let d=self.width;d.checked_mul(d)?.checked_mul(4)?.checked_add(d.checked_mul(self.feed_forward)?.checked_mul(2)?)}
 fn count(&self,v:usize)->Result<usize>{if self.width<8||self.heads==0||self.width%self.heads!=0||self.width/self.heads<2||self.layers==0||self.feed_forward<self.width||self.context<2||v<BASE||v>self.vocabulary{return Err("E_INPUT: native transformer architecture".into());}
  v.checked_mul(self.width).and_then(|n|n.checked_add(self.layers.checked_mul(self.stride()?)?)).and_then(|n|n.checked_add(if self.hierarchical_output{super::factored_output::groups(v).checked_mul(self.width.checked_add(1)?)?}else{0})).and_then(|n|n.checked_add(if self.adaptive_source_prior{self.width.checked_add(1)?}else{0})).and_then(|n|n.checked_add(v)).ok_or_else(mem_error)}
 fn work(&self,v:usize,t:usize,targets:usize,training:bool)->u64{let d=self.width as u64;let f=self.feed_forward as u64;let l=self.layers as u64;let t=t as u64;let targets=targets as u64;let factor=if training{16}else{4};l.saturating_mul(t.saturating_mul(d*d*4+d*f*2).saturating_add(t.saturating_mul(t.min(self.context as u64)).saturating_mul(d))).saturating_mul(factor).saturating_add(targets.saturating_mul(v as u64).saturating_mul(d).saturating_mul(factor))}
 fn resident(&self,v:usize,t:usize,training:bool)->u64{let n=self.count(v).unwrap_or(usize::MAX)as u64;let d=self.width as u64;let f=self.feed_forward as u64;let t=t as u64;let l=self.layers as u64;
  let cache=l.saturating_mul(t.saturating_mul(d.saturating_mul(16).saturating_add(f.saturating_mul(4))).saturating_add(t.saturating_mul(t.min(self.context as u64)).saturating_mul(self.heads as u64))).saturating_mul(4);
  n.saturating_mul(if training{16}else{4}).saturating_add(cache).saturating_add((v as u64).saturating_mul(64)).saturating_add(4<<20)}
}
fn softmax(x:&mut[f32])->Result<()>{
 let max=x.iter().copied().fold(f32::NEG_INFINITY,f32::max);if !max.is_finite(){return Err("E_NUMERIC: original transformer logits".into());}
 let mut sum=0f64;for p in x.iter_mut(){*p=(*p-max).exp();sum+=f64::from(*p);}if !sum.is_finite()||sum<=0.{return Err("E_NUMERIC: original transformer softmax".into());}for p in x{*p/=sum as f32;}Ok(())
}
fn rms(x:&[f32])->(Vec<f32>,f32){let mean=x.iter().map(|&v|f64::from(v)*f64::from(v)).sum::<f64>()/x.len()as f64;let inv=(mean+1e-5).sqrt().recip()as f32;(x.iter().map(|&v|v*inv).collect(),inv)}
fn rms_rev(g:&[f32],normalized:&[f32],inv:f32)->Vec<f32>{let dot=g.iter().zip(normalized).map(|(&a,&b)|f64::from(a)*f64::from(b)).sum::<f64>()/g.len()as f64;g.iter().zip(normalized).map(|(&a,&b)|(f64::from(inv)*(f64::from(a)-f64::from(b)*dot))as f32).collect()}
fn gelu(x:f32)->f32{let a=0.7978845608*(x+0.044715*x*x*x);0.5*x*(1.+a.tanh())}
fn gelu_derivative(x:f32)->f32{let a=0.7978845608*(x+0.044715*x*x*x);let t=a.tanh();0.5*(1.+t)+0.5*x*(1.-t*t)*0.7978845608*(1.+0.134145*x*x)}
fn rotate(x:&mut[f32],heads:usize,pos:usize,invert:bool){let width=x.len()/heads;for h in 0..heads{let row=&mut x[h*width..(h+1)*width];for i in (0..width-1).step_by(2){let angle=pos as f64/10000f64.powf(i as f64/width as f64);let (s,c)=angle.sin_cos();let s=if invert{-s}else{s}as f32;let c=c as f32;let a=row[i];let b=row[i+1];row[i]=a*c-b*s;row[i+1]=a*s+b*c;}}}
fn mat(w:&[f32],x:&[f32],output:usize)->Vec<f32>{let d=x.len();(0..output).map(|i|numerics::dot(&w[i*d..(i+1)*d],x)).collect()}
fn mat_rev(w:&[f32],x:&[f32],dy:&[f32],grad:&mut[f32],dx:&mut[f32]){let d=x.len();for(i,&g)in dy.iter().enumerate(){if g==0.{continue;}numerics::axpy(&mut grad[i*d..(i+1)*d],x,g);numerics::axpy(dx,&w[i*d..(i+1)*d],g);}}
fn sum_into(a:&mut[f32],b:&[f32]){for (x,&y)in a.iter_mut().zip(b){*x+=y;}}
fn matrix_rows(flat:&[f32],d:usize)->impl Iterator<Item=&[f32]>{flat.chunks_exact(d)}

struct BlockTrace{norm:Vec<Vec<f32>>,inv:Vec<f32>,q:Vec<Vec<f32>>,k:Vec<Vec<f32>>,v:Vec<Vec<f32>>,prob:Vec<Vec<Vec<f32>>>,mix:Vec<Vec<f32>>,norm2:Vec<Vec<f32>>,inv2:Vec<f32>,pre:Vec<Vec<f32>>,act:Vec<Vec<f32>>}
struct Forward{layers:Vec<BlockTrace>,hidden:Vec<Vec<f32>>,final_inv:Vec<f32>}
impl Model{
 fn prior_resident(&self)->u64{self.prior.as_ref().map_or(0,Prior::resident_bytes)}
 /// Open the exact still recoverable numerical transformer successor and
 /// add a cross-fitted original-source lexical foundation. The neural
 /// residual retains actual prior weights, subtracting only its original
 /// lexical bias to avoid double counting. No held selection is consulted.
 pub fn has_original_source_prior(&self)->bool{self.prior.is_some()}
 pub fn original_source_prior_current(&self)->bool{self.identity.source_prior.as_ref().is_some_and(|p|p.source_digest==self.identity.fitting_digest)}
 pub fn minimum_original_prior_work(&self,rows:&[Example])->u64{
  let max=rows.iter().map(|r|r.text.len().max(r.prefix.len())).max().unwrap_or(0);
  let encoder=indexed_tokenizer::Encoder::new(&self.identity.merges,max,true);
  rows.iter().map(|r|encoder.work_extent(r.text.len()).saturating_add(encoder.work_extent(r.prefix.len())).saturating_add((r.text.len()+r.prefix.len()+2)as u64*128)).fold(0u64,u64::saturating_add).saturating_add(self.identity.source_prior.as_ref().map_or(0,|p|p.estimated_resident_bytes/16)).max(1)
 }
 pub fn study_matches(&self,study:&Study)->bool{serde_json::to_value(&self.identity.study).ok()==serde_json::to_value(study).ok()}
 pub fn prepare_original_residual_prior(&mut self,rows:&[Example],memory:u64,mut work:u64,c:&AtomicBool)->Result<Value>{
  self.valid(memory,true)?;let active=self.identity.active_fit_digest.as_deref().unwrap_or(&self.identity.fitting_digest);
  if digest_rows(rows)!=active||self.original_source_prior_current(){return Err("E_SCOPE: exact original transformer fitting source for residual prior".into());}
  let available=memory.saturating_sub(self.weights.len()as u64*12).saturating_sub(source_resident_bytes(rows));
  if let Some(old)=&self.prior{
   let previous=old.metadata.clone();let prior=old.extend(rows,&self.identity.pieces,&self.identity.merges,&self.identity.fitting_digest,available,&mut work,c)?;
   // Translate only the lexical bias coordinates so the no-history combined
   // distribution retains the exact earlier numerical basis. Contextual
   // lexical changes arise exclusively from new original source observations.
   let before=old.probabilities(&[],None);let after=prior.probabilities(&[],None);let bias=self.bias();
   for(i,(&a,&b))in before.iter().zip(&after).enumerate(){self.weights[bias+i]+=a.max(1e-20).ln()-b.max(1e-20).ln();}
   let mut group_biases=0usize;if let Some(at)=self.group_offset(){let n=super::factored_output::groups(self.identity.pieces.len());let d=self.identity.architecture.width;for g in 0..n{let mass=|p:&[f32]|self.group_range(g).map(|i|f64::from(p[i])).sum::<f64>().max(1e-20).ln()as f32;self.weights[at+n*d+g]+=mass(&before)-mass(&after);}group_biases=n;}
   let report=json!({"schema":"asterion.control.native-transformer-cumulative-original-lexical-prior/1","actualPreviousFrozenOriginalPriorSha256":previous.packed_sha256,"actualCurrentOriginalPriorSha256":prior.metadata.packed_sha256,"actualFreshOriginalTargetCount":prior.metadata.original_targets.saturating_sub(previous.original_targets),"actualCumulativeOriginalTargetCount":prior.metadata.original_targets,"actualCumulativeOriginalSourceGroupCount":prior.metadata.original_source_groups,"actualOriginalSourceFoldMembershipPreserved":true,"actualPreviousNonBiasCoefficientsAndOptimizerPreserved":bias.saturating_sub(group_biases),"actualHierarchicalGroupBiasesTranslated":group_biases,"actualUnconditionalCombinedDistributionBiasTranslatedAtUnitGate":true,"actualAdaptivePriorGateIsLearned":self.identity.architecture.adaptive_source_prior,"actualPriorCandidateRemainsRecoverable":true,"remainingWork":work,"candidateActivated":false,"actualIndependentCompetenceEstablished":false});
   self.identity.source_prior=Some(prior.metadata.clone());self.prior=Some(prior);self.valid(memory,true)?;return Ok(report);
  }
  if active!=self.identity.fitting_digest{return Err("E_SCOPE: initial lexical resource requires original full fitting ledger".into());}
  let prior=Prior::build(rows,&self.identity.pieces,&self.identity.merges,&self.identity.fitting_digest,available,&mut work,c)?;
  let mut report=self.install_prior(prior,memory)?;report["remainingWork"]=json!(work);report["actualSourcePriorConstructedFromOriginalFit"]=json!(true);Ok(report)
 }
 /// Reopen the exact same immutable original prior on a later numerical
 /// checkpoint from the same source/vocabulary. No earlier training need
 /// be discarded or the original corpus rescanned.
 pub fn reuse_original_residual_prior(&mut self,mut original:Model,memory:u64)->Result<Value>{
  self.valid(memory,true)?;if self.prior.is_some()||self.identity.fitting_digest!=original.identity.fitting_digest||self.identity.pieces!=original.identity.pieces||self.identity.merges!=original.identity.merges{return Err("E_INTEGRITY: original transformer residual reuse source or token identities changed".into());}
  let prior=original.prior.take().ok_or("E_SCOPE: exact original transformer residual prior unavailable")?;let mut result=self.install_prior(prior,memory)?;result["actualExactEarlierImmutableOriginalPriorReused"]=json!(true);Ok(result)
 }
 fn install_prior(&mut self,prior:Prior,memory:u64)->Result<Value>{
  let bias=self.bias();let original=prior.original_unigram_bias();for(i,&p)in original.iter().enumerate(){self.weights[bias+i]-=p;self.first[bias+i]=0.;self.second[bias+i]=0.;}
  let mut group_biases=0usize;if let Some(at)=self.group_offset(){let n=super::factored_output::groups(self.identity.pieces.len());let d=self.identity.architecture.width;for g in 0..n{let mass=self.group_range(g).map(|i|f64::from(original[i]).exp()).sum::<f64>().max(1e-20).ln()as f32;let i=at+n*d+g;self.weights[i]-=mass;self.first[i]=0.;self.second[i]=0.;}group_biases=n;}
  self.identity.source_prior=Some(prior.metadata.clone());let report=json!({"schema":"asterion.control.native-transformer-cross-fitted-source-residual/1","actualOriginalFitTargets":prior.metadata.original_targets,"actualOriginalSourceGroups":prior.metadata.original_source_groups,"actualTwoOriginalSourceDisjointFolds":true,"actualOwnSourceFoldExcludedDuringNumericalFit":true,"actualSourcePriorFrozenForIndependentInference":true,"actualPreservedNonBiasNumericalCoefficients":bias.saturating_sub(group_biases),"actualHierarchicalGroupBiasesReparameterized":group_biases,"actualLexicalBiasReparameterized":self.identity.pieces.len(),"actualLexicalBiasOptimizerRestarted":true,"actualNativeSourcePriorSha256":prior.metadata.packed_sha256,"priorCandidateRemainsRecoverable":true,"candidateActivated":false,"actualIndependentCompetenceEstablished":false});
  self.prior=Some(prior);self.valid(memory,true)?;Ok(report)
 }

 fn offsets(&self,layer:usize)->[usize;6]{let d=self.identity.architecture.width;let f=self.identity.architecture.feed_forward;let x=self.identity.pieces.len()*d+layer*self.identity.architecture.stride().unwrap();[x,x+d*d,x+2*d*d,x+3*d*d,x+4*d*d,x+4*d*d+f*d]}
 fn bias(&self)->usize{self.weights.len()-self.identity.pieces.len()}
 fn tied_output_scale(&self)->f32{let d=self.identity.architecture.width;if self.identity.tied_output_base_width==0{1.}else{self.identity.tied_output_base_width as f32/d as f32}}
 fn prior_gate_offset(&self)->Option<usize>{self.identity.architecture.adaptive_source_prior.then(||self.bias()-self.identity.architecture.width-1)}
 fn group_offset(&self)->Option<usize>{let a=&self.identity.architecture;a.hierarchical_output.then(||self.prior_gate_offset().unwrap_or_else(||self.bias())-super::factored_output::groups(self.identity.pieces.len())*(a.width+1))}
 fn group_range(&self,g:usize)->std::ops::Range<usize>{let v=self.identity.pieces.len();let width=super::factored_output::group_width(v);let start=g*width;start..(start+width).min(v)}
 fn group_parent_logs(&self,prior:Option<&[f32]>)->Option<Vec<f32>>{let p=prior?;Some((0..super::factored_output::groups(self.identity.pieces.len())).map(|g|self.group_range(g).map(|id|f64::from(p[id])).sum::<f64>().max(1e-20).ln()as f32).collect())}
 fn group_probabilities(&self,h:&[f32],prior:Option<&[f32]>,strength:f32)->Result<Vec<f32>>{let at=self.group_offset().ok_or("E_SCOPE: native learned group head")?;let d=self.identity.architecture.width;let groups=super::factored_output::groups(self.identity.pieces.len());let mut logits=(0..groups).map(|g|numerics::dot(&self.weights[at+g*d..at+(g+1)*d],h)+self.weights[at+groups*d+g]+prior.map_or(0.,|p|strength*p[g])).collect::<Vec<_>>();softmax(&mut logits)?;Ok(logits)}
 fn group_tokens(&self,h:&[f32],g:usize,prior:Option<&[f32]>,strength:f32)->Result<Vec<f32>>{let d=self.identity.architecture.width;let bias=self.bias();let mut logits=self.group_range(g).map(|id|numerics::dot(&self.weights[id*d..(id+1)*d],h)*self.tied_output_scale()+self.weights[bias+id]+prior.map_or(0.,|p|strength*p[id])).collect::<Vec<_>>();softmax(&mut logits)?;Ok(logits)}
 /// The hierarchical target loss evaluates only its original group and the
 /// learned group classifier. Exact top-token diagnostics inspect competing
 /// groups only while their normalized probability can exceed the incumbent.
 fn hierarchical_target_backward(&self,h:&[f32],history:&[usize],fold:Option<usize>,target:usize,grad:&mut[f32])->Result<(f32,usize,Vec<f32>)>{
  let d=self.identity.architecture.width;let v=self.identity.pieces.len();let width=super::factored_output::group_width(v);let target_group=target/width;let bias=self.bias();let at=self.group_offset().ok_or("E_INTEGRITY: native learned hierarchical output")?;
  let raw_prior=self.prior.as_ref().map(|p|p.probabilities(history,fold));let parent_logs=self.group_parent_logs(raw_prior.as_deref());let prior=raw_prior.map(|p|p.into_iter().map(|p|p.max(1e-20).ln()).collect::<Vec<_>>());let strength=self.prior_strength(h);let mut groups=self.group_probabilities(h,parent_logs.as_deref(),strength)?;let mut local=self.group_tokens(h,target_group,prior.as_deref(),strength)?;let confidence=groups[target_group]*local[target-self.group_range(target_group).start];
  let mut order=(0..groups.len()).collect::<Vec<_>>();order.sort_by(|&a,&b|groups[b].total_cmp(&groups[a]).then(a.cmp(&b)));let mut best=(0usize,-1f32);
  for g in order{if groups[g]<best.1{break;}let other;let row=if g==target_group{&local}else{other=self.group_tokens(h,g,prior.as_deref(),strength)?;&other};let start=self.group_range(g).start;for(i,&p)in row.iter().enumerate(){let id=start+i;let value=groups[g]*p;if value>best.1||value==best.1&&id<best.0{best=(id,value);}}}
  groups[target_group]-=1.;let target_local=target-self.group_range(target_group).start;local[target_local]-=1.;let mut dh=vec![0.;d];let mut d_strength=0f32;let n=groups.len();
  for(g,&residual)in groups.iter().enumerate(){let row=at+g*d;grad[at+n*d+g]+=residual;numerics::axpy(&mut grad[row..row+d],h,residual);numerics::axpy(&mut dh,&self.weights[row..row+d],residual);if let Some(logs)=&parent_logs{d_strength+=residual*logs[g];}}
  for(i,&residual)in local.iter().enumerate(){let id=self.group_range(target_group).start+i;let row=id*d;grad[bias+id]+=residual;let scaled=residual*self.tied_output_scale();numerics::axpy(&mut grad[row..row+d],h,scaled);numerics::axpy(&mut dh,&self.weights[row..row+d],scaled);if let Some(logs)=&prior{d_strength+=residual*logs[id];}}
  if let Some(gate)=self.prior_gate_offset(){let dz=d_strength*strength*(1.-strength/2.);numerics::axpy(&mut grad[gate..gate+d],h,dz);grad[gate+d]+=dz;numerics::axpy(&mut dh,&self.weights[gate..gate+d],dz);}Ok((confidence,best.0,dh))
 }
 fn initialize_group_rows(weights:&[f32],v:usize,d:usize,bias:usize)->Vec<f32>{let w=super::factored_output::group_width(v);let n=super::factored_output::groups(v);let mut output=vec![0.;n*(d+1)];for g in 0..n{let start=g*w;let end=(start+w).min(v);let max=weights[bias+start..bias+end].iter().copied().fold(f32::NEG_INFINITY,f32::max);let total=weights[bias+start..bias+end].iter().map(|&b|f64::from(b-max).exp()).sum::<f64>();output[n*d+g]=max+total.ln()as f32;for id in start..end{let p=(f64::from(weights[bias+id]-max).exp()/total)as f32;numerics::axpy(&mut output[g*d..(g+1)*d],&weights[id*d..(id+1)*d],p);}}output}

 fn prior_strength(&self,h:&[f32])->f32{if let Some(at)=self.prior_gate_offset(){let d=self.identity.architecture.width;let z=numerics::dot(&self.weights[at..at+d],h)+self.weights[at+d];if z>=0.{2./(1.+(-z).exp())}else{let e=z.exp();2.*e/(1.+e)}}else{1.}}

 pub fn pin_source(&self)->&str{&self.identity.fitting_digest}
 pub fn target_count(&self)->u64{self.identity.trained_targets}
 pub fn update_count(&self)->u64{self.identity.updates}
 pub fn parameter_count(&self)->usize{self.weights.len()}
 pub fn checkpoint_format(&self)->&'static str{if self.identity.preference.is_some()||!self.identity.preference_source_digests.is_empty(){"ASTTRF02-f32"}else{"ASTTRF01-f32"}}
 pub fn completed(&self)->bool{self.identity.fit_complete&&self.identity.consolidation.as_ref().is_none_or(|v|v.replayed_targets==v.requested_targets)&&self.identity.preference.as_ref().is_none_or(preference::PreferenceState::completed)}
 pub fn freeze_inference(&mut self){self.first=Vec::new();self.second=Vec::new();}
 pub fn context(&self)->usize{self.identity.architecture.context}
 fn valid(&self,memory:u64,training:bool)->Result<()>{
  let a=&self.identity.architecture;let v=self.identity.pieces.len();let n=a.count(v)?;
  if self.identity.preference.as_ref().is_some_and(|p|!p.valid())||self.identity.preference_source_digests.iter().any(|p|p.len()!=64||!p.bytes().all(|b|b.is_ascii_hexdigit())){return Err("E_INTEGRITY: native original preference state".into());}if self.identity.tied_output_base_width>a.width{return Err("E_INTEGRITY: native tied output width migration identity".into());}
  if self.weights.len()!=n||self.weights.iter().any(|w|!w.is_finite())||training&&(self.first.len()!=n||self.second.len()!=n||self.first.iter().any(|v|!v.is_finite())||self.second.iter().any(|v|!v.is_finite()||*v<0.))||self.identity.fit_complete&&(self.identity.trained_targets==0||self.identity.updates==0||self.identity.source_ids.is_empty()||self.identity.source_text_digests.is_empty())||self.identity.pieces.len()!=BASE+self.identity.merges.len()||self.identity.fitting_digest.len()!=64||!self.identity.loss.is_finite()||self.identity.study.architecture!=*a||!self.identity.study.context_alignment_weight.is_finite()||self.identity.study.context_alignment_weight<0.{return Err("E_INTEGRITY: native transformer checkpoint".into());}
  if self.identity.lifetime_replayed_targets>self.identity.trained_targets||self.identity.consolidation.as_ref().is_some_and(|x|!self.identity.fit_complete||x.ledger!=self.identity.fitting_digest||x.plan.len()!=64||x.requested_targets==0||x.replayed_targets>x.requested_targets||!x.rate_scale.is_finite()||x.rate_scale<=0.||x.rate_scale>1.){return Err("E_INTEGRITY: original native consolidation continuation".into());}
  if self.prior.is_some()!=self.identity.source_prior.is_some()||self.prior.as_ref().is_some_and(|p|self.identity.source_prior.as_ref().is_none_or(|m|m.packed_sha256!=p.metadata.packed_sha256)){return Err("E_INTEGRITY: transformer source prior component changed".into());}if a.resident(v,1,training).saturating_add(self.prior_resident())>memory{return Err(mem_error());}
  for i in 0..BASE{if self.identity.pieces[i]!=(if i<256{vec![i as u8]}else{vec![]}){return Err("E_INTEGRITY: native transformer byte identity".into());}}
  for(i,&(x,y))in self.identity.merges.iter().enumerate(){let id=BASE+i;if x>=id||y>=id||x==BOS||x==EOS||y==BOS||y==EOS||self.identity.pieces[id]!=[self.identity.pieces[x].as_slice(),self.identity.pieces[y].as_slice()].concat(){return Err("E_INTEGRITY: native transformer original merge identity".into());}}
  Ok(())
 }
 pub fn initialize(rows:&[Example],study:Study,memory:u64,mut work:u64,c:&AtomicBool)->Result<Self>{
  cancelled(c)?;if rows.is_empty()||rows.iter().any(|r|r.text.is_empty()||r.source.is_empty())||!study.learning_rate.is_finite()||study.learning_rate<=0.||study.learning_rate>0.1||study.epochs==0||study.batch_target_tokens==0||!study.context_alignment_weight.is_finite()||study.context_alignment_weight<0.{return Err("E_INPUT: exact original transformer acquisition policy".into());}
  let a=&study.architecture;let (pieces,merges)=vocab(rows,a.vocabulary,&mut work,memory,c)?;let v=pieces.len();let n=a.count(v)?;
  if a.resident(v,a.context,true).saturating_add(source_resident_bytes(rows))>memory{return Err(mem_error());}let d=a.width;let f=a.feed_forward;
  let mut rng=study.seed;let mut uniform=||{rng=rng.wrapping_add(0x9e3779b97f4a7c15);let mut z=rng;z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);z^=z>>31;((z>>40) as f32/(1u32<<24)as f32*2.-1.)};
  let mut weights=vec![0.;n];for x in &mut weights[..v*d]{*x=uniform()*(3./d as f32).sqrt();}
  let stride=a.stride().unwrap();for layer in 0..a.layers{let start=v*d+layer*stride;for (i,x)in weights[start..start+stride].iter_mut().enumerate(){let denom=if i<4*d*d{d}else if i<4*d*d+d*f{d+f}else{d+f};let attenuation=if (3*d*d..4*d*d).contains(&i)||i>=4*d*d+d*f{(2.*a.layers as f32).sqrt().recip()}else{1.};*x=uniform()*(6./denom as f32).sqrt()*attenuation;}}
  let mut counts=vec![0.5f64;v];let mut source_ids=BTreeSet::new();let mut source_text_digests=BTreeSet::new();let max=rows.iter().map(|r|r.text.len().max(r.prefix.len())).max().unwrap_or(0);let encoder=indexed_tokenizer::Encoder::new(&merges,max,true);
  for row in rows{cancelled(c)?;take_work(&mut work,encoder.work_extent(row.text.len()))?;for id in encoder.encode(&row.text){counts[id]+=1.;}if row.original_terminal_target(){counts[EOS]+=1.;}source_ids.insert(hash(row.source.as_bytes()));source_text_digests.insert(hash(row.text.as_bytes()));if row.has_original_context(){source_text_digests.insert(hash(row.prefix.as_bytes()));}source_text_digests.insert(row.content_digest());}
  let total=counts.iter().sum::<f64>();for(i,count)in counts.into_iter().enumerate(){weights[n-v+i]=(count/total).ln()as f32;}
  if a.hierarchical_output{let count=super::factored_output::groups(v)*(d+1);let at=n-v-if a.adaptive_source_prior{d+1}else{0}-count;let initial=Self::initialize_group_rows(&weights,v,d,n-v);weights[at..at+count].copy_from_slice(&initial);}
  let identity=Identity{architecture:a.clone(),pieces,merges,fitting_digest:digest_rows(rows),active_fit_digest:None,source_ids,source_text_digests,trained_targets:0,updates:0,loss:0.,fit_complete:false,study,cursor:Cursor{epoch:0,row:0,next_target:0},source_prior:None,context_alignment_pairs:0,context_response_pairs:0,consolidation:None,lifetime_replayed_targets:0,tied_output_base_width:0,preference:None,preference_source_digests:BTreeSet::new()};
  let model=Self{identity,weights,first:vec![0.;n],second:vec![0.;n],prior:None};model.valid(memory,true)?;Ok(model)
 }
 fn forward(&self,ids:&[usize],offset:usize,c:&AtomicBool)->Result<Forward>{
  let a=&self.identity.architecture;let d=a.width;let f=a.feed_forward;let t=ids.len();let heads=a.heads;let width=d/heads;
  let mut x=ids.iter().map(|&id|self.weights[id*d..(id+1)*d].to_vec()).collect::<Vec<_>>();let mut layers=Vec::with_capacity(a.layers);
  for l in 0..a.layers{cancelled(c)?;let [oq,ok,ov,oo,of1,of2]=self.offsets(l);
   let (norm,inv):(Vec<_>,Vec<_>)=x.iter().map(|v|rms(v)).unzip();
   let mut q=Vec::with_capacity(t);let mut k=Vec::with_capacity(t);let mut v=Vec::with_capacity(t);
   for (i,u)in norm.iter().enumerate(){let mut qq=mat(&self.weights[oq..oq+d*d],u,d);let mut kk=mat(&self.weights[ok..ok+d*d],u,d);rotate(&mut qq,heads,offset+i,false);rotate(&mut kk,heads,offset+i,false);q.push(qq);k.push(kk);v.push(mat(&self.weights[ov..ov+d*d],u,d));}
   let mut probs=Vec::with_capacity(t);let mut mix=Vec::with_capacity(t);let scale=(width as f32).sqrt().recip();
   for i in 0..t{cancelled(c)?;let mut p=Vec::with_capacity(heads);let mut y=vec![0.;d];
    for h in 0..heads{let s=h*width;let z=s+width;let start=(i+1).saturating_sub(a.context);let mut scores=(start..=i).map(|j|numerics::dot(&q[i][s..z],&k[j][s..z])*scale).collect::<Vec<_>>();softmax(&mut scores)?;for(j,&w)in scores.iter().enumerate(){numerics::axpy(&mut y[s..z],&v[start+j][s..z],w);}p.push(scores);}
    probs.push(p);mix.push(y);
   }
   let mut residual=x;for(i,vector)in residual.iter_mut().enumerate(){sum_into(vector,&mat(&self.weights[oo..oo+d*d],&mix[i],d));}
   let(norm2,inv2):(Vec<_>,Vec<_>)=residual.iter().map(|v|rms(v)).unzip();let mut pre=Vec::with_capacity(t);let mut act=Vec::with_capacity(t);
   for(i,y)in residual.iter_mut().enumerate(){let z=mat(&self.weights[of1..of1+f*d],&norm2[i],f);let b=z.iter().copied().map(gelu).collect::<Vec<_>>();sum_into(y,&mat(&self.weights[of2..of2+d*f],&b,d));pre.push(z);act.push(b);}
   x=residual;layers.push(BlockTrace{norm,inv,q,k,v,prob:probs,mix,norm2,inv2,pre,act});
  }
  let(hidden,final_inv):(Vec<_>,Vec<_>)=x.iter().map(|v|rms(v)).unzip();Ok(Forward{layers,hidden,final_inv})
 }
 fn distribution(&self,h:&[f32])->Result<Vec<f32>>{self.distribution_with_prior(h,&[],None)}
 fn distribution_with_prior(&self,h:&[f32],history:&[usize],own_source_fold:Option<usize>)->Result<Vec<f32>>{self.distribution_parts(h,history,own_source_fold).map(|p|p.0)}
 fn distribution_parts(&self,h:&[f32],history:&[usize],own_source_fold:Option<usize>)->Result<(Vec<f32>,Option<Vec<f32>>,f32)>{
  let d=self.identity.architecture.width;let v=self.identity.pieces.len();let strength=self.prior_strength(h);let raw_prior=self.prior.as_ref().map(|prior|prior.probabilities(history,own_source_fold));let parent=if self.identity.architecture.hierarchical_output{self.group_parent_logs(raw_prior.as_deref())}else{None};let prior=raw_prior.map(|p|p.into_iter().map(|p|p.max(1e-20).ln()).collect::<Vec<_>>());
  if self.identity.architecture.hierarchical_output{let groups=self.group_probabilities(h,parent.as_deref(),strength)?;let mut p=Vec::with_capacity(v);for(g,&gp)in groups.iter().enumerate(){p.extend(self.group_tokens(h,g,prior.as_deref(),strength)?.into_iter().map(|lp|gp*lp));}return Ok((p,prior,strength));}
  let mut p=matrix_rows(&self.weights[..v*d],d).zip(&self.weights[self.bias()..]).map(|(row,&b)|numerics::dot(row,h)*self.tied_output_scale()+b).collect::<Vec<_>>();
  if let Some(logs)=&prior{for(logit,&log)in p.iter_mut().zip(logs){*logit+=strength*log;}}softmax(&mut p)?;Ok((p,prior,strength))
 }
 fn backward(&self,ids:&[usize],offset:usize,labels:&[usize],first_target_index:usize,forward:&Forward,grad:&mut[f32],c:&AtomicBool,own_source_fold:Option<usize>)->Result<(f64,usize,usize)>{
  let d=self.identity.architecture.width;let t=ids.len();let bias=self.bias();let mut dy=vec![vec![0.;d];t];let mut loss=0f64;let mut targets=0usize;let mut correct=0usize;
  for i in 0..t{cancelled(c)?;if offset+i+1<first_target_index{continue;}let target=labels[i];let h=&forward.hidden[i];if self.identity.architecture.hierarchical_output{let(confidence,best,dh)=self.hierarchical_target_backward(h,&ids[..=i],own_source_fold,target,grad)?;loss-=f64::from(confidence.max(1e-20).ln());correct+=usize::from(best==target);targets+=1;dy[i]=rms_rev(&dh,h,forward.final_inv[i]);continue;}let(mut p,prior_logs,prior_strength)=self.distribution_parts(h,&ids[..=i],own_source_fold)?;let confidence=p[target];loss-=f64::from(confidence.max(1e-20).ln());if p.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1)).is_some_and(|(j,_)|j==target){correct+=1;}targets+=1;p[target]-=1.;let mut dh=vec![0.;d];for(id,&g)in p.iter().enumerate(){grad[bias+id]+=g;let scaled=g*self.tied_output_scale();numerics::axpy(&mut grad[id*d..(id+1)*d],h,scaled);numerics::axpy(&mut dh,&self.weights[id*d..(id+1)*d],scaled);}if let(Some(at),Some(logs))=(self.prior_gate_offset(),prior_logs){let dz=numerics::dot(&p,&logs)*prior_strength*(1.-prior_strength/2.);numerics::axpy(&mut grad[at..at+d],h,dz);grad[at+d]+=dz;numerics::axpy(&mut dh,&self.weights[at..at+d],dz);}dy[i]=rms_rev(&dh,h,forward.final_inv[i]);}
  self.propagate_hidden(ids,offset,forward,grad,dy,c)?;Ok((loss,targets,correct))
 }
 fn propagate_hidden(&self,ids:&[usize],offset:usize,forward:&Forward,grad:&mut[f32],mut dy:Vec<Vec<f32>>,c:&AtomicBool)->Result<()>{
  let a=&self.identity.architecture;let d=a.width;let f=a.feed_forward;let t=ids.len();let heads=a.heads;let width=d/heads;
  for l in (0..a.layers).rev(){cancelled(c)?;let tr=&forward.layers[l];let [oq,ok,ov,oo,of1,of2]=self.offsets(l);let mut dx=dy;let mut dmix=vec![vec![0.;d];t];
   for i in 0..t{let mut da=vec![0.;f];mat_rev(&self.weights[of2..of2+d*f],&tr.act[i],&dx[i],&mut grad[of2..of2+d*f],&mut da);
    for(j,g)in da.iter_mut().enumerate(){*g*=gelu_derivative(tr.pre[i][j]);}
    let mut dn=vec![0.;d];mat_rev(&self.weights[of1..of1+f*d],&tr.norm2[i],&da,&mut grad[of1..of1+f*d],&mut dn);sum_into(&mut dx[i],&rms_rev(&dn,&tr.norm2[i],tr.inv2[i]));
    mat_rev(&self.weights[oo..oo+d*d],&tr.mix[i],&dx[i],&mut grad[oo..oo+d*d],&mut dmix[i]);
   }
   let mut dq=vec![vec![0.;d];t];let mut dk=dq.clone();let mut dv=dq.clone();let scale=(width as f32).sqrt().recip();
   for i in 0..t{cancelled(c)?;for h in 0..heads{let s=h*width;let z=s+width;let p=&tr.prob[i][h];let start=(i+1).saturating_sub(a.context);let mut dg=Vec::with_capacity(p.len());for(local,&weight)in p.iter().enumerate(){let j=start+local;dg.push(numerics::dot(&dmix[i][s..z],&tr.v[j][s..z]));numerics::axpy(&mut dv[j][s..z],&dmix[i][s..z],weight);}
    let dot=numerics::dot(&dg,p);for(local,&weight)in p.iter().enumerate(){let j=start+local;let g=weight*(dg[local]-dot)*scale;numerics::axpy(&mut dq[i][s..z],&tr.k[j][s..z],g);numerics::axpy(&mut dk[j][s..z],&tr.q[i][s..z],g);}
   }}
   for i in 0..t{rotate(&mut dq[i],heads,offset+i,true);rotate(&mut dk[i],heads,offset+i,true);let mut dn=vec![0.;d];mat_rev(&self.weights[oq..oq+d*d],&tr.norm[i],&dq[i],&mut grad[oq..oq+d*d],&mut dn);mat_rev(&self.weights[ok..ok+d*d],&tr.norm[i],&dk[i],&mut grad[ok..ok+d*d],&mut dn);mat_rev(&self.weights[ov..ov+d*d],&tr.norm[i],&dv[i],&mut grad[ov..ov+d*d],&mut dn);sum_into(&mut dx[i],&rms_rev(&dn,&tr.norm[i],tr.inv[i]));}
   dy=dx;
  }
  for(i,&id)in ids.iter().enumerate(){sum_into(&mut grad[id*d..(id+1)*d],&dy[i]);}
  Ok(())
 }
 /// Real original context-response alignment, independent of next-token
 /// loss. Same-language correspondence negatives originate in different
 /// source groups; this is a source pairing task, not a factual contradiction
 /// or a manufactured reply. The exact shared transformer receives both
 /// contextual and generation gradients. No held-out rows enter this path.
 fn original_context_alignment(&self,segments:[&[usize];4],grad:&mut[f32],scale:f32,c:&AtomicBool)->Result<f64>{
  let d=self.identity.architecture.width;let mut traces=Vec::with_capacity(4);let mut units=Vec::with_capacity(4);let mut norms=Vec::with_capacity(4);
  // The four original segments are independent forward observations of
  // the same immutable numerical state. Physical CPU parallelism does not
  // alter their order, target labels, or shared reverse derivative.
  let workers=std::thread::available_parallelism().map_or(1,usize::from).min(segments.len());
  let mut original_traces=Vec::with_capacity(segments.len());
  for group in segments.chunks(workers){let result=std::thread::scope(|scope|{
   let handles=group.iter().map(|&ids|scope.spawn(move||self.forward(ids,0,c))).collect::<Vec<_>>();
   handles.into_iter().map(|h|h.join().map_err(|_|"E_NUMERIC: original context observation worker terminated".to_owned())?).collect::<Result<Vec<_>>>()
  })?;original_traces.extend(result);}
  for trace in original_traces{
   let mut sum=vec![0.;d];for h in &trace.hidden{sum_into(&mut sum,h);}
   let norm=numerics::dot(&sum,&sum).sqrt().max(1e-8);let unit=sum.into_iter().map(|x|x/norm).collect::<Vec<_>>();
   traces.push(trace);units.push(unit);norms.push(norm);
  }
  let temperature=0.1f32;let mut derivative=vec![vec![0.;d];4];let mut loss=0f64;
  // Match each of two original contexts to its response, and vice versa.
  // The competing original response is not labeled false or impossible.
  for direction in 0..2{let (left,right)=if direction==0{(0,2)}else{(2,0)};for i in 0..2{
   let l=left+i;let mut p=(0..2).map(|j|numerics::dot(&units[l],&units[right+j])/temperature).collect::<Vec<_>>();softmax(&mut p)?;
   loss-=f64::from(p[i].max(1e-20).ln())/4.;p[i]-=1.;
   for(j,&g)in p.iter().enumerate(){let r=right+j;let g=g*scale/(4.*temperature);numerics::axpy(&mut derivative[l],&units[r],g);numerics::axpy(&mut derivative[r],&units[l],g);}
  }}
  for i in 0..4{let trace=&traces[i];let dot=numerics::dot(&derivative[i],&units[i]);let pooled=derivative[i].iter().zip(&units[i]).map(|(&g,&u)|(g-dot*u)/norms[i]).collect::<Vec<_>>();
   let dy=trace.hidden.iter().zip(&trace.final_inv).map(|(h,&inv)|rms_rev(&pooled,h,inv)).collect::<Vec<_>>();
   self.propagate_hidden(segments[i],0,trace,grad,dy,c)?;
  }
  Ok(loss)
 }
 /// Contrast actual conditional generation likelihood for the two original
 /// context/response correspondences. Unlike a contextless language loss,
 /// this differentiates the correct original answer from another real answer
 /// drawn from a different source. Both source pairs receive positive
 /// supervision; no generated answer or independent evaluation is fitted.
 fn original_causal_response_correspondence(&self,contexts:[&[usize];2],targets:[&[usize];2],role:&[usize],folds:[Option<usize>;2],grad:&mut[f32],scale:f32,c:&AtomicBool)->Result<f64>{self.original_causal_response_correspondence_with_current(contexts,targets,[role,role],false,folds,grad,scale,c)}
 fn original_causal_response_correspondence_with_current(&self,contexts:[&[usize];2],targets:[&[usize];2],current:[&[usize];2],matched_history_only:bool,folds:[Option<usize>;2],grad:&mut[f32],scale:f32,c:&AtomicBool)->Result<f64>{
  let mut losses=[[0f64;2];2];let mut counts=[[0usize;2];2];let mut derivatives=Vec::with_capacity(4);
  let cell=|i:usize,j:usize|->Result<(f64,usize,Vec<f32>)>{cancelled(c)?;
   let mut sequence=Vec::with_capacity(contexts[i].len()+current[j].len()+targets[j].len());sequence.extend_from_slice(contexts[i]);sequence.extend_from_slice(current[j]);let first=sequence.len();sequence.extend_from_slice(targets[j]);
   if first==0||targets[j].is_empty()||sequence.len()-1>self.identity.architecture.context{return Err("E_RESOURCE: native original causal correspondence extent".into());}
   let input=&sequence[..sequence.len()-1];let forward=self.forward(input,0,c)?;let mut derivative=vec![0.;self.weights.len()];let(loss,count,_)=self.backward(input,0,&sequence[1..],first,&forward,&mut derivative,c,folds[j])?;
   if count!=targets[j].len(){return Err("E_INTEGRITY: original conditional response targets changed".into());}Ok((loss/count as f64,count,derivative))};
  // Fit admission already budgets four full traces and four parameter-sized
  // gradients. Execute only as many independent cells as physical CPU
  // availability permits. Collect in original row-major order so reductions
  // retain the same reproducible numerical semantics.
  let workers=std::thread::available_parallelism().map_or(1,usize::from).min(4);let cells=[(0,0),(0,1),(1,0),(1,1)];
  for group in cells.chunks(workers){let result=std::thread::scope(|scope|{let cell=&cell;let handles=group.iter().map(|&(i,j)|scope.spawn(move||cell(i,j))).collect::<Vec<_>>();handles.into_iter().map(|h|h.join().map_err(|_|"E_NUMERIC: original conditional response worker terminated".to_owned())?).collect::<Result<Vec<_>>>()})?;
   for (&(i,j),(loss,count,derivative)) in group.iter().zip(result){losses[i][j]=loss;counts[i][j]=count;derivatives.push(derivative);}}

  let mut coefficients=[[0f32;2];2];let mut objective=0f64;
  // For a genuine history counterfactual, compare only columns: each keeps
  // the exact same current utterance, response and source role. A row-wise
  // comparison would confuse changes to the current request with history.
  let directions=if matched_history_only{1..2}else{0..2};let divisor=if matched_history_only{2.}else{4.};
  for direction in directions{for i in 0..2{let mut p=(0..2).map(|j|-(if direction==0{losses[i][j]}else{losses[j][i]})as f32).collect::<Vec<_>>();softmax(&mut p)?;objective-=f64::from(p[i].max(1e-20).ln())/f64::from(divisor);p[i]-=1.;
   for(j,&g)in p.iter().enumerate(){if direction==0{coefficients[i][j]-=g/divisor;}else{coefficients[j][i]-=g/divisor;}}
  }}
  for i in 0..2{for j in 0..2{numerics::axpy(grad,&derivatives[i*2+j],scale*coefficients[i][j]/counts[i][j]as f32);}}
  Ok(objective)
 }
 fn update(&mut self,gradient:&[f32],targets:usize)->Result<()>{self.update_scaled(gradient,targets,1.)}
 fn update_scaled(&mut self,gradient:&[f32],targets:usize,rate_scale:f32)->Result<()>{
  if targets==0{return Ok(());}let inv=1./targets as f64;let norm=gradient.iter().map(|&g|(f64::from(g)*inv).powi(2)).sum::<f64>().sqrt();if !norm.is_finite(){return Err("E_NUMERIC: native transformer derivative norm".into());}
  let clip=(1./norm.max(1.)*inv)as f32;let update=self.identity.updates.saturating_add(1);let correction1=1.-0.9f64.powf(update as f64);let correction2=1.-0.999f64.powf(update as f64);
  let warm=(update as f64/64.).min(1.);let rate=f64::from(self.identity.study.learning_rate)*warm*f64::from(rate_scale);
  for i in 0..self.weights.len(){let g=gradient[i]*clip;self.first[i]=0.9*self.first[i]+0.1*g;self.second[i]=0.999*self.second[i]+0.001*g*g;let step=rate*((f64::from(self.first[i])/correction1)/((f64::from(self.second[i])/correction2).sqrt()+1e-8)+if i<self.bias(){0.01*f64::from(self.weights[i])}else{0.});let w=f64::from(self.weights[i])-step;if !w.is_finite(){return Err("E_NUMERIC: native transformer Adam successor".into());}self.weights[i]=w as f32;}
  self.identity.updates=update;self.identity.trained_targets=self.identity.trained_targets.saturating_add(targets as u64);Ok(())
 }
 /// Match the streaming network's actual causal receptive field during
 /// fitting. A finite stack's earlier keys and values depend on more than
 /// one attention window. Carry the exact original prefix required by
 /// every supervised target; never supervise the carried text again.
 fn original_target_span_limit(&self)->usize{let a=&self.identity.architecture;if self.identity.study.exact_retained_context_training&&self.identity.study.adaptive_original_batch_span{self.identity.study.batch_target_tokens.max(1)}else{(a.context/2).max(1)}}
 fn training_span(&self,pos:usize,total:usize)->(usize,usize){self.training_span_for_batch(pos,total,0,self.original_target_span_limit())}
 fn training_span_for_batch(&self,pos:usize,total:usize,batch:usize,physical_targets:usize)->(usize,usize){
  let a=&self.identity.architecture;let mut stride=(a.context/2).max(1);
  if self.identity.study.exact_retained_context_training&&self.identity.study.adaptive_original_batch_span{stride=physical_targets.max(1).min(self.identity.study.batch_target_tokens.saturating_sub(batch).max(1));}
  if self.identity.study.exact_retained_context_training{(pos.saturating_sub(self.receptive_tokens()),total.min(pos.saturating_add(stride)))}else{let start=pos.saturating_sub(stride);(start,total.min(start.saturating_add(a.context).saturating_add(1)))}
 }
 fn training_trace_extent_for_targets(&self,targets:usize)->usize{let a=&self.identity.architecture;if self.identity.study.exact_retained_context_training{self.receptive_tokens().saturating_add(targets.max(1))}else{a.context}}
 fn training_trace_extent(&self)->usize{self.training_trace_extent_for_targets(self.original_target_span_limit())}
 fn fit_memory_for_targets(&self,rows:&[Example],targets:usize)->u64{self.identity.architecture.resident(self.identity.pieces.len(),self.training_trace_extent_for_targets(targets),true).saturating_add(source_resident_bytes(rows)).saturating_add(self.prior_resident()).saturating_add((self.weights.len()as u64).saturating_mul(16))}
 /// A physical grant chooses the contiguous supervised block, not the
 /// original context. This avoids replaying the same causal field every half
 /// attention window within one unchanged optimizer batch. When resources
 /// shrink, the target block shrinks without discarding earlier context.
 fn admitted_target_span(&self,rows:&[Example],memory:u64,alignment_extra:u64)->Result<usize>{
  let max=self.original_target_span_limit();if !self.identity.study.exact_retained_context_training||!self.identity.study.adaptive_original_batch_span{return Ok(max);}
  let minimum=self.fit_memory_for_targets(rows,1);if minimum>memory{return Err(mem_error());}
  let reserve=if minimum.saturating_add(alignment_extra)<=memory{alignment_extra}else{0};let available=memory.saturating_sub(reserve);let mut lo=1;let mut hi=max;
  while lo<hi{let mid=lo+(hi-lo+1)/2;if self.fit_memory_for_targets(rows,mid)<=available{lo=mid}else{hi=mid-1;}}Ok(lo)
 }
 fn training_span_work(&self,n:usize,targets:usize)->u64{let a=&self.identity.architecture;let v=self.identity.pieces.len();a.work(v,n,targets,true).saturating_add((self.weights.len()as u64).saturating_mul(32)).saturating_add(if self.prior.is_some(){(v as u64).saturating_mul(targets as u64).saturating_mul(32)}else{0})}
 /// Continue only original causal targets. Rolling source windows preserve
 /// prior text as context and never supervise it a second time. The exact
 /// optimizer and source cursor settle at each actual batch boundary.
 pub fn fit_quantum(&mut self,rows:&[Example],memory:u64,mut work:u64,c:&AtomicBool)->Result<Value>{
  self.valid(memory,true)?;if self.identity.fit_complete||digest_rows(rows)!=self.identity.active_fit_digest.as_deref().unwrap_or(&self.identity.fitting_digest){return Err("E_REVISION: exact original transformer study source required".into());}
  let a=self.identity.architecture.clone();let v=self.identity.pieces.len();if (if self.identity.study.exact_retained_context_training&&self.identity.study.adaptive_original_batch_span{self.minimum_fit_memory(rows)}else{a.resident(v,self.training_trace_extent(),true).saturating_add(source_resident_bytes(rows)).saturating_add(self.prior_resident())})>memory{return Err(mem_error());}
  let max=rows.iter().map(|r|r.prefix.len().max(r.text.len())).max().unwrap_or(0);let merges=self.identity.merges.clone();let encoder=indexed_tokenizer::Encoder::new(&merges,max,true);let mut grad=vec![0.;self.weights.len()];let mut batch=0usize;let mut count=0usize;let mut correct=0usize;let mut loss=0f64;let mut alignment_loss=0f64;let mut alignment_pairs=0u64;let mut response_loss=0f64;let mut response_pairs=0u64;let mut history_response_pairs=0u64;let mut batch_aligned=false;
  let order_charge=if self.identity.study.balanced_original_source_order{source_resident_bytes(rows)/16+(rows.len()as u64).saturating_mul(1024)}else{0};if order_charge>work{return Err(format!("E_RESOURCE: native original source ordering needs {order_charge} work units"));}work-=order_charge;
  let balanced=self.identity.study.balanced_original_source_order;let ordering_source=self.identity.active_fit_digest.as_deref().unwrap_or(&self.identity.fitting_digest).to_owned();let ordered=|epoch|if balanced{Self::interleaved_original_order(rows,&ordering_source,epoch,true,c)}else{Ok((0..rows.len()).collect::<Vec<_>>())};let mut order=ordered(self.identity.cursor.epoch)?;
  let alignment_weight=self.identity.study.context_alignment_weight;let mut contexts=BTreeMap::<&str,Vec<usize>>::new();
  if alignment_weight>0.{for (position,row) in rows.iter().enumerate(){if row.has_original_context(){contexts.entry(&row.language).or_default().push(position);}}}
  let trace_memory=a.resident(v,a.context,true).saturating_sub(self.weights.len()as u64*16);
  let context_extra=trace_memory.saturating_mul(3);let response_extra=context_extra.saturating_add(self.weights.len()as u64*16);let physical_targets=self.admitted_target_span(rows,memory,if alignment_weight>0.{response_extra}else{0})?;
  let alignment_memory=self.fit_memory_for_targets(rows,physical_targets).saturating_add(context_extra);let response_memory=alignment_memory.saturating_add(self.weights.len()as u64*16);
  while self.identity.cursor.epoch<self.identity.study.epochs{cancelled(c)?;if self.identity.cursor.row>=rows.len(){self.identity.cursor.row=0;self.identity.cursor.next_target=0;self.identity.cursor.epoch+=1;if self.identity.cursor.epoch<self.identity.study.epochs{if order_charge>work{break;}work-=order_charge;order=ordered(self.identity.cursor.epoch)?;}continue;}
   let row_index=order[self.identity.cursor.row];let row=&rows[row_index];let encode_work=encoder.work_extent(row.prefix.len()).saturating_add(encoder.work_extent(row.text.len()));if encode_work>work{break;}work-=encode_work;
   let prefix=encoder.encode(&row.prefix);let anchor=prefix.len()+1;let mut ids=std::iter::once(BOS).chain(prefix).chain(encoder.encode(&row.text)).collect::<Vec<_>>();if row.original_terminal_target(){ids.push(EOS);}
   let pos=self.identity.cursor.next_target.max(anchor);if pos>=ids.len(){self.identity.cursor.row+=1;self.identity.cursor.next_target=0;continue;}
   let(start,mut end)=self.training_span_for_batch(pos,ids.len(),batch,physical_targets);let mut charge=self.training_span_work(end-start-1,end-pos);
   // A reduced renewable grant can advance a smaller target block, but
   // cannot silently drop the original context required by that block.
   if self.identity.study.exact_retained_context_training&&charge>work{let mut low=pos.saturating_add(1);let mut high=end;while low<high{let mid=low+(high-low+1)/2;if self.training_span_work(mid-start-1,mid-pos)<=work{low=mid;}else{high=mid-1;}}end=low;charge=self.training_span_work(end-start-1,end-pos);}if charge>work{break;}work-=charge;
   let forward=self.forward(&ids[start..end-1],start,c)?;let (l,trained,right)=self.backward(&ids[start..end-1],start,&ids[start+1..end],pos,&forward,&mut grad,c,self.prior.as_ref().and_then(|p|p.original_source_fold(&row.source)))?;loss+=l;count+=trained;correct+=right;batch+=trained;
   if alignment_weight>0.&&!batch_aligned&&pos==anchor&&row.has_original_context()&&memory>=alignment_memory&&trained>0{
    if let Some(pool)=contexts.get(row.language.as_str()){
     let current=pool.partition_point(|&i|i<=row_index);let eligible=|j:usize|rows[j].source!=row.source&&rows[j].text!=row.text&&rows[j].ablated_prefix()==row.ablated_prefix();let history_pair=original_history_partition(row).is_some();let partner=(0..pool.len()).map(|n|pool[(current+n)%pool.len()]).find(|&j|eligible(j)&&(!history_pair||original_history_partition(&rows[j]).is_some())).or_else(||(0..pool.len()).map(|n|pool[(current+n)%pool.len()]).find(|&j|eligible(j)));
     if let Some(j)=partner{let other=&rows[j];
      let texts=[correspondence_context(row),correspondence_context(other),row.text.as_str(),other.text.as_str()];let encode_charge=texts.iter().map(|t|encoder.work_extent(t.len())).fold(0u64,u64::saturating_add);
      if encode_charge<=work{work-=encode_charge;let ids=texts.iter().enumerate().map(|(i,t)|{let mut ids=encoder.encode(t);if ids.len()>a.context{if i<2{ids.drain(..ids.len()-a.context);}else{ids.truncate(a.context);}}ids}).collect::<Vec<_>>();
       if ids.iter().all(|v|!v.is_empty()){
        let charge=ids.iter().map(|v|a.work(self.identity.pieces.len(),v.len(),0,true)).fold(0u64,u64::saturating_add);
        if charge<=work{work-=charge;alignment_loss+=self.original_context_alignment([&ids[0],&ids[1],&ids[2],&ids[3]],&mut grad,alignment_weight*trained as f32,c)?;alignment_pairs+=1;batch_aligned=true;
         if memory>=response_memory{
          let mut actual_history=false;
          if let (Some((h0,c0)),Some((h1,c1)))=(original_history_partition(row),original_history_partition(other)){
           let evidence=[h0,h1,c0,c1];let cost=evidence.iter().map(|t|encoder.work_extent(t.len())).fold(0u64,u64::saturating_add);
           if cost<=work{work-=cost;let hs=[encoder.encode(h0),encoder.encode(h1)];let cs=[encoder.encode(c0),encoder.encode(c1)];let available=a.context.saturating_sub(cs[0].len().max(cs[1].len()));let n=hs[0].len().min(hs[1].len()).min(available/2);let response_limit=available.saturating_sub(n);let t0=ids[2].len().min(response_limit);let t1=ids[3].len().min(response_limit);
            if n>0&&t0>0&&t1>0{let cells=[(cs[0].len(),t0),(cs[1].len(),t1),(cs[0].len(),t0),(cs[1].len(),t1)];let charge=cells.iter().map(|&(p,t)|a.work(v,n+p+t-1,t,true).saturating_add(if self.prior.is_some(){(v as u64).saturating_mul(t as u64).saturating_mul(32)}else{0})).fold(0u64,u64::saturating_add);
             if charge<=work{work-=charge;let folds=[self.prior.as_ref().and_then(|p|p.original_source_fold(&row.source)),self.prior.as_ref().and_then(|p|p.original_source_fold(&other.source))];response_loss+=self.original_causal_response_correspondence_with_current([&hs[0][hs[0].len()-n..],&hs[1][hs[1].len()-n..]],[&ids[2][..t0],&ids[3][..t1]],[&cs[0],&cs[1]],true,folds,&mut grad,alignment_weight*trained as f32,c)?;response_pairs+=1;history_response_pairs+=1;actual_history=true;}
            }
           }
          }
          if !actual_history{let role_cost=encoder.work_extent(row.ablated_prefix().len());if role_cost<=work{work-=role_cost;let role=encoder.encode(row.ablated_prefix());
           let remaining=a.context.saturating_sub(role.len());let n=ids[0].len().min(ids[1].len()).min(remaining/2);let response_limit=remaining.saturating_sub(n);let t0=ids[2].len().min(response_limit);let t1=ids[3].len().min(response_limit);
           if n>0&&t0>0&&t1>0{let cells=[t0,t1,t0,t1];let charge=cells.iter().map(|&t|a.work(v,n+role.len()+t-1,t,true).saturating_add(if self.prior.is_some(){(v as u64).saturating_mul(t as u64).saturating_mul(32)}else{0})).fold(0u64,u64::saturating_add);
            if charge<=work{work-=charge;let folds=[self.prior.as_ref().and_then(|p|p.original_source_fold(&row.source)),self.prior.as_ref().and_then(|p|p.original_source_fold(&other.source))];response_loss+=self.original_causal_response_correspondence([&ids[0][ids[0].len()-n..],&ids[1][ids[1].len()-n..]],[&ids[2][..t0],&ids[3][..t1]],&role,folds,&mut grad,alignment_weight*trained as f32,c)?;response_pairs+=1;}
           }
          }}
         }
        }
       }
      }
     }
    }
   }
   self.identity.cursor.next_target=end;if end>=ids.len(){self.identity.cursor.row+=1;self.identity.cursor.next_target=0;}
   if batch>=self.identity.study.batch_target_tokens{self.update(&grad,batch)?;grad.fill(0.);batch=0;batch_aligned=false;}
  }
  if batch>0{self.update(&grad,batch)?;}
  self.identity.context_alignment_pairs=self.identity.context_alignment_pairs.saturating_add(alignment_pairs);self.identity.context_response_pairs=self.identity.context_response_pairs.saturating_add(response_pairs);
  if count>0{self.identity.loss=loss/count as f64;}
  self.identity.fit_complete=self.identity.cursor.epoch>=self.identity.study.epochs;
  Ok(json!({"schema":"asterion.control.native-transformer-original-fit/1","actualNativeTrainedTargets":self.identity.trained_targets,"actualNativeUpdates":self.identity.updates,"actualTargetsThisGrant":count,"actualFitNextTokenAccuracyThisGrant":if count==0{0.}else{correct as f64/count as f64},"actualFitMeanCrossEntropyThisGrant":self.identity.loss,"actualFitComplete":self.completed(),"actualOriginalContextAlignmentPairsThisGrant":alignment_pairs,"actualTotalOriginalContextAlignmentPairs":self.identity.context_alignment_pairs,"actualMeanContextAlignmentLossThisGrant":(alignment_pairs>0).then(||alignment_loss/alignment_pairs as f64),"actualOriginalCausalResponseCorrespondencePairsThisGrant":response_pairs,"actualMatchedOriginalHistoryResponsePairsThisGrant":history_response_pairs,"actualTotalOriginalCausalResponseCorrespondencePairs":self.identity.context_response_pairs,"actualMeanCausalResponseCorrespondenceLossThisGrant":(response_pairs>0).then(||response_loss/response_pairs as f64),"actualContextAlignmentWeight":alignment_weight,"actualContextAlignmentPhysicalGrantAvailable":memory>=alignment_memory,"actualContextAlignmentEstimatedMemoryBytes":alignment_memory,"actualCausalResponseCorrespondenceEstimatedMemoryBytes":response_memory,"actualContextAlignmentDoesNotEstablishConversationCompetence":true,"actualOriginalSourceCursor":self.identity.cursor,"actualBalancedOriginalSourceTraversal":self.identity.study.balanced_original_source_order,"actualOriginalActiveSourceRecordIndex":order.get(self.identity.cursor.row),"actualParameters":self.weights.len(),"actualAdaptiveOriginalSourcePriorGate":self.identity.architecture.adaptive_source_prior,"actualHierarchicalNormalizedOutput":self.identity.architecture.hierarchical_output,"actualExactTargetOutputRows":if self.identity.architecture.hierarchical_output{super::factored_output::group_extent(v)}else{v},"actualExactRetainedContextTraining":self.identity.study.exact_retained_context_training,"actualAdaptiveOriginalBatchSpan":self.identity.study.adaptive_original_batch_span,"actualPhysicalSupervisedTargetBlock":physical_targets,"actualTrainingTraceExtent":self.training_trace_extent_for_targets(physical_targets),"remainingWork":work,"candidateActivated":false,"independentConversationCompetenceEstablished":false}))
 }
}

#[derive(Clone,Serialize,Deserialize)]struct LayerCache{keys:Vec<Vec<f32>>,values:Vec<Vec<f32>>}
#[derive(Clone,Serialize,Deserialize)]struct State{layers:Vec<LayerCache>,position:usize,#[serde(default)]origin:usize,hidden:Vec<f32>,#[serde(default)]history:Vec<usize>}
impl Model{
 fn state(&self)->State{State{layers:(0..self.identity.architecture.layers).map(|_|LayerCache{keys:Vec::new(),values:Vec::new()}).collect(),position:0,origin:0,hidden:vec![],history:vec![]}}
 /// A stack of finite causal attention windows has a finite exact
 /// receptive field. Retaining L*(C-1)+1 input positions is sufficient
 /// for the final hidden state AND every retained key/value in every layer.
 /// Use absolute rotary positions; earlier original source remains in the
 /// common evidence/discourse, but the learned model cannot depend on it
 /// beyond this computational field unless it is explicitly retrieved.
 fn receptive_tokens(&self)->usize{let a=&self.identity.architecture;a.layers.saturating_mul(a.context.saturating_sub(1)).saturating_add(1).max(2)}
 fn state_at(&self,origin:usize)->State{let mut state=self.state();state.origin=origin;state.position=origin;state}
 fn prefill_retained_field(&self,prefix:&[usize],c:&AtomicBool)->Result<State>{
  let total=prefix.len().saturating_add(1);let origin=total.saturating_sub(self.receptive_tokens());let mut state=self.state_at(origin);
  for i in origin..total{self.consume(&mut state,if i==0{BOS}else{prefix[i-1]},c)?;}Ok(state)
 }
 fn consume(&self,state:&mut State,id:usize,c:&AtomicBool)->Result<()> {
  cancelled(c)?;let a=&self.identity.architecture;let d=a.width;let f=a.feed_forward;let heads=a.heads;let width=d/heads;if id>=self.identity.pieces.len(){return Err("E_INTEGRITY: native transformer input token".into());}
  let mut x=self.weights[id*d..(id+1)*d].to_vec();let pos=state.position;
  for l in 0..a.layers{cancelled(c)?;let [oq,ok,ov,oo,of1,of2]=self.offsets(l);let (n,_)=rms(&x);let mut q=mat(&self.weights[oq..oq+d*d],&n,d);let mut k=mat(&self.weights[ok..ok+d*d],&n,d);rotate(&mut q,heads,pos,false);rotate(&mut k,heads,pos,false);let v=mat(&self.weights[ov..ov+d*d],&n,d);let cache=&mut state.layers[l];if cache.keys.len()>=a.context{cache.keys.remove(0);cache.values.remove(0);}cache.keys.push(k);cache.values.push(v);let mut mix=vec![0.;d];let scale=(width as f32).sqrt().recip();for h in 0..heads{let s=h*width;let z=s+width;let mut scores=cache.keys.iter().map(|k|numerics::dot(&q[s..z],&k[s..z])*scale).collect::<Vec<_>>();softmax(&mut scores)?;for(j,&p)in scores.iter().enumerate(){numerics::axpy(&mut mix[s..z],&cache.values[j][s..z],p);}}
   sum_into(&mut x,&mat(&self.weights[oo..oo+d*d],&mix,d));let(n,_)=rms(&x);let f1=mat(&self.weights[of1..of1+f*d],&n,f).into_iter().map(gelu).collect::<Vec<_>>();sum_into(&mut x,&mat(&self.weights[of2..of2+d*f],&f1,d));
  }state.position=state.position.saturating_add(1);state.hidden=rms(&x).0;state.history.push(id);if state.history.len()>2{state.history.remove(0);}Ok(())
 }
 fn state_valid(&self,s:&State)->bool{let a=&self.identity.architecture;s.origin<=s.position&&s.layers.len()==a.layers&&s.history.len()==s.position.saturating_sub(s.origin).min(2)&&s.history.iter().all(|&id|id<self.identity.pieces.len())&&(s.hidden.len()==a.width||s.position==s.origin&&s.hidden.is_empty())&&s.hidden.iter().all(|v|v.is_finite())&&s.layers.iter().all(|l|l.keys.len()==l.values.len()&&l.keys.len()==s.position.saturating_sub(s.origin).min(a.context)&&l.keys.iter().chain(&l.values).all(|x|x.len()==a.width&&x.iter().all(|v|v.is_finite())))}
 fn inference_resident(&self,beams:usize,source_bytes:usize)->u64{let a=&self.identity.architecture;let cache=(a.layers as u64).saturating_mul(a.context as u64).saturating_mul(a.width as u64).saturating_mul(8).saturating_mul(beams as u64).saturating_mul(8);(self.weights.len()as u64).saturating_mul(4).saturating_add(cache).saturating_add((source_bytes as u64).saturating_mul(16)).saturating_add((self.identity.pieces.len()as u64).saturating_mul(64)).saturating_add(self.prior_resident())}
 fn consume_work(&self)->u64{let a=&self.identity.architecture;let d=a.width as u64;let f=a.feed_forward as u64;(a.layers as u64).saturating_mul(d*d*4+d*f*2+(a.context as u64)*d*4).saturating_mul(4)}
 fn prediction_rows_work(&self,tokens:usize,groups:usize)->u64{(tokens as u64).saturating_add(groups as u64).saturating_mul(self.identity.architecture.width as u64+8).saturating_mul(4).saturating_add(if self.prior.is_some(){(self.identity.pieces.len()as u64).saturating_mul(32)}else{0})}
 fn predict_work(&self)->u64{let v=self.identity.pieces.len();self.prediction_rows_work(v,if self.identity.architecture.hierarchical_output{super::factored_output::groups(v)}else{0})}
 fn original_ids(&self,text:&str,memory:u64,work:&mut u64)->Result<Vec<usize>>{let encoder=indexed_tokenizer::Encoder::new(&self.identity.merges,text.len(),indexed_tokenizer::Encoder::estimate(self.identity.merges.len(),text.len())<=memory/8);take_work(work,encoder.work_extent(text.len()))?;Ok(encoder.encode(text))}
 /// Measure the actual frozen tokenizer extent without running the learned
 /// matrix computation. The caller can allocate competing original contexts
 /// against the real direct-attention window instead of an assumed byte ratio.
 pub fn context_profile(&self,text:&str,memory:u64,mut work:u64,c:&AtomicBool)->Result<Value>{
  cancelled(c)?;self.valid(memory,false)?;if self.inference_resident(1,text.len())>memory{return Err(mem_error());}
  let tokens=self.original_ids(text,memory,&mut work)?.len();cancelled(c)?;
  Ok(json!({"actualEncodedOriginalTokens":tokens,"actualDirectAttentionTokens":self.identity.architecture.context,"actualEffectiveCausalReceptiveFieldTokens":self.receptive_tokens(),"remainingWork":work}))
 }
 pub fn represent(&self,pin:&str,text:&str,memory:u64,mut work:u64,c:&AtomicBool)->Result<Value>{self.valid(memory,false)?;if self.inference_resident(1,text.len())>memory{return Err(mem_error());}let ids=self.original_ids(text,memory,&mut work)?;let mut state=self.state();let d=self.identity.architecture.width;let mut pooled=vec![0f64;d];for(id_index,id)in std::iter::once(BOS).chain(ids.iter().copied()).enumerate(){take_work(&mut work,self.consume_work())?;self.consume(&mut state,id,c)?;if id_index>0{for(j,&v)in state.hidden.iter().enumerate(){pooled[j]+=f64::from(v);}}}
  let norm=|x:&[f64]|->Result<Vec<f32>>{let r=x.iter().map(|v|v*v).sum::<f64>().sqrt();if !r.is_finite()||r<=0.{return Err("E_NUMERIC: unresolved native transformer source vector".into());}Ok(x.iter().map(|v|(v/r)as f32).collect())};let vector=norm(&state.hidden.iter().map(|&x|f64::from(x)).collect::<Vec<_>>())?.into_iter().chain(norm(&pooled)?).collect::<Vec<_>>();
  Ok(json!({"schema":"asterion.control.native-learned-contextual-representation/2","checkpointSha256":pin,"originalTextSha256":hash(text.as_bytes()),"actualEncodedOriginalTokens":ids.len(),"actualOriginalPositionsRepresented":ids.len(),"actualFinalAndWholeSourcePooledComponents":true,"actualComponentWidth":d,"actualNativeStateVectorSha256":hash(&serde_json::to_vec(&vector).map_err(|e|e.to_string())?),"actualNativeStateVector":vector,"actualNativeNumericalContextObserved":true,"actualSemanticEquivalenceEstablished":false,"actualExternalEffectAuthorityChanged":false,"remainingWork":work}))
 }
}
#[derive(Clone,Serialize,Deserialize)]struct Beam{tokens:Vec<usize>,state:State,log_probability:f64,cycle_penalty:f64,utf8_tail:Vec<u8>,#[serde(default,skip_serializing_if="Option::is_none")]contrast_state:Option<State>,#[serde(default,skip_serializing_if="Option::is_none")]contrast_log_probability:Option<f64>}
#[derive(Clone,Serialize,Deserialize)]struct Sentence{tokens:Vec<usize>,log_probability:f64,cycle_penalty:f64,ended:bool,#[serde(default,skip_serializing_if="Option::is_none")]original_role_log_probability:Option<f64>}
#[derive(Clone,Serialize,Deserialize)]struct ContrastReview{role_ids:Vec<usize>,role_prefill:usize,role_state:State,candidates:Vec<Sentence>,index:usize,position:usize,current_state:State,current_log:f64}
fn ordinary_search_width()->usize{2}
fn ordinary_width(v:&usize)->bool{*v==ordinary_search_width()}
#[derive(Serialize,Deserialize)]struct Decode{identity:String,step:usize,prefill:usize,beams:Vec<Beam>,completed:Vec<Sentence>,rows_scored:u64,#[serde(default,skip_serializing_if="Option::is_none")]contrast:Option<ContrastReview>,#[serde(default,skip_serializing_if="Option::is_none")]contrast_prefill:Option<usize>,#[serde(default,skip_serializing_if="zero_pairs")]group_rows_scored:u64,#[serde(default="ordinary_search_width",skip_serializing_if="ordinary_width")]search_width:usize}
fn tail(prior:&[u8],piece:&[u8])->Option<Vec<u8>>{let mut b=prior.to_vec();b.extend_from_slice(piece);match std::str::from_utf8(&b){Ok(_)=>Some(vec![]),Err(e)if e.error_len().is_none()=>Some(b[e.valid_up_to()..].to_vec()),_=>None}}
fn rank(s:&Sentence)->f64{(s.log_probability-s.cycle_penalty)/(s.tokens.len()+usize::from(s.ended)).max(1)as f64}
fn cycle_penalties(tokens:&[usize])->BTreeMap<usize,f64>{let mut out=BTreeMap::<usize,f64>::new();for n in 2..=5{if tokens.len()<=n{continue;}let suffix=&tokens[tokens.len()-n..];let mut counts=BTreeMap::<usize,u64>::new();for i in 0..tokens.len()-n{if &tokens[i..i+n]==suffix{*counts.entry(tokens[i+n]).or_default()+=1;}}for(id,count)in counts{*out.entry(id).or_default()+=(1.+count as f64).ln()*0.16*n as f64;}}out}
impl Model{
 /// Exact rather than heuristic shortlist: P(token|context) cannot exceed
 /// its normalized parent group probability. Every group that can beat the
 /// actual current kth valid UTF-8/sequence candidate is evaluated. Cycle
 /// penalties are non-negative, and equality is never pruned, preserving
 /// exact token-order ties and the earlier full-distribution result.
 fn exact_generation_candidates(&self,b:&Beam,width:usize,c:&AtomicBool)->Result<(Vec<(usize,f64,f64,Vec<u8>)>,usize,usize)>{
  let penalties=cycle_penalties(&b.tokens);let mut best=Vec::<(usize,f64,f64,Vec<u8>)>::new();let consider=|best:&mut Vec<(usize,f64,f64,Vec<u8>)>,id:usize,p:f32|{if id==BOS||p<=0.{return;}let penalty=if id==EOS{0.}else{penalties.get(&id).copied().unwrap_or(0.)};let log=b.log_probability+f64::from(p).ln();let utf8=if id==EOS{if !b.utf8_tail.is_empty()||b.tokens.is_empty(){return;}Vec::new()}else{let Some(t)=tail(&b.utf8_tail,&self.identity.pieces[id])else{return;};t};let row=(id,log,b.cycle_penalty+penalty,utf8);if best.len()<width||best.last().is_some_and(|x|row.1-row.2>x.1-x.2||row.1-row.2==x.1-x.2&&row.0<x.0){best.push(row);best.sort_by(|a,b|(b.1-b.2).total_cmp(&(a.1-a.2)).then(a.0.cmp(&b.0)));best.truncate(width);}};
  if !self.identity.architecture.hierarchical_output{let p=self.distribution_with_prior(&b.state.hidden,&b.state.history,None)?;let n=p.len();for(id,prob)in p.into_iter().enumerate(){consider(&mut best,id,prob);}return Ok((best,n,0));}
  let strength=self.prior_strength(&b.state.hidden);let raw=self.prior.as_ref().map(|p|p.probabilities(&b.state.history,None));let parent=self.group_parent_logs(raw.as_deref());let prior=raw.map(|v|v.into_iter().map(|p|p.max(1e-20).ln()).collect::<Vec<_>>());let groups=self.group_probabilities(&b.state.hidden,parent.as_deref(),strength)?;let mut order=(0..groups.len()).collect::<Vec<_>>();order.sort_by(|a,b|groups[*b].total_cmp(&groups[*a]).then(a.cmp(b)));let mut actual_rows=0usize;
  for g in order{cancelled(c)?;let mass=groups[g];if mass<=0.{continue;}let upper=b.log_probability+f64::from(mass).ln()-b.cycle_penalty;if best.len()==width&&best.last().is_some_and(|r|upper<r.1-r.2){break;}let start=self.group_range(g).start;let local=self.group_tokens(&b.state.hidden,g,prior.as_deref(),strength)?;actual_rows=actual_rows.saturating_add(local.len());for(i,p)in local.into_iter().enumerate(){consider(&mut best,start+i,mass*p);}}
  Ok((best,actual_rows,groups.len()))
 }
 /// A known original comparison target requires only its own conditional
 /// group and the exact parent normalization; no other output row is a
 /// mathematical prerequisite of that probability.
 fn exact_known_target_probability(&self,state:&State,id:usize)->Result<(f32,usize,usize)>{if !self.identity.architecture.hierarchical_output{let p=self.distribution_with_prior(&state.hidden,&state.history,None)?;return Ok((p[id],p.len(),0));}let strength=self.prior_strength(&state.hidden);let raw=self.prior.as_ref().map(|p|p.probabilities(&state.history,None));let parent=self.group_parent_logs(raw.as_deref());let prior=raw.map(|v|v.into_iter().map(|p|p.max(1e-20).ln()).collect::<Vec<_>>());let groups=self.group_probabilities(&state.hidden,parent.as_deref(),strength)?;let g=id/super::factored_output::group_width(self.identity.pieces.len());let local=self.group_tokens(&state.hidden,g,prior.as_deref(),strength)?;Ok((groups[g]*local[id-self.group_range(g).start],local.len(),groups.len()))}
 fn text(&self,ids:&[usize])->Vec<u8>{ids.iter().flat_map(|&id|self.identity.pieces[id].iter().copied()).collect()}
 fn retain(&self,rows:&mut Vec<Sentence>,n:usize){rows.retain(|r|std::str::from_utf8(&self.text(&r.tokens)).is_ok_and(|s|!s.trim().is_empty()));rows.sort_by(|a,b|rank(b).total_cmp(&rank(a)).then(b.ended.cmp(&a.ended)).then(a.tokens.cmp(&b.tokens)));rows.dedup_by(|a,b|a.tokens==b.tokens);if n>1&&rows.len()>n{if let Some((i,_))=rows.iter().enumerate().skip(n).max_by_key(|(_,r)|r.tokens.len()).filter(|(_,r)|r.tokens.len()>rows[..n].iter().map(|r|r.tokens.len()).max().unwrap_or(0)){let witness=rows.remove(i);rows.truncate(n-1);rows.push(witness);}}rows.truncate(n);}
 /// Keep an ordinary high-likelihood hypothesis and a distinct learned
 /// context-sensitive hypothesis. Neither can certify its own meaning.
 fn retain_contextual(&self,rows:&mut Vec<Sentence>,n:usize,weight:f64){
  rows.retain(|r|std::str::from_utf8(&self.text(&r.tokens)).is_ok_and(|s|!s.trim().is_empty()));rows.sort_by(|a,b|rank(b).total_cmp(&rank(a)).then(b.ended.cmp(&a.ended)).then(a.tokens.cmp(&b.tokens)));rows.dedup_by(|a,b|a.tokens==b.tokens);if rows.len()<=n{return;}let incumbent=rows.remove(0);let context_score=|r:&Sentence|{let count=(r.tokens.len()+usize::from(r.ended)).max(1)as f64;rank(r)+weight*(r.log_probability-r.original_role_log_probability.unwrap_or(r.log_probability))/count};rows.sort_by(|a,b|context_score(b).total_cmp(&context_score(a)).then(a.tokens.cmp(&b.tokens)));rows.truncate(n.saturating_sub(1));rows.insert(0,incumbent);
 }
 /// Renewable exact native language proposal; a partial result retains the
 /// original full prefix and every active key/value state. It has no effect
 /// authority or automatically asserted meaning.
 pub fn propose(&self,pin:&str,prompt:&str,cursor:Option<&Value>,memory:u64,work:u64,max_tokens:u64,c:&AtomicBool)->Result<Value>{self.propose_response(pin,prompt,None,cursor,memory,work,max_tokens,false,2,c)}
 /// Ordinary conversation may renew its output extent without replaying the
 /// original prompt or losing exact beam state. Explicit caller token limits
 /// remain fixed. A physical transport boundary is reported as partial.
 pub fn propose_ordinary(&self,pin:&str,prompt:&str,cursor:Option<&Value>,memory:u64,work:u64,response_extent:u64,renewable:bool,c:&AtomicBool)->Result<Value>{self.propose_response(pin,prompt,None,cursor,memory,work,response_extent,renewable,2,c)}
 /// Ordinary cognition knows the exact constructed current-utterance suffix.
 /// Holding that suffix fixed matches the history-contrast acquisition task;
 /// unlike guessing role markers, this cannot confuse owner text with a
 /// conversation boundary or reward simply repeating the latest question.
 pub fn propose_ordinary_with_current(&self,pin:&str,prompt:&str,current:Option<&str>,cursor:Option<&Value>,memory:u64,work:u64,response_extent:u64,renewable:bool,c:&AtomicBool)->Result<Value>{self.propose_response(pin,prompt,current,cursor,memory,work,response_extent,renewable,2,c)}
 /// Expand competing hypotheses after a genuinely observed outcome failure;
 /// the actual memory grant determines admitted breadth. Existing cursor
 /// breadth is immutable until a new proposal begins.
 pub fn propose_ordinary_with_current_and_alternatives(&self,pin:&str,prompt:&str,current:Option<&str>,cursor:Option<&Value>,memory:u64,work:u64,response_extent:u64,renewable:bool,alternatives:u64,c:&AtomicBool)->Result<Value>{self.propose_response(pin,prompt,current,cursor,memory,work,response_extent,renewable,alternatives,c)}
 fn propose_response(&self,pin:&str,prompt:&str,current:Option<&str>,cursor:Option<&Value>,memory:u64,mut work:u64,max_tokens:u64,renewable:bool,requested_width:u64,c:&AtomicBool)->Result<Value>{
  self.valid(memory,false)?;let requested=usize::try_from(requested_width.max(2)).unwrap_or(usize::MAX);let stored=cursor.map(|v|v["candidateDecodingCursor"]["search_width"].as_u64().unwrap_or(2));let previous=stored.map(|v|usize::try_from(v).unwrap_or(usize::MAX));let mut lo=2usize;let mut hi=requested;if let Some(width)=previous{if width<2||width>requested{return Err("E_INTEGRITY: exact native search frontier breadth".into());}lo=width;hi=width;}else{while lo<hi{let mid=lo+(hi-lo)/2+(hi-lo)%2;if self.inference_resident(mid.saturating_mul(2),prompt.len()).saturating_add((mid as u64).saturating_mul(mid as u64).saturating_mul(192))<=memory{lo=mid}else{hi=mid-1;}}}let width=lo;let candidate_frontier_reserve=(width as u64).saturating_mul(width as u64).saturating_mul(192);let legacy_base=self.inference_resident(width,prompt.len()).saturating_add(candidate_frontier_reserve);if legacy_base>memory{return Err(mem_error());}if !self.completed()||max_tokens==0{return Err("E_SCOPE: exact frozen transformer candidate required".into());}let prefix=self.original_ids(prompt,memory,&mut work)?;let history_baseline=match current{Some(suffix)if !suffix.is_empty()&&prompt.ends_with(suffix)&&suffix.starts_with("\n[user]\n")&&suffix.ends_with("\n[assistant]\n")=>Some(suffix).filter(|v|v.len()<prompt.len()),Some(_)=>return Err("E_INTEGRITY: exact native current-utterance contrast suffix".into()),None=>None};let original_role=history_baseline.or_else(||["\n[assistant]\n","\n[owner-language]\n"].into_iter().find(|role|prompt.strip_suffix(role).is_some_and(|p|!p.trim().is_empty())));let contrast_weight=f64::from(self.identity.study.context_alignment_weight);let contrast_available=self.identity.context_response_pairs>0&&contrast_weight>0.&&original_role.is_some();let role_ids=if contrast_available&&self.inference_resident(width.saturating_mul(2),prompt.len()).saturating_add(candidate_frontier_reserve)<=memory{original_role.map(|role|self.original_ids(role,memory,&mut work)).transpose()?}else{None};let previous_guided=cursor.and_then(|v|v["candidateDecodingCursor"]["contrast_prefill"].as_u64()).is_some();if previous_guided&&role_ids.is_none(){return Err("E_RESOURCE: preserve active native context-guided hypothesis states".into());}let guided=if cursor.is_some(){previous_guided}else{current.is_some()&&contrast_available&&role_ids.is_some()};if previous_guided&&!guided{return Err("E_INTEGRITY: active native context-guided decoding policy".into());}let base=if guided{self.inference_resident(width.saturating_mul(2),prompt.len()).saturating_add(candidate_frontier_reserve)}else{legacy_base};let max_piece=self.identity.pieces.iter().map(Vec::len).max().unwrap_or(1)as u64;let per_token=64u64.saturating_add(max_piece.saturating_mul(8)).saturating_mul((width as u64).saturating_mul(2));let physical_extent=memory.saturating_sub(base)/per_token.max(1);let actual_extent=if renewable{max_tokens.min(physical_extent)}else{if max_tokens>physical_extent{return Err(mem_error());}max_tokens};if actual_extent==0{return Err(mem_error());}let limit=usize::try_from(actual_extent).map_err(|_|mem_error())?;let contrast_origin=role_ids.as_ref().map_or(0,|ids|ids.len().saturating_add(1).saturating_sub(self.receptive_tokens()));let initial_origin=prefix.len().saturating_add(1).saturating_sub(self.receptive_tokens());let mut decode_identity=if renewable{json!([pin,prompt,"native-transformer-renewable-ordinary/1"])}else{json!([pin,prompt,limit,"native-transformer-ordinary/3"])};if width!=2{decode_identity.as_array_mut().expect("native decoding identity array").push(json!({"exactNativeSearchWidth":width}));}if let Some(current)=history_baseline{decode_identity.as_array_mut().expect("native decoding identity array").push(json!({"exactCurrentUtteranceContrastSha256":hash(current.as_bytes())}));}if guided{decode_identity.as_array_mut().expect("native decoding identity array").push(json!({"nativeContrastGuidedConstruction":true,"exactContrastBaselineSha256":original_role.map(|v|hash(v.as_bytes()))}));}let identity=hash(&serde_json::to_vec(&decode_identity).map_err(|e|e.to_string())?);let mut decode=if let Some(cursor)=cursor{
   let raw=cursor["candidateDecodingCursor"].clone();let digest=hash(&serde_json::to_vec(&raw).map_err(|e|e.to_string())?);if cursor["candidateDecodingCursorSha256"]!=digest{return Err("E_INTEGRITY: transformer exact continuation digest".into());}let x:Decode=serde_json::from_value(raw).map_err(|e|e.to_string())?;
   if x.identity!=identity||x.search_width!=width||x.step>limit||x.prefill<initial_origin||x.prefill>prefix.len()+1||x.beams.len()>width||x.completed.len()>width||x.beams.iter().any(|b|b.tokens.len()!=x.step||!self.state_valid(&b.state)||b.state.origin!=initial_origin||b.state.position!=x.prefill+b.tokens.len()||!b.log_probability.is_finite()||b.log_probability>0.||!b.cycle_penalty.is_finite()||b.cycle_penalty<0.||b.tokens.iter().any(|&i|i>=self.identity.pieces.len()||i==BOS||i==EOS))||x.completed.iter().any(|b|b.tokens.iter().any(|&i|i>=self.identity.pieces.len())){return Err("E_INTEGRITY: transformer original continuation state".into());}if guided{let baseline=role_ids.as_ref().ok_or("E_SCOPE: original context-guided baseline")?;let p=x.contrast_prefill.filter(|n|*n>=contrast_origin&&*n<=baseline.len()+1).ok_or("E_INTEGRITY: original native contrast prefill")?;if x.beams.iter().any(|b|b.contrast_state.as_ref().is_none_or(|v|!self.state_valid(v)||v.origin!=contrast_origin||v.position!=p+b.tokens.len())||b.contrast_log_probability.is_none_or(|v|!v.is_finite()||v>0.)){return Err("E_INTEGRITY: native learned competing context state".into());}}else if x.contrast_prefill.is_some(){return Err("E_INTEGRITY: unexpected native contrast-guided cursor".into());}x
  }else{Decode{identity,step:0,prefill:initial_origin,beams:vec![Beam{state:self.state_at(initial_origin),tokens:vec![],log_probability:0.,cycle_penalty:0.,utf8_tail:vec![],contrast_state:guided.then(||self.state_at(contrast_origin)),contrast_log_probability:guided.then_some(0.)}],completed:vec![],rows_scored:0,contrast:None,contrast_prefill:guided.then_some(contrast_origin),group_rows_scored:0,search_width:width}};
  let mut prefilled=0usize;let mut decoded=0usize;while decode.prefill<prefix.len()+1&&work>=self.consume_work(){cancelled(c)?;work-=self.consume_work();let id=if decode.prefill==0{BOS}else{prefix[decode.prefill-1]};self.consume(&mut decode.beams[0].state,id,c)?;decode.prefill+=1;prefilled+=1;}
  let mut contrast_prefilled=0usize;if guided{let baseline=role_ids.as_ref().ok_or("E_SCOPE: exact contrast baseline")?;let p=decode.contrast_prefill.as_mut().ok_or("E_INTEGRITY: contrast baseline cursor")?;while *p<baseline.len()+1&&work>=self.consume_work(){cancelled(c)?;work-=self.consume_work();let id=if *p==0{BOS}else{baseline[*p-1]};let state=decode.beams[0].contrast_state.as_mut().ok_or("E_INTEGRITY: contrast baseline state")?;self.consume(state,id,c)?;*p+=1;contrast_prefilled+=1;}}
  let baseline_ready=!guided||decode.contrast_prefill==role_ids.as_ref().map(|ids|ids.len()+1);while decode.prefill==prefix.len()+1&&baseline_ready&&decode.step<limit&&!decode.beams.is_empty(){cancelled(c)?;let charge=(decode.beams.len()as u64).saturating_mul(self.predict_work()).saturating_add((width as u64).saturating_mul(self.consume_work())).saturating_mul(if guided{2}else{1});if charge>work{break;}work-=charge;let mut candidates=Vec::<(usize,usize,f64,f64,Vec<u8>,Option<f64>)>::new();
   for (at,b)in decode.beams.iter().enumerate(){if !guided{let(best,tokens,groups)=self.exact_generation_candidates(b,width,c)?;decode.rows_scored=decode.rows_scored.saturating_add(tokens as u64);decode.group_rows_scored=decode.group_rows_scored.saturating_add(groups as u64);work=work.saturating_add(self.predict_work().saturating_sub(self.prediction_rows_work(tokens,groups)));candidates.extend(best.into_iter().map(|(id,log,penalty,tail)|(at,id,log,penalty,tail,None)));continue;}let probs=self.distribution_with_prior(&b.state.hidden,&b.state.history,None)?;decode.rows_scored=decode.rows_scored.saturating_add(probs.len()as u64);if self.identity.architecture.hierarchical_output{decode.group_rows_scored=decode.group_rows_scored.saturating_add(super::factored_output::groups(probs.len())as u64);}let baseline=if guided{let state=b.contrast_state.as_ref().ok_or("E_INTEGRITY: native competing baseline state")?;let p=self.distribution_with_prior(&state.hidden,&state.history,None)?;decode.rows_scored=decode.rows_scored.saturating_add(p.len()as u64);if self.identity.architecture.hierarchical_output{decode.group_rows_scored=decode.group_rows_scored.saturating_add(super::factored_output::groups(p.len())as u64);}Some(p)}else{None};let penalties=cycle_penalties(&b.tokens);let mut best=Vec::<(usize,f64,f64,Vec<u8>,Option<f64>)>::new();let mut contextual=Vec::<(usize,f64,f64,Vec<u8>,Option<f64>)>::new();let contextual_score=|r:&(usize,f64,f64,Vec<u8>,Option<f64>)|r.1-r.2+contrast_weight*(r.1-r.4.unwrap_or(r.1));for(id,p)in probs.into_iter().enumerate(){if id==BOS||p<=0.{continue;}let penalty=if id==EOS{0.}else{penalties.get(&id).copied().unwrap_or(0.)};let log=b.log_probability+f64::from(p).ln();let t=if id==EOS{if !b.utf8_tail.is_empty()||b.tokens.is_empty(){continue;}Vec::new()}else{let Some(t)=tail(&b.utf8_tail,&self.identity.pieces[id])else{continue;};t};let ablated=baseline.as_ref().map(|v|b.contrast_log_probability.unwrap_or(0.)+f64::from(v[id].max(1e-20)).ln());let row=(id,log,b.cycle_penalty+penalty,t,ablated);if guided&&(contextual.len()<width||contextual.last().is_some_and(|x|contextual_score(&row)>contextual_score(x))){contextual.push(row.clone());contextual.sort_by(|a,b|contextual_score(b).total_cmp(&contextual_score(a)).then(a.0.cmp(&b.0)));contextual.truncate(width);}if best.len()<width||best.last().is_some_and(|x|row.1-row.2>x.1-x.2){best.push(row);best.sort_by(|a,b|(b.1-b.2).total_cmp(&(a.1-a.2)).then(a.0.cmp(&b.0)));best.truncate(width);}}
    for (id,log,penalty,tail,ablated) in best.into_iter().chain(contextual){if !candidates.iter().any(|row|row.0==at&&row.1==id){candidates.push((at,id,log,penalty,tail,ablated));}}}
   if guided{self.retain_contextual(&mut decode.completed,width,contrast_weight)}else{self.retain(&mut decode.completed,width)};candidates.sort_by(|a,b|(b.2-b.3).total_cmp(&(a.2-a.3)).then(a.1.cmp(&b.1)));if guided&&candidates.len()>width{let best=candidates.remove(0);let score=|r:&(usize,usize,f64,f64,Vec<u8>,Option<f64>)|r.2-r.3+contrast_weight*(r.2-r.5.unwrap_or(r.2));candidates.sort_by(|a,b|score(b).total_cmp(&score(a)).then(a.1.cmp(&b.1)));candidates.truncate(width-1);candidates.insert(0,best);}else{candidates.truncate(width);}let mut next=Vec::new();for(at,id,log,penalty,utf8,ablated)in candidates{let mut b=decode.beams[at].clone();if id==EOS{decode.completed.push(Sentence{tokens:b.tokens,log_probability:log,cycle_penalty:penalty,ended:true,original_role_log_probability:ablated});continue;}b.tokens.push(id);b.log_probability=log;b.cycle_penalty=penalty;b.utf8_tail=utf8;b.contrast_log_probability=ablated;self.consume(&mut b.state,id,c)?;if let Some(state)=b.contrast_state.as_mut(){self.consume(state,id,c)?;}next.push(b);}if guided{self.retain_contextual(&mut decode.completed,width,contrast_weight)}else{self.retain(&mut decode.completed,width)};decode.beams=next;decode.step+=1;decoded+=1;
  }
  let extent_reached=decode.step==limit;let renewable_boundary=renewable&&extent_reached&&!decode.beams.is_empty()&&decode.completed.is_empty()&&actual_extent<physical_extent&&decode.contrast.is_none();let physical_boundary=renewable&&extent_reached&&!decode.beams.is_empty()&&actual_extent==physical_extent;let language_complete=decode.prefill==prefix.len()+1&&baseline_ready&&(decode.beams.is_empty()||extent_reached&&!renewable_boundary);let mut results=decode.completed.clone();if language_complete&&(!renewable||results.is_empty()){results.extend(decode.beams.iter().filter(|b|b.utf8_tail.is_empty()).map(|b|Sentence{tokens:b.tokens.clone(),log_probability:b.log_probability,cycle_penalty:b.cycle_penalty,ended:false,original_role_log_probability:b.contrast_log_probability}));if guided{self.retain_contextual(&mut results,width,contrast_weight)}else{self.retain(&mut results,width)};}
  // Use the actually learned original context/response correspondence in
  // ordinary delivery. A generated answer's conditional likelihood alone
  // rewards generic common phrases. Compare the same exact token sequence
  // against the same original current-role ablation used during learning.
  // No response is edited, invented by a reviewer, or claimed correct.
  let mut complete=language_complete;let mut reviewed=0usize;
  if guided&&language_complete&&!results.is_empty(){let score=|r:&Sentence|{let n=(r.tokens.len()+usize::from(r.ended)).max(1)as f64;rank(r)+contrast_weight*(r.log_probability-r.original_role_log_probability.unwrap_or(r.log_probability))/n};results.sort_by(|a,b|score(b).total_cmp(&score(a)).then(a.tokens.cmp(&b.tokens)));reviewed=results.len();}else if contrast_available&&language_complete&&!results.is_empty(){
   if role_ids.is_none(){if decode.contrast.is_some(){complete=false;}}
   else{let role_ids=role_ids.unwrap();let role_origin=role_ids.len().saturating_add(1).saturating_sub(self.receptive_tokens());
    let mut review=decode.contrast.take().unwrap_or_else(||ContrastReview{role_ids:role_ids.clone(),role_prefill:role_origin,role_state:self.state_at(role_origin),candidates:results.clone(),index:0,position:0,current_state:self.state_at(role_origin),current_log:0.});
    if review.role_ids!=role_ids||review.index>review.candidates.len()||review.candidates.len()!=results.len()||review.candidates.iter().zip(&results).any(|(a,b)|a.tokens!=b.tokens||a.log_probability!=b.log_probability||a.cycle_penalty!=b.cycle_penalty||a.ended!=b.ended)||review.role_prefill<role_origin||review.role_prefill>role_ids.len()+1||!self.state_valid(&review.role_state)||review.role_state.position!=review.role_prefill||!self.state_valid(&review.current_state)||!review.current_log.is_finite()||review.current_log>0.||review.candidates.iter().take(review.index).any(|x|x.original_role_log_probability.is_none_or(|v|!v.is_finite()||v>0.)){return Err("E_INTEGRITY: exact native contextual candidate contrast state".into());}
    while review.role_prefill<role_ids.len()+1&&work>=self.consume_work(){cancelled(c)?;work-=self.consume_work();let id=if review.role_prefill==0{BOS}else{role_ids[review.role_prefill-1]};self.consume(&mut review.role_state,id,c)?;review.role_prefill+=1;}
    if review.role_prefill==role_ids.len()+1{
     while review.index<review.candidates.len(){cancelled(c)?;let row=&review.candidates[review.index];let target_count=row.tokens.len()+usize::from(row.ended);if review.position>target_count{return Err("E_INTEGRITY: contextual candidate target position".into());}if review.position==0{review.current_state=review.role_state.clone();review.current_log=0.;}
      if review.current_state.position!=role_ids.len()+1+review.position{return Err("E_INTEGRITY: contextual candidate matched role state position".into());}
      if review.position==target_count{review.candidates[review.index].original_role_log_probability=Some(review.current_log);review.index+=1;review.position=0;reviewed+=1;continue;}
      let charge=self.predict_work().saturating_add(self.consume_work());if charge>work{break;}work-=charge;let id=if review.position<row.tokens.len(){row.tokens[review.position]}else{EOS};let(p,token_rows,group_rows)=self.exact_known_target_probability(&review.current_state,id)?;decode.rows_scored=decode.rows_scored.saturating_add(token_rows as u64);decode.group_rows_scored=decode.group_rows_scored.saturating_add(group_rows as u64);work=work.saturating_add(self.predict_work().saturating_sub(self.prediction_rows_work(token_rows,group_rows)));review.current_log+=f64::from(p.max(1e-20)).ln();self.consume(&mut review.current_state,id,c)?;review.position+=1;
     }
    }
    complete=review.index==review.candidates.len();if complete{results=review.candidates;let score=|r:&Sentence|{let n=(r.tokens.len()+usize::from(r.ended)).max(1)as f64;rank(r)+contrast_weight*(r.log_probability-r.original_role_log_probability.unwrap_or(r.log_probability))/n};results.sort_by(|a,b|score(b).total_cmp(&score(a)).then(a.tokens.cmp(&b.tokens)));}else{decode.contrast=Some(review);}
   }
  }
  let mut result=json!({"schema":"asterion.control.frozen-native-sequence-hypotheses/1","candidateDecodingComplete":complete,"actualWorkGrantExhausted":!complete&&!renewable_boundary,"actualNativeStepsThisGrant":decoded,"actualPromptPositionsPrefilledThisGrant":prefilled,"actualWholeOriginalPromptPrefillComplete":initial_origin==0&&decode.prefill==prefix.len()+1,"actualExactCausalFieldPrefillComplete":decode.prefill==prefix.len()+1,"actualOriginalPositionsOutsideExactCausalField":initial_origin,"actualEffectiveCausalReceptiveFieldTokens":self.receptive_tokens(),"actualExactVocabularyRowsScored":decode.rows_scored,"actualExactParentGroupRowsScored":decode.group_rows_scored,"frozenCheckpointSha256":pin,"actualNativeArchitecture":"owned-causal-transformer","actualAdaptiveOriginalSourcePriorGate":self.identity.architecture.adaptive_source_prior,"actualLearnedOriginalContextResponseCorrespondenceAvailable":contrast_available,"actualMatchedRoleCandidateContrastCompletedThisGrant":reviewed,"actualContextualCandidateOrderingApplied":complete&&results.iter().all(|s|s.original_role_log_probability.is_some())&&!results.is_empty(),"actualContextualCandidateObjectiveWeight":contrast_weight,"actualMatchedCurrentUtteranceHistoryContrast":history_baseline.is_some(),"actualContextGuidedDuringCandidateConstruction":guided,"actualRequestedNativeSearchWidth":requested_width,"actualAdmittedNativeSearchWidth":width,"actualSearchFrontierNotPermanentCapabilityCeiling":true,"actualBaselinePositionsPrefilledThisGrant":contrast_prefilled,"actualExactAblatedContextSha256":original_role.map(|v|hash(v.as_bytes())),"actualEndOfSequenceCompetedWithContinuation":true,"actualResponseHorizonReached":extent_reached,"actualOrdinaryResponseExtentRenewable":renewable,"actualResponseExtentNeedsRenewal":renewable_boundary,"actualResponsePhysicalTransportBoundaryReached":physical_boundary,"actualResponseExtentTokens":actual_extent,"actualResponsePhysicalExtentTokens":physical_extent,"actualAllActiveSequencesEnded":decode.beams.is_empty(),"actualCandidateAlternatives":results.iter().map(|s|json!({"candidateText":String::from_utf8_lossy(&self.text(&s.tokens)),"logProbability":s.log_probability,"actualOriginalCurrentRoleAblatedLogProbability":s.original_role_log_probability,"actualOriginalMatchedHistoryAblatedLogProbability":if history_baseline.is_some(){s.original_role_log_probability}else{None},"actualOriginalContextConditionalLogProbabilityGain":s.original_role_log_probability.map(|v|s.log_probability-v),"actualGeneratedTokens":s.tokens.len(),"endOfSequence":s.ended,"meaningOrFactualTruthEstablished":false})).collect::<Vec<_>>(),"candidateActivated":false,"generalLanguageQualified":false,"externalEffectsAuthorized":false,"remainingWork":work});
  if !complete{let raw=serde_json::to_value(&decode).map_err(|e|e.to_string())?;result["candidateDecodingCursorSha256"]=json!(hash(&serde_json::to_vec(&raw).map_err(|e|e.to_string())?));result["candidateDecodingCursor"]=raw;result["objectiveComplete"]=json!(false);}Ok(result)
 }
 /// Independent next-token and matched source ablation evaluation through
 /// the exact same incremental native generation arithmetic.
 pub fn assess_reference(&self,fit:&[Example],held:&[Example],memory:u64,work:u64,c:&AtomicBool)->Result<Value>{self.assess_reference_with_ledger(fit,held,None,memory,work,c)}
 pub fn assess_reference_with_ledger(&self,fit:&[Example],held:&[Example],cohorts:Option<&Value>,memory:u64,work:u64,c:&AtomicBool)->Result<Value>{
  self.valid(memory,false)?;
  if !self.completed()||fit.is_empty()||held.is_empty()||!self.exact_reference_ledger(fit,cohorts)||fit.iter().any(|r|!self.identity.source_ids.contains(&hash(r.source.as_bytes()))||!self.identity.source_text_digests.contains(&r.content_digest()))||held.iter().any(|r|self.identity.source_ids.contains(&hash(r.source.as_bytes()))||self.identity.source_text_digests.contains(&hash(r.text.as_bytes()))||self.identity.source_text_digests.contains(&r.content_digest())||r.has_original_context()&&self.identity.source_text_digests.contains(&hash(r.prefix.as_bytes()))){return Err("E_SCOPE: exact transformer comparison fit or independent source identity".into());}
  let source=source_resident_bytes(fit).saturating_add(source_resident_bytes(held));let budget=memory.saturating_sub((self.weights.len()as u64).saturating_mul(12)).saturating_sub(self.prior_resident()).saturating_sub(source.saturating_mul(4));if budget<8<<20{return Err(mem_error());}
  let max=fit.iter().chain(held).map(|r|r.text.len().max(r.prefix.len())).max().unwrap_or(0);let enc=indexed_tokenizer::Encoder::new(&self.identity.merges,max,indexed_tokenizer::Encoder::estimate(self.identity.merges.len(),max)<=budget/8);
  super::empirical_reference::score_frozen_vocabulary(fit,held,&enc,self.identity.pieces.len(),budget,work,c,true,cohorts.is_some())
 }
 pub fn original_fit_residual_diagnostic(&self,rows:&[Example],memory:u64,c:&AtomicBool)->Result<Value>{
  self.valid(memory,false)?;let prior=self.prior.as_ref().ok_or("E_SCOPE: original source lexical residual resource unavailable")?;if digest_rows(rows)!=self.identity.fitting_digest{return Err("E_INTEGRITY: original residual diagnostic source differs".into());}
  // A small fixed fitting-only diagnostic samples distinct original sources
  // from every language; no independent selection or held inputs are read.
  let mut chosen=BTreeMap::<String,BTreeSet<String>>::new();let max=rows.iter().map(|r|r.prefix.len().max(r.text.len())).max().unwrap_or(0);let enc=indexed_tokenizer::Encoder::new(&self.identity.merges,max,true);let mut tokens=0u64;let mut prior_loss=0f64;let mut combined_loss=0f64;let mut prior_correct=0u64;let mut combined_correct=0u64;
  for row in rows{cancelled(c)?;let sources=chosen.entry(row.language.clone()).or_default();if !row.has_original_context()||sources.len()>=8||!sources.insert(row.source.clone()){continue;}let mut state=self.prefill_retained_field(&enc.encode(&row.prefix),c)?;let mut targets=enc.encode(&row.text);if row.original_terminal_target(){targets.push(EOS);}let fold=Some(transformer_source_prior::fold(&row.source));for id in targets{let p=prior.probabilities(&state.history,fold);let q=self.distribution_with_prior(&state.hidden,&state.history,fold)?;prior_loss-=f64::from(p[id].max(1e-20).ln());combined_loss-=f64::from(q[id].max(1e-20).ln());prior_correct+=u64::from(p.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1)).is_some_and(|(j,_)|j==id));combined_correct+=u64::from(q.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1)).is_some_and(|(j,_)|j==id));tokens+=1;self.consume(&mut state,id,c)?;}}
  Ok(json!({"schema":"asterion.control.fitting-only-native-transformer-source-residual-diagnostic/1","actualOriginalFitTargets":tokens,"actualOriginalSourceGroups":chosen.values().map(BTreeSet::len).sum::<usize>(),"actualOwnSourceFoldExcluded":true,"actualOriginalPriorLoss":prior_loss/tokens.max(1)as f64,"actualCombinedResidualLoss":combined_loss/tokens.max(1)as f64,"actualOriginalPriorAccuracy":prior_correct as f64/tokens.max(1)as f64,"actualCombinedResidualAccuracy":combined_correct as f64/tokens.max(1)as f64,"actualIndependentSelectionSourceOpened":false,"actualIndependentCompetenceEstablished":false,"candidateActivated":false}))
 }
 pub fn assess(&self,rows:&[Example],memory:u64,c:&AtomicBool)->Result<Value>{self.valid(memory,false)?;if self.inference_resident(2,rows.iter().map(|r|r.prefix.len().max(r.text.len())).max().unwrap_or(0)).saturating_add(source_resident_bytes(rows))>memory{return Err(mem_error());}if !self.completed()||rows.is_empty(){return Err("E_SCOPE: exact completed transformer and independent source required".into());}
  if rows.iter().any(|r|self.identity.source_ids.contains(&hash(r.source.as_bytes()))||self.identity.source_text_digests.contains(&hash(r.text.as_bytes()))||self.identity.source_text_digests.contains(&r.content_digest())||r.has_original_context()&&self.identity.source_text_digests.contains(&hash(r.prefix.as_bytes()))){return Err("E_SCOPE: independent transformer assessment source overlaps fit".into());}
  let max=rows.iter().map(|r|r.prefix.len().max(r.text.len())).max().unwrap_or(0);let enc=indexed_tokenizer::Encoder::new(&self.identity.merges,max,true);let mut counts=BTreeMap::<String,(u64,u64,f64,f64,u64)>::new();let mut all=(0u64,0u64,0f64,0f64,0u64);
  for r in rows{cancelled(c)?;let prefix=enc.encode(&r.prefix);let mut target=enc.encode(&r.text);if r.original_terminal_target(){target.push(EOS);}let mut full=self.prefill_retained_field(&prefix,c)?;
   // Preserve the actual final speaker delimiter for a matched current-role
   // baseline, rather than replacing an answer with an unrelated role.
   let role=r.ablated_prefix();let mut base=self.prefill_retained_field(&enc.encode(role),c)?;
   let values=counts.entry(r.language.clone()).or_default();for id in target{cancelled(c)?;let p=self.distribution_with_prior(&full.hidden,&full.history,None)?;let b=self.distribution_with_prior(&base.hidden,&base.history,None)?;let loss=-f64::from(p[id].max(1e-20).ln());let ablated=-f64::from(b[id].max(1e-20).ln());let correct=u64::from(p.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1)).is_some_and(|(j,_)|j==id));for stat in [&mut *values,&mut all]{stat.0+=1;stat.1+=correct;stat.2+=loss;if r.has_original_context(){stat.3+=ablated-loss;stat.4+=1;}}self.consume(&mut full,id,c)?;self.consume(&mut base,id,c)?;}
  }
  let report=|(n,k,loss,gain,context):(u64,u64,f64,f64,u64)|json!({"tokens":n,"nextTokenAccuracy":k as f64/n.max(1)as f64,"meanCrossEntropy":loss/n.max(1)as f64,"contextualTargetTokens":context,"contextualCrossEntropyGain":gain/context.max(1)as f64});let mut result=report(all);result["perLanguage"]=json!(counts.into_iter().map(|(k,v)|(k,report(v))).collect::<BTreeMap<_,_>>());result["exactSourceAndTextDisjoint"]=json!(true);result["assessmentComplete"]=json!(true);result["weightsUpdated"]=json!(false);result["candidateActivated"]=json!(false);result["generalLanguageQualified"]=json!(false);Ok(result)
 }
}

/// Stream the exact owned transformer. The digest covers all headers,
/// coefficients and optimizer state; a complete model is independently
/// recoverable and a pending study retains its exact original source cursor.
pub fn write(model:&Model,mut out:impl Write,c:&AtomicBool)->Result<String>{let mut sha=Sha256::new();let mut push=|bytes:&[u8]|->Result<()>{out.write_all(bytes).map_err(|e|e.to_string())?;sha.update(bytes);Ok(())};push(if model.checkpoint_format()=="ASTTRF02-f32"{PREFERENCE_MAGIC}else{MAGIC})?;let header=serde_json::to_vec(&model.identity).map_err(|e|e.to_string())?;push(&(header.len()as u64).to_le_bytes())?;push(&(model.weights.len()as u64).to_le_bytes())?;push(&header)?;for row in [&model.weights,&model.first,&model.second]{for chunk in row.chunks(1024){cancelled(c)?;let mut b=Vec::with_capacity(chunk.len()*4);for &x in chunk{b.extend_from_slice(&x.to_le_bytes());}push(&b)?;}}if let Some(prior)=&model.prior{push(prior.packed())?;}drop(push);let pin=sha.finalize();out.write_all(&pin).map_err(|e|e.to_string())?;Ok(format!("{:x}",pin))}
pub fn read(mut input:impl Read,memory:u64,c:&AtomicBool)->Result<(Model,String)>{let mut sha=Sha256::new();let mut get=|buf:&mut[u8]|->Result<()>{input.read_exact(buf).map_err(|e|e.to_string())?;sha.update(buf);Ok(())};let mut magic=[0u8;8];get(&mut magic)?;if &magic!=MAGIC&&&magic!=PREFERENCE_MAGIC{return Err("E_INTEGRITY: native transformer format".into());}let mut b=[0u8;8];get(&mut b)?;let size=u64::from_le_bytes(b);get(&mut b)?;let n=u64::from_le_bytes(b);if size.saturating_mul(4).saturating_add(n.saturating_mul(12))>memory||size>usize::MAX as u64||n>usize::MAX as u64{return Err(mem_error());}let mut header=vec![0;size as usize];get(&mut header)?;let identity:Identity=serde_json::from_slice(&header).map_err(|e|e.to_string())?;if (&magic==PREFERENCE_MAGIC)!=(identity.preference.is_some()||!identity.preference_source_digests.is_empty()){return Err("E_INTEGRITY: native preference checkpoint format identity".into());}if identity.architecture.count(identity.pieces.len())?as u64!=n{return Err("E_INTEGRITY: native transformer parameter identity".into());}let mut parts=Vec::new();for _ in 0..3{let mut row=Vec::with_capacity(n as usize);let mut buf=[0u8;4096];while row.len()<n as usize{cancelled(c)?;let size=(n as usize-row.len()).min(1024)*4;get(&mut buf[..size])?;for b in buf[..size].chunks_exact(4){row.push(f32::from_le_bytes(b.try_into().unwrap()));}}parts.push(row);}let prior=if let Some(meta)=&identity.source_prior{if meta.packed_bytes.saturating_add(meta.estimated_resident_bytes).saturating_add(n.saturating_mul(12))>memory{return Err(mem_error());}let mut packed=vec![0u8;usize::try_from(meta.packed_bytes).map_err(|_|mem_error())?];get(&mut packed)?;Some(Prior::read(meta,packed,&identity.pieces,&identity.merges,memory.saturating_sub(n.saturating_mul(12)))?)}else{None};drop(get);let expected=sha.finalize();let mut actual=[0;32];input.read_exact(&mut actual).map_err(|e|e.to_string())?;if expected[..]!=actual[..]||input.read(&mut[0u8;1]).map_err(|e|e.to_string())?!=0{return Err("E_INTEGRITY: transformer exact checkpoint digest or trailing bytes".into());}let model=Model{identity,weights:parts.remove(0),first:parts.remove(0),second:parts.remove(0),prior};model.valid(memory,true)?;Ok((model,format!("{:x}",expected)))}

#[cfg(test)]
mod tests{
 use super::*;
 fn fixture()->Model{let rows=vec![serde_json::from_value::<Example>(json!({"source":"derivative-fixture","text":"arb","prefix":"", "language":"en","context_kind":"native-numerical-fixture"})).unwrap()];
  Model::initialize(&rows,Study{architecture:Architecture{width:8,layers:2,heads:2,feed_forward:16,context:8,vocabulary:BASE,adaptive_source_prior:false,hierarchical_output:false},seed:71,epochs:1,learning_rate:0.001,batch_target_tokens:8,context_alignment_weight:0.,exact_retained_context_training:false,balanced_original_source_order:false,adaptive_original_batch_span:false},64<<20,100_000_000,&AtomicBool::new(false)).unwrap()}
 #[test]fn original_history_contrast_holds_current_utterance_and_targets_fixed(){
  let c=AtomicBool::new(false);let mut m=fixture();let prior="\n[user]\nFirst\n\n[assistant]\nObserved\n";let current="\n[user]\nThen\n\n[assistant]\n";let r=serde_json::from_value::<Example>(json!({"source":"original-role-boundary","record":format!("observed#original-history-boundary:{}",prior.len()),"prefix":format!("{prior}{current}"),"text":"response","language":"en","context_kind":"public-human-original-multiturn-conversation|original-history-current-boundary/1|matched-current-role-baseline/1"})).unwrap();assert_eq!(original_history_partition(&r),Some((prior,current)));let mut malformed=r.clone();malformed.record="arbitrary#original-history-boundary:5".into();assert!(original_history_partition(&malformed).is_none());
  let h0=[BOS,98];let h1=[BOS,102];let c0=[112,113];let c1=[119,120];let y0=[97,101];let y1=[114,109];let mut grad=vec![0.;m.parameter_count()];let actual=m.original_causal_response_correspondence_with_current([&h0,&h1],[&y0,&y1],[&c0,&c1],true,[None,None],&mut grad,1.,&c).unwrap();assert!(actual.is_finite());let [q,k,_,_,_,_]=m.offsets(0);
  for i in [98*8+3,q+7,k+9,m.bias()+97]{let old=m.weights[i];let mut unused=vec![0.;m.parameter_count()];m.weights[i]=old+0.001;let plus=m.original_causal_response_correspondence_with_current([&h0,&h1],[&y0,&y1],[&c0,&c1],true,[None,None],&mut unused,1.,&c).unwrap();m.weights[i]=old-0.001;let minus=m.original_causal_response_correspondence_with_current([&h0,&h1],[&y0,&y1],[&c0,&c1],true,[None,None],&mut unused,1.,&c).unwrap();m.weights[i]=old;let numeric=(plus-minus)/0.002;assert!((numeric-f64::from(grad[i])).abs()<0.03+0.03*numeric.abs());}
 }
 #[test]fn context_growth_preserves_all_coordinates_and_short_causal_computation(){
  let c=AtomicBool::new(false);let mut m=fixture();let prior=m.weights.clone();let first=m.first.clone();let second=m.second.clone();let short=[BOS,98,97,100];let before=m.forward(&short,0,&c).unwrap().hidden;let mut architecture=m.identity.architecture.clone();architecture.context*=2;m.expand_compatible_architecture(&architecture,71).unwrap();assert_eq!(m.weights,prior);assert_eq!(m.first,first);assert_eq!(m.second,second);assert_eq!(m.forward(&short,0,&c).unwrap().hidden,before);assert_eq!(m.receptive_tokens(),1+m.identity.architecture.layers*(architecture.context-1));
 }
 #[test]fn adaptive_batch_span_preserves_exact_causal_gradient_while_avoiding_repeated_prefix(){
  let c=AtomicBool::new(false);let mut m=fixture();m.identity.study.exact_retained_context_training=true;m.identity.study.adaptive_original_batch_span=true;m.identity.study.batch_target_tokens=8;let ids=(0..35).map(|i|97+i%11).collect::<Vec<_>>();let pos=20;let(start,end)=m.training_span_for_batch(pos,ids.len(),0,8);assert_eq!(end-pos,8);let mut joint=vec![0.;m.parameter_count()];let full=m.forward(&ids[start..end-1],start,&c).unwrap();let (_,count,_)=m.backward(&ids[start..end-1],start,&ids[start+1..end],pos,&full,&mut joint,&c,None).unwrap();assert_eq!(count,8);
  let mut split=vec![0.;m.parameter_count()];let mut evaluated=0;for first in [pos,pos+4]{let(a,z)=m.training_span_for_batch(first,ids.len(),0,4);let f=m.forward(&ids[a..z-1],a,&c).unwrap();let(_,n,_)=m.backward(&ids[a..z-1],a,&ids[a+1..z],first,&f,&mut split,&c,None).unwrap();evaluated+=n;}
  assert_eq!(evaluated,count);for(a,b)in joint.iter().zip(&split){assert!((a-b).abs()<2e-4+2e-4*a.abs(),"same actual targets and same weights {} {}",a,b);}
  let (_,second_end)=m.training_span_for_batch(pos,ids.len(),6,8);assert_eq!(second_end-pos,2,"remaining original optimizer batch, not a permanent source span limit");
 }
 #[test]fn exact_hierarchical_generation_prunes_only_groups_that_cannot_win(){let c=AtomicBool::new(false);let mut m=fixture();let mut architecture=m.identity.architecture.clone();architecture.hierarchical_output=true;m.expand_compatible_architecture(&architecture,71).unwrap();let at=m.group_offset().unwrap();let v=m.identity.pieces.len();let groups=super::super::factored_output::groups(v);let d=m.identity.architecture.width;for g in 0..groups{m.weights[at+groups*d+g]=if g==6{8.}else{-12.};}let state=m.prefill_retained_field(&[97,98,99],&c).unwrap();let beam=Beam{tokens:vec![97],state,log_probability:-1.,cycle_penalty:0.,utf8_tail:vec![]};let dense=m.distribution_with_prior(&beam.state.hidden,&beam.state.history,None).unwrap();let mut expected=dense.iter().copied().enumerate().filter(|(id,p)|*id!=BOS&&*p>0.&&(*id==EOS||tail(&[],&m.identity.pieces[*id]).is_some())).map(|(id,p)|(id,beam.log_probability+f64::from(p).ln())).collect::<Vec<_>>();expected.sort_by(|a,b|b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));let(best,evaluated,actual_groups)=m.exact_generation_candidates(&beam,2,&c).unwrap();assert_eq!(actual_groups,groups);assert!(evaluated<v);assert_eq!(best.iter().map(|r|(r.0,r.1)).collect::<Vec<_>>(),expected[..2]);for token in [97,98,EOS]{let(p,_,_)=m.exact_known_target_probability(&beam.state,token).unwrap();assert_eq!(p,dense[token]);}}
 #[test]fn context_guided_construction_preserves_exact_competing_states_across_grants(){
  let c=AtomicBool::new(false);let mut m=fixture();m.identity.fit_complete=true;m.identity.trained_targets=3;m.identity.updates=1;m.identity.context_response_pairs=1;m.identity.study.context_alignment_weight=0.3;let bias=m.bias();for x in &mut m.weights[bias..]{*x=-30.;}m.weights[bias+97]=12.;m.weights[bias+98]=11.;let current="\n[user]\nNow?\n\n[assistant]\n";let prompt=format!("\n[user]\nEarlier source.\n\n[assistant]\nEarlier response.\n{current}");let pin="test-frozen-native-model";let memory=64<<20;let work=1_000_000_000;
  let first=m.propose_ordinary_with_current(pin,&prompt,Some(current),None,memory,work,2,true,&c).unwrap();assert_eq!(first["actualContextGuidedDuringCandidateConstruction"],true);assert_eq!(first["actualMatchedCurrentUtteranceHistoryContrast"],true);assert_eq!(first["actualResponseExtentNeedsRenewal"],true);let resumed=m.propose_ordinary_with_current(pin,&prompt,Some(current),Some(&first),memory,work,4,true,&c).unwrap();let direct=m.propose_ordinary_with_current(pin,&prompt,Some(current),None,memory,work,4,true,&c).unwrap();assert_eq!(resumed["candidateDecodingCursorSha256"],direct["candidateDecodingCursorSha256"]);assert_eq!(resumed["actualBaselinePositionsPrefilledThisGrant"],0);assert_eq!(resumed["actualPromptPositionsPrefilledThisGrant"],0);
 }
 #[test]fn native_ordinary_response_extent_renews_exact_beams_without_prompt_replay(){
  let c=AtomicBool::new(false);let mut m=fixture();m.identity.fit_complete=true;m.identity.trained_targets=3;m.identity.updates=1;let bias=m.bias();for x in &mut m.weights[bias..]{*x=-30.;}m.weights[bias+97]=12.;m.weights[bias+98]=11.;let prompt="original test input";let pin="test-frozen-native-model";let memory=64<<20;let work=1_000_000_000;
  let first=m.propose_ordinary(pin,prompt,None,memory,work,2,true,&c).unwrap();assert_eq!(first["candidateDecodingComplete"],false);assert_eq!(first["actualResponseExtentNeedsRenewal"],true);let resumed=m.propose_ordinary(pin,prompt,Some(&first),memory,work,4,true,&c).unwrap();assert_eq!(resumed["actualPromptPositionsPrefilledThisGrant"],0);let direct=m.propose_ordinary(pin,prompt,None,memory,work,4,true,&c).unwrap();assert_eq!(resumed["candidateDecodingCursorSha256"],direct["candidateDecodingCursorSha256"]);assert_eq!(resumed["actualResponseExtentNeedsRenewal"],true);
  let fixed=m.propose(pin,prompt,None,memory,work,2,&c).unwrap();assert_eq!(fixed["candidateDecodingComplete"],true);assert_eq!(fixed["actualResponseExtentNeedsRenewal"],false);assert_eq!(fixed["actualResponseHorizonReached"],true);assert!(fixed.get("candidateDecodingCursor").is_none());
 }
 #[test]fn wider_native_state_preserves_attention_token_distribution_and_has_new_learning_paths(){
  let c=AtomicBool::new(false);let ids=[BOS,97,114,98];let labels=[97,114,98,EOS];for hierarchical in [false,true]{let mut m=fixture();if hierarchical{let mut h=m.identity.architecture.clone();h.hierarchical_output=true;m.expand_compatible_architecture(&h,91).unwrap();}let before=m.forward(&ids,0,&c).unwrap();let baseline=before.hidden.iter().map(|h|m.distribution(h).unwrap()).collect::<Vec<_>>();let old=m.identity.architecture.clone();let mut expanded=old.clone();expanded.width*=2;expanded.heads*=2;expanded.feed_forward*=2;expanded.layers+=1;m.expand_compatible_architecture(&expanded,93).unwrap();assert_eq!(m.identity.tied_output_base_width,old.width);let after=m.forward(&ids,0,&c).unwrap();let scale=(expanded.width as f32/old.width as f32).sqrt();
  for(a,b)in before.hidden.iter().zip(&after.hidden){for(i,x)in a.iter().enumerate(){assert!((b[i]-x*scale).abs()<2e-5);}assert!(b[old.width..].iter().all(|v|v.abs()<2e-6));}
  for (i,h)in after.hidden.iter().enumerate(){let now=m.distribution(h).unwrap();for(a,b)in baseline[i].iter().zip(&now){assert!((a-b).abs()<2e-6,"previous native token probability {} {}",a,b);}}
  let mut grad=vec![0.;m.parameter_count()];m.backward(&ids,0,&labels,1,&after,&mut grad,&c,None).unwrap();let [_,_,_,out,_,_]=m.offsets(0);assert!((0..old.width).any(|r|grad[out+r*expanded.width+old.width..out+(r+1)*expanded.width].iter().any(|g|g.abs()>1e-8)),"new attention heads need nonzero initial learning gradients");
  let objective=|m:&Model|->f64{let f=m.forward(&ids,0,&c).unwrap();f.hidden.iter().zip(labels).map(|(h,id)|-f64::from(m.distribution(h).unwrap()[id].ln())).sum()};
  for i in [97*expanded.width+2,97*expanded.width+old.width+1,out+old.width+1]{let original=m.weights[i];m.weights[i]=original+0.001;let plus=objective(&m);m.weights[i]=original-0.001;let minus=objective(&m);m.weights[i]=original;let numeric=(plus-minus)/0.002;assert!((numeric-f64::from(grad[i])).abs()<0.03+0.03*numeric.abs());}
  let mut bytes=Vec::new();let pin=write(&m,&mut bytes,&c).unwrap();let(reopened,actual)=read(bytes.as_slice(),64<<20,&c).unwrap();assert_eq!(pin,actual);assert_eq!(reopened.identity.tied_output_base_width,old.width);}
 }
 #[test]fn learned_feed_forward_growth_retains_old_function_and_optimizer_and_learns_new_channels(){
  let c=AtomicBool::new(false);let mut m=fixture();let ids=[BOS,97,114,98];let labels=[97,114,98,EOS];for(i,v)in m.first.iter_mut().enumerate(){*v=i as f32*0.00001;}for(i,v)in m.second.iter_mut().enumerate(){*v=i as f32*0.00002;}let old=m.identity.architecture.clone();let old_first=m.first.clone();let old_second=m.second.clone();let old_weights=m.weights.clone();let before=m.forward(&ids,0,&c).unwrap();let mut grown=old.clone();grown.feed_forward=32;grown.layers+=1;m.expand_compatible_architecture(&grown,91).unwrap();let after=m.forward(&ids,0,&c).unwrap();
  for(a,b)in before.hidden.iter().flatten().zip(after.hidden.iter().flatten()){assert!((a-b).abs()<2e-6,"preserved learned hidden {} {}",a,b);}
  let d=old.width;let f=old.feed_forward;let nf=grown.feed_forward;let base=m.identity.pieces.len()*d;
  for l in 0..old.layers{let a=base+l*old.stride().unwrap();let b=base+l*grown.stride().unwrap();for(old_values,new_values)in [(&old_weights,&m.weights),(&old_first,&m.first),(&old_second,&m.second)]{assert_eq!(&old_values[a..a+4*d*d+f*d],&new_values[b..b+4*d*d+f*d]);for row in 0..d{assert_eq!(&old_values[a+4*d*d+f*d+row*f..a+4*d*d+f*d+(row+1)*f],&new_values[b+4*d*d+nf*d+row*nf..b+4*d*d+nf*d+row*nf+f]);}}}
  let mut grad=vec![0.;m.parameter_count()];m.backward(&ids,0,&labels,1,&after,&mut grad,&c,None).unwrap();let [_,_,_,_,_,ff2]=m.offsets(0);assert!((0..d).any(|r|grad[ff2+r*nf+f..ff2+(r+1)*nf].iter().any(|g|g.abs()>1e-8)),"new channels must have an immediately useful learning derivative");assert_eq!(&old_weights[old_weights.len()-m.identity.pieces.len()..],&m.weights[m.bias()..]);
 }
 #[test]fn transformer_actual_causal_gradient_and_stream_parity(){
  let mut m=fixture();let c=AtomicBool::new(false);let ids=[BOS,97,114,98];let labels=[97,114,98,EOS];
  let f=m.forward(&ids,0,&c).unwrap();let mut state=m.state();for(i,&id)in ids.iter().enumerate(){m.consume(&mut state,id,&c).unwrap();for(a,b)in state.hidden.iter().zip(&f.hidden[i]){assert!((a-b).abs()<2e-5,"stream parity {} {}",a,b);}}
  let mut grad=vec![0.;m.parameter_count()];let(loss,count,_)=m.backward(&ids,0,&labels,1,&f,&mut grad,&c,None).unwrap();assert_eq!(count,4);assert!(loss.is_finite());
  let [q,k,v,o,f1,f2]=m.offsets(0);let indices=[97*8+3,q+7,k+9,v+19,o+15,f1+13,f2+27,m.bias()+98];
  let objective=|m:&Model|->f64{let f=m.forward(&ids,0,&c).unwrap();f.hidden.iter().zip(labels).map(|(h,id)|-f64::from(m.distribution(h).unwrap()[id].ln())).sum()};
  for i in indices{let old=m.weights[i];m.weights[i]=old+0.001;let plus=objective(&m);m.weights[i]=old-0.001;let minus=objective(&m);m.weights[i]=old;let numeric=(plus-minus)/0.002;assert!((numeric-f64::from(grad[i])).abs()<0.015+0.02*numeric.abs(),"coefficient {i}: exact {} numeric {}",grad[i],numeric);}
  let mut bytes=Vec::new();let pin=write(&m,&mut bytes,&c).unwrap();let(reopened,actual)=read(bytes.as_slice(),64<<20,&c).unwrap();assert_eq!(pin,actual);assert_eq!(m.weights,reopened.weights);assert_eq!(m.identity.merges,reopened.identity.merges);
 }
 #[test]fn trained_contextual_correspondence_uses_original_role_contrast_in_generation(){
  let c=AtomicBool::new(false);let rows=[serde_json::from_value::<Example>(json!({"source":"original-context-one","text":"a reply", "prefix":"\n[user]\nhello\n\n[assistant]\n","language":"en","context_kind":"public-original-dialogue|matched-current-role-baseline/1"})).unwrap(),serde_json::from_value::<Example>(json!({"source":"original-context-two","text":"another reply","prefix":"\n[user]\nquestion\n\n[assistant]\n","language":"en","context_kind":"public-original-dialogue|matched-current-role-baseline/1"})).unwrap()];let mut study=fixture().identity.study.clone();study.architecture.context=64;study.context_alignment_weight=0.3;let mut m=Model::initialize(&rows,study,64<<20,200_000_000,&c).unwrap();m.fit_quantum(&rows,64<<20,200_000_000,&c).unwrap();assert!(m.completed());assert!(m.identity.context_response_pairs>0);let prompt="\n[user]\nnew source text\n\n[assistant]\n";let result=m.propose(&"a".repeat(64),prompt,None,64<<20,200_000_000,8,&c).unwrap();assert_eq!(result["candidateDecodingComplete"],true);assert_eq!(result["actualLearnedOriginalContextResponseCorrespondenceAvailable"],true);let alternatives=result["actualCandidateAlternatives"].as_array().unwrap();assert!(!alternatives.is_empty());assert_eq!(result["actualContextualCandidateOrderingApplied"],true);for a in alternatives{let full=a["logProbability"].as_f64().unwrap();let base=a["actualOriginalCurrentRoleAblatedLogProbability"].as_f64().unwrap();assert!((full-base-a["actualOriginalContextConditionalLogProbabilityGain"].as_f64().unwrap()).abs()<1e-8);}
 }
 #[test]fn native_hierarchical_output_is_normalized_and_uses_exact_target_gradient(){
  let c=AtomicBool::new(false);let mut m=fixture();let groups=(0..).map(|i|format!("native-hierarchical-source-{i}")).take(32).collect::<Vec<_>>();let source0=groups.iter().find(|s|transformer_source_prior::fold(s)==0).unwrap();let source1=groups.iter().find(|s|transformer_source_prior::fold(s)==1).unwrap();let rows=[serde_json::from_value::<Example>(json!({"source":source0,"text":"alpha","prefix":"a","language":"en"})).unwrap(),serde_json::from_value::<Example>(json!({"source":source1,"text":"beta","prefix":"b","language":"en"})).unwrap()];let study=m.identity.study.clone();m=Model::initialize(&rows,study,64<<20,100_000_000,&c).unwrap();m.prepare_original_residual_prior(&rows,64<<20,100_000_000,&c).unwrap();let mut a=m.identity.architecture.clone();a.adaptive_source_prior=true;m.enable_adaptive_original_prior_gate(&a).unwrap();let old=m.weights.clone();let old_bias=m.bias();a.hierarchical_output=true;m.expand_compatible_architecture(&a,71).unwrap();let at=m.group_offset().unwrap();let gate=m.prior_gate_offset().unwrap();assert_eq!(&m.weights[..at],&old[..at]);assert_eq!(&m.weights[m.bias()..],&old[old_bias..]);assert_eq!(&m.weights[gate..m.bias()],&old[at..old_bias]);
  let ids=[BOS,97,114];let target=98;let h=m.forward(&ids,0,&c).unwrap().hidden.pop().unwrap();let p=m.distribution_with_prior(&h,&ids,None).unwrap();assert!((p.iter().map(|&x|x as f64).sum::<f64>()-1.).abs()<1e-5);let mut grad=vec![0.;m.parameter_count()];let(confidence,best,dh)=m.hierarchical_target_backward(&h,&ids,None,target,&mut grad).unwrap();assert!((confidence-p[target]).abs()<1e-7);assert_eq!(best,p.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1).then(b.0.cmp(&a.0))).unwrap().0);let loss=|m:&Model,h:&[f32]|-f64::from(m.distribution_with_prior(h,&ids,None).unwrap()[target].max(1e-20).ln());let bias=m.bias();for i in [at+3,at+8*super::factored_output::groups(BASE)+target/super::factored_output::group_width(BASE),target*8+3,bias+target,gate+3]{let old=m.weights[i];m.weights[i]=old+0.001;let plus=loss(&m,&h);m.weights[i]=old-0.001;let minus=loss(&m,&h);m.weights[i]=old;let numeric=(plus-minus)/0.002;assert!((numeric-f64::from(grad[i])).abs()<0.025+0.03*numeric.abs());}let mut x=h.clone();x[3]+=0.001;let plus=loss(&m,&x);x[3]-=0.002;let minus=loss(&m,&x);assert!(((plus-minus)/0.002-f64::from(dh[3])).abs()<0.03);
 }
 #[test]fn transformer_actual_original_alignment_gradient(){
  let mut m=fixture();let c=AtomicBool::new(false);let a=[BOS,97,114];let b=[BOS,98,105];let x=[98,97,114];let y=[105,98,97];let segments=[a.as_slice(),b.as_slice(),x.as_slice(),y.as_slice()];
  let mut grad=vec![0.;m.parameter_count()];let original=m.original_context_alignment(segments,&mut grad,1.,&c).unwrap();assert!(original.is_finite());
  let [q,k,v,o,f1,f2]=m.offsets(0);for i in [97*8+3,q+7,k+9,v+19,o+15,f1+13,f2+27]{
   let old=m.weights[i];let mut unused=vec![0.;m.parameter_count()];m.weights[i]=old+0.001;let plus=m.original_context_alignment(segments,&mut unused,1.,&c).unwrap();m.weights[i]=old-0.001;let minus=m.original_context_alignment(segments,&mut unused,1.,&c).unwrap();m.weights[i]=old;
   let numeric=(plus-minus)/0.002;assert!((numeric-f64::from(grad[i])).abs()<0.025+0.03*numeric.abs(),"aligned coefficient {i}: exact {} numeric {}",grad[i],numeric);
  }
 }

 #[test]fn native_context_generation_objective_and_exact_prior_gate_transfer(){
  let c=AtomicBool::new(false);let mut m=fixture();let groups=(0..).map(|i|format!("native-gate-source-{i}")).take(32).collect::<Vec<_>>();let source0=groups.iter().find(|s|transformer_source_prior::fold(s)==0).unwrap();let source1=groups.iter().find(|s|transformer_source_prior::fold(s)==1).unwrap();
  let original=[serde_json::from_value::<Example>(json!({"source":source0,"text":"alpha","prefix":"a","language":"en"})).unwrap(),serde_json::from_value::<Example>(json!({"source":source1,"text":"beta","prefix":"b","language":"en"})).unwrap()];
  let study=m.identity.study.clone();m=Model::initialize(&original,study,64<<20,100_000_000,&c).unwrap();m.prepare_original_residual_prior(&original,64<<20,100_000_000,&c).unwrap();
  let input=[BOS,97,114];let label=[97,114,98];let before=m.forward(&input,0,&c).unwrap();let old=m.distribution_with_prior(&before.hidden[2],&input,None).unwrap();let previous=m.weights.clone();let bias=m.bias();let mut architecture=m.identity.architecture.clone();architecture.adaptive_source_prior=true;m.enable_adaptive_original_prior_gate(&architecture).unwrap();
  assert_eq!(&m.weights[..bias],&previous[..bias]);assert_eq!(&m.weights[m.bias()..],&previous[bias..]);assert_eq!(old,m.distribution_with_prior(&m.forward(&input,0,&c).unwrap().hidden[2],&input,None).unwrap());let mut grown=m.identity.architecture.clone();grown.layers+=2;let preserved=m.distribution_with_prior(&m.forward(&input,0,&c).unwrap().hidden[2],&input,None).unwrap();m.expand_compatible_architecture(&grown,71).unwrap();assert_eq!(preserved,m.distribution_with_prior(&m.forward(&input,0,&c).unwrap().hidden[2],&input,None).unwrap());
  let at=m.prior_gate_offset().unwrap();let mut grad=vec![0.;m.parameter_count()];let forward=m.forward(&input,0,&c).unwrap();m.backward(&input,0,&label,1,&forward,&mut grad,&c,None).unwrap();
  let objective=|m:&Model|->f64{let f=m.forward(&input,0,&c).unwrap();f.hidden.iter().enumerate().map(|(i,h)|-f64::from(m.distribution_with_prior(h,&input[..=i],None).unwrap()[label[i]].ln())).sum()};
  for i in [at,at+3,at+m.identity.architecture.width]{let old=m.weights[i];m.weights[i]=old+0.001;let plus=objective(&m);m.weights[i]=old-0.001;let minus=objective(&m);m.weights[i]=old;let numeric=(plus-minus)/0.002;assert!((numeric-f64::from(grad[i])).abs()<0.025+0.03*numeric.abs());}
  let ctx0=[97,114];let ctx1=[98,105];let reply0=[97,98];let reply1=[105,98];let role=[32];let segments=[ctx0.as_slice(),ctx1.as_slice()];let replies=[reply0.as_slice(),reply1.as_slice()];let mut grad=vec![0.;m.parameter_count()];m.original_causal_response_correspondence(segments,replies,&role,[None,None],&mut grad,1.,&c).unwrap();
  let [q,k,_,_,_,_]=m.offsets(0);for i in [q+7,k+9,at+3,at+m.identity.architecture.width]{let old=m.weights[i];let mut unused=vec![0.;m.parameter_count()];m.weights[i]=old+0.001;let plus=m.original_causal_response_correspondence(segments,replies,&role,[None,None],&mut unused,1.,&c).unwrap();m.weights[i]=old-0.001;let minus=m.original_causal_response_correspondence(segments,replies,&role,[None,None],&mut unused,1.,&c).unwrap();m.weights[i]=old;let numeric=(plus-minus)/0.002;assert!((numeric-f64::from(grad[i])).abs()<0.025+0.03*numeric.abs(),"conditional coefficient {i} actual {} finite difference {}",grad[i],numeric);}
 }

 #[test]fn transformer_long_context_fit_matches_stream_and_derivative(){
  let mut m=fixture();let c=AtomicBool::new(false);let ids=(0..23).map(|i|97+i%11).collect::<Vec<_>>();let f=m.forward(&ids,5,&c).unwrap();let mut state=m.state_at(5);
  for(i,&id)in ids.iter().enumerate(){m.consume(&mut state,id,&c).unwrap();for(a,b)in f.hidden[i].iter().zip(&state.hidden){assert!((a-b).abs()<2e-6,"training/stream state at {}",i);}}
  let labels=(0..ids.len()).map(|i|98+i%11).collect::<Vec<_>>();let first=5+ids.len()-2;let mut grad=vec![0.;m.parameter_count()];m.backward(&ids,5,&labels,first,&f,&mut grad,&c,None).unwrap();
  let loss=|m:&Model|->f64{let f=m.forward(&ids,5,&c).unwrap();f.hidden.iter().enumerate().filter(|(i,_)|5+i+1>=first).map(|(i,h)|-f64::from(m.distribution(h).unwrap()[labels[i]].ln())).sum()};
  let [q,k,_,_,_,_]=m.offsets(0);for i in [97*8+3,q+7,k+9]{let old=m.weights[i];m.weights[i]=old+0.001;let plus=loss(&m);m.weights[i]=old-0.001;let minus=loss(&m);m.weights[i]=old;let numeric=(plus-minus)/0.002;assert!((numeric-f64::from(grad[i])).abs()<0.025+0.03*numeric.abs());}
  m.identity.study.exact_retained_context_training=true;let(start,end)=m.training_span(21,30);assert_eq!(start,21-m.receptive_tokens());assert_eq!(end,25);assert!(end-start>m.context());
 }
 #[test]fn balanced_original_order_preserves_all_rows_and_spreads_language_exposure(){
  let c=AtomicBool::new(false);let mut rows=vec![];for i in 0..15{let language=if i<12{"en"}else{"fr"};let length=if i%3==0{20}else{5};rows.push(serde_json::from_value::<Example>(json!({"source":format!("group-{language}-{}",i%3),"record":i.to_string(),"text":"x".repeat(length),"prefix":"context","language":language})).unwrap());}let pin=digest_rows(&rows);let order=Model::interleaved_original_order(&rows,&pin,0,true,&c).unwrap();assert_eq!(order.len(),rows.len());assert_eq!(order.iter().copied().collect::<BTreeSet<_>>(),(0..rows.len()).collect());assert!(order[..5].iter().any(|&i|rows[i].language=="fr"));assert!(order[5..10].iter().any(|&i|rows[i].language=="fr"));assert_eq!(order,Model::interleaved_original_order(&rows,&pin,0,true,&c).unwrap());assert_eq!(digest_rows(&rows),pin);
 }
 #[test]fn original_consolidation_resumes_exact_source_without_new_inventory(){
  let c=AtomicBool::new(false);let rows=[serde_json::from_value::<Example>(json!({"source":"original-en","text":"a genuine reply","prefix":"a question", "language":"en"})).unwrap(),serde_json::from_value::<Example>(json!({"source":"original-fr","text":"une réponse","prefix":"une question", "language":"fr"})).unwrap()];
  let study=fixture().identity.study.clone();let mut m=Model::initialize(&rows,study,64<<20,100_000_000,&c).unwrap();m.fit_quantum(&rows,64<<20,100_000_000,&c).unwrap();assert!(m.completed());let original=m.identity.fitting_digest.clone();let original_targets=m.target_count();let original_weights=m.weights.clone();let original_sources=m.identity.source_ids.clone();
  let order=Model::consolidation_order(&rows,&original,0,&c).unwrap();let first=&rows[order[0]];let enc=indexed_tokenizer::Encoder::new(&m.identity.merges,first.prefix.len().max(first.text.len()),true);let pos=enc.encode(&first.prefix).len()+1;let start=pos.saturating_sub(m.receptive_tokens());let one=source_resident_bytes(&rows)/16+rows.len()as u64*1024+enc.work_extent(first.prefix.len())+enc.work_extent(first.text.len())+m.training_span_work(pos-start,1);
  let p=m.consolidate_original(&rows,None,9,0.25,64<<20,one,&c).unwrap();assert_eq!(p["actualReplayTargetsThisGrant"],1);assert!(!m.completed());assert!(m.consolidate_original(&rows[..1],None,9,0.25,64<<20,100_000_000,&c).is_err());
  let mut bytes=vec![];let pin=write(&m,&mut bytes,&c).unwrap();let(mut reopened,actual)=read(bytes.as_slice(),64<<20,&c).unwrap();assert_eq!(pin,actual);let p=reopened.consolidate_original(&rows,None,9,0.25,64<<20,100_000_000,&c).unwrap();assert_eq!(p["actualConsolidationComplete"],true);assert!(reopened.completed());assert_eq!(reopened.target_count(),original_targets+9);assert_eq!(reopened.identity.lifetime_replayed_targets,9);assert_eq!(reopened.identity.fitting_digest,original);assert_eq!(reopened.identity.source_ids,original_sources);assert_ne!(reopened.weights,original_weights);
 }
 #[test]fn exact_retained_causal_field_matches_full_original_prefill(){
  let m=fixture();let c=AtomicBool::new(false);let prefix=(0..60).map(|i|97+i%11).collect::<Vec<_>>();let mut full=m.state();m.consume(&mut full,BOS,&c).unwrap();for &i in &prefix{m.consume(&mut full,i,&c).unwrap();}let mut bounded=m.prefill_retained_field(&prefix,&c).unwrap();assert!(bounded.origin>0&&m.state_valid(&bounded));
  let equal=|a:&State,b:&State|{assert_eq!(a.position,b.position);assert_eq!(a.history,b.history);for(x,y)in a.hidden.iter().zip(&b.hidden){assert!((x-y).abs()<2e-6);}for(x,y)in a.layers.iter().zip(&b.layers){assert_eq!(x.keys.len(),y.keys.len());for(x,y)in x.keys.iter().chain(&x.values).zip(y.keys.iter().chain(&y.values)){for(a,b)in x.iter().zip(y){assert!((a-b).abs()<2e-6);}}}};equal(&full,&bounded);
  for token in [97,103,112,98]{m.consume(&mut full,token,&c).unwrap();m.consume(&mut bounded,token,&c).unwrap();equal(&full,&bounded);}
 }

}

#[derive(Clone,Default,Serialize,Deserialize)]
struct ContextScore{tokens:u64,correct:u64,loss:f64,context_tokens:u64,conditional:f64,ablated:f64,groups:BTreeSet<String>}
impl ContextScore{
 fn add(&mut self,other:&Self){self.tokens=self.tokens.saturating_add(other.tokens);self.correct=self.correct.saturating_add(other.correct);self.loss+=other.loss;self.context_tokens=self.context_tokens.saturating_add(other.context_tokens);self.conditional+=other.conditional;self.ablated+=other.ablated;self.groups.extend(other.groups.iter().cloned());}
 fn gain(&self)->Option<f64>{(self.context_tokens>0).then(||(self.ablated-self.conditional)/self.context_tokens as f64)}
 fn valid(&self)->bool{self.correct<=self.tokens&&self.context_tokens<=self.tokens&&[self.loss,self.conditional,self.ablated].iter().all(|v|v.is_finite()&&*v>=0.)&&self.groups.iter().all(|g|g.len()==64&&g.bytes().all(|c|c.is_ascii_hexdigit()))}
}
#[derive(Clone,Serialize,Deserialize,PartialEq)]
struct Qualification{tokens:u64,groups:u64,context_tokens:u64,gain:f64}
impl Qualification{fn from(q:&Value)->Self{Self{tokens:q["qualification"]["minimumTargetTokens"].as_u64().unwrap_or(1024).max(1024),groups:q["qualification"]["minimumSourceGroups"].as_u64().unwrap_or(3).max(3),context_tokens:q["qualification"]["minimumContextualTargetTokens"].as_u64().unwrap_or(512).max(512),gain:q["qualification"]["minimumContextCrossEntropyGain"].as_f64().filter(|v|v.is_finite()).unwrap_or(0.05).max(0.05)}}fn qualifies(&self,s:&ContextScore,complete:bool)->bool{complete&&s.tokens>=self.tokens&&s.context_tokens>=self.context_tokens&&s.groups.len()as u64>=self.groups&&s.gain().is_some_and(|g|g>=self.gain)}}
#[derive(Serialize,Deserialize)]struct AssessmentCursor{checkpoint:String,source_digest:String,policy:Qualification,row:usize,total:ContextScore,languages:BTreeMap<String,ContextScore>,kinds:BTreeMap<String,BTreeMap<String,ContextScore>>}
impl Model{
 /// Continue a completely new original source cohort from the exact previous
 /// transformer without replacing its token identities, optimizer or
 /// coefficients. Keep the cumulative ordered source ledger for comparison.
 fn compatible_architecture_growth(&self,architecture:&Architecture)->bool{
  let old=&self.identity.architecture;let mut expected=old.clone();expected.layers=architecture.layers;expected.context=architecture.context;expected.feed_forward=architecture.feed_forward;expected.width=architecture.width;expected.heads=architecture.heads;expected.adaptive_source_prior=architecture.adaptive_source_prior;expected.hierarchical_output=architecture.hierarchical_output;
  architecture.layers>=old.layers&&architecture.context>=old.context&&architecture.feed_forward>=old.feed_forward&&architecture.width>=old.width&&architecture.heads>=old.heads&&architecture.heads>0&&architecture.width%architecture.heads==0&&old.width/old.heads==architecture.width/architecture.heads&&(!old.hierarchical_output||architecture.hierarchical_output)&&(!old.adaptive_source_prior||architecture.adaptive_source_prior)&&(!architecture.adaptive_source_prior||self.prior.is_some()||old.adaptive_source_prior)&&expected==*architecture
 }
 /// Grow learned capacity without erasing any existing numerical or optimizer
 /// coordinate. New hidden channels have independent input projections and
 /// zero outgoing weights; newly added residual layers initially contribute
 /// zero. All earlier computations are preserved up to floating reduction
 /// order, and the newly connected coordinates can learn from real targets.
 fn expand_compatible_architecture(&mut self,architecture:&Architecture,seed:u64)->Result<()>{
  if !self.compatible_architecture_growth(architecture){return Err("E_REVISION: compatible native transformer growth required".into());}
  if architecture.width!=self.identity.architecture.width{return self.expand_width_compatible(architecture,seed);}
  let old=self.identity.architecture.clone();let d=old.width;let f=old.feed_forward;let nf=architecture.feed_forward;let old_stride=old.stride().ok_or_else(mem_error)?;let new_stride=architecture.stride().ok_or_else(mem_error)?;let extent=architecture.count(self.identity.pieces.len())?;let mut rng=seed^self.identity.updates;
  let mut uniform=||{rng=rng.wrapping_add(0x9e3779b97f4a7c15);let mut z=rng;z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);z^=z>>31;(z>>40)as f32/(1u32<<24)as f32*2.-1.};
  let mut additions=Vec::new();
  for _ in old.layers..architecture.layers{for i in 0..new_stride{let residual_output=(3*d*d..4*d*d).contains(&i)||i>=4*d*d+d*nf;let denom=if i<4*d*d{d}else{d+nf};additions.push(if residual_output{0.}else{uniform()*(6./denom as f32).sqrt()});}}
  let old_bias=self.bias();let old_block_end=self.group_offset().or_else(||self.prior_gate_offset()).unwrap_or(old_bias);let old_block_start=self.identity.pieces.len()*d;let new_group=if !old.hierarchical_output&&architecture.hierarchical_output{let mut rows=Self::initialize_group_rows(&self.weights,self.identity.pieces.len(),d,old_bias);let n=super::factored_output::groups(self.identity.pieces.len())*d;for x in &mut rows[..n]{*x*=self.tied_output_scale();}rows}else{vec![]};
  if old_block_end!=old_block_start+old.layers*old_stride{return Err("E_INTEGRITY: previous native residual layer coordinates".into());}
  // Transfer all three tensors as one coordinate mapping before replacing
  // the live state. This also handles widening and deepening together.
  let mut transfer=|source:&[f32],weights:bool|->Result<Vec<f32>>{
   let mut target=Vec::new();target.try_reserve_exact(extent).map_err(|_|mem_error())?;target.extend_from_slice(&source[..old_block_start]);
   for layer in 0..old.layers{let at=old_block_start+layer*old_stride;let ff1=at+4*d*d;let ff2=ff1+f*d;target.extend_from_slice(&source[at..ff2]);
    for _ in 0..(nf-f)*d{target.push(if weights{uniform()*(6./(d+nf)as f32).sqrt()}else{0.});}
    for row in 0..d{target.extend_from_slice(&source[ff2+row*f..ff2+(row+1)*f]);target.resize(target.len()+nf-f,0.);}
   }
   if weights{target.extend_from_slice(&additions);}else{target.resize(target.len()+additions.len(),0.);}
   let previous_gate=if old.adaptive_source_prior{d+1}else{0};let before_gate=old_bias-previous_gate;target.extend_from_slice(&source[old_block_end..before_gate]);
   if weights{target.extend_from_slice(&new_group);}else{target.resize(target.len()+new_group.len(),0.);}
   if old.adaptive_source_prior{target.extend_from_slice(&source[before_gate..old_bias]);}else if architecture.adaptive_source_prior{target.resize(target.len()+d+1,0.);}
   target.extend_from_slice(&source[old_bias..]);if target.len()!=extent{return Err("E_INTEGRITY: exact native expanded coordinate extent".into());}Ok(target)
  };
  let weights=transfer(&self.weights,true)?;let first=transfer(&self.first,false)?;let second=transfer(&self.second,false)?;self.weights=weights;self.first=first;self.second=second;
  self.identity.architecture=architecture.clone();self.identity.study.architecture=architecture.clone();Ok(())
 }
 /// Function-preserving expansion of the learned residual state and its
 /// attention head inventory. Existing head width is unchanged, so rotary
 /// positions and all prior attention relationships retain their meanings.
 /// RMS normalization requires a sqrt(width ratio) scale on surviving
 /// coordinates; the tied output projection is correspondingly normalized.
 /// Newly added paths have zero initial influence but learnable incoming
 /// coordinates. The complete original checkpoint remains recoverable.
 fn expand_width_compatible(&mut self,architecture:&Architecture,seed:u64)->Result<()>{
  let old=self.identity.architecture.clone();let d=old.width;let nd=architecture.width;let f=old.feed_forward;let nf=architecture.feed_forward;let v=self.identity.pieces.len();let old_stride=old.stride().ok_or_else(mem_error)?;let new_stride=architecture.stride().ok_or_else(mem_error)?;let n=architecture.count(v)?;let factor=(nd as f32/d as f32).sqrt();let inverse=factor.recip();let old_bias=self.bias();let new_bias=n-v;
  if nd<=d||!self.compatible_architecture_growth(architecture)||!factor.is_finite()||factor<=1.{return Err("E_REVISION: compatible learned state and attention growth required".into());}
  let alloc=||->Result<Vec<f32>>{let mut x=Vec::new();x.try_reserve_exact(n).map_err(|_|mem_error())?;x.resize(n,0.);Ok(x)};let mut w=alloc()?;let mut m=alloc()?;let mut q=alloc()?;let mut rng=seed^self.identity.updates;let mut mapped=0usize;
  let mut random=||{rng=rng.wrapping_add(0x9e3779b97f4a7c15);let mut z=rng;z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);z^=z>>31;(z>>40)as f32/(1u32<<24)as f32*2.-1.};
  // Transform first and second optimizer moments by the corresponding
  // coordinate derivative, not by the parameter's forward scaling.
  let mut put=|a:usize,b:usize,s:f32,w:&mut[f32],m:&mut[f32],q:&mut[f32]|{w[b]=self.weights[a]*s;m[b]=self.first[a]/s;q[b]=self.second[a]/(s*s);mapped+=1;};
  for id in 0..v{for i in 0..d{put(id*d+i,id*nd+i,factor,&mut w,&mut m,&mut q);}}
  for layer in 0..architecture.layers{let nb=v*nd+layer*new_stride;let ob=v*d+layer*old_stride;let existing=layer<old.layers;
   // Q, K, V preserve the previous heads; extra heads and extra input
   // coordinates use newly learnable projections. The output rows connecting
   // additional heads to the residual stream are initially zero.
   for matrix in 0..4{for r in 0..nd{for col in 0..nd{let b=nb+matrix*nd*nd+r*nd+col;if existing&&r<d&&col<d{let a=ob+matrix*d*d+r*d+col;put(a,b,if matrix<2{inverse}else{1.},&mut w,&mut m,&mut q);}else if matrix<3{w[b]=random()*(3./nd as f32).sqrt();}}}}
   let ni=nb+4*nd*nd;let no=ni+nf*nd;let oi=ob+4*d*d;let oo=oi+f*d;
   for r in 0..nf{for col in 0..nd{let b=ni+r*nd+col;if existing&&r<f&&col<d{put(oi+r*d+col,b,inverse,&mut w,&mut m,&mut q);}else{w[b]=random()*(6./(nd+nf)as f32).sqrt();}}}
   for r in 0..nd{for col in 0..nf{if existing&&r<d&&col<f{put(oo+r*f+col,no+r*nf+col,factor,&mut w,&mut m,&mut q);}}}
  }
  let groups=super::factored_output::groups(v);let new_gate=architecture.adaptive_source_prior.then_some(new_bias-nd-1);let new_group=architecture.hierarchical_output.then_some(new_gate.unwrap_or(new_bias)-groups*(nd+1));
  if let Some(nb)=new_group{if let Some(ob)=self.group_offset(){for g in 0..groups{for i in 0..nd{if i<d{put(ob+g*d+i,nb+g*nd+i,inverse,&mut w,&mut m,&mut q);}else{w[nb+g*nd+i]=random()*(3./nd as f32).sqrt();}}put(ob+groups*d+g,nb+groups*nd+g,1.,&mut w,&mut m,&mut q);}}
   else{let init=Self::initialize_group_rows(&self.weights,v,d,old_bias);for g in 0..groups{for i in 0..d{w[nb+g*nd+i]=init[g*d+i]*self.tied_output_scale()*inverse;}w[nb+groups*nd+g]=init[groups*d+g];}}}
  if let Some(nb)=new_gate{if let Some(ob)=self.prior_gate_offset(){for i in 0..d{put(ob+i,nb+i,inverse,&mut w,&mut m,&mut q);}for i in d..nd{w[nb+i]=random()*(3./nd as f32).sqrt();}put(ob+d,nb+nd,1.,&mut w,&mut m,&mut q);}}
  for id in 0..v{put(old_bias+id,new_bias+id,1.,&mut w,&mut m,&mut q);}
  drop(put);if mapped!=self.weights.len()||w.iter().chain(&m).chain(&q).any(|x|!x.is_finite()){return Err("E_INTEGRITY: expanded native state did not map every learned coordinate".into());}
  if self.identity.tied_output_base_width==0{self.identity.tied_output_base_width=d;}self.weights=w;self.first=m;self.second=q;self.identity.architecture=architecture.clone();self.identity.study.architecture=architecture.clone();Ok(())
 }
 fn enable_adaptive_original_prior_gate(&mut self,architecture:&Architecture)->Result<()>{
  if self.identity.architecture.adaptive_source_prior||architecture.layers!=self.identity.architecture.layers||architecture.feed_forward!=self.identity.architecture.feed_forward||!architecture.adaptive_source_prior||architecture.hierarchical_output!=self.identity.architecture.hierarchical_output{return Err("E_REVISION: exact lexical gate-only transfer required".into());}self.expand_compatible_architecture(architecture,self.identity.study.seed)
 }
 pub fn begin_fresh_original_acquisition(&mut self,rows:&[Example],study:Study,memory:u64,c:&AtomicBool)->Result<()>{
  let growth=self.identity.architecture!=study.architecture&&self.compatible_architecture_growth(&study.architecture);
  if !self.completed()||self.identity.architecture!=study.architecture&&!growth||rows.is_empty()||study.epochs==0||!study.learning_rate.is_finite()||study.learning_rate<=0.||study.learning_rate>0.1||study.batch_target_tokens==0||!study.context_alignment_weight.is_finite()||study.context_alignment_weight<0.{return Err("E_REVISION: complete compatible transformer and fresh original study required".into());}
  if rows.iter().any(|r|self.identity.source_ids.contains(&hash(r.source.as_bytes()))||self.identity.source_text_digests.contains(&r.content_digest())||self.identity.source_text_digests.contains(&hash(r.text.as_bytes()))||r.has_original_context()&&self.identity.source_text_digests.contains(&hash(r.prefix.as_bytes()))){return Err("E_SCOPE: fresh transformer source overlaps exact prior learning inventory".into());}
  if growth{let requested=study.architecture.resident(self.identity.pieces.len(),study.architecture.context,true).saturating_add(source_resident_bytes(rows)).saturating_add(self.prior_resident()).saturating_add(self.weights.len()as u64*12);if requested>memory{return Err(mem_error());}self.expand_compatible_architecture(&study.architecture,study.seed)?;}
  let digest=digest_rows(rows);for r in rows{cancelled(c)?;self.identity.source_ids.insert(hash(r.source.as_bytes()));self.identity.source_text_digests.insert(hash(r.text.as_bytes()));self.identity.source_text_digests.insert(r.content_digest());if r.has_original_context(){self.identity.source_text_digests.insert(hash(r.prefix.as_bytes()));}}
  self.identity.fitting_digest=hash(format!("{}:{}",self.identity.fitting_digest,digest).as_bytes());self.identity.active_fit_digest=Some(digest);self.identity.study=study;self.identity.cursor=Cursor{epoch:0,row:0,next_target:0};self.identity.fit_complete=false;self.identity.consolidation=None;Ok(())
 }
 fn exact_reference_ledger(&self,rows:&[Example],cohorts:Option<&Value>)->bool{
  if digest_rows(rows)==self.identity.fitting_digest{return true;}let Some(cohorts)=cohorts.and_then(Value::as_array).filter(|r|!r.is_empty())else{return false;};let mut at=0usize;let mut combined=None::<String>;
  for cohort in cohorts{let Some(n)=cohort.as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v>0)else{return false;};let Some(end)=at.checked_add(n).filter(|v|*v<=rows.len())else{return false;};let pin=digest_rows(&rows[at..end]);combined=Some(match combined.take(){None=>pin,Some(prior)=>hash(format!("{prior}:{pin}").as_bytes())});at=end;}
  at==rows.len()&&combined.as_deref()==Some(self.identity.fitting_digest.as_str())
 }
 /// Replay authentic prior and current learned sources, preserving exact
 /// source-group/fold identity. The ordered original ledger is independently
 /// verified, and no new acquisition source or lexical count is invented.
 /// A round rotates within groups and interleaves languages so high-volume
 /// recent languages cannot erase a rare earlier language merely by frequency.
 fn consolidation_order(rows:&[Example],ledger:&str,round:u64,c:&AtomicBool)->Result<Vec<usize>>{Self::interleaved_original_order(rows,ledger,round,false,c)}
 fn interleaved_original_order(rows:&[Example],ledger:&str,round:u64,proportional:bool,c:&AtomicBool)->Result<Vec<usize>>{
  let mut languages=BTreeMap::<&str,BTreeMap<&str,Vec<usize>>>::new();for(i,r)in rows.iter().enumerate(){cancelled(c)?;languages.entry(&r.language).or_default().entry(&r.source).or_default().push(i);}
  let mut queues=Vec::new();for(_,groups)in languages{
   let mut groups=groups.into_iter().collect::<Vec<_>>();groups.sort_by_cached_key(|(source,_)|hash(format!("{ledger}:{round}:{source}").as_bytes()));
   let mut q=Vec::with_capacity(groups.iter().map(|(_,r)|r.len()).sum());let max=groups.iter().map(|(_,r)|r.len()).max().unwrap_or(0);
   for pass in 0..max{for(source,records)in &groups{cancelled(c)?;if pass<records.len(){let offset=hash(format!("{ledger}:{round}:{source}:record").as_bytes());let offset=u64::from_str_radix(&offset[..16],16).unwrap_or(0)as usize%records.len();q.push(records[(offset+pass)%records.len()]);}}}
   queues.push(q);
  }
  // Fresh acquisition tracks each language's fraction of authentic byte
  // exposure, not a row count dominated by long sources. Replay instead
  // balances absolute language exposure to retain rarer learned languages.
  let totals=queues.iter().map(|q|q.iter().map(|&i|rows[i].text.len().max(1)as u64).fold(0u64,u64::saturating_add)).collect::<Vec<_>>();let mut offsets=vec![0usize;queues.len()];let mut bytes=vec![0u64;queues.len()];let mut order=Vec::with_capacity(rows.len());while let Some(next)=(0..queues.len()).filter(|&i|offsets[i]<queues[i].len()).min_by(|&a,&b|{let x=if proportional{u128::from(bytes[a])*u128::from(totals[b].max(1))}else{u128::from(bytes[a])};let y=if proportional{u128::from(bytes[b])*u128::from(totals[a].max(1))}else{u128::from(bytes[b])};x.cmp(&y).then(a.cmp(&b))}){cancelled(c)?;let id=queues[next][offsets[next]];offsets[next]+=1;bytes[next]=bytes[next].saturating_add(rows[id].text.len().max(1)as u64);order.push(id);}if order.len()!=rows.len(){return Err("E_INTEGRITY: original acquisition replay coverage".into());}Ok(order)
 }
 pub fn consolidate_original(&mut self,rows:&[Example],cohorts:Option<&Value>,requested:u64,rate_scale:f32,memory:u64,mut work:u64,c:&AtomicBool)->Result<Value>{
  self.valid(memory,true)?;if !self.identity.fit_complete||requested==0||!rate_scale.is_finite()||rate_scale<=0.||rate_scale>1.||!self.exact_reference_ledger(rows,cohorts){return Err("E_SCOPE: consolidation requires exact previously fitted original source ledger and physical study extent".into());}
  let a=self.identity.architecture.clone();let extent=self.receptive_tokens().saturating_add((a.context/2).max(1));let need=a.resident(self.identity.pieces.len(),extent,true).saturating_add(source_resident_bytes(rows)).saturating_add(self.prior_resident()).saturating_add((rows.len()as u64).saturating_mul(128));if need>memory{return Err(mem_error());}
  let ledger=self.identity.fitting_digest.clone();let plan=hash(&serde_json::to_vec(&json!(["original-balanced-consolidation/1",ledger,cohorts,requested,rate_scale])).map_err(|e|e.to_string())?);
  let mut state=match self.identity.consolidation.clone(){Some(old)if old.replayed_targets<old.requested_targets=>{if old.plan!=plan{return Err("E_REVISION: original consolidation policy changed mid-flight".into());}old},Some(old)if old.plan==plan=>old,_=>Consolidation{ledger:ledger.clone(),plan:plan.clone(),requested_targets:requested,replayed_targets:0,cursor:0,target_in_row:0,rate_scale,round:0}};
  let plan_charge=source_resident_bytes(rows).saturating_div(16).saturating_add((rows.len()as u64).saturating_mul(1024));if work<plan_charge{return Ok(json!({"schema":"asterion.control.original-native-cumulative-consolidation/1","actualConsolidationComplete":false,"actualReplayTargetsThisGrant":0,"actualNativeFitMinimumNextWork":plan_charge,"actualNativeFitMinimumNextMemory":need,"remainingWork":work,"candidateActivated":false}));}work-=plan_charge;
  let mut order=Self::consolidation_order(rows,&ledger,state.round,c)?;let max=rows.iter().map(|r|r.prefix.len().max(r.text.len())).max().unwrap_or(0);let merges=self.identity.merges.clone();let encoder=indexed_tokenizer::Encoder::new(&merges,max,true);let mut gradient=vec![0.;self.weights.len()];let mut batch=0usize;let mut loss=0f64;let mut correct=0usize;let mut learned=0usize;let mut minimum=0u64;let mut used_languages=BTreeMap::<String,u64>::new();
  while state.replayed_targets.saturating_add(learned as u64)<requested{cancelled(c)?;if state.cursor>=order.len(){state.cursor=0;state.target_in_row=0;if work<plan_charge{minimum=plan_charge;state.cursor=order.len();break;}work-=plan_charge;state.round=state.round.saturating_add(1);order=Self::consolidation_order(rows,&ledger,state.round,c)?;}
   let row=&rows[order[state.cursor]];let enc=encoder.work_extent(row.prefix.len()).saturating_add(encoder.work_extent(row.text.len()));if enc>work{minimum=enc;break;}let prefix=encoder.encode(&row.prefix);let anchor=prefix.len()+1;let mut ids=std::iter::once(BOS).chain(prefix).chain(encoder.encode(&row.text)).collect::<Vec<_>>();if row.original_terminal_target(){ids.push(EOS);}let pos=state.target_in_row.max(anchor);if pos>=ids.len(){state.cursor+=1;state.target_in_row=0;continue;}
   let start=pos.saturating_sub(self.receptive_tokens());let remaining=requested.saturating_sub(state.replayed_targets.saturating_add(learned as u64));let upper=ids.len().min(pos.saturating_add((a.context/2).max(1)).min(pos.saturating_add(remaining.min(usize::MAX as u64)as usize)));let mut low=pos+1;let mut high=upper;
   while low<high{let mid=low+(high-low+1)/2;if enc.saturating_add(self.training_span_work(mid-start-1,mid-pos))<=work{low=mid;}else{high=mid-1;}}let end=low;let charge=enc.saturating_add(self.training_span_work(end-start-1,end-pos));if charge>work{minimum=charge;break;}work-=charge;
   let forward=self.forward(&ids[start..end-1],start,c)?;let(l,n,r)=self.backward(&ids[start..end-1],start,&ids[start+1..end],pos,&forward,&mut gradient,c,self.prior.as_ref().and_then(|p|p.original_source_fold(&row.source)))?;if n!=end-pos{return Err("E_INTEGRITY: original consolidation target accounting".into());}loss+=l;correct+=r;learned+=n;batch+=n;*used_languages.entry(row.language.clone()).or_default()+=n as u64;state.target_in_row=end;if end>=ids.len(){state.cursor+=1;state.target_in_row=0;}
   if batch>=self.identity.study.batch_target_tokens{self.update_scaled(&gradient,batch,rate_scale)?;gradient.fill(0.);batch=0;}
  }
  if batch>0{self.update_scaled(&gradient,batch,rate_scale)?;}state.replayed_targets=state.replayed_targets.saturating_add(learned as u64);self.identity.lifetime_replayed_targets=self.identity.lifetime_replayed_targets.saturating_add(learned as u64);let complete=state.replayed_targets==requested;self.identity.consolidation=Some(state.clone());
  Ok(json!({"schema":"asterion.control.original-native-cumulative-consolidation/1","actualConsolidationComplete":complete,"actualOriginalFittingLedgerSha256":ledger,"actualConsolidationPlanSha256":plan,"actualRequestedOriginalReplayTargets":requested,"actualReplayTargetsThisGrant":learned,"actualReplayTargetsForPlan":state.replayed_targets,"actualLifetimeReplayedTargets":self.identity.lifetime_replayed_targets,"actualReplayedLanguageTargetsThisGrant":used_languages,"actualSourceAndLanguageInterleaving":true,"actualExactRetainedContextTraining":true,"actualFitNextTokenAccuracyThisGrant":(learned>0).then(||correct as f64/learned as f64),"actualFitMeanCrossEntropyThisGrant":(learned>0).then(||loss/learned as f64),"actualConsolidationCursor":state,"actualNewSourceIdentitiesAdded":false,"actualOriginalLexicalCountsUnchanged":true,"actualNativeTrainedTargets":self.identity.trained_targets,"actualNativeUpdates":self.identity.updates,"actualNativeFitMinimumNextWork":minimum,"actualNativeFitMinimumNextMemory":need,"remainingWork":work,"candidateActivated":false,"actualIndependentRetentionOrConversationEstablished":false}))
 }
 pub fn minimum_fit_memory(&self,rows:&[Example])->u64{let targets=if self.identity.study.exact_retained_context_training&&self.identity.study.adaptive_original_batch_span{1}else{self.original_target_span_limit()};self.fit_memory_for_targets(rows,targets)}
 pub fn minimum_fit_work(&self,rows:&[Example])->Result<u64>{if self.completed(){return Ok(0);}let a=&self.identity.architecture;let index=if self.identity.cursor.row>=rows.len(){0}else{self.identity.cursor.row};let actual=if self.identity.study.balanced_original_source_order{Self::interleaved_original_order(rows,self.identity.active_fit_digest.as_deref().unwrap_or(&self.identity.fitting_digest),self.identity.cursor.epoch,true,&AtomicBool::new(false))?[index]}else{index};let row=rows.get(actual).ok_or("E_INPUT: original transformer fitting source")?;let encoder=indexed_tokenizer::Encoder::new(&self.identity.merges,row.prefix.len().max(row.text.len()),true);let cost=encoder.work_extent(row.prefix.len()).saturating_add(encoder.work_extent(row.text.len()));let prefix=encoder.encode(&row.prefix).len();let target=encoder.encode(&row.text).len()+usize::from(row.original_terminal_target());let anchor=prefix+1;let pos=self.identity.cursor.next_target.max(anchor);let(start,full_end)=self.training_span(pos,anchor.saturating_add(target));let end=if self.identity.study.exact_retained_context_training{full_end.min(pos.saturating_add(1))}else{full_end};Ok(cost.saturating_add(self.training_span_work(end.saturating_sub(start+1),end.saturating_sub(pos))).saturating_add(if self.identity.study.balanced_original_source_order{source_resident_bytes(rows)/16+(rows.len()as u64).saturating_mul(1024)}else{0}).max(1))}
 fn score_original_row(&self,row:&Example,prefix:&[usize],role:&[usize],targets:&[usize],c:&AtomicBool)->Result<ContextScore>{
  let mut result=ContextScore::default();if row.has_original_context(){result.groups.insert(hash(row.source.as_bytes()));}let mut full=self.prefill_retained_field(prefix,c)?;let mut base=self.prefill_retained_field(role,c)?;
  for &id in targets{cancelled(c)?;let p=self.distribution_with_prior(&full.hidden,&full.history,None)?;let b=self.distribution_with_prior(&base.hidden,&base.history,None)?;let l=-f64::from(p[id].max(1e-20).ln());let ablated=-f64::from(b[id].max(1e-20).ln());result.tokens+=1;result.correct+=u64::from(p.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1)).is_some_and(|(j,_)|j==id));result.loss+=l;if row.has_original_context(){result.context_tokens+=1;result.conditional+=l;result.ablated+=ablated;}self.consume(&mut full,id,c)?;self.consume(&mut base,id,c)?;}Ok(result)
 }
 pub fn assess_quantum(&self,pin:&str,q:&Value,rows:&[Example],memory:u64,mut work:u64,c:&AtomicBool)->Result<Value>{
  self.valid(memory,false)?;if !self.completed()||rows.is_empty()||rows.iter().any(|r|self.identity.source_ids.contains(&hash(r.source.as_bytes()))||self.identity.source_text_digests.contains(&hash(r.text.as_bytes()))||self.identity.source_text_digests.contains(&r.content_digest())||r.has_original_context()&&self.identity.source_text_digests.contains(&hash(r.prefix.as_bytes()))){return Err("E_SCOPE: exact independent transformer source overlaps fit or candidate incomplete".into());}
  let source_digest=digest_rows(rows);let policy=Qualification::from(q);let mut cursor=if let Some(raw)=q.get("assessmentCursor").filter(|v|v.is_object()){let actual=hash(&serde_json::to_vec(raw).map_err(|e|e.to_string())?);if q["assessmentCursorSha256"]!=actual{return Err("E_INTEGRITY: native transformer assessment cursor fingerprint".into());}let prior:AssessmentCursor=serde_json::from_value(raw.clone()).map_err(|e|e.to_string())?;if prior.checkpoint!=pin||prior.source_digest!=source_digest||prior.policy!=policy||prior.row>=rows.len()||!prior.total.valid()||prior.languages.values().any(|s|!s.valid())||prior.languages.values().map(|s|s.tokens).sum::<u64>()!=prior.total.tokens||prior.kinds.values().flat_map(|m|m.values()).any(|s|!s.valid()){return Err("E_INTEGRITY: transformer original assessment continuation".into());}prior}else{AssessmentCursor{checkpoint:pin.into(),source_digest:source_digest.clone(),policy:policy.clone(),row:0,total:ContextScore::default(),languages:BTreeMap::new(),kinds:BTreeMap::new()}};
  let max=rows.iter().map(|r|r.prefix.len().max(r.text.len())).max().unwrap_or(0);if self.inference_resident(2,max).saturating_add(source_resident_bytes(rows))>memory{return Err(mem_error());}
  let enc=indexed_tokenizer::Encoder::new(&self.identity.merges,max,indexed_tokenizer::Encoder::estimate(self.identity.merges.len(),max)<=memory/8);let mut processed=0u64;let mut minimum=0u64;
  while cursor.row<rows.len(){cancelled(c)?;let r=&rows[cursor.row];let encode_work=enc.work_extent(r.prefix.len()).saturating_add(enc.work_extent(r.text.len())).saturating_add(enc.work_extent(r.ablated_prefix().len()));
   if encode_work>work{minimum=encode_work;break;}let prefix=enc.encode(&r.prefix);let role=enc.encode(r.ablated_prefix());let mut targets=enc.encode(&r.text);if r.original_terminal_target(){targets.push(EOS);}
   let charge=encode_work.saturating_add(self.consume_work().saturating_mul((prefix.len().saturating_add(1).min(self.receptive_tokens())+role.len().saturating_add(1).min(self.receptive_tokens())+2*targets.len())as u64)).saturating_add(self.predict_work().saturating_mul(2*targets.len()as u64));if charge>work{minimum=charge;break;}work-=charge;
   let score=self.score_original_row(r,&prefix,&role,&targets,c)?;processed+=score.tokens;cursor.total.add(&score);cursor.languages.entry(r.language.clone()).or_default().add(&score);cursor.kinds.entry(r.language.clone()).or_default().entry(r.context_kind.clone()).or_default().add(&score);cursor.row+=1;
  }
  let complete=cursor.row==rows.len();let describe=|s:&ContextScore|json!({"tokens":s.tokens,"nextTokenAccuracy":s.correct as f64/s.tokens.max(1)as f64,"meanCrossEntropy":s.loss/s.tokens.max(1)as f64,"actualLanguageContextMetricsComplete":complete,"contextualTargetTokens":s.context_tokens,"contextAblationTargetTokens":s.context_tokens,"actualIndependentContextSourceGroupCount":s.groups.len(),"actualOriginalContextSourceGroups":s.groups,"conditionalCrossEntropy":(s.context_tokens>0).then(||s.conditional/s.context_tokens as f64),"contextAblationCrossEntropy":(s.context_tokens>0).then(||s.ablated/s.context_tokens as f64),"contextualCrossEntropyGain":s.gain(),"actualLanguageContextEvidenceQualified":policy.qualifies(s,complete)});
  let languages=cursor.languages.iter().map(|(lang,s)|{let mut v=describe(s);v["language"]=json!(lang);v["originalSourceLanguageSpecificallyIdentified"]=json!(lang!="und"&&!lang.is_empty());v}).collect::<Vec<_>>();
  let kinds=cursor.kinds.iter().map(|(language,kinds)|json!({"language":language,"originalSourceLanguageSpecificallyIdentified":language!="und"&&!language.is_empty(),"actualOriginalContextKinds":kinds.iter().map(|(kind,s)|{let mut row=describe(s);row["contextKind"]=json!(kind);row["actualContextKindEvidenceQualified"]=json!(policy.qualifies(s,complete));row}).collect::<Vec<_>>()})).collect::<Vec<_>>();
  let qualified=languages.iter().filter(|v|v["actualLanguageContextEvidenceQualified"]==true&&v["originalSourceLanguageSpecificallyIdentified"]==true).map(|v|v["language"].clone()).collect::<Vec<_>>();
  let mut result=describe(&cursor.total);result["schema"]=json!("asterion.control.frozen-native-transformer-assessment/1");result["checkpointSha256"]=json!(pin);result["evaluationSourceDigest"]=json!(source_digest);result["assessmentComplete"]=json!(complete);result["assessmentTokensProcessedThisGrant"]=json!(processed);result["minimumNextWork"]=json!(minimum);result["completedRows"]=json!(cursor.row);result["totalRows"]=json!(rows.len());result["sourceGroups"]=json!(rows.iter().map(|r|&r.source).collect::<BTreeSet<_>>().len());result["contextualCandidateEvidenceQualified"]=json!(policy.qualifies(&cursor.total,complete));result["actualAllAssessedLanguagesContextQualified"]=json!(!languages.is_empty()&&languages.iter().all(|r|r["actualLanguageContextEvidenceQualified"]==true));result["actualMatchedCurrentRoleContextAblation"]=json!(true);result["actualContextKindMeasuresByLanguage"]=json!(kinds);result["perLanguage"]=json!(languages);result["ablatedTargetTokens"]=json!(cursor.total.context_tokens);result["perplexity"]=json!((cursor.total.loss/cursor.total.tokens.max(1)as f64).exp());result["sourceIdentityOverlapRows"]=json!(0);result["exactTextOverlapRows"]=json!(0);result["freeformCommunicationQualityNotEstablishedByTokenMetrics"]=json!(true);result["weightsUpdated"]=json!(false);result["candidateActivated"]=json!(false);result["exactSourceAndTextDisjoint"]=json!(true);result["trainingSourceInventoryComplete"]=json!(true);result["generalLanguageQualified"]=json!(false);result["actualCausalTransformerPrecedingContextAssessment"]=json!({"schema":"asterion.control.native-transformer-preceding-context-assessment/1","checkpointSha256":pin,"evaluationSourceDigest":source_digest,"actualMatchedOriginalPrecedingContextAndCurrentRoleAblation":true,"actualExactIndependentSourceEvidence":true,"actualCompletedAssessment":complete,"actualQualifiedOriginalPrecedingContextLanguages":qualified,"externalEffectsAuthorized":false,"actualFreeformConversationEstablished":false});result["remainingWork"]=json!(work);
  if !complete{let raw=serde_json::to_value(&cursor).map_err(|e|e.to_string())?;result["assessmentCursorSha256"]=json!(hash(&serde_json::to_vec(&raw).map_err(|e|e.to_string())?));result["assessmentCursor"]=raw;}
  Ok(result)
 }
}
