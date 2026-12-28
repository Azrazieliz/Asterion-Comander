//! Source-adaptive glyph evidence, independent of dictionary or desired text.
//! Learn ephemeral recurring visual forms exclusively from disjoint actual
//! glyph spans whose generic classifier has strong independent support. A
//! target must retain that character among its own original alternatives;
//! measured peer agreement may reduce its decoding cost, never rewrite the
//! original classifier probability or insert an unobserved character.
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},sync::Arc};
use super::{Alternative,D,G};

type Rect=[usize;4];
const SCHEMA:&str="asterion.control.original-glyph-recurrent-form-correspondence/1";
fn pin(s:&str)->bool{s.len()==64&&s.bytes().all(|v|v.is_ascii_hexdigit())}
fn disjoint(a:Rect,b:Rect)->bool{a[2]<=b[0]||b[2]<=a[0]||a[3]<=b[1]||b[3]<=a[1]}
fn box4(v:&Value)->Option<Rect>{let b:Rect=serde_json::from_value(v.clone()).ok()?;(b[0]<b[2]&&b[1]<b[3]).then_some(b)}
fn sha(v:&[u8])->String{format!("{:x}",Sha256::digest(v))}

/// The exact source raster, observed original coordinates and observer
/// orientation distinguish physical glyph occurrences, even if a repeated
/// region/polarity was independently decoded from several crop hypotheses.
#[derive(Clone,Debug)]
pub struct OriginalGlyphContext { pub original_raster_sha256:String,pub original_line_bounds:Rect,pub orientation:String,pub polarity:String }
impl OriginalGlyphContext{
 pub fn project(&self,b:Rect,w:usize,h:usize)->Option<Rect>{let r=self.original_line_bounds;if !pin(&self.original_raster_sha256)||r[0]>=r[2]||r[1]>=r[3]||b[0]>=b[2]||b[1]>=b[3]||b[2]>w||b[3]>h{return None;}
  match self.orientation.as_str(){
   "upright" if r[2]-r[0]==w&&r[3]-r[1]==h=>Some([r[0]+b[0],r[1]+b[1],r[0]+b[2],r[1]+b[3]]),
   "rotated-clockwise" if r[2]-r[0]==h&&r[3]-r[1]==w=>Some([r[0]+b[1],r[3]-b[2],r[0]+b[3],r[3]-b[0]]),
   "rotated-counterclockwise" if r[2]-r[0]==h&&r[3]-r[1]==w=>Some([r[2]-b[3],r[1]+b[0],r[2]-b[1],r[1]+b[2]]),_=>None,
  }
 }
}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]struct Scope{pin:String,orientation:String,polarity:String,original:bool,numeric:bool}
#[derive(Clone,Debug)]pub(super) struct Observation{scope:Scope,bounds:Rect,local:Rect,line_pin:String,ink_pin:String,shape:[f32;D],shape_pin:String,coarse:[f32;9],mass:f32}
impl Observation{
 pub(super) fn new(p:&[u8],w:usize,h:usize,line_pin:&str,b:Rect,feature:&[f32;D],context:Option<&OriginalGlyphContext>,numeric:bool)->Option<Self>{
  if !pin(line_pin)||w.checked_mul(h)!=Some(p.len())||b[0]>=b[2]||b[1]>=b[3]||b[2]>w||b[3]>h{return None;}
  let (scope,bounds)=if let Some(c)=context{(Scope{pin:c.original_raster_sha256.clone(),orientation:c.orientation.clone(),polarity:c.polarity.clone(),original:true,numeric},c.project(b,w,h)?)}else{(Scope{pin:line_pin.into(),orientation:"line-local-upright".into(),polarity:"caller-derived-original-ink".into(),original:false,numeric},b)};
  let mut shape=*feature;let max=shape[..G*G].iter().copied().fold(0.,f32::max);if max<=1e-5{return None;}for z in &mut shape[..G*G]{*z=(*z/max).clamp(0.,1.);}
  let mut coarse=[0.;9];for y in 0..G{for x in 0..G{coarse[(y*3/G)*3+x*3/G]+=shape[y*G+x];}}let mass=coarse.iter().sum::<f32>();let mut hash=Sha256::new();for &v in &shape{hash.update(v.to_bits().to_le_bytes());}let shape_pin=format!("{:x}",hash.finalize());let mut raw=Vec::with_capacity((b[2]-b[0])*(b[3]-b[1]));for y in b[1]..b[3]{raw.extend_from_slice(&p[y*w+b[0]..y*w+b[2]]);}Some(Self{scope,bounds,local:b,line_pin:line_pin.into(),ink_pin:sha(&raw),shape,shape_pin,coarse,mass})
 }
 fn witness(&self)->Value{json!({"actualObservedSourceGlyphBounds":self.bounds,"actualGlyphLocalLineBounds":self.local,"actualOriginalGlyphLineInkSha256":self.line_pin,"actualOriginalGlyphCropInkSha256":self.ink_pin,"actualMeasuredNormalizedGlyphFormSha256":self.shape_pin,"actualGlyphCoordinateScopeSha256":self.scope.pin,"actualCoordinateScopeIsOriginalRaster":self.scope.original,"actualGlyphObserverOrientation":self.scope.orientation,"actualGlyphObserverPolarity":self.scope.polarity})}
}
#[derive(Clone,Debug)]struct Donor{obs:Observation,label:char,raw_probability:f32,runner_probability:f32,invalid:f32}
fn distance(a:&Observation,b:&Observation)->f32{
 let mut union=0.;let mut diff=0.;for (&x,&y)in a.shape[..G*G].iter().zip(&b.shape[..G*G]){union+=x.max(y);diff+=(x-y).abs();}
 let grid=diff/union.max(1e-5);let geometry=(a.shape[G*G]-b.shape[G*G]).abs()*0.5;
 let baseline=(a.shape[G*G+3]-b.shape[G*G+3]).abs().max((a.shape[G*G+4]-b.shape[G*G+4]).abs());
 let height=(a.shape[G*G+1]-b.shape[G*G+1]).abs();
 0.76*grid+0.12*geometry+0.08*baseline+0.04*height
}
#[derive(Clone,Debug)]pub(super) struct Support{pub label:char,pub bonus:f64,pub proof:Arc<Value>}
#[derive(Default)]pub(super) struct Bank{rows:BTreeMap<Scope,BTreeMap<char,Vec<Donor>>>,bytes:u64,prepared:BTreeSet<(Scope,Rect,String)>,pub(super) compared:u64,pub(super) supported:u64,pub(super) deferred:u64}
impl Bank{
 pub(super) fn prepare_once(&mut self,context:Option<&OriginalGlyphContext>,line_pin:&str,w:usize,h:usize,numeric:bool)->bool{
  let scope=if let Some(c)=context{if c.project([0,0,w,h],w,h).is_none(){return false;}Scope{pin:c.original_raster_sha256.clone(),orientation:c.orientation.clone(),polarity:c.polarity.clone(),original:true,numeric}}else{Scope{pin:line_pin.into(),orientation:"line-local-upright".into(),polarity:"caller-derived-original-ink".into(),original:false,numeric}};
  let bounds=context.map_or([0,0,w,h],|c|c.original_line_bounds);self.prepared.insert((scope,bounds,line_pin.into()))
 }
 pub(super) fn can_infer(&self,context:Option<&OriginalGlyphContext>,line_pin:&str,numeric:bool,alternatives:&[Alternative],invalid:f32)->bool{
  if invalid>0.32||alternatives.first().is_none_or(|a|a.probability>0.93){return false;}
  let scope=if let Some(c)=context{Scope{pin:c.original_raster_sha256.clone(),orientation:c.orientation.clone(),polarity:c.polarity.clone(),original:true,numeric}}else{Scope{pin:line_pin.into(),orientation:"line-local-upright".into(),polarity:"caller-derived-original-ink".into(),original:false,numeric}};
  self.rows.get(&scope).is_some_and(|group|alternatives.iter().any(|a|a.probability>0.015&&group.get(&a.label).is_some_and(|r|r.len()>=2)))
 }
 /// Only independently high-confidence original isolated spans are donors.
 /// Repeated copies of geometrically overlapping observation alternatives
 /// are not extra evidence, and a recurrent result never becomes its own donor.
 pub(super) fn seed(&mut self,obs:Observation,alternatives:&[Alternative],invalid:f32){
  let Some(best)=alternatives.first()else{return;};let runner=alternatives.get(1).map_or(0.,|a|a.probability);
  if best.probability<0.82||best.probability-runner<0.44||invalid>0.08{return;}
  let charge=(D*4+obs.line_pin.len()+obs.ink_pin.len()+obs.shape_pin.len()+512)as u64;
  if self.bytes.saturating_add(charge)>2<<20{self.deferred+=1;return;}
  let donor=Donor{obs,label:best.label,raw_probability:best.probability,runner_probability:runner,invalid};let group=self.rows.entry(donor.obs.scope.clone()).or_default().entry(best.label).or_default();
  if group.iter().any(|a|!disjoint(a.obs.bounds,donor.obs.bounds)){return;}
  // Retain three distinct actual occurrences for identical exact form to
  // permit complete leave-target-out pair support without redundant storage.
  if group.iter().filter(|a|a.obs.shape_pin==donor.obs.shape_pin).count()>=3{return;}
  self.bytes+=charge;group.push(donor);
 }
 pub(super) fn infer(&mut self,target:&Observation,alternatives:&[Alternative],invalid:f32)->Option<Support>{
  let base=alternatives.first()?;if invalid>0.32||base.probability>0.93{return None;}let groups=self.rows.get(&target.scope)?;
  let mut leading=None::<(char,f32,[&Donor;2],[f32;2],f32)>;let mut all_nearest=BTreeMap::<char,f32>::new();
  for (&label,rows) in groups{let mut ranked=Vec::new();for donor in rows{if !disjoint(target.bounds,donor.obs.bounds){continue;}let aspect=(target.shape[G*G]-donor.obs.shape[G*G]).abs();if aspect>0.35{continue;}let coarse_lower=0.76*target.coarse.iter().zip(donor.obs.coarse).map(|(&x,y)|(x-y).abs()).sum::<f32>()/(target.mass+donor.obs.mass).max(1e-5);if coarse_lower>0.25{continue;}self.compared+=1;let d=distance(target,&donor.obs);ranked.push((d,donor));}ranked.sort_by(|a,b|a.0.total_cmp(&b.0));if let Some((d,_))=ranked.first(){all_nearest.insert(label,*d);}let Some(alt)=alternatives.iter().find(|a|a.label==label&&a.probability>=0.015)else{continue;};let Some(&(d0,a))=ranked.first()else{continue;};let Some(&(d1,b))=ranked.iter().skip(1).find(|(_,b)|disjoint(a.obs.bounds,b.obs.bounds))else{continue;};let recurrence=distance(&a.obs,&b.obs);
   // The independent peers must recur with each other, not only resemble a
   // target. The target must fall within actual observed peer dispersion plus
   // tolerance for source raster sampling. Rival labels still compete below.
   if recurrence>0.16||d1>0.18||d1>recurrence+0.085||d0>0.14||alt.probability<=0.015{continue;}
   let score=(d0+d1)*0.5;if leading.as_ref().is_none_or(|x|score<x.1){leading=Some((label,score,[a,b],[d0,d1],recurrence));}
  }
  let(label,score,[a,b],distances,recurrence)=leading?;let rival=all_nearest.iter().filter(|(k,_)|**k!=label).map(|(_,x)|*x).fold(f32::INFINITY,f32::min);
  if rival.is_finite()&&rival<=distances[1]+0.045{return None;}
  let alt=alternatives.iter().find(|x|x.label==label)?;let confidence=(1.-(score/0.18)).clamp(0.1,1.)as f64;let support=if rival.is_finite(){((rival-distances[1])/0.16).clamp(0.35,1.)as f64}else{0.65};
  let raw_cost=-(alt.probability as f64).max(1e-8).ln();let bonus=(1.35*confidence*support).min(raw_cost*0.8);
  if bonus<=0.02{return None;}let donor=|d:&Donor|json!({"actualOriginalIndependentPeer":d.obs.witness(),"conditionalPeerLabel":d.label.to_string(),"actualRawPeerClassifierProbability":d.raw_probability,"actualRawPeerRunnerUpProbability":d.runner_probability,"actualRawPeerInvalidSegmentationProbability":d.invalid});
  let proof=json!({"schema":SCHEMA,"conditionalRecurrentGlyphLabel":label.to_string(),"actualTargetOriginalGlyph":target.witness(),"actualDisjointOriginalPeerGlyphs":[donor(a),donor(b)],"actualTargetToIndependentPeerFormDistances":distances,"actualIndependentPeerToPeerFormDistance":recurrence,"actualNearestContraryLabelFormDistance":rival.is_finite().then_some(rival),"actualTargetRawClassifierProbability":alt.probability,"actualTargetRawClassifierAlternativeRetained":true,"actualSourceConditionedDecodingCostReduction":bonus,"actualOriginalRawClassifierProbabilityNotChanged":true,"actualSourcePeerIdentityNotEstablished":true,"actualObjectiveOrDictionaryTextUsed":false});self.supported+=1;
  Some(Support{label,bonus,proof:Arc::new(proof)})
 }
 pub(super) fn receipt(&self)->Value{json!({"actualOriginalSourcePeerGlyphCount":self.rows.values().flat_map(|x|x.values()).map(Vec::len).sum::<usize>(),"actualOriginalSourcePeerFormComparisonCount":self.compared,"actualQualifiedRecurrentOriginalGlyphCandidateCount":self.supported,"actualResourceDeferredOriginalPeerGlyphCount":self.deferred,"actualEphemeralOriginalPeerGlyphStorageBytes":self.bytes,"actualAdaptedResultNeverPromotedToRawPeerObservation":true})}
}

