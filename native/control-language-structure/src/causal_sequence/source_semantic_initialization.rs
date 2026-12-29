//! Initialize the native numerical candidate from the actual original fit
//! corpus's contextual token and structural role statistics. The previous
//! random tied embeddings and uniform logits left a tiny source budget to
//! rediscover even ordinary word frequency and shared role structure. No
//! reserved evaluation text, external model, or synthetic labels are used.
use super::*;
fn mix(mut x:u64)->u64{x=(x^(x>>30)).wrapping_mul(0xbf58476d1ce4e5b9);x=(x^(x>>27)).wrapping_mul(0x94d049bb133111eb);x^(x>>31)}
fn text_id(s:&str)->u64{let mut h=0xcbf29ce484222325;for b in s.bytes(){h=(h^(b as u64)).wrapping_mul(0x100000001b3);}h}
fn feature(row:&mut[f32],key:u64,weight:f32){let p=mix(key);let q=mix(key^0x9e3779b97f4a7c15);let n=row.len();row[(p as usize)%n]+=if p>>63==0{weight}else{-weight};row[(q as usize)%n]+=if q>>63==0{weight*0.70710677}else{-weight*0.70710677};}
fn normalize(row:&mut[f32],target:f32){let norm=row.iter().map(|x|f64::from(*x).powi(2)).sum::<f64>().sqrt();if norm.is_finite()&&norm>1e-8{let scale=f64::from(target)/norm;for x in row{*x=(f64::from(*x)*scale)as f32;}}}
/// A low-rank directed transition operator from original observed causal
/// contexts. Tied co-occurrence embeddings alone are symmetric; they cannot
/// express even asymmetric next-token relations. Derive the conditional
/// next embedding from actual fit-only pairs and solve a regularized native
/// least-squares mapping. This initializes real recurrent coefficients, not
/// an unused statistical side table or a model-produced target set.
fn original_causal_projection(cfg:&Config,pieces:&[Vec<u8>],enc:&indexed_tokenizer::Encoder<'_>,rows:&[Example],weights:&mut[f32],source_context_counts:&[u64],target_count:u64,language_weights:&BTreeMap<String,f64>,resident:u64,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Value>{
 let d=cfg.width;let v=pieces.len();let source_cost=rows.iter().map(|r|enc.work_extent(r.prefix.len()).saturating_add(enc.work_extent(r.text.len()))).fold(0u64,u64::saturating_add);
 let reserved_fit=cost(cfg,v,1,true);let allowance=work.saturating_sub(reserved_fit)/2;
 let mut k=d;let extent=|k:usize|(v as u64).saturating_mul(k as u64).saturating_mul(8).saturating_add((k as u64).saturating_mul(k as u64).saturating_mul(48)).saturating_add((v as u64).saturating_mul(16)).saturating_add((d as u64).saturating_mul(32));
 let effort=|k:usize|source_cost.saturating_add((v as u64).saturating_mul(d as u64)).saturating_add(target_count.saturating_mul(k as u64).saturating_mul(4)).saturating_add((v as u64).saturating_mul(k as u64).saturating_mul(k as u64).saturating_mul(4)).saturating_add((k as u64).saturating_mul(k as u64).saturating_mul(k as u64).saturating_mul(4));
 while k>=4&&(extent(k)>memory.saturating_sub(resident)||effort(k)>allowance){k/=2;}
 if k<4||target_count==0{return Ok(json!({"actualFitOnlyDirectedCausalProjectionAcquired":false,"actualResourceDeferred":true,"actualLaterNumericalFitReservationRetained":reserved_fit,"externalModelUsed":false}));}
 take_work(work,effort(k))?;
 // Select coordinates by actual source embedding variance rather than
 // arbitrarily restricting the model to its first coordinate block.
 let mut variance=vec![0f64;d];for id in 0..v{cancelled(c)?;if source_context_counts.get(id).copied().unwrap_or(0)==0{continue;}for(j,&x)in weights[id*d..(id+1)*d].iter().enumerate(){variance[j]+=f64::from(x).powi(2);}}
 let mut coordinates=(0..d).collect::<Vec<_>>();coordinates.sort_by(|a,b|variance[*b].total_cmp(&variance[*a]).then(a.cmp(b)));coordinates.truncate(k);coordinates.sort_unstable();
 let mut accum=vec![0f64;v.checked_mul(k).ok_or("E_RESOURCE: original conditional embedding extent")?];let mut previous=vec![0f64;v];let mut global=vec![0f64;k];let mut transitions=0u64;let mut weighted_transitions=0f64;
 for row in rows{cancelled(c)?;let language_weight=language_weights.get(&row.language).copied().unwrap_or(1.);let prefix=enc.encode(&row.prefix);let target=enc.encode(&row.text);let first=prefix.len();let ids=std::iter::once(BOS).chain(prefix).chain(target).chain(row.target_end()).collect::<Vec<_>>();
  for i in first..ids.len().saturating_sub(1){let (a,b)=(ids[i],ids[i+1]);if a>=v||b>=v{return Err("E_INTEGRITY: exact original causal piece identity".into());}previous[a]+=language_weight;transitions=transitions.saturating_add(1);weighted_transitions+=language_weight;
   for(j,&coordinate)in coordinates.iter().enumerate(){let value=f64::from(weights[b*d+coordinate]);accum[a*k+j]+=language_weight*value;global[j]+=language_weight*value;}
  }
 }
 if transitions!=target_count{return Err("E_INTEGRITY: original fit-only causal transition target coverage changed".into());}
 for x in &mut global{*x/=weighted_transitions;}
 let mut gram=vec![0f64;k*k];let mut cross=vec![0f64;k*k];let mut used=0usize;
 for a in 0..v{cancelled(c)?;let n=previous[a];if n==0.{continue;}used+=1;let mass=n.sqrt();let input=coordinates.iter().map(|&j|f64::from(weights[a*d+j])).collect::<Vec<_>>();
  let wanted=(0..k).map(|j|accum[a*k+j]/n-global[j]).collect::<Vec<_>>();
  for i in 0..k{for j in 0..k{gram[i*k+j]+=mass*input[i]*input[j];cross[i*k+j]+=mass*wanted[i]*input[j];}}
 }
 let diagonal=(0..k).map(|i|gram[i*k+i]).sum::<f64>()/k as f64;let ridge=(diagonal*0.08).max(1e-8);
 for i in 0..k{gram[i*k+i]+=ridge;}
 // Positive-definite regularized normal system, solved once and reused
 // across all actual source-derived conditional coordinate targets.
 let mut lower=vec![0f64;k*k];for i in 0..k{cancelled(c)?;for j in 0..=i{let sum=gram[i*k+j]-(0..j).map(|a|lower[i*k+a]*lower[j*k+a]).sum::<f64>();if i==j{if !sum.is_finite()||sum<=0.{return Ok(json!({"actualFitOnlyDirectedCausalProjectionAcquired":false,"actualSourceConditionalSystemNotNumericallyDistinct":true}));}lower[i*k+j]=sum.sqrt();}else{lower[i*k+j]=sum/lower[j*k+j];}}}
 let mut learned=vec![0f64;k*k];for i in 0..k{cancelled(c)?;let mut tmp=vec![0.;k];for j in 0..k{tmp[j]=(cross[i*k+j]-(0..j).map(|a|lower[j*k+a]*tmp[a]).sum::<f64>())/lower[j*k+j];}
  for j in (0..k).rev(){learned[i*k+j]=(tmp[j]-(j+1..k).map(|a|lower[a*k+j]*learned[i*k+a]).sum::<f64>())/lower[j*k+j];}}
 if learned.iter().any(|v|!v.is_finite()){return Ok(json!({"actualFitOnlyDirectedCausalProjectionAcquired":false,"actualSourceConditionalSystemNotNumericallyDistinct":true}));}
 let norm=learned.iter().map(|v|v*v).sum::<f64>().sqrt();let gain=(1.15*(k as f64).sqrt()/norm.max(1e-10)).min(1.0);let first=v*d;
 // Combine the observed conditional direction with intact source lexical
 // identity and preserve numerical headroom for actual later learning.
 for(i,&ri)in coordinates.iter().enumerate(){for(j,&cj)in coordinates.iter().enumerate(){let index=first+ri*d+cj;weights[index]=weights[index]*0.55+(learned[i*k+j]*gain*0.45)as f32;}}
 Ok(json!({"actualFitOnlyDirectedCausalProjectionAcquired":true,"actualObservedCausalTransitionCount":transitions,"actualLanguageNormalizedCausalTransitionMass":weighted_transitions,"actualDistinctObservedPredecessorPieces":used,"actualSelectedOriginalCoordinateOrdinalCount":k,"actualDirectedRecurrentCoefficientsInitialized":k*k,"actualRegularizedConditionalMomentRidge":ridge,"actualNumericalOperatorGain":gain,"actualSourceCausalInitializationWork":effort(k),"actualExternalModelUsed":false,"actualIndependentEvaluationConsulted":false,"generalLanguageCompetencyEstablished":false}))
}
/// Exact source byte-piece context, rather than lexical text perturbation or
/// model-generated phrases, seeds tied token meaning and original role heads.
/// The empirical unigram bias is normalized in the exact dense/factored
/// output architecture. Source-conditioned numeric residual learning starts
/// from this useful source evidence instead of an unrelated random baseline.
pub(super) fn initialize(cfg:&Config,pieces:&[Vec<u8>],merges:&[(usize,usize)],labels:&[String],rows:&[Example],weights:&mut[f32],source_digest:&str,balance_languages:bool,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Value>{
 let v=pieces.len();let d=cfg.width;if weights.len()!=cfg.parameters(v)?{return Err("E_INTEGRITY: native source semantic initialization parameter extent".into());}
 let max=rows.iter().map(|r|r.text.len().max(r.prefix.len())).max().unwrap_or(0);let encoder_reserve=indexed_tokenizer::Encoder::estimate(merges.len(),max);let inventory=(v as u64).saturating_mul(24).saturating_add(labels.len()as u64*32);let source_rows=rows.iter().map(|r|r.size()as u64).fold(0u64,u64::saturating_add);let resident=(weights.len()as u64).saturating_mul(4).saturating_add(inventory).saturating_add(encoder_reserve).saturating_add(source_rows.saturating_mul(4));if resident>memory{return Err(format!("E_RESOURCE: native source semantic initialization requires {resident} resident bytes"));}
 let indexed=encoder_reserve<=memory/8;let enc=indexed_tokenizer::Encoder::new(merges,max,indexed);let mut counts=vec![0u64;v];let mut weighted_counts=vec![0f64;v];let mut token_contexts=vec![0u64;v];let mut role_counts=vec![0f64;labels.len()];let mut total=0u64;let mut weighted_total=0f64;let mut original_context_steps=0u64;let mut original_role_steps=0u64;let before=*work;
 let mut language_counts=BTreeMap::<String,u64>::new();if balance_languages{for row in rows{cancelled(c)?;take_work(work,enc.work_extent(row.text.len()))?;let n=enc.encode(&row.text).len()as u64+u64::from(row.original_terminal_target());let count=language_counts.entry(row.language.clone()).or_default();*count=count.checked_add(n).ok_or("E_RESOURCE: native original language source extent")?;}}
 let average=language_counts.values().map(|n|*n as f64).sum::<f64>()/language_counts.len().max(1)as f64;let language_weights=language_counts.iter().map(|(language,n)|(language.clone(),average/(*n).max(1)as f64)).collect::<BTreeMap<_,_>>();
 for row in rows{cancelled(c)?;let language_weight=language_weights.get(&row.language).copied().unwrap_or(1.);let feature_weight=language_weight as f32;take_work(work,enc.work_extent(row.prefix.len()).saturating_add(enc.work_extent(row.text.len())))?;let prefix=enc.encode(&row.prefix);let target=enc.encode(&row.text);let prefix_count=prefix.len();let ids=std::iter::once(BOS).chain(prefix).chain(target).chain(row.target_end()).collect::<Vec<_>>();take_work(work,(ids.len()as u64).saturating_mul(64))?;let mut offset=0usize;let mut role_at=0usize;
  for (i,&id) in ids.iter().enumerate(){if id>=v{return Err("E_INTEGRITY: original native source piece outside initialized vocabulary".into());}if i<=prefix_count{continue;}counts[id]=counts[id].saturating_add(1);weighted_counts[id]+=language_weight;total=total.saturating_add(1);weighted_total+=language_weight;let emb=&mut weights[id*d..(id+1)*d];
   // A signed common feature coordinate depends on the actually observed
   // context, not on this token's ID. Different words in equivalent learned
   // original syntactic/semantic contexts receive aligned initial vectors.
   for distance in 1..=4usize{if let Some(j)=i.checked_sub(distance){feature(emb,mix((ids[j]as u64)^((distance as u64)<<40)^0x4c454654),feature_weight/distance as f32);original_context_steps+=1;}if let Some(&next)=ids.get(i+distance){feature(emb,mix((next as u64)^((distance as u64)<<40)^0x52494748),feature_weight/distance as f32);original_context_steps+=1;}}
   if i>0&&i+1<ids.len(){feature(emb,mix((ids[i-1]as u64).rotate_left(17)^(ids[i+1]as u64)^0x434f4e54),0.5*feature_weight);}
   if !row.language.is_empty(){feature(emb,text_id(&row.language)^0x4c414e47,0.12*feature_weight);}token_contexts[id]=token_contexts[id].saturating_add(1);
   if i>prefix_count&&id!=EOS{let start=offset;offset=offset.checked_add(pieces[id].len()).ok_or("E_RESOURCE: original source semantic byte alignment")?;while role_at<row.structural_roles.len()&&row.structural_roles[role_at].byte_end<=start{role_at+=1;}if let Some(role)=row.structural_roles.get(role_at).filter(|r|r.byte_start<=start&&offset<=r.byte_end){feature(emb,text_id(&role.role)^0x524f4c45,1.15*feature_weight);original_role_steps+=1;if offset==role.byte_end{if let Ok(j)=labels.binary_search(&role.role){role_counts[j]+=language_weight;}}}}
  }if offset!=row.text.len(){return Err("E_INTEGRITY: original source semantic initialization byte coverage".into());}
 }
 if total==0{return Err("E_INPUT: original source semantic initialization observed no targets".into());}take_work(work,(v as u64).saturating_mul(d as u64).saturating_mul(4).saturating_add(cfg.depth as u64*d as u64*16))?;
 for id in 0..v{let row=&mut weights[id*d..(id+1)*d];normalize(row,if token_contexts[id]>0{1.}else{0.6});}
 // Preserve a direct numeric path from the learned common representation
 // through the recurrent stack at initialization. Recurrent coefficients
 // remain trainable, and gated variants retain a bounded convex memory.
 let layers=v*d;let stride=cfg.layer_coefficients();for l in 0..cfg.depth{cancelled(c)?;let start=layers+l*stride;for w in &mut weights[start..start+2*d*d]{*w*=0.25;}for i in 0..d{weights[start+i*d+i]+=0.85;weights[start+d*d+i*d+i]+=0.5;if cfg.gated_memory{let gate=start+2*d*d+d+2*d+i;weights[gate]=0.5;}}weights[start+2*d*d..start+2*d*d+d].fill(0.);}
 let causal_projection=original_causal_projection(cfg,pieces,&enc,rows,weights,&token_contexts,total,&language_weights,resident,memory,work,c)?;
 // Initialize native attention in the same actual source coordinate
 // system, not unrelated random projections. Existing residual and
 // learned recurrent state retain their original numerical semantics.
 let attention_initialized=if cfg.attention_heads>0{
  let offset=layers+cfg.depth*stride;let square=d.checked_mul(d).ok_or("E_RESOURCE: attention initialization extent")?;let attention_work=(square as u64).saturating_mul(4);
  if work.saturating_sub(cost(cfg,v,1,true))>=attention_work{
   take_work(work,attention_work)?;for block in 0..4{let start=offset+block*square;for value in &mut weights[start..start+square]{*value*=0.15;}let diagonal=match block{0|1=>1.15,2=>0.75,_=>0.28};for i in 0..d{weights[start+i*d+i]+=diagonal;}}true
  }else{false}
 }else{false};
 let bias=weights.len()-v;for id in 0..v{weights[bias+id]=(weighted_counts[id]+0.5).ln()as f32;}
 if cfg.factored_output{let group_count=factored_output::groups(v);let group_width=factored_output::group_width(v);let role_start=bias-cfg.structural_role_classes*(d+1);let group_bias=role_start-group_count;for g in 0..group_count{let lo=g*group_width;let hi=(lo+group_width).min(v);let mass=weighted_counts[lo..hi].iter().map(|n|*n+0.5).sum::<f64>();weights[group_bias+g]=mass.ln()as f32;for id in lo..hi{weights[bias+id]-=mass.ln()as f32;}}}
 else{let mass=weighted_total+v as f64*0.5;for id in 0..v{weights[bias+id]-=mass.ln()as f32;}}
 if !labels.is_empty(){let start=bias-labels.len()*(d+1);let count=role_counts.iter().sum::<f64>()+labels.len()as f64*0.5;for (i,label)in labels.iter().enumerate(){feature(&mut weights[start+i*d..start+(i+1)*d],text_id(label)^0x524f4c45,0.9);normalize(&mut weights[start+i*d..start+(i+1)*d],1.);weights[start+labels.len()*d+i]=((role_counts[i]+0.5)/count).ln()as f32;}}
 let frequency_digest={use sha2::{Digest,Sha256};let mut h=Sha256::new();for count in counts{h.update(count.to_le_bytes());}format!("{:x}",h.finalize())};
 Ok(json!({"schema":"asterion.control.native-original-semantic-initialization/1","actualInitialFitSourceDigest":source_digest,"actualOriginalFitRows":rows.len(),"actualObservedFitTargets":total,"actualOriginalNonterminalStorageCutRows":rows.iter().filter(|r|!r.original_terminal_target()).count(),"actualOriginalLanguageEncodedTargetCounts":language_counts,"actualLanguageBalancedSourcePrior":balance_languages,"actualLanguageNormalizedTargetMass":weighted_total,"actualContextOnlyPrefixesExcludedFromSourceEmbeddingCounts":true,"actualOriginalNeighborContextFeatures":original_context_steps,"actualOriginalStructuralRoleFeatureObservations":original_role_steps,"actualSourceTokenFrequencyInventorySha256":frequency_digest,"actualOriginalSourceEmbeddingRowsInitialized":token_contexts.iter().filter(|v|**v>0).count(),"actualEmpiricalDenseOrFactoredLogitPriorInitialized":true,"actualSharedSourceRoleContextCoordinatesInitialized":true,"actualNativeRecurrentContextPreservationInitialized":true,"actualOriginalDirectedCausalProjection":causal_projection,"actualSourceCoordinateAttentionInitialized":attention_initialized,"actualInitializationWorkUsed":before.saturating_sub(*work),"externalModelUsed":false,"independentEvaluationSourceConsulted":false,"generalLanguageCompetencyEstablished":false}))
}
