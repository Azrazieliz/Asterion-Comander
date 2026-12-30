//! Explicit continuations for arbitrary closed owned recursive source
//! procedures, including recursion whose later arguments, branches or
//! collection extents depend on an earlier recursive result. Generate a
//! specialized instruction graph rather than an interpreted user program or
//! predefined recurrence family. The resulting source is a finite native
//! state machine; every continuation preserves the actual lexical scope,
//! prior values, active call identity and exact per-invocation result cache.
use super::{analysis,program};
use super::finite_domain_program_synthesis as ir;
use ir::{c,v,g,at,int,cmp,iff,arr,call,bind,map,filter,len};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
type Fns=BTreeMap<String,Value>;
fn escape(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn rec(fields:Vec<(&str,Value)>)->Value{json!({"op":"record","fields":fields.into_iter().collect::<BTreeMap<_,_>>()})}
fn obj(fields:BTreeMap<String,Value>)->Value{json!({"op":"record","fields":fields})}
fn cat(xs:Vec<Value>)->Value{if xs.is_empty(){c(json!([]))}else if xs.len()==1{xs.into_iter().next().unwrap()}else{json!({"op":"concat","args":xs})}}
fn raw_eq(x:Value,y:Value)->Value{cmp("in",x,arr(vec![y]))}
fn not(x:Value)->Value{iff(x,c(json!(false)),c(json!(true)))}
fn check(condition:Value,value:Value,code:&str)->Value{json!({"op":"assert","condition":condition,"value":value,"code":code})}
fn overwrite(field:&str,value:Value,env:Value)->Value{let fields=BTreeMap::from([(field.to_owned(),value)]);json!({"op":"merge","replace":true,"args":[env,obj(fields)]})}
fn local(vv:Value,name:&str)->Value{g(vv,&format!("/{}",escape(name)))}
fn frame(label:usize,env:Value,data:Value)->Value{rec(vec![("label",c(json!(label))),("env",env),("data",data)])}
fn simple_frame(label:usize,env:Value)->Value{frame(label,env,c(Value::Null))}
fn env()->Value{g(v("continuation_frame"),"/env")}
fn data()->Value{g(v("continuation_frame"),"/data")}
fn tasks()->Value{v("continuation_tasks")}
fn values()->Value{v("continuation_values")}
fn cache()->Value{v("continuation_cache")}
fn active()->Value{v("continuation_active")}
fn state(tasks:Value,values:Value,cache:Value,active:Value)->Value{rec(vec![("tasks",tasks),("values",values),("cache",cache),("active",active)])}
fn next(tasks:Value,values:Value)->Value{state(tasks,values,cache(),active())}
fn push_value(x:Value)->Value{next(tasks(),cat(vec![values(),arr(vec![x])]))}
fn length_minus(xs:Value,n:usize)->Value{int("sub",len(xs),c(json!(n)))}
fn trim_tail(xs:Value,n:usize,label:&str)->Value{if n==0{xs}else{filter(xs.clone(),&format!("{label}_row"),&format!("{label}_index"),cmp("lt",v(&format!("{label}_index")),length_minus(xs,n)))}}
fn last(xs:Value)->Value{at(xs.clone(),length_minus(xs,1))}
fn current()->Value{last(values())}
fn popped()->Value{trim_tail(values(),1,"continuation_pop")}
fn prior(n:usize,i:usize)->Value{at(values(),int("add",length_minus(values(),n),c(json!(i))))}
fn schedule(labels:&[usize],after:usize)->Value{
 let mut pending=vec![simple_frame(after,env())];for id in labels.iter().rev(){pending.push(simple_frame(*id,env()));}
 next(cat(vec![tasks(),arr(pending)]),values())
}
fn calls(node:&Value,out:&mut BTreeSet<String>){match node{Value::Object(o)=>{if node["op"]=="const"{return;}if node["op"]=="call"{if let Some(n)=node["name"].as_str(){out.insert(n.into());}}for(k,x)in o{if k!="pattern"{calls(x,out);}}},Value::Array(a)=>for x in a{calls(x,out);},_=>{}}}
fn reach(roots:&BTreeSet<String>,graph:&BTreeMap<String,BTreeSet<String>>)->BTreeSet<String>{let mut seen=BTreeSet::new();let mut q=roots.iter().cloned().collect::<Vec<_>>();while let Some(n)=q.pop(){if seen.insert(n.clone()){q.extend(graph.get(&n).into_iter().flatten().cloned());}}seen}
fn affected(x:&Value,names:&BTreeSet<String>)->bool{let mut all=BTreeSet::new();calls(x,&mut all);!all.is_disjoint(names)}
fn replace_free(x:&Value,bound:&BTreeSet<String>,captured:&Value)->R<Value>{
 if x["op"]=="const"{return Ok(x.clone());}
 if x["op"]=="var"{let name=x["name"].as_str().ok_or("E_SOURCE: original lexical variable name")?;return Ok(if bound.contains(name){x.clone()}else{local(captured.clone(),name)});}
 let mut result=x.clone();
 // Leaf expressions may still contain nested native lexical binders.
 // Do not mistake a local binding for a captured variable.
 if let Some(op)=x["op"].as_str(){
  match op{
   "let"=>{let mut scope=bound.clone();for(i,row)in x["bindings"].as_array().ok_or("E_SOURCE: original let bindings")?.iter().enumerate(){result["bindings"][i]["value"]=replace_free(&row["value"],&scope,captured)?;scope.insert(row["name"].as_str().ok_or("E_SOURCE: original binding name")?.into());}result["body"]=replace_free(&x["body"],&scope,captured)?;return Ok(result);},
   "map"|"filter"|"fold"|"group"|"sort"|"unique"=>{result["value"]=replace_free(&x["value"],bound,captured)?;let mut scope=bound.clone();scope.insert(if matches!(op,"sort"|"unique"){"item"}else{x["itemName"].as_str().unwrap_or("item")}.into());
    if !matches!(op,"sort"|"unique"){scope.insert(x["indexName"].as_str().unwrap_or("index").into());}
    if op=="fold"{result["initial"]=replace_free(&x["initial"],bound,captured)?;scope.insert(x["accumulatorName"].as_str().unwrap_or("acc").into());}
    let key=if matches!(op,"group"|"sort"|"unique"){"key"}else{"body"};if let Some(body)=x.get(key){result[key]=replace_free(body,&scope,captured)?;}return Ok(result);
   },
   "iterate"=>{result["initial"]=replace_free(&x["initial"],bound,captured)?;result["maximum"]=replace_free(&x["maximum"],bound,captured)?;let mut scope=bound.clone();scope.insert(x["stateName"].as_str().unwrap_or("state").into());scope.insert(x["indexName"].as_str().unwrap_or("iteration").into());for k in ["condition","body"]{result[k]=replace_free(&x[k],&scope,captured)?;}return Ok(result);},
   // Native match returns its bindings as data; attempt returns a tagged
   // result. Only the exact value operand has the caller lexical scope.
   "match"|"attempt"=>{result["value"]=replace_free(&x["value"],bound,captured)?;return Ok(result);},
   _=>{}
  }
 }
 match &mut result{Value::Object(o)=>for(k,v)in o{if k!="pattern"{*v=replace_free(v,bound,captured)?;}},Value::Array(a)=>for v in a{*v=replace_free(v,bound,captured)?;},_=>{}}
 Ok(result)
}
fn substitute_paths(x:&Value,paths:&[String],remaining:usize,captured:&Value)->R<Value>{
 let mut node=replace_free(x,&BTreeSet::new(),captured)?;
 for(i,p)in paths.iter().enumerate(){*node.pointer_mut(p).ok_or("E_INTEGRITY: original strict operand path missing")?=prior(remaining,i);}
 Ok(node)
}
fn child_paths(x:&Value,path:&str,out:&mut Vec<(String,Value)>){
 if x["op"].as_str().is_some(){out.push((path.into(),x.clone()));return;}
 match x{Value::Object(o)=>for(k,v)in o{child_paths(v,&format!("{path}/{}",escape(k)),out);},Value::Array(a)=>for(i,v)in a.iter().enumerate(){child_paths(v,&format!("{path}/{i}"),out);},_=>{}}
}
fn atomic_scope(x:&Value)->bool{matches!(x["op"].as_str(),Some("attempt"|"match"|"group"|"sort"|"unique"))||x["op"]=="get"&&x.get("default").is_some()}
fn structural_yield(x:&Value,names:&BTreeSet<String>)->bool{
 if x["op"]=="const"||atomic_scope(x){return false;}if matches!(x["op"].as_str(),Some("let"|"if"|"assert"|"and"|"or"|"map"|"filter"|"fold"|"iterate"))||x["op"]=="call"&&x["name"].as_str().is_some_and(|n|names.contains(n)){return true;}
 match x{Value::Object(o)=>o.iter().any(|(key,v)|key!="pattern"&&structural_yield(v,names)),Value::Array(a)=>a.iter().any(|v|structural_yield(v,names)),_=>false}
}
struct Lower<'a>{affected:BTreeSet<String>,memoized:BTreeSet<String>,resumable:bool,instruction_limit:usize,atomic_regions:Vec<Value>,source:&'a serde_json::Map<String,Value>,entries:BTreeMap<String,usize>,instructions:Vec<Option<Value>>,origin:Vec<Value>,recursive_sites:usize,cancel:&'a AtomicBool}
impl Lower<'_>{
 fn reserve(&mut self,site:&str,role:&str)->R<usize>{
  if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native source continuation compilation".into());}
  if self.instructions.len()>=self.instruction_limit{return Err("E_RESOURCE: native continuation source instruction extent".into());}
  let id=self.instructions.len();self.instructions.push(None);self.origin.push(json!({"label":id,"originalSourcePath":site,"continuationRole":role}));Ok(id)
 }
 fn put(&mut self,id:usize,body:Value)->R<()>{let slot=self.instructions.get_mut(id).ok_or("E_INTEGRITY: undefined continuation label")?;if slot.replace(body).is_some(){return Err("E_INTEGRITY: source continuation label assigned twice".into());}Ok(())}
 fn expr(&mut self,x:&Value,site:&str,depth:usize)->R<usize>{let id=self.reserve(site,"evaluate")?;self.compile_into(id,x,site,depth)?;Ok(id)}
 fn compile_into(&mut self,id:usize,x:&Value,site:&str,depth:usize)->R<()>{
  if depth>256{return Err("E_RESOURCE: original source continuation syntax depth".into());}
  if self.resumable&&atomic_scope(x){self.atomic_regions.push(json!({"actualOriginalSourcePath":site,"actualAtomicSourceOperation":x["op"],"actualOriginalErrorOrOrderingBoundaryPreserved":true,"actualFineGrainedContinuationInsideBoundaryUnresolved":true}));return self.put(id,push_value(replace_free(x,&BTreeSet::new(),&env())?));}
  if if self.resumable{!structural_yield(x,&self.affected)}else{!affected(x,&self.affected)}{return self.put(id,push_value(replace_free(x,&BTreeSet::new(),&env())?));}
  let op=x["op"].as_str().ok_or("E_SOURCE: affected original source node has no operation")?;
  match op{
   "if"=>{let guard=self.expr(&x["condition"],&format!("{site}/condition"),depth+1)?;let yes=self.expr(&x["then"],&format!("{site}/then"),depth+1)?;let no=self.expr(&x["else"],&format!("{site}/else"),depth+1)?;let after=self.reserve(site,"select-after-recursive-condition")?;
    self.put(after,next(cat(vec![tasks(),arr(vec![iff(current(),simple_frame(yes,env()),simple_frame(no,env()))])]),popped()))?;self.put(id,schedule(&[guard],after))
   },
   "and"|"or"=>{
    let items=x["items"].as_array().ok_or("E_SOURCE: original logical operands")?;
    let mut expanded=c(json!(op=="and"));
    for e in items.iter().rev(){expanded=if op=="and"{iff(e.clone(),expanded,c(json!(false)))}else{iff(e.clone(),c(json!(true)),expanded)};}
    self.compile_into(id,&expanded,site,depth+1)
   },
   "assert"=>{let guard=self.expr(&x["condition"],&format!("{site}/condition"),depth+1)?;let value=self.expr(&x["value"],&format!("{site}/value"),depth+1)?;let after=self.reserve(site,"assert-after-recursive-condition")?;
    let code=x["code"].as_str().unwrap_or("E_ORIGINAL_SOURCE_ASSERTION");
    self.put(after,check(current(),next(cat(vec![tasks(),arr(vec![simple_frame(value,env())])]),popped()),code))?;self.put(id,schedule(&[guard],after))
   },
   "let"=>{
    let bindings=x["bindings"].as_array().ok_or("E_SOURCE: original let bindings")?;
    let mut following=self.expr(&x["body"],&format!("{site}/body"),depth+1)?;
    for(i,row)in bindings.iter().enumerate().rev(){let name=row["name"].as_str().ok_or("E_SOURCE: original lexical binding identity")?;let child=self.expr(&row["value"],&format!("{site}/bindings/{i}/value"),depth+1)?;
     let after=self.reserve(site,"install-recursive-result-lexical-binding")?;
     self.put(after,next(cat(vec![tasks(),arr(vec![simple_frame(following,overwrite(name,current(),env()))])]),popped()))?;
     let stage=self.reserve(site,"evaluate-sequential-let-binding")?;self.put(stage,schedule(&[child],after))?;following=stage;
    }
    self.put(id,next(cat(vec![tasks(),arr(vec![simple_frame(following,env())])]),values()))
   },
   "call" if x["name"].as_str().is_some_and(|s|self.affected.contains(s))=>self.recursive_call(id,x,site,depth),
   "map"|"filter"|"fold"=>self.collection(id,x,site,depth),
   "iterate"=>self.iteration(id,x,site,depth),
   // These operations have conditional evaluation, variable binding or
   // structured failure semantics. An affected call within them is not
   // admitted as an eager strict operand.
   "match"|"attempt"|"group"|"sort"|"unique"=>Err(format!("E_UNSUPPORTED: original recursive continuation for {op} requires a distinct evaluation-order rule")),
   "get" if x.get("default").is_some()=>Err("E_UNSUPPORTED: recursive dynamic get/default requires original missing-value continuation".into()),
   // Actual native strict operators, never arbitrary guessed effectful ops.
   "call"|"record"|"array"|"object"|"merge"|"get"|"at"|"length"|"range"|"concat"|"integer"|"number"|"arithmetic"|"compare"|"not"|"keys"|"entries"|"slice"|"text.chars"|"text.join"|"text.split"|"text.trim"|"text.replace"|"text.lower"|"text.upper"|"text.contains"|"text.starts_with"|"text.ends_with"|"text.substring"|"linear.solve"=>{
    let mut children=vec![];for(k,v)in x.as_object().ok_or("E_SOURCE: original strict node")?{if k!="op"&&k!="pattern"{child_paths(v,&format!("/{}",escape(k)),&mut children);}}
    if children.is_empty(){return Err("E_INTEGRITY: affected original strict operator has no operand".into());}
    let mut labels=vec![];for(path,v)in &children{labels.push(self.expr(v,&format!("{site}{path}"),depth+1)?);}
    let paths=children.into_iter().map(|(p,_)|p).collect::<Vec<_>>();let count=paths.len();let expression=substitute_paths(x,&paths,count,&env())?;
    let after=self.reserve(site,"reduce-strict-operator-after-recursive-operands")?;
    self.put(after,next(tasks(),cat(vec![trim_tail(values(),count,"continuation_reduce"),arr(vec![expression])])))?;
    self.put(id,schedule(&labels,after))
   },
   _ if self.resumable=>{self.atomic_regions.push(json!({"actualOriginalSourcePath":site,"actualAtomicSourceOperation":op,"actualFineGrainedEvaluationOrderUnresolved":true}));self.put(id,push_value(replace_free(x,&BTreeSet::new(),&env())?))},
   _=>Err(format!("E_UNSUPPORTED: original recursive source operator {op} has no established continuation evaluation order"))
  }
 }
 fn recursive_call(&mut self,id:usize,x:&Value,site:&str,depth:usize)->R<()>{
  let name=x["name"].as_str().ok_or("E_SOURCE: original recursive function identity")?.to_owned();
  let entry=*self.entries.get(&name).ok_or("E_INTEGRITY: original recursive function entry missing")?;
  let params=self.source[&name]["parameters"].as_array().ok_or("E_SOURCE: original recursive formal arguments")?.iter().map(|v|v.as_str().map(str::to_owned).ok_or("E_SOURCE: original recursive formal".to_owned())).collect::<R<Vec<_>>>()?;
  let args=x["args"].as_array().ok_or("E_SOURCE: original recursive actual arguments")?;if params.len()!=args.len(){return Err("E_INTEGRITY: actual recursive source arity changed".into());}
  let mut labels=vec![];for(i,arg)in args.iter().enumerate(){labels.push(self.expr(arg,&format!("{site}/args/{i}"),depth+1)?);}
  self.recursive_sites+=1;let count=args.len();let after=self.reserve(site,"dispatch-recursive-call-after-dynamic-arguments")?;
  let task=rec(vec![("function",c(json!(name))),("arguments",arr((0..count).map(|i|prior(count,i)).collect()))]);
  let assigned=obj(params.into_iter().enumerate().map(|(i,k)|(k,prior(count,i))).collect());
  if !self.memoized.contains(&name){let base=trim_tail(values(),count,"continuation_ordinary_call_args");self.put(after,next(cat(vec![tasks(),arr(vec![simple_frame(entry,assigned)])]),base))?;return self.put(id,schedule(&labels,after));}
  let done=self.reserve(site,"return-and-memoize-original-call")?;
  let checked=filter(cache(),"continuation_cache_row","continuation_cache_position",raw_eq(g(v("continuation_cache_row"),"/task"),v("continuation_call_identity")));
  let base=trim_tail(values(),count,"continuation_call_args");
  let existing=next(tasks(),cat(vec![base.clone(),arr(vec![g(at(v("continuation_cached"),c(json!(0))),"/value")])]));
  let dispatch=state(cat(vec![tasks(),arr(vec![frame(done,env(),v("continuation_call_identity")),simple_frame(entry,assigned)])]),base,cache(),cat(vec![active(),arr(vec![v("continuation_call_identity")])]));
  let miss=check(not(cmp("in",v("continuation_call_identity"),active())),dispatch,"E_ORIGINAL_RECURSIVE_CALL_CYCLE");
  self.put(after,bind(vec![("continuation_call_identity",task),("continuation_cached",checked)],iff(cmp("gt",len(v("continuation_cached")),c(json!(0))),existing,miss)))?;
  let result=state(tasks(),values(),cat(vec![cache(),arr(vec![rec(vec![("task",data()),("value",current())])])]),trim_tail(active(),1,"continuation_active_pop"));
  self.put(done,check(raw_eq(last(active()),data()),result,"E_RECURSIVE_CONTINUATION_RETURN_IDENTITY"))?;
  self.put(id,schedule(&labels,after))
 }
 fn collection(&mut self,id:usize,x:&Value,site:&str,depth:usize)->R<()>{
  let op=x["op"].as_str().ok_or("E_SOURCE: collection continuation source operation")?;
  let item=x["itemName"].as_str().unwrap_or("item");let index=x["indexName"].as_str().unwrap_or("index");let accum=x["accumulatorName"].as_str().unwrap_or("acc");
  let collection=self.expr(&x["value"],&format!("{site}/value"),depth+1)?;
  let mut labels=vec![collection];if op=="fold"{labels.push(self.expr(&x["initial"],&format!("{site}/initial"),depth+1)?);}
  let body=self.expr(&x["body"],&format!("{site}/body"),depth+1)?;
  let initialize=self.reserve(site,"initialize-collection-after-recursive-extent")?;
  let loop_head=self.reserve(site,"resume-collection-loop")?;
  let loop_end=self.reserve(site,"consume-recursive-collection-body-result")?;
  let packed=|seq:Value,i:Value,acc:Value|rec(vec![("sequence",seq),("index",i),("accumulator",acc)]);
  // The actual native map performs collection representation validation.
  // Never iterate over object keys or a string as if it were the source array.
  let actual_sequence=prior(labels.len(),0);let sequence=if self.resumable{let pattern=json!({"op":"match","value":actual_sequence.clone(),"pattern":{"$var":"continuation_original_collection","$type":"array"}});check(g(pattern,"/matched"),actual_sequence,"E_ORIGINAL_SOURCE_COLLECTION_TYPE")}else{map(actual_sequence,"continuation_collection_identity",v("continuation_collection_identity"))};
  let initial=if op=="fold"{prior(2,1)}else{c(json!([]))};
  self.put(initialize,next(cat(vec![tasks(),arr(vec![frame(loop_head,env(),packed(sequence,c(json!(0)),initial))])]),trim_tail(values(),labels.len(),"continuation_collection_init")))?;
  let seq=g(data(),"/sequence");let i=g(data(),"/index");let acc=g(data(),"/accumulator");
  let selected=at(seq.clone(),i.clone());let local=overwrite(index,i.clone(),overwrite(item,selected.clone(),env()));
  let local=if op=="fold"{overwrite(accum,acc.clone(),local)}else{local};
  let step=next(cat(vec![tasks(),arr(vec![frame(loop_end,env(),data()),simple_frame(body,local)])]),values());
  self.put(loop_head,iff(cmp("lt",i.clone(),len(seq.clone())),step,push_value(acc.clone())))?;
  let result=match op{"fold"=>current(),"map"=>cat(vec![acc.clone(),arr(vec![current()])]),"filter"=>iff(current(),cat(vec![acc.clone(),arr(vec![selected])]),acc.clone()),_=>return Err("E_INTEGRITY: unknown original collection continuation".into())};
  self.put(loop_end,next(cat(vec![tasks(),arr(vec![frame(loop_head,env(),packed(seq,int("add",i,c(json!(1))),result))])]),popped()))?;
  self.put(id,schedule(&labels,initialize))
 }
 fn iteration(&mut self,id:usize,x:&Value,site:&str,depth:usize)->R<()>{
  let state_name=x["stateName"].as_str().unwrap_or("state");let index_name=x["indexName"].as_str().unwrap_or("iteration");
  if state_name==index_name||state_name.is_empty()||index_name.is_empty(){return Err("E_SOURCE: invalid distinct original iteration lexical bindings".into());}
  let initial=self.expr(&x["initial"],&format!("{site}/initial"),depth+1)?;let maximum=self.expr(&x["maximum"],&format!("{site}/maximum"),depth+1)?;
  let condition=self.expr(&x["condition"],&format!("{site}/condition"),depth+1)?;let transition=self.expr(&x["body"],&format!("{site}/body"),depth+1)?;
  let initialize=self.reserve(site,"initialize-dynamic-recursive-iteration")?;let loop_head=self.reserve(site,"resume-original-iterate-condition")?;
  let decision=self.reserve(site,"select-iterate-step-after-recursive-condition")?;let advance=self.reserve(site,"advance-original-iterate-after-recursive-body")?;
  let packed=|value:Value,i:Value,max:Value|rec(vec![("value",value),("index",i),("maximum",max)]);
  // Validate original maximum using native iterate itself, not a coerced
  // integer or invented cap. This zero-body validator has no source effects.
  let validated=json!({"op":"iterate","stateName":"continuation_validate_state","indexName":"continuation_validate_index","initial":c(Value::Null),"maximum":prior(2,1),"condition":c(json!(false)),"body":c(Value::Null)});
  let init=check(g(validated,"/complete"),next(cat(vec![tasks(),arr(vec![frame(loop_head,env(),packed(prior(2,0),c(json!(0)),prior(2,1)))])]),trim_tail(values(),2,"continuation_loop_init")),"E_ORIGINAL_ITERATION_MAXIMUM");
  self.put(initialize,init)?;
  let value=g(data(),"/value");let i=g(data(),"/index");let max=g(data(),"/maximum");
  let local=overwrite(index_name,i.clone(),overwrite(state_name,value.clone(),env()));
  self.put(loop_head,next(cat(vec![tasks(),arr(vec![frame(decision,env(),data()),simple_frame(condition,local.clone())])]),values()))?;
  let end=|complete:bool|next(tasks(),cat(vec![popped(),arr(vec![rec(vec![("state",value.clone()),("iterations",i.clone()),("complete",c(json!(complete)))])])]));
  let body=next(cat(vec![tasks(),arr(vec![frame(advance,env(),data()),simple_frame(transition,local)])]),popped());
  self.put(decision,iff(current(),iff(raw_eq(i.clone(),max.clone()),end(false),body),end(true)))?;
  self.put(advance,next(cat(vec![tasks(),arr(vec![frame(loop_head,env(),packed(current(),int("add",i,c(json!(1))),max))])]),popped()))?;
  self.put(id,schedule(&[initial,maximum],initialize))
 }
}
fn dispatch(labels:&[(usize,String)],label:Value)->Value{
 if labels.is_empty(){return check(c(json!(false)),c(Value::Null),"E_RECURSIVE_CONTINUATION_LABEL");}
 if labels.len()==1{let(id,name)=&labels[0];return check(raw_eq(label,c(json!(id))),call(name,vec![v("continuation_frame"),tasks(),values(),cache(),active()]),"E_RECURSIVE_CONTINUATION_LABEL");}
 let middle=labels.len()/2;iff(cmp("lt",label.clone(),c(json!(labels[middle].0))),dispatch(&labels[..middle],label.clone()),dispatch(&labels[middle..],label))
}
pub(super) fn contains_recursion(source:&Value)->bool{
 let Some(original)=source["functions"].as_object()else{return false;};let graph=original.iter().map(|(name,f)|{let mut edges=BTreeSet::new();calls(&f["body"],&mut edges);(name.clone(),edges)}).collect::<BTreeMap<_,_>>();
 let mut roots=BTreeSet::new();calls(&source["body"],&mut roots);reach(&roots,&graph).iter().any(|n|graph.get(n).is_some_and(|edges|reach(edges,&graph).contains(n)))
}
pub(super) fn compile(source:&Value,maximum:u64,cancel:&AtomicBool)->R<(Value,Value)>{
 analysis::pure_closed(source)?;
 if maximum==0||maximum>1_000_000{return Err("E_RESOURCE: actual continuation work-admission extent".into());}
 let original=source.get("functions").and_then(Value::as_object).ok_or("E_SOURCE: original source function inventory")?;
 let graph=original.iter().map(|(name,f)|{let mut edges=BTreeSet::new();calls(&f["body"],&mut edges);(name.clone(),edges)}).collect::<BTreeMap<_,_>>();
 let mut roots=BTreeSet::new();calls(&source["body"],&mut roots);let reachable=reach(&roots,&graph);
 let cyclic=reachable.iter().filter(|n|graph.get(*n).is_some_and(|edges|reach(edges,&graph).contains(*n))).cloned().collect::<BTreeSet<_>>();
 if cyclic.is_empty(){return Err("E_GAP: original source has no reachable recursive component".into());}
 let affected=reachable.iter().filter(|n|cyclic.contains(*n)||graph.get(*n).is_some_and(|edges|!reach(edges,&graph).is_disjoint(&cyclic))).cloned().collect::<BTreeSet<_>>();
 // Capture variables must not collide with any original lexical declaration.
 // The existing source is not rewritten or silently given a different scope.
 let source_text=source.to_string();if source_text.contains("\"continuation_frame\""){return Err("E_UNSUPPORTED: original source captures reserved continuation evaluator formal identity".into());}
 let mut prefix="native_source_continuation".to_owned();while source_text.contains(&prefix){prefix.push('_');}
 let mut lower=Lower{affected:affected.clone(),memoized:affected.clone(),resumable:false,instruction_limit:32768,atomic_regions:vec![],source:original,entries:BTreeMap::new(),instructions:vec![],origin:vec![],recursive_sites:0,cancel};
 for name in &affected{let id=lower.reserve(&format!("/functions/{}/body",escape(name)),"original-recursive-function-entry")?;lower.entries.insert(name.clone(),id);}
 for name in &affected{let entry=lower.entries[name];lower.compile_into(entry,&original[name]["body"],&format!("/functions/{}/body",escape(name)),0)?;}
 let root=lower.expr(&source["body"],"/body",0)?;
 let mut functions=Fns::new();for name in reachable.difference(&affected){functions.insert(name.clone(),original[name].clone());}
 let mut labels=vec![];for(i,body)in lower.instructions.into_iter().enumerate(){let body=body.ok_or("E_INTEGRITY: unassigned original continuation instruction")?;let name=format!("{prefix}_{i}");labels.push((i,name.clone()));functions.insert(name,json!({"parameters":["continuation_frame","continuation_tasks","continuation_values","continuation_cache","continuation_active"],"body":body}));}
 let dispatch_name=format!("{prefix}_dispatch");
 functions.insert(dispatch_name.clone(),json!({"parameters":["continuation_frame","continuation_tasks","continuation_values","continuation_cache","continuation_active"],"body":dispatch(&labels,g(v("continuation_frame"),"/label"))}));
 let machine=v("continuation_machine");let stack=g(machine.clone(),"/tasks");
 let step=call(&dispatch_name,vec![last(stack.clone()),trim_tail(stack.clone(),1,"continuation_frame_pop"),g(machine.clone(),"/values"),g(machine.clone(),"/cache"),g(machine.clone(),"/active")]);
 let outcome=json!({"op":"iterate","stateName":"continuation_machine","indexName":"continuation_machine_step","initial":state(arr(vec![simple_frame(root,c(json!({}))) ]),c(json!([])),c(json!([])),c(json!([]))),"maximum":c(json!(maximum)),"condition":cmp("gt",len(stack),c(json!(0))),"body":step});
 let done=v("continuation_finished");let final_state=g(done.clone(),"/state");let result=g(final_state.clone(),"/values");
 let complete=check(g(done,"/complete"),check(cmp("eq",len(result.clone()),c(json!(1))),check(cmp("eq",len(g(final_state,"/active")),c(json!(0))),at(result,c(json!(0))),"E_RECURSIVE_CONTINUATION_ACTIVE_FRAME"),"E_RECURSIVE_CONTINUATION_STACK_RESULT"),"E_RECURSIVE_CONTINUATION_WORK_EXHAUSTED");
 let candidate=program(bind(vec![("continuation_finished",outcome)],complete),&functions);analysis::pure_closed(&candidate)?;
 Ok((candidate,json!({"actualOriginalRecursiveCallComponents":cyclic,"actualOriginalAffectedCallableClosure":affected,"actualNativeInstructionCount":labels.len(),"actualRecursiveCallSites":lower.recursive_sites,"actualOriginalSourceContinuationInstructions":lower.origin,"maximumContinuationTransitions":maximum,"actualDynamicRecursiveResultDependentCallArguments":true,"actualDynamicRecursiveResultDependentBranchGuards":true,"actualDynamicRecursiveCollectionExtentAndCarriedAccumulation":true,"actualDynamicRecursiveIterateGuardAndTransition":true,"actualExplicitSourceContinuationStack":true,"actualScopedMemoizationIdentity":"original callable symbol plus exact original JSON argument tuple, cache restricted to one immutable original input","actualRecursiveCycleDetection":"active exact original call identity, never returned as normal output","actualNativeCallStackNoLongerCarriesOriginalRecursiveComponent":true,"completeOriginalSourceOperationCoverage":false,"actualDefinedAdmittedSourceDomainOnly":true})))
}

