//! Source-independent bipartite correspondence. A maximum matching is a
//! computational explanation of the admitted edges, not an identity claim.
//! Alternating cycles and equal-cardinality exchanges through unmatched
//! vertices characterize all alternative maximum assignments.
use std::{collections::VecDeque,sync::atomic::{AtomicBool,Ordering}};

pub struct Assignment{pub left_to_right:Vec<Option<usize>>,pub right_to_left:Vec<Option<usize>>,pub cardinality:usize}
pub struct Forced{pub assignments:Assignment,pub forced_left:Vec<Option<usize>>,pub complete_balanced_components:usize,pub balanced_left:Vec<bool>}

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
/// A matched edge is forced in *every* maximum-cardinality assignment iff
/// it cannot participate in an alternating cycle or an even alternating path
/// exchanging an unmatched endpoint. This also handles unequal inventories
/// caused by missing or newly observed occurrences. It says nothing about
/// physical identity beyond the graph admitted from original observations.
pub fn forced_maximum(edges:&[Vec<usize>],right:usize,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Forced,String>{
 let assignments=maximum(edges,right,memory,work,c)?;let left=edges.len();
 let vertices=left.checked_add(right).ok_or("E_RESOURCE: correspondence vertex extent")?;
 let mut forward=vec![Vec::<usize>::new();vertices];let mut back=vec![Vec::<usize>::new();vertices];
 for(l,rows)in edges.iter().enumerate(){for &r in rows{
  charge(work,c)?;if r>=right{return Err("E_INTEGRITY: original correspondence target".into());}
  let (from,to)=if assignments.left_to_right[l]==Some(r){(left+r,l)}else{(l,left+r)};
  forward[from].push(to);back[to].push(from);
 }}
 // Keep the earlier complete-balanced component evidence separately.
 let mut seen=vec![false;vertices];let mut balanced_left=vec![false;left];let mut complete_balanced_components=0;
 for seed in 0..left{
  if seen[seed]||edges[seed].is_empty(){continue;}
  let mut agenda=VecDeque::from([seed]);seen[seed]=true;let mut ls=Vec::new();let mut rs=Vec::new();
  while let Some(i)=agenda.pop_front(){charge(work,c)?;if i<left{ls.push(i);}else{rs.push(i-left);}
   for &j in forward[i].iter().chain(back[i].iter()){charge(work,c)?;if !seen[j]{seen[j]=true;agenda.push_back(j);}}
  }
  if ls.len()==rs.len()&&ls.iter().all(|&l|assignments.left_to_right[l].is_some())&&rs.iter().all(|&r|assignments.right_to_left[r].is_some()){
   complete_balanced_components+=1;for l in ls{balanced_left[l]=true;}
  }
 }
 fn reachable(graph:&[Vec<usize>],seeds:impl Iterator<Item=usize>,work:&mut u64,c:&AtomicBool)->Result<Vec<bool>,String>{
  let mut visited=vec![false;graph.len()];let mut agenda=VecDeque::new();
  for s in seeds{charge(work,c)?;visited[s]=true;agenda.push_back(s);}
  while let Some(i)=agenda.pop_front(){charge(work,c)?;for &j in &graph[i]{charge(work,c)?;if !visited[j]{visited[j]=true;agenda.push_back(j);}}}
  Ok(visited)
 }
 let from_free_left=reachable(&forward,assignments.left_to_right.iter().enumerate().filter_map(|(l,r)|r.is_none().then_some(l)),work,c)?;
 let to_free_right=reachable(&back,assignments.right_to_left.iter().enumerate().filter_map(|(r,l)|l.is_none().then_some(left+r)),work,c)?;
 let mut visited=vec![false;vertices];let mut order=Vec::with_capacity(vertices);
 for seed in 0..vertices{if visited[seed]{continue;}visited[seed]=true;let mut stack=vec![(seed,0usize)];
  while let Some((i,next))=stack.last_mut(){charge(work,c)?;if let Some(&j)=forward[*i].get(*next){*next+=1;if !visited[j]{visited[j]=true;stack.push((j,0));}}else{let(i,_)=stack.pop().unwrap();order.push(i);}}
 }
 let mut component=vec![usize::MAX;vertices];let mut count=0usize;
 for seed in order.into_iter().rev(){if component[seed]!=usize::MAX{continue;}component[seed]=count;let mut stack=vec![seed];
  while let Some(i)=stack.pop(){charge(work,c)?;for &j in &back[i]{charge(work,c)?;if component[j]==usize::MAX{component[j]=count;stack.push(j);}}}count+=1;
 }
 let mut forced_left=vec![None;left];
 for(l,r)in assignments.left_to_right.iter().enumerate(){charge(work,c)?;if let Some(r)=*r{
  let v=left+r;
  if component[l]!=component[v]&&!from_free_left[v]&&!to_free_right[l]{forced_left[l]=Some(r);}
 }}
 Ok(Forced{assignments,forced_left,complete_balanced_components,balanced_left})
}
/// Compatibility for callers that require the stricter complete inventory.
pub fn forced_complete(edges:&[Vec<usize>],right:usize,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Forced,String>{
 let mut out=forced_maximum(edges,right,memory,work,c)?;
 for (l,r) in out.forced_left.iter_mut().enumerate(){if !out.balanced_left[l]{*r=None;}}
 Ok(out)
}
