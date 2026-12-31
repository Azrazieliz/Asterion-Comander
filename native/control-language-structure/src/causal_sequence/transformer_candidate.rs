//! Asterion-owned causal transformer challenger. Full-vocabulary softmax,
//! pre-normalized residual attention and feed-forward blocks, rotary source
//! positions, exact reverse derivatives and coefficient-wise AdamW.
//! Its predecessor remains recoverable and no model grants effect authority.
use super::*;
use std::io::{Read,Write};
use sha2::{Digest,Sha256};
use super::transformer_source_prior::{self,Prior,Metadata as PriorMetadata};

#[derive(Clone,Serialize,Deserialize,PartialEq,Eq)]
pub struct Architecture{pub width:usize,pub layers:usize,pub heads:usize,pub feed_forward:usize,pub context:usize,pub vocabulary:usize,#[serde(default,skip_serializing_if="false_gate")]pub adaptive_source_prior:bool}
fn false_gate(v:&bool)->bool{!*v}
#[derive(Clone,Serialize,Deserialize)]
pub struct Study{pub architecture:Architecture,pub seed:u64,pub epochs:u64,pub learning_rate:f32,pub batch_target_tokens:usize,#[serde(default,skip_serializing_if="zero_alignment")]pub context_alignment_weight:f32,#[serde(default,skip_serializing_if="false_gate")]pub exact_retained_context_training:bool}
fn zero_alignment(v:&f32)->bool{*v==0.}
fn correspondence_context(r:&Example)->&str{r.prefix.strip_suffix(r.ablated_prefix()).unwrap_or(&r.prefix)}
#[derive(Clone,Serialize,Deserialize)]
pub struct Cursor{pub epoch:u64,pub row:usize,pub next_target:usize}
#[derive(Clone,Serialize,Deserialize)]
struct Identity{architecture:Architecture,pieces:Vec<Vec<u8>>,merges:Vec<(usize,usize)>,fitting_digest:String,#[serde(default,skip_serializing_if="Option::is_none")]active_fit_digest:Option<String>,source_ids:BTreeSet<String>,source_text_digests:BTreeSet<String>,trained_targets:u64,updates:u64,loss:f64,fit_complete:bool,study:Study,cursor:Cursor,#[serde(default,skip_serializing_if="Option::is_none")]source_prior:Option<PriorMetadata>,#[serde(default,skip_serializing_if="zero_pairs")]context_alignment_pairs:u64,#[serde(default,skip_serializing_if="zero_pairs")]context_response_pairs:u64}
fn zero_pairs(v:&u64)->bool{*v==0}
pub struct Model{identity:Identity,weights:Vec<f32>,first:Vec<f32>,second:Vec<f32>,prior:Option<Prior>}
const MAGIC:&[u8;8]=b"ASTTRF01";

fn mem_error()->String{"E_RESOURCE: native causal transformer physical extent".into()}
impl Architecture{
 pub fn inspect(&self,memory:u64,work:u64)->Result<Value>{let n=self.count(self.vocabulary)?;Ok(json!({"architecture":"owned-native-causal-transformer","parameterCountAtVocabularyLimit":n,"actualNativeTransformer":true,"actualAdaptiveOriginalSourcePriorGate":self.adaptive_source_prior,"actualEstimatedTrainingReservationBytes":self.resident(self.vocabulary,self.context,true),"actualWorkGrant":work,"actualMemoryGrant":memory,"externalEffectsAuthorized":false,"candidateActivated":false}))}
 fn stride(&self)->Option<usize>{let d=self.width;d.checked_mul(d)?.checked_mul(4)?.checked_add(d.checked_mul(self.feed_forward)?.checked_mul(2)?)}
 fn count(&self,v:usize)->Result<usize>{if self.width<8||self.heads==0||self.width%self.heads!=0||self.width/self.heads<2||self.layers==0||self.feed_forward<self.width||self.context<2||v<BASE||v>self.vocabulary{return Err("E_INPUT: native transformer architecture".into());}
  v.checked_mul(self.width).and_then(|n|n.checked_add(self.layers.checked_mul(self.stride()?)?)).and_then(|n|n.checked_add(if self.adaptive_source_prior{self.width.checked_add(1)?}else{0})).and_then(|n|n.checked_add(v)).ok_or_else(mem_error)}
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
 fn prior_resident(&self)->u64{self.identity.source_prior.as_ref().map_or(0,|p|p.estimated_resident_bytes.saturating_add(p.packed_bytes))}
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
   let report=json!({"schema":"asterion.control.native-transformer-cumulative-original-lexical-prior/1","actualPreviousFrozenOriginalPriorSha256":previous.packed_sha256,"actualCurrentOriginalPriorSha256":prior.metadata.packed_sha256,"actualFreshOriginalTargetCount":prior.metadata.original_targets.saturating_sub(previous.original_targets),"actualCumulativeOriginalTargetCount":prior.metadata.original_targets,"actualCumulativeOriginalSourceGroupCount":prior.metadata.original_source_groups,"actualOriginalSourceFoldMembershipPreserved":true,"actualPreviousNonBiasCoefficientsAndOptimizerPreserved":bias,"actualUnconditionalCombinedDistributionBiasTranslatedAtUnitGate":true,"actualAdaptivePriorGateIsLearned":self.identity.architecture.adaptive_source_prior,"actualPriorCandidateRemainsRecoverable":true,"remainingWork":work,"candidateActivated":false,"actualIndependentCompetenceEstablished":false});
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
  let bias=self.bias();for(i,original)in prior.original_unigram_bias().into_iter().enumerate(){self.weights[bias+i]-=original;self.first[bias+i]=0.;self.second[bias+i]=0.;}
  self.identity.source_prior=Some(prior.metadata.clone());let report=json!({"schema":"asterion.control.native-transformer-cross-fitted-source-residual/1","actualOriginalFitTargets":prior.metadata.original_targets,"actualOriginalSourceGroups":prior.metadata.original_source_groups,"actualTwoOriginalSourceDisjointFolds":true,"actualOwnSourceFoldExcludedDuringNumericalFit":true,"actualSourcePriorFrozenForIndependentInference":true,"actualPreservedNonBiasNumericalCoefficients":bias,"actualLexicalBiasReparameterized":self.identity.pieces.len(),"actualLexicalBiasOptimizerRestarted":true,"actualNativeSourcePriorSha256":prior.metadata.packed_sha256,"priorCandidateRemainsRecoverable":true,"candidateActivated":false,"actualIndependentCompetenceEstablished":false});
  self.prior=Some(prior);self.valid(memory,true)?;Ok(report)
 }