/// Lattice consumes only verified local-source recurrence receipts and binds
/// them to a retained original classifier alternative. The confidence score
/// is a separate geometric cost reduction, not a recalibrated probability.
pub(super) fn validated_cost(row:&Value,label:char,raw_probability:f64)->Option<(f64,Value)>{
 let s=&row["actualOriginalSourceGlyphRecurrence"];if s["schema"]!=SCHEMA||s["conditionalRecurrentGlyphLabel"].as_str()?.chars().next()!=Some(label)||s["actualTargetRawClassifierAlternativeRetained"]!=true||s["actualOriginalRawClassifierProbabilityNotChanged"]!=true||s["actualObjectiveOrDictionaryTextUsed"]!=false||(s["actualTargetRawClassifierProbability"].as_f64()?-raw_probability).abs()>1e-6{return None;}
 let target=&s["actualTargetOriginalGlyph"];let tb=box4(&target["actualObservedSourceGlyphBounds"])?;let local=box4(&target["actualGlyphLocalLineBounds"])?;if box4(&row["actualGlyphCropLocalBounds"])!=Some(local){return None;}let scope=target["actualGlyphCoordinateScopeSha256"].as_str().filter(|v|pin(v))?;
 let valid_observation=|o:&Value|["actualOriginalGlyphLineInkSha256","actualOriginalGlyphCropInkSha256","actualMeasuredNormalizedGlyphFormSha256"].iter().all(|k|o[*k].as_str().is_some_and(pin))&&o["actualGlyphObserverOrientation"]==target["actualGlyphObserverOrientation"]&&o["actualGlyphObserverPolarity"]==target["actualGlyphObserverPolarity"]&&o["actualCoordinateScopeIsOriginalRaster"]==target["actualCoordinateScopeIsOriginalRaster"];if !valid_observation(target){return None;}let peers=s["actualDisjointOriginalPeerGlyphs"].as_array()?;if peers.len()!=2{return None;}let mut bounds=vec![];for p in peers{let o=&p["actualOriginalIndependentPeer"];if !valid_observation(o)||o["actualGlyphCoordinateScopeSha256"]!=scope||p["conditionalPeerLabel"].as_str()?.chars().next()!=Some(label)||p["actualRawPeerClassifierProbability"].as_f64()?<0.82||p["actualRawPeerClassifierProbability"].as_f64()?-p["actualRawPeerRunnerUpProbability"].as_f64()?<0.44||p["actualRawPeerInvalidSegmentationProbability"].as_f64()?>0.08{return None;}let b=box4(&o["actualObservedSourceGlyphBounds"])?;if !disjoint(tb,b)||bounds.iter().any(|&a|!disjoint(a,b)){return None;}bounds.push(b);}
 let ds=s["actualTargetToIndependentPeerFormDistances"].as_array()?;if ds.len()!=2{return None;}let d0=ds[0].as_f64()?;let d1=ds[1].as_f64()?;let recurrence=s["actualIndependentPeerToPeerFormDistance"].as_f64()?;if !(0.0..=0.14).contains(&d0)||!(0.0..=0.18).contains(&d1)||!(0.0..=0.16).contains(&recurrence)||d1>recurrence+0.085+1e-6||s["actualNearestContraryLabelFormDistance"].as_f64().is_some_and(|v|v<=d1+0.045-1e-6){return None;}let bonus=s["actualSourceConditionedDecodingCostReduction"].as_f64()?;if !(0.02..=1.35).contains(&bonus)||bonus>-(raw_probability.max(1e-8)).ln()*0.8+1e-6{return None;}Some((bonus,s.clone()))
}

