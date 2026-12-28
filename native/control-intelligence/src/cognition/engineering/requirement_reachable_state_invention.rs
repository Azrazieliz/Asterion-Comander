//! Independently derive a state-space search procedure from an original
//! reachable-state or route objective and actual typed successor/guard/goal
//! source mechanisms. The state graph is implicit and discovered during
//! execution; no fixture graph, route or recurrence is provided to a
//! domain-specific application generator. Worklist policy follows the
//! original objective (reachability/shortest step/minimum nonnegative cost).
use super::*;
#[path="repository_reachable_feature_invention.rs"] mod repository_feature;
use super::super::finite_domain_program_synthesis as ir;
use ir::{c as val,v,g,at,int,cmp,iff,arr,call,bind,fold,map,filter,len,range};
type R<T>=Result<T,String>;type Fields=BTreeMap<String,Value>;
#[derive(Clone,Copy,Debug,Eq,PartialEq)]enum Policy{Reachable,Shortest,MinimumCost}
#[derive(Clone)]struct SourceRole{index:usize,state:String}
#[derive(Clone)]struct Spec{policy:Policy,successor:SourceRole,guard:Option<SourceRole>,goal:Option<SourceRole>,goal_equality:bool,state_shape:Value,edge_state:Option<String>,edge_cost:Option<String>,edge_action:Option<String>,cost_real:bool,identity_real:bool,identity_field:Option<String>,context:Fields,start_name:String,target_name:Option<String>,include_start:bool}
fn record(f:Fields)->Value{json!({"kind":"record","fields":f,"additional":false})}
fn record_expr(f:BTreeMap<String,Value>)->Value{json!({"op":"record","fields":f})}
fn rec(f:Vec<(&str,Value)>)->Value{json!({"op":"record","fields":f.into_iter().collect::<BTreeMap<_,_>>()})}
fn array(t:Value)->Value{json!({"kind":"array","items":t})}
fn integer()->Value{json!({"kind":"integer"})}
fn boolean()->Value{json!({"kind":"boolean"})}
fn nullable(t:Value)->Value{json!({"kind":"union","options":[t,{"kind":"null"}]})}
fn equal(a:Value,z:Value)->Value{cmp("in",a,arr(vec![z]))}
fn not(a:Value)->Value{iff(a,val(json!(false)),val(json!(true)))}
fn cat(f:Vec<Value>)->Value{json!({"op":"concat","args":f})}
fn check(condition:Value,value:Value,code:&str)->Value{json!({"op":"assert","condition":condition,"value":value,"code":code})}
fn shape_compatible(a:&Value,z:&Value)->bool{control_source_compiler::value_projection::implies(a,z).unwrap_or(false)}
fn concrete(s:&Value,d:usize)->bool{
 if d>16{return false;}match s["kind"].as_str(){Some("record")=>s["fields"].as_object().is_some_and(|f|f.iter().all(|(k,t)|!source_projection::record_field_optional(s,k)&&concrete(t,d+1))),Some("array")=>concrete(&s["items"],d+1),Some("integer"|"unsignedInteger"|"number"|"string"|"boolean"|"null")=>true,_=>false}
}
fn args(port:&source_port_inventory::Port)->Option<&serde_json::Map<String,Value>>{let s=&port.signature["inputProjection"]["shape"];let f=s["fields"].as_object()?;if s["kind"]!="record"||f.keys().any(|k|source_projection::record_field_optional(s,k))||f.values().any(|t|!concrete(t,0)){return None;}Some(f)}
fn out(port:&source_port_inventory::Port)->&Value{&port.signature["returnProjection"]["shape"]}
fn symbol(port:&source_port_inventory::Port)->&str{port.declaration.entry["symbol"].as_str().unwrap_or("")}
fn exact_anchor(symbol:&str,objective:&str)->bool{
 let wanted=words(symbol);let actual=words(objective);!wanted.is_empty()&&wanted.is_subset(&actual)
}
fn named_role(objective:&str,markers:&[&str])->Option<String>{
 let raw=objective.to_ascii_lowercase();for prefix in markers{if let Some(i)=raw.find(prefix){let start=i+prefix.len();let token=raw[start..].split(|c:char|!c.is_alphanumeric()&&c!='_').find(|s|!s.is_empty())?;if !matches!(token,"the"|"a"|"an"|"all"|"any"|"using"|"from"|"to"|"with"){return Some(token.into());}}}None
}
fn explicit_role(objective:&str,role:&str)->bool{
 let lower=objective.to_ascii_lowercase();[format!("state parameter {role}"),format!("state role {role}"),format!("node parameter {role}"),format!("current {role}")].iter().any(|s|lower.contains(s))
}
fn successor_roles(objective:&str,catalog:&[Owned],policy:Policy)->Vec<(SourceRole,Value,Option<String>,Option<String>,Option<String>)>{
 let lower=objective.to_ascii_lowercase();let mut result=vec![];
 for(i,o)in catalog.iter().enumerate(){let p=&o.port;if !exact_anchor(symbol(p),objective)||analysis::pure_closed(&p.program).is_err(){continue;}let Some(fields)=args(p)else{continue;};if out(p)["kind"]!="array"{continue;}let item=&out(p)["items"];if !concrete(item,0){continue;}
  for(k,t)in fields{
   if shape_compatible(item,t)&&policy!=Policy::MinimumCost{result.push((SourceRole{index:i,state:k.clone()},t.clone(),None,None,None));}
   if item["kind"]=="record"{let Some(edge_fields)=item["fields"].as_object()else{continue;};for(s,edge_state)in edge_fields{
    if !shape_compatible(edge_state,t){continue;}
    let costs=edge_fields.iter().filter(|(k,t)|t["kind"]=="integer"||t["kind"]=="unsignedInteger"||t["kind"]=="number").filter(|(k,_)|lower.contains(&format!("cost field {}",k.to_ascii_lowercase()))||k.as_str()=="cost"&&lower.contains("cost")).map(|(k,_)|k.clone()).collect::<Vec<_>>();
    let cost=if policy==Policy::MinimumCost{let [cost]=costs.as_slice()else{continue;};if cost==s{continue;}Some(cost.clone())}else{None};
    let actions=edge_fields.keys().filter(|x|*x!=s&&cost.as_ref()!=Some(*x)).filter(|x|lower.contains(&format!("action field {}",x.to_ascii_lowercase()))||x.as_str()=="action"&&lower.contains("action")).cloned().collect::<Vec<_>>();
    let action=if let [a]=actions.as_slice(){Some(a.clone())}else if actions.is_empty(){None}else{continue;};
    result.push((SourceRole{index:i,state:k.clone()},t.clone(),Some(s.clone()),cost,action));
   }}
  }
 }
 if result.iter().any(|r|explicit_role(objective,&r.0.state)){result.retain(|r|explicit_role(objective,&r.0.state));}
 if let Some(field)=named_role(objective,&["successor state field ","next state field ","state field "]){if result.iter().any(|r|r.2.as_deref()==Some(&field)){result.retain(|r|r.2.as_deref()==Some(&field));}}
 result
}
fn boolean_roles(text:&str,catalog:&[Owned],state:&Value)->Vec<SourceRole>{
 let mut rows=vec![];for(i,o)in catalog.iter().enumerate(){let p=&o.port;if out(p)["kind"]!="boolean"||!exact_anchor(symbol(p),text)||analysis::pure_closed(&p.program).is_err(){continue;}let Some(f)=args(p)else{continue;};for(k,t)in f{if shape_compatible(state,t){rows.push(SourceRole{index:i,state:k.clone()});}}}
 if rows.iter().any(|r|explicit_role(text,&r.state)){rows.retain(|r|explicit_role(text,&r.state));}rows
}
fn section<'a>(objective:&'a str,markers:&[&str])->Option<&'a str>{
 let lower=objective.to_ascii_lowercase();let (a,z)=markers.iter().filter_map(|m|lower.find(m).map(|i|(i,i+m.len()))).min_by_key(|r|r.0)?;
 let end=lower[z..].find(|c:char|matches!(c,';'|'.'|',')).map_or(objective.len(),|i|z+i);
 objective.get(a..end)
}
fn derive(objective:&str,catalog:&[Owned])->R<Spec>{
 let lower=objective.to_ascii_lowercase();let policy=if ["minimum cost","least cost","lowest total cost","cheapest path"].iter().any(|w|lower.contains(*w)){Policy::MinimumCost}else if lower.contains("shortest path")||lower.contains("fewest steps"){Policy::Shortest}else{Policy::Reachable};
 let choices=successor_roles(objective,catalog,policy);let [(successor,state_shape,edge_state,edge_cost,edge_action)]=choices.as_slice()else{return Err(format!("Original successor/state/edge roles have {} actual typed alternatives",choices.len()));};
 let goal_section=section(objective,&["until ","goal predicate ","goal condition ","goal is "]);
 let guard_section=section(objective,&["only if ","where ","provided that ","allowed by ","subject to "]);
 let goal_candidates=goal_section.map_or_else(Vec::new,|s|boolean_roles(s,catalog,state_shape));
 let guard_candidates=guard_section.map_or_else(Vec::new,|s|boolean_roles(s,catalog,state_shape));
 let goal=match goal_candidates.as_slice(){[]=>None,[g]=>Some(g.clone()),_=>return Err("Competing actual original goal predicate roles".into())};
 let guard=match guard_candidates.as_slice(){[]=>None,[g]=>Some(g.clone()),_=>return Err("Competing actual original admissibility predicate roles".into())};
 if goal_section.is_some()&&goal.is_none(){return Err("Original goal predicate has no actual Boolean source mechanism".into());}
 if guard_section.is_some()&&guard.is_none(){return Err("Original state admissibility predicate has no actual Boolean source mechanism".into());}
 if goal.as_ref().zip(guard.as_ref()).is_some_and(|(a,z)|a.index==z.index){return Err("Original goal and admissibility predicates were not distinguished".into());}
 let goal_equality=goal.is_none()&&(policy!=Policy::Reachable||lower.contains("path to")||lower.contains("reach the goal")||lower.contains("reach the target"));
 let start_name=named_role(objective,&["starting from ","starting at ","from ","start at "]).filter(|n|!matches!(n.as_str(),"initial"|"source"|"starting")).unwrap_or_else(||"start".into());
 let target_name=if goal_equality{Some(named_role(objective,&["path to ","to ","target state "]).filter(|n|n!=&start_name&&!matches!(n.as_str(),"using"|"reach"|"find"|"goal"|"target")).unwrap_or_else(||"goal".into()))}else{None};
 if ["context","workLimit","checkpoint"].contains(&start_name.as_str())||target_name.as_ref().is_some_and(|x|["context","workLimit","checkpoint"].contains(&x.as_str())){return Err("Original state role conflicts with explicit search lifecycle roles".into());}
 if target_name.as_ref()==Some(&start_name){return Err("Original start and target state roles collide".into());}
 let identity_field=named_role(objective,&["identified by ","identity field ","state identity field "]);
 if let Some(key)=&identity_field{let shape=state_shape["fields"].get(key).filter(|_|state_shape["kind"]=="record").ok_or("Original explicit state identity has no exact typed field")?;if !concrete(shape,0)||matches!(shape["kind"].as_str(),Some("array"|"record"|"null")){return Err("Original explicit state identity field is not a concrete scalar".into());}}
 let mut context=BTreeMap::new();for role in std::iter::once(successor).chain(goal.iter()).chain(guard.iter()){
  for(k,t)in args(&catalog[role.index].port).unwrap(){if k==&role.state{continue;}if context.get(k).is_some_and(|v|v!=t){return Err(format!("Original shared source context role {k} has competing actual types"));}context.insert(k.clone(),t.clone());}
 }
 let cost_real=edge_cost.as_ref().is_some_and(|k|out(&catalog[successor.index].port)["items"]["fields"][k]["kind"]=="number");
 let identity_real=catalog[successor.index].port.declaration.language=="typescript";
 let include_start=!["exclude the start","excluding the start","excluding starting state","exclude initial state"].iter().any(|s|lower.contains(*s));
 Ok(Spec{policy,successor:successor.clone(),guard,goal,goal_equality,state_shape:state_shape.clone(),edge_state:edge_state.clone(),edge_cost:edge_cost.clone(),edge_action:edge_action.clone(),cost_real,identity_real,identity_field,context,start_name,target_name,include_start})
}
pub(super) fn requested(s:&str)->bool{let s=s.to_ascii_lowercase();["reachable","reachability","shortest path","fewest steps","minimum cost path","least cost path","cheapest path","lowest total cost"].iter().any(|q|s.contains(*q))}
fn entry_shape(s:&Spec,catalog:&[Owned])->Value{
 let identity=s.identity_field.as_ref().map(|k|s.state_shape["fields"][k].clone()).unwrap_or_else(||s.state_shape.clone());
 let action=s.edge_action.as_ref().map(|key|out(&catalog[s.successor.index].port)["items"]["fields"][key].clone()).unwrap_or_else(||json!({"kind":"null"}));
 record(BTreeMap::from([("state".into(),s.state_shape.clone()),("identity".into(),identity),("cost".into(),if s.cost_real{json!({"kind":"number"})}else{integer()}),("depth".into(),integer()),("path".into(),array(s.state_shape.clone())),("actions".into(),array(action))]))
}
fn state_shape(entry:&Value)->Value{record(BTreeMap::from([("frontier".into(),array(entry.clone())),("visited".into(),array(entry.clone())),("goal".into(),nullable(entry.clone())),("expanded".into(),integer())]))}
fn binding_shape(s:&Spec)->Value{
 let mut fields=BTreeMap::from([(s.start_name.clone(),s.state_shape.clone()),("context".into(),record(s.context.clone()))]);if let Some(n)=&s.target_name{fields.insert(n.clone(),s.state_shape.clone());}record(fields)
}
fn shapes(s:&Spec,catalog:&[Owned])->(Value,Value,Value){
 let entry=entry_shape(s,catalog);let state=state_shape(&entry);let binding=binding_shape(s);
 let checkpoint=record(BTreeMap::from([("sourceProgramIdentity".into(),json!({"kind":"string"})),("originalBinding".into(),binding.clone()),("state".into(),state)]));
 let mut input=fields(&binding);input.insert("workLimit".into(),json!({"kind":"integer","minimum":1}));input.insert("checkpoint".into(),nullable(checkpoint.clone()));
 let mut input=record(input);input["optionalFields"]=json!(["checkpoint"]);
 let output=record(BTreeMap::from([("complete".into(),boolean()),("found".into(),boolean()),("goal".into(),nullable(entry.clone())),("reached".into(),array(entry)),("expandedThisRun".into(),integer()),("totalExpanded".into(),integer()),("checkpoint".into(),nullable(checkpoint))]));(input,output,binding)
}
fn fields(t:&Value)->Fields{t["fields"].as_object().map(|m|m.iter().map(|(k,v)|(k.clone(),v.clone())).collect()).unwrap_or_default()}
fn input_field(k:&str)->Value{json!({"op":"input","path":format!("/{}",esc(k))})}
fn whole_input()->Value{json!({"op":"input"})}
fn real_add(a:Value,z:Value)->Value{json!({"op":"arithmetic","operator":"add","args":[a,z]})}
fn canonical_numeric(t:&Value,value:Value,depth:usize)->Value{
 if depth>16{return value;}
 match t["kind"].as_str(){
  Some("number")=>real_add(value,val(json!(0.0))),
  Some("array")=>{let n=format!("canonical_state_identity_item_{depth}");map(value,&n,canonical_numeric(&t["items"],v(&n),depth+1))},
  Some("record")=>{let known=t["fields"].as_object().into_iter().flatten().map(|(k,f)|(k.clone(),canonical_numeric(f,g(value.clone(),&format!("/{}",esc(k))),depth+1))).collect::<BTreeMap<_,_>>();json!({"op":"merge","replace":true,"args":[value,record_expr(known)]})},
  _=>value
 }
}
fn identity(s:&Spec,value:Value)->Value{
 let (t,value)=if let Some(k)=&s.identity_field{(&s.state_shape["fields"][k],g(value,&format!("/{}",esc(k))))}else{(&s.state_shape,value)};
 if s.identity_real{canonical_numeric(t,value,0)}else{value}
}
fn entry(s:&Spec,state:Value,cost:Value,depth:Value,path:Value,actions:Value)->Value{rec(vec![("state",state.clone()),("identity",identity(s,state)),("cost",cost),("depth",depth),("path",path),("actions",actions)])}
fn machine(frontier:Value,visited:Value,goal:Value,expanded:Value)->Value{rec(vec![("frontier",frontier),("visited",visited),("goal",goal),("expanded",expanded)])}
fn source_call(role:&SourceRole,state:Value,s:&Spec,catalog:&[Owned],linked:&BTreeMap<usize,String>)->R<Value>{
 let mut f=BTreeMap::new();for k in args(&catalog[role.index].port).ok_or("E_INTEGRITY: original source role input shape changed")?.keys(){f.insert(k.clone(),if k==&role.state{state.clone()}else if s.context.contains_key(k){g(input_field("context"),&format!("/{}",esc(k)))}else{return Err("E_INTEGRITY: original state search context role missing".into());});}
 Ok(call(linked.get(&role.index).ok_or("E_INTEGRITY: original graph source role unlinked")?,vec![record_expr(f)]))
}
fn binding(s:&Spec)->Value{let mut f=BTreeMap::from([(s.start_name.clone(),input_field(&s.start_name)),("context".into(),input_field("context"))]);if let Some(n)=&s.target_name{f.insert(n.clone(),input_field(n));}record_expr(f)}
fn compile(s:&Spec,catalog:&[Owned],program_identity:&str)->R<Value>{
 let mut fs=BTreeMap::new();let mut linked=BTreeMap::new();
 for role in std::iter::once(&s.successor).chain(s.goal.iter()).chain(s.guard.iter()){
  if linked.contains_key(&role.index){continue;}let p=&catalog[role.index].port;
  let(f,n)=mechanism_linker::link(&p.program,&format!("implicit-graph-search:{program_identity}:{}",role.index))?;for(k,v)in f{if fs.insert(k,v).is_some(){return Err("E_INTEGRITY: original graph source namespace conflict".into());}}linked.insert(role.index,n);
 }
 let search=v("search_state");let frontier=g(search.clone(),"/frontier");let visited=g(search.clone(),"/visited");let current_goal=g(search.clone(),"/goal");let expanded=g(search.clone(),"/expanded");
 let index=if s.policy==Policy::MinimumCost{fold(range(val(json!(0)),len(frontier.clone())),val(json!(0)),"candidate_index","best_index",iff(cmp("lt",g(at(frontier.clone(),v("candidate_index")),"/cost"),g(at(frontier.clone(),v("best_index")),"/cost")),v("candidate_index"),v("best_index")))}else{val(json!(0))};
 let current=v("current_entry");let selected_state=g(current.clone(),"/state");let tail=filter(frontier.clone(),"frontier_item","frontier_index",cmp("ne",v("frontier_index"),v("selected_index")));
 let done=v("next_visited");
 let seen=|value:Value,collection:Value|cmp("in",value,map(collection,"known_entry",g(v("known_entry"),"/identity")));
 let edge=v("actual_successor");let next_state=s.edge_state.as_ref().map(|k|g(edge.clone(),&format!("/{}",esc(k)))).unwrap_or(edge.clone());
 let edge_cost=s.edge_cost.as_ref().map(|k|g(edge.clone(),&format!("/{}",esc(k)))).unwrap_or_else(||val(json!(1)));
 let checked_cost=check(cmp("ge",edge_cost.clone(),val(json!(0))),edge_cost,"E_ORIGINAL_NEGATIVE_EDGE_COST");
 let next_cost=if s.cost_real{real_add(g(current.clone(),"/cost"),checked_cost)}else{int("add",g(current.clone(),"/cost"),checked_cost)};
 let action=s.edge_action.as_ref().map(|k|g(edge.clone(),&format!("/{}",esc(k)))).unwrap_or_else(||val(Value::Null));
 let next_entry=entry(s,next_state.clone(),next_cost,int("add",g(current.clone(),"/depth"),val(json!(1))),cat(vec![g(current.clone(),"/path"),arr(vec![next_state.clone()])]),cat(vec![g(current.clone(),"/actions"),arr(vec![action])]));
 let next=v("prospective_entry");let pending=v("pending_frontier");let next_id=g(next.clone(),"/identity");
 let equal_id=|row:Value|equal(g(row,"/identity"),next_id.clone());
 let dominates=filter(pending.clone(),"pending_entry","pending_pos",json!({"op":"and","items":[equal_id(v("pending_entry")),cmp("le",g(v("pending_entry"),"/cost"),g(next.clone(),"/cost"))]}));
 let remove_old=filter(pending.clone(),"pending_entry","pending_pos",not(equal_id(v("pending_entry"))));
 let extend=iff(json!({"op":"or","items":[seen(next_id,done.clone()),cmp("gt",len(dominates),val(json!(0)))]}),pending.clone(),cat(vec![remove_old,arr(vec![next.clone()])]));
 let guard=if let Some(role)=&s.guard{source_call(role,next_state.clone(),s,catalog,&linked)?}else{val(json!(true))};
 let add=iff(guard,bind(vec![("prospective_entry",next_entry)],extend),pending.clone());
 let successors=source_call(&s.successor,selected_state.clone(),s,catalog,&linked)?;
 let next_frontier=fold(successors,tail.clone(),"actual_successor","pending_frontier",add);
 let found=if let Some(role)=&s.goal{source_call(role,selected_state.clone(),s,catalog,&linked)?}else if let Some(target)=&s.target_name{equal(identity(s,selected_state.clone()),identity(s,input_field(target)))}else{val(json!(false))};
 let next_expanded=int("add",expanded.clone(),val(json!(1)));
 let transition=bind(vec![("selected_index",index),("current_entry",at(frontier.clone(),v("selected_index"))),("next_visited",cat(vec![visited.clone(),arr(vec![current.clone()])]))],iff(seen(g(current.clone(),"/identity"),visited.clone()),machine(tail.clone(),visited.clone(),current_goal.clone(),expanded.clone()),iff(found,machine(tail,done.clone(),current.clone(),next_expanded.clone()),machine(next_frontier,done,val(Value::Null),next_expanded))));
 let start=input_field(&s.start_name);let first=entry(s,start.clone(),val(if s.cost_real{json!(0.0)}else{json!(0)}),val(json!(0)),arr(vec![start]),arr(vec![]));
 let initial_guard=if let Some(role)=&s.guard{source_call(role,input_field(&s.start_name),s,catalog,&linked)?}else{val(json!(true))};
 let seed=machine(iff(initial_guard,arr(vec![first]),arr(vec![])),arr(vec![]),val(Value::Null),val(json!(0)));
 let resume=v("original_checkpoint");
 let same_binding=equal(g(resume.clone(),"/originalBinding"),binding(s));let same_identity=equal(g(resume.clone(),"/sourceProgramIdentity"),val(json!(program_identity)));
 let initial=iff(equal(resume.clone(),val(Value::Null)),seed,check(json!({"op":"and","items":[same_binding,same_identity]}),g(resume,"/state"),"E_ORIGINAL_SEARCH_CHECKPOINT_IDENTITY"));
 let initial_ref=v("original_search_state");let search_iter=json!({"op":"iterate","stateName":"search_state","indexName":"search_iteration","maximum":input_field("workLimit"),"initial":initial_ref.clone(),"condition":{"op":"and","items":[equal(current_goal,val(Value::Null)),cmp("gt",len(frontier),val(json!(0)))]},"body":transition});
 let result=v("finished_search");let final_state=g(result.clone(),"/state");let complete=g(result.clone(),"/complete");let goal=g(final_state.clone(),"/goal");
 let reached=if s.include_start{g(final_state.clone(),"/visited")}else{filter(g(final_state.clone(),"/visited"),"reached_entry","reached_index",cmp("gt",g(v("reached_entry"),"/depth"),val(json!(0))))};
 let checkpoint=rec(vec![("sourceProgramIdentity",val(json!(program_identity))),("originalBinding",binding(s)),("state",final_state.clone())]);
 let output=rec(vec![("complete",complete.clone()),("found",not(equal(goal.clone(),val(Value::Null)))),("goal",goal),("reached",reached),("expandedThisRun",int("sub",g(final_state.clone(),"/expanded"),g(initial_ref,"/expanded"))),("totalExpanded",g(final_state,"/expanded")),("checkpoint",iff(complete,val(Value::Null),checkpoint))]);
 let p=program(bind(vec![("original_checkpoint",checkpoint_default()),("original_search_state",initial),("finished_search",search_iter)],output),&fs);
 analysis::pure_closed(&p)?;Ok(p)
}
fn checkpoint_default()->Value{json!({"op":"get","value":whole_input(),"path":"/checkpoint","default":val(Value::Null)})}
fn canonical_numeric_value(t:&Value,x:&Value,depth:usize)->R<Value>{
 if depth>16{return Err("E_RESOURCE: original state identity nesting".into());}
 Ok(match t["kind"].as_str(){
  Some("number")=>{let n=x.as_f64().filter(|v|v.is_finite()).ok_or("E_TYPE: actual original numeric state identity")?;json!(n+0.0)},
  Some("array")=>json!(x.as_array().ok_or("E_TYPE: actual original state identity collection")?.iter().map(|v|canonical_numeric_value(&t["items"],v,depth+1)).collect::<R<Vec<_>>>()?),
  Some("record")=>{let mut result=x.as_object().cloned().ok_or("E_TYPE: actual original state identity record")?;for(k,f)in t["fields"].as_object().into_iter().flatten(){let v=result.get(k).ok_or("E_TYPE: original state record identity field missing")?;let v=canonical_numeric_value(f,v,depth+1)?;result.insert(k.clone(),v);}Value::Object(result)},
  _=>x.clone()
 })
}
fn identity_value(s:&Spec,x:&Value)->R<Value>{
 let (t,x)=if let Some(key)=&s.identity_field{(&s.state_shape["fields"][key],x.get(key).ok_or("Actual original state identity field missing")?)}else{(&s.state_shape,x)};
 if s.identity_real{canonical_numeric_value(t,x,0)}else{Ok(x.clone())}
}
fn row(s:&Spec,state:Value,cost:Value,depth:i64,path:Vec<Value>,actions:Vec<Value>)->R<Value>{Ok(json!({"identity":identity_value(s,&state)?,"state":state,"cost":cost,"depth":depth,"path":path,"actions":actions}))}
fn invoke(role:&SourceRole,state:&Value,data:&Value,s:&Spec,catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->R<Value>{
 let mut f=serde_json::Map::new();for k in args(&catalog[role.index].port).ok_or("Actual original graph source formal roles missing")?.keys(){
  f.insert(k.clone(),if k==&role.state{state.clone()}else if s.context.contains_key(k){data["context"].get(k).ok_or("Actual graph source context role missing")?.clone()}else{return Err("E_INTEGRITY: original graph context mapping".into());});
 }
 Ok(b.run(&catalog[role.index].port.program,&Value::Object(f),c)?["output"].clone())
}
fn original_binding(s:&Spec,data:&Value)->R<Value>{let mut f=serde_json::Map::new();for k in fields(&binding_shape(s)).keys(){f.insert(k.clone(),data.get(k).ok_or("Actual original graph input role missing")?.clone());}Ok(Value::Object(f))}
fn cost_order(s:&Spec,a:&Value,z:&Value)->Option<std::cmp::Ordering>{if s.cost_real{a.as_f64()?.partial_cmp(&z.as_f64()?)}else{Some(a.as_i64()?.cmp(&z.as_i64()?))}}
fn direct(s:&Spec,catalog:&[Owned],data:&Value,program_identity:&str,b:&mut Budget,c:&AtomicBool)->R<Value>{
 let binding=original_binding(s,data)?;let checkpoint=&data["checkpoint"];
 let (mut frontier,mut visited,mut goal,mut expanded)=if checkpoint.is_null(){
  let start=data.get(&s.start_name).ok_or("Actual initial graph state missing")?.clone();
  let admitted=if let Some(guard)=&s.guard{invoke(guard,&start,data,s,catalog,b,c)?.as_bool().ok_or("Actual source state admission is not Boolean")?}else{true};
  (if admitted{vec![row(s,start.clone(),if s.cost_real{json!(0.0)}else{json!(0)},0,vec![start],vec![])?]}else{vec![]},vec![],Value::Null,0i64)
 }else{
  if checkpoint["sourceProgramIdentity"]!=program_identity||checkpoint["originalBinding"]!=binding{return Err("E_PROVENANCE: actual original search checkpoint identity".into());}
  let state=&checkpoint["state"];(state["frontier"].as_array().cloned().ok_or("Original frontier state missing")?,state["visited"].as_array().cloned().ok_or("Original visited state missing")?,state["goal"].clone(),state["expanded"].as_i64().ok_or("Original expansion receipt missing")?)
 };
 let prior_expanded=expanded;let maximum=data["workLimit"].as_u64().ok_or("Original graph exploration work grant")?;
 for _ in 0..maximum{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source graph exploration".into());}if frontier.is_empty()||!goal.is_null(){break;}b.spend(1,1)?;
  let index=if s.policy==Policy::MinimumCost{frontier.iter().enumerate().min_by(|(_,a),(_,z)|cost_order(s,&a["cost"],&z["cost"]).unwrap_or(std::cmp::Ordering::Equal)).map(|(i,_)|i).unwrap_or(0)}else{0};
  let chosen=frontier.remove(index);
  if visited.iter().any(|r|r["identity"]==chosen["identity"]){continue;}
  visited.push(chosen.clone());expanded=expanded.checked_add(1).ok_or("E_RESOURCE: original graph expansion count")?;
  let done=if let Some(role)=&s.goal{invoke(role,&chosen["state"],data,s,catalog,b,c)?.as_bool().ok_or("Original goal procedure did not return Boolean")?}else if let Some(key)=&s.target_name{identity_value(s,data.get(key).ok_or("Original target state missing")?)?==chosen["identity"]}else{false};
  if done{goal=chosen;break;}
  let successors=invoke(&s.successor,&chosen["state"],data,s,catalog,b,c)?;
  for edge in successors.as_array().ok_or("Actual original source successor extent is not an array")?{
   let state=if let Some(k)=&s.edge_state{edge.get(k).ok_or("Actual successor state projection missing")?.clone()}else{edge.clone()};
   if let Some(role)=&s.guard{if !invoke(role,&state,data,s,catalog,b,c)?.as_bool().ok_or("Actual source state admission is not Boolean")?{continue;}}
   let weight=if let Some(k)=&s.edge_cost{edge.get(k).cloned().ok_or("E_TYPE: actual original graph edge cost missing")?}else{json!(1)};
   let cost=if s.cost_real{let w=weight.as_f64().filter(|w|w.is_finite()&&*w>=0.0).ok_or("E_EXECUTION: original minimum-cost edge must be finite nonnegative number")?;let previous=chosen["cost"].as_f64().ok_or("E_TYPE: original cumulative numeric graph cost")?;let sum=previous+w;if !sum.is_finite(){return Err("E_EXECUTION: original cumulative numeric graph cost overflow".into());}json!(sum)}
   else{let w=weight.as_i64().filter(|w|*w>=0).ok_or("E_EXECUTION: original minimum-cost edge must be nonnegative signed integer")?;json!(chosen["cost"].as_i64().and_then(|i|i.checked_add(w)).ok_or("E_EXECUTION: original cumulative graph cost overflow")?)};
   let depth=chosen["depth"].as_i64().and_then(|i|i.checked_add(1)).ok_or("E_RESOURCE: actual original graph depth overflow")?;
   let mut path=chosen["path"].as_array().cloned().ok_or("Actual original path state missing")?;path.push(state.clone());
   let mut actions=chosen["actions"].as_array().cloned().ok_or("Actual original path actions missing")?;
   actions.push(if let Some(k)=&s.edge_action{edge.get(k).ok_or("Actual successor action projection missing")?.clone()}else{Value::Null});
   let next=row(s,state,cost.clone(),depth,path,actions)?;
   if visited.iter().any(|r|r["identity"]==next["identity"])||frontier.iter().any(|r|r["identity"]==next["identity"]&&cost_order(s,&r["cost"],&cost).is_some_and(|x|x!=std::cmp::Ordering::Greater)){continue;}
   frontier.retain(|r|r["identity"]!=next["identity"]);frontier.push(next);
  }
  if (expanded as u64).is_power_of_two(){b.memory(&json!({"actualImplicitFrontier":frontier,"actualVisitedStates":visited}))?;}
 }
 let complete=frontier.is_empty()||!goal.is_null();
 let reached=visited.iter().filter(|r|s.include_start||r["depth"].as_i64().is_some_and(|x|x>0)).cloned().collect::<Vec<_>>();
 let checkpoint=if complete{Value::Null}else{json!({"sourceProgramIdentity":program_identity,"originalBinding":binding,"state":{"frontier":frontier,"visited":visited,"goal":goal,"expanded":expanded}})};
 Ok(json!({"complete":complete,"found":!goal.is_null(),"goal":goal,"reached":reached,"expandedThisRun":expanded-prior_expanded,"totalExpanded":expanded,"checkpoint":checkpoint}))
}
fn evidence(s:&Spec,catalog:&[Owned])->Value{json!({"actualOriginalSearchPolicy":format!("{:?}",s.policy),"actualSourceSuccessorMechanism":owned_row(&catalog[s.successor.index]),"actualOriginalStateFormal":s.successor.state,"actualTypedStateShape":s.state_shape,"actualSuccessorStateProjection":s.edge_state,"actualSuccessorCostProjection":s.edge_cost,"actualOriginalCostRepresentation":if s.cost_real{"finite binary64 nonnegative source cost"}else{"exact signed integer nonnegative source cost"},"actualCanonicalSourceNumericIdentity":s.identity_real,"actualSuccessorActionProjection":s.edge_action,"actualOriginalIdentityField":s.identity_field,"actualGoalPredicateSource":s.goal.as_ref().map(|r|owned_row(&catalog[r.index])),"actualSourceAdmissibilityPredicate":s.guard.as_ref().map(|r|owned_row(&catalog[r.index])),"actualGoalExactStateIdentityComparison":s.goal_equality,"actualOriginalStartRole":s.start_name,"actualOriginalTargetRole":s.target_name,"actualOriginalContextRoles":s.context,"originalAllowsZeroLengthReachability":s.include_start,"actualDerivedAlgorithm":"source-defined successor frontier, exact visited identities, dominated pending-state replacement, explicit path predecessor and accumulated cost, deterministic exploration order","actualSourceGraphDiscoveredAtExecution":true,"actualResumableFrontierAndVisitedIdentity":true,"actualTrustedCheckpointBoundary":"resume accepts a prior produced checkpoint with equal original binding and program identity; application must retain it from original execution, not fabricate state","actualNegativeEdgeCostNotAdmittedAsDijkstraResult":s.policy==Policy::MinimumCost})}
pub(super) fn run(q:&Value,objective:&str,root:&str,graph:&Value,catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->R<Option<Value>>{
 if !requested(objective)||graph["body"]["originalObjectiveSha256"]!=hash(objective)||graph["digest"]!=hash(&graph["body"].to_string()){return Ok(None);}
 let host=super::application_computation_project::split(objective);let spec=match derive(&host.core,catalog){Ok(s)=>s,Err(reason)=>return Ok(Some(json!({"state":"native-original-implicit-state-search-meaning-unresolved","actualOriginalStateSearchBlocker":reason,"originalObjective":objective,"externalEffectsAuthorized":false})))};
 let semantic=evidence(&spec,catalog);let pin=digest("control.original-implicit-graph-search-identity",&json!({"objective":hash(objective),"semantics":semantic}))?;
 let(input,output,binding)=shapes(&spec,catalog);let p=compile(&spec,catalog,&pin)?;
 let mut rows=vec![];let mut distinct=BTreeSet::new();let mut resumed=0;let mut nontrivial=0;
 for seed in 0..6{let Some(mut data)=boundary_value(&binding,seed,0)else{continue;};if !distinct.insert(data.to_string()){continue;}data["workLimit"]=json!([1,3,2,4,5,8][seed]);data["checkpoint"]=Value::Null;
  let expected=match direct(&spec,catalog,&data,&pin,b,c){Ok(x)=>x,Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>continue,Err(e)=>return Err(e)};
  let actual=b.run(&p,&data,c)?;
  if actual["output"]!=expected{return Err("E_INTEGRITY: synthesized source graph search differs from separate actual successor exploration".into());}
  nontrivial+=usize::from(expected["totalExpanded"].as_u64().unwrap_or(0)>1);
  rows.push(json!({"input":data,"actualSeparateSourceSuccessorExploration":expected,"actualNativeDerivedGraphSearch":actual["output"],"matched":true,"independentlyAuthoredWholeObjective":false}));
  if !expected["checkpoint"].is_null(){let mut next=data.clone();next["checkpoint"]=expected["checkpoint"].clone();next["workLimit"]=json!(4);
   let separate=direct(&spec,catalog,&next,&pin,b,c)?;let observed=b.run(&p,&next,c)?;
   if observed["output"]!=separate{return Err("E_INTEGRITY: native resumed successor graph diverged from separate source checkpoint exploration".into());}
   resumed+=1;nontrivial+=usize::from(separate["totalExpanded"].as_u64().unwrap_or(0)>1);
   rows.push(json!({"input":next,"actualSeparateSourceSuccessorExploration":separate,"actualNativeDerivedGraphSearch":observed["output"],"matched":true,"actualPreviouslyProducedCheckpointResumed":true,"independentlyAuthoredWholeObjective":false}));
  }
 }
 let feature_requested=repository_feature::requested(q,objective);
 let mut feature=match repository_feature::construct(q,objective,root,&spec,catalog,&p,&pin,&input,&output){Ok(x)=>x,Err(e)if e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>json!({"state":"native-original-source-linked-search-feature-unresolved","actualOriginalFeatureIntegrationBlocker":e})};
 if feature["candidateSnapshot"].is_object(){if let Ok(mut source_budget)=b.investigation_slice(4){let qualification=repository_feature::qualify(q,&mut feature,&rows,&mut source_budget,c);b.settle_investigation(&source_budget)?;match qualification{Ok(())=>{},Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>feature["actualGeneratedFeatureSourceQualificationBlocker"]=json!(e)}}}
 let(mut files,language,complete)=match super::super::repository_system_invention::package_inferred_source_workflow(&p,None,&input,&output,objective,&[],None){Ok(x)=>x,Err(e)if feature["candidateSnapshot"].is_object()=>(vec![],json!({"actualStandaloneSourcePackageUnresolved":e,"selectedLanguage":feature["actualOriginalTargetLanguage"]}),false),Err(e)=>return Err(e)};
 let application=super::application_computation_project::integrate(&host,objective,&mut files,&language,&input,&output,&p,&json!([{"name":"Reachable state exploration","actualDependencyRoles":[symbol(&catalog[spec.successor.index].port)],"actualOutputShape":output,"actualSourceMechanism":semantic}]))?;
 let mut result=json!({"schema":"asterion.control.original-implicit-state-space-search-invention/1","state":if files.is_empty()&&!feature["candidateSnapshot"].is_object(){"native-original-implicit-state-search-lowering-unresolved"}else{"native-original-implicit-state-search-source-candidate-unqualified"},"originalObjective":objective,"sourceRoot":root,"originalRequirementGraphDigest":graph["digest"],"actualOriginalImplicitStateGraphAlgorithm":semantic,"actualSearchSourceBindingIdentity":pin,"actualSeparateNativeExpressionReplay":rows,"actualInternalLoweringWitnessCount":rows.len(),"actualNontrivialSourceGraphTraversalWitnessCount":nontrivial,"actualPreviouslyProducedCheckpointResumptionCount":resumed,"actualNativeStateSearchSemanticsEstablished":rows.len()>=2&&nontrivial>0,"derivedPublicInputInterface":input,"derivedPublicOutputInterface":output,"program":p,"frozenProgramDigest":digest("control.target-source-program",&p)?,"generatedFiles":files,"actualOriginalRepositoryFeatureRequested":feature_requested,"actualOriginalRequestedRepositoryFeatureIntegrated":!feature_requested||feature["candidateSnapshot"].is_object(),"actualSourceComputationApplication":application,"targetLanguageSelection":language,"actualTargetBackendPackageGenerated":complete,"completeTargetSourcePackage":false,"actualHostCompilationEstablished":false,"actualOriginalIndependentMeaningEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"receipt":b.receipt()});result["actualOriginalSourceLinkedFeature"]=feature.clone();if feature["candidateSnapshot"].is_object(){result["candidateSnapshot"]=feature["candidateSnapshot"].clone();result["actualSourceTransaction"]=feature["actualSourceTransaction"].clone();result["actualSourceDependenciesLinkedByStaticImports"]=feature["actualSourceDependenciesLinkedByStaticImports"].clone();result["frozenCandidateDigest"]=feature["frozenCandidateDigest"].clone();result["actualGeneratedSourceReimportEstablished"]=feature["actualGeneratedSourceReimportEstablished"].clone();}Ok(Some(result))
}
