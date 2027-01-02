//! Versioned original temporal acoustic learner. No external weights, text at
//! inference, acceptance authority or historical /1 artifact reinterpretation.
use super::{input::{AudioFrame,InputConfig,PcmStream},recognition::{SpectralConfig,SpectralFrontend},
    prefix_beam::{PrefixBeam,Observation},sequence::{self,Evidence,Recording},scorer,
    source_profile::{self,Profile},temporal_evidence::{TemporalEvidence,TemporalRecording},temporal_confidence::{Gate,Features},resource_admission as resources};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};

pub const SCHEMA:&str="asterion.control.acoustic-temporal-ctc/2";
pub const BANDS:usize=48;
pub const DIM:usize=BANDS*2+3;
pub const MAX_SAMPLES:usize=480_000;
pub const MAX_FRAMES:usize=1500;
pub const MAX_BATCH:usize=8;
pub const MAX_BATCH_FRAMES:usize=6000;
pub const MAX_EVIDENCE:usize=50_000;
/// Explicit acoustic candidate profiles; not accepted recognition or language detection.
pub const CANDIDATE_LANGUAGES:[&str;4]=["en","fr","de","ja"];
const MIN_GATE:f64=0.05;
const GATE_RANGE:f64=0.90;
fn hash(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn digest<T:Serialize>(v:&T)->Result<String,String>{Ok(scorer::sha256(&serde_json::to_vec(v).map_err(|e|e.to_string())?))}
fn sigmoid(x:f64)->f64{if x>=0.0{1.0/(1.0+(-x).exp())}else{let e=x.exp();e/(1.0+e)}}
pub fn contract()->Value{json!({
    "schema":SCHEMA,"sampleRate":16000,"hopSamples":320,"melBands":BANDS,"windowSamples":640,
    "window":"causal previous hop plus current hop; symmetric Hann; DC removal; FFT 1024; one-sided normalized energy",
    "lowHz":80,"highHz":7600,"logFloor":1e-20,
    "featureTransform":"48 centered log energies / 10; 48 successive log-energy deltas / 10; mean log energy (+20)/10; log observed RMS; observed hop fraction",
    "startPolicy":"unobserved left context zero-filled for computation only; initial delta zero",
    "tailPolicy":"only explicit final short observed hop; unobserved right portion zero-filled for computation only; never extend observed source",
    "encoder":"dense recurrent tanh proposal; learned bounded per-unit multiscale leakage; output from persistent state",
    "objective":"existing exact native monotonic CTC; mean per utterance divided by observed score frames",
    "optimizer":"Adam beta1 .9 beta2 .999 eps 1e-8 global clip 5; one update per batch",
    "decoder":super::prefix_beam::CONTRACT,"qualification":"unaccepted development only"
})}
/// Architecture identity is immutable during fitting and independent scoring.
/// Legacy candidates omit this field and retain their exact /2 contract.
#[derive(Clone,Copy,Debug,Default,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="kebab-case")]
pub enum EncoderProfile{#[default] StaticLeakV1,InputConditionedLeakV1,AlignmentBalancedLeakV2,PhoneticAlignedLeakV3,ObservedContextLeakV4}
impl EncoderProfile{fn is_static(&self)->bool{*self==Self::StaticLeakV1}pub fn phonetic(&self)->bool{*self==Self::PhoneticAlignedLeakV3}fn alignment_balanced(&self)->bool{matches!(self,Self::AlignmentBalancedLeakV2|Self::PhoneticAlignedLeakV3|Self::ObservedContextLeakV4)}fn context_radius(&self)->usize{if *self==Self::ObservedContextLeakV4{2}else{0}}fn input_dim(&self)->usize{let radius=self.context_radius();if radius==0{DIM}else{(radius*2+1)*(DIM+1)}}}
pub fn contract_for(spec:&Spec)->Value{
    let mut value=contract();
    if !spec.encoder_profile.is_static(){
        value["encoderProfile"]=json!(spec.encoder_profile);
        value["encoder"]=json!("dense recurrent tanh proposal; learned bounded per-unit input-conditioned persistence; output from persistent state");
        value["gateParameterization"]=json!("min .05 + .90 sigmoid(static bias + per-unit dot(current observed acoustic features)); zero initialized conditional weights; exact gradient through current feature and previous-state mixture");
    }
    if spec.encoder_profile.alignment_balanced(){
        value["objective"]=json!("exact native monotonic CTC plus a generalized EM class-balanced emission objective using the same actual forward-backward posterior");
        value["alignmentAuxiliary"]=json!({"weight":0.5,"posterior":"native exact transcript-constrained forward-backward; held fixed for auxiliary gradient","blankAndNonblankMass":"equal total class weights when both observed posterior classes are present","labelTimingInvented":false,"independentCalibrationStillRequired":true});
    }
    if spec.encoder_profile.context_radius()>0{
        value["encoder"]=json!("native observed-context recurrent acoustic encoder with centered local spectral context and learned persistent state");
        value["observedContext"]=json!({"pastHops":2,"futureHops":2,"maximumObservedLookaheadSamples":640,"inputDimensions":spec.encoder_profile.input_dim(),"missingContext":"zero computation plus explicit observed=false mask; never source silence or new time","endpointPolicy":"replay all and only observed output frames after final input, with explicit missing context masks","streamClock":"real original frame extents retained"});
    }
    if spec.encoder_profile.phonetic(){value["sourceDerivedAcousticUnits"]=super::phonetic_units::contract();}
    value
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct Spec {
    pub language:String,pub vocabulary:Vec<String>,pub hidden:usize,pub seed:u64,
    pub beam_width:usize,pub maximum_tokens:usize,
    /// Engineering candidate refusal, not empirical calibration.
    pub minimum_sequence_margin:f64,
    #[serde(default,skip_serializing_if="EncoderProfile::is_static")]
    pub encoder_profile:EncoderProfile,
    #[serde(default,skip_serializing_if="Profile::is_original")]
    pub audio_profile:Profile,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub confidence_gate:Option<Gate>,
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")]
    pub lexical_prior:BTreeMap<String,u64>,
}
impl Spec{
    pub fn validate(&self)->Result<(),String>{
        if !CANDIDATE_LANGUAGES.contains(&self.language.as_str())||self.hidden<16||self.seed==0
            ||!(2..=96).contains(&self.vocabulary.len())||!self.vocabulary[0].is_empty()
            ||self.vocabulary.iter().skip(1).any(|s|s.chars().count()!=1||s.chars().any(char::is_control))
            ||self.vocabulary.iter().collect::<BTreeSet<_>>().len()!=self.vocabulary.len()
            ||!(2..=16).contains(&self.beam_width)||!(1..=1024).contains(&self.maximum_tokens)
            ||!self.minimum_sequence_margin.is_finite()||!(0.0..=50.0).contains(&self.minimum_sequence_margin){
            return Err("E_CTC_PROFILE: bounded native temporal profile, unique Unicode inventory and explicit decoder required".into());
        }
        if (!self.encoder_profile.phonetic()&&!self.lexical_prior.is_empty())||(self.encoder_profile.phonetic()&&(self.language!="en"||self.lexical_prior.len()>16384||self.lexical_prior.iter().any(|(w,n)|w.is_empty()||w.len()>128||w.chars().any(char::is_control)||*n==0))){return Err("E_CTC_LEXICON: bounded source-derived lexical prior required".into());}
        if let Some(gate)=&self.confidence_gate{gate.validate()?;}Layout::checked(self)?;Ok(())
    }
}
/// Separate observed sample clock and computational analysis window.
pub struct Frontend{spectral:SpectralFrontend,previous:Vec<f32>,last_mel:Option<Vec<f64>>,expected:u64,terminal:bool}
impl Frontend{
    pub fn new(start:u64)->Result<Self,String>{
        Ok(Self{spectral:SpectralFrontend::new(SpectralConfig{sample_rate:16000,frame_samples:640,mel_bands:BANDS,low_hz:80.0,high_hz:7600.0})?,
            previous:vec![0.0;320],last_mel:None,expected:start,terminal:false})
    }
    pub fn observe(&mut self,frame:&AudioFrame)->Result<Vec<f64>,String>{
        let n=frame.samples.len();
        if self.terminal||frame.start_sample!=self.expected||frame.end_sample.checked_sub(frame.start_sample)!=Some(n as u64)
            ||n==0||n>320||frame.complete!=(n==320)||frame.clipped_samples>0
            ||frame.samples.iter().any(|v|!v.is_finite()||v.abs()>1.0)
            ||!frame.rms.is_finite()||!(0.0..=1.0).contains(&frame.rms){
            return Err("E_CTC_INPUT: invalid or discontinuous observed hop".into());
        }
        let mut window=self.previous.clone();window.extend_from_slice(&frame.samples);window.resize(640,0.0);
        // This local object is solely an analysis buffer. Its extent never
        // leaves this function as an observation or source timestamp.
        let mut analysis=frame.clone();analysis.samples=window;analysis.start_sample=0;analysis.end_sample=640;analysis.complete=true;
        let mel=self.spectral.extract(&analysis)?.log_mel;
        let mean=mel.iter().sum::<f64>()/BANDS as f64;
        let mut x=Vec::with_capacity(DIM);
        x.extend(mel.iter().map(|v|(v-mean)/10.0));
        match &self.last_mel{Some(last)=>x.extend(mel.iter().zip(last).map(|(a,b)|(a-b)/10.0)),
            None=>x.extend(std::iter::repeat(0.0).take(BANDS))}
        x.push((mean+20.0)/10.0);
        x.push(((frame.rms as f64).max(1e-6).ln()+5.0)/5.0);
        x.push(n as f64/320.0);
        self.previous.clear();self.previous.extend_from_slice(&frame.samples);self.previous.resize(320,0.0);
        self.last_mel=Some(mel);self.expected=frame.end_sample;self.terminal=!frame.complete;
        Ok(x)
    }
}
#[derive(Clone,Copy)]
struct Layout{h:usize,c:usize,input:usize,rec:usize,bias:usize,gate:usize,gate_input:Option<usize>,out:usize,out_bias:usize,n:usize}
impl Layout{
    fn checked(s:&Spec)->Result<Self,String>{
        let h=s.hidden;let c=s.vocabulary.len();let input=s.encoder_profile.input_dim();
        let err=||"E_RESOURCE: acoustic model dimensions overflow".to_owned();
        let rec=h.checked_mul(input).ok_or_else(err)?;
        let bias=rec.checked_add(h.checked_mul(h).ok_or_else(err)?).ok_or_else(err)?;
        let gate=bias.checked_add(h).ok_or_else(err)?;let after_gate=gate.checked_add(h).ok_or_else(err)?;
        let gate_input=(!s.encoder_profile.is_static()).then_some(after_gate);
        let out=after_gate.checked_add(if gate_input.is_some(){rec}else{0}).ok_or_else(err)?;
        let out_bias=out.checked_add(c.checked_mul(h).ok_or_else(err)?).ok_or_else(err)?;
        let n=out_bias.checked_add(c).ok_or_else(err)?;resources::bytes(n,1)?;
        Ok(Self{h,c,input,rec,bias,gate,gate_input,out,out_bias,n})
    }
    fn new(s:&Spec)->Self{Self::checked(s).expect("validated native acoustic dimensions")}

}
#[derive(Clone)]
pub struct Model{pub spec:Spec,pub evidence_sha256:String,pub training_updates:u64,weights:Vec<f64>}
#[derive(Clone)]
struct Step{x:Vec<f64>,prev:Vec<f64>,proposal:Vec<f64>,gate_sigmoid:Vec<f64>,state:Vec<f64>,logits:Vec<f64>}
impl Model{
    pub fn new(spec:Spec)->Result<Self,String>{
        spec.validate()?;if spec.confidence_gate.is_some(){return Err("E_CTC_CALIBRATION: new fitting models cannot inherit a gate".into());}let l=Layout::new(&spec);
        let mut seed=spec.seed;
        let mut random=||{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;(seed>>11)as f64/((1u64<<53)as f64)*2.0-1.0};
        let mut weights=resources::zeros(l.n,"model parameters")?;
        let input_scale=(6.0/(l.input+l.h)as f64).sqrt();
        for w in &mut weights[..l.rec]{*w=random()*input_scale;}
        // Low-norm dense recurrent coupling, plus bounded learned persistence.
        for w in &mut weights[l.rec..l.bias]{*w=random()*0.15/(l.h as f64).sqrt();}
        for j in 0..l.h{weights[l.gate+j]=[-2.0,-0.5,0.5,2.0][j%4];}
        for w in &mut weights[l.out..l.out_bias]{*w=random()*(6.0/(l.h+l.c)as f64).sqrt();}
        Ok(Self{spec,evidence_sha256:digest(&BTreeMap::<String,Evidence>::new())?,training_updates:0,weights})
    }
    pub fn from_parameters(spec:Spec,evidence_sha256:String,training_updates:u64,weights:Vec<f64>)->Result<Self,String>{
        let m=Self{spec,evidence_sha256,training_updates,weights};m.validate()?;Ok(m)
    }
    pub fn parameters(&self)->&[f64]{&self.weights}
    pub fn parameter_count(spec:&Spec)->Result<usize,String>{spec.validate()?;Ok(Layout::checked(spec)?.n)}
    pub fn with_gate(&self,gate:Gate,base_pin:&str)->Result<Self,String>{
        if self.training_updates==0||self.spec.confidence_gate.is_some()||gate.base_artifact_sha256!=base_pin{return Err("E_CTC_CALIBRATION: exact fitted uncalibrated base required".into());}
        gate.validate()?;resources::require(resources::bytes(self.weights.len(),2)?,"calibrated model coexistence")?;let mut spec=self.spec.clone();spec.confidence_gate=Some(gate);
        Self::from_parameters(spec,self.evidence_sha256.clone(),self.training_updates,self.weights.clone())
    }
    pub fn validate(&self)->Result<(),String>{
        self.spec.validate()?;
        if (self.training_updates==0&&self.spec.confidence_gate.is_some())||!hash(&self.evidence_sha256)||self.training_updates>10_000_000||self.weights.len()!=Layout::new(&self.spec).n
            ||self.weights.iter().any(|w|!w.is_finite()||w.abs()>1e4){
            return Err("E_CTC_PARAMETERS: exact bounded finite temporal parameters required".into());
        }Ok(())
    }
    fn step(&self,x:Vec<f64>,prev:Vec<f64>)->Step{
        let l=Layout::new(&self.spec);let w=&self.weights;
        let mut proposal=vec![0.0;l.h];let mut state=vec![0.0;l.h];let mut gate_sigmoid=vec![0.0;l.h];
        for j in 0..l.h{
            let z=w[l.bias+j]+w[j*l.input..(j+1)*l.input].iter().zip(&x).map(|(a,b)|a*b).sum::<f64>()
                +w[l.rec+j*l.h..l.rec+(j+1)*l.h].iter().zip(&prev).map(|(a,b)|a*b).sum::<f64>();
            proposal[j]=z.tanh();
            let gate_logit=w[l.gate+j]+l.gate_input.map(|offset|w[offset+j*l.input..offset+(j+1)*l.input].iter().zip(&x).map(|(a,b)|a*b).sum::<f64>()).unwrap_or(0.0);
            gate_sigmoid[j]=sigmoid(gate_logit);let g=MIN_GATE+GATE_RANGE*gate_sigmoid[j];
            state[j]=g*prev[j]+(1.0-g)*proposal[j];
        }
        let logits=(0..l.c).map(|k|w[l.out_bias+k]+w[l.out+k*l.h..l.out+(k+1)*l.h].iter().zip(&state)
            .map(|(a,b)|a*b).sum::<f64>()).collect();
        Step{x,prev,proposal,gate_sigmoid,state,logits}
    }
    fn gradient(&self,xs:Vec<Vec<f64>>,target:&[usize])->Result<(f64,Vec<f64>,Value),String>{
        if xs.is_empty()||xs.len()>MAX_FRAMES||xs.iter().any(|x|x.len()!=DIM||x.iter().any(|v|!v.is_finite())){
            return Err("E_CTC_FEATURES: bounded complete temporal feature sequence required".into());
        }
        let l=Layout::new(&self.spec);let xs=observed_context_features(xs,self.spec.encoder_profile.context_radius());let mut prev=vec![0.0;l.h];let mut steps=Vec::with_capacity(xs.len());
        for x in xs{let step=self.step(x,prev);prev=step.state.clone();steps.push(step);}
        let logits:Vec<_>=steps.iter().map(|s|s.logits.clone()).collect();
        let(loss,mut dlogits,alignment)=sequence::ctc_loss_gradient(&logits,target)?;
        let mut gradient=vec![0.0;l.n];let mut carry=vec![0.0;l.h];let normal=steps.len()as f64;
        for row in &mut dlogits{for d in row{*d/=normal;}}
        let mut auxiliary_loss=0.0;let mut auxiliary_stats=Value::Null;
        if self.spec.encoder_profile.alignment_balanced(){
            // The exact monotonic alignment posterior is p minus the exact
            // CTC derivative. Recover it without assigning artificial frame
            // timestamps. Freeze this posterior only for the additional EM
            // emission objective. Standard sequence likelihood remains active.
            let (aux,aux_gradient,stats)=alignment_balanced_emission(&logits,&dlogits,normal)?;
            auxiliary_loss=0.5*aux;
            for(t,row)in dlogits.iter_mut().enumerate(){for(k,value)in row.iter_mut().enumerate(){*value+=0.5*aux_gradient[t][k];}}
            auxiliary_stats=stats;
        }
        for t in (0..steps.len()).rev(){
            let s=&steps[t];
            for k in 0..l.c{let d=dlogits[t][k];gradient[l.out_bias+k]+=d;
                for j in 0..l.h{gradient[l.out+k*l.h+j]+=d*s.state[j];carry[j]+=d*self.weights[l.out+k*l.h+j];}}
            let mut backward=vec![0.0;l.h];
            for j in 0..l.h{
                let sig=s.gate_sigmoid[j];let gate=MIN_GATE+GATE_RANGE*sig;
                let dg=carry[j]*(s.prev[j]-s.proposal[j])*GATE_RANGE*sig*(1.0-sig);
                gradient[l.gate+j]+=dg;
                if let Some(offset)=l.gate_input{for k in 0..l.input{gradient[offset+j*l.input+k]+=dg*s.x[k];}}
                backward[j]+=carry[j]*gate;
                let dz=carry[j]*(1.0-gate)*(1.0-s.proposal[j]*s.proposal[j]);
                gradient[l.bias+j]+=dz;
                for k in 0..l.input{gradient[j*l.input+k]+=dz*s.x[k];}
                for k in 0..l.h{gradient[l.rec+j*l.h+k]+=dz*s.prev[k];backward[k]+=dz*self.weights[l.rec+j*l.h+k];}
            }
            carry=backward;
        }
        if gradient.iter().any(|x|!x.is_finite()){return Err("E_CTC_NUMERICS: temporal gradient diverged".into());}
        let mut blank=0.0;let mut entropy=0.0;let mut maximum=0.0;let mut nonblank=0usize;
        for row in &logits{let lp=super::prefix_beam::log_probabilities(row)?;
            blank+=lp[0].exp();entropy-=lp.iter().map(|p|p.exp()*p).sum::<f64>();
            let best=lp.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1).then_with(||b.0.cmp(&a.0))).unwrap();
            maximum+=best.1.exp();if best.0!=0{nonblank+=1;}}
        let saturated=steps.iter().flat_map(|s|&s.proposal).filter(|x|x.abs()>0.98).count();
        let mut evidence=json!({"ctcNegativeLogLikelihood":loss,"normalizedLoss":loss/normal+auxiliary_loss,"frames":steps.len(),
            "targetSymbols":target.len(),"meanBlankPosterior":blank/normal,"meanPosteriorEntropy":entropy/normal,
            "meanMaximumPosterior":maximum/normal,"greedyNonblankFrames":nonblank,
            "saturatedProposalFraction":saturated as f64/(steps.len()*l.h)as f64,"alignment":alignment});
        if self.spec.encoder_profile.alignment_balanced(){
            evidence["normalizedCtcLoss"]=json!(loss/normal);evidence["alignmentAuxiliaryLoss"]=json!(auxiliary_loss);evidence["alignmentAuxiliaryEvidence"]=auxiliary_stats;
        }
        Ok((loss/normal+auxiliary_loss,gradient,evidence))
    }
}
/// Frozen-posterior generalized EM objective. Every nonblank symbol weight
/// comes from the original transcript's legal CTC lattice; none is assigned
/// to an independently invented acoustic label or timing. Preserve standard
/// likelihood while countering domination by abundant blank posterior mass.
fn alignment_balanced_emission(logits:&[Vec<f64>],scaled_ctc:&[Vec<f64>],normal:f64)->Result<(f64,Vec<Vec<f64>>,Value),String>{
    let mut frames=Vec::with_capacity(logits.len());let mut blank=0.;let mut label=0.;
    for(row,derivative)in logits.iter().zip(scaled_ctc){
        let logp=super::prefix_beam::log_probabilities(row)?;
        let probabilities=logp.iter().map(|x|x.exp()).collect::<Vec<_>>();
        let mut q=Vec::with_capacity(row.len());
        for(k,p)in probabilities.iter().enumerate(){let v=p-normal*derivative[k];if !v.is_finite()||v< -1e-6{return Err("E_CTC_NUMERICS: exact alignment posterior reconciliation".into());}q.push(v.max(0.));}
        let mass=q.iter().sum::<f64>();if (mass-1.).abs()>1e-5{return Err("E_CTC_NUMERICS: exact alignment posterior mass".into());}
        for v in &mut q{*v/=mass;}
        blank+=q[0];label+=q.iter().skip(1).sum::<f64>();frames.push((logp,probabilities,q));
    }
    if label<=0.||!label.is_finite()||!blank.is_finite(){return Err("E_CTC_ALIGNMENT: missing exact nonblank posterior support".into());}
    let blank_weight=if blank>1e-8{0.5/blank}else{0.};let label_weight=if blank>1e-8{0.5/label}else{1./label};
    let mut loss=0.;let mut gradients=Vec::with_capacity(frames.len());
    for(logp,p,q)in frames{
        let weighted=q.iter().enumerate().map(|(k,v)|v*if k==0{blank_weight}else{label_weight}).collect::<Vec<_>>();
        let total=weighted.iter().sum::<f64>();let row=p.iter().zip(&weighted).map(|(p,q)|p*total-q).collect::<Vec<_>>();
        loss-=weighted.iter().zip(&logp).map(|(v,l)|v*l).sum::<f64>();gradients.push(row);
    }
    if !loss.is_finite()||gradients.iter().flatten().any(|v|!v.is_finite()){return Err("E_CTC_NUMERICS: balanced emission gradient".into());}
    Ok((loss,gradients,json!({"blankPosteriorMass":blank,"nonblankPosteriorMass":label,"blankClassWeight":blank_weight,"nonblankClassWeight":label_weight,"exactPosteriorHeldFixed":true,"goldTimingAvailable":false,"uniformFrameLabelsUsed":false})))
}
pub fn fit_label_symbols(spec:&Spec,transcript:&str)->Result<(String,Value),String>{
    if spec.encoder_profile.phonetic(){super::phonetic_units::encode(transcript)}else{Ok((transcript.to_owned(),Value::Null))}
}
pub fn fit_lexical_words(spec:&Spec,transcript:&str)->Vec<String>{
    if spec.encoder_profile.phonetic(){super::phonetic_units::words(transcript).collect()}else{vec![]}
}
pub(super) fn features(pcm:&[i16])->Result<Vec<Vec<f64>>,String>{
    if pcm.is_empty()||pcm.len()>MAX_SAMPLES{return Err("E_CTC_INPUT: bounded nonempty utterance required".into());}
    let mut frontend=Frontend::new(0)?;
    let mut stream=PcmStream::new(InputConfig{maximum_chunk_samples:MAX_SAMPLES,..InputConfig::default()})?;
    let mut frames=stream.push_i16(0,pcm)?.frames;
    frames.extend(stream.finish(false)?.frames);
    frames.iter().map(|f|frontend.observe(f)).collect()
}
/// The same observed feature-context construction is used for training and
/// delayed streaming inference, preserving exact frame identity and endpoints.
fn context_input<'a>(frames:impl IntoIterator<Item=Option<&'a [f64]>>,radius:usize)->Vec<f64>{
    let mut result=Vec::with_capacity((radius*2+1)*(DIM+1));
    for frame in frames{if let Some(v)=frame{result.extend_from_slice(v);result.push(1.0);}else{result.extend(std::iter::repeat_n(0.0,DIM+1));}}
    result
}
fn observed_context_features(xs:Vec<Vec<f64>>,radius:usize)->Vec<Vec<f64>>{
    if radius==0{return xs;}
    (0..xs.len()).map(|i|context_input((0..radius*2+1).map(|k|i.checked_add(k).and_then(|v|v.checked_sub(radius)).and_then(|v|xs.get(v)).map(Vec::as_slice)),radius)).collect()
}
#[derive(Clone)]
struct ObservedContextFrame{feature:Vec<f64>,start:u64,end:u64,terminal:bool,rms:f32}
struct ObservedContextDelay{radius:usize,previous:VecDeque<Vec<f64>>,pending:VecDeque<ObservedContextFrame>}
impl ObservedContextDelay{
 fn new(radius:usize)->Self{Self{radius,previous:VecDeque::new(),pending:VecDeque::new()}}
 fn push(&mut self,frame:ObservedContextFrame){self.pending.push_back(frame);}
 fn next(&mut self,finished:bool)->Option<(Vec<f64>,ObservedContextFrame)>{
    if self.pending.is_empty()||!finished&&self.pending.len()<=self.radius{return None;}
    let r=self.radius;
    let input=context_input((0..r*2+1).map(|k|if k<r{
      self.previous.len().checked_add(k).and_then(|v|v.checked_sub(r)).and_then(|v|self.previous.get(v)).map(Vec::as_slice)
     }else{self.pending.get(k-r).map(|f|f.feature.as_slice())}),r);
    let frame=self.pending.pop_front()?;
    self.previous.push_back(frame.feature.clone());while self.previous.len()>r{self.previous.pop_front();}
    Some((input,frame))
 }
 fn retire(&mut self){for row in &mut self.previous{row.fill(0.0)}for row in &mut self.pending{row.feature.fill(0.0)}self.previous.clear();self.pending.clear();}
}
/// Exact original frozen acoustic encoder output for separately qualified
/// decoding research. No fitted parameter, score frame, or source sample
/// clock is changed; outputs are not accepted recognized words.
pub fn source_acoustic_emissions(model:&Model,pcm:&[i16])->Result<Vec<Vec<f64>>,String>{
    model.validate()?;if model.training_updates==0||!model.spec.audio_profile.is_original()||model.spec.encoder_profile.phonetic(){
        return Err("E_CTC_SOURCE_PRIOR: fitted original grapheme acoustic candidate required".into());
    }
    let xs=observed_context_features(features(pcm)?,model.spec.encoder_profile.context_radius());let mut state=vec![0.;model.spec.hidden];let mut rows=Vec::with_capacity(xs.len());
    for x in xs{let step=model.step(x,state);state=step.state;rows.push(step.logits);}
    Ok(rows)
}
/// Training-only state. It is never required to evaluate an inference artifact.
#[derive(Clone)]
pub struct Trainer{
    pub model:Model,pub evidence:BTreeMap<String,TemporalEvidence>,pub updates:u64,pub visits:u64,
    pub plan_sha256:String,pub exclusions_sha256:String,first:Vec<f64>,second:Vec<f64>,
    // Birth clocks belong to output symbol identities, not tensor positions.
    output_birth:Vec<u64>,pub plan_start_updates:u64,pub plan_start_visits:u64
}
impl Trainer{
    pub fn new(spec:Spec,plan_sha256:String,exclusions_sha256:String)->Result<Self,String>{
        if !hash(&plan_sha256)||!hash(&exclusions_sha256){return Err("E_CTC_EVIDENCE: exact training plan and evaluator exclusions required".into());}
        let n=Model::parameter_count(&spec)?;resources::require_checkpoint(n)?;resources::require(resources::bytes(n,3)?,"model and Adam moments")?;
        let model=Model::new(spec)?;let c=model.spec.vocabulary.len();let first=resources::zeros(n,"first optimizer moment")?;let second=resources::zeros(n,"second optimizer moment")?;let mut t=Self{model,evidence:BTreeMap::new(),updates:0,visits:0,plan_sha256,exclusions_sha256,first,second,output_birth:vec![0;c],plan_start_updates:0,plan_start_visits:0};
        t.model.evidence_sha256=digest(&t.evidence)?;Ok(t)
    }
    pub fn moments(&self)->(&[f64],&[f64]){(&self.first,&self.second)}
    pub fn resume(model:Model,evidence:BTreeMap<String,Evidence>,updates:u64,visits:u64,
        plan_sha256:String,exclusions_sha256:String,first:Vec<f64>,second:Vec<f64>)->Result<Self,String>{
        let clocks=vec![0;model.spec.vocabulary.len()];
        Self::resume_history(model,evidence.into_iter().map(|(id,e)|(id,TemporalEvidence::Original(e))).collect(),updates,visits,plan_sha256,exclusions_sha256,first,second,clocks,0,0)
    }
    pub fn output_birth(&self)->&[u64]{&self.output_birth}
    pub fn resume_history(model:Model,evidence:BTreeMap<String,TemporalEvidence>,updates:u64,visits:u64,
        plan_sha256:String,exclusions_sha256:String,first:Vec<f64>,second:Vec<f64>,
        output_birth:Vec<u64>,plan_start_updates:u64,plan_start_visits:u64)->Result<Self,String>{
        let t=Self{model,evidence,updates,visits,plan_sha256,exclusions_sha256,first,second,output_birth,plan_start_updates,plan_start_visits};t.validate()?;Ok(t)
    }
    /// A new fit-only inventory may reorder output columns by scalar identity.
    /// All previously learned rows, blank identity, encoder, Adam moments and
    /// global history are retained. New rows start at zero weight and -4 bias;
    /// their Adam bias correction starts on their actual first update. Old logits
    /// remain identical, NOT probabilities (softmax now includes new symbols).
    /// Host must independently validate the new plan, grants, partitions and
    /// unopened evaluator seal. No acceptance or previous evaluation transfers.
    pub fn extend_plan(&self,spec:Spec,plan_sha256:String,exclusions_sha256:String)->Result<(Self,Value),String>{
        self.validate()?;spec.validate()?;
        let mut comparable=spec.clone();comparable.vocabulary=self.model.spec.vocabulary.clone();
        if self.updates==0||comparable!=self.model.spec||!hash(&plan_sha256)||plan_sha256==self.plan_sha256
            ||exclusions_sha256!=self.exclusions_sha256{
            return Err("E_CTC_MIGRATION: fitted state, unchanged numerical/decoder profile and same unopened evaluator seal required".into());
        }
        let old=Layout::new(&self.model.spec);let new=Layout::new(&spec);
        let mut mapping=Vec::with_capacity(old.c);let mut retained=BTreeSet::new();
        for (i,symbol) in self.model.spec.vocabulary.iter().enumerate(){
            let j=spec.vocabulary.iter().position(|v|v==symbol).ok_or("E_CTC_MIGRATION: previous symbol removed")?;
            if i==0&&j!=0{return Err("E_CTC_MIGRATION: blank identity changed".into());}
            retained.insert(j);mapping.push((i,j));
        }
        resources::require_checkpoint(new.n)?;resources::require(resources::bytes(old.n.checked_add(new.n).ok_or("E_RESOURCE: acoustic migration extent")?,3)?,"retained and expanded optimizer state")?;
        let mut weights=resources::zeros(new.n,"expanded model")?;let mut first=resources::zeros(new.n,"expanded first moment")?;let mut second=resources::zeros(new.n,"expanded second moment")?;
        let mut clocks=vec![self.updates;new.c];
        weights[..new.out].copy_from_slice(&self.model.weights[..old.out]);
        first[..new.out].copy_from_slice(&self.first[..old.out]);second[..new.out].copy_from_slice(&self.second[..old.out]);
        for j in 0..new.c{weights[new.out_bias+j]=-4.0;}
        for &(i,j) in &mapping{
            let src=old.out+i*old.h;let dst=new.out+j*new.h;
            weights[dst..dst+new.h].copy_from_slice(&self.model.weights[src..src+old.h]);
            first[dst..dst+new.h].copy_from_slice(&self.first[src..src+old.h]);
            second[dst..dst+new.h].copy_from_slice(&self.second[src..src+old.h]);
            weights[new.out_bias+j]=self.model.weights[old.out_bias+i];
            first[new.out_bias+j]=self.first[old.out_bias+i];second[new.out_bias+j]=self.second[old.out_bias+i];
            clocks[j]=self.output_birth[i];
        }
        let new_symbols:Vec<_>=spec.vocabulary.iter().enumerate().filter(|(i,_)|!retained.contains(i)).map(|(i,v)|json!({"index":i,"symbol":v})).collect();
        let model=Model::from_parameters(spec,self.model.evidence_sha256.clone(),self.updates,weights)?;
        let next=Self::resume_history(model,self.evidence.clone(),self.updates,self.visits,plan_sha256,exclusions_sha256,
            first,second,clocks,self.updates,self.visits)?;
        let receipt=json!({"schema":"asterion.control.temporal-plan-extension/1","priorPlanSha256":self.plan_sha256,
            "planSha256":next.plan_sha256,"retainedUpdates":self.updates,"retainedVisits":self.visits,
            "retainedEvidenceSha256":self.model.evidence_sha256,"symbolRemapping":mapping,"newSymbols":new_symbols,
            "retainedEncoderAndOutputLogits":true,"retainedSequenceProbabilities":false,"recognitionAcquired":false});
        Ok((next,receipt))
    }
    pub fn validate(&self)->Result<(),String>{
        self.model.validate()?;let n=self.model.weights.len();
        if self.model.spec.confidence_gate.is_some()||!hash(&self.plan_sha256)||!hash(&self.exclusions_sha256)||self.model.evidence_sha256!=digest(&self.evidence)?||self.model.training_updates!=self.updates
            ||self.first.len()!=n||self.second.len()!=n||self.first.iter().any(|v|!v.is_finite()||v.abs()>1e4)
            ||self.second.iter().any(|v|!v.is_finite()||*v<0.0||*v>1e8)
            ||self.updates>10_000_000||self.visits<self.updates||self.visits>self.updates.saturating_mul(MAX_BATCH as u64)
            ||(self.updates==0&&(!self.evidence.is_empty()||self.first.iter().chain(&self.second).any(|v|*v!=0.0)))
            ||(self.updates>0&&self.evidence.is_empty())||self.evidence.len()>MAX_EVIDENCE||self.evidence.len()as u64>self.visits{
            return Err("E_CTC_STATE: inconsistent parameter, provenance or optimizer state".into());
        }
        let l=Layout::new(&self.model.spec);
        if self.output_birth.len()!=l.c||self.output_birth.first()!=Some(&0)||self.output_birth.iter().any(|b|*b>self.updates)
            ||self.plan_start_updates>self.updates||self.plan_start_visits>self.visits
            ||self.plan_start_visits<self.plan_start_updates||self.plan_start_visits>self.plan_start_updates.saturating_mul(MAX_BATCH as u64)
            ||self.visits-self.plan_start_visits<self.updates-self.plan_start_updates
            ||self.visits-self.plan_start_visits>(self.updates-self.plan_start_updates).saturating_mul(MAX_BATCH as u64){
            return Err("E_CTC_STATE: invalid per-symbol or plan-local optimizer clock".into());}
        for (k,birth) in self.output_birth.iter().enumerate(){if *birth==self.updates{
            let begin=l.out+k*l.h;let end=begin+l.h;
            if self.first[begin..end].iter().chain(&self.second[begin..end]).any(|v|*v!=0.0)
                ||self.first[l.out_bias+k]!=0.0||self.second[l.out_bias+k]!=0.0{
                return Err("E_CTC_STATE: new symbol has nonzero moments before birth".into());}
        }}
        let mut pcm=BTreeSet::new();let mut source=BTreeSet::new();let mut source_pcm=BTreeSet::new();let mut kind=None;
        for (id,record)in &self.evidence{record.validate(self.model.spec.audio_profile)?;let e=record.analysis();permanent_exclusion(e)?;
            if let TemporalEvidence::Converted(c)=record{
                let mut raw=e.clone();raw.pcm_sha256=c.source_pcm_sha256.clone();permanent_exclusion(&raw)?;
            }
            if id!=&e.id||!pcm.insert(&e.pcm_sha256)||!source.insert(&e.source_sha256)||!source_pcm.insert(record.source_pcm_sha256())
                ||kind.is_some_and(|k|k!=e.kind.as_str()){
                return Err("E_CTC_EVIDENCE: duplicate or mixed source provenance".into());
            }kind=Some(e.kind.as_str());}
        Ok(())
    }
    /// One averaged update across separately admitted complete recordings.
    /// The calling host must first verify original grants, work/chapter identities
    /// and the sealed evaluator's exclusions; hashes here are pins, not authority.
    /// Transactional: this instance is not changed if any row/gradient fails.
    pub fn fit_batch(&mut self,rows:Vec<Recording>,learning_rate:f64)->Result<Value,String>{
        self.fit_source_batch(rows.into_iter().map(TemporalRecording::from).collect(),learning_rate)
    }
    pub fn fit_source_batch(&mut self,rows:Vec<TemporalRecording>,learning_rate:f64)->Result<Value,String>{
        self.validate()?;
        if rows.is_empty()||rows.len()>MAX_BATCH||!learning_rate.is_finite()||!(0.00001..=0.03).contains(&learning_rate){
            return Err("E_CTC_FIT: bounded nonempty accumulation and rate required".into());}
        // Full-gradient fitting retains incumbent + challenger, moments,
        // per-row gradients, original PCM and finite time/state observations.
        // Estimate before cloning/allocating; refuse only this resource grant,
        // never the architecture's future capacity. No transcript/evidence
        // is changed to fit the budget.
        let l=Layout::new(&self.model.spec);
        let size_error=||"E_RESOURCE: acoustic batch reservation overflow".to_owned();
        let mut peak=0usize;let mut pcm_bytes=0usize;
        for row in &rows{
            pcm_bytes=pcm_bytes.checked_add(row.pcm.len().checked_mul(2).ok_or_else(size_error)?).ok_or_else(size_error)?;
            let source=self.model.spec.audio_profile;
            let source_frames=row.pcm.len()/source.channels() as usize;
            let analysis=source_frames.checked_mul(16000).ok_or_else(size_error)?.div_ceil(source.source_rate() as usize);
            let frames=analysis.div_ceil(320).saturating_add(1).min(MAX_FRAMES);
            let labels=if self.model.spec.encoder_profile.phonetic(){fit_label_symbols(&self.model.spec,&row.transcript)?.0.chars().count()}else{row.transcript.chars().count()};
            let states=labels.checked_mul(2).and_then(|v|v.checked_add(1)).ok_or_else(size_error)?;
            let per_frame=l.input.checked_mul(2).and_then(|v|v.checked_add(l.h.checked_mul(7)?)).and_then(|v|v.checked_add(l.c.checked_mul(8)?)).and_then(|v|v.checked_add(states)).ok_or_else(size_error)?;
            peak=peak.max(resources::bytes(frames.checked_mul(per_frame).ok_or_else(size_error)?,1)?);
        }
        let parameter_peak=resources::bytes(l.n,9)?;
        let required=parameter_peak.checked_add(peak).and_then(|v|v.checked_add(pcm_bytes.checked_mul(2)?)).and_then(|v|v.checked_add(self.evidence.len().checked_mul(4096)?)).ok_or_else(size_error)?;
        resources::require_checkpoint(l.n)?;resources::require(required,"transactional CTC fitting working set")?;
        let batch_size=rows.len();let mut next=self.clone();let mut g=resources::zeros(next.model.weights.len(),"batch gradient")?;
        let mut receipts=vec![];let mut seen=BTreeSet::new();let mut total_frames=0usize;let mut loss_sum=0.0;
        for row in rows{
            let record=&row.evidence;let e=record.analysis();record.validate(next.model.spec.audio_profile)?;permanent_exclusion(e)?;
            if let TemporalEvidence::Converted(c)=record{let mut raw=e.clone();raw.pcm_sha256=c.source_pcm_sha256.clone();permanent_exclusion(&raw)?;}
            if !seen.insert(e.id.clone()){return Err("E_CTC_EVIDENCE: distinct batch members required".into());}
            let (analysis,conversion)=record.prepare(next.model.spec.audio_profile,row.pcm,&row.transcript)?;
            if let Some(old)=next.evidence.get(&e.id){if digest(old)?!=digest(record)?{return Err("E_CTC_EVIDENCE: changed replay".into());}}
            else{
                if next.evidence.len()>=MAX_EVIDENCE||next.evidence.values().any(|p|p.analysis().pcm_sha256==e.pcm_sha256
                    ||p.analysis().source_sha256==e.source_sha256||p.analysis().kind!=e.kind||p.source_pcm_sha256()==record.source_pcm_sha256()){
                    return Err("E_CTC_EVIDENCE: duplicate original, mixed kind or evidence bound exceeded".into());}
                next.evidence.insert(e.id.clone(),record.clone());
            }
            let (derived_labels,label_evidence)=fit_label_symbols(&next.model.spec,&row.transcript)?;
            let target:Vec<usize>=derived_labels.chars().map(|ch|next.model.spec.vocabulary.iter().position(|v|v==&ch.to_string()).filter(|k|*k!=0)
                .ok_or("E_CTC_VOCABULARY: target absent from fit-only inventory")).collect::<Result<_,_>>()?;
            let xs=features(&analysis)?;total_frames+=xs.len();if total_frames>MAX_BATCH_FRAMES{return Err("E_RESOURCE: batch frame budget exceeded".into());}
            let(loss,gradient,mut diagnostics)=next.model.gradient(xs,&target)?;
            if next.model.spec.encoder_profile.phonetic(){diagnostics["sourceLabelDerivation"]=label_evidence;}
            loss_sum+=loss;
            for (dst,src)in g.iter_mut().zip(gradient){*dst+=src/batch_size as f64;}
            receipts.push(json!({"id":e.id,"sourceSha256":e.source_sha256,"observedSamples":analysis.len(),
                "terminalObservedSamples":analysis.len()%320,"sourceConversion":conversion,"diagnostics":diagnostics}));
        }
        let norm=g.iter().map(|v|v*v).sum::<f64>().sqrt();
        if !norm.is_finite(){return Err("E_CTC_NUMERICS: nonfinite batch gradient".into());}
        let scale=if norm>5.0{5.0/norm}else{1.0};
        next.updates=next.updates.checked_add(1).ok_or("E_RESOURCE: optimizer clock overflow")?;
        next.visits=next.visits.checked_add(batch_size as u64).ok_or("E_RESOURCE: visit clock overflow")?;
        let l=Layout::new(&next.model.spec);
        let correction=|birth:u64|{let age=(next.updates-birth)as f64;(1.0-0.9_f64.powf(age),1.0-0.999_f64.powf(age))};
        let shared=correction(0);let output:Vec<_>=next.output_birth.iter().map(|b|correction(*b)).collect();
        for (i,d)in g.iter().enumerate(){let (b1,b2)=if i<l.out{shared}else if i<l.out_bias{output[(i-l.out)/l.h]}else{output[i-l.out_bias]};
            let d=d*scale;next.first[i]=0.9*next.first[i]+0.1*d;
            next.second[i]=0.999*next.second[i]+0.001*d*d;
            next.model.weights[i]-=learning_rate*(next.first[i]/b1)/((next.second[i]/b2).sqrt()+1e-8);}
        next.model.evidence_sha256=digest(&next.evidence)?;next.model.training_updates=next.updates;next.validate()?;
        let receipt=json!({"schema":SCHEMA,"state":"fitted_unaccepted","updates":next.updates,"visits":next.visits,
            "fitSources":next.evidence.len(),"planStartUpdates":next.plan_start_updates,"planStartVisits":next.plan_start_visits,"frames":total_frames,"normalizedMeanLoss":loss_sum/batch_size as f64,
            "gradientNormBeforeClip":norm,"gradientClipScale":scale,"records":receipts,"recognitionAcquired":false});
        *self=next;Ok(receipt)
    }
}
// Permanent historical exclusions independent of caller-supplied new manifests.
// The existing source tool separately checks chapter, LibriVox project and
// official book mappings; these identifiers are a defense in depth only.
pub(super) fn permanent_exclusion(e:&Evidence)->Result<(),String>{
    const SPEAKERS:[&str;3]=["1580","6930","8455"];
    const WORKS:[&str;3]=["gutenberg:108","gutenberg:2681","gutenberg:27067"];
    const SOURCE:[&str;6]=[
        "9ce35224156f071ab58eb7feb8a5ceae600f6f9f353da2a6cbf797b6b1ac8a23","61e1697bdc0de5142e0cd76c4a14ed38086b66b9a0ab7722bd1c02aa3cebd261",
        "3f7d90044d1a1ec56c95e9f0ec7a5bd1f1914259b6441148ea2991a341950b77","103c3f15eb3715ebc6243d142244128a3ac39b6bfae315baa6b8dc4a8be14aa8",
        "9f4ec23f805b2f9f67671a780864c8ea4d40d678da2edd65f8f24e799c085641","39de32493799e10c819e6fd6d297eaf1437a5653829b5e3d5da7831ec26eafe1"];
    const PCM:[&str;3]=["9afaada0c1b445dae8a3baae5bbaffdcedbd2c09eb66b86720b8045c854feefc",
        "02984e9efd81309838ad20b949be23156c97ea0035178065016e930d23128bc3","f8f3fe34e1b477bf2fc6fc565727ee8fd13c774bab41e87ac47ad2c73a1128cf"];
    let libri=e.source_root.starts_with("openslr/librispeech_asr@")||e.source_root.starts_with("openslr:12:")||e.source_root.starts_with("openslr:31:");
    let speaker=e.speaker_id.strip_prefix("librispeech-speaker:").unwrap_or(&e.speaker_id);
    if SOURCE.contains(&e.source_sha256.as_str())||PCM.contains(&e.pcm_sha256.as_str())
        ||(libri&&(SPEAKERS.contains(&speaker)||WORKS.contains(&e.source_group.as_str())
            ||["6930-75918-0000","8455-210777-0028","1580-141083-0051"].contains(&e.id.as_str()))){
        return Err("E_EVIDENCE_LEAKAGE: permanently excluded historical evaluation source".into());
    }
    if libri&&(!speaker.bytes().all(|v|v.is_ascii_digit())||speaker.is_empty()
        ||!e.source_group.strip_prefix("gutenberg:").is_some_and(|book|!book.is_empty()&&book.bytes().all(|v|v.is_ascii_digit()))){
        return Err("E_CTC_EVIDENCE: original LibriSpeech speaker and Gutenberg work identities required".into());
    }
    Ok(())
}

