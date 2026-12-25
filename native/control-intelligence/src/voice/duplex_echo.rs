//! Candidate duplex acoustic computation over separately authorized paired
//! observed microphone/playback reference PCM. No capture, transcript,
//! accepted echo cancellation or automatic playback authority.
use serde_json::{json,Value};
use std::{collections::{VecDeque,BTreeMap},sync::{Mutex,OnceLock,atomic::{AtomicU64,Ordering}}};
const HOP:usize=320;
const MAX_DELAY:usize=4000;
const CORR_WINDOW:usize=1600;
const TAPS:usize=192;
const HISTORY:usize=MAX_DELAY+CORR_WINDOW+TAPS+HOP;
const MAX_SAMPLES:usize=480_000;
#[derive(Clone,Copy)]struct Match{delay:usize,corr:f64,reference_power:f64,microphone_power:f64,gain:f64}
struct Echo{
 reference:VecDeque<f32>,mic:VecDeque<f32>,weights:[f32;TAPS],observed:usize,
 proposed:Option<Match>,stable:u64,delay:Option<usize>,updates:u64,double_talk:u64,unbound:u64,
 total_in:f64,total_residual:f64,alignment_reevaluated:u64,
}
impl Echo{
 fn new()->Self{Self{reference:VecDeque::with_capacity(HISTORY),mic:VecDeque::with_capacity(HISTORY),weights:[0.;TAPS],observed:0,proposed:None,stable:0,delay:None,updates:0,double_talk:0,unbound:0,total_in:0.,total_residual:0.,alignment_reevaluated:0}}
 fn correlation(&self,delay:usize,stride:usize)->Option<Match>{
  let n=self.mic.len();let lower=n.checked_sub(CORR_WINDOW)?;
  if lower<delay{return None;}
  let mut dot=0.;let mut rr=0.;let mut mm=0.;let mut count=0;
  for i in (lower..n).step_by(stride){let r=self.reference[i-delay]as f64;let m=self.mic[i]as f64;dot+=r*m;rr+=r*r;mm+=m*m;count+=1;}
  if rr<1e-4||mm<1e-4||count==0{return None;}
  Some(Match{delay,corr:dot/(rr*mm).sqrt(),reference_power:rr/count as f64,microphone_power:mm/count as f64,gain:dot/rr})
 }
 fn refresh_alignment(&mut self){
  if self.observed<MAX_DELAY+CORR_WINDOW||self.observed%(HOP*3)!=0{return;}
  self.alignment_reevaluated+=1;
  let mut coarse=(0..=MAX_DELAY).step_by(8).filter_map(|d|self.correlation(d,4)).collect::<Vec<_>>();
  coarse.sort_by(|a,b|b.corr.abs().total_cmp(&a.corr.abs()));
  let Some(best)=coarse.first().copied()else{self.proposed=None;self.stable=0;return;};
  let mut fine=(best.delay.saturating_sub(12)..=(best.delay+12).min(MAX_DELAY)).filter_map(|d|self.correlation(d,2)).collect::<Vec<_>>();
  fine.sort_by(|a,b|b.corr.abs().total_cmp(&a.corr.abs()));let m=fine.first().copied().unwrap_or(best);
  let rival=coarse.iter().find(|r|r.delay.abs_diff(m.delay)>32).map_or(0.,|r|r.corr.abs());
  if m.corr.abs()<0.60||m.corr.abs()-rival<0.035{self.proposed=None;self.stable=0;return;}
  if self.proposed.is_some_and(|p|p.delay.abs_diff(m.delay)<=4){self.stable+=1;}else{self.stable=1;}
  self.proposed=Some(m);
  if self.stable>=2&&self.delay.is_none_or(|d|d.abs_diff(m.delay)>16){
   let base=m.delay.saturating_sub(16);self.weights.fill(0.);
   self.weights[m.delay-base]=m.gain.clamp(-2.,2.)as f32;self.delay=Some(base);
  }
 }
 fn step(&mut self,r:f32,m:f32)->f32{
  self.reference.push_back(r);self.mic.push_back(m);self.observed+=1;
  if self.reference.len()>HISTORY{self.reference.pop_front();self.mic.pop_front();}
  self.refresh_alignment();let n=self.reference.len();let mut result=m;
  if let Some(base)=self.delay{
   if n>base+TAPS{
    let mut x=[0f32;TAPS];let mut power=1e-5;let mut estimate=0.;
    for i in 0..TAPS{x[i]=self.reference[n-1-base-i];power+=x[i]*x[i];estimate+=x[i]*self.weights[i];}
    let residual=m-estimate;
    // Freeze learning when reference evidence cannot establish correlation.
    let matched=self.proposed.filter(|p|p.delay.abs_diff(base+16)<=20);
    let adapt=matched.is_some_and(|p|p.reference_power>1e-6&&p.corr.abs()>0.60&&p.microphone_power<16.*p.reference_power&&self.stable>=2);
    if adapt&&power>1e-4&&residual.is_finite(){
     let step=(0.12*residual/power).clamp(-0.2,0.2);
     for i in 0..TAPS{self.weights[i]=(self.weights[i]+step*x[i]).clamp(-2.,2.);}
     self.updates+=1;
    }else{self.double_talk+=1;}
    if residual.is_finite(){result=residual.clamp(-0.99997,0.99997);}
   }else{self.unbound+=1;}
  }else{self.unbound+=1;}
  self.total_in+=(m as f64).powi(2);self.total_residual+=(result as f64).powi(2);result
 }
}
impl Drop for Echo{fn drop(&mut self){for v in self.reference.iter_mut().chain(self.mic.iter_mut()){*v=0.;}self.weights.fill(0.);}}
fn pcm(v:&Value)->Result<Vec<i16>,String>{
 let row=v.as_array().ok_or("E_DUPLEX_INPUT: exact observed PCM array")?;
 if row.is_empty()||row.len()>32768{return Err("E_DUPLEX_INPUT: bounded nonempty paired chunk".into());}
 row.iter().map(|x|x.as_i64().and_then(|v|i16::try_from(v).ok()).ok_or("E_DUPLEX_INPUT: exact PCM16 value".into())).collect()
}
struct Session{revision:String,echo:Echo}
static SESSIONS:OnceLock<Mutex<BTreeMap<u64,Session>>>=OnceLock::new();
static NEXT:AtomicU64=AtomicU64::new(1);
fn sessions()->&'static Mutex<BTreeMap<u64,Session>>{SESSIONS.get_or_init(||Mutex::new(BTreeMap::new()))}
fn valid_source(q:&Value)->Result<&str,String>{
 if q["sampleRate"]!=16000||q["pairedClock"]!="actual-host-aligned-playback-and-microphone"{return Err("E_DUPLEX_SOURCE: exact common observed sample clock required".into());}
 q["sourceRevision"].as_str().filter(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))).ok_or("E_DUPLEX_SOURCE: exact host source revision".into())
}
fn stats(s:&Session)->Value{let e=&s.echo;json!({"sourceRevision":s.revision,"actualPairedSamples":e.observed,"learnedDelayBaseSamples":e.delay,"actualPairedAlignmentReevaluations":e.alignment_reevaluated,"actualAdaptiveSamples":e.updates,"actualAdaptationFrozenSamples":e.double_talk,"actualUnboundSamplesPassedThrough":e.unbound,"observedInputEnergy":e.total_in,"observedCandidateResidualEnergy":e.total_residual,"physicalEchoCancellationVerified":false,"physicalBargeInVerified":false,"recognitionAcquired":false,"captureOrPlaybackAuthorized":false,"activationAuthorized":false,"externalModel":false})}
fn paired(q:&Value)->Result<(Vec<i16>,Vec<i16>),String>{
 let r=pcm(&q["referencePcm"])?;let m=pcm(&q["microphonePcm"])?;
 if r.len()!=m.len(){return Err("E_DUPLEX_CLOCK: unpaired source samples".into());}
 let rb=r.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>();let mb=m.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>();
 if q["referencePcmSha256"]!=super::scorer::sha256(&rb)||q["microphonePcmSha256"]!=super::scorer::sha256(&mb){return Err("E_DUPLEX_SOURCE: paired source bytes changed".into());}
 Ok((r,m))
}
fn render(s:&mut Session,r:Vec<i16>,m:Vec<i16>)->Value{
 let start=s.echo.observed;let mut result=Vec::with_capacity(r.len());
 for (r,m)in r.into_iter().zip(m){let y=s.echo.step(r as f32/32768.,m as f32/32768.);result.push((y*32768.).round().clamp(-32768.,32767.)as i16);}
 let bytes=result.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>();
 let mut out=stats(s);out["candidateFirstSample"]=json!(start);out["candidateResidualPcmSha256"]=json!(super::scorer::sha256(&bytes));out["candidateResidualPcm"]=json!(result);out
}
fn offline(q:&Value)->Result<Value,String>{
 let revision=valid_source(q)?.to_owned();let chunks=q["chunks"].as_array().ok_or("E_DUPLEX_INPUT: paired observed chunk list")?;
 if chunks.is_empty()||chunks.len()>8192{return Err("E_DUPLEX_INPUT: bounded source chunks".into());}
 let mut reference=vec![];let mut microphone=vec![];
 for chunk in chunks{
  let start=chunk["firstSample"].as_u64().ok_or("E_DUPLEX_CLOCK: exact source offset")?;
  let r=pcm(&chunk["referencePcm"])?;let m=pcm(&chunk["microphonePcm"])?;
  if start!=reference.len()as u64||r.len()!=m.len()||reference.len().checked_add(r.len()).is_none_or(|v|v>MAX_SAMPLES){return Err("E_DUPLEX_CLOCK: changed paired observed extent".into());}
  reference.extend(r);microphone.extend(m);
 }
 let rb=reference.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>();let mb=microphone.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>();
 if q["referencePcmSha256"]!=super::scorer::sha256(&rb)||q["microphonePcmSha256"]!=super::scorer::sha256(&mb){return Err("E_DUPLEX_SOURCE: changed original paired PCM".into());}
 let mut s=Session{revision,echo:Echo::new()};let mut out=render(&mut s,reference,microphone);out["schema"]=json!("asterion.control.native-duplex-echo-candidate/1");Ok(out)
}
pub(super) fn execute(q:&Value)->Result<Value,String>{
 match q["operation"].as_str(){
  Some("voice.echo.sequence")=>offline(q),
  Some("voice.echo.open")=>{
   let revision=valid_source(q)?.to_owned();let mut map=sessions().lock().map_err(|_|"E_DUPLEX_STATE: session lock")?;
   if map.len()>=4{return Err("E_RESOURCE: retire inactive echo candidate sessions".into());}
   let id=NEXT.fetch_update(Ordering::AcqRel,Ordering::Acquire,|n|n.checked_add(1)).map_err(|_|"E_RESOURCE: echo session IDs")?;
   map.insert(id,Session{revision:revision.clone(),echo:Echo::new()});
   Ok(json!({"schema":"asterion.control.native-duplex-echo-stream/1","sessionId":id,"sourceRevision":revision,"observedSamples":0,"captureOrPlaybackAuthorized":false,"physicalEchoCancellationVerified":false,"activationAuthorized":false}))
  }
  Some("voice.echo.push")=>{
   let revision=valid_source(q)?;let id=q["sessionId"].as_u64().ok_or("E_DUPLEX_STATE: exact candidate session")?;
   let(r,m)=paired(q)?;let mut map=sessions().lock().map_err(|_|"E_DUPLEX_STATE: session lock")?;let s=map.get_mut(&id).ok_or("E_DUPLEX_STATE: retired echo session")?;
   if s.revision!=revision||q["firstSample"].as_u64()!=Some(s.echo.observed as u64)||s.echo.observed.checked_add(r.len()).is_none_or(|v|v>16_000*3600){
    map.remove(&id);return Err("E_DUPLEX_CLOCK: retired noncontiguous or changed paired stream".into());
   }
   let mut out=render(s,r,m);out["schema"]=json!("asterion.control.native-duplex-echo-stream/1");out["sessionId"]=json!(id);Ok(out)
  }
  Some("voice.echo.close")=>{
   let revision=valid_source(q)?;let id=q["sessionId"].as_u64().ok_or("E_DUPLEX_STATE: exact candidate session")?;
   let mut map=sessions().lock().map_err(|_|"E_DUPLEX_STATE: session lock")?;
   if map.get(&id).is_none_or(|s|s.revision!=revision){return Err("E_DUPLEX_STATE: retired or changed candidate session".into());}
   let s=map.remove(&id).ok_or("E_DUPLEX_STATE: retired candidate session")?;let mut out=stats(&s);out["retired"]=json!(true);Ok(out)
  }
  _=>Err("E_DUPLEX_OPERATION: exact candidate operation required".into())
 }
}
