//! Complete source dependency subtree alignment. The semantic assignment
//! of a child is admissible only underneath its actual mapped parent.
//! Polynomial bipartite augmentation and alternating-cycle uniqueness avoid
//! enumerating all permutations of repeated nominal components.
use super::*;
use std::collections::VecDeque;
fn spend(work:&mut u64,c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original nominal dependency assignment".into());}if *work==0{return Err("E_RESOURCE: original nominal dependency assignment incomplete".into());}*work-=1;Ok(())}
fn tree(rows:&[Component],work:&mut u64,c:&AtomicBool)->Result<Option<(usize,BTreeMap<usize,Vec<usize>>,Vec<usize>)>,String>{
 let ids=rows.iter().map(|n|n.index).collect::<BTreeSet<_>>();if ids.len()!=rows.len(){return Err("E_INTEGRITY: duplicate nominal content occurrence".into());}
 let roots=rows.iter().filter(|n|n.parent.is_none()).map(|n|n.index).collect::<Vec<_>>();let [root]=roots.as_slice()else{return Ok(None);};
 let mut children=BTreeMap::<usize,Vec<usize>>::new();let mut parents=BTreeMap::<usize,usize>::new();for row in rows{spend(work,c)?;if let Some(parent)=row.parent{if !ids.contains(&parent)||parent==row.index{return Err("E_INTEGRITY: invalid original nominal content-parent relation".into());}children.entry(parent).or_default().push(row.index);parents.insert(row.index,parent);}}
 let mut remaining=ids.iter().map(|id|(*id,children.get(id).map_or(0,Vec::len))).collect::<BTreeMap<_,_>>();let mut queue=remaining.iter().filter(|(_,count)|**count==0).map(|(id,_)|*id).collect::<VecDeque<_>>();let mut order=vec![];
 while let Some(id)=queue.pop_front(){spend(work,c)?;order.push(id);if let Some(parent)=parents.get(&id){let count=remaining.get_mut(parent).ok_or("E_SCOPE: original parent occurrence extent")?;*count=count.checked_sub(1).ok_or("E_INTEGRITY: original nominal dependency child count")?;if *count==0{queue.push_back(*parent);}}}
 if order.len()!=rows.len()||order.last().copied()!=Some(*root){return Ok(None);}Ok(Some((*root,children,order)))
}
fn matching(a:&[usize],b:&[usize],edges:&BTreeMap<usize,BTreeSet<usize>>,work:&mut u64,c:&AtomicBool)->Result<Option<BTreeMap<usize,usize>>,String>{
 if a.len()!=b.len(){return Ok(None);}let mut owners=BTreeMap::<usize,usize>::new();let mut order=a.to_vec();order.sort_by_key(|i|edges.get(i).map_or(0,BTreeSet::len));
 for start in order{let mut agenda=VecDeque::from([start]);let mut parents=BTreeMap::<usize,(usize,usize)>::new();let mut seen_left=BTreeSet::from([start]);let mut seen_right=BTreeSet::new();let mut free=None;
  while let Some(left)=agenda.pop_front(){for &right in edges.get(&left).into_iter().flatten(){spend(work,c)?;if !seen_right.insert(right){continue;}if let Some(prior)=owners.get(&right).copied(){if seen_left.insert(prior){parents.insert(prior,(left,right));agenda.push_back(prior);}}else{free=Some((left,right));break;}}if free.is_some(){break;}}
  let Some((mut left,mut right))=free else{return Ok(None);};loop{owners.insert(right,left);let Some((prior,edge))=parents.get(&left).copied()else{break;};left=prior;right=edge;}
 }
 Ok(Some(owners.into_iter().map(|(r,l)|(l,r)).collect()))
}
/// Another perfect matching exists iff the alternating directed graph has
/// a cycle. Distinct repeated occurrences remain ambiguous even when they
/// carry identical labels; no arbitrary first permutation is qualified.
fn unique(m:&BTreeMap<usize,usize>,edges:&BTreeMap<usize,BTreeSet<usize>>,work:&mut u64,c:&AtomicBool)->Result<bool,String>{
 let owners=m.iter().map(|(&l,&r)|(r,l)).collect::<BTreeMap<_,_>>();let mut incoming=m.keys().map(|l|(*l,0usize)).collect::<BTreeMap<_,_>>();let mut links=BTreeMap::<usize,BTreeSet<usize>>::new();
 for(&l,&right)in m{for r in edges.get(&l).into_iter().flatten(){spend(work,c)?;if *r==right{continue;}let Some(&other)=owners.get(r)else{return Err("E_INTEGRITY: original perfect role matching omitted target occurrence".into());};if links.entry(l).or_default().insert(other){*incoming.get_mut(&other).ok_or("E_SCOPE: original alternating role node")?+=1;}}}
 let mut queue=incoming.iter().filter(|(_,n)|**n==0).map(|(&i,_)|i).collect::<VecDeque<_>>();let mut processed=0;while let Some(i)=queue.pop_front(){spend(work,c)?;processed+=1;for other in links.get(&i).into_iter().flatten(){let n=incoming.get_mut(other).ok_or("E_SCOPE: original alternating role target")?;*n=n.checked_sub(1).ok_or("E_INTEGRITY: original alternating role depth")?;if *n==0{queue.push_back(*other);}}}Ok(processed==m.len())
}
struct Cell{children:BTreeMap<usize,usize>,unique:bool}
pub(super) fn complete(a:&[Component],b:&[Component],edges:&BTreeMap<usize,BTreeSet<usize>>,language:&str,target_language:&str,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Option<(BTreeMap<usize,usize>,bool,Value)>,String>{
 if a.is_empty()||a.len()!=b.len(){return Ok(None);}let(Some((aroot,ac,ao)),Some((broot,bc,_)))=(tree(a,work,c)?,tree(b,work,c)?)else{return Ok(None);};
 let al=a.iter().map(|r|(r.index,r)).collect::<BTreeMap<_,_>>();let bl=b.iter().map(|r|(r.index,r)).collect::<BTreeMap<_,_>>();let mut cells=BTreeMap::<(usize,usize),Cell>::new();let mut used=0u64;let mut evaluated=0u64;
 for left in ao{for &right in edges.get(&left).into_iter().flatten(){spend(work,c)?;evaluated+=1;let (Some(x),Some(y))=(al.get(&left),bl.get(&right))else{return Err("E_SCOPE: original lexical edge has no structural occurrence".into());};if !qualified_operator_scope(x,y,language,target_language){continue;}
  let xs=ac.get(&left).map(Vec::as_slice).unwrap_or(&[]);let ys=bc.get(&right).map(Vec::as_slice).unwrap_or(&[]);if xs.len()!=ys.len(){continue;}
  let mut local=BTreeMap::<usize,BTreeSet<usize>>::new();for &i in xs{for &j in ys{spend(work,c)?;if cells.contains_key(&(i,j)){local.entry(i).or_default().insert(j);}}}
  let Some(solution)=matching(xs,ys,&local,work,c)?else{continue;};let unique=unique(&solution,&local,work,c)?&&solution.iter().all(|(i,j)|cells[&(*i,*j)].unique);
  let extent=200u64.saturating_add((solution.len()as u64).saturating_mul(96));if used.saturating_add(extent)>memory{return Err("E_RESOURCE: parent-preserving original nominal assignment memory".into());}used=used.saturating_add(extent);cells.insert((left,right),Cell{children:solution,unique});
 }}
 let Some(root)=cells.get(&(aroot,broot))else{return Ok(None);};let one=root.unique;let mut mapping=BTreeMap::new();let mut targets=BTreeSet::new();let mut frontier=VecDeque::from([(aroot,broot)]);let mut witnesses=vec![];
 while let Some((l,r))=frontier.pop_front(){spend(work,c)?;if mapping.insert(l,r).is_some()||!targets.insert(r){return Err("E_INTEGRITY: original nominal alignment occurrence reused".into());}let cell=cells.get(&(l,r)).ok_or("E_SCOPE: original nominal subtree assignment absent")?;let (x,y)=(al[&l],bl[&r]);let row=json!({"actualForeignContentOccurrence":l,"actualCanonicalContentOccurrence":r,"actualForeignOriginalTokenId":x.token,"actualCanonicalOriginalTokenId":y.token,"actualForeignOriginalParentOccurrence":x.parent,"actualCanonicalOriginalParentOccurrence":y.parent,"actualForeignOriginalSpan":x.span,"actualCanonicalOriginalSpan":y.span,"actualOriginalSemanticOperatorScopes":[x.operator_scope,y.operator_scope],"actualChildOccurrenceAssignment":cell.children,"actualSubtreeAssignmentUnique":cell.unique});let bytes=crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(4);if used.saturating_add(bytes)>memory{return Err("E_RESOURCE: exact nominal subtree proof memory".into());}used=used.saturating_add(bytes);witnesses.push(row);frontier.extend(cell.children.iter().map(|(&i,&j)|(i,j)));}
 if mapping.len()!=a.len()||targets.len()!=b.len()||mapping.iter().any(|(l,r)|al[l].parent.map(|p|mapping.get(&p).copied()).flatten()!=bl[r].parent){return Err("E_INTEGRITY: original nominal dependency mapping failed independent coverage/parent check".into());}
 Ok(Some((mapping,one,json!({"actualOriginalRootPair":[aroot,broot],"actualOriginalMappedSubtreeOccurrences":witnesses,"actualOriginalSubtreeCandidatePairsEvaluated":evaluated,"actualIndependentCompleteAttachmentMapping":true,"actualAllSemanticOperatorScopesMatched":true,"actualUniqueAssignmentProvedByAlternatingCycleAbsence":one,"actualComponentIdentityDoesNotEstablishReferentIdentity":true}))))
}

/// The same iterative augmenting/alternating-cycle algorithm qualifies
/// arbitrary original proposition role assignments; no recursive call
/// stack or repeated exclusion search is required for many roles.
pub(super) fn unique_flat(edges:&[Vec<usize>],memory:u64,c:&AtomicBool)->Result<Option<Vec<usize>>,String>{
 let ids=(0..edges.len()).collect::<Vec<_>>();let mut map=BTreeMap::<usize,BTreeSet<usize>>::new();let mut extent=0u64;for(i,rows)in edges.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source role assignment".into());}if rows.iter().any(|r|*r>=edges.len()){return Err("E_SCOPE: original role assignment target extent".into());}extent=extent.saturating_add(128+(rows.len()as u64).saturating_mul(64));if extent>memory/4{return Err("E_RESOURCE: native original role assignment memory".into());}map.insert(i,rows.iter().copied().collect());}
 let mut work=memory/64;let Some(solution)=matching(&ids,&ids,&map,&mut work,c)?else{return Ok(None);};if !unique(&solution,&map,&mut work,c)?{return Ok(None);}Ok(Some(ids.iter().map(|i|solution[i]).collect()))
}
