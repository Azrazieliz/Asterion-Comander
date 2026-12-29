//! Context-conditioned neutral population articulation from actual original
//! source cohorts. Neighbor phone classes provide transferable coarticulation
//! rather than a memorized word pronunciation or a speaker waveform. Actual
//! original fit and internal qualification utterances are source-disjoint.
use super::*;
use sha2::{Digest,Sha256};
use std::collections::BTreeSet;
const STEPS:usize=4;
#[derive(Clone,Serialize,Deserialize,Default)]pub(super) struct Profile{bins:[Phase;STEPS],rows:u64,segments:u64,
 #[serde(default,skip_serializing_if="Option::is_none")]source_cohort_lineage:Option<String>}
/// Compact ordered cohort identity. A resumed legacy aggregate with unknown
/// original rows cannot acquire a fabricated full lineage. Keep legacy
/// direct candidates usable; transfer requires exact new-source lineage.
fn register_source_row(profile:&mut Profile,pin:&str){
 if profile.rows==0||profile.source_cohort_lineage.is_some(){
  let mut h=Sha256::new();h.update(b"asterion.control.source-articulation-cohort/1\0");
  if let Some(previous)=&profile.source_cohort_lineage{h.update(previous.as_bytes());}h.update(pin.as_bytes());
  profile.source_cohort_lineage=Some(format!("{:x}",h.finalize()));
 }
 profile.rows=profile.rows.saturating_add(1);
}
#[derive(Clone,Serialize,Deserialize,Default)]struct Pair{fit:Profile,held:Profile}
#[derive(Clone,Serialize,Deserialize)]struct Qualified{profile:Profile,receipt:Value,gain:f64}
#[derive(Clone,Serialize,Deserialize,Default)]pub(super) struct Bank{fit_rows:BTreeSet<String>,held_rows:BTreeSet<String>,baseline:BTreeMap<String,Profile>,contexts:BTreeMap<String,Pair>,#[serde(default,skip_serializing_if="BTreeMap::is_empty")]qualified:BTreeMap<String,Qualified>,#[serde(default)]consolidated:bool}
fn class(p:&str)->&'static str{match p{"IY"|"IH"|"YF"=>"high-front-vowel","UW"|"UH"=>"high-back-vowel","EH"|"EY"|"EU"|"OE"=>"mid-front-vowel","AO"|"OW"=>"mid-back-vowel","AE"|"AA"|"AH"|"AX"=>"open-central-vowel","ER"=>"rhotic-vowel","AY"|"AW"|"OY"=>"moving-vowel","AN"|"EN"|"ON"|"UN"=>"nasal-vowel","P"|"B"=>"labial-stop","T"|"D"=>"coronal-stop","K"|"G"=>"dorsal-stop","F"|"V"=>"labial-fricative","TH"|"DH"=>"dental-fricative","S"|"Z"|"SH"|"ZH"=>"coronal-fricative","CH"|"JH"=>"affricate","M"|"N"|"NG"|"NY"=>"nasal-consonant","L"|"R"|"RF"|"W"|"Y"=>"approximant","H"=>"aspirate","boundary"=>"boundary",_=>"unknown"}}
fn context_keys(center:&str,l:&str,r:&str)->Vec<String>{let(lc,rc)=(class(l),class(r));let mut keys=vec![format!("{center}|exact:{l}|exact:{r}"),format!("{center}|class:{lc}|class:{rc}"),format!("{center}|class:{lc}|any"),format!("{center}|any|class:{rc}")];keys.sort();keys.dedup();keys}
fn add(phase:&mut Phase,(reflection,period,power):([f64;ORDER],f64,f64)){phase.frames+=1;let inv=1./phase.frames as f64;for i in 0..ORDER{phase.reflection[i]+=(reflection[i]-phase.reflection[i])*inv;}phase.periodicity+=(period-phase.periodicity)*inv;phase.relative_power+=(power-phase.relative_power)*inv;}
fn valid_phase(p:&Phase)->bool{p.reflection.iter().all(|v|v.is_finite()&&v.abs()<=0.940001)&&p.periodicity.is_finite()&&(0.0..=1.0).contains(&p.periodicity)&&p.relative_power.is_finite()&&(0.0..=12.0).contains(&p.relative_power)}
fn valid_lineage(p:&Profile)->bool{p.source_cohort_lineage.as_ref().is_none_or(|v|p.rows>0&&super::pin(v))}
fn cohort_digest(rows:&Value)->String{format!("{:x}",Sha256::digest(rows.to_string().as_bytes()))}

