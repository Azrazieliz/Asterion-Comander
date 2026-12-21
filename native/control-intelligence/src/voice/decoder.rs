//! Incremental CTC best-path decoding for acquired native acoustic mechanisms.
//!
//! WP09 vocal operators already use blank/repeat phonetic alignment. This component
//! implements the online decoding algorithm, NOT the missing acoustic score producer.
//! Scores and vocabulary must come from an authorized pinned mechanism at the host
//! integration boundary. Calling this with hand-authored logits is a decoder test,
//! never evidence that PCM was recognized. No language prior inserts absent words.
use std::collections::BTreeSet;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DecoderLanguage { English, French, Undetermined }
#[derive(Clone,Debug)]
pub struct DecoderConfig {
    pub blank:usize,
    pub sample_rate:u32,
    pub samples_per_frame:u32,
    pub start_sample:u64,
    pub minimum_margin:f64,
    pub maximum_frames:usize,
    pub maximum_tokens:usize,
    pub maximum_chunk_frames:usize,
    /// A declared acoustic inventory choice; this is NOT automatic language detection.
    pub language:DecoderLanguage,
}
impl Default for DecoderConfig {
    fn default()->Self {Self{blank:0,sample_rate:16_000,samples_per_frame:320,start_sample:0,
        minimum_margin:0.5,maximum_frames:3000,maximum_tokens:4096,maximum_chunk_frames:256,
        language:DecoderLanguage::Undetermined}}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum HypothesisState { Partial, Final, Uncertain, Truncated, Cancelled }
#[derive(Clone,Debug,PartialEq)]
pub struct TokenSpan {
    pub token:usize,
    pub start_frame:u64,
    pub end_frame:u64,
    pub start_sample:u64,
    pub end_sample:u64,
    pub minimum_margin:f64,
    /// A following reliable symbol/blank has closed this run.
    pub stable:bool,
}
#[derive(Clone,Debug,PartialEq)]
pub struct DecodedHypothesis {
    /// Best-path hypothesis, never a self-authenticated PCM transcript.
    pub text:String,
    /// Only a complete, unambiguous score stream has a final value.
    pub final_text:Option<String>,
    pub state:HypothesisState,
    pub language:DecoderLanguage,
    pub spans:Vec<TokenSpan>,
    pub observed_frames:u64,
    pub uncertain_frames:u64,
    pub missing_frames:u64,
}
/// A decoder belongs to one utterance and must not be resumed after cancellation.
/// Public fields are copies; callback/session ownership remains a host obligation.
pub struct CtcDecoder {
    config:DecoderConfig,
    vocabulary:Vec<String>,
    spans:Vec<TokenSpan>,
    last_symbol:Option<usize>,
    expected_frame:u64,
    observed_frames:u64,
    uncertain_frames:u64,
    missing_frames:u64,
    closed:Option<HypothesisState>,
}
impl CtcDecoder {
    pub fn new(vocabulary:Vec<String>,config:DecoderConfig)->Result<Self,String>{
        if vocabulary.len()<2||vocabulary.len()>8192||config.blank>=vocabulary.len()
            ||!vocabulary[config.blank].is_empty()||vocabulary.iter().enumerate().any(|(i,s)|
                (i!=config.blank&&s.is_empty())||s.len()>256||s.chars().any(|c|c=='\0'||(c.is_control()&&!c.is_whitespace())))
            ||vocabulary.iter().map(String::as_str).collect::<BTreeSet<_>>().len()!=vocabulary.len(){
            return Err("E_CTC_VOCABULARY: bounded unique Unicode tokens and one empty blank required".into());
        }
        if !(8000..=96_000).contains(&config.sample_rate)||config.samples_per_frame==0
            ||config.samples_per_frame>config.sample_rate||!config.minimum_margin.is_finite()||config.minimum_margin<0.0
            ||config.maximum_frames==0||config.maximum_frames>1_000_000||config.maximum_tokens==0||config.maximum_tokens>65_536
            ||config.maximum_chunk_frames==0||config.maximum_chunk_frames>4096{
            return Err("E_CTC_LIMIT: finite margin and explicit native score-clock/resource bounds required".into());
        }
        if config.start_sample.checked_add(config.maximum_frames as u64*config.samples_per_frame as u64).is_none(){
            return Err("E_CTC_CLOCK: admitted sample extent overflows".into());
        }
        Ok(Self{config,vocabulary,spans:Vec::new(),last_symbol:None,expected_frame:0,
            observed_frames:0,uncertain_frames:0,missing_frames:0,closed:None})
    }
    pub fn push(&mut self,first_frame:u64,scores:&[Vec<f64>])->Result<DecodedHypothesis,String>{
        self.require_open()?;
        if first_frame!=self.expected_frame{return Err("E_CTC_CLOCK: duplicate/reordered/gapped score frames; declare discontinuity explicitly".into());}
        if scores.len()>self.config.maximum_chunk_frames||scores.len()as u64>self.config.maximum_frames as u64-self.expected_frame{
            return Err("E_CTC_LIMIT: admitted frame/chunk extent exceeded".into());
        }
        if scores.iter().any(|row|row.len()!=self.vocabulary.len()||row.iter().any(|v|!v.is_finite())){
            return Err("E_CTC_SCORES: a finite score for every vocabulary symbol required".into());
        }
        // Preflight output growth as well. A rejected chunk cannot leave half a token.
        let decisions:Vec<Option<(usize,f64)>>=scores.iter().map(|row|self.winner(row)).collect();
        let mut previous=self.last_symbol;let mut added=0;
        for decision in &decisions{
            match decision{
                Some((symbol,_))=>{if *symbol!=self.config.blank&&previous!=Some(*symbol){added+=1;}previous=Some(*symbol);},
                None=>{previous=None;},
            }
        }
        if self.spans.len()+added>self.config.maximum_tokens{return Err("E_CTC_LIMIT: token hypothesis bound exceeded".into());}
        for decision in decisions{
            let frame=self.expected_frame;self.expected_frame+=1;self.observed_frames+=1;
            match decision{
                None=>{
                    self.uncertain_frames+=1;self.last_symbol=None;
                    // A low-margin frame is an unknown interval, never an inserted blank.
                },
                Some((symbol,margin))=>{
                    if symbol!=self.config.blank{
                        if self.last_symbol==Some(symbol){
                            let span=self.spans.last_mut().expect("nonblank run has a span");
                            span.end_frame=frame+1;
                            span.end_sample=self.config.start_sample+(frame+1)*self.config.samples_per_frame as u64;
                            span.minimum_margin=span.minimum_margin.min(margin);
                        }else{
                            self.stabilize_last();
                            self.spans.push(TokenSpan{token:symbol,start_frame:frame,end_frame:frame+1,
                                start_sample:self.config.start_sample+frame*self.config.samples_per_frame as u64,
                                end_sample:self.config.start_sample+(frame+1)*self.config.samples_per_frame as u64,
                                minimum_margin:margin,stable:false});
                        }
                    }else{self.stabilize_last();}
                    self.last_symbol=Some(symbol);
                },
            }
        }
        Ok(self.hypothesis())
    }
    /// A known dropped interval invalidates a full final transcript and breaks repeat
    /// collapse. It never pads scores with blank or silently bridges a lost syllable.
    pub fn discontinuity(&mut self,next_frame:u64)->Result<DecodedHypothesis,String>{
        self.require_open()?;
        if next_frame<=self.expected_frame||next_frame>self.config.maximum_frames as u64{
            return Err("E_CTC_CLOCK: discontinuity must advance inside admitted extent".into());
        }
        self.missing_frames+=next_frame-self.expected_frame;self.expected_frame=next_frame;self.last_symbol=None;
        Ok(self.hypothesis())
    }
    pub fn finish(&mut self,truncated:bool)->Result<DecodedHypothesis,String>{
        self.require_open()?;
        let state=if truncated{HypothesisState::Truncated}else if self.uncertain_frames!=0||self.missing_frames!=0{
            HypothesisState::Uncertain
        }else{HypothesisState::Final};
        if state==HypothesisState::Final{self.stabilize_last();}
        self.closed=Some(state);Ok(self.hypothesis())
    }
    /// Idempotent Stop removes pending hypothesis content and never produces final text.
    pub fn cancel(&mut self)->DecodedHypothesis{
        self.spans.clear();self.last_symbol=None;self.closed=Some(HypothesisState::Cancelled);self.hypothesis()
    }
    pub fn hypothesis(&self)->DecodedHypothesis{
        let state=self.closed.unwrap_or(HypothesisState::Partial);
        let text=self.spans.iter().map(|span|self.vocabulary[span.token].as_str()).collect::<String>();
        let final_text=if state==HypothesisState::Final{Some(text.clone())}else{None};
        DecodedHypothesis{text,final_text,state,language:self.config.language,spans:self.spans.clone(),
            observed_frames:self.observed_frames,uncertain_frames:self.uncertain_frames,missing_frames:self.missing_frames}
    }
    fn require_open(&self)->Result<(),String>{
        match self.closed{Some(HypothesisState::Cancelled)=>Err("E_CANCELLED: acoustic decoder retired".into()),
            Some(_)=>Err("E_CTC_CLOSED: acoustic decoder already finalized".into()),None=>Ok(())}
    }
    fn stabilize_last(&mut self){if let Some(span)=self.spans.last_mut(){span.stable=true;}}
    fn winner(&self,scores:&[f64])->Option<(usize,f64)>{
        let(mut best,mut second)=(0,if scores.len()>1{1}else{0});
        if scores[second]>scores[best]{std::mem::swap(&mut best,&mut second);}
        for i in 2..scores.len(){if scores[i]>scores[best]{second=best;best=i;}else if scores[i]>scores[second]{second=i;}}
        let margin=scores[best]-scores[second];
        // Ties remain unknown even if the configured floor is zero.
        if !margin.is_finite()||margin<=self.config.minimum_margin{None}else{Some((best,margin))}
    }
}
