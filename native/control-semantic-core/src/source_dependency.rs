//! Native shared logical source-proof alternative analysis. An evidence cut
//! is a hypothetical absence of a witness, not physical causality, an action
//! against a source, or a new proposition. Operates on original identities
//! supplied by any modality or reasoning context.
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};

pub struct Cuts { pub rows:Vec<BTreeSet<String>>,pub complete:bool,pub pending:usize,pub steps:u64 }
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native source-proof dependency analysis".into())}else{Ok(())}}
fn tick(work:&mut u64)->bool{if *work==0{false}else{*work-=1;true}}
fn subset(a:&[usize],b:&[usize])->bool{let(mut i,mut j)=(0,0);while i<a.len()&&j<b.len(){if a[i]==b[j]{i+=1;j+=1;}else if a[i]>b[j]{j+=1;}else{return false;}}i==a.len()}
fn disjoint(a:&[usize],b:&[usize])->bool{let(mut i,mut j)=(0,0);while i<a.len()&&j<b.len(){if a[i]==b[j]{return false;}if a[i]<b[j]{i+=1;}else{j+=1;}}true}
fn insert(xs:&[usize],x:usize)->Vec<usize>{let mut out=xs.to_vec();if let Err(i)=out.binary_search(&x){out.insert(i,x);}out}
fn cost(xs:&[usize])->u64{(xs.len()as u64).saturating_mul(16).saturating_add(128)}

/// Minimum-cardinality exact hitting sets of possible supporting proof paths.
/// Source witness strings are interned once; the actual search uses compact
/// sorted integer sets, removes dominated support alternatives and spends
/// actual renewable work and estimated retained bytes. Incomplete searches
/// never assert global minimum or absence of another alternative.
pub fn minimum_cuts(paths:&[BTreeSet<String>],work:&mut u64,memory:u64,c:&AtomicBool)->Result<Cuts,String>{
 check(c)?;let before=*work;
 if paths.is_empty()||paths.iter().any(BTreeSet::is_empty){return Ok(Cuts{rows:vec![],complete:true,pending:0,steps:0});}
 let pending_result=|work:u64,pending:usize|Cuts{rows:vec![],complete:false,pending,steps:before.saturating_sub(work)};
 let mut ids=BTreeMap::<&str,usize>::new();let mut names=Vec::<&str>::new();let mut rows=Vec::<Vec<usize>>::new();let mut bytes=128u64;
 for (i,p) in paths.iter().enumerate(){check(c)?;let mut row=Vec::new();for witness in p{if !tick(work){return Ok(pending_result(*work,paths.len()-i));}
   let id=if let Some(id)=ids.get(witness.as_str()){*id}else{let n=names.len();let size=(witness.len()as u64).saturating_add(128);if bytes.saturating_add(size)>memory{return Ok(pending_result(*work,paths.len()-i));}bytes+=size;names.push(witness);ids.insert(witness,n);n};row.push(id);}
  row.sort_unstable();row.dedup();let size=cost(&row);if bytes.saturating_add(size)>memory{return Ok(pending_result(*work,paths.len()-i));}bytes+=size;rows.push(row);
 }
 rows.sort_by(|a,b|a.len().cmp(&b.len()).then_with(||a.cmp(b)));rows.dedup();
 let mut paths=Vec::<Vec<usize>>::new();for (i,row) in rows.iter().enumerate(){check(c)?;let mut dominated=false;for p in &paths{if !tick(work){return Ok(pending_result(*work,rows.len()-i));}if subset(p,row){dominated=true;break;}}if !dominated{paths.push(row.clone());let size=cost(row);if bytes.saturating_add(size)>memory{return Ok(pending_result(*work,rows.len()-i));}bytes+=size;}}
 drop(rows);drop(ids);
 let mut queue=VecDeque::from([Vec::<usize>::new()]);let mut seen=BTreeSet::from([Vec::<usize>::new()]);let mut best=None::<usize>;let mut cuts=Vec::<Vec<usize>>::new();let mut dropped=0usize;let mut complete=true;
 while let Some(candidate)=queue.pop_front(){check(c)?;if !tick(work){queue.push_front(candidate);complete=false;break;}if best.is_some_and(|n|candidate.len()>n){continue;}
  let mut unhit=None;for p in &paths{if !tick(work){queue.push_front(candidate.clone());complete=false;break;}if disjoint(&candidate,p){unhit=Some(p);break;}}if !complete{break;}
  let Some(p)=unhit else{if best.is_none_or(|n|candidate.len()<n){best=Some(candidate.len());cuts.clear();}if best==Some(candidate.len()){cuts.push(candidate);}continue;};
  if best.is_some_and(|n|candidate.len()>=n){continue;}for id in p{if !tick(work){complete=false;dropped+=1;break;}let child=insert(&candidate,*id);if seen.contains(&child){continue;}let size=cost(&child);if bytes.saturating_add(size)>memory{complete=false;dropped+=1;continue;}bytes+=size;seen.insert(child.clone());queue.push_back(child);}
  // When memory or work deferred any branch, no exact minimal-cut claim is
  // made. Already discovered candidates remain conditional witnesses.
  if !complete||*work==0{break;}
 }
 let rows=cuts.into_iter().map(|r|r.into_iter().map(|id|names[id].to_owned()).collect()).collect();
 Ok(Cuts{rows,complete:complete&&queue.is_empty()&&dropped==0,pending:queue.len()+dropped,steps:before.saturating_sub(*work)})
}

/// Original witness identities common to every admitted proof alternative.
/// A source-independent proof (empty path) means no source witness is common.
/// This linear intersection is reusable without launching a cut search.
pub fn common_witnesses(paths:&[BTreeSet<String>])->BTreeSet<String>{let Some((first,rest))=paths.split_first()else{return BTreeSet::new();};let mut common=first.clone();for path in rest{common.retain(|w|path.contains(w));if common.is_empty(){break;}}common}
