//! An independent original-source phonetic acoustic learner. Native
//! cepstral features, weak transcript-constrained monotonic alignments and
//! learned Gaussian states/durations; original pronunciations, never
//! supplied acoustic timings or external weights. Unaccepted development.
use super::{temporal,phonetic_units};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
const D:usize=28;
const NEG:f64=f64::NEG_INFINITY;
const SCHEMA:&str="asterion.control.native-source-phonetic-hmm/1";

fn projection(pcm:&[i16])->Result<Vec<[f32;D]>,String>{
 let raw=temporal::features(pcm)?;
 let basis:[[f64;48];13]=std::array::from_fn(|k|std::array::from_fn(|i|((std::f64::consts::PI*(k+1)as f64*(i as f64+0.5)/48.).cos())*(2.0_f64/48.0).sqrt()));
 let mut out=Vec::with_capacity(raw.len());
 for frame in raw{let mut x=[0f32;D];for(k,row)in basis.iter().enumerate(){x[k]=frame[..48].iter().zip(row).map(|(a,b)|a*b).sum::<f64>()as f32;x[k+13]=frame[48..96].iter().zip(row).map(|(a,b)|a*b).sum::<f64>()as f32;}x[26]=frame[96]as f32;x[27]=frame[97]as f32;out.push(x);}
 if out.is_empty(){return Err("E_HMM_INPUT: no observed acoustic frames".into());}
 let mut mean=[0.;D];let mut sum2=[0.;D];
 for x in &out{for j in 0..D{mean[j]+=x[j]as f64;sum2[j]+=(x[j]as f64).powi(2);}}
 let n=out.len()as f64;for j in 0..D{mean[j]/=n;sum2[j]=(sum2[j]/n-mean[j]*mean[j]).max(0.0025).sqrt();}
 for x in &mut out{for j in 0..D{x[j]=(((x[j]as f64-mean[j])/sum2[j]).clamp(-5.,5.))as f32;}}Ok(out)
}
#[derive(Clone,Serialize,Deserialize)]
struct Gaussian{mean:[f32;D],variance:[f32;D],transition:[f64;3]}
#[derive(Clone,Serialize,Deserialize)]
pub struct Model{
 schema:String,pub fit_plan_sha256:String,pub source_count:usize,pub completed_passes:u64,pub actual_source_visits:u64,pub dictionary_contract:Value,
 symbols:Vec<char>,states:Vec<Gaussian>,start:Vec<u64>,bigram:Vec<Vec<u64>>,word_prior:BTreeMap<String,u64>,
}
impl Model{
 pub fn acquire(plan_pin:String,original_transcripts:&[String])->Result<Self,String>{
  if plan_pin.len()!=64||original_transcripts.is_empty(){return Err("E_HMM_SOURCE: exact original fit plan required".into());}
  let mut symbols=BTreeSet::new();let mut labels=vec![];let mut word_prior=BTreeMap::new();
  for text in original_transcripts{let(value,_)=phonetic_units::encode(text)?;let chars=value.chars().collect::<Vec<_>>();if chars.is_empty(){return Err("E_HMM_SOURCE: empty phonetic label sequence".into());}symbols.extend(chars.iter().copied());labels.push(chars);for w in phonetic_units::words(text){*word_prior.entry(w).or_default()+=1;}}
  let symbols=symbols.into_iter().collect::<Vec<_>>();if symbols.len()<2||symbols.len()>128{return Err("E_HMM_SOURCE: bounded native acoustic symbol inventory".into());}
  let k=symbols.len();let mut start=vec![0;k];let mut bigram=vec![vec![0;k];k];
  for row in labels{let ids=row.iter().map(|x|symbols.binary_search(x).unwrap()).collect::<Vec<_>>();start[ids[0]]+=1;for p in ids.windows(2){bigram[p[0]][p[1]]+=1;}}
  let states=vec![Gaussian{mean:[0.;D],variance:[1.;D],transition:[0.6,0.35,0.05]};k*2];
  let m=Self{schema:SCHEMA.into(),fit_plan_sha256:plan_pin,source_count:original_transcripts.len(),completed_passes:0,actual_source_visits:0,dictionary_contract:phonetic_units::contract(),symbols,states,start,bigram,word_prior};m.validate()?;Ok(m)
 }
 pub fn validate(&self)->Result<(),String>{
  let k=self.symbols.len();
  if self.schema!=SCHEMA||self.fit_plan_sha256.len()!=64||self.source_count==0||k<2||k>128||self.states.len()!=2*k||self.start.len()!=k||self.bigram.len()!=k||self.bigram.iter().any(|r|r.len()!=k)||self.symbols.windows(2).any(|p|p[0]>=p[1])||self.dictionary_contract!=phonetic_units::contract(){return Err("E_HMM_MODEL: exact native source acoustic inventory".into());}
  for g in &self.states{if g.mean.iter().any(|v|!v.is_finite())||g.variance.iter().any(|v|!v.is_finite()||*v<0.015)||g.transition.iter().any(|v|!v.is_finite()||*v<=0.)||(g.transition.iter().sum::<f64>()-1.).abs()>1e-8{return Err("E_HMM_MODEL: invalid learned Gaussian or transition".into());}}
  Ok(())
 }
 fn source_labels(&self,text:&str)->Result<Vec<usize>,String>{let(s,_)=phonetic_units::encode(text)?;s.chars().map(|c|self.symbols.binary_search(&c).map_err(|_|"E_HMM_SOURCE: absent original acoustic symbol".into())).collect()}
 pub fn reference_labels(text:&str)->Result<String,String>{Ok(phonetic_units::encode(text)?.0)}
 fn transition(&self,state:usize,step:usize)->f64{self.states[state].transition[step].ln()}
 fn emissions(&self,frames:&[[f32;D]])->Vec<Vec<f32>>{
  let prepared=self.states.iter().map(|g|{let inv=g.variance.map(|v|1./v);let constant=-0.5*g.variance.iter().map(|v|v.ln()).sum::<f32>();(g.mean,inv,constant)}).collect::<Vec<_>>();
  frames.iter().map(|x|prepared.iter().map(|(mean,inv,constant)|{let mut distance=0f32;for j in 0..D{let z=x[j]-mean[j];distance+=z*z*inv[j];}constant-0.5*distance}).collect::<Vec<_>>()).collect()
 }
 fn align(&self,frames:&[[f32;D]],symbols:&[usize],initial:bool)->Result<Vec<usize>,String>{
  if symbols.is_empty()||frames.len()<symbols.len(){return Err("E_HMM_ALIGNMENT: insufficient observed score frames for original phonetic units".into());}
  let states=symbols.iter().flat_map(|&x|[x*2,x*2+1]).collect::<Vec<_>>();let n=frames.len();let s=states.len();
  if initial{return Ok((0..n).map(|t|(t*s/n).min(s-1)).collect());}
  let e=self.emissions(frames);let mut prev=vec![NEG;s];prev[0]=e[0][states[0]]as f64;if s>1{prev[1]=e[0][states[1]]as f64-2.;}
  let mut back=vec![255u8;n*s];
  for t in 1..n{let mut next=vec![NEG;s];
   for j in 0..s{
    let mut best=NEG;let mut chosen=255;
    for step in 0..=2{if j<step{continue;}let k=j-step;let score=prev[k]+self.transition(states[k],step);if score>best{best=score;chosen=step as u8;}}
    if best.is_finite(){next[j]=best+e[t][states[j]]as f64;back[t*s+j]=chosen;}
   }prev=next;
  }
  let mut at=if s>1&&prev[s-2]>prev[s-1]{s-2}else{s-1};if !prev[at].is_finite(){return Err("E_HMM_ALIGNMENT: no complete original monotone path".into());}
  let mut path=vec![0;n];for t in (0..n).rev(){path[t]=at;if t>0{let k=back[t*s+at];if k>2{return Err("E_HMM_ALIGNMENT: absent original path predecessor".into());}at-=k as usize;}}
  Ok(path)
 }
 /// Real observed frame-to-phone hypothesis; source text constrains the
 /// hidden alignment, never supplies gold acoustic timestamps.
 pub(super) fn articulation_alignment(&self,pcm:&[i16],text:&str)->Result<Vec<(Option<String>,usize)>,String>{
  if self.completed_passes<2{return Err("E_HMM_ALIGNMENT: learned source duration model required".into());}
  let frames=projection(pcm)?;let ids=self.source_labels(text)?;let path=self.align(&frames,&ids,false)?;
  path.into_iter().map(|pos|Ok((phonetic_units::phone_name(self.symbols[ids[pos/2]])?,pos%2))).collect()
 }
 pub fn stats(&self)->Stats{Stats::new(self.states.len())}
 pub fn observe_training(&self,pcm:&[i16],text:&str,initial:bool,stats:&mut Stats)->Result<(),String>{
  let frames=projection(pcm)?;let sequence=self.source_labels(text)?;let path=self.align(&frames,&sequence,initial)?;
  let mapped=sequence.iter().flat_map(|&x|[x*2,x*2+1]).collect::<Vec<_>>();
  for(t,frame)in frames.iter().enumerate(){let state=mapped[path[t]];stats.count[state]+=1;stats.frames+=1;
   for j in 0..D{stats.sum[state][j]+=frame[j]as f64;stats.square[state][j]+=(frame[j]as f64).powi(2);}
   if t+1<frames.len(){let step=path[t+1].checked_sub(path[t]).filter(|v|*v<=2).ok_or("E_HMM_ALIGNMENT: invalid original monotone transition")?;stats.transition[state][step]+=1;}
  }
  stats.recordings+=1;Ok(())
 }
 pub fn renew(&mut self,stats:&Stats,refused:usize)->Result<Value,String>{
  if stats.count.len()!=self.states.len()||stats.recordings+refused!=self.source_count||stats.recordings==0||stats.frames==0{return Err("E_HMM_FIT: complete admitted original cohort pass or explicit refusals required".into());}
  let prior=4.;for(i,g)in self.states.iter_mut().enumerate(){let n=stats.count[i]as f64;let total=n+prior;
   for j in 0..D{let mean=stats.sum[i][j]/total;let variance=((stats.square[i][j]+prior)/total-mean*mean).max(0.05);g.mean[j]=mean as f32;g.variance[j]=variance as f32;}
   let count=stats.transition[i];let pseud=[2.,2.,0.35];let total=count.iter().sum::<u64>()as f64+pseud.iter().sum::<f64>();for j in 0..3{g.transition[j]=(count[j]as f64+pseud[j])/total;}
  }
  self.completed_passes+=1;self.actual_source_visits+=stats.recordings as u64;self.validate()?;
  Ok(json!({"completeCohortPass":true,"originalSourceRows":self.source_count,"actualFitRows":stats.recordings,"explicitRefusedRows":refused,"actualObservedFrames":stats.frames,"nativeGaussianStates":self.states.len(),"completedPasses":self.completed_passes,"actualSourceVisits":self.actual_source_visits,"initializerOnly":self.completed_passes==1,"goldTimingAvailable":false,"heldEvaluationOpened":false,"recognitionAcquired":false}))
 }
 pub fn decode(&self,pcm:&[i16])->Result<Value,String>{
  self.validate()?;if self.completed_passes<1{return Err("E_HMM_MODEL: original fit required before inference".into());}
  let frames=projection(pcm)?;let e=self.emissions(&frames);let k=self.symbols.len();let width=24usize;
  #[derive(Clone)]struct Hyp{tokens:Vec<usize>,phase:usize,score:f64}
  let start_total=self.start.iter().sum::<u64>()as f64+0.5*k as f64;
  let maxima=e.iter().map(|r|r.iter().copied().fold(f32::NEG_INFINITY,f32::max)as f64).collect::<Vec<_>>();
  let normalized=|t:usize,s:usize|e[t][s]as f64-maxima[t];
  let mut beam=vec![];for i in 0..k{let prior=((self.start[i]as f64+0.5)/start_total).ln()*0.35;for phase in 0..2{beam.push(Hyp{tokens:vec![i],phase,score:normalized(0,2*i+phase)+prior-if phase==1{2.}else{0.}});}}
  beam.sort_by(|a,b|b.score.total_cmp(&a.score));beam.truncate(width);
  let totals=self.bigram.iter().map(|row|row.iter().sum::<u64>()as f64+0.5*k as f64).collect::<Vec<_>>();
  for t in 1..frames.len(){
   let mut candidates= BTreeMap::<(Vec<usize>,usize),f64>::new();
   let mut add=|tokens:Vec<usize>,phase:usize,score:f64|{let key=(tokens,phase);if let Some(v)=candidates.get_mut(&key){*v=v.max(score);}else{candidates.insert(key,score);}};
   // Every original symbol competes acoustically before bounding the
   // hypothesis expansion. This is ordinal computation, not a vocabulary
   // prohibition; source-unseen strings remain unqualified.
   let mut acoustic=(0..k).collect::<Vec<_>>();acoustic.sort_by(|&a,&b|e[t][2*b].max(e[t][2*b+1]).total_cmp(&e[t][2*a].max(e[t][2*a+1])));acoustic.truncate(18.min(k));
   for h in &beam{let symbol=*h.tokens.last().unwrap();let state=2*symbol+h.phase;
    add(h.tokens.clone(),h.phase,h.score+self.transition(state,0)+normalized(t,state));
    if h.phase==0{add(h.tokens.clone(),1,h.score+self.transition(state,1)+normalized(t,state+1));}
    if h.tokens.len()>=1024{continue;}
    for &next in &acoustic{let lm=((self.bigram[symbol][next]as f64+0.5)/totals[symbol]).ln()*0.35;let mut tokens=h.tokens.clone();tokens.push(next);
     if h.phase==0{add(tokens,0,h.score+self.transition(state,2)+normalized(t,2*next)+lm);}
     else{add(tokens.clone(),0,h.score+self.transition(state,1)+normalized(t,2*next)+lm);add(tokens,1,h.score+self.transition(state,2)+normalized(t,2*next+1)+lm);}
    }
   }
   beam=candidates.into_iter().map(|((tokens,phase),score)|Hyp{tokens,phase,score}).collect();beam.sort_by(|a,b|b.score.total_cmp(&a.score).then(a.tokens.cmp(&b.tokens)).then(a.phase.cmp(&b.phase)));beam.truncate(width);
   if beam.is_empty(){return Err("E_HMM_DECODE: no surviving observed hypothesis".into());}
  }
  let mut out=vec![];let mut seen=BTreeSet::new();
  for h in &beam{if !seen.insert(h.tokens.clone()){continue;}let label=h.tokens.iter().map(|&i|self.symbols[i]).collect::<String>();let decoded=phonetic_units::decode(&label,&self.word_prior)?;
   out.push(json!({"phoneticSymbols":label,"rawWordHypothesis":decoded.text,"unresolvedWords":decoded.unresolved,"approximateWords":decoded.approximate,"sourceLexicalEvidence":decoded.evidence,"ordinalCombinedSourceAcousticScore":h.score}));if out.len()>=3{break;}
  }
  let best=out.first().ok_or("E_HMM_DECODE: no surviving original-symbol sequence")?;
  Ok(json!({"schema":"asterion.control.native-source-phonetic-hmm-candidate/1","bestHypothesis":best["rawWordHypothesis"],"bestPhoneticSymbols":best["phoneticSymbols"],"alternatives":out,"observedScoreFrames":frames.len(),"originalSourceSamples":pcm.len(),"sourceFitPasses":self.completed_passes,"sourceFitRows":self.source_count,"recognitionAcquired":false,"activationAuthorized":false,"externalModel":false}))
 }
}
#[derive(Clone,Serialize,Deserialize)]
pub struct Stats{count:Vec<u64>,sum:Vec<[f64;D]>,square:Vec<[f64;D]>,transition:Vec<[u64;3]>,pub recordings:usize,pub frames:u64}
impl Stats{fn new(n:usize)->Self{Self{count:vec![0;n],sum:vec![[0.;D];n],square:vec![[0.;D];n],transition:vec![[0;3];n],recordings:0,frames:0}}}
