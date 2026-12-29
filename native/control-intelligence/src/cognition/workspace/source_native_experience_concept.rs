//! Selective native visual experience learning on actual owned image
//! activations, independently source-attributed text and same-source visual
//! alternatives. No model guess supplies its own label. Frozen source-group
//! holdouts compare semantic, pre-projection and combined representations.
//! Only a demonstrably better successor can displace an accepted basis.
use super::*;
#[path="source_native_structural_role_recognition.rs"]
mod source_native_structural_role_recognition;
#[path="source_native_multi_instance_concept.rs"]
mod multi_instance;
const KEY:&str="actualNativeVisualExperienceConceptMemory";
const VERSION:&str="asterion.control.native-visual-source-experience-concepts/1";
#[derive(Clone,Serialize,Deserialize)]#[serde(rename_all="camelCase")]
struct Crop{occurrence:String,scope:Scope,root:String,pin:String,model:String,crop_pin:String,modality:String,bounds:[f64;4],feature:Vec<f32>,refs:Vec<SourceRef>}
#[derive(Clone,Serialize,Deserialize)]#[serde(rename_all="camelCase")]
struct Example{phrase:String,positive:Crop,controls:Vec<Crop>,source_label_occurrence:String,source_label_text:String,source_label_refs:Vec<SourceRef>,
    // Older retained examples were location contrasts with unlabelled
    // controls. Preserve their exact wire identity, but do not use them
    // as negative class supervision in the new multi-instance learner.
    #[serde(default,skip_serializing_if="Vec::is_empty")]control_labels:Vec<multi_instance::ControlLabel>,
    #[serde(default,skip_serializing_if="Option::is_none")]source_target_occurrence:Option<String>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]numerical_observation_alternatives:Vec<String>}
#[derive(Clone,Serialize,Deserialize)]#[serde(rename_all="camelCase")]
struct Model{id:String,phrase:String,encoder:String,channel:u8,direction:Vec<f32>,examples:Vec<Example>,held:Vec<Value>,minimum_margin:f32,mean_margin:f32,
    #[serde(default,skip_serializing_if="Option::is_none")]calibration:Option<multi_instance::Calibration>}
#[derive(Clone,Serialize,Deserialize)]#[serde(rename_all="camelCase")]
struct Retained{active:Model,predecessor:Option<Model>}
fn pins(s:&Scope)->Option<&str>{match s{Scope::Raster{pin,..}|Scope::Artifact{pin,..}=>Some(pin),_=>None}}
fn ref_root(r:&SourceRef)->&str{match r{SourceRef::OriginalFact{source_root,..}|SourceRef::SelectedArtifactSpan{source_root,..}=>source_root}}
fn proof(mut r:Vec<SourceRef>)->Vec<SourceRef>{r.sort();r.dedup();r}
fn reference_shape(r:&SourceRef)->bool{match r{SourceRef::OriginalFact{source_root,source_fact_id,source_fact_digest}=>!source_root.is_empty()&&!source_fact_id.is_empty()&&valid_pin(source_fact_digest),SourceRef::SelectedArtifactSpan{source_root,source_artifact_sha256,source_byte_span_digest,source_byte_span,source_selected_scope_digest}=>!source_root.is_empty()&&valid_pin(source_artifact_sha256)&&valid_pin(source_byte_span_digest)&&valid_pin(source_selected_scope_digest)&&source_byte_span[0]<source_byte_span[1]}}
fn example_refs(e:&Example)->impl Iterator<Item=&SourceRef>{e.positive.refs.iter().chain(e.source_label_refs.iter()).chain(e.controls.iter().flat_map(|z|z.refs.iter())).chain(e.control_labels.iter().flat_map(|z|z.refs.iter()))}
fn example_survives(e:&Example,removed:&BTreeSet<String>)->bool{example_refs(e).all(|r|!removed.contains(ref_root(r)))}

fn norm(x:&mut[f32]){let n=x.iter().map(|x|x*x).sum::<f32>().sqrt();if n>1e-8{for v in x{*v/=n;}}}
fn vectors(a:&Value,b:&Value)->Option<Vec<f32>>{let mut x=serde_json::from_value::<Vec<f32>>(a.clone()).ok()?;let mut y=serde_json::from_value::<Vec<f32>>(b.clone()).ok()?;if x.len()!=96||y.len()!=288||x.iter().chain(&y).any(|x|!x.is_finite()){return None;}norm(&mut x);for z in y.chunks_exact_mut(48){norm(z);for v in z{*v/=6f32.sqrt();}}x.extend(y);Some(x)}
fn crop(o:&Occurrence)->Option<Crop>{let pin=pins(&o.scope)?;let bounds=o.normalized_bounds?;for a in &o.source_attributes{let r=&a["actualNativeOriginalCropLearnedRepresentation"];if r["schema"]!="asterion.control.native-original-crop-learned-representation/1"||box4(&r["actualNormalizedSourceCropBox"])!=Some(bounds)||r["actualRepresentationReusesOriginalConvolution"]!=true{continue;}let model=r["actualNativeEncoderSha256"].as_str()?;let cp=r["actualCurrentOriginalCropSha256"].as_str()?;if !valid_pin(model)||!valid_pin(cp){continue;}let independent=a["actualOriginalSourceViewReceipt"]["actualCropRasterSha256"]==cp||a["actualOriginalPanelCropSha256"]==cp;if !independent{continue;}let mut feature=vectors(&r["actualNativeImageSemanticEmbedding"],&r["actualNativePreProjectionSpatialPooledFeatures"])?;let spatial=&r["actualNativeSourceSpatialCompositionReceipt"];if spatial["schema"]=="asterion.control.native-learned-source-spatial-composition/1"&&spatial["actualRepresentationRevision"]=="native-activation-composition-spatial-hash-v1"{if let Ok(mut a)=serde_json::from_value::<Vec<f32>>(r["actualNativeSourceSpatialCompositionVector"].clone()){if a.len()==512&&a.iter().all(|v|v.is_finite()){norm(&mut a);feature.extend(a);}}}return Some(Crop{occurrence:o.id.clone(),scope:o.scope.clone(),root:o.source_root.clone(),pin:pin.into(),model:model.into(),crop_pin:cp.into(),modality:a["actualNativeLearnedRepresentationSourceModality"].as_str().unwrap_or("original-native-rgb-crop").into(),bounds,feature,refs:o.source_facts.clone()});}None}
fn iou(a:[f64;4],b:[f64;4])->f64{let area=|x:[f64;4]|(x[2]-x[0])*(x[3]-x[1]);let i=(a[2].min(b[2])-a[0].max(b[0])).max(0.)*(a[3].min(b[3])-a[1].max(b[1])).max(0.);i/(area(a)+area(b)-i).max(1e-10)}
fn phrase_spans(s:&str)->BTreeSet<String>{let w=token(s);let mut out=BTreeSet::new();for i in 0..w.len(){for j in i+1..=(i+3).min(w.len()){let p=w[i..j].join(" ");if terms0(&p).len()==j-i&&p.chars().any(char::is_alphabetic){out.insert(p);}}}let all=w.join(" ");if all.len()<=128&&!all.is_empty(){out.insert(all);}out}
fn score(x:&[f32],w:&[f32])->f32{x.iter().zip(w).map(|(&a,&b)|a*b).sum()}
fn model_id(m:&Model)->String{if let Some(cal)=&m.calibration{fingerprint(&(&m.phrase,&m.encoder,m.channel,&m.direction,&m.examples,&m.held,m.minimum_margin,m.mean_margin,cal))}else{fingerprint(&(&m.phrase,&m.encoder,m.channel,&m.direction,&m.examples,&m.held,m.minimum_margin,m.mean_margin))}}
struct Live<'a>{facts:Facts<'a>,docs:BTreeMap<(String,String,String),&'a str>,current_roots:BTreeSet<String>}
impl<'a> Live<'a>{fn new(s:&'a Interaction)->Result<Self,String>{let docs=s.evidence.explanatory_document_refs()?.into_iter().map(|(r,p,k,t)|((r.into(),p.into(),k),t)).collect();Ok(Self{facts:Facts::new(s),docs,current_roots:s.evidence.roots().map(str::to_owned).collect()})}
 fn valid(&self,r:&SourceRef)->bool{match r{SourceRef::OriginalFact{source_root,source_fact_id,..}=>self.facts.refs([source_fact_id.clone()],&BTreeSet::from([source_root.clone()])).contains(r),SourceRef::SelectedArtifactSpan{source_root,source_artifact_sha256,source_byte_span_digest,source_byte_span,source_selected_scope_digest}=>{let [a,b]=*source_byte_span;self.docs.get(&(source_root.clone(),source_artifact_sha256.clone(),source_selected_scope_digest.clone())).and_then(|v|v.get(a as usize..b as usize)).is_some_and(|s|asterion_store::persistence::hash(s.as_bytes())==*source_byte_span_digest)}}}
 fn not_contradicted(&self,r:&SourceRef)->bool{reference_shape(r)&&(!self.current_roots.contains(ref_root(r))||self.valid(r))}
 fn crop_retained(&self,x:&Crop)->bool{matches!(x.feature.len(),384|896)&&x.feature.iter().all(|v|v.is_finite())&&valid_pin(&x.pin)&&valid_pin(&x.crop_pin)&&valid_pin(&x.model)&&!x.refs.is_empty()&&x.refs.iter().all(|r|self.not_contradicted(r))}
 fn crop(&self,x:&Crop)->bool{self.crop_retained(x)&&x.refs.iter().all(|r|self.valid(r))}
 fn example_retained(&self,e:&Example)->bool{self.crop_retained(&e.positive)&&!e.source_label_refs.is_empty()&&e.source_label_refs.iter().all(|r|self.not_contradicted(r))&&!e.controls.is_empty()&&e.controls.iter().all(|p|p.model==e.positive.model&&self.crop_retained(p))&&(e.control_labels.is_empty()||multi_instance::qualified(e)&&e.control_labels.iter().all(|l|l.refs.iter().all(|r|self.not_contradicted(r))))}
 fn model_retained(&self,m:&Model)->bool{m.id==model_id(m)&&matches!(m.direction.len(),384|896)&&m.direction.iter().all(|x|x.is_finite())&&m.examples.len()>=3&&m.examples.iter().all(|e|e.phrase==m.phrase&&e.positive.model==m.encoder&&self.example_retained(e))&&multi_instance::model_shape(m)}

 fn example(&self,e:&Example)->bool{self.crop(&e.positive)&&!e.source_label_refs.is_empty()&&e.source_label_refs.iter().all(|r|self.valid(r))&&!e.controls.is_empty()&&e.controls.iter().all(|p|p.model==e.positive.model&&self.crop(p))&&(e.control_labels.is_empty()||multi_instance::qualified(e)&&e.control_labels.iter().all(|l|l.refs.iter().all(|r|self.valid(r))))}
 fn model(&self,m:&Model)->bool{self.model_retained(m)&&m.examples.iter().all(|e|self.example(e))}
}
pub(super) fn analyze(scene:&mut Scene,s:&Interaction,structural:&Value,objective:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let live=Live::new(s)?;let mem=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut work=grant["work"].as_u64().unwrap_or(10000)/6;let mut crops=BTreeMap::<String,Crop>::new();for o in scene.occurrences.values(){stop(c)?;if let Some(x)=crop(o){if live.crop(&x){crops.insert(o.id.clone(),x);}}}let mut scopes=BTreeMap::<Scope,Vec<String>>::new();for x in crops.values(){scopes.entry(x.scope.clone()).or_default().push(x.occurrence.clone());}
 let (acquired,deferred0)=multi_instance::acquire(scene,&crops,&scopes,&live,structural,&mut work,mem/20,c)?;
 let mut groups=acquired;let mut deferred=deferred0;
 let mut retained=BTreeMap::<(String,String),Retained>::new();for v in s.discourse[KEY]["actualRetainedConceptModels"].as_array().into_iter().flatten(){if let Ok(mut r)=serde_json::from_value::<Retained>(v.clone()){if !live.model_retained(&r.active){if let Some(p)=r.predecessor.take().filter(|p|live.model_retained(p)){r.active=p;}else{continue;}}if r.predecessor.as_ref().is_some_and(|p|!live.model_retained(p)){r.predecessor=None;}retained.insert((r.active.phrase.clone(),r.active.encoder.clone()),r);}}
 let mut prior_pending=BTreeMap::<(String,String),String>::new();for row in s.discourse[KEY]["actualPendingSourceExperienceCohorts"].as_array().into_iter().flatten(){let(Some(phrase),Some(enc),Some(previous))=(row["phrase"].as_str(),row["encoder"].as_str(),row["actualPreviouslyComparedCohortDigest"].as_str())else{continue};let key=(phrase.to_owned(),enc.to_owned());let mut valid=vec![];for r in row["actualSourceExamples"].as_array().into_iter().flatten(){if let Ok(e)=serde_json::from_value::<Example>(r.clone()){if e.phrase==phrase&&e.positive.model==enc&&live.example_retained(&e){valid.push(e);}}}if !valid.is_empty(){groups.entry(key.clone()).or_default().extend(valid);prior_pending.insert(key,previous.into());}}
 let q=terms0(objective);let mut pending_cohorts=vec![];let mut pending_bytes=0u64;let mut queue=groups.into_iter().collect::<Vec<_>>();queue.sort_by_key(|((p,_),_)|std::cmp::Reverse(terms0(p).intersection(&q).count()));let mut selection=vec![];
 for(key,mut rows)in queue{
  stop(c)?;let old=retained.get(&key).cloned();
  if let Some(r)=&old{rows.extend(r.active.examples.iter().cloned());}
  // Keep different positive occurrences of a repeated role in the same
  // source; deduplicate exact source observation and proof only.
  let distinct=multi_instance::distinct(rows);let modern=distinct.iter().filter(|e|multi_instance::qualified(e)).cloned().collect::<Vec<_>>();
  let cohort=fingerprint(&distinct);let unchanged=prior_pending.get(&key)==Some(&cohort);
  let live_complete=old.as_ref().is_none_or(|r|live.model(&r.active))&&modern.iter().all(|e|live.example(e));
  let partition=multi_instance::partition(&modern);let cost=multi_instance::work_cost(&modern,&partition);
  let no_new=old.as_ref().is_some_and(|r|modern.iter().all(|e|r.active.examples.iter().any(|z|fingerprint(z)==fingerprint(e))));
  if no_new&&old.as_ref().is_some_and(|r|r.active.calibration.is_some()){continue;}
  let retain_pending=|rows:&[Example],attempted:&str,dormant:bool|json!({"phrase":key.0,"encoder":key.1,"actualPreviouslyComparedCohortDigest":attempted,"actualSourceExamples":rows,"actualPendingSourceExperienceNotActiveConcept":true,"actualOriginalSourceTemporarilyUnavailableNotContradicted":dormant});
  let mut compared=false;let mut admitted=false;
  if live_complete&&partition.len()>=3&&cost<=work&&!unchanged{
    work-=cost;compared=true;
    let mut candidates=vec![];for ch in 0..5{if let Some(m)=multi_instance::candidate(&modern,&partition,ch,c)?{candidates.push(m);}}
    candidates.sort_by(|a,b|b.minimum_margin.total_cmp(&a.minimum_margin).then(b.mean_margin.total_cmp(&a.mean_margin)));
    if let Some(next)=candidates.into_iter().next(){
      let (accept,comparison)=multi_instance::competitive_successor(old.as_ref().map(|r|&r.active),&next,&modern,&partition,c)?;
      selection.push(json!({"actualConceptPhrase":key.0,"actualCompetingRepresentationChannels":[0,1,2,3,4],"actualRepresentationChannelDefinitions":["semantic","pre-projection-spatial-pool","semantic-and-pool","source-spatial-feature-conjunctions","combined-composition"],"actualSelectedRepresentationChannel":next.channel,
        "actualSourceDisjointMultiInstanceCompetenceComparison":comparison,"actualSuccessorAdmitted":accept,"actualSourceLabelAssociationNotIndependentClassTruth":true}));
      if accept{retained.insert(key.clone(),Retained{active:next,predecessor:old.map(|r|r.active)});admitted=true;}
    }
  }
  if !admitted{
    if cost>work||!live_complete{deferred.push(key.0.clone());}
    let row=retain_pending(&distinct,if compared||unchanged{&cohort}else{prior_pending.get(&key).map(String::as_str).unwrap_or("")},!live_complete);let size=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);
    if pending_bytes.saturating_add(size)>mem/24{return Ok(json!({"schema":VERSION,"state":"resource-deferred-preserve-existing-validated-and-dormant-concepts"}));}pending_bytes+=size;pending_cohorts.push(row);
  }
 }
 let mut transfer=vec![];let mut proposed=vec![];let mut stored=vec![];let mut storage=0u64;let mut transfer_bytes=0u64;
 for r in retained.into_values(){
  stop(c)?;let charge=crate::cognition::engineering::resident_bytes(&json!(r))?.saturating_mul(2);if storage.saturating_add(charge)>mem/10{return Ok(json!({"schema":VERSION,"state":"resource-deferred-preserve-existing-validated-and-dormant-concepts"}));}storage+=charge;
  let m=&r.active;if !live.model(m){deferred.push(m.phrase.clone());stored.push(r);continue;}
  let training_keys=multi_instance::training_identity(m);
  for ids in scopes.values(){
   if ids.len()as u64>work{deferred.push(m.phrase.clone());continue;}work-=ids.len()as u64;
   let mut rank=ids.iter().filter(|id|{let x=&crops[*id];x.model==m.encoder&&x.feature.len()>=m.direction.len()&&if m.calibration.is_some(){multi_instance::new_crop(x,&training_keys)}else{m.examples.iter().all(|e|e.positive.root!=x.root&&e.positive.pin!=x.pin&&e.positive.crop_pin!=x.crop_pin)}}).map(|id|(score(&crops[id].feature,&m.direction),id)).collect::<Vec<_>>();
   rank.sort_by(|a,b|b.0.total_cmp(&a.0));
   // Legacy retained local-selection models are intentionally still
   // location-ranking mechanisms, not suddenly calibrated class detectors.
   let accepted=if let Some(cal)=&m.calibration{multi_instance::recognize(cal,&rank,&crops)}else{
    let mut old_result=vec![];if let Some((v,id))=rank.first(){let x=&crops[*id];if let Some((rival,_))=rank.iter().skip(1).find(|(_,j)|iou(x.bounds,crops[*j].bounds)<0.15){if v-rival>=m.minimum_margin*0.5&&*v>0.{old_result.push((*id,v-rival,json!({"actualLegacyRelativeLocationContrast":true})));}}}old_result
   };
   for (id,margin,receipt) in accepted{
    let x=&crops[id];let mut refs=x.refs.clone();refs.extend(m.examples.iter().flat_map(example_refs).cloned());let refs=proof(refs);
    let row=json!({"actualLearnedNativeConceptId":m.id,"conditionalSourceRolePhrase":m.phrase,"actualNewOriginalSourceOccurrence":id,"actualNewOriginalSourceCropPin":x.crop_pin,"actualCurrentSourceModality":x.modality,"actualSourceDisjointLeadingMargin":margin,"actualNativeContrastRepresentationChannel":m.channel,"actualCurrentInstanceAdmission":receipt,"actualOriginalSourceFactReferences":refs,"actualSourceAssociationNotPhysicalClassIdentity":true});
    let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);
    if transfer_bytes.saturating_add(cost)>mem/36{deferred.push(format!("{}:{}",m.phrase,id));continue;}transfer_bytes+=cost;
    transfer.push(row);proposed.push((id.to_owned(),m.phrase.clone(),refs,m.id.clone()));
   }
  }
  stored.push(r);
 }
 let (structural_experience,structural_proposals,structural_transfers)=source_native_structural_role_recognition::analyze(scene,s,structural,grant,c)?;transfer.extend(structural_transfers);
 let state=json!({"schema":VERSION,"actualStructuralRoleConceptExperience":structural_experience,"actualNativeSourceCropRepresentationCount":crops.len(),"actualRetainedConceptModels":stored,"actualPendingSourceExperienceCohorts":pending_cohorts,"actualCompetitiveSourceExperienceSelection":selection,"actualCurrentConditionalSourceVisualConceptTransfers":transfer,"actualDeferredSourceConceptCandidates":deferred,"actualNoSelfModelHypothesisUsedAsSourceLabel":true,"actualNewPhysicalIdentityOrClassTruthEstablished":false});if crate::cognition::engineering::resident_bytes(&state)?.saturating_mul(2)>mem/6{return Ok(json!({"schema":VERSION,"state":"resource-deferred"}));}for(id,label,refs,prior)in proposed{scene.concept(&id,&label,"conditional-original-source-disjoint-native-learned-visual-concept",refs,Some(prior));}for(id,label,refs,prior)in structural_proposals{scene.concept(&id,&label,"conditionally-source-disjoint-validated-structural-role",refs,Some(prior));}Ok(state)
}
pub(super) fn remember(s:&mut Interaction,state:&Value){let v=&state["actualNativeVisualExperienceConceptLearning"];if v["schema"]==VERSION&&v["actualRetainedConceptModels"].is_array(){if s.discourse.is_null(){s.discourse=json!({});}let structural=if v["actualStructuralRoleConceptExperience"]["actualStructuralRoleMemoryUpdateComplete"]==true{json!({"schema":v["actualStructuralRoleConceptExperience"]["schema"],"actualRetainedStructuralRoleModels":v["actualStructuralRoleConceptExperience"]["actualRetainedStructuralRoleModels"],"actualPendingStructuralRoleExperiences":v["actualStructuralRoleConceptExperience"]["actualPendingStructuralRoleExperiences"]})}else{s.discourse[KEY]["actualStructuralRoleConceptExperience"].clone()};s.discourse[KEY]=json!({"actualRetainedConceptModels":v["actualRetainedConceptModels"],"actualPendingSourceExperienceCohorts":v["actualPendingSourceExperienceCohorts"],"actualStructuralRoleConceptExperience":structural});}}

/// Exact source dependencies of acquired visual competence, including
/// dormant cohorts. These register revocation obligations; they do not
/// grant source access or convert retained features into current facts.
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let v=&s.discourse[KEY];let mut out=BTreeSet::new();for r in v["actualRetainedConceptModels"].as_array().into_iter().flatten().filter_map(|v|serde_json::from_value::<Retained>(v.clone()).ok()){for m in std::iter::once(r.active).chain(r.predecessor){for e in &m.examples{out.extend(example_refs(e).map(ref_root).map(str::to_owned));}}}for row in v["actualPendingSourceExperienceCohorts"].as_array().into_iter().flatten(){for e in row["actualSourceExamples"].as_array().into_iter().flatten().filter_map(|x|serde_json::from_value::<Example>(x.clone()).ok()){out.extend(example_refs(&e).map(ref_root).map(str::to_owned));}}out.extend(source_native_structural_role_recognition::roots(&v["actualStructuralRoleConceptExperience"]));out}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Option<Value>{let v=&s.discourse[KEY];if !v.is_object(){return None;}let mut active=Vec::new();for x in v["actualRetainedConceptModels"].as_array().into_iter().flatten(){let Ok(mut r)=serde_json::from_value::<Retained>(x.clone())else{continue;};let survives=|m:&Model|m.id==model_id(m)&&m.examples.iter().all(|e|example_survives(e,removed));if !survives(&r.active){if let Some(p)=r.predecessor.take().filter(survives){r.active=p;}else{continue;}}if r.predecessor.as_ref().is_some_and(|p|!survives(p)){r.predecessor=None;}active.push(r);}let mut pending=Vec::new();for x in v["actualPendingSourceExperienceCohorts"].as_array().into_iter().flatten(){let mut row=x.clone();if let Some(es)=row["actualSourceExamples"].as_array_mut(){es.retain(|v|serde_json::from_value::<Example>(v.clone()).ok().is_some_and(|e|example_survives(&e,removed)));if !es.is_empty(){row["actualPreviouslyComparedCohortDigest"]=json!("");pending.push(row);}}}Some(json!({"actualRetainedConceptModels":active,"actualPendingSourceExperienceCohorts":pending,"actualStructuralRoleConceptExperience":source_native_structural_role_recognition::surviving(&v["actualStructuralRoleConceptExperience"],removed)}))}
