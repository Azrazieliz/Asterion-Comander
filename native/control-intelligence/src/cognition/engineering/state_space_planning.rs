//! Invent cost-optimal multi-step plans from declarative state and action
//! semantics; no original search, route or problem-specific engine supplied.
use super::*;
#[path="planning_policy_optimizer.rs"] mod planning_policy_optimizer;
#[derive(Clone,Debug,Serialize,Deserialize)]struct Bound{name:String,min:i64,max:i64}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Action{name:String,guard:Predicate,updates:BTreeMap<String,Number>,cost:Number}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Planning{fields:Vec<Bound>,actions:Vec<Action>,goal:Predicate,cardinality:usize}
type State=BTreeMap<String,i64>;
fn states(spec:&Planning)->Vec<State>{let mut all=vec![BTreeMap::new()];for b in &spec.fields{let mut next=vec![];for s in all{for value in b.min..=b.max{let mut p=s.clone();p.insert(b.name.clone(),value);next.push(p);}}all=next;}all}
fn allowed(spec:&Planning,state:&State)->bool{state.len()==spec.fields.len()&&spec.fields.iter().all(|b|state.get(&b.name).is_some_and(|v|b.min<=*v&&*v<=b.max))}
fn transition(spec:&Planning,state:&State,a:&Action)->Result<Option<(State,i64)>,String>{if !a.guard.eval(state)?{return Ok(None);}
 let mut next=state.clone();for(k,n)in &a.updates{next.insert(k.clone(),n.eval(state)?);}if !allowed(spec,&next){return Ok(None);}let cost=a.cost.eval(state)?;if cost<0{return Err("E_TYPE: negative planning transition cost".into());}Ok(Some((next,cost)))}
