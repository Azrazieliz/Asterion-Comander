//! Generic exact max-sum variable elimination over finite hypothesis domains.
//! The elimination order is derived from the actual factor graph. No domain
//! vocabulary, fixed graph size or beam truncation is required. Memory reports
//! are physical admission estimates; impossible combinations remain impossible.
use serde_json::{json,Value};
use std::{collections::BTreeSet,sync::atomic::{AtomicBool,Ordering}};

pub(super) struct Factor{pub variables:Vec<usize>,pub log_scores:Vec<f64>}
struct Decision{variable:usize,context:Vec<usize>,argmax:Vec<usize>}
pub(super) struct Maximum{pub assignment:Vec<usize>,pub log_score:f64,pub elimination_order:Vec<usize>,pub largest_factor_entries:usize}
fn cancelled(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: exact discrete hypothesis inference".into())}else{Ok(())}}
fn extent(domains:&[usize],vars:&[usize])->Result<usize,String>{
 vars.iter().try_fold(1usize,|n,&v|n.checked_mul(domains[v]).ok_or("E_RESOURCE: exact factor table address extent".into()))
}
fn bytes(factors:&[Factor],decisions:&[Decision])->u64{
 let f=factors.iter().map(|x|(x.log_scores.capacity()as u64).saturating_mul(8).saturating_add((x.variables.capacity()as u64).saturating_mul(8)).saturating_add(128)).fold(0u64,u64::saturating_add);
 let d=decisions.iter().map(|x|(x.argmax.capacity()as u64).saturating_mul(8).saturating_add((x.context.capacity()as u64).saturating_mul(8)).saturating_add(128)).fold(0u64,u64::saturating_add);
 f.saturating_add(d)
}
fn index(domains:&[usize],vars:&[usize],assignment:&[usize])->usize{vars.iter().fold(0,|i,&v|i*domains[v]+assignment[v])}
fn decode(domains:&[usize],vars:&[usize],mut i:usize,assignment:&mut[usize]){
 for &v in vars.iter().rev(){assignment[v]=i%domains[v];i/=domains[v];}
}
fn union_of(factors:&[Factor],v:usize)->Vec<usize>{
 factors.iter().filter(|f|f.variables.binary_search(&v).is_ok()).flat_map(|f|f.variables.iter().copied()).collect::<BTreeSet<_>>().into_iter().collect()
}
pub(super) fn maximize(domains:&[usize],mut factors:Vec<Factor>,memory:u64,c:&AtomicBool)->Result<Option<Maximum>,String>{
 cancelled(c)?;
 if domains.is_empty()||domains.iter().any(|&k|k==0){return Err("E_TYPE: finite nonempty hypothesis domains".into());}
 for f in &factors{
  if f.variables.iter().any(|&v|v>=domains.len())||f.variables.windows(2).any(|p|p[0]>=p[1])||
   f.log_scores.len()!=extent(domains,&f.variables)?||f.log_scores.iter().any(|v|v.is_nan()||*v==f64::INFINITY){
   return Err("E_TYPE: exact sorted factor scope and finite-or-impossible score extent".into());
  }
 }
 let reserve=(domains.len()as u64).saturating_mul(128).saturating_add(1<<20);
 let initial=reserve.saturating_add(bytes(&factors,&[]));
 if initial>memory{return Err(format!("E_RESOURCE: exact factor inference requires at least {initial} bytes"));}
 let mut remaining=(0..domains.len()).collect::<BTreeSet<_>>();let mut decisions=vec![];let mut order=vec![];let mut work=vec![0usize;domains.len()];
 let mut largest=factors.iter().map(|f|f.log_scores.len()).max().unwrap_or(1);
 while !remaining.is_empty(){
  cancelled(c)?;
  // Dynamic cardinality/min-fill proxy. If one candidate's induced extent
  // would overflow, consider other exact orders before refusing admission.
  let mut best=None;
  for &v in &remaining{
   let union=union_of(&factors,v);let context=union.into_iter().filter(|&x|x!=v).collect::<Vec<_>>();
   if let Ok(n)=extent(domains,&context){
    let key=(n,v);
    if best.as_ref().is_none_or(|(old,_)|key<*old){best=Some((key,context));}
   }
  }
  let Some(((rows,v),context))=best else{return Err("E_RESOURCE: every remaining exact factor order exceeds address extent".into());};
  largest=largest.max(rows);remaining.remove(&v);order.push(v);
  let required=reserve.saturating_add(bytes(&factors,&decisions)).saturating_add((rows as u64).saturating_mul(16)).saturating_add((context.len()as u64).saturating_mul(32)).saturating_add(256);
  if required>memory{return Err(format!("E_RESOURCE: exact factor inference requires at least {required} bytes for induced factor of {rows} entries"));}
  let mut related=vec![];let mut other=vec![];
  for f in factors.into_iter(){if f.variables.binary_search(&v).is_ok(){related.push(f);}else{other.push(f);}}
  let mut scores=Vec::new();let mut argmax=Vec::new();
  scores.try_reserve_exact(rows).map_err(|_|"E_RESOURCE: exact factor score allocation")?;
  argmax.try_reserve_exact(rows).map_err(|_|"E_RESOURCE: exact factor decision allocation")?;
  for row in 0..rows{
   if row%64==0{cancelled(c)?;}
   decode(domains,&context,row,&mut work);
   let mut best_score=f64::NEG_INFINITY;let mut best_value=0;
   for value in 0..domains[v]{
    if value%256==0{cancelled(c)?;}
    work[v]=value;let mut sum=0.;
    for f in &related{let s=f.log_scores[index(domains,&f.variables,&work)];if s==f64::NEG_INFINITY{sum=f64::NEG_INFINITY;break;}sum+=s;if !sum.is_finite(){return Err("E_NUMERIC: exact factor score sum overflow".into());}}
    if sum>best_score{best_score=sum;best_value=value;}
   }
   scores.push(best_score);argmax.push(best_value);
  }
  decisions.push(Decision{variable:v,context:context.clone(),argmax});
  other.push(Factor{variables:context,log_scores:scores});
  factors=other;
 }
 let mut total=0.;for f in &factors{if !f.variables.is_empty()||f.log_scores.len()!=1{return Err("E_INVARIANT: incomplete factor elimination".into());}let score=f.log_scores[0];if score==f64::NEG_INFINITY{return Ok(None);}total+=score;if !total.is_finite(){return Err("E_NUMERIC: exact factor total overflow".into());}}
 let mut assignment=vec![0usize;domains.len()];
 for d in decisions.iter().rev(){let i=index(domains,&d.context,&assignment);assignment[d.variable]=d.argmax[i];}
 Ok(Some(Maximum{assignment,log_score:total,elimination_order:order,largest_factor_entries:largest}))
}
pub(super) fn execute(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 let input_need=super::engineering::resident_bytes(&q["factors"])?.saturating_mul(2).saturating_add(super::engineering::resident_bytes(&q["domainCardinalities"])?).saturating_add(1<<20);
 if input_need>memory{return Err(format!("E_RESOURCE: original finite factor input requires {input_need} bytes"));}
 let domains:Vec<usize>=serde_json::from_value(q["domainCardinalities"].clone()).map_err(|_|"E_TYPE: exact discrete hypothesis domains")?;
 let rows=q["factors"].as_array().ok_or("E_TYPE: discrete hypothesis factors")?;
 let mut factors=vec![];
 for row in rows{
  let vars:Vec<usize>=serde_json::from_value(row["variables"].clone()).map_err(|_|"E_TYPE: factor variables")?;
  let scores=row["logScores"].as_array().ok_or("E_TYPE: factor score array")?.iter().map(|v|if v.is_null(){Ok(f64::NEG_INFINITY)}else{v.as_f64().filter(|v|v.is_finite()).ok_or("E_TYPE: finite factor score or null impossibility")}).collect::<Result<Vec<_>,_>>()?;
  factors.push(Factor{variables:vars,log_scores:scores});
 }
 Ok(match maximize(&domains,factors,memory,c)?{
  Some(m)=>json!({"schema":"asterion.control.exact-discrete-factor-maximum/1","state":"maximum","assignment":m.assignment,"logScore":m.log_score,"eliminationOrder":m.elimination_order,"largestFactorEntries":m.largest_factor_entries,"globalMaximumEstablishedForSuppliedFactors":true,"worldTruthEstablished":false,"externalEffectsAuthorized":false}),
  None=>json!({"schema":"asterion.control.exact-discrete-factor-maximum/1","state":"inconsistent","globalMaximumEstablishedForSuppliedFactors":false,"noFeasibleAssignmentEstablished":true,"worldTruthEstablished":false,"externalEffectsAuthorized":false})
 })
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn exact_factor_order_matches_many_heterogeneous_source_graphs(){
   let c=AtomicBool::new(false);let domains=[2,3,2,2];
   let mut seed=92643u64;
   for _ in 0..24{
    let mut factors=Vec::new();
    for variables in [vec![0,1],vec![1,2],vec![2,3],vec![0,3],vec![0,2,3]]{
     let n=extent(&domains,&variables).unwrap();let mut scores=Vec::new();
     for _ in 0..n{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);scores.push(((seed>>32)%23)as f64/7.0-1.0);}
     factors.push(Factor{variables,log_scores:scores});
    }
    let mut max=f64::NEG_INFINITY;
    for a in 0..2{for b in 0..3{for d in 0..2{for e in 0..2{let x=[a,b,d,e];let score=factors.iter().map(|f|f.log_scores[index(&domains,&f.variables,&x)]).sum::<f64>();max=max.max(score);}}}}
    let actual=maximize(&domains,factors,64<<20,&c).unwrap().unwrap();
    assert!((actual.log_score-max).abs()<1e-10);
   }
 }
 #[test]fn exact_cycle_matches_exhaustive_reference_and_rejects_impossible(){
  let c=AtomicBool::new(false);let domains=[2,3,2];
  let tables=vec![(vec![0],vec![0.4,-0.1]),(vec![0,1],vec![0.0,1.1,-0.7,0.2,0.3,1.7]),(vec![1,2],vec![0.0,0.2,0.4,-0.3,0.6,0.1]),(vec![0,2],vec![0.9,-0.6,0.0,0.8])];
  let mut expected=f64::NEG_INFINITY;let mut assignment=vec![];
  for a in 0..2{for b in 0..3{for d in 0..2{let row=[a,b,d];let s=tables.iter().map(|(v,t)|t[index(&domains,v,&row)]).sum::<f64>();if s>expected{expected=s;assignment=row.to_vec();}}}}
  let factors=tables.into_iter().map(|(variables,log_scores)|Factor{variables,log_scores}).collect();
  let actual=maximize(&domains,factors,64<<20,&c).unwrap().unwrap();
  assert_eq!(actual.assignment,assignment);assert!((actual.log_score-expected).abs()<1e-12);
  let q=json!({"domainCardinalities":[2],"factors":[{"variables":[0],"logScores":[null,null]}]});
  assert_eq!(execute(&q,&c).unwrap()["noFeasibleAssignmentEstablished"],true);
  let q=json!({"domainCardinalities":[2],"factors":[{"variables":[0],"logScores":[0,1]}],"grant":{"memoryBytes":16}});
  assert!(execute(&q,&c).unwrap_err().starts_with("E_RESOURCE"));
 }
}
