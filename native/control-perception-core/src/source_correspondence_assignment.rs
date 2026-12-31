//! Source-independent bipartite correspondence. A maximum matching is a
//! computational explanation of the admitted edges, not an identity claim.
//! For a complete balanced component, alternating cycles are exactly the
//! assignments that can change a matched edge without losing coverage.
use std::{collections::VecDeque,sync::atomic::{AtomicBool,Ordering}};

pub struct Assignment{pub left_to_right:Vec<Option<usize>>,pub right_to_left:Vec<Option<usize>>,pub cardinality:usize}
pub struct Forced{pub assignments:Assignment,pub forced_left:Vec<Option<usize>>,pub complete_balanced_components:usize}

pub fn charge(work:&mut u64,c:&AtomicBool)->Result<(),String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: original correspondence assignment".into());}
 *work=work.checked_sub(1).ok_or("E_RESOURCE: original correspondence assignment needs additional work")?;Ok(())
}
fn admit(edges:&[Vec<usize>],right:usize,memory:u64)->Result<(),String>{
 let count=edges.iter().map(|r|r.len()as u64).fold(0u64,u64::saturating_add);
 let bound=((edges.len()as u64).saturating_add(right as u64)).saturating_mul(192).saturating_add(count.saturating_mul(48));
 if bound>memory{return Err(format!("E_RESOURCE: original correspondence assignment requires {bound} bytes"));}Ok(())
}

/// Iterative augmenting paths, rather than a greedy nearest choice or a
/// recursive permutation search. Each original occurrence appears at most
/// once and distinct equal labels remain distinct graph vertices.
pub fn maximum(edges:&[Vec<usize>],right:usize,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Assignment,String>{
 admit(edges,right,memory)?;
 let left=edges.len();let mut lmatch=vec![None;left];let mut rmatch=vec![None;right];let mut cardinality=0;
 let mut order=(0..left).collect::<Vec<_>>();order.sort_by_key(|&i|(edges[i].len(),i));
 for start in order{
  charge(work,c)?;
  let mut agenda=VecDeque::from([start]);let mut seen_l=vec![false;left];seen_l[start]=true;
  let mut parents=vec![None;right];let mut free=None;
  while let Some(l)=agenda.pop_front(){for &r in &edges[l]{
   charge(work,c)?;if r>=right{return Err("E_INTEGRITY: correspondence edge outside original occurrence inventory".into());}
   if parents[r].is_some(){continue;}parents[r]=Some(l);
   if let Some(other)=rmatch[r]{if !seen_l[other]{seen_l[other]=true;agenda.push_back(other);}}
   else{free=Some(r);break;}
  }if free.is_some(){break;}}
  if let Some(mut r)=free{cardinality+=1;loop{
   charge(work,c)?;let l=parents[r].ok_or("E_INTEGRITY: original alternating path predecessor")?;
   let previous=lmatch[l];lmatch[l]=Some(r);rmatch[r]=Some(l);
   if let Some(old)=previous{r=old;}else{break;}
  }}
 }
 Ok(Assignment{left_to_right:lmatch,right_to_left:rmatch,cardinality})
}
/// Return only pairs fixed in every perfect assignment of their connected,
/// fully matched component. Unbalanced/missing observations and alternating
/// cycles remain explicit uncertainty, not inferred persistence.
pub fn forced_complete(edges:&[Vec<usize>],right:usize,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Forced,String>{
 let assignments=maximum(edges,right,memory,work,c)?;let left=edges.len();
 let mut reverse=vec![Vec::<usize>::new();right];for(l,rows)in edges.iter().enumerate(){for &r in rows{charge(work,c)?;reverse.get_mut(r).ok_or("E_INTEGRITY: original correspondence target")?.push(l);}}
 let mut seen_l=vec![false;left];let mut seen_r=vec![false;right];let mut eligible=vec![false;left];let mut complete_balanced_components=0;
 for seed in 0..left{
  if seen_l[seed]||edges[seed].is_empty(){continue;}seen_l[seed]=true;let mut agenda=VecDeque::from([(true,seed)]);let mut ls=Vec::new();let mut rs=Vec::new();
  while let Some((is_left,i))=agenda.pop_front(){charge(work,c)?;
   if is_left{ls.push(i);for &r in &edges[i]{charge(work,c)?;if !seen_r[r]{seen_r[r]=true;agenda.push_back((false,r));}}}
   else{rs.push(i);for &l in &reverse[i]{charge(work,c)?;if !seen_l[l]{seen_l[l]=true;agenda.push_back((true,l));}}}
  }
  if ls.len()==rs.len()&&ls.iter().all(|&l|assignments.left_to_right[l].is_some())&&rs.iter().all(|&r|assignments.right_to_left[r].is_some()){
   complete_balanced_components+=1;for l in ls{eligible[l]=true;}
  }
 }
 // Contract each matched right occurrence into its left owner. A
 // nonmatching edge is a directed alternating step between owners.
 let mut forward=vec![Vec::<usize>::new();left];let mut back=vec![Vec::<usize>::new();left];
 for l in 0..left{if !eligible[l]{continue;}for &r in &edges[l]{charge(work,c)?;if Some(r)==assignments.left_to_right[l]{continue;}let k=assignments.right_to_left[r].ok_or("E_INTEGRITY: balanced correspondence omitted source target")?;if k!=l{forward[l].push(k);back[k].push(l);}}}
 let mut visited=vec![false;left];let mut order=Vec::new();
 for seed in 0..left{if !eligible[seed]||visited[seed]{continue;}visited[seed]=true;let mut stack=vec![(seed,0usize)];
  while let Some((i,next))=stack.last_mut(){charge(work,c)?;if let Some(&j)=forward[*i].get(*next){*next+=1;if !visited[j]{visited[j]=true;stack.push((j,0));}}else{let(i,_)=stack.pop().unwrap();order.push(i);}}
 }
 visited.fill(false);let mut forced_left=vec![None;left];
 for seed in order.into_iter().rev(){if visited[seed]{continue;}visited[seed]=true;let mut stack=vec![seed];let mut group=Vec::new();
  while let Some(i)=stack.pop(){charge(work,c)?;group.push(i);for &j in &back[i]{charge(work,c)?;if !visited[j]{visited[j]=true;stack.push(j);}}}
  if let [i]=group.as_slice(){forced_left[*i]=assignments.left_to_right[*i];}
 }
 Ok(Forced{assignments,forced_left,complete_balanced_components})
}
