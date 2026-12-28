//! Source-owned receiver callbacks. Higher-order builtin operations preserve
//! original callback declaration, actual receiver state and lexical argument
//! order. They do not turn a bound method into an unrelated pure function or
//! substitute a predefined sorting/filtering result.
use super::*;
#[derive(Clone)]
pub(super) struct BoundAlias{method:String,assignment:(usize,usize)}
pub(super) fn bound_aliases(module:&Module,class:&Class,method:&Method)->BTreeMap<String,BoundAlias>{
 let mut writes=BTreeMap::<String,usize>::new();
 walk(&method.definition["body"],&mut |node|{
  if k(node)=="Name"&&matches!(k(&node["ctx"]),"Store"|"Del"){if let Some(n)=name(node){*writes.entry(n.to_owned()).or_default()+=1;}}
 });
 let mut out=BTreeMap::new();
 // A single, unconditional original lexical binding dominates its later
 // uses. Receiver rebinding and conditional callable identity require a
 // runtime object identity union rather than guesswork.
 for statement in method.definition["body"].as_array().into_iter().flatten(){
  if k(statement)!="Assign"{continue;}
  let Some(target)=statement["targets"].as_array().filter(|a|a.len()==1).and_then(|a|name(&a[0]))else{continue;};
  let Some(member)=attr(&statement["value"],&method.receiver)else{continue;};
  if writes.get(target)!=Some(&1)||!class.methods.get(member).is_some_and(|m|!m.property){continue;}
  let Some(assignment)=span(&module.source,statement)else{continue;};
  out.insert(target.into(),BoundAlias{method:member.into(),assignment});
 }
 out
}
#[derive(Clone)]
struct Plan{builtin:String,callback:String,call:Value,map_arity:usize}
impl Lower<'_>{
 pub(super) fn bound_alias_target(&self,target:&Value,value:&Value)->bool{
  let Some(n)=name(target)else{return false;};let Some(alias)=self.bound_aliases.get(n)else{return false;};
  attr(value,&self.method.receiver)==Some(alias.method.as_str())&&span(self.source(),target).is_some_and(|(a,z)|a>=alias.assignment.0&&z<=alias.assignment.1)
 }
 pub(super) fn bound_alias_call(&self,func:&Value)->Option<(ClassRef,String,Option<String>)>{
  let alias=self.bound_aliases.get(name(func)?)?;let (start,_)=span(self.source(),func)?;
  (start>=alias.assignment.1).then(||(self.class.reference.clone(),alias.method.clone(),None))
 }
 pub(super) fn bound_alias_escape(&self,v:&Value)->bool{name(v).is_some_and(|n|self.bound_aliases.contains_key(n))}
 fn builtin_name<'a>(&self,call:&'a Value)->Option<&'a str>{
  if k(call)!="Call"{return None;}let n=name(&call["func"])?;self.resources.unshadowed_builtin(n).then_some(n)
 }
 fn callback_plan(&self,v:&Value)->Option<Plan>{
  let direct=self.builtin_name(v)?;
  let (builtin,call)=if matches!(direct,"list"|"tuple"){
   let args=v["args"].as_array().filter(|a|a.len()==1)?;
   if v["keywords"].as_array().is_none_or(|a|!a.is_empty()){return None;}
   let inner=&args[0];let name=self.builtin_name(inner)?;
   if !matches!(name,"map"|"filter"){return None;}(name,inner)
  }else if matches!(direct,"sorted"|"min"|"max"){(direct,v)}else{return None;};
  let args=call["args"].as_array()?;
  let callback=if matches!(builtin,"map"|"filter"){args.first()?}else{&call["keywords"].as_array()?.iter().find(|k|k["arg"]=="key")?["value"]};
  let(_,symbol,member)=self.method_call(callback)?;
  if member.is_some(){return None;}
  let map_arity=if builtin=="map"{args.len().saturating_sub(1)}else{1};
  Some(Plan{builtin:builtin.into(),callback:symbol,call:call.clone(),map_arity})
 }
 pub(super) fn bound_callback_candidate(&self,v:&Value)->bool{self.callback_plan(v).is_some()}
 fn call_source_callback(&mut self,operation:&str,arguments:Vec<String>,pre:&mut Vec<String>)->String{
  let result=self.temp("actual_source_bound_callback");let args=std::iter::once(self.state.clone()).chain(arguments).collect::<Vec<_>>().join(", ");
  pre.push(format!("{result} = {operation}({args})"));pre.push(format!("{} = {result}['state']",self.state));
  self.propagate_owned_exception(&result,pre);format!("{result}['result']")
 }
 pub(super) fn bound_callback_expression(&mut self,v:&Value,pre:&mut Vec<String>)->R<Option<String>>{
  let Some(plan)=self.callback_plan(v)else{return Ok(None);};let builtin=plan.builtin.as_str();
  let original=plan.call["args"].as_array().ok_or("E_SCOPE: original callback invocation operands")?;
  let actual=if matches!(builtin,"map"|"filter"){&original[1..]}else{original};
  if actual.is_empty()||builtin=="sorted"&&actual.len()!=1||builtin=="filter"&&actual.len()!=1||actual.iter().any(|a|k(a)=="Starred"){return Err("E_TYPE: source callback builtin positional invocation".into());}
  let mut arguments=vec![];
  for item in actual{arguments.push(self.eager_value(item,pre)?);}
  let operation=self.operation_name(&self.class.reference.clone(),&plan.callback)?;
  let mut reverse="False".to_owned();let mut default=None;let mut seen=BTreeSet::new();
  for kw in plan.call["keywords"].as_array().ok_or("E_SCOPE: original callback invocation keywords")?{
   let name=kw["arg"].as_str().ok_or("E_SCOPE: source callback keyword expansion")?;
   if !seen.insert(name){return Err("E_TYPE: repeated source callback keyword".into());}
   match name{
    "key" if matches!(builtin,"sorted"|"min"|"max")=>{},
    "reverse" if builtin=="sorted"=>{let v=self.eager_value(&kw["value"],pre)?;reverse=format!("True if {v} else False");},
    "default" if matches!(builtin,"min"|"max")&&actual.len()==1=>default=Some(self.eager_value(&kw["value"],pre)?),
    _=>return Err(format!("E_TYPE: unsupported original callback option {name}")),
   }
  }
  let sequence=self.temp("original_callback_iterable");
  if builtin=="map"&&arguments.len()>1{
   let mut sequences=vec![];
   for argument in arguments{let seq=self.temp("source_callback_sequence");pre.push(format!("{seq} = __asterion_owned_virtual_source_value_sequence({argument}, False)"));sequences.push(seq);}
   pre.push(format!("{sequence} = __asterion_owned_virtual_source_value_zip({})",sequences.join(", ")));
  }else if arguments.len()==1{
   pre.push(format!("{sequence} = __asterion_owned_virtual_source_value_sequence({}, False)",arguments[0]));
  }else{pre.push(format!("{sequence} = [{}]",arguments.join(", ")));}
  let item=self.temp("original_callback_item");
  let output=self.temp("original_callback_output");
  let best_key=self.temp("original_callback_best_key");
  let found=self.temp("original_callback_best_present");
  if matches!(builtin,"min"|"max"){
   pre.push(format!("{found} = False"));pre.push(format!("{best_key} = None"));pre.push(format!("{output} = None"));
  }else{pre.push(format!("{output} = []"));}
  pre.push(format!("for {item} in {sequence}:"));
  let mut body=vec![];
  let call_args=if plan.map_arity>1{(0..plan.map_arity).map(|i|format!("{item}[{i}]")).collect()}else{vec![item.clone()]};
  let result=self.call_source_callback(&operation,call_args,&mut body);
  match builtin{
   "sorted"=>body.push(format!("{output} = {output} + [{{'key': {result}, 'value': {item}}}]")),
   "map"=>body.push(format!("{output} = {output} + [{result}]")),
   "filter"=>{body.push(format!("if {result}:"));body.push(format!("    {output} = {output} + [{item}]"));},
   "min"|"max"=>{
    let op=if builtin=="min"{"<"}else{">"};
    body.push(format!("if not {found} or ({result}) {op} {best_key}:"));
    body.push(format!("    {found} = True"));body.push(format!("    {best_key} = {result}"));body.push(format!("    {output} = {item}"));
   },
   _=>unreachable!(),
  }
  pre.extend(body.into_iter().map(|line|format!("    {line}")));
  if matches!(builtin,"min"|"max"){
   pre.push(format!("if not {found}:"));
   pre.push(if let Some(default)=default{format!("    {output} = {default}")}else{"    raise ValueError('min/max argument is an empty sequence')".into()});
  }
  if builtin=="sorted"{pre.push(format!("{output} = __asterion_owned_virtual_source_value_sorted_keyed({output}, ({reverse}))"));}
  Ok(Some(output))
 }
}
