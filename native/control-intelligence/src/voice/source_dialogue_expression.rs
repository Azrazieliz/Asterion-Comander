//! Exact-text-bound compositional prosodic instructions from native
//! cognition. No text replacement, action authority, speaker identity or
//! learned emotion inference. Invalid or altered receipts fall back to
//! incumbent pronunciation/synthesis rather than inventing semantic focus.
use serde_json::{json,Value};

#[derive(Clone,Debug)]
pub(super) struct Phrase{pub a:usize,pub b:usize,pub contour:String,pub duration:f64,pub pause:u32,pub breath_boundary:bool,pub pitch_range:f64,pub gain_scale:f64,pub air_scale:f64,pub appraisal_applied:bool}
#[derive(Clone,Debug)]
pub(super) struct Accent{pub a:usize,pub b:usize,pub emphasis:f64}
#[derive(Clone,Debug)]
pub(super) struct ExpressionPlan{pub phrases:Vec<Phrase>,pub accents:Vec<Accent>,pub receipt_sha:String}
fn span(v:&Value,text:&str)->Option<(usize,usize)>{let a=usize::try_from(v["sourceStartByte"].as_u64()?).ok()?;let b=usize::try_from(v["sourceEndByte"].as_u64()?).ok()?;(a<b&&b<=text.len()&&text.is_char_boundary(a)&&text.is_char_boundary(b)).then_some((a,b))}
fn digest(v:&str)->String{super::scorer::sha256(v.as_bytes())}
impl ExpressionPlan{
 pub(super) fn validated(text:&str,v:&Value)->Option<Self>{
  if v["schema"]!="asterion.control.native-semantic-speech-expression/1"||v["actualSpeakableTextSha256"]!=digest(text)||v["sourceTextUnchangedForExpression"]!=true||v["spokenContentOrEmotionalFidelityQualified"]!=false||v["externalEffectsAuthorized"]!=false{return None;}
  let mut phrases=Vec::new();let mut end=0;
  let source_phrases=v["sourceSpeechPhrases"].as_array().filter(|r|r.len()<=text.len())?;
  let appraisal=&v["actualSharedNativePresenceAppraisal"];let appraisal_digest=digest(&appraisal.to_string());
  for row in source_phrases{
   let(a,b)=span(row,text)?;let c=row["semanticPhraseContour"].as_str()?;let d=row["conditionalDurationScale"].as_f64()?;let p=row["conditionalBoundaryPauseMs"].as_u64()?;
   if a<end||!(0.90..=1.15).contains(&d)||!(40..=260).contains(&p)||!matches!(c,"open-question"|"held-conditional"|"contrast-reset"|"continuing"|"completed"|"reorientation"){return None;}
   let(pitch_range,gain_scale,air_scale,appraisal_applied)=if let Some(control)=row.get("actualSourceCognitiveProsodicControl"){
       if control.is_null(){(1.,1.,1.,false)}else{
        if control["actualSourceAppraisalSha256"]!=appraisal_digest||appraisal["ownerEmotionOrSubjectiveFeelingInferred"]!=false||control["subjectiveEmotionOrSpeakerIdentityInferred"]!=false{return None;}
        (control["relativePitchExcursionScale"].as_f64().filter(|x|(0.8..=1.25).contains(x))?,control["relativeGainScale"].as_f64().filter(|x|(0.85..=1.15).contains(x))?,
         control["relativeAirScale"].as_f64().filter(|x|(0.75..=1.25).contains(x))?,true)
       }
   }else{(1.,1.,1.,false)};
   phrases.push(Phrase{a,b,contour:c.into(),duration:d,pause:p as u32,breath_boundary:row["surfaceBoundary"]=="breath",pitch_range,gain_scale,air_scale,appraisal_applied});end=b;
  }
  if phrases.is_empty(){return None;}
  let mut accents=Vec::new();end=0;
  for row in v["actualMeaningAlignedFocusSpans"].as_array().filter(|r|r.len()<=text.len())?{let(a,b)=span(row,text)?;if a<end||row["actualMeaningExpressionId"].as_str().is_none_or(|x|x.is_empty()){return None;}let kind=row["actualSemanticRole"].as_str()?;
   let proof=row["actualProofBackedSurfaceAnchor"]==true;let emphasis=if kind=="contrast"||kind=="alternatives"{0.12}else if proof{0.09}else{0.055};
   accents.push(Accent{a,b,emphasis});end=b;
  }
  Some(Self{phrases,accents,receipt_sha:digest(&v.to_string())})
 }
 pub(super) fn phrase_index(&self,a:usize,b:usize)->Option<usize>{let i=self.phrases.partition_point(|p|p.b<=a);self.phrases.get(i).filter(|p|a<p.b&&p.a<b).map(|_|i)}
 pub(super) fn accent_index(&self,a:usize,b:usize)->Option<usize>{let i=self.accents.partition_point(|p|p.b<=a);self.accents.get(i).filter(|p|a<p.b&&p.a<b).map(|_|i)}
 pub(super) fn at(&self,a:usize,b:usize)->Option<&Phrase>{self.phrase_index(a,b).and_then(|i|self.phrases.get(i))}
 pub(super) fn accent(&self,a:usize,b:usize)->f64{self.accent_index(a,b).and_then(|i|self.accents.get(i)).map_or(0.0,|p|p.emphasis)}
 pub(super) fn receipt(&self)->Value{json!({"actualExpressionReceiptSha256":self.receipt_sha,"actualAdmittedSemanticPhraseCount":self.phrases.len(),"actualAdmittedMeaningFocusCount":self.accents.len(),"actualAdmittedSourceCognitiveAppraisalPhraseCount":self.phrases.iter().filter(|p|p.appraisal_applied).count(),"wordingOrAuthorityChanged":false,"speechQualityQualified":false})}
}
