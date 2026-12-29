//! A correction's original clauses form a constrained assignment problem.
//! All independently admitted target alternatives remain source-qualified.
//! Never materialize the Cartesian product of correction targets; use a
//! distinct-prior matching constraint and source-role identity factors. A
//! missing or resource-deferred alternative cannot license a world revision.
use super::*;

pub(super) fn group_exact(rows:Vec<Value>)->Vec<Value>{
 let mut exact=BTreeMap::<String,Vec<Value>>::new();let mut other=BTreeMap::<String,Value>::new();
 for row in rows{
  let same=decode::<Atom>(&row["priorAtom"],"source correction prior").ok().zip(decode::<Atom>(&row["replacementAtom"],"source correction replacement").ok()).is_some_and(|(a,b)|a.opposite()==b);
  if same{exact.entry(json!([row["priorAtom"],row["replacementAtom"]]).to_string()).or_default().push(row);}
  else{other.entry(json!([row["priorFactId"],row["replacementAtom"]]).to_string()).or_insert(row);}
 }
 for (key,mut all) in exact{
  all.sort_by_key(|r|r["priorFactId"].as_str().unwrap_or("").to_owned());all.dedup_by(|a,b|a["priorFactId"]==b["priorFactId"]);
  // Co-retained identical owner propositions support the same exact world
  // claim in this current authorized knowledge scope. Revision removes all
  // those current supports while retaining their historical source receipts.
  let Some(mut representative)=all.iter().find(|r|super::automatic(r)).cloned().or_else(||all.first().cloned())else{continue;};
  if all.len()>1{
   representative["actualEquivalentOwnerPropositionTargets"]=json!(all);
   representative["actualEquivalentPropositionGroupRequiresAllTargets"]=json!(true);
  }
  other.insert(key,representative);
 }
 other.into_values().collect()
}
fn target_key(row:&Value)->String{row["priorAtom"].to_string()}
pub(super) fn row_id(row:&Value)->Result<String,String>{digest("control.source-pragmatic-correction-option",&json!([row["priorAtom"],row["replacementAtom"],row["priorFactId"],row["actualEquivalentOwnerPropositionTargets"]]))}
pub(super) fn expand(row:&Value)->Vec<Value>{row["actualEquivalentOwnerPropositionTargets"].as_array().cloned().unwrap_or_else(||vec![row.clone()])}
/// Preserve the original semantic role identities through an exact native
/// role permutation. Grammatical position on the target is not the identity
/// of the original participant, especially under reciprocal relations.
fn role_bindings(s:&Interaction,original:&Value,row:&Value)->Option<BTreeMap<String,Value>>{
 let a=decode::<Atom>(original,"original source correction factor").ok()?;let b=decode::<Atom>(&row["replacementAtom"],"native corrected role factor").ok()?;if a.arguments.len()!=b.arguments.len(){return None;}
 let mut positions=(0..a.arguments.len()).collect::<Vec<_>>();let path=&row["mappingPath"];
 if path.as_array().is_some_and(|p|!p.is_empty()){
  if !role_equivalence_learning::qualified_mapping_path_live(s,&a,&b,path){return None;}
  for edge in path.as_array()?{let permutation=edge["mapping"]["targetRoleFromSource"].as_array()?;if permutation.len()!=positions.len(){return None;}let next=permutation.iter().map(|i|positions.get(usize::try_from(i.as_u64()?).ok()?).copied()).collect::<Option<Vec<_>>>()?;if next.iter().copied().collect::<BTreeSet<_>>().len()!=positions.len(){return None;}positions=next;}
 }else if a!=b{
  let mapping=&row["sourceLexicalMapping"];if mapping["originalForeignAtom"]!=json!(a)&&mapping["actualOriginalForeignAtom"]!=json!(a){return None;}
  // Existing lexical/nominal proposal paths use independently witnessed
  // same-role orientation. They do not prove global entity equivalence,
  // but must preserve these exact source-to-target role operands.
  if a.predicate!=b.predicate&&mapping["predicateWitnesses"].as_array().is_none_or(Vec::is_empty)&&mapping["targetNativeRoleWitness"].is_null()&&mapping["actualReciprocalNativeRoleMapping"]!=true&&row["actualSourceClassConceptMapping"]!=true{return None;}
 }
 let mut map=BTreeMap::new();for(target,&source)in positions.iter().enumerate(){let v=a.arguments.get(source)?;let w=b.arguments.get(target)?;if !semantic::variables(v).is_empty(){return None;}
  // A class descriptor and an individual of the same spelling are not
  // interchangeable. Canonical source values, not translated spellings
  // or target grammatical positions, define the shared role factor.
  let kind=if a.predicate=="be"&&source==1{"concept"}else if v.is_number()||v.is_boolean()||v.is_null(){"literal"}else{"native-participant"};
  let key=json!([kind,v]).to_string();if map.get(&key).is_some_and(|prior|prior!=w){return None;}map.insert(key,w.clone());
 }Some(map)
}
fn selected_indices(plan:&Value)->Result<BTreeMap<usize,Value>,String>{
 let mut out=BTreeMap::new();for(k,v)in plan["selections"].as_object().into_iter().flatten(){let i=k.parse::<usize>().map_err(|_|"E_STATE: source correction selection index")?;let domain=plan["domains"].get(i).ok_or("E_STATE: source correction domain")?;let found=domain["candidates"].as_array().into_iter().flatten().find(|r|row_id(r).ok().as_deref()==v.as_str()).ok_or("E_STATE: source correction selected candidate absent")?;out.insert(i,found.clone());}Ok(out)
}
fn selected_roles(s:&Interaction,plan:&Value,selected:&BTreeMap<usize,Value>)->Option<(BTreeSet<String>,BTreeMap<String,Value>)>{
 let mut prior=BTreeSet::new();let mut roles=BTreeMap::new();
 for (i,row)in selected{if !prior.insert(target_key(row)){return None;}for(k,v)in role_bindings(s,&plan["domains"][*i]["originalAtom"],row)?{if roles.get(&k).is_some_and(|old|old!=&v){return None;}roles.insert(k,v);}}
 Some((prior,roles))
}
fn compatible(s:&Interaction,original:&Value,row:&Value,prior:&BTreeSet<String>,roles:&BTreeMap<String,Value>)->bool{
 !prior.contains(&target_key(row))&&role_bindings(s,original,row).is_some_and(|bindings|bindings.iter().all(|(k,v)|roles.get(k).is_none_or(|old|old==v)))
}
fn candidates<'a>(s:&Interaction,plan:&'a Value,selected:&BTreeMap<usize,Value>)->Option<BTreeMap<usize,Vec<&'a Value>>>{
 let (prior,roles)=selected_roles(s,plan,selected)?;let mut result=BTreeMap::new();
 for (i,d)in plan["domains"].as_array()?.iter().enumerate(){if selected.contains_key(&i)||d["independentAssertion"]==true{continue;}let rows=d["candidates"].as_array()?.iter().filter(|r|compatible(s,&d["originalAtom"],r,&prior,&roles)).collect::<Vec<_>>();result.insert(i,rows);}
 Some(result)
}
/// Augmenting paths prove feasibility of the exact distinct prior-target
/// constraint without enumerating all complete assignments. Source-role
/// consistency is checked independently under each selected factor. A
/// resource stop means unknown feasibility (keep competing candidates).
fn matching(domains:&BTreeMap<usize,Vec<&Value>>,work:&mut u64,c:&AtomicBool)->Result<Option<bool>,String>{
 let keys=domains.iter().map(|(i,rows)|(*i,rows.iter().map(|r|target_key(r)).collect::<BTreeSet<_>>())).collect::<BTreeMap<_,_>>();
 fn augment(i:usize,keys:&BTreeMap<usize,BTreeSet<String>>,owners:&mut BTreeMap<String,usize>,seen:&mut BTreeSet<String>,work:&mut u64,c:&AtomicBool)->Result<Option<bool>,String>{
  // Iterative augmenting paths keep stack use independent of clause count.
  let mut queue=std::collections::VecDeque::from([i]);let mut parents=BTreeMap::<usize,(usize,String)>::new();let mut visited=BTreeSet::from([i]);
  while let Some(clause)=queue.pop_front(){for k in &keys[&clause]{
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: correction target matching".into());}if *work==0{return Ok(None);}*work-=1;if !seen.insert(k.clone()){continue;}
   if let Some(owner)=owners.get(k).copied(){if visited.insert(owner){parents.insert(owner,(clause,k.clone()));queue.push_back(owner);}continue;}
   let mut cursor=clause;let mut target=k.clone();loop{owners.insert(target,cursor);let Some((parent,edge))=parents.get(&cursor).cloned()else{break;};cursor=parent;target=edge;}
   return Ok(Some(true));
  }}Ok(Some(false))
 }
 let mut owners=BTreeMap::new();let mut order=keys.keys().copied().collect::<Vec<_>>();order.sort_by_key(|i|keys[i].len());
 for i in order{match augment(i,&keys,&mut owners,&mut BTreeSet::new(),work,c)?{Some(true)=>{},v=>return Ok(v)}}
 Ok(Some(true))
}