 fn offsets(&self,layer:usize)->[usize;6]{let d=self.identity.architecture.width;let f=self.identity.architecture.feed_forward;let x=self.identity.pieces.len()*d+layer*self.identity.architecture.stride().unwrap();[x,x+d*d,x+2*d*d,x+3*d*d,x+4*d*d,x+4*d*d+f*d]}
 fn bias(&self)->usize{self.weights.len()-self.identity.pieces.len()}
 fn prior_gate_offset(&self)->Option<usize>{self.identity.architecture.adaptive_source_prior.then(||self.bias()-self.identity.architecture.width-1)}
 fn prior_strength(&self,h:&[f32])->f32{if let Some(at)=self.prior_gate_offset(){let d=self.identity.architecture.width;let z=numerics::dot(&self.weights[at..at+d],h)+self.weights[at+d];if z>=0.{2./(1.+(-z).exp())}else{let e=z.exp();2.*e/(1.+e)}}else{1.}}

 pub fn pin_source(&self)->&str{&self.identity.fitting_digest}
 pub fn target_count(&self)->u64{self.identity.trained_targets}
 pub fn update_count(&self)->u64{self.identity.updates}
 pub fn parameter_count(&self)->usize{self.weights.len()}
 pub fn completed(&self)->bool{self.identity.fit_complete}
 pub fn freeze_inference(&mut self){self.first=Vec::new();self.second=Vec::new();}
 pub fn context(&self)->usize{self.identity.architecture.context}
 fn valid(&self,memory:u64,training:bool)->Result<()>{
  let a=&self.identity.architecture;let v=self.identity.pieces.len();let n=a.count(v)?;
  if self.weights.len()!=n||self.weights.iter().any(|w|!w.is_finite())||training&&(self.first.len()!=n||self.second.len()!=n||self.first.iter().any(|v|!v.is_finite())||self.second.iter().any(|v|!v.is_finite()||*v<0.))||self.identity.fit_complete&&(self.identity.trained_targets==0||self.identity.updates==0||self.identity.source_ids.is_empty()||self.identity.source_text_digests.is_empty())||self.identity.pieces.len()!=BASE+self.identity.merges.len()||self.identity.fitting_digest.len()!=64||!self.identity.loss.is_finite()||self.identity.study.architecture!=*a||!self.identity.study.context_alignment_weight.is_finite()||self.identity.study.context_alignment_weight<0.{return Err("E_INTEGRITY: native transformer checkpoint".into());}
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
  let identity=Identity{architecture:a.clone(),pieces,merges,fitting_digest:digest_rows(rows),active_fit_digest:None,source_ids,source_text_digests,trained_targets:0,updates:0,loss:0.,fit_complete:false,study,cursor:Cursor{epoch:0,row:0,next_target:0},source_prior:None,context_alignment_pairs:0,context_response_pairs:0};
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
  let d=self.identity.architecture.width;let v=self.identity.pieces.len();let mut p=matrix_rows(&self.weights[..v*d],d).zip(&self.weights[self.bias()..]).map(|(row,&b)|numerics::dot(row,h)+b).collect::<Vec<_>>();
  let strength=self.prior_strength(h);let prior=self.prior.as_ref().map(|prior|prior.probabilities(history,own_source_fold).into_iter().map(|p|p.max(1e-20).ln()).collect::<Vec<_>>());
  if let Some(logs)=&prior{for(logit,&log)in p.iter_mut().zip(logs){*logit+=strength*log;}}softmax(&mut p)?;Ok((p,prior,strength))
 }
 fn backward(&self,ids:&[usize],offset:usize,labels:&[usize],first_target_index:usize,forward:&Forward,grad:&mut[f32],c:&AtomicBool,own_source_fold:Option<usize>)->Result<(f64,usize,usize)>{
  let d=self.identity.architecture.width;let t=ids.len();let bias=self.bias();let mut dy=vec![vec![0.;d];t];let mut loss=0f64;let mut targets=0usize;let mut correct=0usize;
  for i in 0..t{cancelled(c)?;if offset+i+1<first_target_index{continue;}let target=labels[i];let h=&forward.hidden[i];let(mut p,prior_logs,prior_strength)=self.distribution_parts(h,&ids[..=i],own_source_fold)?;let confidence=p[target];loss-=f64::from(confidence.max(1e-20).ln());if p.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1)).is_some_and(|(j,_)|j==target){correct+=1;}targets+=1;p[target]-=1.;let mut dh=vec![0.;d];for(id,&g)in p.iter().enumerate(){grad[bias+id]+=g;numerics::axpy(&mut grad[id*d..(id+1)*d],h,g);numerics::axpy(&mut dh,&self.weights[id*d..(id+1)*d],g);}if let(Some(at),Some(logs))=(self.prior_gate_offset(),prior_logs){let dz=numerics::dot(&p,&logs)*prior_strength*(1.-prior_strength/2.);numerics::axpy(&mut grad[at..at+d],h,dz);grad[at+d]+=dz;numerics::axpy(&mut dh,&self.weights[at..at+d],dz);}dy[i]=rms_rev(&dh,h,forward.final_inv[i]);}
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
 fn original_causal_response_correspondence(&self,contexts:[&[usize];2],targets:[&[usize];2],role:&[usize],folds:[Option<usize>;2],grad:&mut[f32],scale:f32,c:&AtomicBool)->Result<f64>{
  let mut losses=[[0f64;2];2];let mut counts=[[0usize;2];2];let mut derivatives=Vec::with_capacity(4);
  let cell=|i:usize,j:usize|->Result<(f64,usize,Vec<f32>)>{cancelled(c)?;
   let mut sequence=Vec::with_capacity(contexts[i].len()+role.len()+targets[j].len());sequence.extend_from_slice(contexts[i]);sequence.extend_from_slice(role);let first=sequence.len();sequence.extend_from_slice(targets[j]);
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
  for direction in 0..2{for i in 0..2{let mut p=(0..2).map(|j|-(if direction==0{losses[i][j]}else{losses[j][i]})as f32).collect::<Vec<_>>();softmax(&mut p)?;objective-=f64::from(p[i].max(1e-20).ln())/4.;p[i]-=1.;
   for(j,&g)in p.iter().enumerate(){if direction==0{coefficients[i][j]-=g/4.;}else{coefficients[j][i]-=g/4.;}}
  }}
  for i in 0..2{for j in 0..2{numerics::axpy(grad,&derivatives[i*2+j],scale*coefficients[i][j]/counts[i][j]as f32);}}
  Ok(objective)
 }
 fn update(&mut self,gradient:&[f32],targets:usize)->Result<()>{
  if targets==0{return Ok(());}let inv=1./targets as f64;let norm=gradient.iter().map(|&g|(f64::from(g)*inv).powi(2)).sum::<f64>().sqrt();if !norm.is_finite(){return Err("E_NUMERIC: native transformer derivative norm".into());}
  let clip=(1./norm.max(1.)*inv)as f32;let update=self.identity.updates.saturating_add(1);let correction1=1.-0.9f64.powf(update as f64);let correction2=1.-0.999f64.powf(update as f64);
  let warm=(update as f64/64.).min(1.);let rate=f64::from(self.identity.study.learning_rate)*warm;
  for i in 0..self.weights.len(){let g=gradient[i]*clip;self.first[i]=0.9*self.first[i]+0.1*g;self.second[i]=0.999*self.second[i]+0.001*g*g;let step=rate*((f64::from(self.first[i])/correction1)/((f64::from(self.second[i])/correction2).sqrt()+1e-8)+if i<self.bias(){0.01*f64::from(self.weights[i])}else{0.});let w=f64::from(self.weights[i])-step;if !w.is_finite(){return Err("E_NUMERIC: native transformer Adam successor".into());}self.weights[i]=w as f32;}
  self.identity.updates=update;self.identity.trained_targets=self.identity.trained_targets.saturating_add(targets as u64);Ok(())
 }
 /// Match the streaming network's actual causal receptive field during
 /// fitting. A finite stack's earlier keys and values depend on more than
 /// one attention window. Carry the exact original prefix required by
 /// every supervised target; never supervise the carried text again.
 fn training_span(&self,pos:usize,total:usize)->(usize,usize){
  let a=&self.identity.architecture;let stride=(a.context/2).max(1);
  if self.identity.study.exact_retained_context_training{(pos.saturating_sub(self.receptive_tokens()),total.min(pos.saturating_add(stride)))}else{let start=pos.saturating_sub(stride);(start,total.min(start.saturating_add(a.context).saturating_add(1)))}
 }
 fn training_trace_extent(&self)->usize{let a=&self.identity.architecture;if self.identity.study.exact_retained_context_training{self.receptive_tokens().saturating_add((a.context/2).max(1))}else{a.context}}
 fn training_span_work(&self,n:usize,targets:usize)->u64{let a=&self.identity.architecture;let v=self.identity.pieces.len();a.work(v,n,targets,true).saturating_add((self.weights.len()as u64).saturating_mul(32)).saturating_add(if self.prior.is_some(){(v as u64).saturating_mul(targets as u64).saturating_mul(32)}else{0})}
 /// Continue only original causal targets. Rolling source windows preserve
 /// prior text as context and never supervise it a second time. The exact
 /// optimizer and source cursor settle at each actual batch boundary.
 pub fn fit_quantum(&mut self,rows:&[Example],memory:u64,mut work:u64,c:&AtomicBool)->Result<Value>{
  self.valid(memory,true)?;if self.completed()||digest_rows(rows)!=self.identity.active_fit_digest.as_deref().unwrap_or(&self.identity.fitting_digest){return Err("E_REVISION: exact original transformer study source required".into());}
  let a=self.identity.architecture.clone();let v=self.identity.pieces.len();if a.resident(v,self.training_trace_extent(),true).saturating_add(source_resident_bytes(rows)).saturating_add(self.prior_resident())>memory{return Err(mem_error());}
  let max=rows.iter().map(|r|r.prefix.len().max(r.text.len())).max().unwrap_or(0);let merges=self.identity.merges.clone();let encoder=indexed_tokenizer::Encoder::new(&merges,max,true);let mut grad=vec![0.;self.weights.len()];let mut batch=0usize;let mut count=0usize;let mut correct=0usize;let mut loss=0f64;let mut alignment_loss=0f64;let mut alignment_pairs=0u64;let mut response_loss=0f64;let mut response_pairs=0u64;let mut batch_aligned=false;
  let alignment_weight=self.identity.study.context_alignment_weight;let mut contexts=BTreeMap::<&str,Vec<usize>>::new();
  if alignment_weight>0.{for (position,row) in rows.iter().enumerate(){if row.has_original_context(){contexts.entry(&row.language).or_default().push(position);}}}
  let trace_memory=a.resident(v,a.context,true).saturating_sub(self.weights.len()as u64*16);
  let alignment_memory=self.minimum_fit_memory(rows).saturating_add(trace_memory.saturating_mul(3));let response_memory=alignment_memory.saturating_add(self.weights.len()as u64*16);
  while self.identity.cursor.epoch<self.identity.study.epochs{cancelled(c)?;if self.identity.cursor.row>=rows.len(){self.identity.cursor.row=0;self.identity.cursor.next_target=0;self.identity.cursor.epoch+=1;continue;}
   let row=&rows[self.identity.cursor.row];let encode_work=encoder.work_extent(row.prefix.len()).saturating_add(encoder.work_extent(row.text.len()));if encode_work>work{break;}work-=encode_work;
   let prefix=encoder.encode(&row.prefix);let anchor=prefix.len()+1;let mut ids=std::iter::once(BOS).chain(prefix).chain(encoder.encode(&row.text)).collect::<Vec<_>>();if row.original_terminal_target(){ids.push(EOS);}
   let pos=self.identity.cursor.next_target.max(anchor);if pos>=ids.len(){self.identity.cursor.row+=1;self.identity.cursor.next_target=0;continue;}
   let(start,mut end)=self.training_span(pos,ids.len());let mut charge=self.training_span_work(end-start-1,end-pos);
   // A reduced renewable grant can advance a smaller target block, but
   // cannot silently drop the original context required by that block.
   if self.identity.study.exact_retained_context_training&&charge>work{let mut low=pos.saturating_add(1);let mut high=end;while low<high{let mid=low+(high-low+1)/2;if self.training_span_work(mid-start-1,mid-pos)<=work{low=mid;}else{high=mid-1;}}end=low;charge=self.training_span_work(end-start-1,end-pos);}if charge>work{break;}work-=charge;
   let forward=self.forward(&ids[start..end-1],start,c)?;let (l,trained,right)=self.backward(&ids[start..end-1],start,&ids[start+1..end],pos,&forward,&mut grad,c,self.prior.as_ref().and_then(|p|p.original_source_fold(&row.source)))?;loss+=l;count+=trained;correct+=right;batch+=trained;
   if alignment_weight>0.&&!batch_aligned&&pos==anchor&&row.has_original_context()&&memory>=alignment_memory&&trained>0{
    if let Some(pool)=contexts.get(row.language.as_str()){
     let current=pool.partition_point(|&i|i<=self.identity.cursor.row);let partner=(0..pool.len()).map(|n|pool[(current+n)%pool.len()]).find(|&j|rows[j].source!=row.source&&rows[j].text!=row.text&&rows[j].ablated_prefix()==row.ablated_prefix());
     if let Some(j)=partner{let other=&rows[j];
      let texts=[correspondence_context(row),correspondence_context(other),row.text.as_str(),other.text.as_str()];let encode_charge=texts.iter().map(|t|encoder.work_extent(t.len())).fold(0u64,u64::saturating_add);
      if encode_charge<=work{work-=encode_charge;let ids=texts.iter().enumerate().map(|(i,t)|{let mut ids=encoder.encode(t);if ids.len()>a.context{if i<2{ids.drain(..ids.len()-a.context);}else{ids.truncate(a.context);}}ids}).collect::<Vec<_>>();
       if ids.iter().all(|v|!v.is_empty()){
        let charge=ids.iter().map(|v|a.work(self.identity.pieces.len(),v.len(),0,true)).fold(0u64,u64::saturating_add);
        if charge<=work{work-=charge;alignment_loss+=self.original_context_alignment([&ids[0],&ids[1],&ids[2],&ids[3]],&mut grad,alignment_weight*trained as f32,c)?;alignment_pairs+=1;batch_aligned=true;
         if memory>=response_memory{
          let role_cost=encoder.work_extent(row.ablated_prefix().len());if role_cost<=work{work-=role_cost;let role=encoder.encode(row.ablated_prefix());
           let remaining=a.context.saturating_sub(role.len());let n=ids[0].len().min(ids[1].len()).min(remaining/2);let response_limit=remaining.saturating_sub(n);let t0=ids[2].len().min(response_limit);let t1=ids[3].len().min(response_limit);
           if n>0&&t0>0&&t1>0{let cells=[t0,t1,t0,t1];let charge=cells.iter().map(|&t|a.work(v,n+role.len()+t-1,t,true).saturating_add(if self.prior.is_some(){(v as u64).saturating_mul(t as u64).saturating_mul(32)}else{0})).fold(0u64,u64::saturating_add);
            if charge<=work{work-=charge;let folds=[self.prior.as_ref().and_then(|p|p.original_source_fold(&row.source)),self.prior.as_ref().and_then(|p|p.original_source_fold(&other.source))];response_loss+=self.original_causal_response_correspondence([&ids[0][ids[0].len()-n..],&ids[1][ids[1].len()-n..]],[&ids[2][..t0],&ids[3][..t1]],&role,folds,&mut grad,alignment_weight*trained as f32,c)?;response_pairs+=1;}
           }
          }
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
  Ok(json!({"schema":"asterion.control.native-transformer-original-fit/1","actualNativeTrainedTargets":self.identity.trained_targets,"actualNativeUpdates":self.identity.updates,"actualTargetsThisGrant":count,"actualFitNextTokenAccuracyThisGrant":if count==0{0.}else{correct as f64/count as f64},"actualFitMeanCrossEntropyThisGrant":self.identity.loss,"actualFitComplete":self.completed(),"actualOriginalContextAlignmentPairsThisGrant":alignment_pairs,"actualTotalOriginalContextAlignmentPairs":self.identity.context_alignment_pairs,"actualMeanContextAlignmentLossThisGrant":(alignment_pairs>0).then(||alignment_loss/alignment_pairs as f64),"actualOriginalCausalResponseCorrespondencePairsThisGrant":response_pairs,"actualTotalOriginalCausalResponseCorrespondencePairs":self.identity.context_response_pairs,"actualMeanCausalResponseCorrespondenceLossThisGrant":(response_pairs>0).then(||response_loss/response_pairs as f64),"actualContextAlignmentWeight":alignment_weight,"actualContextAlignmentPhysicalGrantAvailable":memory>=alignment_memory,"actualContextAlignmentEstimatedMemoryBytes":alignment_memory,"actualCausalResponseCorrespondenceEstimatedMemoryBytes":response_memory,"actualContextAlignmentDoesNotEstablishConversationCompetence":true,"actualOriginalSourceCursor":self.identity.cursor,"actualParameters":self.weights.len(),"actualAdaptiveOriginalSourcePriorGate":self.identity.architecture.adaptive_source_prior,"actualExactRetainedContextTraining":self.identity.study.exact_retained_context_training,"actualTrainingTraceExtent":self.training_trace_extent(),"remainingWork":work,"candidateActivated":false,"independentConversationCompetenceEstablished":false}))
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
 fn predict_work(&self)->u64{(self.identity.pieces.len()as u64).saturating_mul(self.identity.architecture.width as u64+8).saturating_mul(4).saturating_add(if self.prior.is_some(){(self.identity.pieces.len()as u64).saturating_mul(32)}else{0})}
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
#[derive(Clone,Serialize,Deserialize)]struct Beam{tokens:Vec<usize>,state:State,log_probability:f64,cycle_penalty:f64,utf8_tail:Vec<u8>}
#[derive(Clone,Serialize,Deserialize)]struct Sentence{tokens:Vec<usize>,log_probability:f64,cycle_penalty:f64,ended:bool}
#[derive(Serialize,Deserialize)]struct Decode{identity:String,step:usize,prefill:usize,beams:Vec<Beam>,completed:Vec<Sentence>,rows_scored:u64}
fn tail(prior:&[u8],piece:&[u8])->Option<Vec<u8>>{let mut b=prior.to_vec();b.extend_from_slice(piece);match std::str::from_utf8(&b){Ok(_)=>Some(vec![]),Err(e)if e.error_len().is_none()=>Some(b[e.valid_up_to()..].to_vec()),_=>None}}
fn rank(s:&Sentence)->f64{(s.log_probability-s.cycle_penalty)/(s.tokens.len()+usize::from(s.ended)).max(1)as f64}
fn cycle_penalties(tokens:&[usize])->BTreeMap<usize,f64>{let mut out=BTreeMap::<usize,f64>::new();for n in 2..=5{if tokens.len()<=n{continue;}let suffix=&tokens[tokens.len()-n..];let mut counts=BTreeMap::<usize,u64>::new();for i in 0..tokens.len()-n{if &tokens[i..i+n]==suffix{*counts.entry(tokens[i+n]).or_default()+=1;}}for(id,count)in counts{*out.entry(id).or_default()+=(1.+count as f64).ln()*0.16*n as f64;}}out}
impl Model{
 fn text(&self,ids:&[usize])->Vec<u8>{ids.iter().flat_map(|&id|self.identity.pieces[id].iter().copied()).collect()}
 fn retain(&self,rows:&mut Vec<Sentence>,n:usize){rows.retain(|r|std::str::from_utf8(&self.text(&r.tokens)).is_ok_and(|s|!s.trim().is_empty()));rows.sort_by(|a,b|rank(b).total_cmp(&rank(a)).then(b.ended.cmp(&a.ended)).then(a.tokens.cmp(&b.tokens)));rows.dedup_by(|a,b|a.tokens==b.tokens);if n>1&&rows.len()>n{if let Some((i,_))=rows.iter().enumerate().skip(n).max_by_key(|(_,r)|r.tokens.len()).filter(|(_,r)|r.tokens.len()>rows[..n].iter().map(|r|r.tokens.len()).max().unwrap_or(0)){let witness=rows.remove(i);rows.truncate(n-1);rows.push(witness);}}rows.truncate(n);}
 /// Renewable exact native language proposal; a partial result retains the
 /// original full prefix and every active key/value state. It has no effect
 /// authority or automatically asserted meaning.
 pub fn propose(&self,pin:&str,prompt:&str,cursor:Option<&Value>,memory:u64,mut work:u64,max_tokens:u64,c:&AtomicBool)->Result<Value>{
  self.valid(memory,false)?;if self.inference_resident(2,prompt.len())>memory{return Err(mem_error());}if !self.completed()||max_tokens==0{return Err("E_SCOPE: exact frozen transformer candidate required".into());}let width=2usize;let limit=usize::try_from(max_tokens).map_err(|_|mem_error())?;let prefix=self.original_ids(prompt,memory,&mut work)?;let initial_origin=prefix.len().saturating_add(1).saturating_sub(self.receptive_tokens());let identity=hash(&serde_json::to_vec(&json!([pin,prompt,limit,"native-transformer-ordinary/3"])).map_err(|e|e.to_string())?);let mut decode=if let Some(cursor)=cursor{
   let raw=cursor["candidateDecodingCursor"].clone();let digest=hash(&serde_json::to_vec(&raw).map_err(|e|e.to_string())?);if cursor["candidateDecodingCursorSha256"]!=digest{return Err("E_INTEGRITY: transformer exact continuation digest".into());}let x:Decode=serde_json::from_value(raw).map_err(|e|e.to_string())?;
   if x.identity!=identity||x.step>limit||x.prefill<initial_origin||x.prefill>prefix.len()+1||x.beams.len()>width||x.completed.len()>width||x.beams.iter().any(|b|b.tokens.len()!=x.step||!self.state_valid(&b.state)||b.state.origin!=initial_origin||b.state.position!=x.prefill+b.tokens.len()||!b.log_probability.is_finite()||b.log_probability>0.||!b.cycle_penalty.is_finite()||b.cycle_penalty<0.||b.tokens.iter().any(|&i|i>=self.identity.pieces.len()||i==BOS||i==EOS))||x.completed.iter().any(|b|b.tokens.iter().any(|&i|i>=self.identity.pieces.len())){return Err("E_INTEGRITY: transformer original continuation state".into());}x
  }else{Decode{identity,step:0,prefill:initial_origin,beams:vec![Beam{state:self.state_at(initial_origin),tokens:vec![],log_probability:0.,cycle_penalty:0.,utf8_tail:vec![]}],completed:vec![],rows_scored:0}};
  let mut prefilled=0usize;let mut decoded=0usize;while decode.prefill<prefix.len()+1&&work>=self.consume_work(){cancelled(c)?;work-=self.consume_work();let id=if decode.prefill==0{BOS}else{prefix[decode.prefill-1]};self.consume(&mut decode.beams[0].state,id,c)?;decode.prefill+=1;prefilled+=1;}
  while decode.prefill==prefix.len()+1&&decode.step<limit&&!decode.beams.is_empty(){cancelled(c)?;let charge=(decode.beams.len()as u64).saturating_mul(self.predict_work()).saturating_add(width as u64*self.consume_work());if charge>work{break;}work-=charge;let mut candidates=Vec::<(usize,usize,f64,f64,Vec<u8>)>::new();
   for (at,b)in decode.beams.iter().enumerate(){let probs=self.distribution_with_prior(&b.state.hidden,&b.state.history,None)?;decode.rows_scored=decode.rows_scored.saturating_add(probs.len()as u64);let penalties=cycle_penalties(&b.tokens);let mut best=Vec::<(usize,f64,f64,Vec<u8>)>::new();for(id,p)in probs.into_iter().enumerate(){if id==BOS||p<=0.{continue;}let penalty=if id==EOS{0.}else{penalties.get(&id).copied().unwrap_or(0.)};let log=b.log_probability+f64::from(p).ln();let t=if id==EOS{if !b.utf8_tail.is_empty()||b.tokens.is_empty(){continue;}Vec::new()}else{let Some(t)=tail(&b.utf8_tail,&self.identity.pieces[id])else{continue;};t};let row=(id,log,b.cycle_penalty+penalty,t);if best.len()<width||best.last().is_some_and(|x|row.1-row.2>x.1-x.2){best.push(row);best.sort_by(|a,b|(b.1-b.2).total_cmp(&(a.1-a.2)).then(a.0.cmp(&b.0)));best.truncate(width);}}
    candidates.extend(best.into_iter().map(|(id,log,penalty,tail)|(at,id,log,penalty,tail)));}
   self.retain(&mut decode.completed,width);candidates.sort_by(|a,b|(b.2-b.3).total_cmp(&(a.2-a.3)).then(a.1.cmp(&b.1)));candidates.truncate(width);let mut next=Vec::new();for(at,id,log,penalty,utf8)in candidates{let mut b=decode.beams[at].clone();if id==EOS{decode.completed.push(Sentence{tokens:b.tokens,log_probability:log,cycle_penalty:penalty,ended:true});continue;}b.tokens.push(id);b.log_probability=log;b.cycle_penalty=penalty;b.utf8_tail=utf8;self.consume(&mut b.state,id,c)?;next.push(b);}self.retain(&mut decode.completed,width);decode.beams=next;decode.step+=1;decoded+=1;
  }
  let complete=decode.prefill==prefix.len()+1&&(decode.step==limit||decode.beams.is_empty());let mut results=decode.completed.clone();if complete{results.extend(decode.beams.iter().filter(|b|b.utf8_tail.is_empty()).map(|b|Sentence{tokens:b.tokens.clone(),log_probability:b.log_probability,cycle_penalty:b.cycle_penalty,ended:false}));self.retain(&mut results,width);}
  let mut result=json!({"schema":"asterion.control.frozen-native-sequence-hypotheses/1","candidateDecodingComplete":complete,"actualWorkGrantExhausted":!complete,"actualNativeStepsThisGrant":decoded,"actualPromptPositionsPrefilledThisGrant":prefilled,"actualWholeOriginalPromptPrefillComplete":initial_origin==0&&decode.prefill==prefix.len()+1,"actualExactCausalFieldPrefillComplete":decode.prefill==prefix.len()+1,"actualOriginalPositionsOutsideExactCausalField":initial_origin,"actualEffectiveCausalReceptiveFieldTokens":self.receptive_tokens(),"actualExactVocabularyRowsScored":decode.rows_scored,"frozenCheckpointSha256":pin,"actualNativeArchitecture":"owned-causal-transformer","actualAdaptiveOriginalSourcePriorGate":self.identity.architecture.adaptive_source_prior,"actualEndOfSequenceCompetedWithContinuation":true,"actualResponseHorizonReached":decode.step==limit,"actualAllActiveSequencesEnded":decode.beams.is_empty(),"actualCandidateAlternatives":results.iter().map(|s|json!({"candidateText":String::from_utf8_lossy(&self.text(&s.tokens)),"logProbability":s.log_probability,"actualGeneratedTokens":s.tokens.len(),"endOfSequence":s.ended,"meaningOrFactualTruthEstablished":false})).collect::<Vec<_>>(),"candidateActivated":false,"generalLanguageQualified":false,"externalEffectsAuthorized":false,"remainingWork":work});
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
pub fn write(model:&Model,mut out:impl Write,c:&AtomicBool)->Result<String>{let mut sha=Sha256::new();let mut push=|bytes:&[u8]|->Result<()>{out.write_all(bytes).map_err(|e|e.to_string())?;sha.update(bytes);Ok(())};push(MAGIC)?;let header=serde_json::to_vec(&model.identity).map_err(|e|e.to_string())?;push(&(header.len()as u64).to_le_bytes())?;push(&(model.weights.len()as u64).to_le_bytes())?;push(&header)?;for row in [&model.weights,&model.first,&model.second]{for chunk in row.chunks(1024){cancelled(c)?;let mut b=Vec::with_capacity(chunk.len()*4);for &x in chunk{b.extend_from_slice(&x.to_le_bytes());}push(&b)?;}}if let Some(prior)=&model.prior{push(prior.packed())?;}drop(push);let pin=sha.finalize();out.write_all(&pin).map_err(|e|e.to_string())?;Ok(format!("{:x}",pin))}
pub fn read(mut input:impl Read,memory:u64,c:&AtomicBool)->Result<(Model,String)>{let mut sha=Sha256::new();let mut get=|buf:&mut[u8]|->Result<()>{input.read_exact(buf).map_err(|e|e.to_string())?;sha.update(buf);Ok(())};let mut magic=[0u8;8];get(&mut magic)?;if &magic!=MAGIC{return Err("E_INTEGRITY: native transformer format".into());}let mut b=[0u8;8];get(&mut b)?;let size=u64::from_le_bytes(b);get(&mut b)?;let n=u64::from_le_bytes(b);if size.saturating_mul(4).saturating_add(n.saturating_mul(12))>memory||size>usize::MAX as u64||n>usize::MAX as u64{return Err(mem_error());}let mut header=vec![0;size as usize];get(&mut header)?;let identity:Identity=serde_json::from_slice(&header).map_err(|e|e.to_string())?;if identity.architecture.count(identity.pieces.len())?as u64!=n{return Err("E_INTEGRITY: native transformer parameter identity".into());}let mut parts=Vec::new();for _ in 0..3{let mut row=Vec::with_capacity(n as usize);let mut buf=[0u8;4096];while row.len()<n as usize{cancelled(c)?;let size=(n as usize-row.len()).min(1024)*4;get(&mut buf[..size])?;for b in buf[..size].chunks_exact(4){row.push(f32::from_le_bytes(b.try_into().unwrap()));}}parts.push(row);}let prior=if let Some(meta)=&identity.source_prior{if meta.packed_bytes.saturating_add(meta.estimated_resident_bytes).saturating_add(n.saturating_mul(12))>memory{return Err(mem_error());}let mut packed=vec![0u8;usize::try_from(meta.packed_bytes).map_err(|_|mem_error())?];get(&mut packed)?;Some(Prior::read(meta,packed,&identity.pieces,&identity.merges,memory.saturating_sub(n.saturating_mul(12)))?)}else{None};drop(get);let expected=sha.finalize();let mut actual=[0;32];input.read_exact(&mut actual).map_err(|e|e.to_string())?;if expected[..]!=actual[..]||input.read(&mut[0u8;1]).map_err(|e|e.to_string())?!=0{return Err("E_INTEGRITY: transformer exact checkpoint digest or trailing bytes".into());}let model=Model{identity,weights:parts.remove(0),first:parts.remove(0),second:parts.remove(0),prior};model.valid(memory,true)?;Ok((model,format!("{:x}",expected)))}

#[cfg(test)]
mod tests{
 use super::*;
 fn fixture()->Model{let rows=vec![serde_json::from_value::<Example>(json!({"source":"derivative-fixture","text":"arb","prefix":"", "language":"en","context_kind":"native-numerical-fixture"})).unwrap()];
  Model::initialize(&rows,Study{architecture:Architecture{width:8,layers:2,heads:2,feed_forward:16,context:8,vocabulary:BASE,adaptive_source_prior:false},seed:71,epochs:1,learning_rate:0.001,batch_target_tokens:8,context_alignment_weight:0.,exact_retained_context_training:false},64<<20,100_000_000,&AtomicBool::new(false)).unwrap()}
 #[test]fn transformer_actual_causal_gradient_and_stream_parity(){
  let mut m=fixture();let c=AtomicBool::new(false);let ids=[BOS,97,114,98];let labels=[97,114,98,EOS];
  let f=m.forward(&ids,0,&c).unwrap();let mut state=m.state();for(i,&id)in ids.iter().enumerate(){m.consume(&mut state,id,&c).unwrap();for(a,b)in state.hidden.iter().zip(&f.hidden[i]){assert!((a-b).abs()<2e-5,"stream parity {} {}",a,b);}}
  let mut grad=vec![0.;m.parameter_count()];let(loss,count,_)=m.backward(&ids,0,&labels,1,&f,&mut grad,&c,None).unwrap();assert_eq!(count,4);assert!(loss.is_finite());
  let [q,k,v,o,f1,f2]=m.offsets(0);let indices=[97*8+3,q+7,k+9,v+19,o+15,f1+13,f2+27,m.bias()+98];
  let objective=|m:&Model|->f64{let f=m.forward(&ids,0,&c).unwrap();f.hidden.iter().zip(labels).map(|(h,id)|-f64::from(m.distribution(h).unwrap()[id].ln())).sum()};
  for i in indices{let old=m.weights[i];m.weights[i]=old+0.001;let plus=objective(&m);m.weights[i]=old-0.001;let minus=objective(&m);m.weights[i]=old;let numeric=(plus-minus)/0.002;assert!((numeric-f64::from(grad[i])).abs()<0.015+0.02*numeric.abs(),"coefficient {i}: exact {} numeric {}",grad[i],numeric);}
  let mut bytes=Vec::new();let pin=write(&m,&mut bytes,&c).unwrap();let(reopened,actual)=read(bytes.as_slice(),64<<20,&c).unwrap();assert_eq!(pin,actual);assert_eq!(m.weights,reopened.weights);assert_eq!(m.identity.merges,reopened.identity.merges);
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
  let old=&self.identity.architecture;let mut expected=old.clone();expected.layers=architecture.layers;expected.adaptive_source_prior=architecture.adaptive_source_prior;
  architecture.layers>=old.layers&&(!old.adaptive_source_prior||architecture.adaptive_source_prior)&&(!architecture.adaptive_source_prior||self.prior.is_some()||old.adaptive_source_prior)&&expected==*architecture
 }
 /// Preserve every existing computation while adding independently
 /// trainable residual layers. A new block initially contributes exactly
 /// zero through both residual output matrices. Earlier coefficients and
 /// optimizer coordinates remain intact, rather than resetting acquisition.
 fn expand_compatible_architecture(&mut self,architecture:&Architecture,seed:u64)->Result<()>{
  if !self.compatible_architecture_growth(architecture){return Err("E_REVISION: compatible native transformer growth required".into());}
  let old=self.identity.architecture.clone();let d=old.width;let f=old.feed_forward;let stride=old.stride().ok_or_else(mem_error)?;let mut additions=Vec::new();let mut rng=seed^self.identity.updates;
  let mut uniform=||{rng=rng.wrapping_add(0x9e3779b97f4a7c15);let mut z=rng;z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);z^=z>>31;(z>>40)as f32/(1u32<<24)as f32*2.-1.};
  for _ in old.layers..architecture.layers{for i in 0..stride{let residual_output=(3*d*d..4*d*d).contains(&i)||i>=4*d*d+d*f;let denom=if i<4*d*d{d}else{d+f};additions.push(if residual_output{0.}else{uniform()*(6./denom as f32).sqrt()});}}
  let insertion=self.prior_gate_offset().unwrap_or_else(||self.bias());let added=additions.len();let old_bias=self.bias();
  if added>0{self.weights.splice(insertion..insertion,additions);self.first.splice(insertion..insertion,std::iter::repeat_n(0.,added));self.second.splice(insertion..insertion,std::iter::repeat_n(0.,added));}
  if !old.adaptive_source_prior&&architecture.adaptive_source_prior{let at=old_bias+added;for values in [&mut self.weights,&mut self.first,&mut self.second]{values.splice(at..at,std::iter::repeat_n(0.,d+1));}}
  if self.weights.len()!=architecture.count(self.identity.pieces.len())?{return Err("E_INTEGRITY: exact native transformer growth coordinates".into());}
  self.identity.architecture=architecture.clone();self.identity.study.architecture=architecture.clone();Ok(())
 }
 fn enable_adaptive_original_prior_gate(&mut self,architecture:&Architecture)->Result<()>{
  if self.identity.architecture.adaptive_source_prior||architecture.layers!=self.identity.architecture.layers||!architecture.adaptive_source_prior{return Err("E_REVISION: exact lexical gate-only transfer required".into());}self.expand_compatible_architecture(architecture,self.identity.study.seed)
 }
 pub fn begin_fresh_original_acquisition(&mut self,rows:&[Example],study:Study,memory:u64,c:&AtomicBool)->Result<()>{
  let growth=self.identity.architecture!=study.architecture&&self.compatible_architecture_growth(&study.architecture);
  if !self.completed()||self.identity.architecture!=study.architecture&&!growth||rows.is_empty()||study.epochs==0||!study.learning_rate.is_finite()||study.learning_rate<=0.||study.learning_rate>0.1||study.batch_target_tokens==0||!study.context_alignment_weight.is_finite()||study.context_alignment_weight<0.{return Err("E_REVISION: complete compatible transformer and fresh original study required".into());}
  if rows.iter().any(|r|self.identity.source_ids.contains(&hash(r.source.as_bytes()))||self.identity.source_text_digests.contains(&r.content_digest())||self.identity.source_text_digests.contains(&hash(r.text.as_bytes()))||r.has_original_context()&&self.identity.source_text_digests.contains(&hash(r.prefix.as_bytes()))){return Err("E_SCOPE: fresh transformer source overlaps exact prior learning inventory".into());}
  if growth{let requested=study.architecture.resident(self.identity.pieces.len(),study.architecture.context,true).saturating_add(source_resident_bytes(rows)).saturating_add(self.prior_resident()).saturating_add(self.weights.len()as u64*12);if requested>memory{return Err(mem_error());}self.expand_compatible_architecture(&study.architecture,study.seed)?;}
  let digest=digest_rows(rows);for r in rows{cancelled(c)?;self.identity.source_ids.insert(hash(r.source.as_bytes()));self.identity.source_text_digests.insert(hash(r.text.as_bytes()));self.identity.source_text_digests.insert(r.content_digest());if r.has_original_context(){self.identity.source_text_digests.insert(hash(r.prefix.as_bytes()));}}
  self.identity.fitting_digest=hash(format!("{}:{}",self.identity.fitting_digest,digest).as_bytes());self.identity.active_fit_digest=Some(digest);self.identity.study=study;self.identity.cursor=Cursor{epoch:0,row:0,next_target:0};self.identity.fit_complete=false;Ok(())
 }
 fn exact_reference_ledger(&self,rows:&[Example],cohorts:Option<&Value>)->bool{
  if digest_rows(rows)==self.identity.fitting_digest{return true;}let Some(cohorts)=cohorts.and_then(Value::as_array).filter(|r|!r.is_empty())else{return false;};let mut at=0usize;let mut combined=None::<String>;
  for cohort in cohorts{let Some(n)=cohort.as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v>0)else{return false;};let Some(end)=at.checked_add(n).filter(|v|*v<=rows.len())else{return false;};let pin=digest_rows(&rows[at..end]);combined=Some(match combined.take(){None=>pin,Some(prior)=>hash(format!("{prior}:{pin}").as_bytes())});at=end;}
  at==rows.len()&&combined.as_deref()==Some(self.identity.fitting_digest.as_str())
 }
 pub fn minimum_fit_memory(&self,rows:&[Example])->u64{self.identity.architecture.resident(self.identity.pieces.len(),self.training_trace_extent(),true).saturating_add(source_resident_bytes(rows)).saturating_add(self.prior_resident()).saturating_add((self.weights.len()as u64).saturating_mul(16))}
 pub fn minimum_fit_work(&self,rows:&[Example])->Result<u64>{if self.completed(){return Ok(0);}let a=&self.identity.architecture;let index=if self.identity.cursor.row>=rows.len(){0}else{self.identity.cursor.row};let row=rows.get(index).ok_or("E_INPUT: original transformer fitting source")?;let encoder=indexed_tokenizer::Encoder::new(&self.identity.merges,row.prefix.len().max(row.text.len()),true);let cost=encoder.work_extent(row.prefix.len()).saturating_add(encoder.work_extent(row.text.len()));let prefix=encoder.encode(&row.prefix).len();let target=encoder.encode(&row.text).len()+usize::from(row.original_terminal_target());let anchor=prefix+1;let pos=self.identity.cursor.next_target.max(anchor);let(start,full_end)=self.training_span(pos,anchor.saturating_add(target));let end=if self.identity.study.exact_retained_context_training{full_end.min(pos.saturating_add(1))}else{full_end};Ok(cost.saturating_add(self.training_span_work(end.saturating_sub(start+1),end.saturating_sub(pos))).max(1))}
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
