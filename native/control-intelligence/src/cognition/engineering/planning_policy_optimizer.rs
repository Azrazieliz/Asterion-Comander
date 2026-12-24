//! Partial evaluation of an original guarded transition graph into a reusable
//! minimum-cost policy. Reverse priority relaxation derives a ranked action
//! strategy once; the emitted native program follows it from any initial state.
use super::*;use std::{cmp::Reverse,collections::BinaryHeap};
type Rank=(i64,usize);
pub(super) fn derive(spec:&Planning,independent:&BTreeMap<State,i64>,cancel:&AtomicBool)->Result<Option<(Value,Value)>,String>{
 // Preserve dynamic native planning for large finite graphs where embedding
 // the specialized policy would exceed conservative source/backend size.
 if spec.cardinality>256{return Ok(None);}
 let domain=states(spec);let mut incoming=BTreeMap::<State,Vec<(State,usize,i64)>>::new();
 for state in &domain{for(i,a)in spec.actions.iter().enumerate(){if let Some((next,cost))=transition(spec,state,a)?{incoming.entry(next).or_default().push((state.clone(),i,cost));}}}
 let mut rank=BTreeMap::<State,Rank>::new();let mut choice=BTreeMap::<State,(usize,State)>::new();let mut queue=BinaryHeap::<Reverse<(Rank,State)>>::new();
 for state in &domain{if spec.goal.eval(state)?{rank.insert(state.clone(),(0,0));queue.push(Reverse(((0,0),state.clone())));}}
 while let Some(Reverse((value,state)))=queue.pop(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: planning policy partial evaluation".into());}if rank.get(&state)!=Some(&value){continue;}
  for(prev,action,cost)in incoming.get(&state).into_iter().flatten(){let proposed=(value.0.checked_add(*cost).ok_or("E_NUMERIC: optimal policy cost")?,value.1+1);
   if rank.get(prev).is_none_or(|old|proposed<*old){rank.insert(prev.clone(),proposed);choice.insert(prev.clone(),(*action,state.clone()));queue.push(Reverse((proposed,prev.clone())));}
   else if rank.get(prev)==Some(&proposed)&&choice.get(prev).is_some_and(|(old,_)|action<old){choice.insert(prev.clone(),(*action,state.clone()));}
  }
 }
 // Independently establish exact cost for every finite source state using the
 // original Bellman-Ford oracle; verify every selected action decreases the
 // cost/hop rank and matches the original simultaneous transition semantics.
 let mut table=vec![];for state in domain{let actual=rank.get(&state);if actual.map(|v|v.0)!=independent.get(&state).copied(){return Ok(None);}
  let Some(&(cost,hops))=actual else{continue;};
  let (action,next)=if let Some((id,next))=choice.get(&state){let a=&spec.actions[*id];let Some((actual_next,price))=transition(spec,&state,a)?else{return Ok(None)};
   let Some(&(remaining,steps))=rank.get(next)else{return Ok(None)};if actual_next!=*next||price.checked_add(remaining)!=Some(cost)||steps+1!=hops||(remaining,steps)>=(cost,hops){return Ok(None);} (json!(a.name),json!(next))
  }else{if cost!=0||hops!=0||!spec.goal.eval(&state)?{return Ok(None);}(Value::Null,Value::Null)};
  table.push(json!({"state":state,"remainingCost":cost,"remainingSteps":hops,"action":action,"next":next}));
 }
 if serde_json::to_vec(&table).map_err(|e|e.to_string())?.len()>256*1024{return Ok(None);}
 let lookup=|target:Value|filter(v("policy"),"policy_entry",cmp("eq",g(v("policy_entry"),"state"),target));
 let initial=json!({"op":"input","path":"/problem/initial"});
 let start=rec(vec![("entry",v("entry")),("actions",c(json!([]))),("states",json!({"op":"array","items":[v("initial")]}))]);
 let current=g(v("walk"),"entry");let successor=g(current.clone(),"next");
 let body=letv("successor",successor,letv("following",at(lookup(v("successor")),0),rec(vec![("entry",v("following")),("actions",append(g(v("walk"),"actions"),g(current.clone(),"action"))),("states",append(g(v("walk"),"states"),v("successor")))])));
 let iter=json!({"op":"iterate","stateName":"walk","indexName":"ordinal","initial":start,"maximum":c(json!(spec.cardinality)),"condition":cmp("gt",g(current,"remainingSteps"),c(json!(0))),"body":body});
 let output=letv("done",iter,json!({"op":"assert","condition":g(v("done"),"complete"),"code":"E_PLANNING_POLICY_NOT_TERMINATED","value":rec(vec![("status",c(json!("planned"))),("cost",g(v("entry"),"remainingCost")),("actions",g(g(v("done"),"state"),"actions")),("states",g(g(v("done"),"state"),"states"))])}));
 let missing=c(json!({"status":"unreachable","cost":null,"actions":[],"states":[]}));
 let valid=letv("policy",c(json!(table)),letv("matches",lookup(v("initial")),iff(cmp("eq",len(v("matches")),c(json!(0))),missing,letv("entry",at(v("matches"),0),output))));
 let p=program(letv("initial",initial,iff(bounds(spec,v("initial")),valid,c(json!({"status":"invalid","cost":null,"actions":[],"states":[]})))),&BTreeMap::new());analysis::pure_closed(&p)?;
 Ok(Some((p,json!({"strategy":"partial-evaluated exact reusable minimum-cost planning policy","sourceStateCount":spec.cardinality,"reachablePolicyStates":rank.len(),"entireFiniteDomainCostIndependentlyMatched":true,"everyPolicyActionOriginalTransitionAndDecreasingRankProved":true,"zeroCostCyclesAvoidedByHopRank":true,"sourceAlgorithmProvided":false}))))
}
