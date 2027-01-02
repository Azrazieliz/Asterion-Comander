//! Native utterance-supervised acoustic fitting, with no imported weights.
//!
//! The CTC objective sums legal monotonic blank/repeat paths; utterance text is
//! never spread uniformly across frames. See Graves et al., ICML 2006,
//! https://www.cs.utoronto.ca/~graves/icml_2006.pdf . This implementation, its
//! small causal context network and optimizer are original native source.
//! A candidate remains development-only, irrespective of its training loss.
use super::{decoder::{CtcDecoder,DecoderConfig,DecoderLanguage,DecodedHypothesis,HypothesisState},
    input::{AudioFrame,InputConfig,PcmStream},recognition::{AcousticFeatures,SpectralConfig,SpectralFrontend},
    scorer::{self,Binding,BANDS,FRAME_SAMPLES}};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::BTreeSet;

pub const SCHEMA:&str="asterion.control.acoustic-ctc-sequence/1";
pub const MECHANISM:&str="asterion.native.causal-context-tanh-ctc/1";
pub const MAX_SAMPLES:usize=480_000;
const MAX_FRAMES:usize=MAX_SAMPLES/FRAME_SAMPLES;
const HIDDEN:usize=32;
const CONTEXT:usize=7;
const INPUTS:usize=BANDS*CONTEXT;
const MAX_VOCABULARY:usize=96;
const MAX_RECORDINGS:usize=96;
const SEED:u64=0x4153544552494f4e;
const MIN_MARGIN:f64=0.05;
const MIN_MEAN_POSTERIOR:f64=0.55;