/// Generate a native executable continuation for an arbitrary owned strict
/// source program. Unlike the historical recursion-only entry, interruption
/// returns the actual live lexical stack and resumes without reexecuting
/// completed instructions. A quantum is not a permanent computation limit.
pub(super) fn compile_resumable(source:&Value,instruction_limit:usize,cancel:&AtomicBool)->R<(Value,Value)>{
 analysis::pure_closed(source)?;if source["numericPolicy"]!="strict-reference-v1"||instruction_limit==0{return Err("E_SCOPE: original strict native computation and source compiler grant required".into());}
 let source_pin=super::digest("control.target-source-program",source)?;let mut rewritten=source.clone();
 // The original input remains immutable across every continuation step.
 // Rebase actual analyzed input operations, never constant JSON examples.
 let(nodes,_)=analysis::inspect_nodes(source,None)?;for node in nodes{if node.operation=="input"{let target=rewritten.pointer_mut(&node.path).ok_or("E_INTEGRITY: exact continuation input path")?;let path=target["path"].as_str().unwrap_or("");let rebased=format!("/originalInput{path}");target["path"]=json!(rebased);}}
 let original=rewritten["functions"].as_object().ok_or("E_SOURCE: original native function inventory")?;
 let graph=original.iter().map(|(name,f)|{let mut edges=BTreeSet::new();calls(&f["body"],&mut edges);(name.clone(),edges)}).collect::<BTreeMap<_,_>>();
 let mut roots=BTreeSet::new();calls(&rewritten["body"],&mut roots);let reachable=reach(&roots,&graph);
 let cyclic=reachable.iter().filter(|n|graph.get(*n).is_some_and(|e|reach(e,&graph).contains(*n))).cloned().collect::<BTreeSet<_>>();
 let source_text=rewritten.to_string();if source_text.contains("\"continuation_frame\""){return Err("E_UNSUPPORTED: original source lexical identity collides with continuation formal".into());}
 let mut prefix="native_source_resumable".to_owned();while source_text.contains(&prefix){prefix.push('_');}
 let mut lower=Lower{affected:reachable.clone(),memoized:cyclic.clone(),resumable:true,instruction_limit,atomic_regions:vec![],source:original,entries:BTreeMap::new(),instructions:vec![],origin:vec![],recursive_sites:0,cancel};
 for name in &reachable{let id=lower.reserve(&format!("/functions/{}/body",escape(name)),"original-resumable-function-entry")?;lower.entries.insert(name.clone(),id);}
 for name in &reachable{let entry=lower.entries[name];lower.compile_into(entry,&original[name]["body"],&format!("/functions/{}/body",escape(name)),0)?;}
 let root=lower.expr(&rewritten["body"],"/body",0)?;
 // Some source operators are indivisible because they own lazy error or
 // ordering semantics. Their original callable closures remain available;
 // do not falsely claim cancellation inside such an atomic source boundary.
 let mut functions=reachable.iter().map(|n|(n.clone(),original[n].clone())).collect::<Fns>();
 let mut labels=vec![];for(i,body)in lower.instructions.into_iter().enumerate(){let body=body.ok_or("E_INTEGRITY: undefined original resumable instruction")?;let name=format!("{prefix}_{i}");labels.push((i,name.clone()));functions.insert(name,json!({"parameters":["continuation_frame","continuation_tasks","continuation_values","continuation_cache","continuation_active"],"body":body}));}
 let dispatch_name=format!("{prefix}_dispatch");
 functions.insert(dispatch_name.clone(),json!({"parameters":["continuation_frame","continuation_tasks","continuation_values","continuation_cache","continuation_active"],"body":dispatch(&labels,g(v("continuation_frame"),"/label"))}));
 let architecture_pin=super::digest("control.source-resumable-continuation-architecture",&json!({"sourceProgramIdentity":source_pin,"rootLabel":root,"instructionFunctions":functions}))?;
 let input=|path:&str|json!({"op":"input","path":path});let cursor=v("resumable_original_cursor");
 let fresh=state(arr(vec![simple_frame(root,c(json!({}))) ]),c(json!([])),c(json!([])),c(json!([])));
 let same_source=cmp("eq",g(cursor.clone(),"/sourceProgramIdentity"),c(json!(source_pin)));
 let same_input=raw_eq(g(cursor.clone(),"/originalInput"),input("/originalInput"));let same_architecture=cmp("eq",g(cursor.clone(),"/continuationArchitectureIdentity"),c(json!(architecture_pin)));
 let resumed=check(same_source,check(same_architecture,check(same_input,check(cmp("ge",g(cursor.clone(),"/totalTransitions"),c(json!(0))),g(cursor.clone(),"/machine"),"E_RESUMABLE_TRANSITION_COUNT"),"E_RESUMABLE_ORIGINAL_INPUT_CHANGED"),"E_RESUMABLE_CONTINUATION_ARCHITECTURE_CHANGED"),"E_RESUMABLE_ORIGINAL_SOURCE_CHANGED");
 let is_initial=raw_eq(cursor.clone(),c(Value::Null));let initial=iff(is_initial.clone(),fresh,resumed);
 let previous=iff(is_initial,c(json!(0)),g(cursor,"/totalTransitions"));
 let machine=v("continuation_machine");let stack=g(machine.clone(),"/tasks");
 let step=call(&dispatch_name,vec![last(stack.clone()),trim_tail(stack.clone(),1,"resumable_frame_pop"),g(machine.clone(),"/values"),g(machine.clone(),"/cache"),g(machine.clone(),"/active")]);
 let outcome=json!({"op":"iterate","stateName":"continuation_machine","indexName":"continuation_machine_step","initial":initial,"maximum":check(cmp("gt",input("/stepBudget"),c(json!(0))),input("/stepBudget"),"E_RESUMABLE_POSITIVE_QUANTUM_REQUIRED"),"condition":cmp("gt",len(stack),c(json!(0))),"body":step});
 let done=v("resumable_quantum_outcome");let final_state=g(done.clone(),"/state");let values=g(final_state.clone(),"/values");let total=int("add",previous,g(done.clone(),"/iterations"));
 let completed=rec(vec![("state",c(json!("completed"))),("result",check(cmp("eq",len(values.clone()),c(json!(1))),check(cmp("eq",len(g(final_state.clone(),"/active")),c(json!(0))),at(values,c(json!(0))),"E_RESUMABLE_ACTIVE_FRAME"),"E_RESUMABLE_RESULT_STACK")),("cursor",c(Value::Null)),("transitions",g(done.clone(),"/iterations")),("totalTransitions",total.clone())]);
 let checkpoint=rec(vec![("sourceProgramIdentity",c(json!(source_pin))),("continuationArchitectureIdentity",c(json!(architecture_pin))),("originalInput",input("/originalInput")),("machine",final_state),("totalTransitions",total.clone())]);
 let suspended=rec(vec![("state",c(json!("suspended"))),("result",c(Value::Null)),("cursor",checkpoint),("transitions",g(done.clone(),"/iterations")),("totalTransitions",total)]);
 let body=bind(vec![("resumable_original_cursor",input("/cursor")),("resumable_quantum_outcome",outcome)],iff(g(done,"/complete"),completed,suspended));
 let candidate=program(body,&functions);analysis::pure_closed(&candidate)?;
 Ok((candidate,json!({"actualOriginalSourceProgramIdentity":source_pin,"actualExactContinuationArchitectureIdentity":architecture_pin,"actualOriginalReachableCallables":reachable,"actualOriginalRecursiveCallComponents":cyclic,"actualOriginalSourceContinuationInstructions":lower.origin,"actualNativeInstructionCount":labels.len(),"actualOriginalSourceAtomicEvaluationBoundaries":lower.atomic_regions,"actualAllSourceInstructionBoundariesInterruptible":false,"actualResumableLexicalCallsAndCollectionState":true,"actualOriginalInputIdentityCheckedEachQuantum":true,"actualPermanentTotalTransitionLimit":false,"actualPriorRuntimeCursorProvenanceRequired":true,"actualCursorContentNotIndependentBehaviorProof":true,"actualOriginalRuntimeEquivalenceEstablished":false,"externalEffectsAuthorized":false})))
}
