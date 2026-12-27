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
fn role_bindings(original:&Value,row:&Value)->Option<BTreeMap<String,Value>>{
 let a=decode::<Atom>(original,"original source correction factor").ok()?;let b=decode::<Atom>(&row["replacementAtom"],"native corrected role factor").ok()?;if a.arguments.len()!=b.arguments.len(){return None;}
 let mut map=BTreeMap::new();for(v,w)in a.arguments.iter().zip(&b.arguments){if !semantic::variables(v).is_empty(){return None;}let key=v.to_string();if map.get(&key).is_some_and(|prior|prior!=w){return None;}map.insert(key,w.clone());}Some(map)
}
fn selected_indices(plan:&Value)->Result<BTreeMap<usize,Value>,String>{
 let mut out=BTreeMap::new();for(k,v)in plan["selections"].as_object().into_iter().flatten(){let i=k.parse::<usize>().map_err(|_|"E_STATE: source correction selection index")?;let domain=plan["domains"].get(i).ok_or("E_STATE: source correction domain")?;let found=domain["candidates"].as_array().into_iter().flatten().find(|r|row_id(r).ok().as_deref()==v.as_str()).ok_or("E_STATE: source correction selected candidate absent")?;out.insert(i,found.clone());}Ok(out)
}
fn selected_roles(plan:&Value,selected:&BTreeMap<usize,Value>)->Option<(BTreeSet<String>,BTreeMap<String,Value>)>{
 let mut prior=BTreeSet::new();let mut roles=BTreeMap::new();
 for (i,row)in selected{if !prior.insert(target_key(row)){return None;}for(k,v)in role_bindings(&plan["domains"][*i]["originalAtom"],row)?{if roles.get(&k).is_some_and(|old|old!=&v){return None;}roles.insert(k,v);}}
 Some((prior,roles))
}
fn compatible(original:&Value,row:&Value,prior:&BTreeSet<String>,roles:&BTreeMap<String,Value>)->bool{
 !prior.contains(&target_key(row))&&role_bindings(original,row).is_some_and(|bindings|bindings.iter().all(|(k,v)|roles.get(k).is_none_or(|old|old==v)))
}
fn candidates<'a>(plan:&'a Value,selected:&BTreeMap<usize,Value>)->Option<BTreeMap<usize,Vec<&'a Value>>>{
 let (prior,roles)=selected_roles(plan,selected)?;let mut result=BTreeMap::new();
 for (i,d)in plan["domains"].as_array()?.iter().enumerate(){if selected.contains_key(&i)||d["independentAssertion"]==true{continue;}let rows=d["candidates"].as_array()?.iter().filter(|r|compatible(&d["originalAtom"],r,&prior,&roles)).collect::<Vec<_>>();result.insert(i,rows);}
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
pub(super) struct Next{pub domains:BTreeMap<usize,Vec<Value>>,pub selected:BTreeMap<usize,Value>,pub resource_incomplete:bool,pub work_used:u64}
pub(super) fn next(s:&Interaction,plan:&mut Value,grant:&Value,c:&AtomicBool)->Result<Option<Next>,String>{
 let mut selected=selected_indices(plan)?;if selected.values().any(|r|!super::still_valid(s,r)){return Ok(None);}
 let total=grant["work"].as_u64().unwrap_or(0);let mut work=total;let mut incomplete=false;
 loop{
  let Some(mut domains)=candidates(plan,&selected)else{return Ok(None);};
  for rows in domains.values_mut(){rows.retain(|r|super::still_valid(s,r));if rows.is_empty(){return Ok(None);}}
  match matching(&domains,&mut work,c)?{Some(false)=>return Ok(None),None=>incomplete=true,_=>{}}
  if !incomplete{
   for (&i,rows)in domains.clone().iter(){let mut retained=vec![];for row in rows{
    let mut trial=selected.clone();trial.insert(i,(**row).clone());let Some(mut remaining)=candidates(plan,&trial)else{continue;};for v in remaining.values_mut(){v.retain(|r|super::still_valid(s,r));}
    match matching(&remaining,&mut work,c)?{Some(false)=>{},Some(true)=>retained.push(*row),None=>{incomplete=true;retained.push(*row);}}
   }if retained.is_empty(){return Ok(None);}domains.insert(i,retained);}
  }
  // Automatically bind only a completely qualified forced choice. An
  // incomplete resource scan or a lexical/slot proposal awaits explicit
  // owner selection rather than lowering the proof standard.
  let forced=(!incomplete).then(||domains.iter().find_map(|(&i,rows)|if rows.len()==1&&super::automatic(&rows[0]){Some((i,(*rows[0]).clone()))}else{None})).flatten();
  if let Some((i,row))=forced{plan["selections"][i.to_string()]=json!(row_id(&row)?);selected.insert(i,row);continue;}
  let domains=domains.into_iter().map(|(i,rows)|(i,rows.into_iter().cloned().collect::<Vec<_>>())).collect();return Ok(Some(Next{domains,selected,resource_incomplete:incomplete,work_used:total.saturating_sub(work)}));
 }
}
pub(super) fn select(plan:&mut Value,clause:usize,row:&Value)->Result<(),String>{plan["selections"][clause.to_string()]=json!(row_id(row)?);let list=plan["ownerConfirmedClauses"].as_array_mut().ok_or("E_STATE: correction owner choices")?;let v=json!(clause);if !list.contains(&v){list.push(v);}Ok(())}
pub(super) fn selected_targets(plan:&Value,next:&Next)->Vec<Value>{let mut out=vec![];for(i,row)in &next.selected{let confirmed=plan["ownerConfirmedClauses"].as_array().is_some_and(|a|a.iter().any(|v|v.as_u64()==Some(*i as u64)));for mut r in expand(row){if confirmed{r["actualOwnerConfirmedCorrectionChoice"]=json!(true);}out.push(r);}}out}
