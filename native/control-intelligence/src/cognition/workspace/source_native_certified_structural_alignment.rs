//! Resource-aware global structural correspondences. Search optional
//! injective role assignments with an admissible bound on all unexamined
//! alternatives. A locally distinctive role is not qualified merely
//! because a beam discarded its globally stronger rival.
use super::*;
use std::cmp::Ordering as Cmp;
use std::collections::BinaryHeap;

#[derive(Default)]
struct PairBound{global:f64,first:BTreeMap<usize,f64>,second:BTreeMap<usize,f64>,complete:bool}
impl PairBound{fn conditional(&self,first:bool,target:usize)->f64{if !self.complete{return self.global;}(if first{self.first.get(&target)}else{self.second.get(&target)}).copied().unwrap_or(0.)}}
struct Branch{state:State,depth:usize,upper:f64,serial:u64}
impl PartialEq for Branch{fn eq(&self,o:&Self)->bool{self.serial==o.serial}}
impl Eq for Branch{}
impl PartialOrd for Branch{fn partial_cmp(&self,o:&Self)->Option<Cmp>{Some(self.cmp(o))}}
impl Ord for Branch{fn cmp(&self,o:&Self)->Cmp{self.upper.total_cmp(&o.upper).then(self.depth.cmp(&o.depth)).then(o.serial.cmp(&self.serial))}}
fn charge(work:&mut u64,cost:u64)->bool{if cost>*work{false}else{*work-=cost;true}}
fn better(a:&State,b:&State)->bool{a.score.total_cmp(&b.score).is_gt()||a.score==b.score&&(a.conflicts,a.mapping.as_slice())<(b.conflicts,b.mapping.as_slice())}
/// The exact source-pair edge compatibility is bounded by the maximum
/// compatible target edge support. Ignore injectivity and negative
/// conflicts in this future estimate, which can only make it optimistic.
/// Incomplete bound construction falls back to one unit per actual
/// source edge, not to an optimistic heuristic assumed exact.
fn pair_bounds<'a>(first:&EIndex<'a>,second:&EIndex<'a>,local:&BTreeMap<(usize,usize),f64>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<BTreeMap<(usize,usize),PairBound>,String>{
 let mut out=BTreeMap::new();let mut bytes=0u64;for(&(i,j),l)in first{stop(c)?;let mut p=PairBound{global:l.len()as f64,..PairBound::default()};let mut exact=PairBound{complete:true,..PairBound::default()};
  'candidates:for &(x,y) in second.keys(){for (a,b)in [(x,y),(y,x)]{if !charge(work,1){exact.complete=false;break 'candidates;}if !local.contains_key(&(i,a))||!local.contains_key(&(j,b)){continue;}let target=second.get(&(x,y)).map_or(0,Vec::len);if !charge(work,(l.len()as u64).saturating_mul(target as u64).max(1)){exact.complete=false;break 'candidates;}
   let(score,_,_)=compare(i,j,a,b,first,second);if score<=0.{continue;}exact.global=exact.global.max(score);let r=exact.first.entry(a).or_insert(0.);*r=(*r).max(score);let r=exact.second.entry(b).or_insert(0.);*r=(*r).max(score);
   if (exact.first.len()as u64+exact.second.len()as u64).saturating_mul(64).saturating_add(bytes)>memory{exact.complete=false;break 'candidates;}
  }}
  if exact.complete{bytes=bytes.saturating_add((exact.first.len()as u64+exact.second.len()as u64).saturating_mul(64));p=exact;}out.insert((i,j),p);
 }Ok(out)
}
fn upper(s:&State,depth:usize,order:&[usize],position:&[usize],local_max:&[f64],pairs:&BTreeMap<(usize,usize),PairBound>)->f64{
 let mut v=s.score+order[depth..].iter().map(|i|local_max[*i]).sum::<f64>();
 for(&(a,b),p)in pairs{let (da,db)=(position[a]<depth,position[b]<depth);
  let edge=match(da,db){(true,true)=>0.,(true,false)=>s.mapping[a].map_or(0.,|j|p.conditional(true,j)),(false,true)=>s.mapping[b].map_or(0.,|j|p.conditional(false,j)),(false,false)=>p.global};v+=edge*2.;
 }v
}
fn add_mapping(s:&State,i:usize,j:usize,sim:f64,first:&EIndex<'_>,second:&EIndex<'_>)->State{
 let mut x=s.clone();let mut matched=0.;let mut conflicts=0;
 for(k,to)in s.mapping.iter().enumerate(){if let Some(to)=to{let(score,opposing,_)=compare(i,k,j,*to,first,second);matched+=score;conflicts+=opposing;}}
 x.mapping[i]=Some(j);x.used.insert(j);x.matched+=matched;x.conflicts+=conflicts;x.score+=sim-0.60+matched*2.-conflicts as f64*3.;x
}
fn feasible(s:&State,best:&mut State,roles:&mut[BTreeMap<Option<usize>,f64>],sample:&mut Vec<State>,sample_cap:usize){
 // Every partial assignment is already a feasible complete mapping by
 // taking the unassigned roles as unmatched. These are valid lower
 // bounds, never optimistic upper bounds or claimed visited leaves.
 for(i,key)in s.mapping.iter().enumerate(){let v=roles[i].entry(*key).or_insert(f64::NEG_INFINITY);*v=(*v).max(s.score);}
 if better(s,best){*best=s.clone();}
 if sample_cap>0&&!sample.iter().any(|r|r.mapping==s.mapping){if sample.len()<sample_cap||sample.last().is_some_and(|r|better(s,r)){sample.push(s.clone());sample.sort_by(|a,b|b.score.total_cmp(&a.score).then(a.conflicts.cmp(&b.conflicts)).then(a.mapping.cmp(&b.mapping)));sample.truncate(sample_cap);}}
}
pub(super) fn align(a:&Snapshot,b:&Snapshot,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Option<Alignment>,String>{
 let n=a.nodes.len();let m=b.nodes.len();let cost=(n as u64).saturating_mul(m as u64);if n==0||m==0||cost.saturating_mul(140)>memory/3||!charge(work,cost){return Ok(None);}
 let mut local=BTreeMap::new();let mut candidates=vec![Vec::<(usize,f64)>::new();n];for(i,x)in a.nodes.iter().enumerate(){stop(c)?;for(j,y)in b.nodes.iter().enumerate(){if let Some(s)=similarity(x,y){local.insert((i,j),s);candidates[i].push((j,s));}}candidates[i].sort_by(|a,b|b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));}
 let local_max=candidates.iter().map(|v|v.first().map_or(0.,|(_,s)|(s-0.60).max(0.))).collect::<Vec<_>>();let first=edges(a);let second=edges(b);
 let mut degree=vec![0usize;n];for e in &a.edges{degree[e.from]+=1;degree[e.to]+=1;}
 let mut order=(0..n).collect::<Vec<_>>();order.sort_by_key(|i|(std::cmp::Reverse(degree[*i]),candidates[*i].len(),*i));let mut position=vec![0usize;n];for(i,&k)in order.iter().enumerate(){position[k]=i;}
 let reserve=*work/5;let mut bound_work=reserve;let pairs=pair_bounds(&first,&second,&local,&mut bound_work,memory/8,c)?;*work=work.saturating_sub(reserve.saturating_sub(bound_work));
 let state=State{mapping:vec![None;n],used:BTreeSet::new(),score:0.,matched:0.,conflicts:0};let mut best=state.clone();let mut role_scores=vec![BTreeMap::new();n];let mut actual_rivals=Vec::new();
 let per_state=(n as u64).saturating_mul(48).saturating_add(384);let memory_cap=(memory/3/per_state.max(1))as usize;if memory_cap==0{return Ok(None);}let sample_cap=(memory/12/per_state.max(1)).min(8)as usize;
 let mut heap=BinaryHeap::new();heap.push(Branch{upper:upper(&state,0,&order,&position,&local_max,&pairs),state,depth:0,serial:0});
 let mut serial=0u64;let mut pruned=0usize;let mut dominated=0usize;let mut max_depth=0usize;let mut unrecorded=f64::NEG_INFINITY;
 let bound_cost=(n as u64).saturating_add(pairs.len()as u64).max(1);let mut complete=true;
 while let Some(branch)=heap.pop(){stop(c)?;let Branch{state,depth,upper:ub,..}=branch;max_depth=max_depth.max(depth);
  // Maintain the best feasible alternative for every source role. A
  // provably dominated branch can be omitted from enumeration but its
  // upper bound remains part of the role-rival certificate.
  if ub+1e-10<best.score-0.25{dominated=dominated.saturating_add(1);unrecorded=unrecorded.max(ub);continue;}
  if !charge(work,n as u64+1){complete=false;pruned+=1;unrecorded=unrecorded.max(ub);break;}
  feasible(&state,&mut best,&mut role_scores,&mut actual_rivals,sample_cap);if depth==n{continue;}
  let node=order[depth];let mut children=Vec::new();
  if !charge(work,bound_cost){complete=false;pruned+=1;unrecorded=unrecorded.max(ub);break;}
  let cap=upper(&state,depth+1,&order,&position,&local_max,&pairs);serial=serial.wrapping_add(1);children.push(Branch{state:state.clone(),depth:depth+1,upper:cap,serial});
  for &(j,sim) in &candidates[node]{if state.used.contains(&j){continue;}
   let edge_cost=state.mapping.iter().enumerate().filter_map(|(k,to)|Some((k,to.as_ref()?))).map(|(k,to)|{
    let l=first.get(&(node.min(k),node.max(k))).map_or(0,Vec::len)as u64;let r=second.get(&(j.min(*to),j.max(*to))).map_or(0,Vec::len)as u64;l.saturating_mul(r).saturating_add(1)
   }).fold(0u64,u64::saturating_add);
   if !charge(work,edge_cost.saturating_add(bound_cost).saturating_add(n as u64)){complete=false;pruned+=1;unrecorded=unrecorded.max(ub);break;}
   let child=add_mapping(&state,node,j,sim,&first,&second);let cap=upper(&child,depth+1,&order,&position,&local_max,&pairs);serial=serial.wrapping_add(1);children.push(Branch{state:child,depth:depth+1,upper:cap,serial});
  }
  children.sort_by(|a,b|b.cmp(a));for child in children{
   if child.upper+1e-10<best.score-0.25{dominated=dominated.saturating_add(1);unrecorded=unrecorded.max(child.upper);}
   else if heap.len()<memory_cap{heap.push(child);}else{complete=false;pruned=pruned.saturating_add(1);unrecorded=unrecorded.max(child.upper);}
  }
  if *work==0{complete=false;break;}
 }
 if best.matched<=0.{return Ok(None);}
 let frontier_max=heap.peek().map_or(f64::NEG_INFINITY,|r|r.upper);let unexplored=unrecorded.max(frontier_max);
 let mut role_rival_upper=Vec::with_capacity(n);for i in 0..n{
  let known=role_scores[i].iter().filter(|(k,_)|**k!=best.mapping[i]).map(|(_,v)|*v).fold(f64::NEG_INFINITY,f64::max);
  // Resource-omitted branches with unavailable mapping information use
  // the global safe bound. Retained frontier branches can be ruled out
  // for roles already fixed to the selected endpoint.
  let frontier=if charge(work,heap.len()as u64){heap.iter().filter(|r|position[i]>=r.depth||r.state.mapping[i]!=best.mapping[i]).map(|r|r.upper).fold(f64::NEG_INFINITY,f64::max)}else{frontier_max};
  let bound=known.max(unrecorded).max(frontier);role_rival_upper.push(bound.is_finite().then_some(bound));
 }
 let optimal=unexplored<=best.score+1e-10;
 actual_rivals.retain(|r|r.mapping!=best.mapping);
 Ok(Some(Alignment{best,rivals:actual_rivals,local,global_complete:complete&&heap.is_empty()&&pruned==0&&dominated==0,optimal,pruned:pruned.saturating_add(heap.len()),dominated,unexplored_upper:unexplored.is_finite().then_some(unexplored),role_rival_upper,checked_nodes:max_depth}))
}