pub(super) fn supports_selected_glyph(row:&Value)->bool{
 let Some(label)=row["conditionalGlyph"].as_str().and_then(|s|s.chars().next())else{return false;};let Some(p)=row["conditionalClassifierProbability"].as_f64().filter(|v|v.is_finite()&&*v>=0.015&&*v<=1.)else{return false;};
 if row["conditionalAlternatives"].as_array().is_none_or(|rows|!rows.iter().any(|a|a["label"].as_str().and_then(|s|s.chars().next())==Some(label)&&a["probability"].as_f64().is_some_and(|v|(v-p).abs()<1e-6))){return false;}if p>=0.72{return true;}if row["conditionalInvalidSegmentationProbability"].as_f64().is_none_or(|v|v>0.20){return false;}
 let Some((bonus,proof))=validated_cost(row,label,p)else{return false;};let Some(ds)=proof["actualTargetToIndependentPeerFormDistances"].as_array()else{return false;};if ds.len()!=2||ds.iter().any(|v|v.as_f64().is_none_or(|v|v>0.10)){return false;}
 let selected=-p.ln()-bonus;let raw_other=row["conditionalAlternatives"].as_array().into_iter().flatten().filter(|v|v["label"].as_str().and_then(|s|s.chars().next())!=Some(label)).filter_map(|v|v["probability"].as_f64().filter(|x|*x>0.&&*x<=1.)).map(|p|-p.ln()).fold(f64::INFINITY,f64::min);
 selected<=0.55&&raw_other-selected>=0.12
}