fn error(a:&Phase,b:&Phase)->f64{let spectral=a.reflection.iter().zip(b.reflection).map(|(x,y)|(x-y).powi(2)).sum::<f64>()/ORDER as f64;let periodic=(a.periodicity-b.periodicity).powi(2);let power=(a.relative_power.max(0.01).ln()-b.relative_power.max(0.01).ln()).powi(2);spectral+periodic*0.25+power*0.05}
/// Learned center identity is an actual population acoustic trajectory,
/// not a developer-assigned vowel/consonant category. Distances compare
/// only source phases measured for both centers.
fn source_acoustic_distance(a:&Profile,b:&Profile)->Option<f64>{
 let mut sum=0.;let mut comparable=0usize;
 for (x,y) in a.bins.iter().zip(&b.bins){if x.frames==0||y.frames==0{continue;}sum+=error(x,y);comparable+=1;}
 (comparable>=2&&sum.is_finite()).then_some(sum/comparable.max(1)as f64)
}
#[derive(Clone)]
struct CrossCenterPrediction {profile:Profile,donor_evidence:Vec<Value>,phase_support:[usize;STEPS],nearest_distance:f64}
/// Transfer only a *contextual residual* from other actually observed
/// centers onto the separately acquired destination baseline. Never copy a
/// donor phone's formants onto a different destination phoneme. Reflection
/// and voicing use stable coordinates; power residuals are logarithmic.
fn predict_cross_center(target:&str,baseline:&BTreeMap<String,Profile>,contexts:&BTreeMap<String,Pair>,cohort:&[String])->Option<CrossCenterPrediction>{
 let (center,scope)=target.split_once('|')?;let destination=baseline.get(center)?;
 if destination.rows<2||destination.segments<2||destination.source_cohort_lineage.is_none(){return None;}
 let mut donors=Vec::new();for key in cohort{
  let Some((other,suffix))=key.split_once('|')else{continue;};if other==center||suffix!=scope{continue;}
  let Some(base)=baseline.get(other)else{continue;};let Some(pair)=contexts.get(key)else{continue;};
  if base.rows<2||base.segments<2||pair.fit.rows<2||pair.fit.segments<2||base.source_cohort_lineage.is_none()||pair.fit.source_cohort_lineage.is_none(){continue;}
  let Some(distance)=source_acoustic_distance(destination,base)else{continue;};donors.push((other,key,base,&pair.fit,distance));
 }
 if donors.len()<2{return None;}
 // Bandwidth comes only from the actual fitted source centers. Use all
 // eligible donors; no fixed top-k suppresses a newly acquired center.
 let mut distances=donors.iter().map(|d|d.4).collect::<Vec<_>>();distances.sort_by(f64::total_cmp);
 let nearest=distances[0];let bandwidth=distances[distances.len()/2].max(1e-9);
 let weight=|distance:f64,rows:u64|(rows.max(1)as f64).sqrt()/(1.+distance/bandwidth);
 let mut profile=destination.clone();let mut support=[0usize;STEPS];
 for i in 0..STEPS{
  let base=&destination.bins[i];if base.frames==0{continue;}
  let mut total=0.;let mut reflection=[0.;ORDER];let mut voicing=0.;let mut log_power=0.;
  for (_,_,origin,context,distance)in &donors{
   let(a,b)=(&origin.bins[i],&context.bins[i]);if a.frames==0||b.frames==0{continue;}
   let w=weight(*distance,context.rows);if !w.is_finite()||w<=0.{continue;}
   support[i]+=1;total+=w;for j in 0..ORDER{reflection[j]+=w*(b.reflection[j]-a.reflection[j]);}
   voicing+=w*(b.periodicity-a.periodicity);
   log_power+=w*(b.relative_power.max(0.01).ln()-a.relative_power.max(0.01).ln());
  }
  if support[i]>=2&&total>0.{
   let p=&mut profile.bins[i];for j in 0..ORDER{p.reflection[j]=(base.reflection[j]+reflection[j]/total).clamp(-0.94,0.94);}
   p.periodicity=(base.periodicity+voicing/total).clamp(0.,1.);p.relative_power=(base.relative_power.max(0.01).ln()+log_power/total).exp().clamp(0.01,12.);
  }
 }
 if support.iter().filter(|n|**n>=2).count()<2||profile.bins.iter().any(|b|!valid_phase(b)){return None;}
 let donor_evidence=donors.iter().map(|(phone,key,base,context,dist)|json!({
  "actualDonorCenterPhone":phone,"actualOriginalSourceContextOperator":key,
  "actualIndependentDonorBaselineFitRows":base.rows,"actualIndependentDonorContextFitRows":context.rows,
  "actualDonorBaselineOriginalSourceCohortSha256":base.source_cohort_lineage,"actualDonorContextOriginalSourceCohortSha256":context.source_cohort_lineage,
  "actualOriginalDonorContextSegments":context.segments,"actualSourceAcousticCenterDistance":dist,
  "actualTransferDonorFitWeight":weight(*dist,context.rows)
 })).collect();
 Some(CrossCenterPrediction{profile,donor_evidence,phase_support:support,nearest_distance:nearest})
}
fn transfer_proxy(key:&str,row:&Pair,baseline:&Profile,prediction:&CrossCenterPrediction)->Option<(f64,Value)>{
 // The complete destination context was excluded from the prediction,
 // irrespective of whether any local fit rows existed. Compare only
 // original source-disjoint held destination rows, not generated audio.
 if row.held.rows<2||row.held.segments<2||row.held.source_cohort_lineage.is_none()||baseline.source_cohort_lineage.is_none(){return None;}
 let mut before=0.;let mut after=0.;let mut frames=0u64;let mut comparable=0usize;let mut adapted=0usize;
 for i in 0..STEPS{let(a,b,h)=(&baseline.bins[i],&prediction.profile.bins[i],&row.held.bins[i]);if h.frames==0{continue;}if a.frames==0||b.frames==0{return None;}
  let old=error(a,h);let new=error(b,h);let n=h.frames as f64;if new>old*1.25+1e-8{return None;}before+=old*n;after+=new*n;frames+=h.frames;comparable+=1;if prediction.phase_support[i]>=2{adapted+=1;}
 }
 if frames==0||comparable<2||adapted<2||!before.is_finite()||!after.is_finite()||before<=1e-10||after>=before{return None;}
 let gain=(before-after)/frames as f64;
 Some((gain,json!({"actualNativeContextOperator":key,"actualOriginalIndependentFitRows":baseline.rows,
  "actualOriginalIndependentQualificationRows":row.held.rows,"actualIndependentOriginalQualificationFrames":frames,
  "actualComparableSourceArticulatoryPhases":comparable,"actualTransferredSourceArticulatoryPhases":adapted,
  "actualIndependentOriginalMonophoneSpectralProxyLoss":before/frames as f64,"actualIndependentOriginalContextualSpectralProxyLoss":after/frames as f64,
  "actualSourceContextualSpectralProxyImproved":true,"actualCrossCenterSourceResidualTransfer":true,
  "actualDestinationContextualFitRowsExcluded":row.fit.rows,"actualDestinationContextualFitUsed":false,
  "actualDestinationBaselineOriginalFitCohortSha256":baseline.source_cohort_lineage,"actualDestinationHeldSourceCohortSha256":row.held.source_cohort_lineage,
  "actualPredictedDestinationProfileNotOriginalObservedContext":true,"actualRetainedDonorSourceCohorts":prediction.donor_evidence,
  "actualRetainedDonorSourceCohortDigest":cohort_digest(&json!(prediction.donor_evidence)),"actualRetainedDonorCenterCount":prediction.donor_evidence.len(),
  "actualDonorCenterSelectionDerivedFromSourceSpectralTrajectory":true,"actualSourceCrossCenterNearestDistance":prediction.nearest_distance,
  "actualSourceTransferHeldRowsAlsoUsedForCandidateSelection":true,"actualSourceDisjointTransferProxyNotExternalIntelligibilityQualification":true,
  "actualSpeechIntelligibilityOrCharacterFidelityEstablished":false})))
}

