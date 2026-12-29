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
/// Exact byte-piece alignment. A role is supervised only at the actual final
/// byte of its original token. If a merge spans a token boundary the unseen
/// internal role stays unresolved rather than inventing a target position.
pub(super) fn align(m:&Checkpoint,row:&Example,ids:&[usize],prefix_targets:usize)->Result<Vec<Option<usize>>>{
 let mut result=vec![None;ids.len().saturating_sub(1)];if m.config.structural_role_classes==0||row.structural_roles.is_empty(){return Ok(result);}validate_row(row)?;let mut offset=0usize;let mut next=0;for (i,&id) in ids.iter().enumerate().skip(prefix_targets+1){if id==EOS{break;}let piece=m.pieces.get(id).ok_or("E_INTEGRITY: learned byte piece")?;offset=offset.checked_add(piece.len()).ok_or("E_RESOURCE: source token alignment extent")?;while next<row.structural_roles.len()&&row.structural_roles[next].byte_end<offset{next+=1;}if next<row.structural_roles.len()&&row.structural_roles[next].byte_end==offset&&i<result.len(){let label=&row.structural_roles[next].role;if let Ok(role)=m.role_labels.binary_search(label){result[i]=Some(role);}next+=1;}}
 if offset!=row.text.len(){return Err("E_INTEGRITY: exact original role byte-piece replay differs".into());}Ok(result)
}
impl Checkpoint{
 pub(super) fn structural_role_offset(&self)->usize{self.bias()-self.config.structural_role_classes*(self.config.width+1)}
 pub(super) fn role_probabilities(&self,h:&[f32])->Vec<f32>{let d=self.config.width;let n=self.config.structural_role_classes;let start=self.structural_role_offset();let mut out=(0..n).map(|i|self.weight(start+n*d+i)+self.dot_weights(start+i*d,h)).collect::<Vec<_>>();let max=out.iter().copied().fold(f32::NEG_INFINITY,f32::max);let z=out.iter_mut().map(|v|{*v=(*v-max).exp();*v}).sum::<f32>();for v in &mut out{*v/=z;}out}
 pub(super) fn role_backward<G:gradient_storage::Sink+?Sized>(&self,h:&[f32],target:usize,mut p:Vec<f32>,grad:&mut G)->Vec<f32>{let d=self.config.width;let start=self.structural_role_offset();let n=p.len();p[target]-=1.;let mut dy=vec![0.;d];for(i,&e)in p.iter().enumerate(){let e=e*0.25;let row=start+i*d;grad.add(start+n*d+i,e);numerics::axpy(grad.range_mut(row,d),h,e);numerics::axpy(&mut dy,&self.weights[row..row+d],e);}dy}
}

