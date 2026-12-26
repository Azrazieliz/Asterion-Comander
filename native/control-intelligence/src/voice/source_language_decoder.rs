//! Native fit-transcript character sequence prior, explicitly distinct from
//! the acoustic encoder and raw CTC evidence. No external model, forbidden
//! words, fixed dictionary-only decoding, or held-reference conditioning.
use super::{prefix_beam::PrefixBeam,temporal::{self,Model},scorer::sha256};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,HashMap};
const ORDER:usize=4;
#[derive(Clone,Debug,Default)]
struct Counts{next:BTreeMap<usize,u64>,total:u64}
#[derive(Clone,Debug)]
pub struct SourceLanguageModel{vocab:Vec<String>,counts:BTreeMap<Vec<usize>,Counts>,source_groups:BTreeSet<String>,token_count:u64}
impl SourceLanguageModel{
 pub fn acquire(vocab:&[String],sources:&[(String,String)])->Result<Self,String>{
  if vocab.len()<2||vocab.len()>96||!vocab[0].is_empty()||sources.is_empty(){return Err("E_CTC_PRIOR: exact grapheme vocabulary and source fit required".into())}
  let lookup=vocab.iter().enumerate().skip(1).map(|(i,s)|(s.as_str(),i)).collect::<BTreeMap<_,_>>();
  let mut m=Self{vocab:vocab.to_vec(),counts:BTreeMap::new(),source_groups:BTreeSet::new(),token_count:0};
  for (hash,text) in sources{
   if hash.len()!=64||sha256(text.as_bytes())!=*hash||!m.source_groups.insert(hash.clone()){return Err("E_CTC_PRIOR: exact distinct original fit transcript".into())}
   let mut tokens=vec![];for ch in text.chars(){let s=ch.to_string();tokens.push(*lookup.get(s.as_str()).ok_or("E_CTC_PRIOR: source transcript outside actual fitted grapheme inventory")?);}
   // Token 0 is a context/utterance marker only, never emitted as text.
   let mut prior=vec![0usize;ORDER-1];
   for k in tokens.into_iter().chain(std::iter::once(0)){
    m.token_count+=1;for n in 0..ORDER{let ctx=prior[prior.len()-n..].to_vec();let row=m.counts.entry(ctx).or_default();*row.next.entry(k).or_default()+=1;row.total+=1;}
    prior.push(k);if prior.len()>ORDER-1{prior.remove(0);}
   }
  }Ok(m)
 }
 fn log_prob(&self,ctx:&[usize],next:usize)->f64{
  // Interpolated Witten-Bell style backoff. Unseen continuations retain
  // nonzero probability: the prior does not prohibit any lexical content.
  let mut p=1./self.vocab.len()as f64;
  let length=ctx.len().min(ORDER-1);
  for n in 0..=length{let key=&ctx[ctx.len()-n..];if let Some(row)=self.counts.get(key){let total=row.total as f64;let unique=row.next.len()as f64;let count=row.next.get(&next).copied().unwrap_or(0)as f64;
   p=(count+unique*p)/(total+unique);}}
  p.max(1e-14).ln()
 }
 pub fn evidence(&self)->Value{
  let counts=self.counts.iter().map(|(ctx,row)|json!({"context":ctx,"counts":row.next})).collect::<Vec<_>>();
  let digest=sha256(&serde_json::to_vec(&counts).unwrap_or_default());
  json!({"schema":"asterion.control.native-source-transcript-language-prior/1","originalFitTranscriptCount":self.source_groups.len(),"actualTokenCount":self.token_count,"originalFitTranscriptHashes":self.source_groups,"actualContextCount":self.counts.len(),"originalCountsSha256":digest,"maximumOrder":ORDER,"unseenContentProbabilityNonzero":true,"externalModel":false})
 }
 pub(super) fn sequence_log_probability(&self,tokens:&[usize])->Option<f64>{
  if tokens.iter().any(|k|*k==0||*k>=self.vocab.len()){return None;}
  let mut context=vec![0;ORDER-1];let mut sum=0.;
  for k in tokens{sum+=self.log_prob(&context,*k);context.push(*k);context.remove(0);}
  Some(sum+self.log_prob(&context,0))
 }
 pub fn decode_emissions(&self,model:&Model,rows:&[Vec<f64>],sample_count:usize,alpha:f64,insertion:f64)->Result<Value,String>{
  if self.vocab!=model.spec.vocabulary||model.training_updates==0{return Err("E_CTC_PRIOR: exact fitted acoustic inventory required".into());}
  self.decode_inventory(&model.spec.vocabulary,model.spec.maximum_tokens,rows,sample_count,alpha,insertion)
 }
 pub(super) fn decode_inventory(&self,vocab:&[String],maximum_tokens:usize,rows:&[Vec<f64>],sample_count:usize,alpha:f64,insertion:f64)->Result<Value,String>{
  if self.vocab.as_slice()!=vocab||rows.is_empty()||rows.len()>1500||sample_count==0||
     rows.len()!=sample_count.div_ceil(320)||!alpha.is_finite()||!(0.0..=1.0).contains(&alpha)||!insertion.is_finite()||!(-2.0..=3.0).contains(&insertion){
   return Err("E_CTC_PRIOR: same original acoustic inventory, extent and bounded candidate prior".into())
  }
  let mut beam=PrefixBeam::new(self.vocab.len(),32,maximum_tokens,1500,0)?;
  // Each frame starts from surviving exact prefix prior scores. Repeated
  // acoustic expansion paths share the same prefix; discard transient
  // lookup state after the frame to bound work independently of duration.
  let mut retained=HashMap::<Vec<usize>,f64>::new();retained.insert(vec![],0.);
  let score=|tokens:&[usize],cached:&HashMap<Vec<usize>,f64>|->f64{
   if let Some(v)=cached.get(tokens){return *v;}
   let n=tokens.len();if n==0{return 0.;}
   if let Some(previous)=cached.get(&tokens[..n-1]){
    let mut context=[0;ORDER-1];let prior=&tokens[..n-1];let size=prior.len().min(ORDER-1);context[ORDER-1-size..].copy_from_slice(&prior[prior.len()-size..]);return *previous+alpha*self.log_prob(&context,tokens[n-1])+insertion;
   }
   let mut context=vec![0;ORDER-1];let mut s=0.;
   for k in tokens{s+=alpha*self.log_prob(&context,*k)+insertion;context.push(*k);context.remove(0);}s
  };
  for(i,row)in rows.iter().enumerate(){
   let start=i*320;let end=(start+320).min(sample_count);let terminal=end-start<320;
   let mut computed=HashMap::<Vec<usize>,f64>::new();
   beam.advance_ranked(row,start as u64,end as u64,terminal,|tokens|{if let Some(v)=computed.get(tokens){*v}else{let v=score(tokens,&retained);computed.insert(tokens.to_vec(),v);v}})?;
   retained=beam.retained_prefixes().map(|tokens|{let v=computed.get(tokens).copied().unwrap_or_else(||score(tokens,&retained));(tokens.to_vec(),v)}).collect();
  }
  let observed=beam.finish()?;let mut choices=observed.alternatives.into_iter().map(|a|{
   let mut ctx=[0;ORDER-1];let n=a.tokens.len().min(ORDER-1);ctx[ORDER-1-n..].copy_from_slice(&a.tokens[a.tokens.len()-n..]);let language=score(&a.tokens,&retained)+alpha*self.log_prob(&ctx,0);
   let text=a.tokens.iter().map(|i|self.vocab[*i].as_str()).collect::<String>();
   (a.log_mass+language,language,a,text)
  }).collect::<Vec<_>>();
  choices.sort_by(|a,b|b.0.total_cmp(&a.0).then_with(||a.2.tokens.cmp(&b.2.tokens)));
  let best=choices.first().ok_or("E_CTC_PRIOR: no source-acoustic candidate")?;
  Ok(json!({"schema":"asterion.control.native-source-prior-acoustic-candidate/1","bestHypothesis":best.3,"actualAcousticLogMass":best.2.log_mass,"sourcePriorScore":best.1,"combinedOrdinalScore":best.0,"combinedMargin":choices.get(1).map(|r|best.0-r.0),"actualScoreFrames":rows.len(),"observedGreedyNonblankFrames":observed.greedy_nonblank_frames,"meanAcousticPosteriorEntropy":observed.mean_entropy,"sourceClockSpans":best.2.spans.iter().map(|s|json!({"token":s.token,"startSample":s.start_sample,"endSample":s.end_sample})).collect::<Vec<_>>(),"rankedHypotheses":choices.iter().map(|r|json!({"hypothesis":r.3,"actualAcousticLogMass":r.2.log_mass,"sourcePriorScore":r.1,"combinedOrdinalScore":r.0})).collect::<Vec<_>>(),"sourcePriorWeight":alpha,"tokenInsertionScore":insertion,"recognitionAcquired":false,"activationAuthorized":false,"independentQualification":false}))
 }
 pub fn decode(&self,model:&Model,pcm:&[i16],alpha:f64,insertion:f64)->Result<Value,String>{let rows=temporal::source_acoustic_emissions(model,pcm)?;self.decode_emissions(model,&rows,pcm.len(),alpha,insertion)}
}
