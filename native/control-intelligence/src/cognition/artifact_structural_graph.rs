//! Native static graph reconstruction over exact reviewed original block
//! boundaries. Directed control structure is distinct from dynamic execution,
//! instruction semantics or behavioral equivalence.
use super::*;
type Edges=BTreeMap<u64,BTreeSet<u64>>;
fn cancelled(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native static graph reconstruction".into())}else{Ok(())}}
fn postorder(edges:&Edges,roots:impl IntoIterator<Item=u64>,c:&AtomicBool)->Result<Vec<u64>,String>{
 let mut seen=BTreeSet::new();let mut result=Vec::new();
 for root in roots{if !seen.insert(root){continue;}let mut stack=vec![(root,edges.get(&root).into_iter().flatten().copied().collect::<Vec<_>>(),0usize)];
  while let Some((at,next,i))=stack.last_mut(){cancelled(c)?;if let Some(&v)=next.get(*i){*i+=1;if seen.insert(v){stack.push((v,edges.get(&v).into_iter().flatten().copied().collect(),0));}}else{result.push(*at);stack.pop();}}
 }Ok(result)
}
fn invert(edges:&Edges)->Edges{let mut result=edges.keys().map(|&v|(v,BTreeSet::new())).collect::<Edges>();for(&a,rows)in edges{for &b in rows{result.entry(b).or_default().insert(a);}}result}
fn components(edges:&Edges,c:&AtomicBool)->Result<Vec<BTreeSet<u64>>,String>{
 let reverse=invert(edges);let order=postorder(edges,edges.keys().copied(),c)?;let mut visited=BTreeSet::new();let mut result=Vec::new();
 for root in order.into_iter().rev(){if !visited.insert(root){continue;}let mut group=BTreeSet::from([root]);let mut pending=vec![root];while let Some(at)=pending.pop(){cancelled(c)?;for &v in reverse.get(&at).into_iter().flatten(){if visited.insert(v){group.insert(v);pending.push(v);}}}result.push(group);}
 Ok(result)
}
fn dom(edges:&Edges,roots:&BTreeSet<u64>,c:&AtomicBool,work:&mut u64)->Result<(BTreeMap<u64,Option<u64>>,bool),String>{
 // Dense index zero is a virtual root distinct from any actual address.
 let nodes=edges.keys().copied().collect::<Vec<_>>();let ordinal=nodes.iter().enumerate().map(|(i,&a)|(a,i+1)).collect::<BTreeMap<_,_>>();
 let mut successors=vec![Vec::<usize>::new();nodes.len()+1];let mut predecessors=successors.clone();
 for &a in roots{if let Some(&i)=ordinal.get(&a){successors[0].push(i);predecessors[i].push(0);}}
 for (&a,list)in edges{for &b in list{let i=ordinal[&a];let j=ordinal[&b];successors[i].push(j);predecessors[j].push(i);}}
 let mut order=Vec::new();let mut seen=BTreeSet::from([0usize]);let mut stack=vec![(0usize,0usize)];
 while let Some((at,i))=stack.last_mut(){cancelled(c)?;if let Some(&next)=successors[*at].get(*i){*i+=1;if seen.insert(next){stack.push((next,0));}}else{order.push(*at);stack.pop();}}
 order.reverse();let mut rank=vec![usize::MAX;nodes.len()+1];for (i,&v)in order.iter().enumerate(){rank[v]=i;}
 let mut idom=vec![None;nodes.len()+1];idom[0]=Some(0);
 fn intersect(mut a:usize,mut b:usize,rank:&[usize],idom:&[Option<usize>],work:&mut u64)->Option<usize>{while a!=b{if *work==0{return None;}*work-=1;if rank[a]>rank[b]{a=idom[a]?;}else{b=idom[b]?;}}Some(a)}
 let mut completed=false;
 'solve:loop{let mut changed=false;for &at in order.iter().skip(1){cancelled(c)?;if *work==0{break 'solve;}*work-=1;let mut available=predecessors[at].iter().copied().filter(|&p|idom[p].is_some());let Some(mut next)=available.next()else{continue;};for p in available{if let Some(common)=intersect(p,next,&rank,&idom,work){next=common;}else{break 'solve;}}if idom[at]!=Some(next){idom[at]=Some(next);changed=true;}}if !changed{completed=true;break;}}
 let result=if completed{nodes.iter().enumerate().filter_map(|(i,&address)|idom[i+1].map(|p|(address,p.checked_sub(1).map(|p|nodes[p])))).collect()}else{BTreeMap::new()};
 Ok((result,completed))
}
pub(super) fn analyze(graph:&BTreeMap<u64,&Value>,reachable:&BTreeSet<u64>,entries:&BTreeSet<u64>,claimed:&[Value],work:u64,c:&AtomicBool)->Result<Value,String>{
 let mut edges=reachable.iter().map(|&a|(a,BTreeSet::new())).collect::<Edges>();let mut roots=entries.clone();
 for &a in reachable{cancelled(c)?;for edge in graph[&a]["successors"].as_array().into_iter().flatten(){let b=number(edge,"target")?;if edge["kind"]=="call-target"{roots.insert(b);}else if reachable.contains(&b){edges.get_mut(&a).unwrap().insert(b);}}}
 let scc=components(&edges,c)?;let loops=scc.iter().filter(|group|group.len()>1||group.iter().any(|a|edges[a].contains(a))).cloned().collect::<Vec<_>>();
 // A claimed loop need not claim every member of its whole-graph component.
 // Recompute SCC in the actual induced claimed subgraph to prove internality.
 for claim in claimed{let members=claim.as_array().ok_or("E_TYPE: actual possible loop members")?.iter().map(|v|v.as_u64().filter(|a|reachable.contains(a)).ok_or("E_INTEGRITY: unreachable loop component")).collect::<Result<BTreeSet<_>,_>>()?;
  if members.is_empty(){return Err("E_INTEGRITY: empty loop claim".into());}let sub=members.iter().map(|&a|(a,edges[&a].intersection(&members).copied().collect())).collect::<Edges>();
  if components(&sub,c)?.len()!=1||members.len()==1&&!sub[members.first().unwrap()].contains(members.first().unwrap()){return Err("E_INTEGRITY: reported loop not supported by exact induced graph".into());}
 }
 let mut remaining=work;let (dominators,dom_complete)=dom(&edges,&roots,c,&mut remaining)?;
 let reverse=invert(&edges);let exits=edges.iter().filter(|(_,successors)|successors.is_empty()).map(|(&a,_)|a).collect::<BTreeSet<_>>();
 let (postdom,post_complete)=dom(&reverse,&exits,c,&mut remaining)?;
 let mut backedges=Vec::new();if dom_complete{for(&a,targets)in &edges{for &b in targets{let mut current=Some(a);while let Some(at)=current{if remaining==0{break;}remaining-=1;if at==b{backedges.push(json!({"from":a,"to":b,"targetDominatesSource":true}));break;}current=dominators.get(&at).copied().flatten();}if remaining==0{break;}}if remaining==0{break;}}}
 let branch_convergence=if post_complete{edges.iter().filter(|(_,list)|list.len()>1).filter_map(|(&a,_)|postdom.get(&a).copied().flatten().map(|b|json!({"branchBlock":a,"commonStaticPostdominatorUnderObservedExitAssumptions":b,"dynamicConvergenceEstablished":false}))).collect::<Vec<_>>()}else{vec![]};
 Ok(json!({"actualNonCallStaticStrongComponents":scc,"actualPossibleLoopComponents":loops,"actualStaticIntraEntryRoots":roots,"actualImmediateDominators":dominators,"actualImmediatePostdominators":postdom,"actualStaticDominanceBackEdges":backedges,"actualStaticBranchConvergenceCandidates":branch_convergence,"actualDominanceFixedPointComplete":dom_complete,"actualPostdominanceFixedPointComplete":post_complete,"actualBackedgeSearchComplete":remaining>0,"actualAnalysisWorkConsumed":work.saturating_sub(remaining),"observedExitAssumptions":exits,"unresolvedIndirectOrExternalControlMayChangeStructure":true,"dynamicBranchFeasibilityEstablished":false,"actualProgramExecutionEstablished":false}))
}