/// One streaming candidate, independent of labels and training state.
pub struct Stream{model:std::sync::Arc<Model>,frontend:Frontend,beam:PrefixBeam,state:Vec<f64>,context:ObservedContextDelay,prosodic_track:Option<super::source_live_lexical_lattice::ProsodicTrack>,final_lexical_snapshot:Option<super::source_live_lexical_lattice::Snapshot>,activity:bool,active_frames:u64,closed:bool,failed:bool}
impl Stream{
    pub fn new(model:&Model,start:u64)->Result<Self,String>{Self::new_shared(std::sync::Arc::new(model.clone()),start)}
    pub(crate) fn new_shared(model:std::sync::Arc<Model>,start:u64)->Result<Self,String>{
        model.validate()?;let spec=&model.spec;
        let beam=PrefixBeam::new(spec.vocabulary.len(),spec.beam_width,spec.maximum_tokens,MAX_FRAMES as u64,start)?;
        let state=vec![0.0;spec.hidden];let context=ObservedContextDelay::new(spec.encoder_profile.context_radius());let prosodic_track=spec.encoder_profile.phonetic().then(super::source_live_lexical_lattice::ProsodicTrack::default);
        Ok(Self{model,frontend:Frontend::new(start)?,beam,state,context,prosodic_track,final_lexical_snapshot:None,activity:false,active_frames:0,closed:false,failed:false})
    }
    pub fn push(&mut self,frame:&AudioFrame)->Result<(),String>{
        if self.closed||self.failed{return Err("E_CTC_CLOSED: retired temporal candidate".into());}
        let result=(||{let x=self.frontend.observe(frame)?;if let Some(track)=&mut self.prosodic_track{track.push(frame);}
            if self.context.radius==0{let step=self.model.step(x,self.state.clone());
                self.beam.advance(&step.logits,frame.start_sample,frame.end_sample,!frame.complete)?;self.state=step.state;
                if frame.rms>=0.015{self.activity=true;self.active_frames+=1;}
            }else{
                self.context.push(ObservedContextFrame{feature:x,start:frame.start_sample,end:frame.end_sample,terminal:!frame.complete,rms:frame.rms});
                self.drain_observed_context(false)?;
            }Ok(())})();
        if result.is_err(){self.cancel();}result
    }
    fn drain_observed_context(&mut self,finished:bool)->Result<(),String>{
        while let Some((x,frame))=self.context.next(finished){
            let step=self.model.step(x,self.state.clone());self.beam.advance(&step.logits,frame.start,frame.end,frame.terminal)?;
            self.state=step.state;if frame.rms>=0.015{self.activity=true;self.active_frames+=1;}
        }Ok(())
    }
    pub fn observation(&self)->Observation{self.beam.observe()}
    pub(crate) fn live_lexical_snapshot(&self)->Option<super::source_live_lexical_lattice::Snapshot>{
        let track=self.prosodic_track.as_ref()?;if self.closed||self.failed||self.model.training_updates==0||!self.activity{return None;}
        let observation=self.beam.observe();Some(track.snapshot(self.model.clone(),observation.alternatives.into_iter().take(3).collect(),observation.frames))
    }
    /// Read the existing incremental beam without finishing, restarting,
    /// rescoring prior PCM or authorizing dialogue from a partial sequence.
    pub(crate) fn take_final_lexical_snapshot(&mut self)->Option<super::source_live_lexical_lattice::Snapshot>{self.final_lexical_snapshot.take()}
    pub(crate) fn prefix_hypotheses(&self)->Value{
        if self.closed||self.failed||self.model.training_updates==0||!self.activity{return Value::Null;}
        let o=self.beam.observe();if o.frames<5{return Value::Null;}
        let symbols=|tokens:&[usize]|tokens.iter().filter_map(|i|self.model.spec.vocabulary.get(*i)).map(String::as_str).collect::<String>();
        let text=|tokens:&[usize]|{let encoded=symbols(tokens);if self.model.spec.encoder_profile.phonetic(){super::phonetic_units::decode(&encoded,&self.model.spec.lexical_prior).ok().map(|d|d.text).unwrap_or_default()}else{encoded}};
        let phonetic=self.model.spec.encoder_profile.phonetic();let vocab=&self.model.spec.vocabulary;let prior=&self.model.spec.lexical_prior;
        let alternatives=o.alternatives.iter().take(3).map(|a|{let raw=text(&a.tokens);let(completed,through)=super::source_acoustic_constituent_lattice::completed_prefix(&a.tokens,vocab,phonetic,prior);let exact=raw.starts_with(&completed)&&(raw.get(completed.len()..).is_some_and(|s|s.is_empty()||s.starts_with(char::is_whitespace))||completed.is_empty());json!({"conditionalPartialText":raw,"actualRetainedAcousticTokenSequence":a.tokens,"actualRetainedBeamLogMass":a.log_mass,"conditionalBestAlignmentAnalysisSampleSpans":a.spans.iter().take(128).map(|s|json!({"token":s.token,"startSample":s.start_sample,"endSample":s.end_sample})).collect::<Vec<_>>(),"conditionalCompletedLexicalPrefixText":if exact{completed}else{String::new()},"actualCompletedLexicalPrefixTokenCount":if exact{through}else{0},"unfinishedAcousticLexicalTailNotSemanticInput":true,"actualNativeClosedSourcePhoneTokenSequenceSha256":if phonetic{a.tokens.iter().rposition(|&i|vocab.get(i).is_some_and(|v|v=="\u{e0ff}")).filter(|n|*n>0).map(|n|scorer::sha256(serde_json::to_string(&a.tokens[..n]).unwrap_or_default().as_bytes()))}else{None}})}).collect::<Vec<_>>();
        if alternatives.first().and_then(|a|a["conditionalPartialText"].as_str()).is_none_or(|v|v.trim().is_empty()){return Value::Null;}
        let(shared_completed,shared_through)=super::source_acoustic_constituent_lattice::completed_prefix(&o.shared_prefix,vocab,phonetic,prior);
        json!({"actualScoredAnalysisFrames":o.frames,"actualSharedSurvivingTokenPrefix":o.shared_prefix,"conditionalSharedPrefixText":text(&o.shared_prefix),"conditionalSharedClosedLexicalPrefixText":shared_completed,"actualSharedClosedLexicalPrefixTokenCount":shared_through,"actualAcousticClosedLexicalPrefixComposition":true,"actualRetainedBeamAlternatives":alternatives,"actualLeadingSequenceMargin":o.margin(),"prefixMayBeRevised":true,"speechRecognitionAcquired":false,"finalSegment":false,"wordTimingEstablished":false})
    }