/// A bipartite target matching is only a necessary condition. It cannot
/// see role assignments shared by several unselected clauses. Represent
/// each complete source-qualified option as a sparse factor instead.
#[derive(Clone)]
struct FactorOption<'a>{row:&'a Value,target:String,roles:BTreeMap<String,Value>}
fn factors<'a>(s:&Interaction,plan:&Value,domains:&BTreeMap<usize,Vec<&'a Value>>)->Option<BTreeMap<usize,Vec<FactorOption<'a>>>>{
 let mut result=BTreeMap::new();for(&i,rows)in domains{let original=&plan["domains"][i]["originalAtom"];let mut options=vec![];for row in rows{let Some(roles)=role_bindings(s,original,row)else{continue;};options.push(FactorOption{row:*row,target:target_key(row),roles});}if options.is_empty(){return None;}result.insert(i,options);}Some(result)
}
fn options_compatible(option:&FactorOption<'_>,used:&BTreeSet<String>,roles:&BTreeMap<String,Value>)->bool{!used.contains(&option.target)&&option.roles.iter().all(|(k,v)|roles.get(k).is_none_or(|old|old==v))}
fn forced_projection<'a>(options:&BTreeMap<usize,Vec<FactorOption<'a>>>,clause:usize,chosen:&FactorOption<'a>)->BTreeMap<usize,Vec<FactorOption<'a>>>{
 let used=BTreeSet::from([chosen.target.clone()]);options.iter().filter(|(i,_)|**i!=clause).map(|(&i,rows)|(i,rows.iter().filter(|r|options_compatible(r,&used,&chosen.roles)).cloned().collect())).collect()
}
fn find_component(parents:&mut [usize],mut i:usize)->usize{let mut root=i;while parents[root]!=root{root=parents[root];}while parents[i]!=i{let next=parents[i];parents[i]=root;i=next;}root}
fn connect_components(parents:&mut [usize],a:usize,b:usize){let a=find_component(parents,a);let b=find_component(parents,b);if a!=b{parents[b]=a;}}
/// Factor graph decomposition avoids product search across independent
/// parts of a large correction. Only actual shared prior targets or
/// canonical source-role identities connect the scopes.
fn components(options:&BTreeMap<usize,Vec<FactorOption<'_>>>,work:&mut u64,c:&AtomicBool)->Result<Option<Vec<Vec<usize>>>,String>{
 let ids=options.keys().copied().collect::<Vec<_>>();let mut parents=(0..ids.len()).collect::<Vec<_>>();let mut owners=BTreeMap::<String,usize>::new();
 for(index,id)in ids.iter().enumerate(){for row in &options[id]{if c.load(Ordering::Acquire){return Err("E_CANCELLED: joint source correction factors".into());}let cost=(row.roles.len()as u64).saturating_add(1);if *work<cost{*work=0;return Ok(None);}*work-=cost;
  for key in std::iter::once(format!("target:{}",row.target)).chain(row.roles.keys().map(|k|format!("role:{k}"))){if let Some(&prior)=owners.get(&key){connect_components(&mut parents,index,prior);}else{owners.insert(key,index);}}
 }}
 let mut groups=BTreeMap::<usize,Vec<usize>>::new();for(index,id)in ids.into_iter().enumerate(){groups.entry(find_component(&mut parents,index)).or_default().push(id);}Ok(Some(groups.into_values().collect()))
}
#[derive(Clone,Serialize)]
struct SearchNode{remaining:Vec<usize>,used:BTreeSet<String>,roles:BTreeMap<String,Value>}
fn node_extent(n:&SearchNode)->Result<u64,String>{Ok(crate::cognition::workspace::serialized_extent(n)?.saturating_mul(8).saturating_add(256))}
fn option_state_key(options:&BTreeMap<usize,Vec<FactorOption<'_>>>,ids:&[usize])->String{
 json!(ids.iter().map(|i|json!([i,options[i].iter().map(|o|json!([o.target,o.roles])).collect::<Vec<_>>()])).collect::<Vec<_>>()).to_string()
}
/// Exact finite constraint feasibility. MRV, forward checking, canonical
/// factor-state memoization and component decomposition replace greedy
/// selection. A physical grant stop returns unknown, never impossibility.
fn component_feasible(options:&BTreeMap<usize,Vec<FactorOption<'_>>>,ids:&[usize],work:&mut u64,memory:u64,c:&AtomicBool)->Result<Option<bool>,String>{
 let first=SearchNode{remaining:ids.to_vec(),used:BTreeSet::new(),roles:BTreeMap::new()};let mut resident=node_extent(&first)?;let mut stack=vec![(first,resident)];let mut visited=BTreeSet::<String>::new();let mut memo_bytes=0u64;
 while let Some((node,bytes))=stack.pop(){resident=resident.saturating_sub(bytes);if c.load(Ordering::Acquire){return Err("E_CANCELLED: exact multi-scope correction feasibility".into());}if *work==0{return Ok(None);}*work-=1;if node.remaining.is_empty(){return Ok(Some(true));}
  let key=json!([node.remaining,node.used,node.roles]).to_string();if !visited.insert(key.clone()){continue;}memo_bytes=memo_bytes.saturating_add(key.len()as u64*8+128);if resident.saturating_add(memo_bytes)>memory{return Ok(None);}
  let mut best:Option<(usize,Vec<&FactorOption<'_>>)>=None;let mut dead=false;
  for i in &node.remaining{let mut possible=vec![];for row in &options[i]{if *work==0{return Ok(None);}*work-=1;if options_compatible(row,&node.used,&node.roles){possible.push(row);}}
   if possible.is_empty(){dead=true;break;}if best.as_ref().is_none_or(|(j,rows)|(possible.len(),*i)<(rows.len(),*j)){best=Some((*i,possible));}
  }
  if dead{continue;}let Some((chosen,rows))=best else{return Ok(None);};
  for row in rows.into_iter().rev(){let mut next=node.clone();next.remaining.retain(|i|*i!=chosen);next.used.insert(row.target.clone());next.roles.extend(row.roles.iter().map(|(k,v)|(k.clone(),v.clone())));
   let size=node_extent(&next)?;if resident.saturating_add(memo_bytes).saturating_add(size)>memory{return Ok(None);}resident=resident.saturating_add(size);stack.push((next,size));
  }
 }Ok(Some(false))
}
fn globally_feasible(options:&BTreeMap<usize,Vec<FactorOption<'_>>>,work:&mut u64,memory:u64,memo:&mut BTreeMap<String,bool>,memo_bytes:&mut u64,c:&AtomicBool)->Result<Option<bool>,String>{
 if options.values().any(Vec::is_empty){return Ok(Some(false));}let Some(groups)=components(options,work,c)?else{return Ok(None);};
 for group in groups{let key=option_state_key(options,&group);if let Some(value)=memo.get(&key){if !*value{return Ok(Some(false));}continue;}
  let available=memory.saturating_sub(*memo_bytes);let Some(value)=component_feasible(options,&group,work,available,c)?else{return Ok(None);};let size=key.len()as u64*8+128;
  // Memo exhaustion discards the optimization, not any source option.
  if memo_bytes.saturating_add(size)<=memory/4{*memo_bytes=memo_bytes.saturating_add(size);memo.insert(key,value);}if !value{return Ok(Some(false));}
 }Ok(Some(true))
}
pub(super) struct Next{pub domains:BTreeMap<usize,Vec<Value>>,pub selected:BTreeMap<usize,Value>,pub resource_incomplete:bool,pub work_used:u64}
pub(super) fn next(s:&Interaction,plan:&mut Value,grant:&Value,c:&AtomicBool)->Result<Option<Next>,String>{
 let mut selected=selected_indices(plan)?;if selected.values().any(|r|!super::still_valid(s,r)){return Ok(None);}
 let total=grant["work"].as_u64().unwrap_or(0);let mut work=total;let mut incomplete=false;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/8;
 let memo_pin=digest("control.exact-correction-factor-domain", &json!([plan["originalSource"],plan["originalTextSha256"],plan["domains"],s.knowledge.revision,s.time,s.discourse["roleEquivalenceLearning"]]))?;
 let retained=&plan["actualCompletedJointFactorFeasibility"];let mut memo=if retained["actualSourceFactorDomainPin"]==memo_pin{decode::<BTreeMap<String,bool>>(&retained["actualExactCompletedComponentFeasibility"],"completed exact correction factor components").unwrap_or_default()}else{BTreeMap::new()};
 let mut memo_bytes=crate::cognition::workspace::serialized_extent(&memo)?.saturating_mul(8);if memo_bytes>memory/4{memo.clear();memo_bytes=0;}
 loop{
  let Some(mut domains)=candidates(s,plan,&selected)else{return Ok(None);};
  for rows in domains.values_mut(){rows.retain(|r|super::still_valid(s,r));if rows.is_empty(){return Ok(None);}}
  let Some(options)=factors(s,plan,&domains)else{return Ok(None);};
  match matching(&domains,&mut work,c)?{Some(false)=>return Ok(None),None=>incomplete=true,_=>{}}
  if !incomplete{match globally_feasible(&options,&mut work,memory,&mut memo,&mut memo_bytes,c)?{Some(false)=>return Ok(None),None=>incomplete=true,_=>{}}}
  if !incomplete{
   for (&i,rows)in &options{let mut retained=vec![];for row in rows{
    if incomplete{retained.push(row.row);continue;}let remaining=forced_projection(&options,i,row);
    match globally_feasible(&remaining,&mut work,memory,&mut memo,&mut memo_bytes,c)?{Some(false)=>{},Some(true)=>retained.push(row.row),None=>{incomplete=true;retained.push(row.row);}}
   }if retained.is_empty(){return Ok(None);}domains.insert(i,retained);}
  }
  // Automatically bind only a completely qualified forced choice. An
  // incomplete resource scan or a lexical/slot proposal awaits explicit
  // owner selection rather than lowering the proof standard.
  let forced=(!incomplete).then(||domains.iter().find_map(|(&i,rows)|if rows.len()==1&&super::automatic(&rows[0]){Some((i,(*rows[0]).clone()))}else{None})).flatten();
  if let Some((i,row))=forced{plan["selections"][i.to_string()]=json!(row_id(&row)?);selected.insert(i,row);continue;}
  let domains=domains.into_iter().map(|(i,rows)|(i,rows.into_iter().cloned().collect::<Vec<_>>())).collect();
  if incomplete{plan["actualCompletedJointFactorFeasibility"]=json!({"actualSourceFactorDomainPin":memo_pin,"actualExactCompletedComponentFeasibility":memo,"actualOnlyFullySolvedComponentsRetained":true,"actualNoCandidateExcludedByIncompleteSearch":true});}else{plan.as_object_mut().map(|m|m.remove("actualCompletedJointFactorFeasibility"));}
  return Ok(Some(Next{domains,selected,resource_incomplete:incomplete,work_used:total.saturating_sub(work)}));
 }
}
pub(super) fn select(plan:&mut Value,clause:usize,row:&Value)->Result<(),String>{plan["selections"][clause.to_string()]=json!(row_id(row)?);let list=plan["ownerConfirmedClauses"].as_array_mut().ok_or("E_STATE: correction owner choices")?;let v=json!(clause);if !list.contains(&v){list.push(v);}Ok(())}
pub(super) fn selected_targets(plan:&Value,next:&Next)->Vec<Value>{let mut out=vec![];for(i,row)in &next.selected{let confirmed=plan["ownerConfirmedClauses"].as_array().is_some_and(|a|a.iter().any(|v|v.as_u64()==Some(*i as u64)));for mut r in expand(row){if confirmed{r["actualOwnerConfirmedCorrectionChoice"]=json!(true);}out.push(r);}}out}
