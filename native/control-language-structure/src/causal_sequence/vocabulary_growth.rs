//! Preserve actual learned lexical identities and recurrent coefficients while
//! acquiring new byte pieces from fresh exact original source. The previous
//! validated checkpoint is not mutated or activated by a new candidate.
use super::*;

pub(super) fn expand(mut m:Checkpoint,rows:&[Example],requested:Config,pin:&str,memory:u64,mut work:u64,c:&AtomicBool)->Result<(Checkpoint,Value)>{
 cancelled(c)?;
 if m.fit_cursor.is_some()||m.quantized.is_some()||m.context_adapter.is_some()||m.updates==0||m.tokens==0||!m.source_inventory_complete||pin.len()!=64{
  return Err("E_SCOPE: vocabulary growth requires a complete exact native FP32 predecessor".into());
 }
 m.valid(memory,work,true)?;
 if rows.is_empty()||rows.iter().any(|r|r.text.is_empty()||r.source.is_empty()){return Err("E_INPUT: exact fresh original vocabulary source required".into());}
 let old_v=m.pieces.len();let old_width=m.config.output_group_width(old_v);
 let mut compatible=m.config.clone();compatible.vocabulary=requested.vocabulary;
 if compatible.factored_output{compatible.factored_group_width=old_width;}
 if serde_json::to_value(&compatible).map_err(|e|e.to_string())?!=serde_json::to_value(&requested).map_err(|e|e.to_string())?||requested.vocabulary<=old_v{
  return Err("E_REVISION: vocabulary successor must preserve recurrent architecture and incumbent output group membership".into());
 }
 let old_n=m.parameter_count();let old_extent=(old_n as u64).saturating_mul(4).saturating_add(if m.config.adaptive_optimizer{adaptive_optimizer::extent(old_n)}else{0}).saturating_add(m.expert_resident()).saturating_add(source_resident_bytes(rows));
 let available=memory.checked_sub(old_extent).ok_or("E_RESOURCE: preserve original learned predecessor and lexical source during growth")?;
 let (pieces,merges)=indexed_vocabulary::extend(rows,&m.pieces,&m.merges,requested.vocabulary,&mut work,available,c)?;
 let new_v=pieces.len();if new_v==old_v{return Err("E_SCOPE: original fresh material did not establish a new merge".into());}
 if pieces[..old_v]!=m.pieces[..]||merges[..m.merges.len()]!=m.merges[..]{return Err("E_INTEGRITY: original native lexical identity changed".into());}
 let new_n=requested.check_adaptive_fit(new_v,available,work,0)?;let d=m.config.width;
 take_work(&mut work,(new_n as u64).saturating_add(old_n as u64).saturating_mul(3))?;
 let old_bias=m.bias();let new_bias=new_n-new_v;
 let old_roles=m.structural_role_offset();let new_roles=new_bias-requested.structural_role_classes*(d+1);
 let old_groups=if m.config.factored_output{m.config.output_groups(old_v)}else{0};
 let new_groups=if requested.factored_output{requested.output_groups(new_v)}else{0};
 let old_factor=old_roles-old_groups*(d+1);let new_factor=new_roles-new_groups*(d+1);
 let mut segments=vec![(0,0,old_v*d),(old_v*d,new_v*d,old_factor-old_v*d),
  (old_factor,new_factor,old_groups*d),(old_factor+old_groups*d,new_factor+new_groups*d,old_groups),
  (old_roles,new_roles,old_bias-old_roles),(old_bias,new_bias,old_v)];
 segments.retain(|x|x.2>0);segments.sort_by_key(|x|x.1);
 let mut combined=Vec::<(usize,usize,usize)>::new();for row in segments{if let Some(last)=combined.last_mut(){if last.0+last.2==row.0&&last.1+last.2==row.1{last.2+=row.2;continue;}}combined.push(row);}
 if combined.iter().map(|x|x.2).sum::<usize>()!=old_n{return Err("E_INTEGRITY: vocabulary expansion omitted learned coefficients".into());}
 let mut weights=vec![0f32;new_n];for &(old,new,count) in &combined{cancelled(c)?;weights[new..new+count].copy_from_slice(&m.weights[old..old+count]);}
 // A new piece starts from its actual old compositional constituents, not
 // an unrelated random embedding. Low prior mass protects previous tokens;
 // later acquisition can change it. This is not established semantic meaning.
 let lowest=m.weights[old_bias..].iter().copied().fold(f32::INFINITY,f32::min);
 for id in old_v..new_v{
  cancelled(c)?;let (a,b)=merges[id-BASE];let al=pieces[a].len()as f32;let bl=pieces[b].len()as f32;
  for j in 0..d{weights[id*d+j]=(al*weights[a*d+j]+bl*weights[b*d+j])/(al+bl);}
  weights[new_bias+id]=(weights[new_bias+a].min(weights[new_bias+b])-2.).max(lowest-6.);
 }
 if new_groups>old_groups{
  let start=new_factor+new_groups*d;let prior=weights[start..start+old_groups].iter().copied().fold(f32::INFINITY,f32::min);
  for g in old_groups..new_groups{weights[start+g]=prior-2.-((new_groups-old_groups)as f32).ln();}
 }
 let optimizer=m.optimizer_state.as_ref().map(|state|state.remap_whole_blocks(old_n,new_n,&combined));
 let retained_blocks=optimizer.as_ref().map(AdaptiveOptimizerState::active_block_count).unwrap_or(0);
 let original_expert=m.context_expert.take().is_some();m.config=requested;m.pieces=pieces;m.merges=merges;m.weights=weights;m.optimizer_state=optimizer;
 m.valid(memory,work,true)?;
 Ok((m,json!({"schema":"asterion.control.original-vocabulary-growth/1","predecessorCheckpointSha256":pin,"actualPriorVocabularyIdentitiesPreserved":old_v,
  "actualNewSourceDerivedPieces":new_v-old_v,"actualPriorLearnedCoefficientsPreserved":old_n,"actualNewCoefficients":new_n-old_n,
  "actualPriorFactorGroupsPreserved":old_groups,"actualNewFactorGroups":new_groups-old_groups,"actualExactOptimizerHistoryBlocksRetained":retained_blocks,
  "actualCompatibilityIndependentAssessmentRequired":true,"actualPriorVocabularyBoundExpertRemainsInPredecessor":original_expert,
  "actualNewSourceCompetenceEstablished":false,"actualProductionActivationAuthorized":false,"candidateActivated":false,"remainingWork":work})))
}
