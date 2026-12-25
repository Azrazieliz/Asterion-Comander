//! Closed, language-neutral requirements derived from original source.
//! A requirement constrains an observed value, not every other unspecified
//! field. No source interpreter, host API, action or generated oracle here.
use serde_json::Value;
use std::collections::BTreeMap;
fn at<'a>(root:&'a Value,path:&Value)->Option<&'a Value>{
 let pieces=path.as_array()?;if pieces.len()>128{return None;}let mut cur=root;
 for p in pieces{cur=if let Some(key)=p.as_str(){cur.get(key)?}else{cur.get(usize::try_from(p.as_u64()?).ok()?)?};}Some(cur)
}
/// Missing prerequisites or an unobserved field is unknown. A distinct
/// proven contradiction dominates unknowns in a conjunction.
pub fn assess(e:&Value,output:&Value)->Option<bool>{
 if e["schema"]!="asterion.control.source-observation-conjunction/1"{return None;}
 let rows=e["requirements"].as_array()?;if rows.is_empty(){return None;}
 let mut verdict=Some(true);for row in rows{
  let guards=row["requires"].as_array()?;let established=guards.iter().all(|g|g.get("equals").is_some_and(|expected|at(output,&g["path"])==Some(expected)));
  if !established{verdict=None;continue;}
  let Some(actual)=at(output,&row["path"])else{verdict=None;continue};
  if actual!=row.get("equals")?{return Some(false);}
 }verdict
}
/// Only constraints in the same observation context are directly
/// comparable. Incomparable conditional contexts on one value abstain.
pub fn conflicts(a:&Value,b:&Value)->Option<bool>{
 let mut known:BTreeMap<String,Vec<(String,&Value)>>=BTreeMap::new();let mut uncertain=false;
 for e in [a,b]{if e["schema"]!="asterion.control.source-observation-conjunction/1"{return None;}
  for r in e["requirements"].as_array()?{let p=serde_json::to_string(r["path"].as_array()?).ok()?;let guard=serde_json::to_string(r["requires"].as_array()?).ok()?;let v=r.get("equals")?;
   let rows=known.entry(p).or_default();for prior in rows.iter(){if prior.1!=v{if prior.0==guard{return Some(true);}else{uncertain=true;}}}rows.push((guard,v));}
 }if uncertain{None}else{Some(false)}
}
