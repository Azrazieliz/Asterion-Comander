//! Native auxiliary structural objective over actual original annotated
//! source-token spans. The role head shares the causal recurrent/attention
//! representation with token prediction; it is not a parallel external
//! classifier or synthetic question/answer label inventory.
use super::*;
#[derive(Clone,Serialize,Deserialize)]pub struct StructuralRoleTarget{pub byte_start:usize,pub byte_end:usize,pub original_text:String,pub role:String}
impl StructuralRoleTarget{pub(super) fn size(&self)->usize{self.original_text.len()+self.role.len()+32}}
pub(super) fn validate_row(row:&Example)->Result<()> {let mut last=0;for r in &row.structural_roles{if r.byte_start<last||r.byte_start>=r.byte_end||row.text.get(r.byte_start..r.byte_end)!=Some(r.original_text.as_str())||r.role.is_empty()||r.role.len()>160{return Err("E_INTEGRITY: original structural role source span or identity".into());}last=r.byte_end;}Ok(())}
pub(super) fn vocabulary(rows:&[Example],classes:usize)->Result<Vec<String>>{let mut labels=BTreeSet::new();for row in rows{validate_row(row)?;for r in &row.structural_roles{labels.insert(r.role.clone());}}if classes==0{return Ok(vec![]);}if labels.len()!=classes{return Err("E_INPUT: exact original fitting structural role class inventory differs from reviewed architecture".into());}Ok(labels.into_iter().collect())}
/// Exact byte-piece alignment. A role is supervised only at the actual final
/// byte of its original token. If a merge spans a token boundary the unseen
/// internal role stays unresolved rather than inventing a target position.
pub(super) fn align(m:&Checkpoint,row:&Example,ids:&[usize],prefix_targets:usize)->Result<Vec<Option<usize>>>{
 let mut result=vec![None;ids.len().saturating_sub(1)];if m.config.structural_role_classes==0||row.structural_roles.is_empty(){return Ok(result);}validate_row(row)?;let mut offset=0usize;let mut next=0;for (i,&id) in ids.iter().enumerate().skip(prefix_targets+1){if id==EOS{break;}let piece=m.pieces.get(id).ok_or("E_INTEGRITY: learned byte piece")?;offset=offset.checked_add(piece.len()).ok_or("E_RESOURCE: source token alignment extent")?;while next<row.structural_roles.len()&&row.structural_roles[next].byte_end<offset&&!row.text.get(row.structural_roles[next].byte_end..offset).is_some_and(|tail|tail.chars().all(char::is_whitespace)){next+=1;}if next<row.structural_roles.len()&&row.structural_roles[next].byte_end<=offset&&i<result.len(){let label=&row.structural_roles[next].role;if let Ok(role)=m.role_labels.binary_search(label){result[i]=Some(role);}next+=1;}}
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
 let mut original=0usize;let mut known=0usize;let mut aligned=0usize;let mut correct=0usize;let mut loss=0.;let mut by_language=BTreeMap::<String,(usize,usize,usize,usize)>::new();let mut confusion=BTreeMap::<(String,String),usize>::new();let mut groups=BTreeSet::new();
 for r in &rows{cancelled(c)?;groups.insert(hash(r.source.as_bytes()));let count=r.structural_roles.len();let admitted=r.structural_roles.iter().filter(|x|m.role_labels.binary_search(&x.role).is_ok()).count();original+=count;known+=admitted;let language=by_language.entry(r.language.clone()).or_default();language.0+=count;language.1+=admitted;
 take_work(&mut work,encoder.work_extent(r.prefix.len()).saturating_add(encoder.work_extent(r.text.len())))?;
 let prefix=encoder.encode(&r.prefix);let prefix_targets=prefix.len();let ids=std::iter::once(BOS).chain(prefix).chain(encoder.encode(&r.text)).chain([EOS]).collect::<Vec<_>>();let targets=align(m,r,&ids,prefix_targets)?;
 let mut state=m.initial();let mut cache=attention_cache::Cache::new();
 for (i,&id) in ids[..ids.len()-1].iter().enumerate(){cancelled(c)?;take_work(&mut work,attention_cache::Cache::consume_cost(m))?;state=m.step(id,&state);let top=state.last().unwrap();cache.append(m,top);let Some(target)=targets[i]else{continue;};
 take_work(&mut work,attention_cache::Cache::predict_cost(m,cache.len()).saturating_add((m.config.width*m.config.structural_role_classes) as u64))?;let p=m.role_probabilities(&cache.output(m,top));let prediction=p.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1).then(b.0.cmp(&a.0))).map(|(i,_)|i).ok_or("E_INTEGRITY: empty native role distribution")?;
 aligned+=1;language.2+=1;if target==prediction{correct+=1;language.3+=1;}
 loss-=f64::from(p[target].max(1e-20).ln());*confusion.entry((m.role_labels[target].clone(),m.role_labels[prediction].clone())).or_default()+=1;
 }}
 if original==0||aligned==0{return Err("E_SCOPE: no independently aligned original structural roles".into());}
 Ok(json!({"schema":"asterion.control.native-original-role-assessment/1","originalRoleTargets":original,"knownRoleTargets":known,"alignedOriginalTargets":aligned,"correctAlignedTargets":correct,"alignedRoleAccuracy":correct as f64/aligned as f64,"allOriginalRoleCoverage":aligned as f64/original as f64,"meanRoleCrossEntropy":loss/aligned as f64,"exactSourceAndTextDisjoint":true,"independentOriginalGroups":groups.len(),"perLanguage":by_language.into_iter().map(|(language,(original,known,aligned,correct))|json!({"language":language,"original":original,"known":known,"aligned":aligned,"correct":correct})).collect::<Vec<_>>(),"roleConfusion":confusion.into_iter().map(|((actual,predicted),count)|json!({"actual":actual,"predicted":predicted,"count":count})).collect::<Vec<_>>(),"candidateActivated":false,"generalUnderstandingQualified":false,"weightsUpdated":false,"remainingWork":work}))
}