    pub fn cancel(&mut self){self.failed=true;self.closed=true;self.state.fill(0.0);self.context.retire();self.beam.cancel();self.final_lexical_snapshot=None;if let Some(track)=&mut self.prosodic_track{track.retire();}}
    pub fn finish(&mut self,truncated:bool)->Result<Value,String>{
        if self.closed{return Err("E_CTC_CLOSED: retired temporal candidate".into());}
        if truncated{self.cancel();return Ok(json!({"state":if self.model.training_updates>0{"fitted_unaccepted"}else{"uninitialized_unaccepted"},"abstention":"truncated_input","finalHypothesis":null,"candidateEligible":false,"decisionFeatures":null,"recognitionAcquired":false}));}
        if self.context.radius>0{self.drain_observed_context(true)?;self.context.retire();}
        let obs=self.beam.finish()?;self.closed=true;if let Some(track)=&mut self.prosodic_track{if self.model.training_updates>0&&self.activity{self.final_lexical_snapshot=Some(track.snapshot(self.model.clone(),obs.alternatives.iter().take(3).cloned().collect(),obs.frames));}track.retire();}
        let best=obs.alternatives.first().ok_or("E_CTC_STATE: no alternatives")?;
        let symbols=|tokens:&[usize]|tokens.iter().map(|i|self.model.spec.vocabulary[*i].as_str()).collect::<String>();
        let phonetic=self.model.spec.encoder_profile.phonetic();
        let best_decoded=if phonetic{Some(super::phonetic_units::decode(&symbols(&best.tokens),&self.model.spec.lexical_prior)?)}else{None};
        let text=|tokens:&[usize]|{let encoded=symbols(tokens);if phonetic{super::phonetic_units::decode(&encoded,&self.model.spec.lexical_prior).map(|d|d.text).unwrap_or_default()}else{encoded}};
        let margin=obs.margin();
        let hard_refusal=if self.model.training_updates==0{Some("uninitialized_model")}else if !self.activity{Some("no_acoustic_activity")}else if best.tokens.is_empty()||text(&best.tokens).trim().is_empty(){Some("no_nonblank_symbols")}else{None};
        let decision=if hard_refusal.is_none()&&obs.frames>0{margin.map(|m|Features{
            sequence_margin:m,active_frame_fraction:self.active_frames as f64/obs.frames as f64,
            greedy_nonblank_fraction:obs.greedy_nonblank_frames as f64/obs.frames as f64,
            mean_best_sequence_log_mass:best.log_mass/obs.frames as f64,mean_posterior_entropy:obs.mean_entropy,
        }).filter(Features::valid)}else{None};
        let lexical_refusal=best_decoded.as_ref().and_then(|d|(d.words==0||d.unresolved>0||d.approximate>0).then_some("unresolved_source_lexical_decoding"));
        let refusal=hard_refusal.or(lexical_refusal).or_else(||match (&self.model.spec.confidence_gate,&decision){
            (_,None)=>Some("unusable_decision_features"),
            (Some(gate),Some(features))=>if gate.accepts(features){None}else{Some("development_selected_rejection")},
            (None,Some(features))=>if features.sequence_margin<self.model.spec.minimum_sequence_margin{Some("sequence_ambiguity")}else{None},
        });
        let spans:Vec<_>=best.spans.iter().map(|s|json!({"token":s.token,"startSample":s.start_sample,"endSample":s.end_sample})).collect();
        let mut result=json!({"schema":SCHEMA,"state":if self.model.training_updates>0{"fitted_unaccepted"}else{"uninitialized_unaccepted"},"recognitionAcquired":false,"confidenceCalibrated":false,"confidenceProbabilityCalibrated":false,
            "confidencePolicy":if self.model.spec.confidence_gate.is_some(){"development_selected_rejection"}else{"engineering_margin"},
            "candidateEligible":decision.is_some(),"decisionFeatures":decision,
            "language":self.model.spec.language,"observedFrames":obs.frames,"meanBlankPosterior":obs.mean_blank_posterior,
            "meanPosteriorEntropy":obs.mean_entropy,"greedyNonblankFrames":obs.greedy_nonblank_frames,
            "retainedLogMass":obs.retained_log_mass,"sequenceLogMargin":margin,"bestHypothesis":text(&best.tokens),
            "sharedSurvivingPrefix":text(&obs.shared_prefix),"finalHypothesis":if refusal.is_none(){Some(text(&best.tokens))}else{None},
            "abstention":refusal,"spans":spans,"spanAuthority":"best surviving acoustic alignment, not gold timing",
            "alternatives":obs.alternatives.iter().map(|a|json!({"text":text(&a.tokens),"logMass":a.log_mass})).collect::<Vec<_>>()});
        if refusal.is_none(){if let Some(projection)=super::source_acoustic_constituent_lattice::final_projection(best,&self.model.spec.vocabulary,phonetic,&self.model.spec.lexical_prior,&text(&best.tokens)){result["actualNativeFinalLexicalConstituents"]=projection;}}
        // Acceptance within one evaluated model is not a calibrated
        // comparison between input languages. A genuine narrow gate margin
        // with distinct surviving lexical text can justify checking other
        // independently selected same-source language models, not replacing
        // the accepted candidate or activating another recognizer globally.
        if refusal.is_none(){if let(Some(f),Some(g))=(&decision,&self.model.spec.confidence_gate){
            let distinct=obs.alternatives.iter().take(6).map(|a|text(&a.tokens)).filter(|t|!t.trim().is_empty()).collect::<std::collections::BTreeSet<_>>();
            let margin_distance=(f.sequence_margin-g.minimum_sequence_margin).max(0.);let entropy_distance=(g.maximum_mean_posterior_entropy-f.mean_posterior_entropy).max(0.);
            let near_margin=margin_distance<=(g.minimum_sequence_margin.abs()*0.20).max(0.10);let near_entropy=entropy_distance<=(g.maximum_mean_posterior_entropy*0.12).max(0.02);
            if distinct.len()>1&&(near_margin||near_entropy){result["actualConditionalSelectedLanguageReviewPriority"]=json!({"actualObservedDistinctSurvivingLexicalTextCount":distinct.len(),"actualAcceptedGateSequenceMarginDistance":margin_distance,"actualAcceptedGateEntropyDistance":entropy_distance,"actualSourceModelGateNotLanguageProbability":true,"actualPrimaryModelAcceptancePreserved":true,"conditionalAlternateReviewOnly":true});}
        }}
        if let Some(d)=best_decoded{result["sourceAcousticLexicalDecoding"]=d.evidence;result["acousticLabelUnit"]=json!("source-phonetic-or-grapheme");result["candidateEligible"]=json!(decision.is_some()&&lexical_refusal.is_none());}
        Ok(result)
    }
}
pub fn infer_pcm(model:&Model,pcm:&[i16],chunk:usize)->Result<Value,String>{infer_pcm_endpoint(model,pcm,chunk,false)}
pub fn infer_pcm_endpoint(model:&Model,pcm:&[i16],chunk:usize,truncated:bool)->Result<Value,String>{
    if !model.spec.audio_profile.is_original(){return Err("E_AUDIO_PROFILE: converted model requires exact source profile ingress".into());}
    infer_analysis(model,pcm,chunk,truncated)
}
pub fn infer_source_pcm(model:&Model,pcm:&[i16],chunk_frames:usize,truncated:bool)->Result<Value,String>{
    let profile=model.spec.audio_profile;
    if profile.is_original(){return infer_pcm_endpoint(model,pcm,chunk_frames,truncated);}
    let converted=source_profile::convert(profile,pcm,chunk_frames,truncated)?;
    let mut out=infer_analysis(model,&converted.pcm,2048,truncated)?;
    let clock=&converted.receipt.clock;
    if let Some(spans)=out["spans"].as_array_mut(){for span in spans{
        let start=span["startSample"].as_u64().ok_or("E_AUDIO_CLOCK: missing analysis start")?;
        let end=span["endSample"].as_u64().ok_or("E_AUDIO_CLOCK: missing analysis end")?;
        span["sourceClockExtent"]=clock.map(start,end)?;
    }}
    out["sourceConversion"]=serde_json::to_value(&converted.receipt).map_err(|e|e.to_string())?;
    out["conversionReceiptSha256"]=json!(converted.receipt.digest()?);
    out["audioProfile"]=json!(profile.id());Ok(out)
}
fn infer_analysis(model:&Model,pcm:&[i16],chunk:usize,truncated:bool)->Result<Value,String>{
    if pcm.is_empty()||pcm.len()>MAX_SAMPLES||chunk==0||chunk>MAX_SAMPLES{return Err("E_CTC_INPUT: bounded original PCM and chunks required".into());}
    let mut input=PcmStream::new(InputConfig{maximum_chunk_samples:chunk,..InputConfig::default()})?;
    let mut stream=Stream::new(model,0)?;let mut pos=0;
    for samples in pcm.chunks(chunk){for f in input.push_i16(pos,samples)?.frames{stream.push(&f)?;}pos+=samples.len()as u64;}
    for f in input.finish(truncated)?.frames{stream.push(&f)?;}stream.finish(truncated)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn balanced_emission_uses_exact_frozen_alignment_and_gradient(){
      let logits=vec![vec![3.1,-0.5,-0.1],vec![2.8,-0.2,0.2],vec![3.0,0.4,-0.3],vec![2.4,-0.1,0.5],vec![3.2,0.,0.]];
      let(_,mut g,_)=sequence::ctc_loss_gradient(&logits,&[1,2]).unwrap();let normal=logits.len()as f64;
      for row in &mut g{for d in row{*d/=normal;}}
      let(loss,gradient,stats)=alignment_balanced_emission(&logits,&g,normal).unwrap();
      assert!(loss>0.0&&loss.is_finite()&&stats["exactPosteriorHeldFixed"]==true);
      assert!(gradient.iter().all(|row|row.iter().sum::<f64>().abs()<1e-8));
      // Independently reconstruct the fixed E-step weighted distribution and
      // verify every analytic emission derivative with a held-posterior
      // central finite difference (the posterior is not re-inferred here).
      let bw=stats["blankClassWeight"].as_f64().unwrap();let nw=stats["nonblankClassWeight"].as_f64().unwrap();
      let q:Vec<Vec<f64>>=logits.iter().zip(&g).map(|(row,d)|{
        let lp=super::super::prefix_beam::log_probabilities(row).unwrap();let raw=lp.iter().zip(d).map(|(p,d)|(p.exp()-normal*d).max(0.)).collect::<Vec<_>>();let sum=raw.iter().sum::<f64>();
        raw.iter().enumerate().map(|(k,v)|v/sum*if k==0{bw}else{nw}).collect()
      }).collect();
      let objective=|x:&[Vec<f64>]|-x.iter().zip(&q).map(|(row,w)|{let lp=super::super::prefix_beam::log_probabilities(row).unwrap();lp.iter().zip(w).map(|(l,w)|l*w).sum::<f64>()}).sum::<f64>();
      for t in 0..logits.len(){for k in 0..logits[t].len(){let mut x=logits.clone();x[t][k]+=1e-5;let a=objective(&x);x[t][k]-=2e-5;let b=objective(&x);assert!(((a-b)/2e-5-gradient[t][k]).abs()<1e-6);}}
    }
    fn spec()->Spec{Spec{language:"en".into(),vocabulary:vec!["".into(),"a".into(),"b".into()],hidden:16,seed:123,beam_width:8,maximum_tokens:64,minimum_sequence_margin:0.1,encoder_profile:EncoderProfile::StaticLeakV1,audio_profile:Profile::Original16k,confidence_gate:None,lexical_prior:std::collections::BTreeMap::new()}}
    #[test]fn observed_context_offline_and_delayed_clock_match(){
        for n in 1..=11{
            let xs=(0..n).map(|t|(0..DIM).map(|k|(t*DIM+k)as f64/1000.).collect::<Vec<_>>()).collect::<Vec<_>>();
            let offline=observed_context_features(xs.clone(),2);
            let mut context=ObservedContextDelay::new(2);let mut actual=vec![];
            for(i,x)in xs.into_iter().enumerate(){
                context.push(ObservedContextFrame{feature:x,start:i as u64*320,end:if i+1==n{i as u64*320+177}else{(i as u64+1)*320},terminal:i+1==n,rms:0.2});
                while let Some(row)=context.next(false){actual.push(row);}
            }
            while let Some(row)=context.next(true){actual.push(row);}
            assert_eq!(actual.len(),offline.len());
            for(i,(input,source))in actual.iter().enumerate(){
                assert_eq!(input,&offline[i]);assert_eq!(source.start,i as u64*320);
                assert_eq!(source.terminal,i+1==n);assert_eq!(input.len(),5*(DIM+1));
                assert_eq!(input[3*(DIM+1)-1],1.0); // central observed frame
            }
            assert!(context.next(true).is_none());
        }
    }
    #[test]fn observed_context_native_gradient_finite_and_stream_chunk_invariant(){
        let mut profile=spec();profile.encoder_profile=EncoderProfile::ObservedContextLeakV4;
        let model=Model::new(profile).unwrap();
        let xs=(0..7).map(|t|(0..DIM).map(|k|((k+t*3)as f64*0.17).sin()*0.1).collect::<Vec<_>>()).collect::<Vec<_>>();
        let(loss,g,_)=model.gradient(xs,&[1,2]).unwrap();assert!(loss.is_finite()&&g.iter().all(|v|v.is_finite())&&g.len()==model.parameters().len());
        let pcm=(0..(320*8+173)).map(|k|((k as f64*0.15).sin()*12000.)as i16).collect::<Vec<_>>();
        let a=infer_pcm(&model,&pcm,71).unwrap();let b=infer_pcm(&model,&pcm,2048).unwrap();
        assert_eq!(a,b);assert_eq!(a["observedFrames"],9);assert_eq!(a["recognitionAcquired"],false);
    }
    #[test]fn historical_libri_aliases_cannot_hide_work_or_speaker(){
        let mut e=Evidence{id:"other-recording".into(),source_root:"openslr:12:original".into(),
            source_sha256:"a".repeat(64),pcm_sha256:"b".repeat(64),transcript_sha256:"c".repeat(64),
            speaker_id:"librispeech-speaker:1580".into(),source_group:"gutenberg:111".into(),
            permission_id:"metadata-only".into(),permitted_use:"fit".into(),kind:"human".into(),
            start_sample:0,end_sample:640,label_kind:"utterance_text".into()};
        assert!(permanent_exclusion(&e).unwrap_err().contains("permanently excluded"));
        e.speaker_id="226".into();e.source_group="gutenberg:108".into();
        assert!(permanent_exclusion(&e).unwrap_err().contains("permanently excluded"));
        e.source_group="librispeech-chapter:123".into();
        assert!(permanent_exclusion(&e).unwrap_err().contains("Gutenberg"));
        e.source_root="openslr/librispeech_asr@verified".into();e.source_group="gutenberg:111".into();
        assert!(permanent_exclusion(&e).is_ok());
    }
    #[test]fn multilingual_candidate_profiles_do_not_install_recognition(){
        for (language,symbols) in [("de",vec!["","ä","ß"]),("ja",vec!["","あ","日"])]{
            let mut profile=spec();profile.language=language.into();profile.vocabulary=symbols.into_iter().map(str::to_owned).collect();
            let model=Model::new(profile).unwrap();
            assert_eq!(model.spec.language,language);
            assert_eq!(model.training_updates,0);
            assert!(model.spec.confidence_gate.is_none());
        }
        let mut unknown=spec();unknown.language="und".into();assert!(Model::new(unknown).is_err());
    }
    #[test]fn recurrent_and_gate_gradient_matches_finite_difference(){
        let mut m=Model::new(spec()).unwrap();let xs:Vec<Vec<f64>>=(0..5).map(|t|(0..DIM).map(|i|((i+t*7)as f64*0.17).sin()*0.3).collect()).collect();
        let(_,g,_)=m.gradient(xs.clone(),&[1,1]).unwrap();let l=Layout::new(&m.spec);
        for i in [3,l.rec+5,l.bias+2,l.gate+4,l.out+8,l.out_bias+1]{
            let old=m.weights[i];m.weights[i]=old+1e-5;let a=m.gradient(xs.clone(),&[1,1]).unwrap().0;
            m.weights[i]=old-1e-5;let b=m.gradient(xs.clone(),&[1,1]).unwrap().0;m.weights[i]=old;
            assert!(((a-b)/2e-5-g[i]).abs()<1e-5,"parameter {i}");
        }
    }
    #[test]fn conditioned_gate_gradient_and_profile_identity(){
        let legacy=Model::new(spec()).unwrap();let mut profile=spec();profile.encoder_profile=EncoderProfile::InputConditionedLeakV1;
        let mut model=Model::new(profile).unwrap();let layout=Layout::new(&model.spec);let offset=layout.gate_input.unwrap();
        let xs:Vec<Vec<f64>>=(0..6).map(|t|(0..DIM).map(|i|((i+t*7)as f64*0.17).sin()*0.3).collect()).collect();
        let input=xs[0].clone();let prior=vec![0.12;layout.h];
        assert_eq!(legacy.step(input.clone(),prior.clone()).logits,model.step(input,prior).logits);
        assert_ne!(contract_for(&legacy.spec),contract_for(&model.spec));
        let (_,g,_)=model.gradient(xs.clone(),&[1,1]).unwrap();
        let i=(offset..layout.out).max_by(|a,b|g[*a].abs().total_cmp(&g[*b].abs())).unwrap();
        assert!(g[i].abs()>1e-8);
        let old=model.weights[i];model.weights[i]=old+1e-5;let a=model.gradient(xs.clone(),&[1,1]).unwrap().0;
        model.weights[i]=old-1e-5;let b=model.gradient(xs,&[1,1]).unwrap().0;model.weights[i]=old;
        assert!(((a-b)/2e-5-g[i]).abs()<1e-5);
        let pcm:Vec<i16>=(0..1301).map(|i|((i as f64*0.12).sin()*10000.0)as i16).collect();
        assert_eq!(infer_pcm(&model,&pcm,1301).unwrap(),infer_pcm(&model,&pcm,73).unwrap());
    }
    #[test]fn inference_is_chunk_invariant_with_non_silent_tail(){
        let m=Model::new(spec()).unwrap();
        let pcm:Vec<i16>=(0..1301).map(|i|((i as f64*0.12).sin()*10000.0)as i16).collect();
        let a=infer_pcm(&m,&pcm,1301).unwrap();let b=infer_pcm(&m,&pcm,73).unwrap();
        assert_eq!(a,b);assert_eq!(a["observedFrames"],5);
        for span in a["spans"].as_array().unwrap(){assert!(span["endSample"].as_u64().unwrap()<=1301);}
        assert_eq!(a["recognitionAcquired"],false);
    }
    #[test]fn plan_extension_preserves_encoder_rows_moments_and_clocks(){
        let mut model=Model::new(spec()).unwrap();
        let l=Layout::new(&model.spec);
        let e=Evidence{id:"fixture".into(),source_root:"fixture-original".into(),source_sha256:"a".repeat(64),pcm_sha256:"b".repeat(64),
            transcript_sha256:"c".repeat(64),speaker_id:"speaker".into(),source_group:"work".into(),permission_id:"grant".into(),
            permitted_use:"fit".into(),kind:"synthetic_engineering".into(),start_sample:0,end_sample:320,label_kind:"utterance_text".into()};
        let mut evidence=BTreeMap::new();evidence.insert(e.id.clone(),e);
        model.evidence_sha256=digest(&evidence).unwrap();model.training_updates=10;
        let trainer=Trainer::resume(model,evidence,10,10,"d".repeat(64),"e".repeat(64),vec![0.01;l.n],vec![0.02;l.n]).unwrap();
        let mut expanded=trainer.model.spec.clone();expanded.vocabulary=vec!["".into(),"é".into(),"b".into(),"a".into()];
        let (next,receipt)=trainer.extend_plan(expanded,"f".repeat(64),"e".repeat(64)).unwrap();
        let n=Layout::new(&next.model.spec);
        assert_eq!(next.model.parameters()[..n.out],trainer.model.parameters()[..l.out]);
        assert_eq!(next.output_birth(),&[0,10,0,0]);assert_eq!(next.updates,10);assert_eq!(next.plan_start_updates,10);
        let old=trainer.model.step(vec![0.2;DIM],vec![0.0;l.h]);let new=next.model.step(vec![0.2;DIM],vec![0.0;n.h]);
        assert_eq!(old.logits[0],new.logits[0]);assert_eq!(old.logits[1],new.logits[3]);assert_eq!(old.logits[2],new.logits[2]);
        assert_eq!(next.first[n.out+3*n.h],trainer.first[l.out+l.h]);assert_eq!(next.first[n.out+n.h],0.0);
        assert_eq!(receipt["recognitionAcquired"],false);
        assert!(trainer.extend_plan(next.model.spec.clone(),"f".repeat(64),"a".repeat(64)).is_err());
    }
    #[test]fn cancelled_stream_cannot_finish(){
        let m=Model::new(spec()).unwrap();let mut s=Stream::new(&m,0).unwrap();
        s.cancel();assert!(s.finish(false).is_err());assert!(s.observation().alternatives.is_empty());
    }
}
