//! Screen all two-feature combinations before beam expansion. Unlike greedy
//! single-feature admission, this can discover interacting explanations whose
//! individual predictors are weak but jointly explain the original evidence.
//! The fast normalized Gram score only screens; stable QR and source-disjoint
//! predictive validation remain authoritative for final model selection.
use super::*;
pub(super) fn screen(features:&[Feature],columns:&[Vec<f64>],rows:&[Measurement],limit:usize,cancel:&AtomicBool)->Result<Vec<Vec<usize>>,String>{let mut work=u64::MAX;screen_budgeted(features,columns,rows,limit,&mut work,cancel)}
pub(super) fn screen_budgeted(features:&[Feature],columns:&[Vec<f64>],rows:&[Measurement],limit:usize,work:&mut u64,cancel:&AtomicBool)->Result<Vec<Vec<usize>>,String>{
 let y=rows.iter().map(|r|r.value/r.standard_deviation).collect::<Vec<_>>();let y2=dot(&y,&y);
 let mut normalized=vec![];let mut target=vec![];for column in columns{let mut x=column.iter().zip(rows).map(|(x,r)|x/r.standard_deviation).collect::<Vec<_>>();let norm=dot(&x,&x).sqrt();if !finite(norm)||norm<=1e-100{normalized.push(None);target.push(0.);}else{for v in &mut x{*v/=norm;}target.push(dot(&x,&y));normalized.push(Some(x));}}
 let mut ranked=vec![];for i in 0..features.len(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: joint feature hypothesis screening".into());}let Some(a)=normalized[i].as_ref()else{continue;};
  for j in i+1..features.len(){let cost=rows.len()as u64*4;if *work<cost{break;}*work-=cost;let Some(b)=normalized[j].as_ref()else{continue;};let rho=dot(a,b);let denom=1.-rho*rho;if !finite(denom)||denom<=1e-12{continue;}
   let u=target[i];let v=target[j];let x=(u-rho*v)/denom;let y=(v-rho*u)/denom;let residual=(y2-x*u-y*v).max(0.);
   let score=residual/rows.len()as f64+0.35*(feature_cost(&features[i])+feature_cost(&features[j]))as f64/rows.len()as f64;
   if finite(score){ranked.push((score,i,j));if ranked.len()>limit.saturating_mul(2){ranked.sort_by(|a,b|a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));ranked.truncate(limit);}}
  }
 }
 ranked.sort_by(|a,b|a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));ranked.truncate(limit);
 Ok(ranked.into_iter().map(|(_,i,j)|vec![i,j]).collect())
}