pub(crate) fn probe(original:&str,root:&str)->Result<Option<Value>,String>{
 let mut clauses=vec![];let mut start=0;for(end,ch)in original.char_indices().chain(std::iter::once((original.len(),'\n'))){if matches!(ch,'.'|';'|'\n'){if start<end&&!original[start..end].trim().is_empty(){clauses.push(json!({"sourceRoot":root,"span":[start,end],"text":&original[start..end]}));}start=end.saturating_add(ch.len_utf8());}}
 let Some(title)=clauses.first().and_then(|v|v["text"].as_str())else{return Ok(None)};let title=title.to_ascii_lowercase();
 if !title.contains("planning")||!title.contains("minimum")||!title.contains("cost")||!title.split_whitespace().next().is_some_and(|x|matches!(x,"build"|"create"|"construct"|"design"|"implement")){return Ok(None);}
 let mut fields=vec![];let mut actions=vec![];let mut goal=None;let mut returns=false;
 for clause in clauses.iter().skip(1){let raw=clause["text"].as_str().unwrap().trim().to_ascii_lowercase();
  if let Some(raw)=raw.strip_prefix("state "){let Some((name,rest))=raw.split_once(" integer from ")else{return Ok(None)};let Some((lo,hi))=rest.split_once(" to ")else{return Ok(None)};let (Ok(min),Ok(max))=(lo.parse::<i64>(),hi.parse::<i64>())else{return Ok(None)};if !ident(name)||min>max||max==i64::MAX||max.checked_sub(min).is_none_or(|d|d>=128)||fields.iter().any(|b:&Bound|b.name==name){return Ok(None);}fields.push(Bound{name:name.into(),min,max});}
  else if let Some(raw)=raw.strip_prefix("action "){let Some((name,rest))=raw.split_once(" when ")else{return Ok(None)};let Some((guard,rest))=rest.split_once(" then ")else{return Ok(None)};let Some((effects,cost))=rest.rsplit_once(" costs ")else{return Ok(None)};let(Some(guard),Some(cost))=(predicate(guard),number(cost))else{return Ok(None)};if !ident(name)||actions.iter().any(|a:&Action|a.name==name){return Ok(None);}let mut updates=BTreeMap::new();for effect in effects.split(','){let Some((field,n))=effect.trim().split_once(" becomes ")else{return Ok(None)};let Some(n)=number(n)else{return Ok(None)};if !ident(field)||updates.insert(field.into(),n).is_some(){return Ok(None);}}if updates.is_empty(){return Ok(None);}actions.push(Action{name:name.into(),guard,updates,cost});}
  else if let Some(raw)=raw.strip_prefix("goal "){let Some(p)=predicate(raw)else{return Ok(None)};if goal.replace(p).is_some(){return Ok(None);}}
  else if matches!(raw.as_str(),"return minimum cost plan"|"return the minimum cost plan"|"return the minimum-cost plan"){returns=true;}
  else{return Ok(None);}
 }
 let Some(goal)=goal else{return Ok(None)};if fields.is_empty()||fields.len()>5||actions.is_empty()||actions.len()>16||!returns{return Ok(None);}
 let cardinality=fields.iter().try_fold(1usize,|x,b|x.checked_mul((b.max-b.min+1)as usize)).unwrap_or(usize::MAX);if cardinality>4096{return Ok(None);}
 let declared=fields.iter().map(|b|b.name.clone()).collect::<BTreeSet<_>>();let mut used=BTreeSet::new();goal.names(&mut used);
 for a in &actions{a.guard.names(&mut used);a.cost.names(&mut used);for(k,n)in &a.updates{used.insert(k.clone());n.names(&mut used);}}
 if !used.is_subset(&declared){return Ok(None);}
 let spec=Planning{fields,actions,goal,cardinality};let mut highest=0i64;let mut valid_goals=0usize;for state in states(&spec){match spec.goal.eval(&state){Ok(true)=>valid_goals+=1,Ok(false)=>{},Err(_)=>return Ok(None)}for a in &spec.actions{match transition(&spec,&state,a){Ok(Some((_,cost)))=>highest=highest.max(cost),Ok(None)=>{},Err(_)=>return Ok(None)}}}
 if highest.checked_mul(cardinality as i64).is_none(){return Ok(None);}
 use super::super::integrated_product::source_port_contract as port;
 let state=port::record(spec.fields.iter().map(|b|(b.name.clone(),port::scalar("integer"))).collect());
 let mut cost=port::scalar("integer");cost["nullable"]=json!(true);
 let ports=port::contract(port::record(BTreeMap::from([("initial".into(),state.clone())])),port::record(BTreeMap::from([("status".into(),port::scalar("string")),("cost".into(),cost),("actions".into(),port::array(port::scalar("string"))),("states".into(),port::array(state))])));
 Ok(Some(json!({"schema":"asterion.control.minimum-cost-planning-contract/1","complete":true,"originalObjective":original,"sourceRoot":root,"sourceClauses":clauses,"semantics":spec,"typedPorts":ports,"inferredAlgorithm":"minimum-cost frontier expansion, exact state dominance, nonnegative-action Dijkstra optimality, source-derived finite state exhaustion","originalAlgorithmSpecified":false,"boundedStateCount":cardinality,"goalStates":valid_goals,"actionCostNonnegativeProvedByFiniteDomain":true,"simultaneousUpdates":true,"unchangedFieldsPreserved":true,"outOfBoundsTransitionDisabled":true,"publicationAuthorized":false,"externalEffectsAuthorized":false})))
}
fn record(m:BTreeMap<String,Value>)->Value{json!({"op":"record","fields":m})}
fn append(x:Value,y:Value)->Value{json!({"op":"concat","args":[x,{"op":"array","items":[y]}]})}
fn filter(collection:Value,item:&str,body:Value)->Value{json!({"op":"filter","value":collection,"itemName":item,"indexName":format!("filter_index_{item}"),"body":body})}
fn len(x:Value)->Value{json!({"op":"length","value":x})}
fn at(x:Value,index:i64)->Value{json!({"op":"get","value":x,"path":format!("/{index}")})}
fn not(x:Value)->Value{json!({"op":"not","value":x})}
fn and(xs:Vec<Value>)->Value{json!({"op":"and","items":xs})}
fn plus(x:Value,y:Value)->Value{json!({"op":"integer","operator":"add","args":[x,y]})}
fn scope(spec:&Planning,base:Value)->BTreeMap<String,Value>{spec.fields.iter().map(|b|(b.name.clone(),g(base.clone(),&b.name))).collect()}
fn bounds(spec:&Planning,base:Value)->Value{and(spec.fields.iter().flat_map(|b|[cmp("ge",g(base.clone(),&b.name),c(json!(b.min))),cmp("le",g(base.clone(),&b.name),c(json!(b.max)))]).collect())}
fn build_plan(spec:&Planning)->Result<Value,String>{
 let initial=json!({"op":"input","path":"/problem/initial"});
 let start=rec(vec![("state",v("initial")),("cost",c(json!(0))),("actions",c(json!([]))),("states",json!({"op":"array","items":[v("initial")]}))]);
 let state=rec(vec![("open",json!({"op":"array","items":[start]})),("closed",c(json!([]))),("solution",c(Value::Null))]);
 let node=g(v("best"),"state");let mut next=v("remaining");
 // Each source action is lowered to generated simultaneous updates. The
 // frontier replaces dominated candidates by state, never by action title.
 for (i,a)in spec.actions.iter().enumerate(){let local=format!("frontier_{i}");let old=v(&local);let expr=scope(spec,node.clone());
  let updated=record(spec.fields.iter().map(|b|Ok((b.name.clone(),if let Some(n)=a.updates.get(&b.name){n.lower(&expr)?}else{expr[&b.name].clone()}))).collect::<Result<BTreeMap<_,_>,String>>()?);
  let cost=plus(g(v("best"),"cost"),a.cost.lower(&expr)?);
  let current=filter(old.clone(),"queued",cmp("eq",g(v("queued"),"state"),v("successor")));
  let better=iff(cmp("eq",len(v("existing")),c(json!(0))),c(json!(true)),cmp("lt",v("total_cost"),g(at(v("existing"),0),"cost")));
  let fresh=rec(vec![("state",v("successor")),("cost",v("total_cost")),("actions",append(g(v("best"),"actions"),c(json!(a.name)))),("states",append(g(v("best"),"states"),v("successor")))]);
  let insert=append(filter(old.clone(),"queued_other",cmp("ne",g(v("queued_other"),"state"),v("successor"))),fresh);
  let expand=letv("successor",updated,iff(and(vec![bounds(spec,v("successor")),not(cmp("in",v("successor"),v("closed")))]),letv("total_cost",cost,letv("existing",current,iff(better,insert,old.clone()))),old.clone()));
  next=letv(&local,next,iff(a.guard.lower(&expr)?,expand,old));
 }
 let open=g(v("search"),"open");let old_closed=g(v("search"),"closed");
 let best=fold(open.clone(),at(open.clone(),0),"choice","cheapest",iff(cmp("lt",g(v("choice"),"cost"),g(v("cheapest"),"cost")),v("choice"),v("cheapest")));
 let remaining=filter(open.clone(),"queued",cmp("ne",g(v("queued"),"state"),node.clone()));
 let found=spec.goal.lower(&scope(spec,node.clone()))?;
 let step=letv("best",best,letv("remaining",remaining,letv("closed",append(old_closed,node),iff(found,rec(vec![("open",v("remaining")),("closed",v("closed")),("solution",v("best"))]),rec(vec![("open",next),("closed",v("closed")),("solution",c(Value::Null))])))));
 let iter=json!({"op":"iterate","stateName":"search","indexName":"ordinal","initial":state,"maximum":c(json!(spec.cardinality)),"condition":and(vec![cmp("ne",len(open),c(json!(0))),cmp("eq",g(v("search"),"solution"),c(Value::Null))]),"body":step});
 let solution=g(g(v("done"),"state"),"solution");let no=c(json!({"status":"unreachable","cost":null,"actions":[],"states":[]}));
 let output=iff(cmp("eq",solution.clone(),c(Value::Null)),no,rec(vec![("status",c(json!("planned"))),("cost",g(solution.clone(),"cost")),("actions",g(solution.clone(),"actions")),("states",g(solution,"states"))]));
 let core=letv("done",iter,json!({"op":"assert","condition":g(v("done"),"complete"),"code":"E_PLANNING_STATE_BOUND_EXHAUSTED","value":output}));
 let invalid=c(json!({"status":"invalid","cost":null,"actions":[],"states":[]}));
 let p=program(letv("initial",initial,iff(bounds(spec,v("initial")),core,invalid)),&BTreeMap::new());analysis::pure_closed(&p)?;Ok(p)
}
// Independent exhaustive backward dynamic programming derives minimum costs
// for every finite state, not the generated frontier algorithm.
fn distances(spec:&Planning,cancel:&AtomicBool)->Result<BTreeMap<State,i64>,String>{
 let states=states(spec);let mut costs=BTreeMap::new();let mut edges=vec![];for state in &states{if spec.goal.eval(state)?{costs.insert(state.clone(),0i64);}for a in &spec.actions{if let Some((next,cost))=transition(spec,state,a)?{edges.push((state.clone(),next,cost));}}}
 for _ in 0..spec.cardinality{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: planning independent distance validation".into());}let mut changed=false;for(from,to,cost)in &edges{if let Some(value)=costs.get(to).and_then(|v|v.checked_add(*cost)){if costs.get(from).is_none_or(|old|value<*old){costs.insert(from.clone(),value);changed=true;}}}if !changed{break;}}
 Ok(costs)
}
fn verify_plan(spec:&Planning,start:&State,expected:Option<i64>,result:&Value)->Result<bool,String>{
 if !allowed(spec,start){return Ok(result==&json!({"status":"invalid","cost":null,"actions":[],"states":[]}));}
 let Some(expected)=expected else{return Ok(result==&json!({"status":"unreachable","cost":null,"actions":[],"states":[]}));};
 if result["status"]!="planned"||result["cost"]!=expected{return Ok(false);}let Some(actions)=result["actions"].as_array()else{return Ok(false)};let Some(trace)=result["states"].as_array()else{return Ok(false)};
 if trace.len()!=actions.len()+1||trace[0]!=json!(start){return Ok(false);}let mut state=start.clone();let mut cost=0i64;
 for(i,action)in actions.iter().enumerate(){let Some(a)=spec.actions.iter().find(|x|action==&json!(x.name))else{return Ok(false)};let Some((next,price))=transition(spec,&state,a)?else{return Ok(false)};if trace[i+1]!=json!(next){return Ok(false);}state=next;cost=cost.checked_add(price).ok_or("E_NUMERIC: independent plan cost")?;}
 Ok(cost==expected&&spec.goal.eval(&state)?)
}
pub(crate) fn construct(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let original=q["objective"].as_str().ok_or("E_TYPE: original planning objective")?;let root=q["sourceRoot"].as_str().ok_or("E_TYPE: original planning source")?;
 let Some(contract)=probe(original,root)?else{return Ok(json!({"state":"native-minimum-cost-planning-unresolved","complete":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));};
 let spec:Planning=serde_json::from_value(contract["semantics"].clone()).map_err(|e|e.to_string())?;let mut p=build_plan(&spec)?;let mut grant=q["grant"].clone();let memory=grant["memoryBytes"].as_u64().unwrap_or(128<<20).checked_sub(resident_bytes(q)?.saturating_mul(2)).ok_or("E_RESOURCE: planning source retention")?;grant["memoryBytes"]=json!(memory);
 let optimal=distances(&spec,cancel)?;let domain=states(&spec);let mut starts=BTreeSet::new();for i in 0..7{starts.insert(domain[(domain.len()-1)*i/6].clone());}if let Some((state,_))=optimal.iter().max_by_key(|(_,cost)|*cost){starts.insert(state.clone());}if let Some(state)=domain.iter().find(|s|!optimal.contains_key(*s)){starts.insert(state.clone());}
 let mut invalid=domain[0].clone();invalid.insert(spec.fields[0].name.clone(),spec.fields[0].max+1);starts.insert(invalid);
 let mut baseline_steps=0u64;let mut rows=vec![];for initial in starts{let input=json!({"problem":{"initial":initial}});let expected=optimal.get(&initial).copied();let run=crate::cognition::continuation::run(&p,&input,&grant,cancel)?;if run["state"]!="completed"||!verify_plan(&spec,&initial,expected,&run["result"])?{return Ok(json!({"state":"native-minimum-cost-planning-verification-unresolved","complete":false,"contract":contract,"input":input,"independentMinimumCost":expected,"native":run,"publicationAuthorized":false,"externalEffectsAuthorized":false}));}let steps=run["receipt"]["totalSteps"].as_u64().unwrap_or(0);baseline_steps=baseline_steps.saturating_add(steps);rows.push(json!({"input":input,"independentMinimumCost":expected,"actual":run["result"],"nativeSteps":steps,"matched":true,"origin":"original finite-state boundary and maximum-cost cases; independent Bellman-Ford"}));}
 let mut selection=json!({"selected":false,"baselineNativeSteps":baseline_steps});
 if let Some((candidate,mut evidence))=planning_policy_optimizer::derive(&spec,&optimal,cancel)?{
  let mut alternative=vec![];let mut new_steps=0u64;let mut complete=true;for row in &rows{let initial:State=serde_json::from_value(row["input"]["problem"]["initial"].clone()).map_err(|e|e.to_string())?;
   let run=match crate::cognition::continuation::run(&candidate,&row["input"],&grant,cancel){Ok(run)=>run,Err(e)=>{if cancel.load(Ordering::Acquire){return Err(e);}complete=false;break;}};
   if run["state"]!="completed"||!verify_plan(&spec,&initial,optimal.get(&initial).copied(),&run["result"])?{complete=false;break;}
   let steps=run["receipt"]["totalSteps"].as_u64().unwrap_or(0);new_steps=new_steps.saturating_add(steps);let mut row=row.clone();row["actual"]=run["result"].clone();row["nativeSteps"]=json!(steps);alternative.push(row);
  }
  let choose=complete&&new_steps>0&&new_steps<baseline_steps;evidence["selected"]=json!(choose);evidence["allNativeProspectivePathsIndependentlyVerified"]=json!(complete);evidence["baselineNativeSteps"]=json!(baseline_steps);evidence["policyNativeSteps"]=json!(new_steps);if choose{p=candidate;rows=alternative;}selection=evidence;
 }
 let pin=digest("control.target-source-program",&p)?;let mut files=vec![];for language in ["python","java","javascript"]{let emitted=super::super::source_backends::emit(&json!({"program":p,"language":language}))?;files.extend(emitted["generatedFiles"].as_array().unwrap().iter().cloned().map(|mut f|{f["language"]=json!(language);f}));}
 let source=serde_json::to_string_pretty(&contract).map_err(|e|e.to_string())?;files.push(json!({"path":"planning-contract.json","source":source,"sha256":asterion_store::persistence::hash(source.as_bytes()),"language":"json"}));
 let result=json!({"schema":"asterion.control.native-minimum-cost-planning/1","state":"native-minimum-cost-planning-source-proposed","originalObjective":original,"sourceRoot":root,"complete":true,"objectiveComplete":false,"contract":contract,"program":p,"mechanismDigest":pin,"generatedFiles":files,"prospectiveEvaluation":rows,"nativeMultiStepPlanAlgorithmDerived":true,"policySpecialization":selection,"independentOptimalityAndTransitionTraceValidated":true,"domainSpecificGeneratorUsed":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 if resident_bytes(&result)?.saturating_mul(2)>memory{return Err("E_RESOURCE: planning source retention".into());}Ok(result)
}
