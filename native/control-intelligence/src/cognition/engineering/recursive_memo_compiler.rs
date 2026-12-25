//! Derive an explicit dependency evaluator/cache from owned pure recursive
//! source. No recurrence family, edit-distance algorithm or graph instance is
//! selected. Source guards, lexical bindings and active recursive calls derive
//! the actual implicit task graph at execution time.
use super::{digest,nonempty,resident_bytes};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn c(x:Value)->Value{json!({"op":"const","value":x})}fn v(n:&str)->Value{json!({"op":"var","name":n})}
fn g(x:Value,k:&str)->Value{json!({"op":"get","value":x,"path":format!("/{}",k.replace("~","~0").replace("/","~1"))})}
fn at(x:Value,k:Value)->Value{json!({"op":"at","value":x,"key":k})}
fn arr(items:Vec<Value>)->Value{json!({"op":"array","items":items})}
fn rec(items:Vec<(&str,Value)>)->Value{json!({"op":"record","fields":items.into_iter().collect::<BTreeMap<_,_>>()})}
fn call(n:&str,args:Vec<Value>)->Value{json!({"op":"call","name":n,"args":args})}
fn bind(n:&str,value:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":n,"value":value}],"body":body})}
fn fold(value:Value,item:&str,index:&str,acc:&str,initial:Value,body:Value)->Value{json!({"op":"fold","value":value,"itemName":item,"indexName":index,"accumulatorName":acc,"initial":initial,"body":body})}
fn cmp(op:&str,a:Value,b:Value)->Value{json!({"op":"compare","operator":op,"args":[a,b]})}
fn int(op:&str,a:Value,b:Value)->Value{json!({"op":"integer","operator":op,"args":[a,b]})}
fn cond(test:Value,yes:Value,no:Value)->Value{json!({"op":"if","condition":test,"then":yes,"else":no})}
fn assert(test:Value,value:Value,reason:&str)->Value{json!({"op":"assert","condition":test,"value":value,"code":reason})}
fn len(x:Value)->Value{json!({"op":"length","value":x})}
fn empty()->Value{c(json!([]))}
fn is_empty(x:&Value)->bool{x["op"]=="const"&&x["value"].as_array().is_some_and(Vec::is_empty)}
fn concat(items:Vec<Value>)->Value{let mut items=items.into_iter().filter(|x|!is_empty(x)).collect::<Vec<_>>();if items.is_empty(){empty()}else if items.len()==1{items.remove(0)}else{json!({"op":"concat","args":items})}}
fn task(symbol:&str,ordinal:usize,args:Vec<Value>,prefix:&str,keyed:bool)->Value{
 let checked=arr(args.into_iter().map(|arg|call(&format!("{prefix}_checked_arg"),vec![arg])).collect());
 if keyed{let label=format!("{prefix}_task_arguments");bind(&label,checked,rec(vec![("function",c(json!(symbol))),("ordinal",c(json!(ordinal))),("arguments",v(&label)),("key",call(&format!("{prefix}_task_key"),vec![c(json!(ordinal)),v(&label)]))]))}
 else{rec(vec![("function",c(json!(symbol))),("ordinal",c(json!(ordinal))),("arguments",checked)])}
}
fn row(params:Vec<String>,body:Value)->Value{json!({"parameters":params,"body":body})}
fn names(x:&Value)->Result<Vec<String>,String>{x.as_array().ok_or("E_TYPE: original callable parameter list")?.iter().map(|x|x.as_str().map(str::to_owned).ok_or("E_TYPE: original callable parameter".into())).collect()}
fn collect_calls(x:&Value,out:&mut BTreeSet<String>){match x{Value::Object(o)=>{if x["op"]=="const"{return;}if x["op"]=="call"{if let Some(name)=x["name"].as_str(){out.insert(name.into());}}for x in o.values(){collect_calls(x,out);}},Value::Array(a)=>for x in a{collect_calls(x,out);},_=>{}}}
fn reach(roots:&BTreeSet<String>,graph:&BTreeMap<String,BTreeSet<String>>)->BTreeSet<String>{let mut seen=BTreeSet::new();let mut queue=roots.iter().cloned().collect::<Vec<_>>();while let Some(n)=queue.pop(){if seen.insert(n.clone()){if let Some(children)=graph.get(&n){queue.extend(children.iter().cloned());}}}seen}
fn has_call(x:&Value,memo:&BTreeSet<String>)->bool{match x{Value::Object(o)=>x["op"]!="const"&&((x["op"]=="call"&&x["name"].as_str().is_some_and(|s|memo.contains(s)))||o.values().any(|x|has_call(x,memo))),Value::Array(a)=>a.iter().any(|x|has_call(x,memo)),_=>false}}
fn uses_dependent(x:&Value,env:&BTreeSet<String>)->bool{match x{Value::Object(o)=>x["op"]!="const"&&((x["op"]=="var"&&x["name"].as_str().is_some_and(|n|env.contains(n)))||o.values().any(|x|uses_dependent(x,env))),Value::Array(a)=>a.iter().any(|x|uses_dependent(x,env)),_=>false}}
#[derive(Clone)]struct Plan{requests:Value,value:Value,dependent:bool}
struct Lower<'a>{memo:&'a BTreeSet<String>,prefix:&'a str,cache:&'a str,serial:usize,recursive_sites:usize,fuel:usize,keyed:bool,cancel:&'a AtomicBool}
impl Lower<'_>{
 fn fresh(&mut self,role:&str)->String{self.serial+=1;format!("{}_{}_{}",self.prefix,role,self.serial)}
 fn plan(&mut self,x:&Value,env:&BTreeSet<String>,depth:usize)->Result<Plan,String>{
  if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: recursive source dependency invention".into());}if depth>128||self.fuel==0{return Err("E_RESOURCE: recursive source expansion grant".into());}self.fuel-=1;
  if !has_call(x,self.memo){return Ok(Plan{requests:empty(),value:x.clone(),dependent:uses_dependent(x,env)});}
  let op=x["op"].as_str().ok_or("E_SOURCE: original recursive expression")?;
  match op{
   "call"=>{let symbol=x["name"].as_str().ok_or("E_SOURCE: original call symbol")?;let mut plans=vec![];for arg in x["args"].as_array().ok_or("E_SOURCE: original call argument list")?{plans.push(self.plan(arg,env,depth+1)?);}
    if self.memo.contains(symbol){if plans.iter().any(|p|p.dependent){return Err("E_UNSUPPORTED: recursive task arguments depend on an unavailable recursive result; requires a sequential dependency continuation".into());}let ordinal=self.memo.iter().position(|name|name==symbol).ok_or("E_SOURCE: recursive source ordinal")?;let request=task(symbol,ordinal,plans.into_iter().map(|p|p.value).collect(),self.prefix,self.keyed);self.recursive_sites+=1;
     return Ok(Plan{requests:arr(vec![request.clone()]),value:call(&format!("{}_result",self.prefix),vec![v(self.cache),request]),dependent:true});}
    let mut value=x.clone();value["args"]=json!(plans.iter().map(|p|p.value.clone()).collect::<Vec<_>>());Ok(Plan{requests:concat(plans.iter().map(|p|p.requests.clone()).collect()),dependent:plans.iter().any(|p|p.dependent),value})},
   "if"|"assert"=>{let guard=self.plan(&x["condition"],env,depth+1)?;if guard.dependent{return Err("E_UNSUPPORTED: recursive-result-dependent guard requires a sequential dependency continuation".into());}
    if op=="assert"{let child=self.plan(&x["value"],env,depth+1)?;let mut value=x.clone();value["condition"]=guard.value.clone();value["value"]=child.value;
     return Ok(Plan{requests:assert(guard.value,child.requests,x["code"].as_str().unwrap_or("E_ORIGINAL_SOURCE_PREDICATE")),value,dependent:child.dependent});}
    let a=self.plan(&x["then"],env,depth+1)?;let b=self.plan(&x["else"],env,depth+1)?;Ok(Plan{requests:cond(guard.value.clone(),a.requests,b.requests),value:cond(guard.value,a.value,b.value),dependent:a.dependent||b.dependent})},
   "let"=>{let mut local=env.clone();let mut bindings=vec![];for b in x["bindings"].as_array().ok_or("E_SOURCE: original let bindings")?{let name=b["name"].as_str().ok_or("E_SOURCE: original lexical binding")?.to_owned();let plan=self.plan(&b["value"],&local,depth+1)?;if plan.dependent{local.insert(name.clone());}else{local.remove(&name);}bindings.push((name,plan));}
    let body=self.plan(&x["body"],&local,depth+1)?;let mut requests=body.requests.clone();for(name,p)in bindings.iter().rev(){requests=if p.dependent{concat(vec![p.requests.clone(),requests])}else{bind(name,p.value.clone(),requests)};}
    let value=json!({"op":"let","bindings":bindings.iter().map(|(name,p)|json!({"name":name,"value":p.value})).collect::<Vec<_>>(),"body":body.value});
    Ok(Plan{requests,value,dependent:body.dependent||bindings.iter().any(|(_,p)|p.dependent)})},
   "map"|"filter"|"fold"=>{let collection=self.plan(&x["value"],env,depth+1)?;if collection.dependent{return Err("E_UNSUPPORTED: recursive-result-dependent collection extent requires sequential dependency continuation".into());}
    let item=x["itemName"].as_str().unwrap_or("item");let index=x["indexName"].as_str().unwrap_or("index");let mut local=env.clone();local.remove(item);local.remove(index);
    let initial=if op=="fold"{local.insert(x["accumulatorName"].as_str().unwrap_or("acc").into());Some(self.plan(&x["initial"],env,depth+1)?)}else{None};
    let body=self.plan(&x["body"],&local,depth+1)?;let accumulator=self.fresh("requests");let requests=if is_empty(&body.requests){empty()}else{fold(collection.value.clone(),item,index,&accumulator,empty(),concat(vec![v(&accumulator),body.requests]))};
    let mut value=x.clone();value["value"]=collection.value;value["body"]=body.value;
    let mut all=vec![collection.requests];let dependent=body.dependent||initial.as_ref().is_some_and(|x|x.dependent);if let Some(initial)=initial{all.push(initial.requests);value["initial"]=initial.value;}all.push(requests);
    Ok(Plan{requests:concat(all),value,dependent})},
   "and"|"or"=>Err("E_UNSUPPORTED: recursive short-circuit dependencies require a sequential source continuation".into()),
   "array"|"record"|"integer"|"arithmetic"|"compare"|"concat"|"merge"|"get"|"at"|"length"|"range"|"object"|"keys"|"entries"|"not"|"identity"=>{
    let mut value=x.clone();let mut requests=vec![];let mut dependent=false;
    for(k,child)in x.as_object().unwrap(){match k.as_str(){
     "args"|"items"=>{let mut values=vec![];for arg in child.as_array().ok_or("E_SOURCE: original recursive operand list")?{let p=self.plan(arg,env,depth+1)?;requests.push(p.requests);dependent|=p.dependent;values.push(p.value);}value[k]=json!(values);},
     "fields"=>{let mut fields=BTreeMap::new();for(name,expression)in child.as_object().ok_or("E_SOURCE: original recursive record fields")?{let p=self.plan(expression,env,depth+1)?;requests.push(p.requests);dependent|=p.dependent;fields.insert(name.clone(),p.value);}value[k]=json!(fields);},
     "value"|"key"|"start"|"end"|"entries"=>{let p=self.plan(child,env,depth+1)?;requests.push(p.requests);dependent|=p.dependent;value[k]=p.value;},
     _=>{}
    }}Ok(Plan{requests:concat(requests),value,dependent})},
   _=>Err(format!("E_UNSUPPORTED: no sound recursive dependency transformation for original operation {op}")),
  }
 }
}
fn compile(source:&Value,maximum:u64,keyed:bool,cancel:&AtomicBool)->Result<(Value,Value),String>{
 let original=source.get("functions").and_then(Value::as_object).cloned().unwrap_or_default();if original.len()>64{return Err("E_RESOURCE: original recursive function graph extent".into());}
 let mut graph=BTreeMap::new();for(name,f)in &original{let mut calls=BTreeSet::new();collect_calls(&f["body"],&mut calls);graph.insert(name.clone(),calls);}
 let mut roots=BTreeSet::new();collect_calls(&source["body"],&mut roots);let reachable=reach(&roots,&graph);
 let cyclic=reachable.iter().filter(|n|graph.get(*n).is_some_and(|edges|reach(edges,&graph).contains(*n))).cloned().collect::<BTreeSet<_>>();
 if cyclic.is_empty(){return Err("E_GAP: original source has no reachable recursive call component".into());}
 let memo=reachable.iter().filter(|n|cyclic.contains(*n)||graph.get(*n).is_some_and(|edges|!reach(edges,&graph).is_disjoint(&cyclic))).cloned().collect::<BTreeSet<_>>();
 let mut prefix="inferred_memo".to_owned();while source.to_string().contains(&prefix){prefix.push('_');}let cache_arg=format!("{prefix}_cache_arg");let root=format!("{prefix}_root_task");
 let mut functions=BTreeMap::new();for(name,f)in &original{if reachable.contains(name)&&!memo.contains(name){functions.insert(name.clone(),f.clone());}}
 // Exact signed integer domain is checked explicitly before any memo key
 // is created. This avoids signed-zero, Unicode or unsigned ABI aliases.
 let checked=bind("checked_arg",int("add",v("original_arg"),c(json!(0))),assert(json!({"op":"and","items":[cmp("ge",v("checked_arg"),c(json!(i64::MIN))),cmp("le",v("checked_arg"),c(json!(i64::MAX)))]}),v("checked_arg"),"E_MEMO_SIGNED_INTEGER_KEY_DOMAIN"));
 functions.insert(format!("{prefix}_checked_arg"),row(vec!["original_arg".into()],checked));
 if keyed{
  // Collision-free signed decimal encoding. Work with nonpositive
  // magnitudes so i64::MIN never needs an unrepresentable negation.
  let number=v("integer_value");let nonpositive=cond(cmp("gt",number.clone(),c(json!(0))),int("sub",c(json!(0)),number.clone()),number.clone());
  let digit_state=v("decimal_state");let remaining=g(digit_state.clone(),"remaining");let quotient=int("div",remaining.clone(),c(json!(10)));
  let digit=int("sub",c(json!(0)),int("sub",remaining.clone(),int("mul",v("decimal_quotient"),c(json!(10)))));
  let step=bind("decimal_quotient",quotient,rec(vec![("remaining",v("decimal_quotient")),("text",concat(vec![at(c(json!(["0","1","2","3","4","5","6","7","8","9"])),digit),g(digit_state,"text")]))]));
  let iter=json!({"op":"iterate","stateName":"decimal_state","indexName":"decimal_index","initial":rec(vec![("remaining",nonpositive),("text",c(json!("")))]),"maximum":c(json!(19)),"condition":cmp("ne",remaining,c(json!(0))),"body":step});
  let signed=bind("decimal_done",iter,assert(g(v("decimal_done"),"complete"),concat(vec![cond(cmp("lt",number.clone(),c(json!(0))),c(json!("-")),c(json!("+"))),g(g(v("decimal_done"),"state"),"text")]),"E_MEMO_DECIMAL_ENCODING_BOUND"));
  functions.insert(format!("{prefix}_decimal"),row(vec!["integer_value".into()],cond(cmp("eq",number,c(json!(0))),c(json!("0")),signed)));
  let decimal=format!("{prefix}_decimal");let key=fold(v("key_arguments"),"key_arg","key_arg_index","key_text",concat(vec![call(&decimal,vec![v("key_ordinal")]),c(json!(":"))]),concat(vec![v("key_text"),call(&decimal,vec![v("key_arg")]),c(json!(";"))]));
  functions.insert(format!("{prefix}_task_key"),row(vec!["key_ordinal".into(),"key_arguments".into()],key));
 }
 let mut lower=Lower{memo:&memo,prefix:&prefix,cache:&cache_arg,serial:0,recursive_sites:0,fuel:32768,keyed,cancel};let mut dispatch_rows=vec![];
 for(i,symbol)in memo.iter().chain(std::iter::once(&root)).enumerate(){let(original_body,params)=if symbol==&root{(&source["body"],vec![])}else{(&original[symbol]["body"],names(&original[symbol]["parameters"])?)};
 let p=lower.plan(original_body,&BTreeSet::new(),0)?;let dep=format!("{prefix}_deps_{i}");let eval=format!("{prefix}_eval_{i}");functions.insert(dep.clone(),row(params.clone(),p.requests));let mut eval_params=params.clone();eval_params.push(cache_arg.clone());functions.insert(eval.clone(),row(eval_params,p.value));
 dispatch_rows.push((symbol.clone(),params.len(),dep,eval));}
 if lower.recursive_sites==0{return Err("E_GAP: no original recursive call opportunities lowered".into());}
 let result_name=format!("{prefix}_result");let lookup_name=format!("{prefix}_lookup");let dep_name=format!("{prefix}_dispatch_dependencies");let eval_name=format!("{prefix}_dispatch_result");
 // Exact typed task key lookup. Cache is retained only during one original
 // input execution; no cross-input or mutable ambient cache state.
 let lookup=if keyed{let missing=rec(vec![("found",c(json!(false))),("value",c(Value::Null)),("task",c(Value::Null))]);let stored=json!({"op":"get","value":v("memo_rows"),"path":concat(vec![c(json!("/")),g(v("memo_target"),"key")]),"default":missing});
  bind("memo_stored",stored,cond(g(v("memo_stored"),"found"),assert(cmp("in",v("memo_target"),arr(vec![g(v("memo_stored"),"task")])),v("memo_stored"),"E_MEMO_KEY_IDENTITY"),v("memo_stored")))
 }else{fold(v("memo_rows"),"memo_entry","memo_ordinal","memo_found",rec(vec![("found",c(json!(false))),("value",c(Value::Null))]),
  cond(g(v("memo_found"),"found"),v("memo_found"),cond(cmp("in",v("memo_target"),arr(vec![g(v("memo_entry"),"task")])),rec(vec![("found",c(json!(true))),("value",g(v("memo_entry"),"value"))]),v("memo_found"))))};
 functions.insert(lookup_name.clone(),row(vec!["memo_rows".into(),"memo_target".into()],lookup));
 functions.insert(result_name.clone(),row(vec!["memo_rows".into(),"memo_target".into()],bind("memo_result",call(&lookup_name,vec![v("memo_rows"),v("memo_target")]),assert(g(v("memo_result"),"found"),g(v("memo_result"),"value"),"E_MEMO_MISSING_DEPENDENCY"))));
 let invalid=assert(c(json!(false)),c(Value::Null),"E_MEMO_UNKNOWN_TASK_SYMBOL");let mut deps=invalid.clone();let mut evaluator=invalid;
 for(symbol,count,dep,eval)in dispatch_rows.iter().rev(){let args=(0..*count).map(|i|at(g(v("memo_target"),"arguments"),c(json!(i)))).collect::<Vec<_>>();
 let guard=cmp("in",g(v("memo_target"),"function"),arr(vec![c(json!(symbol))]));deps=cond(guard.clone(),call(dep,args.clone()),deps);let mut eval_args=args;eval_args.push(v("memo_rows"));evaluator=cond(guard,call(eval,eval_args),evaluator);}
 functions.insert(dep_name.clone(),row(vec!["memo_target".into()],deps));functions.insert(eval_name.clone(),row(vec!["memo_target".into(),"memo_rows".into()],evaluator));
 let state=v("memo_state");let stack=g(state.clone(),"stack");let cache=g(state.clone(),"cache");
 let tail=int("sub",len(stack.clone()),c(json!(1)));let top=at(stack.clone(),tail.clone());
 let pop=json!({"op":"filter","value":stack.clone(),"itemName":"memo_pop_item","indexName":"memo_pop_index","body":cmp("lt",v("memo_pop_index"),tail)});
 let next_missing=fold(call(&dep_name,vec![v("memo_current")]),"memo_dep","memo_dep_index","memo_missing",rec(vec![("found",c(json!(false))),("task",c(Value::Null))]),
  cond(g(v("memo_missing"),"found"),v("memo_missing"),cond(g(call(&lookup_name,vec![cache.clone(),v("memo_dep")]),"found"),v("memo_missing"),rec(vec![("found",c(json!(true))),("task",v("memo_dep"))]))));
 let missing_task=g(v("memo_next"),"task");let push=concat(vec![stack.clone(),arr(vec![missing_task.clone()])]);
 let push_state=cond(cmp("in",missing_task,stack.clone()),rec(vec![("stack",stack.clone()),("cache",cache.clone()),("cycle",c(json!(true)))]),rec(vec![("stack",push),("cache",cache.clone()),("cycle",c(json!(false)))]));
 let computed=call(&eval_name,vec![v("memo_current"),cache.clone()]);
 let new_cache=if keyed{let entry=rec(vec![("found",c(json!(true))),("task",v("memo_current")),("value",computed)]);
  json!({"op":"merge","replace":false,"args":[cache.clone(),{"op":"object","entries":arr(vec![arr(vec![g(v("memo_current"),"key"),entry])])}]})
 }else{concat(vec![cache.clone(),arr(vec![rec(vec![("task",v("memo_current")),("value",computed)])])])};
 let completed=rec(vec![("stack",pop),("cache",new_cache),("cycle",c(json!(false)))]);
 let step=bind("memo_current",top,bind("memo_next",next_missing,cond(g(v("memo_next"),"found"),push_state,completed)));
 let initial=rec(vec![("stack",arr(vec![task(&root,memo.len(),vec![],&prefix,keyed)])),("cache",if keyed{c(json!({}))}else{empty()}),("cycle",c(json!(false)))]);
 let loop_condition=json!({"op":"and","items":[{"op":"not","value":g(state,"cycle")},cmp("gt",len(stack),c(json!(0)))]});
 let iteration=json!({"op":"iterate","stateName":"memo_state","indexName":"memo_step_index","initial":initial,"maximum":c(json!(maximum)),"condition":loop_condition,"body":step});
 let finished=v("memo_finished");let final_state=g(finished.clone(),"state");let body=bind("memo_finished",iteration,assert(json!({"op":"not","value":g(final_state.clone(),"cycle")}),assert(g(finished,"complete"),call(&result_name,vec![g(final_state,"cache"),task(&root,memo.len(),vec![],&prefix,keyed)]),"E_MEMO_EXPANSION_BOUND"),"E_MEMO_RECURSION_CYCLE"));
 let candidate=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,"body":body});super::analysis::pure_closed(&candidate)?;
 Ok((candidate,json!({"originalReachableFunctions":reachable,"originalRecursiveComponentSymbols":cyclic,"memoizedSourceSymbols":memo,"derivedRecursiveDependencyRequestSites":lower.recursive_sites,"generatedDispatchRows":dispatch_rows.iter().map(|(symbol,count,_,_)|json!({"sourceFunction":symbol,"originalArity":count})).collect::<Vec<_>>(),"maximumDependencyExpansions":maximum,"exactTypedMemoTaskIdentity":"raw original callable symbol and exact signed-integer argument values; cache scoped to one original input","admittedMemoKeyDomain":"runtime-enforced signed-integer task arguments; arbitrary floating/composite key identity not claimed","cacheImplementation":if keyed{"exact-collision-free-delimited-decimal-keyed-immutable-record"}else{"portable-linear-task-array"},"keyCollisionIdentityVerifiedAgainstOriginalTask":keyed,"dynamicRecursiveArgumentOrGuardUnsupported":true,"originalSourceFunctionsPreservedOutsideMemoizedDependencyGraph":true,"successfulDefinedAcyclicSourceDomainOnly":true})))
}
fn original_input_paths(node:&Value,out:&mut BTreeSet<String>){match node{Value::Object(o)=>{if node["op"]=="const"{return;}if node["op"]=="input"{if let Some(path)=node["path"].as_str().filter(|p|!p.is_empty()){out.insert(path.into());}}for x in o.values(){original_input_paths(x,out);}},Value::Array(a)=>for x in a{original_input_paths(x,out);},_=>{}}}
fn derived_prospects(source:&Value,base:&Value)->Vec<Value>{let mut paths=BTreeSet::new();original_input_paths(source,&mut paths);let mut out=vec![];
 for path in paths{if out.len()>=3{break;}if let Some(value)=base.pointer(&path){let alternative=if let Some(a)=value.as_array().filter(|a|!a.is_empty()){let mut a=a.clone();a.pop();Some(json!(a))}else if let Some(i)=value.as_i64(){if i>0{Some(json!(i-1))}else{i.checked_add(1).map(|i|json!(i))}}else{None};
 if let Some(alternative)=alternative{let mut case=base.clone();if let Some(target)=case.pointer_mut(&path){*target=alternative;if case!=*base&&!out.contains(&case){out.push(case);}}}}}out
}
fn process(source:&Value,input:&Value,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{crate::cognition::continuation::run(source,input,grant,cancel)}
pub(super) fn invent(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let source=&q["program"];crate::cognition::engineering::validate_owned_execution(source)?;let objective=nonempty(q,"objective")?;let root=nonempty(q,"sourceRoot")?;
 let maximum=q["maximumDependencyExpansions"].as_u64().unwrap_or(4096);if !(8..=65536).contains(&maximum){return Err("E_RESOURCE: bounded recursive dependency expansion extent".into());}
 let original_digest=digest("control.target-source-program",source)?;if q.get("programDigest").is_some_and(|v|v!=&json!(original_digest)){return Err("E_INTEGRITY: original owned recursive source identity".into());}
 let(candidate,architecture)=compile(source,maximum,true,cancel)?;let(array_candidate,array_architecture)=compile(source,maximum,false,cancel)?;if resident_bytes(&candidate)?>(16<<20){return Err("E_RESOURCE: generated recursive source size".into());}
 let provided=q["qualificationInputs"].as_array().filter(|a|(2..=8).contains(&a.len())).ok_or("E_EVIDENCE: independently supplied original source replay inputs")?;
 let generated=if q["deriveProspectiveInputs"]==false{vec![]}else{derived_prospects(source,&provided[0]).into_iter().filter(|v|!provided.contains(v)).collect()};
 let default=json!({"steps":3000000,"primitiveWork":100000000,"memoryBytes":256<<20});
 let reference_grant=q.get("referenceGrantPerCase").cloned().unwrap_or(default.clone());let candidate_grant=q.get("candidateGrantPerCase").cloned().unwrap_or(default);
 if !reference_grant.is_object()||!candidate_grant.is_object(){return Err("E_TYPE: explicit per-case original and candidate execution grants".into());}
 let mut evaluation=vec![];let mut exact=0;let mut failures=0;let mut improvement=false;
 for (input,independent) in provided.iter().map(|x|(x,true)).chain(generated.iter().map(|x|(x,false))){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: recursive source qualification".into());}
  let original=process(source,input,&reference_grant,cancel)?;let optimized=process(&candidate,input,&candidate_grant,cancel)?;
  let matched=original["state"]=="completed"&&optimized["state"]=="completed"&&original["result"]==optimized["result"];
  let original_steps=original["receipt"]["totalSteps"].as_u64().unwrap_or(0);let candidate_steps=optimized["receipt"]["totalSteps"].as_u64().unwrap_or(0);let original_work=original["receipt"]["totalNativeWork"].as_u64().unwrap_or(0);let candidate_work=optimized["receipt"]["totalNativeWork"].as_u64().unwrap_or(0);
  let win=matched&&original_steps>candidate_steps&&original_work>candidate_work;
  if matched{if independent{exact+=1;}improvement|=win;}else if original["state"]=="completed"{failures+=1;}else if optimized["state"]=="completed"&&original["blocker"]["kind"]!="primitive-grant"&&original["state"]!="suspended"{failures+=1;}
  evaluation.push(json!({"input":input,"actual":optimized["result"],"actualOriginalSourceResult":original["result"],"matched":matched,"independentlySuppliedReplayInput":independent,"derivedProspectiveInput":!independent,"actualOriginalSourceState":original["state"],"actualOptimizedSourceState":optimized["state"],"originalBlocker":original["blocker"],"candidateBlocker":optimized["blocker"],"actualOriginalSourceSteps":original_steps,"actualCandidateSourceSteps":candidate_steps,"actualOriginalPrimitiveWork":original_work,"actualCandidatePrimitiveWork":candidate_work,"actualSourceWorkAndStepsReduced":win}));}
 let source_qualified=exact>=2&&failures==0;let qualified=source_qualified&&improvement;
 let mut cache_choice=Value::Null;
 if let Some(representative)=evaluation.iter().filter(|r|r["matched"]==true&&r["independentlySuppliedReplayInput"]==true).max_by_key(|r|r["actualOriginalSourceSteps"].as_u64().unwrap_or(0)){
  let array_run=process(&array_candidate,&representative["input"],&candidate_grant,cancel)?;let array_steps=array_run["receipt"]["totalSteps"].as_u64().unwrap_or(0);let array_work=array_run["receipt"]["totalNativeWork"].as_u64().unwrap_or(0);let array_match=array_run["state"]=="completed"&&array_run["result"]==representative["actualOriginalSourceResult"];
  let keyed_steps=representative["actualCandidateSourceSteps"].as_u64().unwrap_or(0);let keyed_work=representative["actualCandidatePrimitiveWork"].as_u64().unwrap_or(0);
  cache_choice=json!({"representativeSourceInput":representative["input"],"actualArraySourceArchitecture":array_architecture,"actualArraySourceState":array_run["state"],"actualArraySourceMatchedOriginal":array_match,"actualArrayNativeSteps":array_steps,"actualArrayNativePrimitiveWork":array_work,"actualKeyedNativeSteps":keyed_steps,"actualKeyedNativePrimitiveWork":keyed_work,"actualKeyedCacheImprovedBothMeasuredMetrics":array_match&&keyed_steps<array_steps&&keyed_work<array_work,"optimalCachePolicyGloballyEstablished":false});
 }
 Ok(json!({"schema":"asterion.control.native-recursive-memo-invention/1","state":if qualified{"native-memoized-recursive-source-optimization-proposed"}else if source_qualified{"native-memoized-recursive-source-replayed-performance-unqualified"}else{"native-recursive-source-qualification-unresolved"},"sourceRoot":root,"originalObjective":objective,"originalSourceProgramDigest":original_digest,"originalSourcePreserved":true,"originalMemoizationAlgorithmProvided":false,"program":candidate,"mechanismDigest":digest("control.target-source-program",&candidate)?,"architecture":architecture,"actualAlternativeCacheComparison":cache_choice,"complete":qualified,"objectiveComplete":false,"prospectiveEvaluation":evaluation,"actualMatchedIndependentOriginalSourceCases":exact,"actualOriginalSuccessfulSourceMismatches":failures,"actualMeasuredNativeWorkAndStepImprovement":improvement,"sourceSuccessfulDefinedAcyclicDomainQualificationOnly":true,"globalBehavioralEquivalenceClaimed":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