/// Independent evaluation on original held source groups, never on a model-generated label.
/// Exact role inventory coverage and aligned targets remain distinct from accuracy.
pub(super) fn assess(q:&Value,m:&Checkpoint,mut work:u64,memory:u64,c:&AtomicBool)->Result<Value>{
 if m.config.structural_role_classes==0||m.structural_target_tokens==0||m.fit_cursor.is_some()||!m.source_inventory_complete{return Err("E_SCOPE: completed structurally supervised native fitting candidate required".into());}
 let rows:Vec<Example>=serde_json::from_value(q["rows"].clone()).map_err(|_|"E_INPUT: independent original role rows")?;
 if rows.is_empty()||rows.iter().map(Example::size).sum::<usize>() as u64>memory/16{return Err("E_RESOURCE: independent role assessment source extent".into());}
 for r in &rows{validate_row(r)?;if m.source_ids.contains(&hash(r.source.as_bytes()))||m.source_text_digests.contains(&hash(r.text.as_bytes()))||m.source_text_digests.contains(&r.content_digest()){return Err("E_SCOPE: original source overlap in role assessment".into());}}
 let max=rows.iter().map(|r|r.text.len().max(r.prefix.len())).max().unwrap_or(0);
 let encoder=m.encoder(max,memory,work,false);
 let mut original=0usize;let mut known=0usize;let mut aligned=0usize;let mut correct=0usize;let mut loss=0.;let mut by_language=BTreeMap::<String,(usize,usize,usize,usize)>::new();let mut confusion=BTreeMap::<(String,String),usize>::new();let mut measured=BTreeMap::<(String,String),(u64,u64,u64,BTreeSet<String>)>::new();let mut groups=BTreeSet::new();
 for r in &rows{cancelled(c)?;groups.insert(hash(r.source.as_bytes()));let count=r.structural_roles.len();let admitted=r.structural_roles.iter().filter(|x|m.role_labels.binary_search(&x.role).is_ok()).count();original+=count;known+=admitted;let language=by_language.entry(r.language.clone()).or_default();language.0+=count;language.1+=admitted;
 take_work(&mut work,encoder.work_extent(r.prefix.len()).saturating_add(encoder.work_extent(r.text.len())))?;
 let prefix=encoder.encode(&r.prefix);let prefix_targets=prefix.len();let ids=std::iter::once(BOS).chain(prefix).chain(encoder.encode(&r.text)).chain([EOS]).collect::<Vec<_>>();let targets=align(m,r,&ids,prefix_targets)?;
 let mut state=m.initial();let mut cache=attention_cache::Cache::new();
 for (i,&id) in ids[..ids.len()-1].iter().enumerate(){cancelled(c)?;take_work(&mut work,attention_cache::Cache::consume_cost(m))?;state=m.step(id,&state);let top=state.last().unwrap();cache.append(m,top);let Some(target)=targets[i]else{continue;};
 take_work(&mut work,attention_cache::Cache::predict_cost(m,cache.len()).saturating_add((m.config.width*m.config.structural_role_classes) as u64))?;let p=m.role_probabilities(&cache.output(m,top));let prediction=p.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1).then(b.0.cmp(&a.0))).map(|(i,_)|i).ok_or("E_INTEGRITY: empty native role distribution")?;
 aligned+=1;language.2+=1;if target==prediction{correct+=1;language.3+=1;}
 let actual=m.role_labels[target].clone();let predicted=m.role_labels[prediction].clone();measured.entry((r.language.clone(),actual.clone())).or_default().0+=1;let witness=measured.entry((r.language.clone(),predicted.clone())).or_default();witness.1+=1;witness.2+=u64::from(actual==predicted);witness.3.insert(hash(r.source.as_bytes()));
 loss-=f64::from(p[target].max(1e-20).ln());*confusion.entry((m.role_labels[target].clone(),m.role_labels[prediction].clone())).or_default()+=1;
 }}
 if original==0||aligned==0{return Err("E_SCOPE: no independently aligned original structural roles".into());}
 let mut report=json!({"schema":"asterion.control.native-original-role-assessment/2","exactCheckpointSha256":q["checkpointSha256"],"originalPartition":q["originalPartition"],"originalRoleRowDigest":digest_rows(&rows),"originalIndependentSourceGroupDigests":groups,"actualPerLanguageRoleMeasures":measured.into_iter().map(|((language,role),(actual,predicted,correct,groups))|json!({"language":language,"role":role,"actual":actual,"predicted":predicted,"correct":correct,"predictedSourceGroupDigests":groups})).collect::<Vec<_>>(),"originalRoleTargets":original,"knownRoleTargets":known,"alignedOriginalTargets":aligned,"correctAlignedTargets":correct,"alignedRoleAccuracy":correct as f64/aligned as f64,"allOriginalRoleCoverage":aligned as f64/original as f64,"meanRoleCrossEntropy":loss/aligned as f64,"exactSourceAndTextDisjoint":true,"independentOriginalGroups":groups.len(),"perLanguage":by_language.into_iter().map(|(language,(original,known,aligned,correct))|json!({"language":language,"original":original,"known":known,"aligned":aligned,"correct":correct})).collect::<Vec<_>>(),"roleConfusion":confusion.into_iter().map(|((actual,predicted),count)|json!({"actual":actual,"predicted":predicted,"count":count})).collect::<Vec<_>>(),"candidateActivated":false,"generalUnderstandingQualified":false,"weightsUpdated":false,"remainingWork":work});let digest=hash(&serde_json::to_vec(&report).map_err(|e|e.to_string())?);report["actualRoleAssessmentDigest"]=json!(digest);Ok(report)
}

