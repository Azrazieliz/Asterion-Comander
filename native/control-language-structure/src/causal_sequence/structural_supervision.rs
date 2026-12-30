//! Native auxiliary structural objective over actual original annotated
//! source-token spans. The role head shares the causal recurrent/attention
//! representation with token prediction; it is not a parallel external
//! classifier or synthetic question/answer label inventory.
use super::*;
#[derive(Clone,Serialize,Deserialize)]pub struct StructuralRoleTarget{pub byte_start:usize,pub byte_end:usize,pub original_text:String,pub role:String}
impl StructuralRoleTarget{pub(super) fn size(&self)->usize{self.original_text.len()+self.role.len()+32}}
pub(super) fn validate_row(row:&Example)->Result<()> {let mut last=0;for r in &row.structural_roles{if r.byte_start<last||r.byte_start>=r.byte_end||row.text.get(r.byte_start..r.byte_end)!=Some(r.original_text.as_str())||r.role.is_empty()||r.role.len()>160{return Err("E_INTEGRITY: original structural role source span or identity".into());}last=r.byte_end;}Ok(())}
pub(super) fn vocabulary(rows:&[Example],classes:usize)->Result<Vec<String>>{let mut labels=BTreeSet::new();for row in rows{validate_row(row)?;for r in &row.structural_roles{labels.insert(r.role.clone());}}if classes==0{return Ok(vec![]);}if labels.len()!=classes{return Err("E_INPUT: exact original fitting structural role class inventory differs from reviewed architecture".into());}Ok(labels.into_iter().collect())}
 /// A new original fitting cohort may introduce roles never seen by the
 /// incumbent. Preserve the union, even if the new cohort contains no
 /// examples of a rare prior role. The exact approved extent remains a
 /// physical resource condition, not a predefined semantic vocabulary.
 pub(super) fn expanded_vocabulary(m:&Checkpoint,rows:&[Example],classes:usize)->Result<Vec<String>>{
  let mut labels=m.role_labels.iter().cloned().collect::<BTreeSet<_>>();
  for row in rows{validate_row(row)?;labels.extend(row.structural_roles.iter().map(|r|r.role.clone()));}
  if labels.len()!=classes{return Err("E_INPUT: requested structural role extent must cover the exact incumbent and original fitting role union".into());}
  Ok(labels.into_iter().collect())
 }
 pub(super) fn grow(m:&mut Checkpoint,labels:Vec<String>,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Value>{
  cancelled(c)?;let old_classes=m.role_labels.len();
  if m.context_adapter.is_some()||m.context_expert.is_some()||m.quantized.is_some()||m.fit_cursor.is_some()||m.updates==0||labels.len()<=old_classes||labels.windows(2).any(|x|x[0]>=x[1])||labels.iter().any(|r|r.is_empty()||r.len()>160)||m.role_labels.iter().any(|r|labels.binary_search(r).is_err()){
   return Err("E_SCOPE: complete exact numerical predecessor and strictly expanded original role union required".into());
  }
  m.valid(memory,*work,false)?;
  let old_n=m.parameter_count();let d=m.config.width;let start=m.structural_role_offset();let old_bias=m.bias();
  let mut config=m.config.clone();config.structural_role_classes=labels.len();let new_n=config.parameters(m.pieces.len())?;
  let old_resident=(old_n as u64).saturating_mul(4).saturating_add(if m.config.adaptive_optimizer{adaptive_optimizer::extent(old_n)}else{0});
  let new_memory=memory.checked_sub(old_resident).ok_or("E_RESOURCE: preserve complete native predecessor during structural expansion")?;
  config.check_adaptive_fit(m.pieces.len(),new_memory,*work,0)?;
  take_work(work,(old_n as u64).saturating_add(new_n as u64).saturating_mul(2))?;
  let mut weights=vec![0.;new_n];let new_bias=new_n-m.pieces.len();
  let mut segments=vec![(0,0,start)];
  let mut retained_rows=0usize;
  for (old_index,role) in m.role_labels.iter().enumerate(){cancelled(c)?;let new_index=labels.binary_search(role).map_err(|_|"E_INTEGRITY: rare predecessor role lost")?;
   segments.push((start+old_index*d,start+new_index*d,d));
   segments.push((start+old_classes*d+old_index,start+labels.len()*d+new_index,1));
   retained_rows+=1;
  }
  segments.push((old_bias,new_bias,m.pieces.len()));segments.sort_by_key(|s|s.1);
  let mut merged=Vec::<(usize,usize,usize)>::new();
  for part in segments{if part.2==0{continue;}if let Some(last)=merged.last_mut(){if last.0+last.2==part.0&&last.1+last.2==part.1{last.2+=part.2;continue;}}merged.push(part);}
  if merged.iter().map(|s|s.2).sum::<usize>()!=old_n{return Err("E_INTEGRITY: expanded structural mapping omitted incumbent coefficients".into());}
  for &(old,new,count) in &merged{cancelled(c)?;weights[new..new+count].copy_from_slice(&m.weights[old..old+count]);}
  let optimizer=m.optimizer_state.as_ref().map(|state|state.remap_whole_blocks(old_n,new_n,&merged));
  let retained_blocks=optimizer.as_ref().map(AdaptiveOptimizerState::active_block_count).unwrap_or(0);
  m.config=config;m.weights=weights;m.role_labels=labels;m.optimizer_state=optimizer;
  m.valid(memory,*work,true)?;
  Ok(json!({"state":"predecessor-preserving-structural-role-candidate","originalLearnedCoefficientsPreserved":old_n,"newStructuralCoefficients":new_n-old_n,"actualPriorStructuralRoleRowsPreserved":retained_rows,"actualNewUntrainedStructuralRoles":m.role_labels.len()-old_classes,"actualExactOptimizerHistoryBlocksRetained":retained_blocks,"sharedRepresentation":true,"actualNewRoleLearningEstablished":false,"independentAssessmentRequired":true,"priorValidatedRevisionUnchanged":true,"candidateActivated":false}))
 }
/// An exact original role can terminate inside a canonical BPE piece.
/// Keep the language token stream unchanged; a partial-piece role reads
/// the actual contextual state and a distinct ordered subspan projection.
/// Legacy checkpoints retain their original exact-end-only behavior.
#[derive(Clone,Debug)]
pub(super) struct AlignedRole{pub label:usize,pub subspan:Vec<u8>,pub following:std::ops::Range<usize>}
pub(super) fn align(m:&Checkpoint,row:&Example,ids:&[usize],prefix_targets:usize)->Result<Vec<Vec<AlignedRole>>>{
 let mut result=vec![Vec::new();ids.len().saturating_sub(1)];if m.config.structural_role_classes==0||row.structural_roles.is_empty(){return Ok(result);}validate_row(row)?;let mut offset=0usize;let mut next=0;
 for(i,&id)in ids.iter().enumerate().skip(prefix_targets+1){if id==EOS{break;}let piece=m.pieces.get(id).ok_or("E_INTEGRITY: learned byte piece")?;let end=offset.checked_add(piece.len()).ok_or("E_RESOURCE: source token alignment extent")?;
  while next<row.structural_roles.len()&&row.structural_roles[next].byte_end<=end{
   let target=&row.structural_roles[next];if target.byte_end>offset&&i<result.len()&&(target.byte_end==end||m.structural_subspan_features){if let Ok(label)=m.role_labels.binary_search(&target.role){
    // Complete-piece end roles retain exactly the old representation.
    // Separate interior roles read their exact own original span bytes.
    let subspan=if target.byte_end==end{vec![]}else{target.original_text.as_bytes().to_vec()};let from=i+1;let end=if m.structural_context_features{from.saturating_add(m.config.context).min(ids.len()-1)}else{from};result[i].push(AlignedRole{label,subspan,following:from..end});
   }}next+=1;
  }offset=end;
 }
 if offset!=row.text.len(){return Err("E_INTEGRITY: exact original role byte-piece replay differs".into());}Ok(result)
}
fn subspan_weight(index:usize,length:usize)->f32{let n=length as f64;(0.5*(1.+index as f64/n)/(n+(n-1.)*0.5))as f32}
pub(super) fn role_work(m:&Checkpoint,roles:&[Vec<AlignedRole>])->u64{
 if !m.structural_subspan_features&&!m.structural_context_features{return 0;}
 roles.iter().flatten().map(|r|{let subspan=if r.subspan.is_empty(){0}else{(m.config.structural_role_classes as u64).saturating_mul(8).saturating_add((r.subspan.len()as u64).saturating_mul(24)).saturating_add(8)};let context=if m.structural_context_features{(r.following.len()as u64).saturating_mul(12).saturating_add((m.config.structural_role_classes as u64).saturating_mul(24)).saturating_add(16)}else{0};(m.config.width as u64).saturating_mul(subspan.saturating_add(context))}).fold(0u64,u64::saturating_add)
}
impl Checkpoint{
 /// Recognition of an already observed original utterance may use its
 /// following text. Keep this read-only directional projection separate
 /// from the causal token output. It reuses acquired token embeddings,
 /// with stop-gradient into suffix rows; the role classifier and causal
 /// representation still receive the full learned role objective.
 pub(super) fn exact_role_representation(&self,context:&[f32],subspan:&[u8],following:&[usize])->Vec<f32>{
  let mut out=context.to_vec();let d=self.config.width;
  for (i,&byte) in subspan.iter().enumerate(){let factor=subspan_weight(i,subspan.len());let at=usize::from(byte)*d;for j in 0..d{out[j]+=factor*self.weight(at+j);}}
  if self.structural_context_features&&!following.is_empty(){
   let n=following.len() as f32;let mass=(following.iter().enumerate().map(|(i,_)|1.0/((i+1)as f32).sqrt()).sum::<f32>()).max(1.0);
   let gain=0.75*(n/(n+1.)).sqrt()/mass;
   for(i,&id)in following.iter().enumerate(){let distance=i+1;let weight=gain/(distance as f32).sqrt();let shift=distance%d;let base=id*d;
    // Signed direction-specific coordinate rotation distinguishes a later
    // occurrence from the same lexical content in the causal prefix.
    for j in 0..d{let sign=if (j+distance)%2==0{1.}else{-1.};out[j]+=sign*weight*self.weight(base+(j+shift)%d);}
   }
  }
  out
 }
 pub(super) fn role_subspan_backward<G:gradient_storage::Sink+?Sized>(&self,subspan:&[u8],gradient:&[f32],sink:&mut G){
  let d=self.config.width;for(i,&byte)in subspan.iter().enumerate(){let factor=subspan_weight(i,subspan.len());let at=usize::from(byte)*d;for j in 0..d{sink.add(at+j,gradient[j]*factor);}}
 }
 pub(super) fn structural_role_offset(&self)->usize{self.bias()-self.config.structural_role_classes*(self.config.width+1)}
 pub(super) fn role_probabilities(&self,h:&[f32])->Vec<f32>{let d=self.config.width;let n=self.config.structural_role_classes;let start=self.structural_role_offset();let mut out=(0..n).map(|i|self.weight(start+n*d+i)+self.dot_weights(start+i*d,h)).collect::<Vec<_>>();let max=out.iter().copied().fold(f32::NEG_INFINITY,f32::max);let z=out.iter_mut().map(|v|{*v=(*v-max).exp();*v}).sum::<f32>();for v in &mut out{*v/=z;}out}
 pub(super) fn role_backward<G:gradient_storage::Sink+?Sized>(&self,h:&[f32],target:usize,mut p:Vec<f32>,grad:&mut G)->Vec<f32>{let d=self.config.width;let start=self.structural_role_offset();let n=p.len();
  if self.structural_context_features{compositional_role_error(&self.role_labels,target,&mut p);}else{p[target]-=1.;}let mut dy=vec![0.;d];for(i,&e)in p.iter().enumerate(){let e=e*0.25;let row=start+i*d;grad.add(start+n*d+i,e);numerics::axpy(grad.range_mut(row,d),h,e);numerics::axpy(&mut dy,&self.weights[row..row+d],e);}dy}
}

// Differential objective over the exact observed compositional label and
// its original annotation factors. The predicted class remains the joint
// categorical distribution, so no unseen combination becomes a qualified
// role merely because its components were observed independently.
fn role_factors(label:&str)->Option<(&str,&str,&str)>{
 let mut parts=label.splitn(3,':');let family=parts.next()?;let pos=parts.next()?;let relation=parts.next()?;
 if family!="ud"||pos.is_empty()||relation.is_empty()||pos=="*"||relation=="*"{return None;}Some((family,pos,relation))
}
/// Marginal predictions are evaluated separately on the same independent
/// original annotations. Their labels explicitly retain an open factor.
fn role_component_predictions(labels:&[String],p:&[f32])->Vec<(String,f32)>{
 let mut pos=BTreeMap::<&str,f32>::new();let mut relation=BTreeMap::<&str,f32>::new();
 for(label,&probability)in labels.iter().zip(p){if let Some((_,a,b))=role_factors(label){*pos.entry(a).or_default()+=probability;*relation.entry(b).or_default()+=probability;}}
 fn best(rows:BTreeMap<&str,f32>)->Option<(&str,f32)>{rows.into_iter().max_by(|a,b|a.1.total_cmp(&b.1).then(b.0.cmp(a.0)))}
 let mut out=Vec::new();if let Some((a,p))=best(pos){out.push((format!("ud:{a}:*"),p));}if let Some((b,p))=best(relation){out.push((format!("ud:*:{b}"),p));}out
}
fn role_component_scope(label:&str)->&'static str{let mut fields=label.splitn(3,':');let _=fields.next();match (fields.next(),fields.next()){(Some("*"),Some(_))=>"dependency-relation",(Some(_),Some("*"))=>"part-of-speech",_=>"joint"}}
fn compatible_role_component(labels:&[String],label:&str)->bool{
 if labels.binary_search(&label.to_owned()).is_ok(){return true;}
 labels.iter().filter_map(|s|role_factors(s)).any(|(_,a,b)|label==format!("ud:{a}:*")||label==format!("ud:*:{b}"))
}
fn compositional_role_error(labels:&[String],target:usize,p:&mut[f32]){
 let Some((family,pos,relation))=role_factors(&labels[target])else{p[target]-=1.;return;};
 let mut pos_mass=0f32;let mut relation_mass=0f32;for (label,&prob)in labels.iter().zip(p.iter()){
  if let Some((f,a,b))=role_factors(label){if f==family{if a==pos{pos_mass+=prob;}if b==relation{relation_mass+=prob;}}}
 }
 for(label,prob)in labels.iter().zip(p.iter_mut()){
  let original=*prob;let factors=role_factors(label);let pos_match=factors.is_some_and(|(f,a,_)|f==family&&a==pos);let rel_match=factors.is_some_and(|(f,_,b)|f==family&&b==relation);
  if pos_mass>1e-20{*prob+=0.25*(original-if pos_match{original/pos_mass}else{0.});}
  if relation_mass>1e-20{*prob+=0.25*(original-if rel_match{original/relation_mass}else{0.});}
 }
 p[target]-=1.;
}

/// Independent evaluation on original held source groups, never on a model-generated label.
/// Exact role inventory coverage and aligned targets remain distinct from accuracy.
pub(super) fn assess(q:&Value,m:&Checkpoint,mut work:u64,memory:u64,c:&AtomicBool)->Result<Value>{
 if m.config.structural_role_classes==0||m.structural_target_tokens==0||m.fit_cursor.is_some()||!m.source_inventory_complete{return Err("E_SCOPE: completed structurally supervised native fitting candidate required".into());}
 let rows:Vec<Example>=serde_json::from_value(q["rows"].clone()).map_err(|_|"E_INPUT: independent original role rows")?;
 if rows.is_empty()||rows.iter().map(Example::size).sum::<usize>() as u64>memory/16{return Err("E_RESOURCE: independent role assessment source extent".into());}
 for r in &rows{validate_row(r)?;if m.source_ids.contains(&hash(r.source.as_bytes()))||m.source_text_digests.contains(&hash(r.text.as_bytes()))||m.source_text_digests.contains(&r.content_digest()){return Err("E_SCOPE: original source overlap in role assessment".into());}}
 let max=rows.iter().map(|r|r.text.len().max(r.prefix.len())).max().unwrap_or(0);let encoder=m.encoder(max,memory,work,false);
 let mut assessment=RoleAssessment::new(m,&rows);
 for r in &rows{cancelled(c)?;take_work(&mut work,encoder.work_extent(r.prefix.len()).saturating_add(encoder.work_extent(r.text.len())))?;
  let prefix=encoder.encode(&r.prefix);let prefix_targets=prefix.len();let ids=std::iter::once(BOS).chain(prefix).chain(encoder.encode(&r.text)).chain([EOS]).collect::<Vec<_>>();let targets=align(m,r,&ids,prefix_targets)?;
  let mut state=m.initial();let mut cache=attention_cache::Cache::new();let mut right_cache=None;
  for(i,&id)in ids[..ids.len()-1].iter().enumerate(){cancelled(c)?;take_work(&mut work,attention_cache::Cache::consume_cost(m))?;state=m.step(id,&state);let top=state.last().unwrap();cache.append(m,top);if targets[i].is_empty(){continue;}
   take_work(&mut work,attention_cache::Cache::predict_cost(m,cache.len()).saturating_add(role_work(m,&targets[i..=i])).saturating_add((m.config.width*m.config.structural_role_classes)as u64))?;let output=cache.output(m,top);
   let right=if m.has_observed_role_context_learning(){
     take_work(&mut work,observed_context_learning::FrozenBlock::cost(m,&ids,i,prefix_targets+1,right_cache.as_ref()))?;
     observed_context_learning::FrozenBlock::right(&mut right_cache,m,&ids,i,prefix_targets+1,memory/8,c)?
   }else{None};
   for role in &targets[i]{let represented=observed_context_learning::merge_right(m.exact_role_representation(&output,&role.subspan,&ids[role.following.clone()]),right);assessment.observe(m,r,role.label,&represented,role.subspan.is_empty())?;}
  }
 }
 let pin=q["checkpointSha256"].as_str().ok_or("E_INPUT: exact structural assessment checkpoint")?;let part=q["originalPartition"].as_str().ok_or("E_INPUT: independent original structural partition")?;
 let mut report=assessment.receipt(pin,part,&digest_rows(&rows))?;if report.is_null(){return Err("E_SCOPE: no independently aligned original structural roles".into());}report.as_object_mut().unwrap().remove("actualRoleAssessmentDigest");report["remainingWork"]=json!(work);let digest=hash(&serde_json::to_vec(&report).map_err(|e|e.to_string())?);report["actualRoleAssessmentDigest"]=json!(digest);Ok(report)
}

/// Persistent role metrics accompanying the existing frozen token evaluation.
/// Source inventories are initialized once. Only conditional native contextual
/// predictions update the accumulator; ablated and unaligned roles are not
/// silently counted twice or reused as true labels.
#[derive(Clone,Serialize,Deserialize,Default)]pub(super) struct RoleAssessment{original:u64,known:u64,aligned:u64,correct:u64,loss:f64,by_language:BTreeMap<String,(u64,u64,u64,u64)>,measures:BTreeMap<String,RoleMeasure>,groups:BTreeSet<String>,confusion:BTreeMap<String,u64>,#[serde(default,skip_serializing_if="false_value")]factor_measurement:bool,#[serde(default,skip_serializing_if="false_value")]observed_context_representation:bool,#[serde(default,skip_serializing_if="Option::is_none")]canonical_boundary_only:Option<Box<RoleAssessment>>,#[serde(default,skip_serializing_if="Option::is_none")]interior_subspan_only:Option<Box<RoleAssessment>>}
#[derive(Clone,Serialize,Deserialize)]struct RoleMeasure{language:String,role:String,actual:u64,predicted:u64,correct:u64,groups:BTreeSet<String>}
impl RoleAssessment{
 pub(super) fn new(m:&Checkpoint,rows:&[Example])->Self{let mut out=Self::default();out.factor_measurement=m.structural_context_features;out.observed_context_representation=m.has_observed_role_context_learning();for row in rows{out.groups.insert(hash(row.source.as_bytes()));let n=row.structural_roles.len()as u64;let known=row.structural_roles.iter().filter(|role|m.role_labels.binary_search(&role.role).is_ok()).count()as u64;out.original+=n;out.known+=known;let stat=out.by_language.entry(row.language.clone()).or_default();stat.0+=n;stat.1+=known;}if m.structural_subspan_features{let cohort=out.clone();out.canonical_boundary_only=Some(Box::new(cohort.clone()));out.interior_subspan_only=Some(Box::new(cohort));}out}
 pub(super) fn active(&self)->bool{self.original>0&&self.known>0}
 pub(super) fn observed_profile_matches(&self,m:&Checkpoint)->bool{self.observed_context_representation==m.has_observed_role_context_learning()}
 pub(super) fn valid(&self)->bool{self.correct<=self.aligned&&self.aligned<=self.known&&self.known<=self.original&&self.loss.is_finite()&&self.loss>=0.&&self.by_language.values().all(|(o,k,a,c)|c<=a&&a<=k&&k<=o)&&self.by_language.values().map(|x|x.2).sum::<u64>()==self.aligned&&self.by_language.values().map(|x|x.3).sum::<u64>()==self.correct&&self.measures.values().all(|m|m.correct<=m.actual.min(m.predicted)&&m.groups.is_subset(&self.groups))&&self.canonical_boundary_only.is_some()==self.interior_subspan_only.is_some()&&self.canonical_boundary_only.as_ref().zip(self.interior_subspan_only.as_ref()).is_none_or(|(a,b)|[a,b].iter().all(|r|r.canonical_boundary_only.is_none()&&r.interior_subspan_only.is_none()&&r.valid()&&r.factor_measurement==self.factor_measurement&&r.observed_context_representation==self.observed_context_representation&&r.original==self.original&&r.known==self.known&&r.groups==self.groups)&&a.aligned.saturating_add(b.aligned)==self.aligned&&a.correct.saturating_add(b.correct)==self.correct)}
 fn measure(&mut self,language:&str,label:&str)->&mut RoleMeasure{let key=format!("{}:{}:{}",language.len(),language,label);self.measures.entry(key).or_insert_with(||RoleMeasure{language:language.into(),role:label.into(),actual:0,predicted:0,correct:0,groups:BTreeSet::new()})}
 pub(super) fn observe(&mut self,m:&Checkpoint,row:&Example,target:usize,output:&[f32],canonical_boundary:bool)->Result<()> {
  let p=m.role_probabilities(output);let prediction=p.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1).then(b.0.cmp(&a.0))).map(|(i,_)|i).ok_or("E_INTEGRITY: empty native original role distribution")?;let actual=m.role_labels.get(target).ok_or("E_INTEGRITY: original role label")?;let predicted=&m.role_labels[prediction];let loss=-f64::from(p[target].max(1e-20).ln());self.observe_prediction(row,actual,predicted,loss)?;let factors=if self.factor_measurement{role_component_predictions(&m.role_labels,&p)}else{Vec::new()};if self.factor_measurement{self.observe_components(row,actual,&factors);}
  if let Some(cohort)=if canonical_boundary{self.canonical_boundary_only.as_mut()}else{self.interior_subspan_only.as_mut()}{cohort.observe_prediction(row,actual,predicted,loss)?;if cohort.factor_measurement{cohort.observe_components(row,actual,&factors);}}Ok(())
 }
 fn observe_components(&mut self,row:&Example,actual:&str,predictions:&[(String,f32)]){
  let actual=role_factors(actual).map(|(_,pos,rel)|[format!("ud:{pos}:*"),format!("ud:*:{rel}")]);if let Some(labels)=&actual{for label in labels{self.measure(&row.language,label).actual+=1;}}
  for(label,_)in predictions{let witness=self.measure(&row.language,label);witness.predicted+=1;witness.correct+=u64::from(actual.as_ref().is_some_and(|labels|labels.contains(label)));witness.groups.insert(hash(row.source.as_bytes()));}
 }
 fn observe_prediction(&mut self,row:&Example,actual:&str,predicted:&str,loss:f64)->Result<()>{
  let hit=u64::from(actual==predicted);self.aligned+=1;self.correct+=hit;self.loss+=loss;let stat=self.by_language.entry(row.language.clone()).or_default();stat.2+=1;stat.3+=hit;self.measure(&row.language,actual).actual+=1;let witness=self.measure(&row.language,predicted);witness.predicted+=1;witness.correct+=hit;witness.groups.insert(hash(row.source.as_bytes()));*self.confusion.entry(serde_json::to_string(&[actual,predicted]).map_err(|e|e.to_string())?).or_default()+=1;Ok(())}
 pub(super) fn receipt(&self,pin:&str,part:&str,source_digest:&str)->Result<Value>{if !self.valid()||self.aligned==0{return Ok(Value::Null);}let mut report=json!({"schema":"asterion.control.native-original-role-assessment/2","exactCheckpointSha256":pin,"originalPartition":part,"originalRoleRowDigest":source_digest,"originalIndependentSourceGroupDigests":self.groups,"actualPerLanguageRoleMeasures":self.measures.values().map(|m|json!({"language":m.language,"role":m.role,"actual":m.actual,"predicted":m.predicted,"correct":m.correct,"predictedSourceGroupDigests":m.groups})).collect::<Vec<_>>(),"originalRoleTargets":self.original,"knownRoleTargets":self.known,"alignedOriginalTargets":self.aligned,"correctAlignedTargets":self.correct,"alignedRoleAccuracy":self.correct as f64/self.aligned as f64,"allOriginalRoleCoverage":self.aligned as f64/self.original as f64,"meanRoleCrossEntropy":self.loss/self.aligned as f64,"exactSourceAndTextDisjoint":true,"independentOriginalGroups":self.groups.len(),"perLanguage":self.by_language.iter().map(|(language,(original,known,aligned,correct))|json!({"language":language,"original":original,"known":known,"aligned":aligned,"correct":correct})).collect::<Vec<_>>(),"candidateActivated":false,"generalUnderstandingQualified":false,"weightsUpdated":false,"actualResumableJointFrozenEvaluation":true});if self.factor_measurement{report["actualIndependentMarginalRoleComponentsMeasured"]=json!(true);}if self.observed_context_representation{report["actualLearnedObservedContextRoleRepresentation"]=json!(true);}if let Some(cohort)=&self.canonical_boundary_only{report["actualInteriorCanonicalPieceRoleTargets"]=json!(self.aligned-cohort.aligned);report["actualExactCanonicalBoundaryRoleAssessment"]=cohort.receipt(pin,part,source_digest)?;report["actualExactInteriorSubspanRoleAssessment"]=self.interior_subspan_only.as_ref().ok_or("E_INTEGRITY: missing independent interior structural role cohort")?.receipt(pin,part,source_digest)?;}let digest=hash(&serde_json::to_vec(&report).map_err(|e|e.to_string())?);report["actualRoleAssessmentDigest"]=json!(digest);Ok(report)}
}
/// One predeclared statistical rule, independently applied to selection and
/// held original source groups. This is a conservative evidence prior, not
/// a claim of per-utterance semantic correctness. No model or threshold is
/// fitted on held sources. Wilson intervals compare precision with the
/// observed marginal frequency of the relevant annotation role.
fn interval(correct:u64,total:u64)->(f64,f64){if total==0{return(0.,1.);}let n=total as f64;let p=correct as f64/n;let z=1.959963984540054;let d=1.+z*z/n;let center=(p+z*z/(2.*n))/d;let radius=z*(p*(1.-p)/n+z*z/(4.*n*n)).sqrt()/d;((center-radius).max(0.),(center+radius).min(1.))}
fn receipt_groups(receipt:&Value,pin:&str,part:&str)->Result<BTreeSet<String>>{
 if receipt["schema"]!="asterion.control.native-original-role-assessment/2"||receipt["exactCheckpointSha256"]!=pin||receipt["originalPartition"]!=part||receipt["weightsUpdated"]!=false||receipt["candidateActivated"]!=false||receipt["exactSourceAndTextDisjoint"]!=true{return Err("E_SCOPE: exact source-independent frozen structural assessment required".into());}
 let mut body=receipt.clone();let pin=body.as_object_mut().and_then(|b|b.remove("actualRoleAssessmentDigest")).ok_or("E_INTEGRITY: original role assessment digest")?;if pin!=hash(&serde_json::to_vec(&body).map_err(|e|e.to_string())?){return Err("E_INTEGRITY: original role assessment receipt changed".into());}
 let groups=receipt["originalIndependentSourceGroupDigests"].as_array().ok_or("E_INTEGRITY: structural assessment group inventory")?.iter().map(|g|g.as_str().filter(|s|s.len()==64).map(str::to_owned).ok_or("E_INTEGRITY: structural source group digest".to_owned())).collect::<Result<BTreeSet<_>>>()?;if groups.len()<2||receipt["independentOriginalGroups"].as_u64()!=Some(groups.len()as u64){return Err("E_SCOPE: independent structural source groups insufficient".into());}Ok(groups)
}
fn eligible(receipt:&Value,language:&str,groups:&BTreeSet<String>)->Result<BTreeMap<String,Value>>{
 let aligned=receipt["perLanguage"].as_array().into_iter().flatten().find(|r|r["language"]==language).and_then(|r|r["aligned"].as_u64()).unwrap_or(0);let mut out=BTreeMap::new();
 for row in receipt["actualPerLanguageRoleMeasures"].as_array().ok_or("E_INTEGRITY: original language role measures")?.iter().filter(|v|v["language"]==language){let role=row["role"].as_str().ok_or("E_INTEGRITY: original role label")?;if role_component_scope(role)!="joint"&&receipt["actualIndependentMarginalRoleComponentsMeasured"]!=true{continue;}let actual=row["actual"].as_u64().ok_or("E_INTEGRITY: actual original role count")?;let predicted=row["predicted"].as_u64().ok_or("E_INTEGRITY: predicted role count")?;let correct=row["correct"].as_u64().ok_or("E_INTEGRITY: correct role count")?;let observed=row["predictedSourceGroupDigests"].as_array().ok_or("E_INTEGRITY: structural role prediction group coverage")?.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>();
  if correct>actual.min(predicted)||actual>aligned||predicted>aligned||observed.iter().any(|g|!groups.contains(*g)){return Err("E_INTEGRITY: original role measure counts or group scope".into());}
  let(lower,_)=interval(correct,predicted);let(_,base_upper)=interval(actual,aligned);if actual>0&&observed.len()>=2&&lower>base_upper&&lower>0.5{out.insert(role.into(),json!({"actualPredictionCount":predicted,"actualCorrectCount":correct,"actualPrecisionLowerBound":lower,"actualMarginalRoleUpperBound":base_upper,"actualIndependentPredictionSourceGroups":observed.len()}));}
 }Ok(out)
}
fn eligible_cohort(parent:&Value,key:&str,pin:&str,part:&str,language:&str,groups:&BTreeSet<String>)->Result<BTreeMap<String,Value>>{
 let cohort=&parent[key];if cohort.is_null(){return Ok(BTreeMap::new());}
 let observed=receipt_groups(cohort,pin,part)?;
 if &observed!=groups||cohort["originalRoleRowDigest"]!=parent["originalRoleRowDigest"]||cohort["actualLearnedObservedContextRoleRepresentation"].as_bool().unwrap_or(false)!=parent["actualLearnedObservedContextRoleRepresentation"].as_bool().unwrap_or(false){return Err("E_SCOPE: exact original structural representation cohort changed".into());}
 eligible(cohort,language,groups)
}
/// Frozen latent continuation evidence can order exact original context
/// hypotheses. It is not a meaning label, a generated answer or a reason
/// to discard competing grammatical interpretations.
#[derive(Default)]
struct CurrentLatentSupport{targets:u64,changed:u64,suffix_loss:f64,combined_loss:f64,cohort:Vec<(usize,usize)>}
impl CurrentLatentSupport{
 fn observe(&mut self,expected:usize,offset:usize,combined:&[f32],suffix:&[f32])->Result<()>{
  let(a,b)=(combined.get(expected).copied().unwrap_or(0.),suffix.get(expected).copied().unwrap_or(0.));
  if !a.is_finite()||!b.is_finite()||a<0.||b<0.||a>1.||b>1.{return Err("E_NUMERIC: original latent current-context distribution".into());}
  self.targets+=1;self.changed+=u64::from(combined!=suffix);self.suffix_loss-=f64::from(b.max(1e-20).ln());self.combined_loss-=f64::from(a.max(1e-20).ln());self.cohort.push((offset,expected));Ok(())
 }
 fn receipt(&self,text:&str,qualified:bool,role_boundary:bool)->Value{
  if !qualified||self.targets==0{return Value::Null;}
  let gain=(self.suffix_loss-self.combined_loss)/self.targets as f64;
  json!({"schema":"asterion.control.frozen-latent-original-context-association/1","actualCurrentOriginalTextSha256":hash(text.as_bytes()),"actualComparableOriginalTokenCohortDigest":hash(&serde_json::to_vec(&self.cohort).unwrap_or_default()),"actualCurrentOriginalTargetTokensRanked":self.targets,"actualLatentDistributionChangedTargets":self.changed,"actualExactSuffixMeanCrossEntropy":self.suffix_loss/self.targets as f64,"actualIntegratedMeanCrossEntropy":self.combined_loss/self.targets as f64,"actualLatentConditionalCrossEntropyGain":gain,"actualIndependentlyReviewedLatentCompetence":true,"actualOriginalObservedRoleBoundaryCohortNotWholeTextPrediction":role_boundary,"actualCurrentNumericalTargetCohortKind":if role_boundary{"original-role-boundary-numerical-targets"}else{"all-current-original-numerical-targets"},"actualContextAssociationOnlyNotSemanticMeaning":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false})
 }
}
/// Reopen the actual same-checkpoint independent multilingual observed
/// context receipts. Both the preceding original context cohort and
/// masked right-context comparison are required for an ordinary retained
/// conversation association proposal.
fn reviewed_observed_context(q:&Value,m:&Checkpoint,pin:&str,language:&str)->bool{
 if !m.has_observed_context_learning()||q["exactOwnerReviewedObservedContextQualificationRevalidated"]!=true{return false;}
 let qualification=&q["actualReviewedObservedContextQualification"];
 let hex=|v:&Value|v.as_str().is_some_and(|x|x.len()==64&&x.bytes().all(|b|b.is_ascii_hexdigit()));
 if qualification["schema"]!="asterion.control.reviewed-observed-context-qualification/1"||qualification["exactCheckpointSha256"]!=pin||qualification["actualOriginalSelectionAndHeldSourceDisjoint"]!=true||qualification["actualOriginalMaskedTargetEvidenceOnly"]!=true||qualification["candidateActivated"]!=false||qualification["externalEffectsAuthorized"]!=false||!qualification["actualQualifiedOriginalPrecedingContextLanguages"].as_array().is_some_and(|a|a.iter().any(|x|x==language))||!qualification["actualQualifiedOriginalLanguages"].as_array().is_some_and(|a|a.iter().any(|x|x==language)){return false;}
 let verify=|receipt:&Value,part:&str,digest:&str,source:&str|->Option<BTreeSet<String>>{
  if receipt["schema"]!="asterion.control.frozen-original-observed-context-assessment/1"||receipt["exactCheckpointSha256"]!=pin||receipt["originalPartition"]!=part||receipt["originalEvaluationSourceDigest"]!=qualification[source]||receipt["actualObservedContextAssessmentDigest"]!=qualification[digest]||!hex(&receipt["actualObservedContextAssessmentDigest"])||!hex(&receipt["originalEvaluationSourceDigest"])||!hex(&receipt["actualExactOriginalTokenAndRightContextBoundaryProfile"])||receipt["assessmentComplete"]!=true||receipt["exactSourceAndTextDisjoint"]!=true||receipt["actualCheckpointReceivedNativeObservedContextDerivatives"]!=true||receipt["sameFrozenNumericalDecoder"]!=true||receipt["actualTargetWithheldFromBothDirections"]!=true||receipt["weightsUpdated"]!=false||receipt["candidateActivated"]!=false{return None;}
  let mut body=receipt.clone();let actual=body.as_object_mut()?.remove("actualObservedContextAssessmentDigest")?;if actual!=hash(&serde_json::to_vec(&body).ok()?){return None;}
  let mut all=BTreeSet::new();let mut seen=BTreeSet::new();let mut qualified=false;
  for row in receipt["actualPerLanguageObservedContext"].as_array()?{
   let code=row["language"].as_str()?;if !seen.insert(code){return None;}
   let groups=row["actualIndependentSourceGroups"].as_array()?;
   if groups.iter().any(|g|!hex(g)){return None;}
   let groups=groups.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>();
   let contexts=row["actualOriginalPrecedingContextSourceGroups"].as_array()?;if contexts.iter().any(|g|!hex(g)){return None;}
   let context_groups=contexts.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>();
   if !context_groups.is_subset(&groups)||groups.iter().any(|g|m.source_ids.contains(*g)){return None;}
   all.extend(groups.iter().map(|g|(*g).to_owned()));
   if code==language{
    qualified=row["actualOriginalObservedContextLanguageEvidenceQualified"]==true&&row["actualOriginalPrecedingContextTargetTokens"].as_u64().unwrap_or(0)>=512&&context_groups.len()>=3&&row["actualOriginalPrecedingContextGain"].as_f64().is_some_and(|x|x.is_finite()&&x>=0.05);
   }
  }qualified.then_some(all)
 };
 let a=&q["selectionObservedContextAssessment"];let b=&q["heldoutObservedContextAssessment"];
 if a["actualExactOriginalTokenAndRightContextBoundaryProfile"]!=b["actualExactOriginalTokenAndRightContextBoundaryProfile"]||a["originalEvaluationSourceDigest"]==b["originalEvaluationSourceDigest"]{return false;}
 verify(a,"selection","selectionAssessmentDigest","selectionEvaluationSourceDigest").zip(verify(b,"heldout","heldoutAssessmentDigest","heldoutEvaluationSourceDigest")).is_some_and(|(x,y)|x.is_disjoint(&y))
}
#[derive(Default)]
struct CurrentObservedSupport{causal_loss:f64,masked_loss:f64,cohort:Vec<(usize,usize,usize,usize)>,deferred:bool}
impl CurrentObservedSupport{
 fn observe(&mut self,m:&Checkpoint,left:&[f32],right:&[f32],target:usize,byte_offset:usize,source_right:std::ops::Range<usize>,anchor:usize)->Result<()>{
  let a=m.exact_target_raw(left,target).confidence;let b=m.exact_target_raw(&observed_context_learning::add_right(left,Some(right)),target).confidence;
  if !a.is_finite()||!b.is_finite()||a<0.||b<0.||a>1.||b>1.{return Err("E_NUMERIC: original current observed-context association".into());}
  self.causal_loss-=f64::from(a.max(1e-20).ln());self.masked_loss-=f64::from(b.max(1e-20).ln());self.cohort.push((byte_offset,target,source_right.start-anchor,source_right.end-anchor));Ok(())
 }
 fn receipt(&self,text:&str,qualified:bool,role_boundary:bool)->Value{
  if !qualified||self.deferred||self.cohort.is_empty(){return Value::Null;}
  let n=self.cohort.len()as f64;let Ok(bytes)=serde_json::to_vec(&self.cohort)else{return Value::Null;};
  json!({"schema":"asterion.control.frozen-observed-original-context-association/1","actualCurrentOriginalTextSha256":hash(text.as_bytes()),"actualComparableOriginalTokenAndRightContextCohortDigest":hash(&bytes),"actualCurrentOriginalTargetTokensRanked":self.cohort.len(),"actualCausalOnlyMeanCrossEntropy":self.causal_loss/n,"actualObservedBidirectionalMeanCrossEntropy":self.masked_loss/n,"actualIndependentlyReviewedOriginalContextCompetence":true,"actualOriginalObservedRoleBoundaryCohortNotWholeTextPrediction":role_boundary,"actualCurrentNumericalTargetCohortKind":if role_boundary{"original-role-boundary-numerical-targets"}else{"all-current-original-numerical-targets"},"actualOnlyCurrentTargetsWithIndependentRightContext":true,"actualMeasuredCohortNotWholeTextPrediction":true,"actualObservedRightContextAnchoredToCurrentTextNotEarlierPrefix":true,"actualTargetWithheldFromBothDirections":true,"actualContextAssociationOnlyNotSemanticMeaning":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false})
 }
}
fn hex_digest(v:&Value)->bool{v.as_str().is_some_and(|x|x.len()==64&&x.bytes().all(|b|b.is_ascii_hexdigit()))}
fn context_plan_pins(q:&Value)->bool{q["exactOwnerReviewedContextQualificationRevalidated"]==true&&["selectionContextAssessmentDigest","heldoutContextAssessmentDigest","actualOriginalContextCorpusPlanSha256","actualOriginalContextSelectionOrderedRowsPin","actualOriginalContextHeldoutOrderedRowsPin"].iter().all(|k|hex_digest(&q[*k]))&&q["actualOriginalContextSelectionOrderedRowsPin"]!=q["actualOriginalContextHeldoutOrderedRowsPin"]&&q["selectionContextAssessmentDigest"]!=q["heldoutContextAssessmentDigest"]}
fn reviewed_context_partition_pair<'a>(q:&'a Value,pin:&str,qualification:&Value)->Option<(&'a Value,&'a Value)>{
 if q["exactOwnerReviewedContextQualificationRevalidated"]!=true||!["actualOriginalContextCorpusPlanSha256","actualOriginalContextSelectionOrderedRowsPin","actualOriginalContextHeldoutOrderedRowsPin"].iter().all(|k|hex_digest(&q[*k]))||q["actualOriginalContextSelectionOrderedRowsPin"]==q["actualOriginalContextHeldoutOrderedRowsPin"]||qualification["exactCheckpointSha256"]!=pin||qualification["candidateActivated"]!=false||qualification["externalEffectsAuthorized"]!=false||!["selectionAssessmentDigest","heldoutAssessmentDigest","selectionEvaluationSourceDigest","heldoutEvaluationSourceDigest"].iter().all(|k|hex_digest(&qualification[*k]))||q["selectionContextAssessmentDigest"]!=qualification["selectionAssessmentDigest"]||q["heldoutContextAssessmentDigest"]!=qualification["heldoutAssessmentDigest"]||qualification["selectionAssessmentDigest"]==qualification["heldoutAssessmentDigest"]||qualification["selectionEvaluationSourceDigest"]==qualification["heldoutEvaluationSourceDigest"]{return None;}
 let a=&q["selectionContextAssessment"];let b=&q["heldoutContextAssessment"];for (v,source) in [(a,"selectionEvaluationSourceDigest"),(b,"heldoutEvaluationSourceDigest")]{if v["checkpointSha256"]!=pin||v["evaluationSourceDigest"]!=qualification[source]||v["assessmentComplete"]!=true||v["exactSourceAndTextDisjoint"]!=true||v["weightsUpdated"]!=false||v["candidateActivated"]!=false{return None;}}
 Some((a,b))
}
fn preceding_language(v:&Value,language:&str)->bool{v["perLanguage"].as_array().is_some_and(|rows|rows.iter().any(|r|r["language"]==language&&r["actualLanguageContextEvidenceQualified"]==true&&r["contextualTargetTokens"].as_u64().unwrap_or(0)>=512))}
fn reviewed_latent_context(q:&Value,m:&Checkpoint,pin:&str,language:&str,require_pair:bool)->bool{
 if !m.context_expert.as_ref().is_some_and(|e|e.has_latent())||q["exactOwnerReviewedLatentQualificationRevalidated"]!=true{return false;}
 let r=&q["actualReviewedLatentContextQualification"];
 let basic=r["schema"]=="asterion.control.reviewed-latent-context-qualification/1"&&r["exactCheckpointSha256"]==pin&&r["actualOriginalSelectionAndHeldQualified"]==true&&r["candidateActivated"]==false&&r["externalEffectsAuthorized"]==false&&["selectionAssessmentDigest","heldoutAssessmentDigest","selectionEvaluationSourceDigest","heldoutEvaluationSourceDigest"].iter().all(|k|hex_digest(&r[*k]))&&r["selectionAssessmentDigest"]!=r["heldoutAssessmentDigest"]&&r["selectionEvaluationSourceDigest"]!=r["heldoutEvaluationSourceDigest"];
 if !basic{return false;}let Some((a,b))=reviewed_context_partition_pair(q,pin,r)else{return !require_pair&&q["selectionContextAssessment"].is_null()&&q["heldoutContextAssessment"].is_null();};
 let groups=|v:&Value|->Option<BTreeSet<String>>{let p=&v["latentContextExpertCompetition"];if p["independentlyQualifiedForThisPartition"]!=true||p["actualSameOriginalTokenAndContextComparisons"]!=true||p["candidateActivated"]!=false||p["actualLatentContextualAppliedTargets"].as_u64().unwrap_or(0)==0||!hex_digest(&p["actualExactSuffixCheckpointSha256"])||p["actualExactSuffixCheckpointSha256"]==pin||!preceding_language(v,language){return None;}let values=p["actualLatentAppliedIndependentSourceGroups"].as_array()?;if values.len()<2||values.iter().any(|v|!hex_digest(v)){return None;}let set=values.iter().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();(set.len()==values.len()&&!set.iter().any(|g|m.source_ids.contains(g))).then_some(set)};
 groups(a).zip(groups(b)).is_some_and(|(x,y)|x.is_disjoint(&y))&&a["latentContextExpertCompetition"]["actualExactSuffixCheckpointSha256"]==b["latentContextExpertCompetition"]["actualExactSuffixCheckpointSha256"]
}
fn reviewed_causal_context(q:&Value,m:&Checkpoint,pin:&str,language:&str)->bool{
 if q["exactOwnerReviewedCausalContextQualificationRevalidated"]!=true{return false;}let r=&q["actualReviewedCausalContextQualification"];if r["schema"]!="asterion.control.reviewed-causal-context-qualification/1"||r["actualOriginalSelectionAndHeldSourceDisjoint"]!=true||r["actualMatchedCurrentRoleBaseline"]!=true||!r["actualQualifiedOriginalPrecedingContextLanguages"].as_array().is_some_and(|rows|rows.iter().any(|v|v==language)){return false;}
 let Some((a,b))=reviewed_context_partition_pair(q,pin,r)else{return false;};if a["actualMatchedCurrentRoleContextAblation"]!=true||b["actualMatchedCurrentRoleContextAblation"]!=true{return false;}
 let inventory=|v:&Value|->Option<(BTreeMap<(String,String),Value>,BTreeSet<String>)>{let mut kinds=BTreeMap::new();let mut all=BTreeSet::new();for row in v["actualContextKindMeasuresByLanguage"].as_array()?{let code=row["language"].as_str()?;if row["originalSourceLanguageSpecificallyIdentified"]!=true{continue;}for k in row["actualOriginalContextKinds"].as_array()?{let kind=k["contextKind"].as_str()?;let gs=k["actualOriginalContextSourceGroups"].as_array()?;if gs.iter().any(|v|!hex_digest(v)){return None;}let groups=gs.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>();if groups.len()!=gs.len()||groups.len()as u64!=k["actualIndependentContextSourceGroupCount"].as_u64()?||groups.iter().any(|g|m.source_ids.contains(*g)){return None;}all.extend(groups.into_iter().map(str::to_owned));if kinds.insert((code.into(),kind.into()),k.clone()).is_some(){return None;}}}Some((kinds,all))};
 let Some(((ak,ag),(bk,bg)))=inventory(a).zip(inventory(b))else{return false;};if !ag.is_disjoint(&bg){return false;}let Some(quoted)=r["actualQualifiedOriginalMatchedContextKinds"].as_array()else{return false;};let mut seen=BTreeSet::new();let mut qualified=false;
 for k in quoted{let(Some(code),Some(kind))=(k["language"].as_str(),k["contextKind"].as_str())else{return false;};if !kind.ends_with("|matched-current-role-baseline/1")||!(kind.starts_with("owner-utterance-in-context|")||kind.starts_with("owner-explicit-correction-in-context|")||kind.starts_with("owner-explicit-correction-with-exact-prior-owner-context|"))||!seen.insert((code,kind)){return false;}let key=(code.to_owned(),kind.to_owned());let(Some(x),Some(y))=(ak.get(&key),bk.get(&key))else{return false;};for (actual,groups,tokens,gain) in [(x,"selectionOriginalContextSourceGroups","selectionContextualTargetTokens","selectionContextualCrossEntropyGain"),(y,"heldoutOriginalContextSourceGroups","heldoutContextualTargetTokens","heldoutContextualCrossEntropyGain")]{let n=actual["contextualTargetTokens"].as_u64().unwrap_or(0);if actual["actualContextKindEvidenceQualified"]!=true||n<512||actual["ablatedTargetTokens"]!=json!(n)||k[tokens]!=json!(n)||actual["actualIndependentContextSourceGroupCount"].as_u64().unwrap_or(0)<3||actual["actualOriginalContextSourceGroups"]!=k[groups]||actual["contextualCrossEntropyGain"].as_f64().zip(k[gain].as_f64()).is_none_or(|(a,b)|!a.is_finite()||a<0.05||a!=b){return false;}}
  if code==language{qualified=true;}
 }
 qualified
}
#[derive(Default)]struct CurrentCausalSupport{loss:f64,cohort:Vec<(usize,usize)>}
impl CurrentCausalSupport{
 fn observe(&mut self,expected:usize,offset:usize,probability:f32)->Result<()>{if !probability.is_finite()||probability<0.||probability>1.{return Err("E_NUMERIC: original current causal-context probability".into());}self.loss-=f64::from(probability.max(1e-20).ln());self.cohort.push((offset,expected));Ok(())}
 fn receipt(&self,text:&str,qualified:bool)->Value{if !qualified||self.cohort.is_empty(){return Value::Null;}let Ok(bytes)=serde_json::to_vec(&self.cohort)else{return Value::Null;};json!({"schema":"asterion.control.frozen-causal-original-context-association/1","actualCurrentOriginalTextSha256":hash(text.as_bytes()),"actualComparableOriginalTokenCohortDigest":hash(&bytes),"actualCurrentOriginalTargetTokensRanked":self.cohort.len(),"actualCurrentOriginalMeanCrossEntropy":self.loss/self.cohort.len()as f64,"actualCurrentNumericalTargetCohortKind":"all-current-original-numerical-targets","actualOriginalObservedRoleBoundaryCohortNotWholeTextPrediction":false,"actualIndependentlyReviewedCausalContextCompetence":true,"actualContextAssociationOnlyNotSemanticMeaning":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false})}
}
/// Native read-only projection of an independently qualified *source role*
/// model on exact current original token spans. Only an authenticated host
/// Work consumer may supply the two revalidated receipts for this exact
/// checkpoint. No generated answer, new world predicate, or action follows.
pub(super) fn infer(q:&Value,m:&Checkpoint,mut work:u64,memory:u64,c:&AtomicBool)->Result<Value>{
 if m.fit_cursor.is_some()||!m.source_inventory_complete||q["activationAuthorized"]!=false||q["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: reviewed frozen original model qualification required".into());}
 let pin=q["checkpointSha256"].as_str().ok_or("E_SCOPE: exact frozen structural checkpoint")?;let selection=&q["selectionRoleAssessment"];let held=&q["heldoutRoleAssessment"];let roles_reviewed=q["exactOwnerReviewedStructuralQualificationRevalidated"]==true;
 let role_groups=if roles_reviewed{if m.config.structural_role_classes==0||m.structural_target_tokens==0{return Err("E_SCOPE: reviewed structural qualification without actual role head".into());}let a=receipt_groups(selection,pin,"selection")?;let b=receipt_groups(held,pin,"heldout")?;if selection["actualLearnedObservedContextRoleRepresentation"].as_bool().unwrap_or(false)!=m.has_observed_role_context_learning()||held["actualLearnedObservedContextRoleRepresentation"].as_bool().unwrap_or(false)!=m.has_observed_role_context_learning(){return Err("E_SCOPE: exact independently assessed learned observed-context role profile required".into());}if !a.is_disjoint(&b)||a.iter().chain(&b).any(|g|m.source_ids.contains(g)){return Err("E_SCOPE: structural source groups overlap".into());}Some((a,b))}else{None};
 let text=q["text"].as_str().ok_or("E_INPUT: exact original current text")?;let prefix=q["prefix"].as_str().unwrap_or("");let requested=q["language"].as_str().unwrap_or("auto");let identity=if requested=="auto"{Some(crate::language_id_runtime::identify(text,memory/4)?)}else{None};let language=if let Some(source)=&identity{let Some(language)=source["language"].as_str().filter(|_|source["sourceEvidenceQualified"]==true)else{return Ok(json!({"schema":"asterion.control.native-qualified-source-role-priors/1","exactCheckpointSha256":pin,"currentOriginalTextSha256":hash(text.as_bytes()),"currentOriginalPrefixSha256":hash(prefix.as_bytes()),"actualQualifiedNativeRolePriors":[],"currentOriginalLanguageUnresolved":true,"candidateActivated":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false,"weightsUpdated":false}));};language}else{requested};
 let(sa,sb,isa,isb)=if let Some((a,b))=&role_groups{if m.structural_subspan_features{(eligible_cohort(selection,"actualExactCanonicalBoundaryRoleAssessment",pin,"selection",language,a)?,eligible_cohort(held,"actualExactCanonicalBoundaryRoleAssessment",pin,"heldout",language,b)?,eligible_cohort(selection,"actualExactInteriorSubspanRoleAssessment",pin,"selection",language,a)?,eligible_cohort(held,"actualExactInteriorSubspanRoleAssessment",pin,"heldout",language,b)?)}else{(eligible(selection,language,a)?,eligible(held,language,b)?,BTreeMap::new(),BTreeMap::new())}}else{(BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new())};
 let admitted=sa.keys().filter(|role|sb.contains_key(*role)).chain(isa.keys().filter(|role|isb.contains_key(*role))).filter(|role|m.role_labels.binary_search(*role).is_ok()||m.structural_context_features&&compatible_role_component(&m.role_labels,role)).cloned().collect::<BTreeSet<_>>();let context_only=admitted.is_empty();let latent_qualified=reviewed_latent_context(q,m,pin,language,context_only);let observed_qualified=reviewed_observed_context(q,m,pin,language);let causal_qualified=context_only&&reviewed_causal_context(q,m,pin,language);
 if context_only&&(!context_plan_pins(q)||!latent_qualified&&!observed_qualified&&!causal_qualified){return Ok(json!({"schema":"asterion.control.native-qualified-source-role-priors/1","exactCheckpointSha256":pin,"currentOriginalTextSha256":hash(text.as_bytes()),"currentOriginalPrefixSha256":hash(prefix.as_bytes()),"sourceLanguage":language,"actualCurrentOriginalLanguageEvidence":identity,"actualQualifiedNativeRolePriors":[],"actualIndependentlyQualifiedRoleLabels":[],"actualIndependentlyReviewedContextOnlyProjection":false,"candidateActivated":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false,"generalUnderstandingQualified":false,"weightsUpdated":false}));}
 let generated_spans=if context_only{Some(vec![])}else if q.get("tokenSpans").is_none(){let model=if language=="en"{crate::embedded::model(memory/4)?}else{&crate::multilingual_pack::get(language,memory/4)?.ok_or("E_SCOPE: no current independent native source segmentation model")?.model};Some(crate::tokenize(text,model,memory/8,c)?.iter().map(|t|json!([t.start,t.end])).collect::<Vec<_>>())}else{None};let spans=if let Some(spans)=&generated_spans{spans}else{q["tokenSpans"].as_array().ok_or("E_INPUT: current original token spans")?};let mut target=BTreeMap::new();let mut last=0usize;
 for span in spans{let start=span[0].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_INPUT: original role span start")?;let end=span[1].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_INPUT: original role span end")?;if start<last||start>=end||text.get(start..end).is_none(){return Err("E_INPUT: overlapping or invalid original role spans".into());}target.insert(end,start);last=end;}
 let context_sources=q["actualOriginalContextSourcePins"].as_array().cloned().unwrap_or_default();
 let contextual=!prefix.is_empty()&&!context_sources.is_empty()&&q["actualExactOwnerContextPrefixRevalidated"]==true;
 if context_only&&!contextual{return Ok(json!({"schema":"asterion.control.native-qualified-source-role-priors/1","exactCheckpointSha256":pin,"currentOriginalTextSha256":hash(text.as_bytes()),"currentOriginalPrefixSha256":hash(prefix.as_bytes()),"sourceLanguage":language,"actualCurrentOriginalLanguageEvidence":identity,"actualQualifiedNativeRolePriors":[],"actualIndependentlyQualifiedRoleLabels":[],"actualIndependentlyReviewedContextOnlyProjection":false,"actualOriginalRetainedContextNotRevalidated":true,"candidateActivated":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false,"generalUnderstandingQualified":false,"weightsUpdated":false}));}
 let mut context_pins=vec![];
 if contextual{
  let mut replay=String::new();let mut seen=BTreeSet::new();
  for source in context_sources{let root=source["sourceRoot"].as_str().ok_or("E_INTEGRITY: original context role source root")?;let span=&source["originalSourceSpan"];let a=span[0].as_u64().ok_or("E_INTEGRITY: original context source start")?;let b=span[1].as_u64().ok_or("E_INTEGRITY: original context source end")?;let text=source["originalText"].as_str().ok_or("E_INTEGRITY: exact original owner context text")?;
   let valid_root=root.strip_prefix("utterance:").or_else(||root.strip_prefix("transient:")).is_some_and(|x|x.len()==64&&x.bytes().all(|b|b.is_ascii_hexdigit()));let canonical_pin=source["actualCanonicalSourcePinIdentity"].as_str().filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit()));let receipt=source["originalTurnReceiptDigest"].as_str().filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit()));
   if !valid_root||receipt.is_none()||canonical_pin.is_none()||b.checked_sub(a)!=Some(text.len()as u64)||source["originalTextSha256"]!=hash(text.as_bytes())||!seen.insert((root.to_owned(),a,b)){return Err("E_INTEGRITY: original contextual structural-role source changed".into());}
   replay.push_str("\n[user]\n");replay.push_str(text);replay.push_str("\n\n[omitted-intervening-conversation-context]\n");
   let mut pin=source.clone();pin.as_object_mut().map(|m|m.remove("originalText"));context_pins.push(pin);
  }
  replay.push_str("\n[owner-language]\n");if replay!=prefix{return Err("E_INTEGRITY: contextual role prefix differs from exact original sources".into());}
 }
 let prefix_pin=hash(prefix.as_bytes());let empty_pin=hash(b"");let mut rows=Vec::new();let mut branch_reports=Vec::new();
 // An independently qualified top role is a proposal, not truth. Keep
 // both the current-only and contextual numerical readings. Disagreement
 // is information for the shared native grammar, never grounds to erase
 // one of the independently sourced competing interpretations.
 let baseline=if context_only{"\n[owner-language]\n"}else{""};let modes=if contextual{vec![("current-original-only",baseline,Vec::new()),("exact-context-conditioned",prefix,context_pins.clone())]}else if !prefix.is_empty(){vec![("caller-supplied-context",prefix,Vec::new())]}else{vec![("current-original-only","",Vec::new())]};
 let multiple=modes.len()>1;
 // Reserve an independent computation for each actual context branch.
 // With a shared mutable grant the current-only branch could previously
 // consume ALL work, so the reviewed preceding-context representation
 // would never reach ordinary interpretation. Cost shares follow source
 // extent; unused work is transferred to the remaining actual branch.
 let plain_weight=(text.len()as u64).saturating_add(target.len()as u64).max(1);
 let full_weight=plain_weight.saturating_mul(2).saturating_add(prefix.len()as u64);
 for (index,(branch,history,pins)) in modes.into_iter().enumerate(){
  let allocated=if multiple&&index==0{
   let proportion=((work as u128)*(plain_weight as u128)/(full_weight.max(1)as u128))as u64;
   // Always retain a nonzero portion for both hypotheses where physically
   // possible. This is a renewable work admission, not a context ceiling.
   proportion.max(work/4).min(work.saturating_sub(work/4))
  }else{work};
  let mut branch_work=allocated;
  let outcome=if context_only{infer_context_branch(m,text,history,&mut branch_work,memory,causal_qualified,latent_qualified,observed_qualified,c).map(|(causal,l,o)|(vec![],causal,l,o))}else{infer_branch(m,text,history,&target,&admitted,&sa,&sb,&isa,&isb,&mut branch_work,memory,latent_qualified,observed_qualified,c).map(|(r,l,o)|(r,CurrentCausalSupport::default(),l,o))};match outcome{
   Ok((mut found,causal_support,latent_support,observed_support))=>{let branch_pin=hash(history.as_bytes());for row in &mut found{row["actualInferenceContextBranch"]=json!(branch);row["actualInferencePrefixSha256"]=json!(branch_pin);row["actualCurrentContextSpecificCompetenceNotIndependentlyEstablished"]=json!(true);}
    let consumed=allocated.saturating_sub(branch_work);work=work.saturating_sub(consumed);
    branch_reports.push(json!({"branch":branch,"actualInferencePrefixSha256":branch_pin,"actualQualifiedRoleCount":found.len(),"actualOriginalContextSourcePins":pins,"actualFrozenCausalCurrentTextEvidence":causal_support.receipt(text,causal_qualified),"actualFrozenLatentCurrentTextEvidence":latent_support.receipt(text,latent_qualified,!context_only),"actualFrozenObservedContextCurrentTextEvidence":observed_support.receipt(text,observed_qualified,!context_only),"actualObservedContextAssociationResourceDeferred":observed_support.deferred,"actualWork":consumed,"actualIndependentBranchWorkGrant":allocated,"complete":true}));rows.extend(found);},
   Err(e)if e.starts_with("E_RESOURCE")=>{let consumed=allocated.saturating_sub(branch_work);work=work.saturating_sub(consumed);branch_reports.push(json!({"branch":branch,"complete":false,"actualResourceBoundary":e,"actualWork":consumed,"actualIndependentBranchWorkGrant":allocated,"actualInferencePrefixSha256":hash(history.as_bytes()),"actualOriginalContextSourcePins":pins}));},
   Err(e)=>return Err(e)
  }
 }
 Ok(json!({"schema":"asterion.control.native-qualified-source-role-priors/1","exactCheckpointSha256":pin,"currentOriginalTextSha256":hash(text.as_bytes()),"currentOriginalPrefixSha256":if contextual||!prefix.is_empty(){prefix_pin}else{empty_pin},"sourceLanguage":language,"actualCurrentOriginalLanguageEvidence":identity,"actualQualifiedNativeRolePriors":rows,"actualSourceTokenSpanCount":spans.len(),"actualIndependentlyQualifiedRoleLabels":admitted,"actualIndependentlyReviewedContextOnlyProjection":context_only,"actualMatchedCurrentRoleBaselinePrefixSha256":if context_only{Some(hash(baseline.as_bytes()))}else{None},"actualOriginalNumericalContextBranches":branch_reports,"actualReviewedCausalContextQualification":if causal_qualified{q["actualReviewedCausalContextQualification"].clone()}else{Value::Null},"actualReviewedLatentContextQualification":if latent_qualified{q["actualReviewedLatentContextQualification"].clone()}else{Value::Null},"actualReviewedObservedContextQualification":if observed_qualified{q["actualReviewedObservedContextQualification"].clone()}else{Value::Null},"actualOriginalObservedRoleRightContextRepresentation":m.structural_context_features,"actualLearnedObservedContextRoleRepresentation":m.has_observed_role_context_learning(),"roleOnlyRightContextExcludedFromCausalTokenPrediction":true,"actualContextSpecificGeneralizationNotIndependentlyQualified":true,"selectionRoleAssessmentDigest":if roles_reviewed{selection["actualRoleAssessmentDigest"].clone()}else{Value::Null},"heldoutRoleAssessmentDigest":if roles_reviewed{held["actualRoleAssessmentDigest"].clone()}else{Value::Null},"selectionContextAssessmentDigest":if latent_qualified||observed_qualified||causal_qualified{q["selectionContextAssessmentDigest"].clone()}else{Value::Null},"heldoutContextAssessmentDigest":if latent_qualified||observed_qualified||causal_qualified{q["heldoutContextAssessmentDigest"].clone()}else{Value::Null},"actualOriginalContextCorpusPlanSha256":q["actualOriginalContextCorpusPlanSha256"],"actualOriginalContextSelectionOrderedRowsPin":q["actualOriginalContextSelectionOrderedRowsPin"],"actualOriginalContextHeldoutOrderedRowsPin":q["actualOriginalContextHeldoutOrderedRowsPin"],"candidateActivated":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false,"generalUnderstandingQualified":false,"weightsUpdated":false,"remainingWork":work}))
}
/// Independent frozen context projection over every actual current-original
/// numerical target. There is deliberately no role-head invocation, no
/// structural-class count dependency, and no fabricated role boundary. The
/// source encoder and exact role-marker baseline are identical for both
/// contextual branches except for independently retained earlier context.
fn infer_context_branch(m:&Checkpoint,text:&str,prefix:&str,work:&mut u64,memory:u64,causal_qualified:bool,latent_qualified:bool,observed_qualified:bool,c:&AtomicBool)->Result<(CurrentCausalSupport,CurrentLatentSupport,CurrentObservedSupport)>{
 let length=prefix.len().saturating_add(text.len());if (length as u64).saturating_mul(64)>memory/4{return Err("E_RESOURCE: native contextual-only inference source extent".into());}let encoder=m.encoder(prefix.len().max(text.len()),memory,*work,false);take_work(work,encoder.work_extent(prefix.len()).saturating_add(encoder.work_extent(text.len())))?;
 let prior=encoder.encode(prefix);let targets=encoder.encode(text);let ids=std::iter::once(BOS).chain(prior.iter().copied()).chain(targets.iter().copied()).chain([EOS]).collect::<Vec<_>>();let anchor=prior.len()+1;let mut state=m.initial();let mut cache=attention_cache::Cache::new();let mut right_cache=None;let mut offset=0usize;let mut causal=CurrentCausalSupport::default();let mut latent=CurrentLatentSupport::default();let mut observed=CurrentObservedSupport::default();
 // The first current token must be scored from its predecessor (BOS or
 // exact role marker), not dropped because no role boundary has occurred.
 // The original target bytes are identical across the two branch encoders.
 for position in 0..ids.len()-1{cancelled(c)?;let id=ids[position];take_work(work,attention_cache::Cache::consume_cost(m))?;state=m.step(id,&state);let top=state.last().unwrap();cache.append(m,top);if position<prior.len(){continue;}
  if position>prior.len(){offset=offset.checked_add(m.pieces.get(id).ok_or("E_INTEGRITY: exact native contextual source token")?.len()).ok_or("E_RESOURCE: original contextual source extent")?;}
  let next=position-prior.len();if next>=targets.len(){continue;}let target=targets[next];take_work(work,attention_cache::Cache::predict_cost(m,cache.len()))?;let output=cache.output(m,top);
  if causal_qualified||latent_qualified{if m.context_expert.is_some(){let(combined,_,suffix)=m.contextual_competition_distributions(&output,&ids[..=position]);if causal_qualified{causal.observe(target,offset,combined.get(target).copied().ok_or("E_INTEGRITY: original causal vocabulary target")?)?;}if latent_qualified{if let Some(suffix)=suffix{latent.observe(target,offset,&combined,&suffix)?;}}}else if causal_qualified{causal.observe(target,offset,m.exact_target(&output,target).confidence)?;}}
  if observed_qualified&&!observed.deferred{let mask_position=position+1;let range=observed_context_learning::suffix_range(m,&ids,mask_position,anchor);if !range.is_empty(){let charge=observed_context_learning::FrozenBlock::cost(m,&ids,mask_position,anchor,right_cache.as_ref()).saturating_add(observed_context_learning::Assessment::score_cost(m));
   // Cost-reserve the remaining actual causal path so an optional masked
   // comparison cannot starve the independent frozen preceding-context
   // evidence. Return the observed method as explicitly deferred if it
   // cannot cover the complete matching cohort for this grant.
   let remaining_targets=(targets.len().saturating_sub(next+1))as u64;let reserve=remaining_targets.saturating_mul(attention_cache::Cache::consume_cost(m).saturating_add(attention_cache::Cache::predict_cost(m,cache.len().saturating_add(targets.len().saturating_sub(next)))));if charge>work.saturating_sub(reserve){observed.deferred=true;}else{take_work(work,charge)?;match observed_context_learning::FrozenBlock::right(&mut right_cache,m,&ids,mask_position,anchor,memory/8,c){Ok(Some(right))=>match observed.observe(m,&output,right,target,offset,range,anchor){Ok(())=>{},Err(e)if e.starts_with("E_NUMERIC")=>observed.deferred=true,Err(e)=>return Err(e)},Ok(None)=>observed.deferred=true,Err(e)if e.starts_with("E_RESOURCE")=>observed.deferred=true,Err(e)=>return Err(e)}}}}
 }
 if offset!=text.len(){return Err("E_INTEGRITY: original contextual inference source bytes changed".into());}if causal_qualified&&causal.cohort.len()!=targets.len()||latent_qualified&&latent.targets!=targets.len()as u64{return Err("E_RESOURCE: complete original numerical context cohort not projected".into());}Ok((causal,latent,observed))
}
fn infer_branch(m:&Checkpoint,text:&str,prefix:&str,target:&BTreeMap<usize,usize>,admitted:&BTreeSet<String>,sa:&BTreeMap<String,Value>,sb:&BTreeMap<String,Value>,isa:&BTreeMap<String,Value>,isb:&BTreeMap<String,Value>,work:&mut u64,memory:u64,latent_qualified:bool,observed_qualified:bool,c:&AtomicBool)->Result<(Vec<Value>,CurrentLatentSupport,CurrentObservedSupport)>{
 let length=prefix.len().saturating_add(text.len());if (length as u64).saturating_mul(64)>memory/4{return Err("E_RESOURCE: native structural inference source extent".into());}let encoder=m.encoder(prefix.len().max(text.len()),memory,*work,false);take_work(work,encoder.work_extent(prefix.len()).saturating_add(encoder.work_extent(text.len())))?;
 let prior=encoder.encode(prefix);let targets=encoder.encode(text);let original_ids=if m.has_observed_role_context_learning()||observed_qualified{Some(std::iter::once(BOS).chain(prior.iter().copied()).chain(targets.iter().copied()).chain([EOS]).collect::<Vec<_>>())}else{None};let mut right_cache=None;let mut state=m.initial();let mut cache=attention_cache::Cache::new();let mut result=Vec::new();let mut offset=0usize;let mut extent=0u64;let mut latent=CurrentLatentSupport::default();let mut observed=CurrentObservedSupport::default();
 // Optional association measurement cannot consume the existing grammar
 // projection's ordinary allocation. The actual qualified role reading
 // remains available even when the extra same-source comparison is deferred.
 let mut observed_budget=*work/8;
 for (position,id) in std::iter::once(BOS).chain(prior.iter().copied()).chain(targets.iter().copied()).enumerate(){cancelled(c)?;take_work(work,attention_cache::Cache::consume_cost(m))?;state=m.step(id,&state);let top=state.last().unwrap();cache.append(m,top);if position<=prior.len(){continue;}
  let previous=offset;offset=offset.checked_add(m.pieces.get(id).ok_or("E_INTEGRITY: exact native source token")?.len()).ok_or("E_RESOURCE: original source span extent")?;
  let spans=target.range((std::ops::Bound::Excluded(previous),std::ops::Bound::Included(offset))).filter(|(end,_)|m.structural_subspan_features||**end==offset).collect::<Vec<_>>();if spans.is_empty(){continue;}
  take_work(work,attention_cache::Cache::predict_cost(m,cache.len()))?;let output=cache.output(m,top);
  // Reuse the exact current causal attention output at an already
  // admitted native role-bearing source boundary. Its ordinary predict
  // cost covers the vocabulary distribution; no second model replay.
  let next=position-prior.len();
  if latent_qualified&&next<targets.len(){
   let order=m.context_order();let current_take=next.min(order);let prefix_take=order-current_take;
   let mut history=Vec::new();if prefix_take>0{if prefix_take>prior.len(){history.push(BOS);}history.extend_from_slice(&prior[prior.len().saturating_sub(prefix_take)..]);}history.extend_from_slice(&targets[next-current_take..next]);
   let(combined,_,suffix)=m.contextual_competition_distributions(&output,&history);
   if let Some(suffix)=suffix{latent.observe(targets[next],offset,&combined,&suffix)?;}
  }
  let learned_right=if let Some(ids)=original_ids.as_ref().filter(|_|m.has_observed_role_context_learning()){
      take_work(work,observed_context_learning::FrozenBlock::cost(m,ids,position,prior.len()+1,right_cache.as_ref()))?;
      observed_context_learning::FrozenBlock::right(&mut right_cache,m,ids,position,prior.len()+1,memory/8,c)?
  }else{None};
  for (&end,&start) in spans{let subspan=if end==offset{&[][..]}else{&text.as_bytes()[start..end]};take_work(work,(m.config.width as u64).saturating_mul((m.config.structural_role_classes as u64).saturating_add(subspan.len()as u64*4)))?;let next=position-prior.len();let finish=next.saturating_add(m.config.context).min(targets.len());let following=if m.structural_context_features{&targets[next..finish]}else{&[]};take_work(work,(following.len()as u64).saturating_mul(m.config.width as u64).saturating_mul(12))?;let p=m.role_probabilities(&observed_context_learning::merge_right(m.exact_role_representation(&output,subspan,following),learned_right));let Some((best,&score))=p.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1).then(b.0.cmp(&a.0)))else{continue;};let mut proposed=vec![(m.role_labels[best].clone(),score)];if m.structural_context_features{proposed.extend(role_component_predictions(&m.role_labels,&p));}for(label,score)in proposed{let (selection_witness,held_witness)=if subspan.is_empty(){(sa.get(&label),sb.get(&label))}else{(isa.get(&label),isb.get(&label))};if !admitted.contains(&label)||selection_witness.is_none()||held_witness.is_none(){continue;}
  // The held receipt qualified top-role precision only. Other numerical
  // scores may be useful uncertainty, but cannot be represented as equally
  // qualified roles merely by taking a top-k list.
  let row=json!({"originalByteSpan":[start,end],"originalSurface":&text[start..end],"actualExactSubspanRepresentation":!subspan.is_empty(),"actualCanonicalPieceContextEndsAt":offset,"actualObservedFollowingSourcePieces":following.len(),"actualOriginalRoleContextRepresentation":m.structural_context_features,"actualLearnedObservedContextRoleRepresentation":m.has_observed_role_context_learning(),"actualRoleFactorScope":role_component_scope(&label),"actualCompleteJointRolePredicted":role_component_scope(&label)=="joint","actualPredictedOriginalStructuralRole":label,"nativeRoleModelScore":score,"selectionIndependentRoleWitness":selection_witness,"heldoutIndependentRoleWitness":held_witness,"currentRoleTruthEstablished":false});extent=extent.saturating_add(serde_json::to_vec(&row).map_err(|e|e.to_string())?.len()as u64*4);if extent>memory/4{return Err("E_RESOURCE: native structural inference receipt extent".into());}result.push(row);}
 }
 if observed_qualified&&!observed.deferred&&next<targets.len(){
  if let Some(ids)=original_ids.as_ref(){
   let anchor=prior.len()+1;let mask_position=position+1;let r=observed_context_learning::suffix_range(m,ids,mask_position,anchor);
   if !r.is_empty(){
    let charge=observed_context_learning::FrozenBlock::cost(m,ids,mask_position,anchor,right_cache.as_ref()).saturating_add(observed_context_learning::Assessment::score_cost(m));
    if charge>observed_budget||charge>*work{observed.deferred=true;}else{
     take_work(work,charge)?;observed_budget-=charge;
     match observed_context_learning::FrozenBlock::right(&mut right_cache,m,ids,mask_position,anchor,memory/8,c){
      Ok(Some(right))=>match observed.observe(m,&output,right,targets[next],offset,r,anchor){Ok(())=>{},Err(e)if e.starts_with("E_NUMERIC")=>observed.deferred=true,Err(e)=>return Err(e)},
      Ok(None)=>observed.deferred=true,Err(e)if e.starts_with("E_RESOURCE")=>observed.deferred=true,Err(e)=>return Err(e)
     }
    }
   }
  }
 }
 }
 if offset!=text.len(){return Err("E_INTEGRITY: original structural inference source bytes changed".into());}Ok((result,latent,observed))
}