fn digest<T:Serialize>(v:&T)->Result<String,String>{Ok(scorer::sha256(&serde_json::to_vec(v).map_err(|e|e.to_string())?))}
fn hash(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn id(s:&str)->bool{!s.trim().is_empty()&&s.len()<=1024&&!s.chars().any(char::is_control)}
fn vocabulary(v:&[String])->Result<(),String>{
    if !(2..=MAX_VOCABULARY).contains(&v.len())||!v[0].is_empty()
        ||v.iter().skip(1).any(|s|s.chars().count()!=1||s.chars().any(char::is_control))
        ||v.iter().collect::<BTreeSet<_>>().len()!=v.len(){
        return Err("E_CTC_VOCABULARY: unique scalar inventory and empty blank required".into());
    }Ok(())
}
pub fn contract()->Value{json!({"schema":"asterion.control.ctc-sequence-fit/1",
    "frontend":scorer::frontend_contract(),"mechanism":MECHANISM,"hidden":HIDDEN,
    "contextFrames":CONTEXT,"context":"causal-current-and-six-preceding-frames",
    "contextStart":"repeat-first-observed-feature-only","featureTransform":"clamp((logMel+20)/10,-3,3)",
    "output":"unicode-scalar-ctc-softmax","alignment":"log-domain-forward-backward-no-external-frame-labels",
    "optimizer":"adam-bias-corrected-betas-0.9-0.999-epsilon-1e-8-global-gradient-clip-5",
    "gradientReduction":"sum-over-paths-divide-by-observed-frames","seed":SEED,
    "tailPolicy":"no-padding; accept-only-subframe-with-rms<=0.003-and-peak<=0.01",
    "minimumLogitMargin":MIN_MARGIN,"minimumMeanMaximumPosterior":MIN_MEAN_POSTERIOR,
    "thresholdStatus":"engineering-not-empirically-calibrated","maximumSamples":MAX_SAMPLES})}

#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct Evidence{
    pub id:String,pub source_root:String,pub source_sha256:String,pub pcm_sha256:String,
    pub transcript_sha256:String,pub speaker_id:String,pub source_group:String,
    pub permission_id:String,pub permitted_use:String,pub kind:String,
    pub start_sample:u64,pub end_sample:u64,pub label_kind:String,
}
impl Evidence{
    pub fn validate(&self,use_:&str)->Result<(),String>{
        if [&self.id,&self.source_root,&self.speaker_id,&self.source_group,&self.permission_id].iter().any(|s|!id(s))
            ||[&self.source_sha256,&self.pcm_sha256,&self.transcript_sha256].iter().any(|s|!hash(s))
            ||self.permitted_use!=use_||!["human","synthetic_engineering"].contains(&self.kind.as_str())
            ||self.label_kind!="utterance_text"||self.end_sample<=self.start_sample
            ||self.end_sample-self.start_sample>MAX_SAMPLES as u64{
            return Err("E_CTC_EVIDENCE: exact authorized utterance, original extent, source, speaker and hashes required".into());
        }Ok(())
    }
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct Artifact{
    pub schema:String,pub mechanism:String,pub language:String,pub frontend:Value,
    pub frontend_sha256:String,pub fitting_contract:Value,pub fitting_contract_sha256:String,
    pub vocabulary:Vec<String>,pub vocabulary_sha256:String,pub evidence:Vec<Evidence>,pub evidence_sha256:String,
    pub weights:Vec<f64>,pub first_moment:Vec<f64>,pub second_moment:Vec<f64>,pub updates:u64,
    pub state:String,pub last_loss:f64,
}
fn parameter_count(classes:usize)->usize{HIDDEN*INPUTS+HIDDEN+classes*HIDDEN+classes}
impl Artifact{
    pub fn from_binding(b:&Binding)->Result<Self,String>{
        if b.purpose!="development_evaluation"{return Err("E_UNQUALIFIED: sequence candidates cannot activate recognition".into());}
        if b.artifact_json.len()>scorer::MAX_ARTIFACT_BYTES||!hash(&b.artifact_sha256)
            ||scorer::sha256(b.artifact_json.as_bytes())!=b.artifact_sha256{return Err("E_ACOUSTIC_HASH: exact bounded sequence artifact pin required".into());}
        let a:Self=serde_json::from_str(&b.artifact_json).map_err(|e|format!("E_CTC_ARTIFACT: {e}"))?;a.validate()?;Ok(a)
    }
    pub fn validate(&self)->Result<(),String>{
        vocabulary(&self.vocabulary)?;
        if self.schema!=SCHEMA||self.mechanism!=MECHANISM||!["en","fr"].contains(&self.language.as_str())
            ||self.frontend!=scorer::frontend_contract()||self.frontend_sha256!=scorer::frontend_sha256()
            ||self.fitting_contract!=contract()||self.fitting_contract_sha256!=digest(&contract())?
            ||self.vocabulary_sha256!=digest(&self.vocabulary)?||self.evidence_sha256!=digest(&self.evidence)?{
            return Err("E_CTC_PROFILE: model, feature semantics, score clock, label inventory or evidence binding changed".into());
        }
        let n=parameter_count(self.vocabulary.len());
        if self.weights.len()!=n||self.first_moment.len()!=n||self.second_moment.len()!=n
            ||self.weights.iter().chain(&self.first_moment).any(|x|!x.is_finite()||x.abs()>1e4)
            ||self.second_moment.iter().any(|x|!x.is_finite()||*x<0.0||*x>1e8)
            ||self.updates==0||self.updates>1_000_000||self.state!="fitted_unaccepted"
            ||!self.last_loss.is_finite()||self.last_loss<0.0||self.last_loss>1e8
            ||self.evidence.is_empty()||self.evidence.len()>MAX_RECORDINGS{
            return Err("E_CTC_PARAMETERS: bounded finite learned and optimizer state required".into());
        }
        let mut ids=BTreeSet::new();
        for(i,e)in self.evidence.iter().enumerate(){e.validate("fit")?;
            if !ids.insert(&e.id)||e.kind!=self.evidence[0].kind{return Err("E_CTC_EVIDENCE: duplicate or mixed provenance".into());}
            if self.evidence[..i].iter().any(|p|e.pcm_sha256==p.pcm_sha256||(e.source_sha256==p.source_sha256
                &&e.start_sample<p.end_sample&&p.start_sample<e.end_sample)){
                return Err("E_CTC_EVIDENCE: duplicate PCM or overlapping originals".into());
            }
        }Ok(())
    }
    pub fn ensure_independent(&self,e:&Evidence)->Result<(),String>{
        e.validate("evaluation")?;
        if e.kind!=self.evidence[0].kind||self.evidence.iter().any(|p|p.source_root==e.source_root||p.source_sha256==e.source_sha256
            ||p.pcm_sha256==e.pcm_sha256||p.source_group==e.source_group||p.speaker_id==e.speaker_id){
            return Err("E_EVIDENCE_LEAKAGE: original sources, source works, speakers and evidence kinds must be independent".into());
        }Ok(())
    }
    pub fn json(&self)->Result<String,String>{let s=serde_json::to_string(self).map_err(|e|e.to_string())?;
        if s.len()>scorer::MAX_ARTIFACT_BYTES{return Err("E_RESOURCE: sequence artifact exceeds 512 KiB".into());}Ok(s)}
    fn new(language:&str,v:Vec<String>)->Result<Self,String>{
        vocabulary(&v)?;if !["en","fr"].contains(&language){return Err("E_CTC_PROFILE: explicit en or fr required".into());}
        let mut seed=SEED;let mut rand=||{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;(seed>>11)as f64/((1u64<<53)as f64)*2.0-1.0};
        let n=parameter_count(v.len());let mut weights=vec![0.0;n];
        for x in &mut weights[..HIDDEN*INPUTS]{*x=rand()*(6.0/(INPUTS+HIDDEN)as f64).sqrt();}
        let start=HIDDEN*INPUTS+HIDDEN;
        for x in &mut weights[start..start+v.len()*HIDDEN]{*x=rand()*(6.0/(HIDDEN+v.len())as f64).sqrt();}
        // A fixed initialization, not an acquired prior or a supplied alignment.
        weights[start+v.len()*HIDDEN]=-1.0;
        Ok(Self{schema:SCHEMA.into(),mechanism:MECHANISM.into(),language:language.into(),frontend:scorer::frontend_contract(),
            frontend_sha256:scorer::frontend_sha256(),fitting_contract:contract(),fitting_contract_sha256:digest(&contract())?,
            vocabulary_sha256:digest(&v)?,vocabulary:v,evidence:vec![],evidence_sha256:digest(&Vec::<Evidence>::new())?,
            weights,first_moment:vec![0.0;n],second_moment:vec![0.0;n],updates:0,state:"fitted_unaccepted".into(),last_loss:0.0})
    }
}

fn log_add(a:f64,b:f64)->f64{if a==f64::NEG_INFINITY{return b;}if b==f64::NEG_INFINITY{return a;}
    let m=a.max(b);m+((a-m).exp()+(b-m).exp()).ln()}
fn log_softmax(row:&[f64])->Vec<f64>{let m=row.iter().copied().fold(f64::NEG_INFINITY,f64::max);
    let z=row.iter().map(|x|(x-m).exp()).sum::<f64>().ln()+m;row.iter().map(|x|x-z).collect()}

/// Compact row of states which can occur on a complete monotonic CTC
/// path at this observed frame. Outside the row has exactly zero log mass.
struct CtcBand{start:usize,values:Vec<f64>}
impl CtcBand{
    fn new((start,end):(usize,usize))->Result<Self,String>{
        let mut values=Vec::new();values.try_reserve_exact(end-start).map_err(|_|"E_RESOURCE: native CTC reachable band allocation")?;
        values.resize(end-start,f64::NEG_INFINITY);Ok(Self{start,values})
    }
    fn get(&self,state:usize)->f64{state.checked_sub(self.start).and_then(|i|self.values.get(i)).copied().unwrap_or(f64::NEG_INFINITY)}
    fn set(&mut self,state:usize,value:f64){self.values[state-self.start]=value}
}
/// The exact minimum prefix/suffix transition counts bound legal complete
/// paths before any acoustic score is inspected. Repeated labels have the
/// original no-skip rule, and the original start/final alternatives remain.
fn ctc_reachable_bands(labels:&[usize],frames:usize)->Result<Vec<(usize,usize)>,String>{
    let s=labels.len();let mut prefix=vec![0usize;s];let mut suffix=vec![0usize;s];
    for j in 2..s{
        let skip=labels[j]!=0&&labels[j]!=labels[j-2];
        prefix[j]=1+if skip{prefix[j-1].min(prefix[j-2])}else{prefix[j-1]};
    }
    for j in (0..s-2).rev(){
        let skip=labels[j+2]!=0&&labels[j+2]!=labels[j];
        suffix[j]=1+if skip{suffix[j+1].min(suffix[j+2])}else{suffix[j+1]};
    }
    let mut bands=Vec::with_capacity(frames);
    for t in 0..frames{
        let lo=suffix.partition_point(|&d|d>frames-1-t);let hi=prefix.partition_point(|&d|d<=t);
        if lo>=hi{return Err("E_CTC_ALIGNMENT: no complete reachable band on observed clock".into());}
        bands.push((lo,hi));
    }Ok(bands)
}
/// Loss and d(loss)/d(logits), summing every legal complete CTC path.
/// Forward scores retain only reachable state bands; the backward pass needs
/// the next band only. No alignment, label, posterior or time is pruned by
/// likelihood. Out-of-band states cannot occur on a legal full path.
pub fn ctc_loss_gradient(logits:&[Vec<f64>],target:&[usize])->Result<(f64,Vec<Vec<f64>>,Value),String>{
    let t=logits.len();let c=logits.first().map_or(0,Vec::len);
    if t==0||t>MAX_FRAMES||c<2||c>MAX_VOCABULARY||target.is_empty()||target.len()>1024
        ||logits.iter().any(|v|v.len()!=c||v.iter().any(|x|!x.is_finite()||x.abs()>1e6))
        ||target.iter().any(|k|*k==0||*k>=c){return Err("E_CTC_ALIGNMENT: bounded finite logits and nonblank utterance symbols required".into());}
    let minimum=target.len()+target.windows(2).filter(|p|p[0]==p[1]).count();
    if minimum>t{return Err("E_CTC_ALIGNMENT: no legal path fits utterance and repeated labels on observed clock".into());}
    let mut labels=vec![0];for k in target{labels.push(*k);labels.push(0);}let s=labels.len();
    let bands=ctc_reachable_bands(&labels,t)?;
    let cells=bands.iter().try_fold(0usize,|sum,(lo,hi)|sum.checked_add(hi-lo)).ok_or("E_RESOURCE: CTC state-time extent overflow")?;
    let width=bands.iter().map(|(lo,hi)|hi-lo).max().unwrap_or(0);
    // Forward scores plus two rolling backward rows, emission/gradient
    // buffers and per-frame Vec/diagnostic extents; no fixed lattice ceiling.
    let extent=cells.checked_add(width.checked_mul(2).ok_or("E_RESOURCE: CTC row extent")?)
        .and_then(|v|v.checked_add(t.checked_mul(c)?.checked_mul(3)?))
        .and_then(|v|v.checked_add(t.checked_mul(24)?)).ok_or("E_RESOURCE: CTC working set extent overflow")?;
    super::resource_admission::require(super::resource_admission::bytes(extent,1)?,"reachable CTC alignment working set")?;
    let lp:Vec<Vec<f64>>=logits.iter().map(|x|log_softmax(x)).collect();
    let mut alpha=Vec::with_capacity(t);
    for i in 0..t{
        let(lo,hi)=bands[i];let mut row=CtcBand::new((lo,hi))?;
        for j in lo..hi{
            if i==0{if j<2{row.set(j,lp[0][labels[j]]);}continue;}
            let prev:&CtcBand=&alpha[i-1];let mut p=prev.get(j);
            if j>0{p=log_add(p,prev.get(j-1));}
            if j>1&&labels[j]!=0&&labels[j]!=labels[j-2]{p=log_add(p,prev.get(j-2));}
            row.set(j,p+lp[i][labels[j]]);
        }alpha.push(row);
    }
    let z=log_add(alpha[t-1].get(s-1),alpha[t-1].get(s-2));
    if !z.is_finite(){return Err("E_CTC_ALIGNMENT: utterance has zero finite path support".into());}
    let mut grad=vec![vec![0.0;c];t];let mut frame_entropy=vec![0.0;t];let mut peaks=vec![0.0_f64;target.len()];let mut residual=0.0_f64;
    let mut next:Option<CtcBand>=None;
    for i in (0..t).rev(){
        let(lo,hi)=bands[i];let mut beta=CtcBand::new((lo,hi))?;
        for j in lo..hi{
            if let Some(after)=&next{
                let mut p=after.get(j)+lp[i+1][labels[j]];
                if j+1<s{p=log_add(p,after.get(j+1)+lp[i+1][labels[j+1]]);}
                if j+2<s&&labels[j+2]!=0&&labels[j+2]!=labels[j]{p=log_add(p,after.get(j+2)+lp[i+1][labels[j+2]]);}
                beta.set(j,p);
            }else if j==s-1||j==s-2{beta.set(j,0.0);}
        }
        let mut total=0.0;for k in 0..c{grad[i][k]=lp[i][k].exp();}
        for j in lo..hi{
            let p=(alpha[i].get(j)+beta.get(j)-z).exp();grad[i][labels[j]]-=p;total+=p;
            if p>0.0{frame_entropy[i]-=p*p.ln();}if j%2==1{peaks[j/2]=peaks[j/2].max(p);}
        }
        residual=residual.max((total-1.0).abs());next=Some(beta);
    }
    if residual>1e-6||grad.iter().flatten().any(|x|!x.is_finite()){return Err("E_CTC_NUMERICS: posterior mass failed normalization".into());}
    let entropy=frame_entropy.into_iter().sum::<f64>();
    Ok(((-z).max(0.0),grad,json!({"method":"native-log-domain-forward-backward","frames":t,"states":s,
        "targetSymbols":target.len(),"legalMinimumFrames":minimum,"maximumPosteriorMassResidual":residual,
        "minimumTargetStatePosteriorPeak":peaks.into_iter().fold(1.0,f64::min),
        "meanStatePosteriorEntropy":entropy/t as f64,"actualReachableForwardCells":cells,
        "actualPeakReachableRowStates":width,"actualBackwardRowsRetained":2usize.min(t),
        "goldTimingAvailable":false,"uniformFrameLabelsUsed":false})))
}

fn inputs(features:&[Vec<f64>],t:usize)->Vec<f64>{
    let mut x=Vec::with_capacity(INPUTS);for back in 0..CONTEXT{for value in &features[t.saturating_sub(back)]{
        x.push(((value+20.0)/10.0).clamp(-3.0,3.0));}}x
}
fn forward(w:&[f64],x:&[f64],classes:usize)->(Vec<f64>,Vec<f64>){
    let mut h=vec![0.0;HIDDEN];let hb=HIDDEN*INPUTS;let ow=hb+HIDDEN;let ob=ow+classes*HIDDEN;
    for j in 0..HIDDEN{h[j]=(w[hb+j]+w[j*INPUTS..(j+1)*INPUTS].iter().zip(x).map(|(a,b)|a*b).sum::<f64>()).tanh();}
    let logits=(0..classes).map(|k|w[ob+k]+w[ow+k*HIDDEN..ow+(k+1)*HIDDEN].iter().zip(&h).map(|(a,b)|a*b).sum::<f64>()).collect();(h,logits)
}
fn silent_tail(frame:&AudioFrame)->bool{!frame.complete&&!frame.samples.is_empty()&&frame.samples.len()<FRAME_SAMPLES
    &&frame.end_sample.checked_sub(frame.start_sample)==Some(frame.samples.len()as u64)
    &&frame.samples.iter().all(|x|x.is_finite())&&frame.rms<=0.003&&frame.peak<=0.01&&frame.clipped_samples==0}

#[derive(Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct Recording{pub evidence:Evidence,pub pcm:Vec<i16>,pub transcript:String}
pub fn fit(previous:Option<Artifact>,language:&str,v:Vec<String>,r:Recording,steps:usize,rate:f64)->Result<(Artifact,Value),String>{
    r.evidence.validate("fit")?;vocabulary(&v)?;
    if r.pcm.len()<FRAME_SAMPLES||r.pcm.len()>MAX_SAMPLES||r.evidence.end_sample-r.evidence.start_sample!=r.pcm.len()as u64
        ||scorer::pcm_sha256(&r.pcm)!=r.evidence.pcm_sha256||scorer::sha256(r.transcript.as_bytes())!=r.evidence.transcript_sha256{
        return Err("E_CTC_HASH: exact original PCM and whole utterance text pins required".into());}
    if !(1..=16).contains(&steps)||!rate.is_finite()||!(0.0001..=0.03).contains(&rate){return Err("E_RESOURCE: 1..16 fit steps and bounded learning rate required".into());}
    let target:Vec<usize>=r.transcript.chars().map(|ch|v.iter().position(|s|s==&ch.to_string()).filter(|k|*k>0)
        .ok_or("E_CTC_VOCABULARY: transcript contains a symbol absent from fit-only vocabulary".to_string())).collect::<Result<_,_>>()?;
    if target.is_empty()||target.len()>1024{return Err("E_CTC_ALIGNMENT: bounded nonempty utterance required".into());}
    let mut model=match previous{Some(a)=>{a.validate()?;if a.language!=language||a.vocabulary!=v{return Err("E_CTC_PROFILE: incremental fit cannot change language or vocabulary".into());}a},None=>Artifact::new(language,v)?};
    if let Some(old)=model.evidence.iter().find(|e|e.id==r.evidence.id){
        if digest(old)?!=digest(&r.evidence)?{return Err("E_CTC_EVIDENCE: replayed fit evidence changed".into());}
    }else{
        if model.evidence.len()>=MAX_RECORDINGS||model.evidence.first().is_some_and(|e|e.kind!=r.evidence.kind)
            ||model.evidence.iter().any(|e|e.pcm_sha256==r.evidence.pcm_sha256||(e.source_sha256==r.evidence.source_sha256
                &&e.start_sample<r.evidence.end_sample&&r.evidence.start_sample<e.end_sample)){
            return Err("E_CTC_EVIDENCE: duplicate, overlapping, mixed or excessive fit sources".into());}
        model.evidence.push(r.evidence.clone());
    }
    model.evidence_sha256=digest(&model.evidence)?;
    let mut stream=PcmStream::new(InputConfig{maximum_chunk_samples:MAX_SAMPLES,..InputConfig::default()})?;
    let frontend=SpectralFrontend::new(SpectralConfig::default())?;
    let batch=stream.push_i16(0,&r.pcm)?;let mut features=Vec::with_capacity(batch.frames.len());
    for f in batch.frames{if f.clipped_samples>0{return Err("E_CTC_INPUT: clipped fitting audio refused".into());}features.push(frontend.extract(&f)?.log_mel);}
    let tail=stream.finish(false)?;
    for f in &tail.frames{if !silent_tail(f){return Err("E_CTC_TAIL: final incomplete frame contains unsupported unscored activity".into());}}
    let xs:Vec<Vec<f64>>=(0..features.len()).map(|t|inputs(&features,t)).collect();let classes=model.vocabulary.len();
    let hb=HIDDEN*INPUTS;let ow=hb+HIDDEN;let ob=ow+classes*HIDDEN;
    let mut losses=Vec::new();let mut alignment=Value::Null;
    for _ in 0..steps{
        let activations:Vec<(Vec<f64>,Vec<f64>)>=xs.iter().map(|x|forward(&model.weights,x,classes)).collect();
        let logits:Vec<Vec<f64>>=activations.iter().map(|(_,l)|l.clone()).collect();
        let(loss,dlogits,proof)=ctc_loss_gradient(&logits,&target)?;alignment=proof;losses.push(loss);
        let mut gradient=vec![0.0;model.weights.len()];
        for(t,(hidden,_))in activations.iter().enumerate(){let mut dh=[0.0;HIDDEN];
            for k in 0..classes{let g=dlogits[t][k]/xs.len()as f64;gradient[ob+k]+=g;
                for j in 0..HIDDEN{gradient[ow+k*HIDDEN+j]+=g*hidden[j];dh[j]+=g*model.weights[ow+k*HIDDEN+j];}}
            for j in 0..HIDDEN{let g=dh[j]*(1.0-hidden[j]*hidden[j]);gradient[hb+j]+=g;
                for d in 0..INPUTS{gradient[j*INPUTS+d]+=g*xs[t][d];}}
        }
        let norm=gradient.iter().map(|x|x*x).sum::<f64>().sqrt();let clip=if norm>5.0{5.0/norm}else{1.0};
        model.updates=model.updates.checked_add(1).filter(|n|*n<=1_000_000).ok_or("E_RESOURCE: fit update extent exceeded")?;
        let b1=1.0-0.9_f64.powf(model.updates as f64);let b2=1.0-0.999_f64.powf(model.updates as f64);
        for(i,g)in gradient.iter().enumerate(){let g=g*clip;model.first_moment[i]=0.9*model.first_moment[i]+0.1*g;
            model.second_moment[i]=0.999*model.second_moment[i]+0.001*g*g;
            model.weights[i]-=rate*(model.first_moment[i]/b1)/((model.second_moment[i]/b2).sqrt()+1e-8);}
        model.last_loss=loss;
    }
    model.validate()?;model.json()?;
    Ok((model,json!({"lossBeforeEachUpdate":losses,"alignmentPosterior":alignment,"completeFrames":features.len(),
        "verifiedSilentTailSamples":r.pcm.len()%FRAME_SAMPLES,"referenceSuppliedToRecognition":false,
        "fitTranscriptSha256":r.evidence.transcript_sha256,"recognitionAcquired":false})))
}
pub fn fit_request(q:&Value)->Result<Value,String>{
    #[derive(Deserialize)]#[serde(deny_unknown_fields,rename_all="camelCase")]
    struct Request{language:String,vocabulary:Vec<String>,recording:Recording,prior:Option<Binding>,steps:usize,learning_rate:f64}
    let r:Request=serde_json::from_value(q.get("fit").ok_or("E_TYPE: sequence fit required")?.clone()).map_err(|e|format!("E_CTC_FIT: {e}"))?;
    let prior=r.prior.as_ref().map(Artifact::from_binding).transpose()?;
    let(model,receipt)=fit(prior,&r.language,r.vocabulary,r.recording,r.steps,r.learning_rate)?;let text=model.json()?;
    Ok(json!({"artifactJson":text,"artifactSha256":scorer::sha256(text.as_bytes()),"state":model.state,
        "fitSources":model.evidence.len(),"updates":model.updates,"fit":receipt,"recognitionAcquired":false}))
}

pub struct Scorer{
    model:Artifact,artifact_sha256:String,decoder:Option<CtcDecoder>,history:Vec<Vec<f64>>,
    expected:Option<u64>,frames:u64,activity:bool,posterior_total:f64,failure:Option<&'static str>,
    finished:bool,silent_tail_samples:usize,
}
impl Scorer{
    pub fn from_binding(b:&Binding,language:&str,rate:u32,frame:usize)->Result<Self,String>{
        let model=Artifact::from_binding(b)?;
        if model.language!=language||rate!=16000||frame!=FRAME_SAMPLES{return Err("E_CTC_PROFILE: exact declared language, original PCM and 320-sample score clock required".into());}
        Ok(Self{model,artifact_sha256:b.artifact_sha256.clone(),decoder:None,history:vec![],expected:None,frames:0,
            activity:false,posterior_total:0.0,failure:None,finished:false,silent_tail_samples:0})
    }
    pub fn invalidate(&mut self,reason:&'static str){self.failure=Some(reason);if let Some(d)=&mut self.decoder{d.cancel();}}
    pub fn observe(&mut self,f:&AudioFrame,x:&AcousticFeatures)->Result<(),String>{
        if self.finished{return Err("E_CTC_CLOSED: finalized acoustic sequence".into());}if self.failure.is_some(){return Ok(());}
        if !f.complete||!x.complete||f.samples.len()!=FRAME_SAMPLES||x.log_mel.len()!=BANDS||x.fft_size!=512
            ||x.start_sample!=f.start_sample||x.end_sample!=f.end_sample||f.end_sample.checked_sub(f.start_sample)!=Some(FRAME_SAMPLES as u64)
            ||x.log_mel.iter().any(|x|!x.is_finite())||self.expected.is_some_and(|s|s!=f.start_sample)
            ||self.silent_tail_samples>0{self.invalidate("incompatible_or_discontinuous_frame");return Ok(());}
        if self.frames>=MAX_FRAMES as u64{self.invalidate("scoring_frame_limit");return Ok(());}
        if f.clipped_samples>0{self.invalidate("clipped_input");return Ok(());}
        if self.decoder.is_none(){self.decoder=Some(CtcDecoder::new(self.model.vocabulary.clone(),DecoderConfig{
            start_sample:f.start_sample,minimum_margin:MIN_MARGIN,maximum_frames:MAX_FRAMES,
            language:if self.model.language=="en"{DecoderLanguage::English}else{DecoderLanguage::French},..DecoderConfig::default()})?);}
        self.history.push(x.log_mel.clone());if self.history.len()>CONTEXT{self.history.remove(0);}
        let input=inputs(&self.history,self.history.len()-1);let(_,logits)=forward(&self.model.weights,&input,self.model.vocabulary.len());
        self.posterior_total+=log_softmax(&logits).into_iter().map(f64::exp).fold(0.0,f64::max);
        self.decoder.as_mut().unwrap().push(self.frames,&[logits])?;self.activity|=f.candidate_activity;
        self.expected=Some(f.end_sample);self.frames+=1;Ok(())
    }
    pub fn observe_tail(&mut self,f:&AudioFrame){
        if self.failure.is_some(){return;}
        if self.finished||self.silent_tail_samples>0||self.expected!=Some(f.start_sample)||!silent_tail(f){self.invalidate("unsupported_unscored_tail");}
        else{self.silent_tail_samples=f.samples.len();self.expected=Some(f.end_sample);}
    }
    pub fn finish(&mut self,truncated:bool)->Result<(),String>{
        if self.finished{return Err("E_CTC_CLOSED: already finished".into());}
        if self.failure.is_none(){
            if truncated{self.invalidate("truncated_input");}else if !self.activity{self.invalidate("no_acoustic_activity");}
            else if self.frames==0||self.posterior_total/(self.frames as f64)<MIN_MEAN_POSTERIOR{self.invalidate("low_acoustic_support");}
            else if self.candidate().is_some_and(|h|h.uncertain_frames>0){self.invalidate("ambiguous_acoustics");}
            else if self.candidate().is_none_or(|h|h.text.is_empty()){self.invalidate("no_nonblank_symbols");}
        }
        if self.failure.is_none(){self.decoder.as_mut().ok_or("E_CTC_STATE: no observed frames")?.finish(false)?;}self.finished=true;Ok(())
    }
    pub fn candidate(&self)->Option<DecodedHypothesis>{self.decoder.as_ref().map(CtcDecoder::hypothesis)}
    pub fn receipt(&self)->Value{let h=self.candidate();
        json!({"schema":"asterion.control.acoustic-candidate/1","modelSchema":SCHEMA,"artifactSha256":self.artifact_sha256,
            "frontendSha256":self.model.frontend_sha256,"vocabularySha256":self.model.vocabulary_sha256,
            "evidenceSha256":self.model.evidence_sha256,"language":self.model.language,"sampleRate":16000,"samplesPerFrame":320,
            "observedFrames":self.frames,"verifiedSilentTailSamples":self.silent_tail_samples,
            "uncertainFrames":h.as_ref().map_or(0,|h|h.uncertain_frames),
            "meanMaximumPosterior":if self.frames>0{Some(self.posterior_total/self.frames as f64)}else{None},
            "partialHypothesis":h.as_ref().filter(|_|self.failure.is_none()).map(|h|&h.text),
            "finalHypothesis":h.as_ref().filter(|h|h.state==HypothesisState::Final&&self.failure.is_none()).and_then(|h|h.final_text.as_ref()),
            "spans":h.as_ref().map(|h|h.spans.iter().map(|s|json!({"token":s.token,"startSample":s.start_sample,"endSample":s.end_sample,
                "minimumMargin":s.minimum_margin,"stable":s.stable})).collect::<Vec<_>>()).unwrap_or_default(),
            "abstention":self.failure,"finished":self.finished,"purpose":"development_evaluation","recognitionAcquired":false,
            "evidenceKind":self.model.evidence[0].kind,"empiricalAcceptance":"pending_independent_human_evaluation","confidenceCalibrated":false})}
}