#[derive(Clone)]struct Segment{phone:String,first:usize,end:usize}
fn segments(labels:&[(Option<String>,usize)])->Vec<Segment>{let mut out=Vec::<Segment>::new();let mut prior=None::<usize>;for(i,(p,phase))in labels.iter().enumerate(){let Some(p)=p else{prior=None;continue;};if let Some(row)=out.last_mut().filter(|row|row.phone==*p&&row.end==i&&prior.is_some_and(|v|v<=*phase)){row.end=i+1;}else{out.push(Segment{phone:p.clone(),first:i,end:i+1});}prior=Some(*phase);}out}
fn original_pin(pcm:&[i16],text:&str)->String{let mut digest=Sha256::new();digest.update(b"asterion.control.original-articulation-source/1\0");digest.update((text.len()as u64).to_le_bytes());digest.update(text.as_bytes());for x in pcm{digest.update(x.to_le_bytes());}format!("{:x}",digest.finalize())}
impl Bank{
 pub(super) fn is_empty(&self)->bool{self.contexts.is_empty()&&self.qualified.is_empty()&&self.fit_rows.is_empty()&&self.held_rows.is_empty()}
 pub(super) fn consolidated(&self)->bool{self.consolidated}
 pub(super) fn observe(&mut self,pcm:&[i16],text:&str,labels:&[(Option<String>,usize)],stats:&[Option<([f64;ORDER],f64,f64)>])->Option<(String,bool)>{
  let pin=original_pin(pcm,text);if self.fit_rows.contains(&pin)||self.held_rows.contains(&pin){return None;}let held=u8::from_str_radix(&pin[..2],16).unwrap_or(0)%4==0;if held{self.held_rows.insert(pin.clone());}else{self.fit_rows.insert(pin.clone());}
  let segments=segments(labels);let mut touched=BTreeSet::<String>::new();let mut phones=BTreeSet::<String>::new();for(i,s)in segments.iter().enumerate(){let left=i.checked_sub(1).and_then(|j|segments.get(j)).filter(|v|v.end==s.first).map_or("boundary",|r|r.phone.as_str());let right=segments.get(i+1).filter(|v|v.first==s.end).map_or("boundary",|r|r.phone.as_str());let keys=context_keys(&s.phone,left,right);let mut observed=false;for j in s.first..s.end{let Some(frame)=stats.get(j).copied().flatten()else{continue;};observed=true;let bin=((j-s.first)*STEPS/(s.end-s.first)).min(STEPS-1);if !held{add(&mut self.baseline.entry(s.phone.clone()).or_default().bins[bin],frame);}for key in &keys{let row=self.contexts.entry(key.clone()).or_default();add(&mut (if held{&mut row.held}else{&mut row.fit}).bins[bin],frame);touched.insert(key.clone());}}
   if observed{if !held{self.baseline.entry(s.phone.clone()).or_default().segments+=1;phones.insert(s.phone.clone());}for key in keys{let row=self.contexts.entry(key).or_default();if held{row.held.segments+=1;}else{row.fit.segments+=1;}}}}
  for key in touched{let row=self.contexts.get_mut(&key).unwrap();register_source_row(if held{&mut row.held}else{&mut row.fit},&pin);}for p in phones{register_source_row(self.baseline.get_mut(&p).unwrap(),&pin);}Some((pin,held))
 }
 pub(super) fn cohorts(&self)->(&BTreeSet<String>,&BTreeSet<String>){(&self.fit_rows,&self.held_rows)}
 pub(super) fn validate(&self)->Result<(),String>{if self.is_empty(){return Ok(());}if !self.fit_rows.is_disjoint(&self.held_rows)||self.fit_rows.iter().chain(&self.held_rows).any(|p|!super::pin(p)){return Err("E_SOURCE_ARTICULATION: original contextual fit/qualification identity collision".into());}for(_,p)in &self.baseline{if p.rows>self.fit_rows.len()as u64||!valid_lineage(p)||p.bins.iter().any(|b|!valid_phase(b)){return Err("E_SOURCE_ARTICULATION: contextual baseline extent".into());}}for(key,row)in &self.contexts{let Some(phone)=key.split('|').next()else{return Err("E_SOURCE_ARTICULATION: contextual role identity".into());};if phone.is_empty()||key.split('|').count()!=3||(row.fit.rows>0&&!self.baseline.contains_key(phone))||row.fit.rows>self.fit_rows.len()as u64||row.held.rows>self.held_rows.len()as u64||!valid_lineage(&row.fit)||!valid_lineage(&row.held)||row.fit.bins.iter().chain(&row.held.bins).any(|p|!valid_phase(p)){return Err("E_SOURCE_ARTICULATION: contextual feature cohort".into());}}if self.consolidated&&(!self.baseline.is_empty()||!self.contexts.is_empty()){return Err("E_SOURCE_ARTICULATION: duplicate unqualified contextual operators retained".into());}for(key,row)in &self.qualified{let r=&row.receipt;if !self.consolidated||key.split('|').count()!=3||!row.gain.is_finite()||row.gain<=0.||r["actualNativeContextOperator"]!=*key||r["actualSourceContextualSpectralProxyImproved"]!=true||r["actualSpeechIntelligibilityOrCharacterFidelityEstablished"]!=false||r["actualOriginalIndependentFitRows"].as_u64()!=Some(row.profile.rows)||row.profile.rows>self.fit_rows.len()as u64||!valid_lineage(&row.profile)||r["actualOriginalIndependentQualificationRows"].as_u64().is_none_or(|v|v<2||v>self.held_rows.len()as u64)||row.profile.bins.iter().any(|b|!valid_phase(b)){return Err("E_SOURCE_ARTICULATION: retained contextual qualification evidence".into());}
 if r["actualCrossCenterSourceResidualTransfer"]==true{
  let(center,suffix)=key.split_once('|').ok_or("E_SOURCE_ARTICULATION: transferred context identity")?;
  let Some(donors)=r["actualRetainedDonorSourceCohorts"].as_array()else{return Err("E_SOURCE_ARTICULATION: transferred source donors unavailable".into());};
  let mut distinct=BTreeSet::new();
  if r["actualDestinationContextualFitUsed"]!=false||r["actualPredictedDestinationProfileNotOriginalObservedContext"]!=true||r["actualSourceTransferHeldRowsAlsoUsedForCandidateSelection"]!=true||r["actualSourceDisjointTransferProxyNotExternalIntelligibilityQualification"]!=true||
     row.profile.source_cohort_lineage.as_deref()!=r["actualDestinationBaselineOriginalFitCohortSha256"].as_str()||
     ["actualDestinationBaselineOriginalFitCohortSha256","actualDestinationHeldSourceCohortSha256"].iter().any(|k|r[*k].as_str().is_none_or(|v|!super::pin(v)))||
     r["actualDestinationBaselineOriginalFitCohortSha256"]==r["actualDestinationHeldSourceCohortSha256"]||
     r["actualTransferredSourceArticulatoryPhases"].as_u64().is_none_or(|v|v<2||v>STEPS as u64)||r["actualSourceCrossCenterNearestDistance"].as_f64().is_none_or(|v|!v.is_finite()||v<0.)||
     donors.len()<2||r["actualRetainedDonorCenterCount"]!=donors.len()||r["actualRetainedDonorSourceCohortDigest"]!=cohort_digest(&r["actualRetainedDonorSourceCohorts"])||
     r["actualIndependentOriginalMonophoneSpectralProxyLoss"].as_f64().zip(r["actualIndependentOriginalContextualSpectralProxyLoss"].as_f64()).is_none_or(|(old,new)|!old.is_finite()||!new.is_finite()||old<=new||new<0.||(old-new-row.gain).abs()>1e-10)||
     donors.iter().any(|d|{let Some(phone)=d["actualDonorCenterPhone"].as_str()else{return true;};phone==center||!distinct.insert(phone)||
       d["actualOriginalSourceContextOperator"]!=format!("{phone}|{suffix}")||
       ["actualDonorBaselineOriginalSourceCohortSha256","actualDonorContextOriginalSourceCohortSha256"].iter().any(|k|d[*k].as_str().is_none_or(|v|!super::pin(v)))||
       ["actualIndependentDonorBaselineFitRows","actualIndependentDonorContextFitRows"].iter().any(|k|d[*k].as_u64().is_none_or(|v|v<2||v>self.fit_rows.len()as u64))||
       d["actualOriginalDonorContextSegments"].as_u64().is_none_or(|v|v<2)||d["actualSourceAcousticCenterDistance"].as_f64().is_none_or(|v|!v.is_finite()||v<0.)||d["actualTransferDonorFitWeight"].as_f64().is_none_or(|v|!v.is_finite()||v<=0.)}){
   return Err("E_SOURCE_ARTICULATION: transferred donor qualification lineage".into());
  }
 }
 }Ok(())}
 fn qualify(&self,key:&str,row:&Pair)->Option<(f64,Value)>{let phone=key.split('|').next()?;let base=self.baseline.get(phone)?;if row.fit.rows<2||row.held.rows<2||row.fit.segments<2||row.held.segments<2{return None;}let mut old=0.;let mut new=0.;let mut frames=0u64;let mut comparable=0usize;let mut nonregression=true;for i in 0..STEPS{let(a,b,h)=(&base.bins[i],&row.fit.bins[i],&row.held.bins[i]);if h.frames==0{continue;}if a.frames==0||b.frames==0{nonregression=false;break;}let before=error(a,h);let after=error(b,h);let n=h.frames as f64;old+=before*n;new+=after*n;frames+=h.frames;comparable+=1;if after>before*1.25+1e-8{nonregression=false;break;}}
  if !nonregression||comparable<2||frames==0||new>=old||old<=1e-10{return None;}let gain=(old-new)/frames as f64;let receipt=json!({"actualNativeContextOperator":key,"actualOriginalIndependentFitRows":row.fit.rows,"actualOriginalIndependentQualificationRows":row.held.rows,"actualIndependentOriginalQualificationFrames":frames,"actualComparableSourceArticulatoryPhases":comparable,"actualIndependentOriginalMonophoneSpectralProxyLoss":old/frames as f64,"actualIndependentOriginalContextualSpectralProxyLoss":new/frames as f64,"actualSourceContextualSpectralProxyImproved":true,"actualSpeechIntelligibilityOrCharacterFidelityEstablished":false});Some((gain,receipt))}
 pub(super) fn consolidate(&mut self){
  if self.consolidated{return;}
  // Index the actual acquired context roles once. Learn center transfer
  // from source fit trajectories even when the destination had *zero*
  // context fit examples; held destination evidence decides admission.
  let mut cohorts=BTreeMap::<String,Vec<String>>::new();for key in self.contexts.keys(){if let Some((_,scope))=key.split_once('|'){cohorts.entry(scope.into()).or_default().push(key.clone());}}
  let mut chosen=BTreeMap::new();for(key,row)in &self.contexts{
   let mut incumbent=self.qualify(key,row).map(|(gain,receipt)|Qualified{profile:row.fit.clone(),receipt,gain});
   if row.held.rows>=2{if let Some((center,scope))=key.split_once('|'){
    if let Some((prediction,(gain,receipt)))=self.baseline.get(center).zip(cohorts.get(scope)).and_then(|(base,cohort)|{
     let prediction=predict_cross_center(key,&self.baseline,&self.contexts,cohort)?;let evaluation=transfer_proxy(key,row,base,&prediction)?;Some((prediction,evaluation))
    }){
     if incumbent.as_ref().is_none_or(|old|gain>old.gain){incumbent=Some(Qualified{profile:prediction.profile,receipt,gain});}
    }
   }}
   if let Some(selected)=incumbent{chosen.insert(key.clone(),selected);}
  }
  // Strongest measured source-disjoint proxy retained; no redundant
  // challenger or unqualified transfer is carried into rendering.
  self.qualified=chosen;self.contexts.clear();self.baseline.clear();self.consolidated=true;
 }
 pub(super) fn select(&self,phone:&str,left:&str,right:&str)->Option<(&Profile,Value)>{let mut best=None::<(&Profile,f64,Value)>;for key in context_keys(phone,left,right){let Some((profile,gain,mut receipt))=(if self.consolidated{self.qualified.get(&key).map(|r|(&r.profile,r.gain,r.receipt.clone()))}else{self.contexts.get(&key).and_then(|row|self.qualify(&key,row).map(|(gain,r)|(&row.fit,gain,r)))})else{continue;};receipt["actualOriginalNeighborPhoneClasses"]=json!([class(left),class(right)]);
  // Do not duplicate every exact donor witness for every spoken phone.
  // The reviewed candidate retains the complete source lineage; its
  // ordinary rendering receipt carries a digest and donor count.
  if receipt["actualCrossCenterSourceResidualTransfer"]==true{if let Some(row)=receipt.as_object_mut(){row.remove("actualRetainedDonorSourceCohorts");row.insert("actualFullDonorSourceCohortRetainedInReviewedArtifact".into(),json!(true));}}
  if best.as_ref().is_none_or(|(_,prior,_)|gain>*prior){best=Some((profile,gain,receipt));}}best.map(|(p,_,r)|(p,r))}
 pub(super) fn summary(&self)->Value{json!({"actualIndependentInternalOriginalFitUtterances":self.fit_rows.len(),"actualSeparateInternalOriginalQualificationUtterances":self.held_rows.len(),"actualLearnedContextualPhoneOperators":self.contexts.len(), "actualRetainedIndependentlyQualifiedContextualOperators":self.qualified.len(),"actualRetainedCrossCenterResidualTransferOperators":self.qualified.values().filter(|r|r.receipt["actualCrossCenterSourceResidualTransfer"]==true).count(),"actualRedundantUnqualifiedContextAggregatesDiscarded":self.consolidated,"actualRawSourceWaveformsRetained":false,"actualIndividualSpeakerIdentityAcquired":false,"actualIndependentSpeechIntelligibilityEstablished":false})}
}
impl Profile{
 pub(super) fn duration_ms(&self)->f64{(self.bins.iter().map(|b|b.frames).sum::<u64>()as f64/self.segments.max(1)as f64*20.).clamp(20.,400.)}
 pub(super) fn interp(&self,t:f64)->(&Phase,&Phase,f64){let position=(t*STEPS as f64-0.5).clamp(0.,(STEPS-1)as f64);let a=position.floor()as usize;let b=(a+1).min(STEPS-1);let a0=if self.bins[a].frames>0{a}else{(0..STEPS).filter(|i|self.bins[*i].frames>0).min_by_key(|i|i.abs_diff(a)).unwrap_or(a)};let b0=if self.bins[b].frames>0{b}else{a0};(&self.bins[a0],&self.bins[b0],position-a as f64)}
}
