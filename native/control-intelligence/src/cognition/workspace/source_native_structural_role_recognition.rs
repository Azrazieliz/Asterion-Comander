//! Native acquired role recognition over sparse, independently observed
//! appearance, geometry and relational composition. This complements actual
//! native crop activation recognition, not a second language or image model.
//! Absent measurements are unknown; only complete admitted role-context
//! inventories can contribute a measured zero observed-path count. A source
//! attribution is supervision of a source role, never physical class truth.
use super::*;
use super::super::source_native_composition_features::Profile;

const SCHEMA:&str="asterion.control.native-structural-role-experience/1";
type Features=BTreeMap<String,f64>;
type Proposal=(String,String,Vec<SourceRef>,String);
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Sample {
 id:String,scope:Scope,root:String,pin:String,group:String,node:String,
 bounds:[f64;4],features:Features,context_complete:bool,refs:Vec<SourceRef>,
}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Label { target:String,origin:String,phrase:String,source_text:String,refs:Vec<SourceRef>,owner_attribution:Option<String>,#[serde(default)] owner_source:Option<String>,#[serde(default)] owner_utterance_digest:Option<String> }
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Experience { positives:Vec<Sample>, controls:Vec<Sample>, labels:Vec<Label>, scope:Scope }
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Model { id:String,phrase:String,channel:String,weights:Features,examples:Vec<Experience>,held:Vec<Value>,positive_floor:f64,control_ceiling:f64,minimum_margin:f64,minimum_coverage:f64 }
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Retained { active:Model,predecessor:Option<Model> }
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Pending { phrase:String,examples:Vec<Experience>,previously_compared:String }
fn charge(work:&mut u64,n:u64)->bool{if *work<n{*work=0;false}else{*work-=n;true}}
fn bytes(v:&Value)->Result<u64,String>{Ok(crate::cognition::engineering::resident_bytes(v)?.saturating_mul(2))}
fn eligible(o:&Occurrence)->bool {
 o.normalized_bounds.is_some()&&matches!(&o.scope,Scope::Raster{..}|Scope::Artifact{..})
 &&!source_role_identity::original_prose_content(o)
 &&!o.source_cues.iter().any(|q|(matches!(q.authority.as_str(),"exact-selected-serialized-source-text"|"attributed-original-document-text"|"original-document-text-geometry")||q.authority.contains("ocr-hypothesis")||q.authority.contains("visual-text-recognition-hypothesis"))&&source_role_identity::cue_can_name(o,q))
}
fn feature_family(k:&str)->Option<&'static str>{
 if k.starts_with("appearance:"){return Some("appearance");}
 if k.starts_with("composition:source-observed-role-")||k.starts_with("composition:canonical-hierarchy-attributed-relation:")||k.starts_with("composition:canonical-hierarchy-descendant-observed:"){return Some("context");}
 if k.starts_with("composition:canonical-hierarchy-"){return Some("composition");}
 // Absolute image coordinates, registration guards and estimated track
 // extent do not characterize a transferable source role.
 if k=="geometry:projected-aspect-log"||k.starts_with("composition:observed-mask-")&&!k.contains("-axis-")||k.starts_with("composition:original-mask-"){return Some("shape");}
 if k.starts_with("composition:direct-child-")||k.starts_with("composition:projected-child-")&&!k.contains("center")||k.starts_with("composition:child-weighted-")||k=="composition:child-center-axis-anisotropy"||k=="composition:original-panel-nontext-pixel-density"{return Some("composition");}
 None
}
fn sample(scene:&Scene,p:&Profile,o:&Occurrence,live:&Live<'_>)->Option<Sample>{
 if !eligible(o)||p.refs.is_empty()||!p.refs.iter().all(|r|live.valid(r)){return None;}
 let features=p.features.iter().filter(|(k,v)|feature_family(k).is_some()&&v.is_finite()).map(|(k,v)|(k.clone(),*v)).collect::<Features>();
 if features.is_empty(){return None;}
 let complete=scene.deferred_relation_count==0&&scene.admission["actualNativeObservedSourceRoleContextAdmission"]["actualResourceDeferredOriginalRoleContextUnits"].as_u64()==Some(0)&&o.source_attributes.iter().filter_map(|a|a.get("actualNativeObservedOriginalSourceRoleContext")).any(|r|r["actualOriginalSourceOccurrenceId"]==o.id&&r["actualSourceContextInventoryCompleteWithinAdmittedOriginalGraph"]==true)
   && features.keys().any(|k|k.starts_with("composition:source-observed-role-"));
 Some(Sample{id:p.id.clone(),scope:p.scope.clone(),root:p.root.clone(),pin:p.pin.clone(),group:p.group.clone(),node:o.source_node.clone(),bounds:p.bounds,features,context_complete:complete,refs:p.refs.clone()})
}
fn label_key(s:&str)->String{token(s).join(" ")}
fn value(s:&Sample,key:&str)->Option<f64>{s.features.get(key).copied().or_else(||{
 (s.context_complete&&key.starts_with("composition:source-observed-role-")&&(key.ends_with(":observed-support")||key.ends_with(":occurrence-count-log")||key.ends_with(":distinct-target-count-log"))).then_some(0.)
})}
fn all_samples(e:&Experience)->impl Iterator<Item=&Sample>{e.positives.iter().chain(&e.controls)}
fn refs(e:&Experience)->impl Iterator<Item=&SourceRef>{all_samples(e).flat_map(|x|x.refs.iter()).chain(e.labels.iter().flat_map(|l|l.refs.iter()))}
fn root_set(e:&Experience)->BTreeSet<&str>{all_samples(e).map(|p|p.root.as_str()).chain(refs(e).map(ref_root)).collect()}
fn independent(a:&Experience,b:&Experience)->bool {
 let ap=all_samples(a).map(|s|s.pin.as_str()).collect::<BTreeSet<_>>();
 let ag=all_samples(a).map(|s|s.group.as_str()).collect::<BTreeSet<_>>();
 root_set(a).is_disjoint(&root_set(b))&&all_samples(b).all(|s|!ap.contains(s.pin.as_str())&&!ag.contains(s.group.as_str()))
}
fn current_disjoint(m:&Model,s:&Sample)->bool{m.examples.iter().all(|e|{
 let roots=root_set(e);!roots.contains(s.root.as_str())&&s.refs.iter().all(|r|!roots.contains(ref_root(r)))&&all_samples(e).all(|p|p.pin!=s.pin&&p.group!=s.group)
})}
fn original_label_rows(scene:&Scene,s:&Interaction,structural:&Value,live:&Live<'_>)->Vec<Label>{
 let mut out=Vec::new();
 for a in structural["actualConditionalSourceLabelRoleBindings"].as_array().into_iter().flatten(){
  let(Some(id),Some(label_id),Some(expected))=(a["actualConditionalStructuralTargetOccurrence"].as_str(),a["actualOriginalTextOccurrence"].as_str(),a["conditionalSourceLabel"].as_str())else{continue;};
  let Some(o)=scene.occurrences.get(label_id)else{continue;};let Some(t)=o.source_cues.iter().find(|q|label_key(&q.text)==expected&&source_role_identity::cue_can_name(o,q)&&(matches!(q.authority.as_str(),"original-document-text-geometry"|"exact-selected-serialized-source-text"|"attributed-original-document-text")||q.authority.contains("ocr-hypothesis")||q.authority=="native-source-recording-visual-text-recognition-hypothesis"))else{continue;};
  if label_key(&t.text)!=expected||!source_role_identity::cue_can_name(o,t){continue;}
  let Ok(mut r)=serde_json::from_value::<Vec<SourceRef>>(a["actualOriginalSourceFactReferences"].clone())else{continue;};r.extend(t.source_facts.clone());let r=proof(r);
  if !r.is_empty()&&r.iter().all(|r|live.valid(r)){out.push(Label{target:id.into(),origin:label_id.into(),phrase:expected.into(),source_text:t.text.clone(),refs:r,owner_attribution:None,owner_source:None,owner_utterance_digest:None});}
 }
 // Owner attribution is source-bound, independently corroborated and
 // revalidated. It may name a concept never seen in any source caption.
 // Earlier negative corrections do not turn other instances into negatives.
 for r in source_scene_owner_roles::anchors(s){
  let(Some(id),Some(phrase),Some(origin),Some(utterance),Some(owner_source))=(r["actualOriginalSourceOccurrenceId"].as_str(),r["actualOwnerAttributedRolePhrase"].as_str(),r["actualSourceRoleCorrectionId"].as_str(),r["actualOriginalOwnerUtterance"].as_str(),r["actualOriginalOwnerUtteranceSource"].as_str())else{continue;};
  let Some(o)=scene.occurrences.get(id)else{continue;};
  if r["actualExactOriginalSourceOccurrenceDigest"]!=fingerprint(&json!([o.source_root,o.source_node,o.scope,o.source_facts,o.normalized_bounds,o.source_interval]))||r["actualOriginalOwnerUtteranceSha256"]!=asterion_store::persistence::hash(utterance.as_bytes()){continue;}
  let Ok(mut rr)=serde_json::from_value::<Vec<SourceRef>>(r["actualExactOriginalSourceFactReferences"].clone())else{continue;};
  rr.extend(r["actualIndependentOriginalSourceStructureWitnesses"].as_array().into_iter().flatten().flat_map(|v|v["actualIndependentSourceStructureFactReferences"].as_array().into_iter().flatten()).filter_map(|v|serde_json::from_value::<SourceRef>(v.clone()).ok()));
  let rr=proof(rr);let phrase=label_key(phrase);
  if !phrase.is_empty()&&!rr.is_empty()&&rr.iter().all(|r|live.valid(r)){out.push(Label{target:id.into(),origin:origin.into(),phrase:phrase.clone(),source_text:phrase,refs:rr,owner_attribution:Some(origin.into()),owner_source:Some(owner_source.into()),owner_utterance_digest:Some(asterion_store::persistence::hash(utterance.as_bytes()))});}
 }
 out.sort_by(|a,b|(&a.target,&a.phrase,&a.origin).cmp(&(&b.target,&b.phrase,&b.origin)));out.dedup_by(|a,b|a.target==b.target&&a.phrase==b.phrase&&a.origin==b.origin);out
}
fn valid_experience(e:&Experience,phrase:&str,live:&Live<'_>,owners:&BTreeSet<String>,negatives:&BTreeSet<(String,String)>,retain_dormant:bool)->bool {
 !e.positives.is_empty()&&!e.controls.is_empty()&&!e.labels.is_empty()
 &&all_samples(e).all(|p|p.scope==e.scope&&!p.refs.is_empty()&&!p.features.is_empty()&&p.features.iter().all(|(k,v)|feature_family(k).is_some()&&v.is_finite()&&v.abs()<=1.))
 &&e.labels.iter().all(|l|l.phrase==phrase&&!l.refs.is_empty()&&!negatives.contains(&(l.target.clone(),l.phrase.clone()))&&l.owner_attribution.as_ref().is_none_or(|id|owners.contains(id)&&l.owner_source.as_ref().is_some_and(|s|!s.is_empty())&&l.owner_utterance_digest.as_ref().is_some_and(|d|valid_pin(d)))&&e.positives.iter().any(|p|p.id==l.target))
 &&e.positives.iter().all(|p|e.labels.iter().any(|l|l.target==p.id))
 &&refs(e).all(|r|if retain_dormant{live.not_contradicted(r)}else{live.valid(r)})
}
fn model_id(m:&Model)->String{fingerprint(&(&m.phrase,&m.channel,&m.weights,&m.examples,&m.held,m.positive_floor,m.control_ceiling,m.minimum_margin,m.minimum_coverage))}
fn valid_model(m:&Model,live:&Live<'_>,owners:&BTreeSet<String>,negatives:&BTreeSet<(String,String)>,retain_dormant:bool)->bool{
 m.id==model_id(m)&&m.examples.len()>=3&&m.held.len()==m.examples.len()&&!m.weights.is_empty()
 &&m.weights.iter().all(|(k,w)|feature_family(k).is_some()&&w.is_finite())&&m.control_ceiling<m.positive_floor&&m.minimum_margin>0.&&m.minimum_coverage>0.
 &&m.examples.iter().enumerate().all(|(i,e)|valid_experience(e,&m.phrase,live,owners,negatives,retain_dormant)&&m.examples.iter().take(i).all(|x|independent(x,e)))
}
fn channel(k:&str,mode:&str)->bool{mode=="joint"||feature_family(k)==Some(mode)}
fn fit(rows:&[&Experience],mode:&str,work:&mut u64,c:&AtomicBool)->Result<Option<Features>,String>{
 let mut keys=BTreeSet::new();for e in rows{for p in all_samples(e){if !charge(work,p.features.len()as u64){return Ok(None);}keys.extend(p.features.keys().filter(|k|channel(k,mode)).cloned());}}
 let n=rows.iter().map(|e|e.positives.len() as u64+e.controls.len()as u64).fold(0u64,u64::saturating_add);
 if !charge(work,n.saturating_mul(keys.len()as u64)){return Ok(None);}
 let mut weights=Features::new();for k in keys{stop(c)?;
  // Only dimensions observed for every training participant contribute.
  // Distinct source groups have equal influence regardless of crop count.
  let mut total=0.;let mut complete=true;for e in rows{
   let avg=|samples:&[Sample]|->Option<f64>{Some(samples.iter().map(|x|value(x,&k)).collect::<Option<Vec<_>>>()?.into_iter().sum::<f64>()/samples.len()as f64)};
   let(Some(a),Some(b))=(avg(&e.positives),avg(&e.controls))else{complete=false;break;};total+=a-b;
  }if complete&&total.abs()>f64::EPSILON{weights.insert(k,total/rows.len()as f64);}
 }
 let mass=weights.values().map(|w|w.abs()).sum::<f64>();if mass<=f64::EPSILON{return Ok(None);}for w in weights.values_mut(){*w/=mass;}Ok(Some(weights))
}
struct Comparison {scores:Vec<f64>,coverage:f64,keys:Vec<String>}
fn compare(weights:&Features,samples:&[&Sample],work:&mut u64,c:&AtomicBool)->Result<Option<Comparison>,String>{
 if samples.is_empty()||!charge(work,(samples.len() as u64).saturating_mul(weights.len()as u64)){return Ok(None);}
 let mut used=Vec::new();let mut coverage=0.;let mut scores=vec![0.;samples.len()];
 for(k,w)in weights{stop(c)?;let Some(values)=samples.iter().map(|s|value(s,k)).collect::<Option<Vec<_>>>()else{continue;};coverage+=w.abs();used.push(k.clone());for(i,v)in values.into_iter().enumerate(){scores[i]+=v*w;}}
 if coverage<=f64::EPSILON{return Ok(None);}for s in &mut scores{*s/=coverage;}Ok(Some(Comparison{scores,coverage,keys:used}))
}
fn evaluate(weights:&Features,e:&Experience,work:&mut u64,c:&AtomicBool)->Result<Option<(f64,f64,Comparison)>,String>{
 let rows=all_samples(e).collect::<Vec<_>>();let Some(cmp)=compare(weights,&rows,work,c)?else{return Ok(None);};let pos=cmp.scores[..e.positives.len()].iter().copied().fold(f64::INFINITY,f64::min);let neg=cmp.scores[e.positives.len()..].iter().copied().fold(f64::NEG_INFINITY,f64::max);Ok(Some((pos,neg,cmp)))
}
fn candidate(phrase:&str,rows:&[Experience],mode:&str,work:&mut u64,c:&AtomicBool)->Result<Option<Model>,String>{
 let(mut floor,mut ceiling,mut margin,mut coverage)=(f64::INFINITY,f64::NEG_INFINITY,f64::INFINITY,1f64);let mut held=Vec::new();
 for(i,e)in rows.iter().enumerate(){stop(c)?;let fit_rows=rows.iter().enumerate().filter(|(j,_)|i!=*j).map(|(_,x)|x).collect::<Vec<_>>();let Some(w)=fit(&fit_rows,mode,work,c)?else{return Ok(None);};
  let Some((p,n,cmp))=evaluate(&w,e,work,c)?else{return Ok(None);};if p<=n{return Ok(None);}floor=floor.min(p);ceiling=ceiling.max(n);margin=margin.min(p-n);coverage=coverage.min(cmp.coverage);
  held.push(json!({"actualExcludedOriginalRoleExperienceDigest":fingerprint(e),"actualHeldSourceRootSet":root_set(e),"actualHeldRoleAssociationMargin":p-n,"actualHeldLowestAttributedRoleScore":p,"actualHeldHighestUnattributedAlternativeScore":n,"actualHeldSharedObservedFeatureWeight":cmp.coverage,"actualHeldActualComparedFeatureKeys":cmp.keys,"actualHeldSourceExcludedFitWeights":w,"actualIndependentSourceEntireGroupExcluded":true}));
 }
 if floor<=ceiling{return Ok(None);}
 let Some(weights)=fit(&rows.iter().collect::<Vec<_>>(),mode,work,c)?else{return Ok(None);};
 // The retained full-group representation must remain compatible with
 // held absolute calibration; never extrapolate relative ranks into a
 // binary source class without a common held score separation.
 for e in rows{let Some((p,n,cmp))=evaluate(&weights,e,work,c)?else{return Ok(None);};floor=floor.min(p);ceiling=ceiling.max(n);margin=margin.min(p-n);coverage=coverage.min(cmp.coverage);}
 if floor<=ceiling||margin<=0.||coverage<=0.{return Ok(None);}
 let mut m=Model{id:String::new(),phrase:phrase.into(),channel:mode.into(),weights,examples:rows.to_vec(),held,positive_floor:floor,control_ceiling:ceiling,minimum_margin:margin,minimum_coverage:coverage};m.id=model_id(&m);Ok(Some(m))
}
/// A partial visual observation need not share every feature with every
/// other region in the scene. The missing feature is not zero. Recalibrate
/// the exact observed subspace against each *source-disjoint* held fold,
/// then compare the independently observed current role on that same
/// subspace. Neither current identity nor current ranking enters the fit.
#[derive(Clone)]struct Calibration{weights:Features,floor:f64,ceiling:f64,margin:f64,coverage:f64,held:Vec<Value>}
fn masked(weights:&Features,keys:&[String])->Option<Features>{let mut out=Features::new();for k in keys{let v=*weights.get(k)?;out.insert(k.clone(),v);}let mass=out.values().map(|w|w.abs()).sum::<f64>();if !mass.is_finite()||mass<=f64::EPSILON{return None;}for w in out.values_mut(){*w/=mass;}Some(out)}
fn calibration(m:&Model,keys:&[String],held_fit:&mut BTreeMap<usize,Features>,work:&mut u64,c:&AtomicBool)->Result<Option<Calibration>,String>{
 let Some(weights)=masked(&m.weights,keys)else{return Ok(None)};let coverage=keys.iter().filter_map(|k|m.weights.get(k)).map(|w|w.abs()).sum::<f64>();let mut floor=f64::INFINITY;let mut ceiling=f64::NEG_INFINITY;let mut margin=f64::INFINITY;let mut held=Vec::new();
 for(i,e)in m.examples.iter().enumerate(){stop(c)?;if !charge(work,keys.len()as u64){return Ok(None);}
  if !held_fit.contains_key(&i){
   // Fold weights in a newly produced model are themselves hashed into
   // model identity; recover the same fold from original examples when a
   // retained incumbent predates their storage.
   let prior=m.held.get(i).filter(|r|r["actualIndependentSourceEntireGroupExcluded"]==true&&r["actualExcludedOriginalRoleExperienceDigest"]==fingerprint(e)).and_then(|r|serde_json::from_value::<Features>(r["actualHeldSourceExcludedFitWeights"].clone()).ok()).filter(|w|!w.is_empty()&&w.values().all(|v|v.is_finite()));
   let w=if let Some(w)=prior{w}else{let rows=m.examples.iter().enumerate().filter(|(j,_)|i!=*j).map(|(_,x)|x).collect::<Vec<_>>();let Some(w)=fit(&rows,&m.channel,work,c)?else{return Ok(None)};w};held_fit.insert(i,w);
  }
  let Some(w)=held_fit.get(&i).and_then(|w|masked(w,keys))else{return Ok(None)};let Some((p,n,cmp))=evaluate(&w,e,work,c)?else{return Ok(None)};if cmp.keys.as_slice()!=keys||cmp.coverage<1.-1e-10||p<=n{return Ok(None);}
  floor=floor.min(p);ceiling=ceiling.max(n);margin=margin.min(p-n);
  held.push(json!({"actualIndependentExcludedSourceExperience":fingerprint(e),"actualHeldSourceExcludedFitSubspaceDigest":fingerprint(&w),"actualHeldRoleScoreFloor":p,"actualHeldAlternativeScoreCeiling":n,"actualHeldSubspaceMargin":p-n,"actualCurrentSourceNotIncludedInFit":true}));
 }
 // Validate the full retained model's exact masked scores against the same
 // original evidence. Renormalizing a model alone cannot supply calibration.
 for e in &m.examples{let Some((p,n,cmp))=evaluate(&weights,e,work,c)?else{return Ok(None)};if cmp.keys.as_slice()!=keys||cmp.coverage<1.-1e-10||p<=n{return Ok(None);}floor=floor.min(p);ceiling=ceiling.max(n);margin=margin.min(p-n);}
 if floor<=ceiling||margin<=0.{return Ok(None);}Ok(Some(Calibration{weights,floor,ceiling,margin,coverage,held}))
}
fn distinctly_observed(scene:&Scene,index:&BTreeMap<(String,String),Vec<&Relation>>,a:&Sample,b:&Sample)->bool{
 // An exact existing observer alias or an unresolved duplicate projection
 // cannot serve as a separate contrasting example for the attributed role.
 // This does not merge physical identity or eliminate unrelated overlapping
 // roles from the candidate inventory.
 if a.root==b.root&&a.node==b.node&&a.scope==b.scope&&a.bounds==b.bounds{return false;}
 let(Some(x),Some(y))=(scene.occurrences.get(&a.id),scene.occurrences.get(&b.id))else{return false;};if x.scope!=y.scope{return true;}
 let key=if a.id<=b.id{(a.id.clone(),b.id.clone())}else{(b.id.clone(),a.id.clone())};let relations=index.get(&key).map(Vec::as_slice).unwrap_or(&[]);
 super::super::source_unified_scene_reasoning::exact_original_observer_projection_alias(x,y,relations).is_none()&&super::super::source_unified_scene_reasoning::unresolved_original_observer_projection_alias(x,y,relations).is_none()
}
pub(super) fn analyze(scene:&Scene,s:&Interaction,structural:&Value,grant:&Value,c:&AtomicBool)->Result<(Value,Vec<Proposal>,Vec<Value>),String>{
 let old=&s.discourse[KEY]["actualStructuralRoleConceptExperience"];
 let live=Live::new(s)?;let total_memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let memory=total_memory/32;
 let mut work=grant["work"].as_u64().unwrap_or(10000)/6;let mut inventory_work=work/3;work-=inventory_work;
 let revisions=source_scene_owner_roles::retained_revision_rows(s);let owners=source_scene_owner_roles::anchors(s).iter().filter_map(|r|r["actualSourceRoleCorrectionId"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();let retained_owners=revisions.iter().filter(|r|r["actualOwnerAttributedRoleNegativePolarity"]!=true).filter_map(|r|r["actualSourceRoleCorrectionId"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 let negatives=revisions.iter().filter(|r|r["actualOwnerAttributedRoleNegativePolarity"]==true).filter_map(|r|Some((r["actualOriginalSourceOccurrenceId"].as_str()?.to_owned(),label_key(r["actualOwnerAttributedRolePhrase"].as_str()?)))).collect::<BTreeSet<_>>();
 let mut retained=BTreeMap::<String,Retained>::new();for v in old["actualRetainedStructuralRoleModels"].as_array().into_iter().flatten(){let Ok(mut r)=serde_json::from_value::<Retained>(v.clone())else{continue;};if !valid_model(&r.active,&live,&retained_owners,&negatives,true){if let Some(p)=r.predecessor.take().filter(|p|valid_model(p,&live,&retained_owners,&negatives,true)){r.active=p;}else{continue;}}if r.predecessor.as_ref().is_some_and(|p|!valid_model(p,&live,&retained_owners,&negatives,true)){r.predecessor=None;}retained.insert(r.active.phrase.clone(),r);}
 let mut cohort=BTreeMap::<String,Pending>::new();for v in old["actualPendingStructuralRoleExperiences"].as_array().into_iter().flatten(){let Ok(mut p)=serde_json::from_value::<Pending>(v.clone())else{continue;};p.examples.retain(|e|valid_experience(e,&p.phrase,&live,&retained_owners,&negatives,true));if !p.examples.is_empty(){cohort.insert(p.phrase.clone(),p);}}
 let labels=original_label_rows(scene,s,structural,&live);
 if labels.is_empty()&&retained.is_empty(){let state=json!({"schema":SCHEMA,"actualStructuralRoleMemoryUpdateComplete":true,"actualRetainedStructuralRoleModels":[],"actualPendingStructuralRoleExperiences":cohort.into_values().collect::<Vec<_>>(),"actualOriginalIndependentAttributions":0,"actualCurrentSourceRoleRecognitionAlternatives":[]});return Ok((state,vec![],vec![]));}
 let profiles=super::super::source_native_composition_features::collect(scene,&mut inventory_work,total_memory/35,c)?;work=work.saturating_add(inventory_work);
 let mut scopes=BTreeMap::<Scope,Vec<Sample>>::new();let mut incomplete=BTreeSet::<Scope>::new();
 for o in scene.occurrences.values().filter(|o|eligible(o)){
  stop(c)?;let Some(p)=profiles.get(&o.id).and_then(|p|sample(scene,p,o,&live))else{incomplete.insert(o.scope.clone());continue;};
  // Retain distinct exact source endpoints even when they are aliases;
  // supervision and downstream canonical binding may select either.
  scopes.entry(p.scope.clone()).or_default().push(p);
 }
 let mut alias_index=BTreeMap::<(String,String),Vec<&Relation>>::new();for rel in scene.relations.values(){let key=if rel.from<=rel.to{(rel.from.clone(),rel.to.clone())}else{(rel.to.clone(),rel.from.clone())};alias_index.entry(key).or_default().push(rel);}
 let mut grouped=BTreeMap::<(Scope,String),Vec<Label>>::new();for l in labels{if negatives.contains(&(l.target.clone(),l.phrase.clone())){continue;}if let Some(o)=scene.occurrences.get(&l.target){grouped.entry((o.scope.clone(),l.phrase.clone())).or_default().push(l);}}
 let independent_attributions=grouped.values().map(Vec::len).sum::<usize>();let mut deferred=Vec::new();let mut pending_bytes=0u64;
 for((scope,phrase),ls)in grouped{stop(c)?;if incomplete.contains(&scope){deferred.push(json!({"actualSourceScope":scope,"conditionalRolePhrase":phrase,"actualReason":"incomplete-original-role-profile-inventory"}));continue;}
  let Some(ps)=scopes.get(&scope)else{continue;};if !charge(&mut work,(ps.len()as u64).saturating_mul(ls.len()as u64+1)){deferred.push(json!({"actualSourceScope":scope,"conditionalRolePhrase":phrase,"actualReason":"role-experience-work-deferred"}));continue;}
  let positives=ps.iter().filter(|p|ls.iter().any(|l|l.target==p.id)).cloned().collect::<Vec<_>>();
  let mut controls=Vec::new();let mut controls_complete=true;for p in ps{if !charge(&mut work,(positives.len()+controls.len()).max(1)as u64){controls_complete=false;break;}if positives.iter().all(|x|distinctly_observed(scene,&alias_index,x,p))&&controls.iter().all(|x|distinctly_observed(scene,&alias_index,x,p)){controls.push(p.clone());}}if !controls_complete{deferred.push(json!({"conditionalRolePhrase":phrase,"actualReason":"canonicalRoleContrastInventoryResourceDeferred"}));continue;}
  let e=Experience{positives,controls,labels:ls,scope};if !valid_experience(&e,&phrase,&live,&owners,&negatives,false){continue;}
  let size=bytes(&json!(e))?;if pending_bytes.saturating_add(size)>memory/2{deferred.push(json!({"conditionalRolePhrase":phrase,"actualReason":"original-role-experience-memory-deferred"}));continue;}pending_bytes+=size;
  let p=cohort.entry(phrase.clone()).or_insert_with(||Pending{phrase:phrase.clone(),examples:vec![],previously_compared:String::new()});
  if p.examples.iter().all(|v|independent(v,&e)){p.examples.push(e);}else if let Some(old)=p.examples.iter_mut().find(|v|!independent(v,&e)&&v.scope==e.scope){if old.labels.len()<e.labels.len()&&old.labels.iter().all(|l|e.labels.iter().any(|x|x.target==l.target&&x.origin==l.origin)){*old=e;}}
 }
 let mut selection=Vec::new();
 for p in cohort.values_mut(){stop(c)?;let prior=retained.get(&p.phrase).cloned();let mut rows=prior.as_ref().map(|r|r.active.examples.clone()).unwrap_or_default();for e in &p.examples{if rows.iter().all(|v|independent(v,e)){rows.push(e.clone());}}
  if rows.iter().any(|e|!valid_experience(e,&p.phrase,&live,&owners,&negatives,false)){deferred.push(json!({"conditionalRolePhrase":p.phrase,"actualReason":"original-source-evidence-currently-unavailable-retained-dormant-not-trained"}));continue;}if rows.len()<3||prior.as_ref().is_some_and(|r|rows.len()==r.active.examples.len()){continue;}
  let signature=fingerprint(&rows);if p.previously_compared==signature{continue;}let mut candidates=Vec::new();let mut complete=true;
  for mode in ["appearance","shape","composition","context","joint"]{stop(c)?;let before=work;let result=candidate(&p.phrase,&rows,mode,&mut work,c)?;if let Some(m)=result{candidates.push(m);}else if work==before||work<rows.len()as u64{complete=false;break;}}
  if !complete{deferred.push(json!({"conditionalRolePhrase":p.phrase,"actualReason":"source-disjoint-competitive-fit-resource-deferred"}));continue;}
  p.previously_compared=signature;
  candidates.sort_by(|a,b|(b.positive_floor-b.control_ceiling).total_cmp(&(a.positive_floor-a.control_ceiling)).then(b.minimum_margin.total_cmp(&a.minimum_margin)).then(b.minimum_coverage.total_cmp(&a.minimum_coverage)));
  let Some(next)=candidates.into_iter().next()else{continue;};
  let mut prior_competition=Vec::new();let accept=if let Some(r)=&prior{
   // Neither contender sees newly acquired source groups during this
   // replacement check. A stronger held calibration and no loss of
   // previously validated separation are required.
   let fresh=rows.iter().filter(|e|r.active.examples.iter().all(|x|independent(x,e))).collect::<Vec<_>>();
   let basis=r.active.examples.iter().collect::<Vec<_>>();let contender=fit(&basis,&next.channel,&mut work,c)?;let mut wins=!fresh.is_empty()&&contender.is_some()&&next.positive_floor-next.control_ceiling>=r.active.positive_floor-r.active.control_ceiling&&next.minimum_margin>=r.active.minimum_margin&&next.minimum_coverage>=r.active.minimum_coverage;let mut improved=next.minimum_margin>r.active.minimum_margin||next.positive_floor-next.control_ceiling>r.active.positive_floor-r.active.control_ceiling;
   if let Some(w)=contender{for e in fresh{let old_eval=evaluate(&r.active.weights,e,&mut work,c)?;let new_eval=evaluate(&w,e,&mut work,c)?;match(old_eval,new_eval){(Some((a,b,oc)),Some((x,y,nc)))=>{wins&=x>y&&x-y>=a-b&&nc.coverage>=oc.coverage;improved|=x-y>a-b;prior_competition.push(json!({"actualIndependentNewRoleExperience":fingerprint(e),"actualPreviousRoleContrast":a-b,"actualSuccessorRoleContrast":x-y,"actualBothExcludedNewExperienceFromFit":true}));},_=>wins=false}}}wins&&improved
  }else{true};
  selection.push(json!({"conditionalRolePhrase":p.phrase,"actualCandidateStructuralModelId":next.id,"actualModelSourceDisjointHeldGroupCount":next.held.len(),"actualSelectedObservedFeatureChannel":next.channel,"actualComparedNativeStructuredRepresentationChannels":["appearance","shape","composition","context","joint"],"actualIndependentCompetitiveReplacement":prior_competition,"actualNewRoleModelAdmitted":accept}));
  if accept{retained.insert(p.phrase.clone(),Retained{active:next,predecessor:prior.map(|r|r.active)});p.examples.clear();}
 }
 cohort.retain(|_,p|!p.examples.is_empty());
 let mut proposals=Vec::new();let mut transfers=Vec::new();let mut alternative_rows=Vec::new();let mut result_bytes=0u64;
 for r in retained.values(){stop(c)?;let m=&r.active;if !valid_model(m,&live,&owners,&negatives,false){deferred.push(json!({"conditionalRolePhrase":m.phrase,"actualReason":"previous-original-source-not-currently-admitted-model-dormant"}));continue;}
  let mut held_fit=BTreeMap::<usize,Features>::new();let mut calibrated=BTreeMap::<Vec<String>,Option<Calibration>>::new();
  for(scope,ps)in &scopes{stop(c)?;let mut candidates=Vec::new();let mut complete=true;let mut observed=0usize;
   // Preserve the formerly validated common-basis comparison where it is
   // applicable; a missing feature in a different object no longer
   // invalidates all other independently observed role candidates.
   let shared=if !incomplete.contains(scope)&&ps.iter().all(|p|current_disjoint(m,p)){compare(&m.weights,&ps.iter().collect::<Vec<_>>(),&mut work,c)?}else{None};
   for (ordinal,p) in ps.iter().enumerate(){stop(c)?;if !current_disjoint(m,p){complete=false;continue;}
    let usable_common=shared.as_ref().filter(|x|x.coverage+1e-12>=m.minimum_coverage);let keys=if let Some(common)=usable_common{common.keys.clone()}else{let Some(cmp)=compare(&m.weights,&[p],&mut work,c)?else{complete=false;continue;};cmp.keys};
    let (score,floor,ceiling,coverage,proof_row)=if let Some(common)=usable_common{
      (common.scores[ordinal],m.positive_floor,m.control_ceiling,common.coverage,json!({"actualRetainedCommonObservedFeatureCalibration":true,"actualOriginalScopeProfileInventoryComplete":true}))
     }else{
      if !calibrated.contains_key(&keys){let result=calibration(m,&keys,&mut held_fit,&mut work,c)?;if result.is_none(){complete=false;}calibrated.insert(keys.clone(),result);}
      let Some(cal)=calibrated.get(&keys).and_then(Option::as_ref)else{complete=false;candidates.push(json!({"actualOriginalRoleOccurrenceId":p.id,"actualRoleScoreWithinHeldAttributedRange":Value::Null,"actualCurrentObservedFeatureKeys":keys,"actualSemanticRoleUnresolvedForUncalibratedObservedSubspace":true}));continue;};
      let Some(correct)=compare(&cal.weights,&[p],&mut work,c)?else{complete=false;continue;};if correct.keys!=keys||correct.coverage<1.-1e-10{complete=false;continue;}
      (correct.scores[0],cal.floor,cal.ceiling,cal.coverage,json!({"actualIndependentOriginalSourceHeldMaskedRoleCalibration":cal.held,"actualExactCalibratedObservedSubspaceKeys":keys,"actualMaskedRoleMinimumIndependentHeldMargin":cal.margin,"actualOriginallyObservedFeatureMass":cal.coverage,"actualMissingFeatureNotNegativeOrImputed":true}))
     };
    observed+=1;let threshold=(floor+ceiling)*0.5;let supported=score>=floor&&score>threshold;
    candidates.push(json!({"actualOriginalRoleOccurrenceId":p.id,"actualSourceRoleProjectionScope":p.scope,"actualSourceRoleMatchScore":score,"actualRoleScoreWithinHeldAttributedRange":supported,"actualOriginalSourceQualifiedObservedSubspace":proof_row,"actualOtherInterpretationsRetained":true}));if !supported{continue;}
    let mut rr=p.refs.clone();rr.extend(m.examples.iter().flat_map(refs).cloned());let rr=proof(rr);
    let transfer=json!({"actualLearnedNativeConceptId":m.id,"conditionalSourceRolePhrase":m.phrase,"actualNewOriginalSourceOccurrence":p.id,"actualNewOriginalSourceRoleProjectionDigest":fingerprint(&(&p.root,&p.scope,&p.node,p.bounds)),"actualCurrentSourceModality":"native-original-structured-role-observation","actualOriginalSourceFactReferences":rr,"actualSourceDisjointHeldRoleAssociationScore":score,"actualSharedObservedFeatureWeight":coverage,"actualSharedObservedFeatureKeys":keys,"actualIndependentOriginalSourceRoleObservedSubspaceCalibration":proof_row,"actualSourceAssociationNotPhysicalClassIdentity":true});
    let cost=bytes(&transfer)?;if result_bytes.saturating_add(cost)>memory/2{complete=false;deferred.push(json!({"conditionalRolePhrase":m.phrase,"actualSourceScope":scope,"actualReason":"original-role-transfer-output-resource-deferred"}));continue;}result_bytes+=cost;transfers.push(transfer);proposals.push((p.id.clone(),m.phrase.clone(),rr,m.id.clone()));
   }
   let row=json!({"actualLearnedNativeConceptId":m.id,"conditionalSourceRolePhrase":m.phrase,"actualSourceScope":scope,"actualSourceCandidateRoleScores":candidates,"actualAllAdmittedOriginalRoleProfilesCompared":complete&&observed==ps.len()&&!incomplete.contains(scope),"actualObservedSourceRoleProfileCount":observed,"actualSourceRoleProfileCount":ps.len(),"actualHeldPositiveScoreFloor":m.positive_floor,"actualHeldUnattributedAlternativeScoreCeiling":m.control_ceiling,"actualSharedObservedFeatureWeight":shared.as_ref().map(|x|x.coverage),"actualDifferentObservedRoleSubspacesNotComparableWithoutCalibration":true,"actualUnmentionedRoleNotClassNegative":true});let cost=bytes(&row)?;if result_bytes.saturating_add(cost)<=memory/2{result_bytes+=cost;alternative_rows.push(row);}
  }
 }
 let state=json!({"schema":SCHEMA,"actualStructuralRoleMemoryUpdateComplete":true,"actualRetainedStructuralRoleModels":retained.into_values().collect::<Vec<_>>(),"actualPendingStructuralRoleExperiences":cohort.into_values().collect::<Vec<_>>(),"actualOriginalIndependentAttributions":independent_attributions,"actualCompetitiveStructuralRoleModelSelection":selection,"actualCurrentSourceRoleRecognitionAlternatives":alternative_rows,"actualSourceRecognitionResourcesDeferred":deferred,"actualMissingFeatureIsUnknownExceptObservedCompleteContextCount":true,"actualSemanticRoleTransferNotPhysicalClassIdentity":true});
 if bytes(&state)?.saturating_add(bytes(&json!(transfers))?)>memory{return Ok((json!({"schema":SCHEMA,"actualStructuralRoleMemoryUpdateComplete":false,"actualResourceDeferredOriginalRoleExperience":true}),vec![],vec![]));}
 Ok((state,proposals,transfers))
}

fn experience_dependencies(e:&Experience)->BTreeSet<String>{refs(e).map(ref_root).map(str::to_owned).chain(e.labels.iter().filter_map(|l|l.owner_source.clone())).collect()}
pub(super) fn roots(v:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();for r in v["actualRetainedStructuralRoleModels"].as_array().into_iter().flatten().filter_map(|v|serde_json::from_value::<Retained>(v.clone()).ok()){for m in std::iter::once(r.active).chain(r.predecessor){for e in &m.examples{out.extend(experience_dependencies(e));}}}for p in v["actualPendingStructuralRoleExperiences"].as_array().into_iter().flatten().filter_map(|v|serde_json::from_value::<Pending>(v.clone()).ok()){for e in &p.examples{out.extend(experience_dependencies(e));}}out}
pub(super) fn surviving(v:&Value,removed:&BTreeSet<String>)->Value{if !v.is_object(){return Value::Null;}let mut active=Vec::new();let survives=|m:&Model|m.id==model_id(m)&&m.examples.iter().all(|e|experience_dependencies(e).is_disjoint(removed));for x in v["actualRetainedStructuralRoleModels"].as_array().into_iter().flatten(){let Ok(mut r)=serde_json::from_value::<Retained>(x.clone())else{continue;};if !survives(&r.active){if let Some(p)=r.predecessor.take().filter(survives){r.active=p;}else{continue;}}if r.predecessor.as_ref().is_some_and(|p|!survives(p)){r.predecessor=None;}active.push(r);}let mut pending=Vec::new();for x in v["actualPendingStructuralRoleExperiences"].as_array().into_iter().flatten(){let Ok(mut p)=serde_json::from_value::<Pending>(x.clone())else{continue;};let before=p.examples.len();p.examples.retain(|e|experience_dependencies(e).is_disjoint(removed));if before!=p.examples.len(){p.previously_compared.clear();}if !p.examples.is_empty(){pending.push(p);}}json!({"schema":SCHEMA,"actualRetainedStructuralRoleModels":active,"actualPendingStructuralRoleExperiences":pending})}
