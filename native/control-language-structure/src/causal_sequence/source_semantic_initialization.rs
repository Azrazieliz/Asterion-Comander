//! Initialize the native numerical candidate from the actual original fit
//! corpus's contextual token and structural role statistics. The previous
//! random tied embeddings and uniform logits left a tiny source budget to
//! rediscover even ordinary word frequency and shared role structure. No
//! reserved evaluation text, external model, or synthetic labels are used.
use super::*;
fn mix(mut x:u64)->u64{x=(x^(x>>30)).wrapping_mul(0xbf58476d1ce4e5b9);x=(x^(x>>27)).wrapping_mul(0x94d049bb133111eb);x^(x>>31)}
fn text_id(s:&str)->u64{let mut h=0xcbf29ce484222325;for b in s.bytes(){h=(h^(b as u64)).wrapping_mul(0x100000001b3);}h}
fn feature(row:&mut[f32],key:u64,weight:f32){let p=mix(key);let q=mix(key^0x9e3779b97f4a7c15);let n=row.len();row[(p as usize)%n]+=if p>>63==0{weight}else{-weight};row[(q as usize)%n]+=if q>>63==0{weight*0.70710677}else{-weight*0.70710677};}
fn normalize(row:&mut[f32],target:f32){let norm=row.iter().map(|x|x*x).sum::<f32>().sqrt();if norm>1e-8{let scale=target/norm;for x in row{*x*=scale;}}}
/// Exact source byte-piece context, rather than lexical text perturbation or
/// model-generated phrases, seeds tied token meaning and original role heads.
/// The empirical unigram bias is normalized in the exact dense/factored
/// output architecture. Source-conditioned numeric residual learning starts
/// from this useful source evidence instead of an unrelated random baseline.
pub(super) fn initialize(cfg:&Config,pieces:&[Vec<u8>],merges:&[(usize,usize)],labels:&[String],rows:&[Example],weights:&mut[f32],source_digest:&str,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Value>{
 let v=pieces.len();let d=cfg.width;if weights.len()!=cfg.parameters(v)?{return Err("E_INTEGRITY: native source semantic initialization parameter extent".into());}
 let max=rows.iter().map(|r|r.text.len().max(r.prefix.len())).max().unwrap_or(0);let encoder_reserve=indexed_tokenizer::Encoder::estimate(merges.len(),max);let inventory=(v as u64).saturating_mul(16).saturating_add(labels.len()as u64*24);let source_rows=rows.iter().map(|r|r.size()as u64).fold(0u64,u64::saturating_add);let resident=(weights.len()as u64).saturating_mul(4).saturating_add(inventory).saturating_add(encoder_reserve).saturating_add(source_rows.saturating_mul(4));if resident>memory{return Err(format!("E_RESOURCE: native source semantic initialization requires {resident} resident bytes"));}
 let indexed=encoder_reserve<=memory/8;let enc=indexed_tokenizer::Encoder::new(merges,max,indexed);let mut counts=vec![0u64;v];let mut token_contexts=vec![0u64;v];let mut role_counts=vec![0u64;labels.len()];let mut total=0u64;let mut original_context_steps=0u64;let mut original_role_steps=0u64;let before=*work;
 for row in rows{cancelled(c)?;take_work(work,enc.work_extent(row.prefix.len()).saturating_add(enc.work_extent(row.text.len())))?;let prefix=enc.encode(&row.prefix);let target=enc.encode(&row.text);let prefix_count=prefix.len();let ids=std::iter::once(BOS).chain(prefix).chain(target).chain([EOS]).collect::<Vec<_>>();take_work(work,(ids.len()as u64).saturating_mul(64))?;let mut offset=0usize;let mut role_at=0usize;
  for (i,&id) in ids.iter().enumerate(){if id>=v{return Err("E_INTEGRITY: original native source piece outside initialized vocabulary".into());}if i>prefix_count{counts[id]=counts[id].saturating_add(1);total=total.saturating_add(1);}let emb=&mut weights[id*d..(id+1)*d];
   // A signed common feature coordinate depends on the actually observed
   // context, not on this token's ID. Different words in equivalent learned
   // original syntactic/semantic contexts receive aligned initial vectors.
   for distance in 1..=4usize{if let Some(j)=i.checked_sub(distance){feature(emb,mix((ids[j]as u64)^((distance as u64)<<40)^0x4c454654),1./distance as f32);original_context_steps+=1;}if let Some(&next)=ids.get(i+distance){feature(emb,mix((next as u64)^((distance as u64)<<40)^0x52494748),1./distance as f32);original_context_steps+=1;}}
   if i>0&&i+1<ids.len(){feature(emb,mix((ids[i-1]as u64).rotate_left(17)^(ids[i+1]as u64)^0x434f4e54),0.5);}
   if !row.language.is_empty(){feature(emb,text_id(&row.language)^0x4c414e47,0.12);}token_contexts[id]=token_contexts[id].saturating_add(1);
   if i>prefix_count&&id!=EOS{let start=offset;offset=offset.checked_add(pieces[id].len()).ok_or("E_RESOURCE: original source semantic byte alignment")?;while role_at<row.structural_roles.len()&&row.structural_roles[role_at].byte_end<=start{role_at+=1;}if let Some(role)=row.structural_roles.get(role_at).filter(|r|r.byte_start<=start&&offset<=r.byte_end){feature(emb,text_id(&role.role)^0x524f4c45,1.15);original_role_steps+=1;if offset==role.byte_end{if let Ok(j)=labels.binary_search(&role.role){role_counts[j]=role_counts[j].saturating_add(1);}}}}
  }if offset!=row.text.len(){return Err("E_INTEGRITY: original source semantic initialization byte coverage".into());}
 }
 if total==0{return Err("E_INPUT: original source semantic initialization observed no targets".into());}take_work(work,(v as u64).saturating_mul(d as u64).saturating_mul(4).saturating_add(cfg.depth as u64*d as u64*16))?;
 for id in 0..v{let row=&mut weights[id*d..(id+1)*d];normalize(row,if token_contexts[id]>0{1.}else{0.6});}
 // Preserve a direct numeric path from the learned common representation
 // through the recurrent stack at initialization. Recurrent coefficients
 // remain trainable, and gated variants retain a bounded convex memory.
 let layers=v*d;let stride=cfg.layer_coefficients();for l in 0..cfg.depth{cancelled(c)?;let start=layers+l*stride;for w in &mut weights[start..start+2*d*d]{*w*=0.25;}for i in 0..d{weights[start+i*d+i]+=0.85;weights[start+d*d+i*d+i]+=0.5;if cfg.gated_memory{let gate=start+2*d*d+d+2*d+i;weights[gate]=0.5;}}weights[start+2*d*d..start+2*d*d+d].fill(0.);}
 let bias=weights.len()-v;for id in 0..v{weights[bias+id]=(counts[id]as f64+0.5).ln()as f32;}
 if cfg.factored_output{let group_count=factored_output::groups(v);let group_width=factored_output::group_width(v);let role_start=bias-cfg.structural_role_classes*(d+1);let group_bias=role_start-group_count;for g in 0..group_count{let lo=g*group_width;let hi=(lo+group_width).min(v);let mass=counts[lo..hi].iter().map(|n|*n as f64+0.5).sum::<f64>();weights[group_bias+g]=mass.ln()as f32;for id in lo..hi{weights[bias+id]-=mass.ln()as f32;}}}
 else{let mass=total as f64+v as f64*0.5;for id in 0..v{weights[bias+id]-=mass.ln()as f32;}}
 if !labels.is_empty(){let start=bias-labels.len()*(d+1);let count=role_counts.iter().sum::<u64>()as f64+labels.len()as f64*0.5;for (i,label)in labels.iter().enumerate(){feature(&mut weights[start+i*d..start+(i+1)*d],text_id(label)^0x524f4c45,0.9);normalize(&mut weights[start+i*d..start+(i+1)*d],1.);weights[start+labels.len()*d+i]=((role_counts[i]as f64+0.5)/count).ln()as f32;}}
 let mut pin_bytes=Vec::with_capacity(v*8);for count in counts{pin_bytes.extend(count.to_le_bytes());}
 Ok(json!({"schema":"asterion.control.native-original-semantic-initialization/1","actualInitialFitSourceDigest":source_digest,"actualOriginalFitRows":rows.len(),"actualObservedFitTargets":total,"actualOriginalNeighborContextFeatures":original_context_steps,"actualOriginalStructuralRoleFeatureObservations":original_role_steps,"actualSourceTokenFrequencyInventorySha256":hash(&pin_bytes),"actualOriginalSourceEmbeddingRowsInitialized":token_contexts.iter().filter(|v|**v>0).count(),"actualEmpiricalDenseOrFactoredLogitPriorInitialized":true,"actualSharedSourceRoleContextCoordinatesInitialized":true,"actualNativeRecurrentContextPreservationInitialized":true,"actualInitializationWorkUsed":before.saturating_sub(*work),"externalModelUsed":false,"independentEvaluationSourceConsulted":false,"generalLanguageCompetencyEstablished":false}))
}
