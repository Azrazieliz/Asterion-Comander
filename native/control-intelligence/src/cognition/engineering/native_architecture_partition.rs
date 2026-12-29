//! Derive reusable source-module boundaries from the complete executable
//! dependency graph. Strongly connected functions are indivisible. A
//! private helper follows its sole owning caller; a dependency consumed
//! by multiple independent components receives its own shared module.
//! Every reachable function has exactly one source owner; no copied helper
//! definitions or incomplete recursive cross-module cuts are permitted.
use super::*;

pub(super) struct Partition{pub groups:Vec<Group>,pub membership:BTreeMap<String,usize>,pub root_owned:BTreeSet<String>,pub evidence:Value}
fn inventory(root:&Value,defs:&BTreeMap<String,Value>)->Result<(BTreeSet<String>,BTreeMap<String,BTreeSet<String>>),String>{let mut direct=BTreeSet::new();calls(root,&mut direct);let mut edges=BTreeMap::<String,BTreeSet<String>>::new();let mut pending=direct.clone();while let Some(n)=pending.pop_first(){if edges.contains_key(&n){continue;}let body=&defs.get(&n).ok_or("E_INTEGRITY: reachable original native callable absent")?["body"];let mut out=BTreeSet::new();calls(body,&mut out);for target in &out{if !edges.contains_key(target){pending.insert(target.clone());}}edges.insert(n,out);}Ok((direct,edges))}
/// Iterative Kosaraju over actual reachable callable edges. No recursion
/// depth or manually authored module-family inventory limits the partition.
fn strongly_connected(edges:&BTreeMap<String,BTreeSet<String>>)->Result<(Vec<BTreeSet<String>>,BTreeMap<String,usize>),String>{
 let mut reverse=BTreeMap::<String,BTreeSet<String>>::new();for n in edges.keys(){reverse.entry(n.clone()).or_default();}for(n,out)in edges{for z in out{reverse.get_mut(z).ok_or("E_INTEGRITY: source call edge target absent")?.insert(n.clone());}}
 let mut seen=BTreeSet::new();let mut finish=Vec::new();for n in edges.keys(){if !seen.insert(n.clone()){continue;}let mut stack=vec![(n.clone(),edges[n].iter().cloned().collect::<Vec<_>>().into_iter())];while let Some((head,links))=stack.last_mut(){if let Some(z)=links.next(){if seen.insert(z.clone()){stack.push((z.clone(),edges[&z].iter().cloned().collect::<Vec<_>>().into_iter()));}}else{finish.push(head.clone());stack.pop();}}}
 let mut result=Vec::new();let mut membership=BTreeMap::new();while let Some(n)=finish.pop(){if membership.contains_key(&n){continue;}let id=result.len();let mut nodes=BTreeSet::new();let mut pending=BTreeSet::from([n]);while let Some(x)=pending.pop_first(){if membership.insert(x.clone(),id).is_some(){return Err("E_INTEGRITY: original SCC ownership assigned twice".into());}nodes.insert(x.clone());for z in &reverse[&x]{if !membership.contains_key(z){pending.insert(z.clone());}}}result.push(nodes);}if membership.len()!=edges.len(){return Err("E_INTEGRITY: original source dependency SCC coverage incomplete".into());}Ok((result,membership))
}
fn assign_owner(comp:usize,owner:Option<usize>,scc:&[BTreeSet<String>],groups:&mut[Group],root_owned:&mut BTreeSet<String>,membership:&mut BTreeMap<String,usize>)->Result<(),String>{for n in &scc[comp]{if let Some(i)=owner{if membership.insert(n.clone(),i).is_some(){return Err("E_INTEGRITY: duplicate source-module member".into());}groups[i].owned.insert(n.clone());}else if !root_owned.insert(n.clone()){return Err("E_INTEGRITY: duplicate source-module root member".into());}}Ok(())}
pub(super) fn derive(root:&Value,defs:&BTreeMap<String,Value>,selected:&BTreeSet<String>)->Result<Partition,String>{
 let (direct,edges)=inventory(root,defs)?;if selected.iter().any(|n|!edges.contains_key(n)){return Err("E_SCOPE: selected architectural callable is unreachable from actual public program".into());}let(scc,component)=strongly_connected(&edges)?;
 let mut dag=vec![BTreeSet::<usize>::new();scc.len()];let mut incoming=vec![0usize;scc.len()];for(n,out)in &edges{let i=component[n];for z in out{let j=component[z];if i!=j&&dag[i].insert(j){incoming[j]=incoming[j].checked_add(1).ok_or("E_RESOURCE: original source component indegree")?;}}}
 // Topological propagation of nearest owning callers, not entire upstream
 // transitive users. A promoted boundary becomes the new owner of all of
 // its exclusive downstream helpers, avoiding artificial duplicate modules.
 let mut owners=vec![BTreeSet::<Option<usize>>::new();scc.len()];for n in &direct{owners[component[n]].insert(None);}let mut ready=incoming.iter().enumerate().filter(|(_,count)|**count==0).map(|(i,_)|i).collect::<BTreeSet<_>>();
 let mut groups=Vec::<Group>::new();let mut membership=BTreeMap::new();let mut root_owned=BTreeSet::new();let mut processed=0usize;let mut evidence=Vec::new();let mut owner_of=vec![None::<Option<usize>>;scc.len()];
 while let Some(i)=ready.pop_first(){processed+=1;let requested=selected.intersection(&scc[i]).cloned().collect::<BTreeSet<_>>();let users=owners[i].clone();if users.is_empty(){return Err("E_INTEGRITY: reachable original callable component without an owning source caller".into());}
  let owner=if !requested.is_empty()||users.len()>1{let group=groups.len();groups.push(Group{name:format!("native_scope_{group}"),members:requested.clone(),owned:BTreeSet::new(),kind:if requested.is_empty(){"shared-source-dependency"}else{"original-selected-architecture-component"}});Some(group)}else{*users.first().unwrap()};owner_of[i]=Some(owner);
  assign_owner(i,owner,&scc,&mut groups,&mut root_owned,&mut membership)?;
  let recursive=scc[i].len()>1||scc[i].iter().any(|n|edges[n].contains(n));evidence.push(json!({"actualOriginalStronglyConnectedCallableIdentities":scc[i],"actualOriginalSelfOrMutualRecursion":recursive,"actualOriginalSelectedComponentRoles":requested,"actualIncomingNearestSourceOwners":users.iter().map(|o|o.map(|j|groups[j].name.as_str()).unwrap_or("source_program")).collect::<Vec<_>>(),"actualDerivedUniqueSourceOwner":owner.map(|j|groups[j].name.as_str()).unwrap_or("source_program"),"actualIndependentSharedDependencyBoundaryInvented":requested.is_empty()&&users.len()>1,"actualOriginalDependencySccIds":dag[i]}));
  for j in &dag[i]{owners[*j].insert(owner);incoming[*j]=incoming[*j].checked_sub(1).ok_or("E_INTEGRITY: original source dependency indegree underflow")?;if incoming[*j]==0{ready.insert(*j);}}
 }
 if processed!=scc.len()||owner_of.iter().any(Option::is_none){return Err("E_INTEGRITY: incomplete original source dependency condensation".into());}
 // Export only originally selected roles and exact cross-owner call
 // targets. Other functions stay private within their unique source module.
 for target in &direct{if let Some(i)=membership.get(target){groups[*i].members.insert(target.clone());}}
 for(n,out)in &edges{let owner=membership.get(n).copied();for z in out{let dependency=membership.get(z).copied();if owner==dependency{continue;}let Some(i)=dependency else{return Err("E_INTEGRITY: standalone source component incorrectly depends on root-private source callable".into());};groups[i].members.insert(z.clone());}}
 if groups.iter().any(|g|g.members.is_empty()||!g.members.is_subset(&g.owned))||membership.len().saturating_add(root_owned.len())!=edges.len(){return Err("E_INTEGRITY: original source ownership or callable export coverage incomplete".into());}
 let evidence=json!({"actualOriginalReachableCallGraph":edges,"actualOriginalRootDirectCallEntries":direct,"actualCompleteSourceStrongComponentCount":scc.len(),"actualOriginalSourceOwnershipDerivation":evidence,"actualRootPrivateOriginalCallables":root_owned,"actualSourceModuleOwners":groups.iter().map(|g|json!({"module":g.name,"kind":g.kind,"publicNativeRoles":g.members,"allOwnedOriginalCallableDefinitions":g.owned})).collect::<Vec<_>>(),"actualNoOriginalReachableCallableDefinitionDuplicatedAcrossComponentOwners":true,"actualAllSourceGraphBoundariesDerivedFromOriginalDependencyStructure":true});
 Ok(Partition{groups,membership,root_owned,evidence})
}
