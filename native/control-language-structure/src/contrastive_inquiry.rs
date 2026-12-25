//! Active clarification over independently evidenced attributes. Learn the
//! question space from the current alternatives rather than a fixed menu of
//! predicates. Exact subset dynamic programming chooses a small adaptive
//! decision tree. An unknown property is possible on BOTH branches;
//! contradictory evidence never becomes a question about that attribute.
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
use serde_json::{json,Value};
#[derive(Clone,Copy,Eq,PartialEq,Ord,PartialOrd)]
struct Cost{residual:usize,depth:usize,total:u64}
#[derive(Clone,Copy)] struct Cell {cost:Cost,choice:Option<usize>}
#[derive(Default)] struct Probe{yes:u16,no:u16,proofs:Vec<Value>,roots:BTreeSet<String>}
fn search(mask:u16,p:&[Probe],memo:&mut BTreeMap<u16,Cell>,cancel:&AtomicBool)->Result<Cell,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: contrastive question planning".into());}
 if let Some(c)=memo.get(&mask){return Ok(*c);}let size=mask.count_ones()as usize;
 let mut best=Cell{cost:Cost{residual:size,depth:0,total:0},choice:None};
 if size>1{for(i,probe)in p.iter().enumerate(){if probe.yes&probe.no&mask!=0{continue;}let a=mask&!probe.no;let b=mask&!probe.yes;
  if a==0||b==0||a==mask||b==mask{continue;}
  let x=search(a,p,memo,cancel)?.cost;let y=search(b,p,memo,cancel)?.cost;
  let c=Cost{residual:x.residual.max(y.residual),depth:1+x.depth.max(y.depth),total:(size as u64).saturating_add(x.total).saturating_add(y.total)};
  if c<best.cost{best=Cell{cost:c,choice:Some(i)};}
 }}
 memo.insert(mask,best);Ok(best)
}
/// Row: {entity, attribute:any structurally typed feature, value:bool,
/// evidence:{id,sources:[...],atom}}. Caller obtains these only from live
/// non-conditional evidence. Unknown is never supplied as a negative row.
pub fn plan(options:&[String],rows:&[Value],cancel:&AtomicBool)->Result<Option<Value>,String>{
 let n=options.len();if !(2..=12).contains(&n)||rows.len()>8192{return Ok(None);}let map=options.iter().enumerate().map(|(i,k)|(k.as_str(),i)).collect::<BTreeMap<_,_>>();if map.len()!=n||map.keys().any(|k|k.is_empty()){return Ok(None);}
 let mut table=BTreeMap::<String,Probe>::new();
 for row in rows{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: contrastive evidence aggregation".into());}
  let(Some(entity),Some(v),Some(shape),Some(roots),Some(_id))=(row["entity"].as_str(),row["value"].as_bool(),row["attribute"].as_object(),row["evidence"]["sources"].as_array(),row["evidence"]["id"].as_str())else{continue;};
  let Some(i)=map.get(entity)else{continue;};if shape.is_empty()||roots.is_empty()||!roots.iter().all(|r|r.as_str().is_some_and(|s|!s.is_empty())){continue;}
  let key=serde_json::to_string(shape).map_err(|e|e.to_string())?;let p=table.entry(key).or_default();
  if v{p.yes|=1u16<<i}else{p.no|=1u16<<i;}p.proofs.push(row.clone());p.roots.extend(roots.iter().filter_map(Value::as_str).map(str::to_owned));
 }
 let valid=table.into_iter().filter(|(_,p)|p.yes!=0&&p.no!=0&&p.yes&p.no==0).collect::<Vec<_>>();
 // A resource bound is an abstention, never a claim of optimal search
 // over a silently truncated property inventory.
 if valid.is_empty()||valid.len()>96{return Ok(None);}
 let(keys,ps):(Vec<_>,Vec<_>)=valid.into_iter().unzip();
 let full=(1u16<<n)-1;let mut memo=BTreeMap::new();let c=search(full,&ps,&mut memo,cancel)?;
 let Some(i)=c.choice else{return Ok(None);};let p=&ps[i];
 let entities=|m:u16|options.iter().enumerate().filter(|(i,_)|(1u16<<i)&m!=0).map(|(_,x)|x).collect::<Vec<_>>();
 let mut proofs=p.proofs.clone();proofs.sort_by_cached_key(|r|r.to_string());proofs.dedup();
 Ok(Some(json!({"schema":"asterion.control.active-contrastive-inquiry/1","attribute":serde_json::from_str::<Value>(&keys[i]).map_err(|e|e.to_string())?,"options":options,"ifYes":entities(full&!p.no),"ifNo":entities(full&!p.yes),"unknownOnBoth":entities(full&!(p.yes|p.no)),"sourceEvidence":proofs,"sourceRoots":p.roots,"admissibleLearnedAttributes":ps.len(),"searchedAlternativeSubsets":memo.len(),"worstResidualAlternatives":c.cost.residual,"worstQuestionDepth":c.cost.depth,"sourceSilenceIsNotNegative":true,"externalEffectsAuthorized":false})))
}
