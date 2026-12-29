//! Exact-text-bound compositional prosodic instructions from native
//! cognition. No text replacement, action authority, speaker identity or
//! learned emotion inference. Invalid or altered receipts fall back to
//! incumbent pronunciation/synthesis rather than inventing semantic focus.
use serde_json::{json,Value};

#[derive(Clone,Debug)]
pub(super) struct Phrase{pub a:usize,pub b:usize,pub contour:String,pub duration:f64,pub pause:u32,pub boundary:String,pub pitch_range:f64,pub gain_scale:f64,pub air_scale:f64,pub register:[f64;2],pub discourse_register_applied:bool,pub appraisal_applied:bool,pub owner_speech_preference_applied:bool}
#[derive(Clone,Debug)]
pub(super) struct Accent{pub a:usize,pub b:usize,pub emphasis:f64}
#[derive(Clone,Debug)]
pub(super) struct ExpressionPlan{pub phrases:Vec<Phrase>,pub accents:Vec<Accent>,pub receipt_sha:String}
fn span(v:&Value,text:&str)->Option<(usize,usize)>{let a=usize::try_from(v["sourceStartByte"].as_u64()?).ok()?;let b=usize::try_from(v["sourceEndByte"].as_u64()?).ok()?;(a<b&&b<=text.len()&&text.is_char_boundary(a)&&text.is_char_boundary(b)).then_some((a,b))}
fn digest(v:&str)->String{super::scorer::sha256(v.as_bytes())}
/// Reopen the exact native-produced source preference bundle. The renderer
/// cannot adopt an arbitrary supplied speaking style; it only applies these
/// admitted source-qualified delivery constraints within its existing
/// accepted acoustic parameter domain, never a new voice identity.
struct SpeechPreference<'a>{dimension:&'a str,value:&'a str,force:&'a str}
fn pin(v:&Value)->bool{v.as_str().is_some_and(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit()))}
fn speech_preferences(v:&Value)->Option<Vec<SpeechPreference<'_>>>{
 let Some(rows)=v.get("actualSourceSpeechDeliveryPreferenceBindings")else{return Some(vec![]);};
 if v["actualSourceSpeechDeliveryPreferenceBindingsSha256"]!=digest(&rows.to_string())||v["actualSourceSpeechDeliveryPreferenceChangesWordsOrVoiceIdentity"]!=false{return None;}
 let mut seen=std::collections::BTreeSet::new();let mut result=Vec::new();
 for row in rows.as_array()?{
  let source=row["actualOriginalOwnerPreferenceSource"].as_str()?;let transient=source.starts_with("transient:");let root=source.strip_prefix("transient:").or_else(||source.strip_prefix("utterance:"))?;
  if !pin(&json!(root))||!pin(&row["actualOriginalOwnerPreferenceSourceSha256"])||!pin(&row["actualOriginalConsolidatedPreferenceEvidenceSha256"])||row["actualOriginalOwnerPreferenceSourceOffset"].as_u64().is_none()||row["actualPreferenceSourceReopened"]!=true||row["actualEphemeralLiveSourcePreference"]!=transient||row["voiceIdentityOrAuthorityChanged"]!=false||!matches!(row["actualOriginalPreferenceLifetime"].as_str(),Some("standing-source-preference"|"current-turn-only")){return None;}
  let span=&row["actualOriginalOwnerPreferenceDescriptorByteSpan"];if span[0].as_u64().zip(span[1].as_u64()).is_none_or(|(a,b)|a>=b){return None;}
  let dimension=row["actualNativeSpeechDeliveryDimension"].as_str()?;let value=row["actualNativeSpeechDeliveryValue"].as_str()?;let force=row["actualExplicitSourcePreferenceForce"].as_str()?;
  if !matches!((dimension,value),("speech-cadence","measured"|"brisk")|("speech-gain","soft"|"strong")|("speech-prosody","expressive"|"restrained"))||!matches!(force,"positive-preference"|"negative-desire"|"desired-property-absence"|"negated-preference-no-positive-selection")||!seen.insert(dimension){return None;}
  result.push(SpeechPreference{dimension,value,force});
 }
 Some(result)
}
fn apply_speech_preferences(p:&mut Phrase,preferences:&[SpeechPreference<'_>]){
 let before=(p.duration,p.pause,p.pitch_range,p.gain_scale);for pref in preferences{
  if pref.force=="negated-preference-no-positive-selection"{continue;}let positive=pref.force=="positive-preference";
  // Avoiding a requested property only removes its corresponding relative
  // excursion; it does not invent the opposite affirmative preference.
  match(pref.dimension,pref.value,positive){
   ("speech-cadence","measured",true)=>{p.duration=(p.duration*1.08).clamp(0.90,1.15);p.pause=((p.pause as f64)*1.13).round().clamp(40.,260.)as u32;},
   ("speech-cadence","brisk",true)=>{p.duration=(p.duration*0.93).clamp(0.90,1.15);p.pause=((p.pause as f64)*0.90).round().clamp(40.,260.)as u32;},
   ("speech-cadence","measured",false)=>p.duration=p.duration.min(1.),("speech-cadence","brisk",false)=>p.duration=p.duration.max(1.),
   ("speech-gain","soft",true)=>p.gain_scale=(p.gain_scale*0.91).clamp(0.85,1.15),("speech-gain","strong",true)=>p.gain_scale=(p.gain_scale*1.09).clamp(0.85,1.15),
   ("speech-gain","soft",false)=>p.gain_scale=p.gain_scale.max(1.),("speech-gain","strong",false)=>p.gain_scale=p.gain_scale.min(1.),
   ("speech-prosody","expressive",true)=>p.pitch_range=(p.pitch_range*1.12).clamp(0.8,1.25),("speech-prosody","restrained",true)=>p.pitch_range=(p.pitch_range*0.88).clamp(0.8,1.25),
   ("speech-prosody","expressive",false)=>p.pitch_range=p.pitch_range.min(1.),("speech-prosody","restrained",false)=>p.pitch_range=p.pitch_range.max(1.),_=>{}
  }
 }p.owner_speech_preference_applied=before!=(p.duration,p.pause,p.pitch_range,p.gain_scale);
}
impl ExpressionPlan{
 pub(super) fn validated(text:&str,v:&Value)->Option<Self>{
  if v["schema"]!="asterion.control.native-semantic-speech-expression/1"||v["actualSpeakableTextSha256"]!=digest(text)||v["sourceTextUnchangedForExpression"]!=true||v["spokenContentOrEmotionalFidelityQualified"]!=false||v["externalEffectsAuthorized"]!=false{return None;}
  let preferences=speech_preferences(v)?;let mut phrases=Vec::new();let mut end=0;
  let regions=&v["actualSourceSemanticDiscourseRegions"];let cadence=&v["actualCurrentOriginalAcousticCadence"];let region_digest=digest(&regions.to_string());let cadence_digest=digest(&cadence.to_string());let mut region_index=std::collections::BTreeMap::<String,(usize,usize)>::new();
  if !regions.is_null(){if v["actualSourceSemanticDiscourseRegionsSha256"]!=region_digest||v["actualCurrentOriginalAcousticCadenceSha256"]!=cadence_digest{return None;}
   for region in regions.as_array()?{let(a,b)=span(region,text)?;let id=region["actualSemanticDiscourseRegionId"].as_str()?.to_owned();if !pin(&region["actualSemanticDiscourseRegionId"])||region["actualExactTextSha256"]!=digest(&text[a..b])||region["individualClaimReplayNotInferred"]!=true||region_index.insert(id,(a,b)).is_some(){return None;}}
   if !cadence.is_null()&& (cadence["schema"]!="asterion.control.native-current-acoustic-cadence/1"||!pin(&cadence["actualOriginalPcmSha256"])||!pin(&cadence["actualOriginalCandidateFactDigest"])||!pin(&cadence["actualOriginalTurnTimingReceiptSha256"])||cadence["actualOriginalVoiceSourceRoot"].as_str().is_none_or(|r|!r.starts_with("reviewed-elysium-voice:"))||cadence["actualSeparatedAcousticActivityGapCount"].as_u64().is_none_or(|n|n<2)||cadence["relativeBoundaryCadenceScale"].as_f64().is_none_or(|v|!(0.86..=1.17).contains(&v))||cadence["actualAcousticActivityNotWordTimingOrOwnerIdentity"]!=true||cadence["newCaptureOrExecutionAuthorized"]!=false){return None;}
  }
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
   let(register,discourse_register_applied)=if let Some(control)=row.get("actualSourceDiscourseRegister"){
    let id=control["actualSemanticDiscourseRegionId"].as_str()?;let(x,y)=*region_index.get(id)?;if b.min(y).saturating_sub(a.max(x))*2<b-a||control["actualSourceSemanticDiscourseRegionsSha256"]!=region_digest||control["actualOriginalAcousticCadenceSha256"]!=cadence_digest||control["wordingOrVoiceIdentityChanged"]!=false{return None;}
    let start=control["relativeRegisterStart"].as_f64().filter(|v|(0.94..=1.12).contains(v))?;let end=control["relativeRegisterEnd"].as_f64().filter(|v|(0.94..=1.12).contains(v))?;([start,end],true)
   }else{([1.,1.],false)};
   let boundary=row["surfaceBoundary"].as_str().filter(|v|matches!(*v,"breath"|"paragraph"|"sentence"|"question"|"exclamation"|"clause"|"continuation"))?;
   let mut phrase=Phrase{a,b,contour:c.into(),duration:d,pause:p as u32,boundary:boundary.into(),pitch_range,gain_scale,air_scale,register,discourse_register_applied,appraisal_applied,owner_speech_preference_applied:false};apply_speech_preferences(&mut phrase,&preferences);phrases.push(phrase);end=b;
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
 pub(super) fn receipt(&self)->Value{json!({"actualExpressionReceiptSha256":self.receipt_sha,"actualAdmittedSemanticPhraseCount":self.phrases.len(),"actualAdmittedMeaningFocusCount":self.accents.len(),"actualAdmittedSourceCognitiveAppraisalPhraseCount":self.phrases.iter().filter(|p|p.appraisal_applied).count(),"actualAdmittedSourceSpeechPreferenceAdjustedPhraseCount":self.phrases.iter().filter(|p|p.owner_speech_preference_applied).count(),"actualAdmittedCoherentDiscourseRegisterPhraseCount":self.phrases.iter().filter(|p|p.discourse_register_applied).count(),"wordingOrAuthorityChanged":false,"speechQualityQualified":false})}
}
