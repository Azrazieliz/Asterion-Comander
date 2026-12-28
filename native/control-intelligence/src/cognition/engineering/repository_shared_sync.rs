//! Original synchronous iteration protocols through actual source class
//! dispatch. No fixed sequence is substituted for an arbitrary iterator.
//! The live receiver/world continues to be shared with source generators.
use super::*;
impl IdentityLower<'_>{
 pub(super) fn prepare_class_iter(&mut self,receiver:&str,class:&Key,pre:&mut Vec<String>)->R<(String,Role)>{
  if !self.has_receiver_method(class,"__iter__",false){return Err("E_SCOPE: original class lacks an admitted __iter__ protocol".into());}
  let iterator=self.invoke(class,"__iter__",Some(receiver),vec![],pre)?;let role=self.declared_method(class,"__iter__").map(|(_,m)|super::repository_shared_async::call_role(&m.definition,self.roles.result(class,"__iter__"))).unwrap_or(Role::Unknown);
  if matches!(role,Role::Awaitable(_)|Role::AsyncIterator(_)){return Err("E_SCOPE: original __iter__ returned an asynchronous object".into());}
  let captured=self.fresh("source_iterable_bound_iterator");pre.push(format!("{captured} = {iterator}"));Ok((captured,role))
 }
 pub(super) fn source_iterator_builtin(&mut self,call:&Value,pre:&mut Vec<String>)->R<Option<String>>{
  if k(call)!="Call"{return Ok(None);}let Some(builtin)=name(&call["func"]).filter(|n|matches!(*n,"iter"|"next")&&self.original_builtin(n))else{return Ok(None);};
  let args=call["args"].as_array().ok_or("E_SYNTAX: original source iteration builtin arguments")?;
  if args.is_empty()||args.len()>if builtin=="next"{2}else{1}||call["keywords"].as_array().is_none_or(|a|!a.is_empty()){return Ok(None);}
  let Some(class)=self.role(&args[0]).instance().cloned()else{return Ok(None);};
  let receiver=self.materialize(&args[0],pre)?;
  if builtin=="iter"{return self.prepare_class_iter(&receiver,&class,pre).map(|(value,_)|Some(value));}
  if !self.has_receiver_method(&class,"__next__",false){return Err("E_SCOPE: original source iterator lacks an admitted __next__ protocol".into());}
  if args.len()==1{return self.invoke(&class,"__next__",Some(&receiver),vec![],pre).map(Some);}
  let default=self.materialize(&args[1],pre)?;let result=self.fresh("source_iterator_next_default");let mut pull=vec![];let value=self.invoke(&class,"__next__",Some(&receiver),vec![],&mut pull)?;
  pre.push("try:".into());pre.extend(pull.into_iter().map(|line|format!("    {line}")));pre.push(format!("    {result} = {value}"));pre.push("except StopIteration:".into());pre.push(format!("    {result} = {default}"));Ok(Some(result))
 }
 pub(super) fn shared_yield_from(&mut self,source:&Value,pre:&mut Vec<String>)->R<String>{
  let role=self.role(source);let value=self.materialize(source,pre)?;let Some(class)=role.instance().cloned()else{return Ok(format!("yield from ({value})"));};
  let (iterator,role)=self.prepare_class_iter(&value,&class,pre)?;
  if matches!(role,Role::SyncIterator(_)){return Ok(format!("yield from ({iterator})"));}
  let actual=role.instance().cloned().ok_or("E_SCOPE: delegated source iterator identity unresolved")?;
  if ["send","throw","close"].iter().any(|name|self.has_receiver_method(&actual,name,false)){return Err("E_SCOPE: delegated custom source iterator optional methods require exact forwarding".into());}
  if !self.has_receiver_method(&actual,"__next__",false){return Err("E_SCOPE: delegated source iterator next protocol unavailable".into());}
  let source_parameter=self.fresh("source_delegate_receiver");let wrapper=self.fresh("source_delegate_frame");let error=self.fresh("source_delegate_stop");let sent=self.fresh("source_delegate_sent");
  pre.push(format!("def {wrapper}({source_parameter}):"));pre.push(format!("    nonlocal {}, {}",self.heap,self.trace));pre.push("    while True:".into());pre.push("        try:".into());
  let mut pull=vec![];let item=self.invoke(&actual,"__next__",Some(&source_parameter),vec![],&mut pull)?;pre.extend(pull.into_iter().map(|line|format!("            {line}")));let captured=self.fresh("source_delegate_item");pre.push(format!("            {captured} = {item}"));
  pre.push(format!("        except StopIteration as {error}:"));pre.push(format!("            return {error}.value"));pre.push(format!("        {sent} = (yield {captured})"));pre.push(format!("        if {sent} is not None:"));pre.push("            raise AttributeError('original delegated iterator has no send method')".into());Ok(format!("yield from {wrapper}({iterator})"))
 }
 pub(super) fn shared_sync_for(&mut self,node:&Value,depth:usize,lines:&mut Vec<String>)->R<()>{
  let source=&node["iter"];let class=self.role(source).instance().cloned().ok_or("E_SCOPE: original source iterable class")?;let mut pre=vec![];let value=self.materialize(source,&mut pre)?;let (iterator,role)=self.prepare_class_iter(&value,&class,&mut pre)?;
  let target=name(&node["target"]).ok_or("E_SCOPE: original source iterator target identity")?.to_owned();
  if let Role::SyncIterator(element)=role.clone(){for line in pre{Self::line(lines,depth,&line);}Self::line(lines,depth,&format!("for {target} in {iterator}:"));self.env.insert(target,*element);self.block(&node["body"],depth+1,lines)?;if node["orelse"].as_array().is_some_and(|a|!a.is_empty()){Self::line(lines,depth,"else:");self.block(&node["orelse"],depth+1,lines)?;}return Ok(());}
  let iterator_class=role.instance().cloned().ok_or("E_SCOPE: original __iter__ result lacks exact source receiver identity")?;
  if !self.has_receiver_method(&iterator_class,"__next__",false){return Err("E_SCOPE: original result class lacks an admitted __next__".into());}
  let exhausted=self.fresh("source_sync_iterator_exhausted");pre.push(format!("{exhausted} = False"));for line in pre{Self::line(lines,depth,&line);}
  Self::line(lines,depth,"while True:");Self::line(lines,depth+1,"try:");
  let mut pull=vec![];let item=self.invoke(&iterator_class,"__next__",Some(&iterator),vec![],&mut pull)?;for p in pull{Self::line(lines,depth+2,&p);}Self::line(lines,depth+2,&format!("{target} = {item}"));
  Self::line(lines,depth+1,"except StopIteration:");Self::line(lines,depth+2,&format!("{exhausted} = True"));Self::line(lines,depth+2,"break");
  let prior=self.env.clone();self.env.insert(target,self.roles.result(&iterator_class,"__next__"));self.block(&node["body"],depth+1,lines)?;
  for(n,r)in prior{let after=self.env.get(&n).cloned().unwrap_or(Role::Unknown);self.env.insert(n,self.roles.join(&r,&after));}
  if node["orelse"].as_array().is_some_and(|a|!a.is_empty()){Self::line(lines,depth,&format!("if {exhausted}:"));self.block(&node["orelse"],depth+1,lines)?;}Ok(())
 }
}
