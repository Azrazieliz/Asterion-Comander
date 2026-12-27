//! Generic exact max-sum variable elimination over finite hypothesis domains.
//! The elimination order is derived from the actual factor graph. No domain
//! vocabulary, fixed graph size or beam truncation is required. Memory reports
//! are physical admission estimates; impossible combinations remain impossible.
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::{collections::BTreeSet,sync::atomic::{AtomicBool,Ordering}};

// A durable checkpoint crosses Android's JSONObject writer, which
// normalizes 1.0 into 1. Encode source-derived finite f64 bits rather than
// relying on a host numeric spelling. Null alone denotes impossibility.
mod finite_or_impossible{
 use serde::{Deserialize,Deserializer,Serialize,Serializer};
 fn bits(v:f64)->String{format!("{:016x}",v.to_bits())}
 fn finite<E:serde::de::Error>(text:&str)->Result<f64,E>{
  if text.len()!=16{return Err(E::custom("invalid exact factor float extent"));}
  let raw=u64::from_str_radix(text,16).map_err(|_|E::custom("invalid exact factor float bits"))?;
  let value=f64::from_bits(raw);if !value.is_finite(){return Err(E::custom("nonfinite exact factor float"));}Ok(value)
 }
 pub fn serialize<S:Serializer>(values:&[f64],serializer:S)->Result<S::Ok,S::Error>{
  values.iter().map(|&v|if v==f64::NEG_INFINITY{None}else{Some(bits(v))}).collect::<Vec<_>>().serialize(serializer)
 }
 pub fn deserialize<'de,D:Deserializer<'de>>(deserializer:D)->Result<Vec<f64>,D::Error>{
  Vec::<Option<String>>::deserialize(deserializer)?.into_iter().map(|v|match v{Some(s)=>finite::<D::Error>(&s),None=>Ok(f64::NEG_INFINITY)}).collect()
 }
 pub mod optional{
  use super::*;
  pub fn serialize<S:Serializer>(value:&Option<f64>,serializer:S)->Result<S::Ok,S::Error>{value.map(bits).serialize(serializer)}
  pub fn deserialize<'de,D:Deserializer<'de>>(deserializer:D)->Result<Option<f64>,D::Error>{Option::<String>::deserialize(deserializer)?.map(|s|finite::<D::Error>(&s)).transpose()}
 }
}
#[derive(Serialize,Deserialize)]
pub struct Factor{pub variables:Vec<usize>,#[serde(with="finite_or_impossible")]pub log_scores:Vec<f64>}
#[derive(Serialize,Deserialize)]
struct Decision{variable:usize,context:Vec<usize>,argmax:Vec<usize>}
#[derive(Serialize,Deserialize)]
struct PendingFactor{variable:usize,context:Vec<usize>,rows:usize,row:usize,value:usize,#[serde(with="finite_or_impossible::optional")]best:Option<f64>,best_value:usize,#[serde(with="finite_or_impossible")]scores:Vec<f64>,argmax:Vec<usize>}
#[derive(Serialize,Deserialize)]
struct FactorCursor{schema:String,input_digest:String,domains:Vec<usize>,factors:Vec<Factor>,decisions:Vec<Decision>,remaining:BTreeSet<usize>,order:Vec<usize>,largest:usize,attempts:u64,pending:Option<PendingFactor>}
const CURSOR_SCHEMA:&str="asterion.control.exact-factor-cursor/2";
pub struct Maximum{pub assignment:Vec<usize>,pub log_score:f64,pub elimination_order:Vec<usize>,pub largest_factor_entries:usize}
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
fn validate_factors(domains:&[usize],factors:&[Factor])->Result<(),String>{
 if domains.is_empty()||domains.iter().any(|&k|k==0){return Err("E_TYPE: finite nonempty hypothesis domains".into());}
 for f in factors{
  if f.variables.iter().any(|&v|v>=domains.len())||f.variables.windows(2).any(|p|p[0]>=p[1])||
   f.log_scores.len()!=extent(domains,&f.variables)?||f.log_scores.iter().any(|v|v.is_nan()||*v==f64::INFINITY){
   return Err("E_TYPE: exact sorted factor scope and finite-or-impossible score extent".into());
  }
 }Ok(())
}
pub fn maximize(domains:&[usize],mut factors:Vec<Factor>,memory:u64,c:&AtomicBool)->Result<Option<Maximum>,String>{
 cancelled(c)?;
 validate_factors(domains,&factors)?;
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
fn read_factors(q:&Value)->Result<(Vec<usize>,Vec<Factor>),String>{
 let domains:Vec<usize>=serde_json::from_value(q["domainCardinalities"].clone()).map_err(|_|"E_TYPE: exact discrete hypothesis domains")?;
 let rows=q["factors"].as_array().ok_or("E_TYPE: discrete hypothesis factors")?;
 let mut factors=vec![];
 for row in rows{
  let vars:Vec<usize>=serde_json::from_value(row["variables"].clone()).map_err(|_|"E_TYPE: factor variables")?;
  let scores=row["logScores"].as_array().ok_or("E_TYPE: factor score array")?.iter().map(|v|if v.is_null(){Ok(f64::NEG_INFINITY)}else{v.as_f64().filter(|v|v.is_finite()).ok_or("E_TYPE: finite factor score or null impossibility")}).collect::<Result<Vec<_>,_>>()?;
  factors.push(Factor{variables:vars,log_scores:scores});
 }
 validate_factors(&domains,&factors)?;Ok((domains,factors))
}
fn seal_cursor(s:&FactorCursor)->Result<Value,String>{
 let state=super::engineering::encode(s)?;Ok(json!({"state":state,"digest":super::engineering::digest("control.exact-factor.cursor",&state)?}))
}
fn suspended(s:&FactorCursor,blocker:Value)->Result<Value,String>{Ok(json!({"schema":"asterion.control.exact-discrete-factor-maximum/1","state":"suspended","complete":false,"objectiveComplete":false,"checkpoint":seal_cursor(s)?,"progress":{"eliminatedVariables":s.order.len(),"totalVariables":s.domains.len(),"candidateValuesTested":s.attempts,"pendingContextRow":s.pending.as_ref().map(|p|p.row)},"blocker":blocker,"lifetimeAllowance":null,"externalEffectsAuthorized":false}))}
fn validate_cursor(s:&FactorCursor)->Result<(),String>{
 validate_factors(&s.domains,&s.factors)?;
 let all=(0..s.domains.len()).collect::<BTreeSet<_>>();
 let done=s.order.iter().copied().collect::<BTreeSet<_>>();
 if s.schema!=CURSOR_SCHEMA||done.len()!=s.order.len()||!done.is_disjoint(&s.remaining)||s.remaining.union(&done).copied().collect::<BTreeSet<_>>()!=all||s.decisions.len()!=s.order.len()||
  s.factors.iter().any(|f|f.variables.iter().any(|v|!s.remaining.contains(v))){return Err("E_REVISION: exact factor continuation scope".into());}
 for (i,d) in s.decisions.iter().enumerate(){
  if d.variable!=s.order[i]||d.context.iter().any(|&x|x>=s.domains.len()||s.order[..=i].contains(&x))||d.context.windows(2).any(|p|p[0]>=p[1])||
   d.argmax.len()!=extent(&s.domains,&d.context)?||d.argmax.iter().any(|&x|x>=s.domains[d.variable]){return Err("E_REVISION: exact factor backpointer".into());}
 }
 if let Some(p)=&s.pending{
  let expected=union_of(&s.factors,p.variable).into_iter().filter(|&v|v!=p.variable).collect::<Vec<_>>();
  if !s.remaining.contains(&p.variable)||p.context!=expected||p.rows!=extent(&s.domains,&p.context)?||p.row>=p.rows||p.value>=s.domains[p.variable]||
   p.scores.len()!=p.row||p.argmax.len()!=p.row||p.argmax.iter().any(|&x|x>=s.domains[p.variable])||p.best_value>=s.domains[p.variable]||
   p.best.is_some_and(|x|!x.is_finite())||p.scores.iter().any(|v|v.is_nan()||*v==f64::INFINITY)||(p.value==0&&p.best.is_some()){
   return Err("E_REVISION: exact pending factor context".into());}
 }
 Ok(())
}
pub fn execute(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 let input_need=super::engineering::resident_bytes(&q["factors"])?.saturating_mul(2).saturating_add(super::engineering::resident_bytes(&q["domainCardinalities"])?).saturating_add(super::engineering::resident_bytes(&q["checkpoint"])?.saturating_mul(2)).saturating_add(1<<20);
 if input_need>memory{
  let result=json!({"state":"suspended","objectiveComplete":false,"blocker":{"kind":"memory","minimumMemoryBytes":input_need}});
  return Ok(if let Some(cp)=q.get("checkpoint"){let mut r=result;r["checkpoint"]=cp.clone();r}else{result});
 }
 let pin=super::engineering::digest("control.exact-factor.original-input",&json!({"domains":q["domainCardinalities"],"factors":q["factors"]}))?;
 let mut s=if let Some(cp)=q.get("checkpoint"){
  if cp["digest"]!=super::engineering::digest("control.exact-factor.cursor",&cp["state"])?{return Err("E_INTEGRITY: exact factor cursor digest".into());}
  let s:FactorCursor=serde_json::from_value(cp["state"].clone()).map_err(|e|e.to_string())?;
  if s.input_digest!=pin{return Err("E_REVISION: original factor input changed".into());}
  validate_cursor(&s)?;s
 }else{
  let (domains,factors)=read_factors(q)?;let remaining=(0..domains.len()).collect();let largest=factors.iter().map(|f|f.log_scores.len()).max().unwrap_or(1);
  FactorCursor{schema:CURSOR_SCHEMA.into(),input_digest:pin,domains,factors,decisions:vec![],remaining,order:vec![],largest,attempts:0,pending:None}
 };
 let reserve=input_need.saturating_add((s.domains.len()as u64).saturating_mul(128));
 let budget=q["grant"]["steps"].as_u64().unwrap_or(4096);
 let mut used=0;let mut assignment=vec![0usize;s.domains.len()];
 loop{
  if c.load(Ordering::Acquire){return suspended(&s,json!({"kind":"cancelled"}));}
  if s.remaining.is_empty(){
   let mut total=0.;for f in &s.factors{if !f.variables.is_empty()||f.log_scores.len()!=1{return Err("E_INVARIANT: incomplete factor elimination".into());}let score=f.log_scores[0];if score==f64::NEG_INFINITY{return Ok(json!({"schema":"asterion.control.exact-discrete-factor-maximum/1","state":"inconsistent","complete":true,"objectiveComplete":true,"globalMaximumEstablishedForSuppliedFactors":false,"noFeasibleAssignmentEstablished":true,"candidateValuesTested":s.attempts,"worldTruthEstablished":false,"externalEffectsAuthorized":false}));}total+=score;if !total.is_finite(){return Err("E_NUMERIC: exact factor total overflow".into());}}
   for d in s.decisions.iter().rev(){let i=index(&s.domains,&d.context,&assignment);assignment[d.variable]=d.argmax[i];}
   return Ok(json!({"schema":"asterion.control.exact-discrete-factor-maximum/1","state":"maximum","complete":true,"objectiveComplete":true,"assignment":assignment,"logScore":total,"eliminationOrder":s.order,"largestFactorEntries":s.largest,"candidateValuesTested":s.attempts,"globalMaximumEstablishedForSuppliedFactors":true,"worldTruthEstablished":false,"externalEffectsAuthorized":false}));
  }
  if used>=budget{return suspended(&s,json!({"kind":"work","candidateValuesThisGrant":used}));}
  if s.pending.is_none(){
   let mut best=None;
   for &v in &s.remaining{let context=union_of(&s.factors,v).into_iter().filter(|&x|x!=v).collect::<Vec<_>>();if let Ok(rows)=extent(&s.domains,&context){let key=(rows,v);if best.as_ref().is_none_or(|(old,_)|key<*old){best=Some((key,context));}}}
   let Some(((rows,v),context))=best else{return Err("E_RESOURCE: every remaining exact factor order exceeds address extent".into());};
   s.largest=s.largest.max(rows);s.pending=Some(PendingFactor{variable:v,context,rows,row:0,value:0,best:None,best_value:0,scores:vec![],argmax:vec![]});
  }
  let pending=s.pending.as_ref().unwrap();
  let needed=reserve.saturating_add(bytes(&s.factors,&s.decisions)).saturating_add((pending.rows as u64).saturating_mul(16)).saturating_add((pending.context.len()as u64).saturating_mul(32)).saturating_add(256);
  if needed>memory{return suspended(&s,json!({"kind":"memory","minimumMemoryBytes":needed}));}
  let p=s.pending.as_mut().unwrap();
  p.scores.try_reserve_exact(p.rows-p.scores.len()).map_err(|_|"E_RESOURCE: exact pending score allocation")?;
  p.argmax.try_reserve_exact(p.rows-p.argmax.len()).map_err(|_|"E_RESOURCE: exact pending decision allocation")?;
  decode(&s.domains,&p.context,p.row,&mut assignment);assignment[p.variable]=p.value;
  let mut total=0.;for f in s.factors.iter().filter(|f|f.variables.binary_search(&p.variable).is_ok()){
   let score=f.log_scores[index(&s.domains,&f.variables,&assignment)];if score==f64::NEG_INFINITY{total=f64::NEG_INFINITY;break;}total+=score;if !total.is_finite(){return Err("E_NUMERIC: exact pending factor score sum overflow".into());}
  }
  if total.is_finite()&&p.best.is_none_or(|best|total>best){p.best=Some(total);p.best_value=p.value;}
  p.value+=1;s.attempts=s.attempts.checked_add(1).ok_or("E_RESOURCE: exact factor progress counter")?;used+=1;
  if p.value==s.domains[p.variable]{
   p.scores.push(p.best.unwrap_or(f64::NEG_INFINITY));p.argmax.push(p.best_value);p.row+=1;p.value=0;p.best=None;p.best_value=0;
   if p.row==p.rows{
    let p=s.pending.take().unwrap();s.factors.retain(|f|f.variables.binary_search(&p.variable).is_err());
    s.factors.push(Factor{variables:p.context.clone(),log_scores:p.scores});
    s.decisions.push(Decision{variable:p.variable,context:p.context,argmax:p.argmax});s.remaining.remove(&p.variable);s.order.push(p.variable);
   }
  }
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn exact_factor_slices_resume_mid_context_with_hard_impossibilities(){
  let c=AtomicBool::new(false);
  let mut q=json!({"domainCardinalities":[2,3],"factors":[{"variables":[0],"logScores":[0,1]},{"variables":[0,1],"logScores":[1,null,3,2,4,0]}],"grant":{"steps":1,"memoryBytes":64<<20}});
  let mut slices=0;let result=loop{let r=execute(&q,&c).unwrap();if r["state"]!="suspended"{break r;}slices+=1;q["checkpoint"]=r["checkpoint"].clone();};
  assert!(slices>3);assert_eq!(result["assignment"],json!([1,1]));assert_eq!(result["logScore"],5.0);assert_eq!(result["worldTruthEstablished"],false);
  let q=json!({"domainCardinalities":[2,3],"factors":[{"variables":[0],"logScores":[0,1]},{"variables":[0,1],"logScores":[1,null,3,2,4,0]}],"grant":{"steps":1,"memoryBytes":64<<20}});
  let mut resumed=q.clone();let first=execute(&q,&c).unwrap();
  // Current Android JSON transports never preserve integral float spelling.
  // The exact score fields are now bit strings, so reserialization cannot
  // turn a native 1.0 into 1 and invalidate the sealed cursor.
  assert_eq!(first["checkpoint"]["state"]["pending"]["best"],"3ff0000000000000");
  assert_eq!(first["checkpoint"]["state"]["factors"][1]["log_scores"][1],Value::Null);
  resumed["checkpoint"]=serde_json::from_str(&first["checkpoint"].to_string()).unwrap();
  assert_eq!(execute(&resumed,&c).unwrap()["state"],"suspended");
 }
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
  assert_eq!(execute(&q,&c).unwrap()["blocker"]["kind"],"memory");
 }
}

/// Estimate the same min-cardinality exact elimination order using only
/// domain and scope geometry. This lets a source observer decide which
/// optional measured relation factors fit a physical work/memory grant
/// before allocating any induced table or abandoning the entire scene.
/// It is not a score, probability, or proof of a winning assignment.
pub(super) fn admission_extent(domains:&[usize],scopes:&[Vec<usize>])->Option<(u64,u64)>{
 if domains.is_empty()||domains.iter().any(|d|*d==0)||scopes.iter().any(|s|s.iter().any(|i|*i>=domains.len())||s.windows(2).any(|p|p[0]>=p[1])){return None;}
 let mut pending=scopes.to_vec();let mut remaining=(0..domains.len()).collect::<BTreeSet<_>>();let mut retained_decisions=0u64;let mut operations=0u64;let mut peak=0u64;
 let base=(domains.len()as u64).checked_mul(128)?.checked_add(1<<20)?;
 while !remaining.is_empty(){
  let mut best:Option<(usize,usize,Vec<usize>)>=None;
  for &v in &remaining{let context=pending.iter().filter(|s|s.binary_search(&v).is_ok()).flat_map(|s|s.iter().copied()).filter(|x|*x!=v).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();let Ok(rows)=extent(domains,&context)else{continue;};if best.as_ref().is_none_or(|b|(rows,v)<(b.0,b.1)){best=Some((rows,v,context));}}
  let (rows,v,context)=best?;let factors=pending.iter().try_fold(0u64,|sum,s|sum.checked_add((extent(domains,s).ok()?as u64).checked_mul(8)?.checked_add((s.len()as u64).checked_mul(8)?+128)?))?;
  let related=pending.iter().filter(|s|s.binary_search(&v).is_ok()).count().max(1)as u64;
  let needed=base.checked_add(factors)?.checked_add(retained_decisions)?.checked_add((rows as u64).checked_mul(16)?)?.checked_add((context.len()as u64).checked_mul(32)?)?.checked_add(256)?;
  peak=peak.max(needed);operations=operations.checked_add((rows as u64).checked_mul(domains[v]as u64)?.checked_mul(related)?)?;
  retained_decisions=retained_decisions.checked_add((rows as u64).checked_mul(8)?.checked_add((context.len()as u64).checked_mul(8)?+128)?)?;
  pending.retain(|s|s.binary_search(&v).is_err());pending.push(context);remaining.remove(&v);
 }
 Some((peak,operations))
}