/// Persistent role metrics accompanying the existing frozen token evaluation.
/// Source inventories are initialized once. Only conditional native contextual
/// predictions update the accumulator; ablated and unaligned roles are not
/// silently counted twice or reused as true labels.
#[derive(Clone,Serialize,Deserialize,Default)]pub(super) struct RoleAssessment{original:u64,known:u64,aligned:u64,correct:u64,loss:f64,by_language:BTreeMap<String,(u64,u64,u64,u64)>,measures:BTreeMap<String,RoleMeasure>,groups:BTreeSet<String>,confusion:BTreeMap<String,u64>}
#[derive(Clone,Serialize,Deserialize)]struct RoleMeasure{language:String,role:String,actual:u64,predicted:u64,correct:u64,groups:BTreeSet<String>}
impl RoleAssessment{
 pub(super) fn new(m:&Checkpoint,rows:&[Example])->Self{let mut out=Self::default();for row in rows{out.groups.insert(hash(row.source.as_bytes()));let n=row.structural_roles.len()as u64;let known=row.structural_roles.iter().filter(|role|m.role_labels.binary_search(&role.role).is_ok()).count()as u64;out.original+=n;out.known+=known;let stat=out.by_language.entry(row.language.clone()).or_default();stat.0+=n;stat.1+=known;}out}
 pub(super) fn active(&self)->bool{self.original>0&&self.known>0}
 pub(super) fn valid(&self)->bool{self.correct<=self.aligned&&self.aligned<=self.known&&self.known<=self.original&&self.loss.is_finite()&&self.loss>=0.&&self.by_language.values().all(|(o,k,a,c)|c<=a&&a<=k&&k<=o)&&self.by_language.values().map(|x|x.2).sum::<u64>()==self.aligned&&self.by_language.values().map(|x|x.3).sum::<u64>()==self.correct&&self.measures.values().all(|m|m.correct<=m.actual.min(m.predicted)&&m.groups.is_subset(&self.groups))}
 fn measure(&mut self,language:&str,label:&str)->&mut RoleMeasure{let key=format!("{}:{}:{}",language.len(),language,label);self.measures.entry(key).or_insert_with(||RoleMeasure{language:language.into(),role:label.into(),actual:0,predicted:0,correct:0,groups:BTreeSet::new()})}
 pub(super) fn observe(&mut self,m:&Checkpoint,row:&Example,target:usize,output:&[f32])->Result<()> {let p=m.role_probabilities(output);let prediction=p.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1).then(b.0.cmp(&a.0))).map(|(i,_)|i).ok_or("E_INTEGRITY: empty native original role distribution")?;let actual=m.role_labels.get(target).ok_or("E_INTEGRITY: original role label")?;let predicted=&m.role_labels[prediction];let hit=u64::from(target==prediction);self.aligned+=1;self.correct+=hit;self.loss-=f64::from(p[target].max(1e-20).ln());let stat=self.by_language.entry(row.language.clone()).or_default();stat.2+=1;stat.3+=hit;self.measure(&row.language,actual).actual+=1;let witness=self.measure(&row.language,predicted);witness.predicted+=1;witness.correct+=hit;witness.groups.insert(hash(row.source.as_bytes()));*self.confusion.entry(serde_json::to_string(&[actual,predicted]).map_err(|e|e.to_string())?).or_default()+=1;Ok(())}
 pub(super) fn receipt(&self,pin:&str,part:&str,source_digest:&str)->Result<Value>{if !self.valid()||self.aligned==0{return Ok(Value::Null);}let mut report=json!({"schema":"asterion.control.native-original-role-assessment/2","exactCheckpointSha256":pin,"originalPartition":part,"originalRoleRowDigest":source_digest,"originalIndependentSourceGroupDigests":self.groups,"actualPerLanguageRoleMeasures":self.measures.values().map(|m|json!({"language":m.language,"role":m.role,"actual":m.actual,"predicted":m.predicted,"correct":m.correct,"predictedSourceGroupDigests":m.groups})).collect::<Vec<_>>(),"originalRoleTargets":self.original,"knownRoleTargets":self.known,"alignedOriginalTargets":self.aligned,"correctAlignedTargets":self.correct,"alignedRoleAccuracy":self.correct as f64/self.aligned as f64,"allOriginalRoleCoverage":self.aligned as f64/self.original as f64,"meanRoleCrossEntropy":self.loss/self.aligned as f64,"exactSourceAndTextDisjoint":true,"independentOriginalGroups":self.groups.len(),"perLanguage":self.by_language.iter().map(|(language,(original,known,aligned,correct))|json!({"language":language,"original":original,"known":known,"aligned":aligned,"correct":correct})).collect::<Vec<_>>(),"candidateActivated":false,"generalUnderstandingQualified":false,"weightsUpdated":false,"actualResumableJointFrozenEvaluation":true});let digest=hash(&serde_json::to_vec(&report).map_err(|e|e.to_string())?);report["actualRoleAssessmentDigest"]=json!(digest);Ok(report)}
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
 for row in receipt["actualPerLanguageRoleMeasures"].as_array().ok_or("E_INTEGRITY: original language role measures")?.iter().filter(|v|v["language"]==language){let role=row["role"].as_str().ok_or("E_INTEGRITY: original role label")?;let actual=row["actual"].as_u64().ok_or("E_INTEGRITY: actual original role count")?;let predicted=row["predicted"].as_u64().ok_or("E_INTEGRITY: predicted role count")?;let correct=row["correct"].as_u64().ok_or("E_INTEGRITY: correct role count")?;let observed=row["predictedSourceGroupDigests"].as_array().ok_or("E_INTEGRITY: structural role prediction group coverage")?.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>();
  if correct>actual.min(predicted)||actual>aligned||predicted>aligned||observed.iter().any(|g|!groups.contains(*g)){return Err("E_INTEGRITY: original role measure counts or group scope".into());}
  let(lower,_)=interval(correct,predicted);let(_,base_upper)=interval(actual,aligned);if actual>0&&observed.len()>=2&&lower>base_upper&&lower>0.5{out.insert(role.into(),json!({"actualPredictionCount":predicted,"actualCorrectCount":correct,"actualPrecisionLowerBound":lower,"actualMarginalRoleUpperBound":base_upper,"actualIndependentPredictionSourceGroups":observed.len()}));}
 }Ok(out)
}
/// Native read-only projection of an independently qualified *source role*
/// model on exact current original token spans. Only an authenticated host
/// Work consumer may supply the two revalidated receipts for this exact
/// checkpoint. No generated answer, new world predicate, or action follows.
pub(super) fn infer(q:&Value,m:&Checkpoint,mut work:u64,memory:u64,c:&AtomicBool)->Result<Value>{
 if m.config.structural_role_classes==0||m.structural_target_tokens==0||m.fit_cursor.is_some()||!m.source_inventory_complete||q["exactOwnerReviewedStructuralQualificationRevalidated"]!=true||q["activationAuthorized"]!=false||q["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: reviewed frozen original structural qualification required".into());}
 let pin=q["checkpointSha256"].as_str().ok_or("E_SCOPE: exact frozen structural checkpoint")?;let selection=&q["selectionRoleAssessment"];let held=&q["heldoutRoleAssessment"];let a=receipt_groups(selection,pin,"selection")?;let b=receipt_groups(held,pin,"heldout")?;if !a.is_disjoint(&b)||a.iter().chain(&b).any(|g|m.source_ids.contains(g)){return Err("E_SCOPE: structural source groups overlap".into());}
 let text=q["text"].as_str().ok_or("E_INPUT: exact original current text")?;let prefix=q["prefix"].as_str().unwrap_or("");let requested=q["language"].as_str().unwrap_or("auto");let identity=if requested=="auto"{Some(crate::language_id_runtime::identify(text,memory/4)?)}else{None};let language=if let Some(source)=&identity{let Some(language)=source["language"].as_str().filter(|_|source["sourceEvidenceQualified"]==true)else{return Ok(json!({"schema":"asterion.control.native-qualified-source-role-priors/1","exactCheckpointSha256":pin,"currentOriginalTextSha256":hash(text.as_bytes()),"currentOriginalPrefixSha256":hash(prefix.as_bytes()),"actualQualifiedNativeRolePriors":[],"currentOriginalLanguageUnresolved":true,"candidateActivated":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false,"weightsUpdated":false}));};language}else{requested};let sa=eligible(selection,language,&a)?;let sb=eligible(held,language,&b)?;let admitted=sa.keys().filter(|role|sb.contains_key(*role)&&m.role_labels.binary_search(*role).is_ok()).cloned().collect::<BTreeSet<_>>();if admitted.is_empty(){return Ok(json!({"schema":"asterion.control.native-qualified-source-role-priors/1","exactCheckpointSha256":pin,"currentOriginalTextSha256":hash(text.as_bytes()),"currentOriginalPrefixSha256":hash(prefix.as_bytes()),"sourceLanguage":language,"actualCurrentOriginalLanguageEvidence":identity,"actualQualifiedNativeRolePriors":[],"actualIndependentlyQualifiedRoleLabels":[],"candidateActivated":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false,"generalUnderstandingQualified":false,"weightsUpdated":false}));}
 let generated_spans=if q.get("tokenSpans").is_none(){let model=if language=="en"{crate::embedded::model(memory/4)?}else{&crate::multilingual_pack::get(language,memory/4)?.ok_or("E_SCOPE: no current independent native source segmentation model")?.model};Some(crate::tokenize(text,model,memory/8,c)?.iter().map(|t|json!([t.start,t.end])).collect::<Vec<_>>())}else{None};let spans=if let Some(spans)=&generated_spans{spans}else{q["tokenSpans"].as_array().ok_or("E_INPUT: current original token spans")?};let mut target=BTreeMap::new();let mut last=0usize;
 for span in spans{let start=span[0].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_INPUT: original role span start")?;let end=span[1].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_INPUT: original role span end")?;if start<last||start>=end||text.get(start..end).is_none(){return Err("E_INPUT: overlapping or invalid original role spans".into());}target.insert(end,start);last=end;}
 let context_sources=q["actualOriginalContextSourcePins"].as_array().cloned().unwrap_or_default();
 let contextual=!prefix.is_empty()&&!context_sources.is_empty()&&q["actualExactOwnerContextPrefixRevalidated"]==true;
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
 let modes=if contextual{vec![("current-original-only","",Vec::new()),("exact-context-conditioned",prefix,context_pins.clone())]}else if !prefix.is_empty(){vec![("caller-supplied-context",prefix,Vec::new())]}else{vec![("current-original-only","",Vec::new())]};
 for (branch,history,pins) in modes{
  let before=work;match infer_branch(m,text,history,&target,&admitted,&sa,&sb,&mut work,memory,c){
   Ok(mut found)=>{let branch_pin=hash(history.as_bytes());for row in &mut found{row["actualInferenceContextBranch"]=json!(branch);row["actualInferencePrefixSha256"]=json!(branch_pin);row["actualCurrentContextSpecificCompetenceNotIndependentlyEstablished"]=json!(true);}
    branch_reports.push(json!({"branch":branch,"actualInferencePrefixSha256":branch_pin,"actualQualifiedRoleCount":found.len(),"actualOriginalContextSourcePins":pins,"actualWork":before.saturating_sub(work),"complete":true}));rows.extend(found);},
   Err(e)if e.starts_with("E_RESOURCE")&&!branch_reports.is_empty()=>{branch_reports.push(json!({"branch":branch,"complete":false,"actualResourceBoundary":e,"actualWork":before.saturating_sub(work)}));},
   Err(e)=>return Err(e)
  }
 }
 Ok(json!({"schema":"asterion.control.native-qualified-source-role-priors/1","exactCheckpointSha256":pin,"currentOriginalTextSha256":hash(text.as_bytes()),"currentOriginalPrefixSha256":if contextual||!prefix.is_empty(){prefix_pin}else{empty_pin},"sourceLanguage":language,"actualCurrentOriginalLanguageEvidence":identity,"actualQualifiedNativeRolePriors":rows,"actualSourceTokenSpanCount":spans.len(),"actualIndependentlyQualifiedRoleLabels":admitted,"actualOriginalNumericalContextBranches":branch_reports,"actualContextSpecificGeneralizationNotIndependentlyQualified":true,"selectionRoleAssessmentDigest":selection["actualRoleAssessmentDigest"],"heldoutRoleAssessmentDigest":held["actualRoleAssessmentDigest"],"candidateActivated":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false,"generalUnderstandingQualified":false,"weightsUpdated":false,"remainingWork":work}))
}
fn infer_branch(m:&Checkpoint,text:&str,prefix:&str,target:&BTreeMap<usize,usize>,admitted:&BTreeSet<String>,sa:&BTreeMap<String,Value>,sb:&BTreeMap<String,Value>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Vec<Value>>{
 let length=prefix.len().saturating_add(text.len());if (length as u64).saturating_mul(64)>memory/4{return Err("E_RESOURCE: native structural inference source extent".into());}let encoder=m.encoder(prefix.len().max(text.len()),memory,*work,false);take_work(work,encoder.work_extent(prefix.len()).saturating_add(encoder.work_extent(text.len())))?;
 let prior=encoder.encode(prefix);let targets=encoder.encode(text);let mut state=m.initial();let mut cache=attention_cache::Cache::new();let mut result=Vec::new();let mut offset=0usize;let mut extent=0u64;
 for (position,id) in std::iter::once(BOS).chain(prior.iter().copied()).chain(targets.iter().copied()).enumerate(){cancelled(c)?;take_work(work,attention_cache::Cache::consume_cost(m))?;state=m.step(id,&state);let top=state.last().unwrap();cache.append(m,top);if position<=prior.len(){continue;}
  offset=offset.checked_add(m.pieces.get(id).ok_or("E_INTEGRITY: exact native source token")?.len()).ok_or("E_RESOURCE: original source span extent")?;let Some(&start)=target.get(&offset)else{continue;};take_work(work,attention_cache::Cache::predict_cost(m,cache.len()).saturating_add((m.config.width*m.config.structural_role_classes)as u64))?;let p=m.role_probabilities(&cache.output(m,top));let Some((best,&score))=p.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1).then(b.0.cmp(&a.0)))else{continue;};let label=&m.role_labels[best];if !admitted.contains(label){continue;}
  // The held receipt qualified top-role precision only. Other numerical
  // scores may be useful uncertainty, but cannot be represented as equally
  // qualified roles merely by taking a top-k list.
  let row=json!({"originalByteSpan":[start,offset],"originalSurface":&text[start..offset],"actualPredictedOriginalStructuralRole":label,"nativeRoleModelScore":score,"selectionIndependentRoleWitness":sa[label],"heldoutIndependentRoleWitness":sb[label],"currentRoleTruthEstablished":false});extent=extent.saturating_add(serde_json::to_vec(&row).map_err(|e|e.to_string())?.len()as u64*4);if extent>memory/4{return Err("E_RESOURCE: native structural inference receipt extent".into());}result.push(row);
 }
 if offset!=text.len(){return Err("E_INTEGRITY: original structural inference source bytes changed".into());}Ok(result)
}
