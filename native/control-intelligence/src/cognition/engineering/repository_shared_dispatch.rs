//! Method lookup and dispatch preserve the actual receiver's source class,
//! linearized inheritance and lexical super anchor. A base method runs on
//! the same original instance and can itself dispatch to a derived override.
use super::*;
impl IdentityLower<'_>{
 pub(super) fn declared_method(&self,class:&Key,m:&str)->Option<(Key,&Method)>{inheritance::method(&self.roles.hierarchy,self.classes,class,m)}
 fn invoke_symbol(&mut self,declaring:&Key,symbol:String,receiver:Option<&str>,args:Vec<String>,asynchronous:bool,pre:&mut Vec<String>)->R<String>{
  let symbol=if asynchronous{super::repository_shared_async::adapter_symbol(&symbol)}else{symbol};if declaring.0!=self.module{self.imports.insert((self.modules[declaring.0].module_name.clone(),symbol.clone()));}
  let mut values=vec![super::repository_shared_async::world_ref(&self.heap)];if asynchronous{values.push(super::repository_shared_async::world_ref(&self.trace));}if let Some(receiver)=receiver{self.require_handle(receiver,pre);values.push(receiver.into());}values.extend(args);
  if asynchronous{return Ok(format!("{symbol}({})",values.join(", ")));}let result=self.fresh("call_receipt");pre.push(format!("{result} = {symbol}({})",values.join(", ")));pre.push(format!("{} = {} + {result}['trace']",self.trace,self.trace));self.propagate_shared_exception(&result,pre);Ok(format!("{result}['result']"))
 }
 pub(super) fn invoke_declared(&mut self,declaring:&Key,m:&str,receiver:&str,args:Vec<String>,pre:&mut Vec<String>)->R<String>{
  let symbol=if m=="__init__"{initializer_symbol(self.modules,declaring)}else{method_symbol(self.modules,declaring,m)};
  let asynchronous=self.classes[declaring].methods.get(m).is_some_and(|method|k(&method.definition)=="AsyncFunctionDef"||super::repository_shared_async::generator_body(&method.definition));self.invoke_symbol(declaring,symbol,Some(receiver),args,asynchronous,pre)
 }
 pub(super) fn invoke_constructor(&mut self,class:&Key,args:Vec<String>,pre:&mut Vec<String>)->R<String>{let symbol=method_symbol(self.modules,class,"__init__");self.invoke_symbol(class,symbol,None,args,false,pre)}
 fn receiver_tags(&self,receiver:&str,tags:&[String])->String{let values=tags.iter().map(|t|quote(t)).collect::<Vec<_>>().join(", ");format!("{}[{receiver}]['class'] in [{values}]",self.heap)}
 pub(super) fn has_receiver_method(&self,class:&Key,m:&str,property:bool)->bool{self.roles.hierarchy.keys().filter(|actual|self.roles.is_subclass(actual,class)).any(|actual|inheritance::method(&self.roles.hierarchy,self.classes,actual,m).is_some_and(|(_,definition)|definition.property==property))}
 pub(super) fn verify_bound_method(&self,class:&Key,m:&str,receiver:&str,super_lookup:bool,pre:&mut Vec<String>){let tags=self.roles.hierarchy.keys().filter(|actual|self.roles.is_subclass(actual,class)).filter(|actual|if super_lookup{inheritance::super_method(&self.roles.hierarchy,self.classes,actual,class,m).is_some_and(|(_,d)|!d.property)||m=="__init__"}else{inheritance::method(&self.roles.hierarchy,self.classes,actual,m).is_some_and(|(_,d)|!d.property)}).map(|actual|class_tag(self.modules,actual)).collect::<Vec<_>>();Self::block_lines(pre,&format!("not ({})",self.receiver_tags(receiver,&tags)),vec!["raise AttributeError('original bound method is unavailable on runtime receiver')".into()],vec![]);}
 pub(super) fn invoke_dynamic(&mut self,class:&Key,m:&str,receiver:&str,args:Vec<String>,pre:&mut Vec<String>)->R<String>{
  let expected=self.declared_method(class,m).map(|(_,m)|m.property);
  let mut branches=BTreeMap::<Option<Key>,Vec<String>>::new();for actual in self.roles.hierarchy.keys().filter(|actual|self.roles.is_subclass(actual,class)){
   let target=inheritance::method(&self.roles.hierarchy,self.classes,actual,m).filter(|(_,definition)|expected.is_none_or(|property|definition.property==property)).map(|(owner,_)|owner);
   branches.entry(target).or_default().push(class_tag(self.modules,actual));
  }
  self.dispatch_branches(m,receiver,args,branches,false,pre)
 }
 fn dispatch_branches(&mut self,m:&str,receiver:&str,args:Vec<String>,branches:BTreeMap<Option<Key>,Vec<String>>,builtin_object_init:bool,pre:&mut Vec<String>)->R<String>{
  self.require_handle(receiver,pre);
  if branches.is_empty(){return Err("E_SCOPE: original class dispatch has no source-declared receiver topology".into());}
  if branches.len()==1{if let Some((Some(declaring),_))=branches.iter().next(){return self.invoke_declared(declaring,m,receiver,args,pre);}}
  let output=self.fresh("actual_dynamic_source_return");
  for (i,(declaring,tags)) in branches.into_iter().enumerate(){
   pre.push(format!("{} {}:",if i==0{"if"}else{"elif"},self.receiver_tags(receiver,&tags)));let mut body=vec![];
   if let Some(declaring)=declaring{let result=self.invoke_declared(&declaring,m,receiver,args.clone(),&mut body)?;body.push(format!("{output} = {result}"));}
   else if builtin_object_init&&m=="__init__"{if args.is_empty(){body.push(format!("{output} = None"));}else{body.push("raise TypeError('object.__init__() takes exactly one argument')".into());}}
   else{body.push("raise AttributeError('original runtime receiver has no applicable source declaration')".into());}
   pre.extend(body.into_iter().map(|p|format!("    {p}")));
  }
  pre.push("else:".into());pre.push("    raise TypeError('original receiver is outside its source class ancestry')".into());Ok(output)
 }
 pub(super) fn super_anchor(&mut self,value:&Value,pre:&mut Vec<String>)->R<Option<(Key,String)>>{
  if k(value)!="Call"||name(&value["func"])!=Some("super")||!self.original_builtin("super"){return Ok(None);}
  let args=value["args"].as_array().ok_or("E_SCOPE: original super operands")?;if value["keywords"].as_array().is_none_or(|a|!a.is_empty()){return Err("E_SCOPE: original super keyword operands".into());}
  let (anchor,receiver)=match args.as_slice(){[]=>{let owner=self.owner.ok_or("E_SCOPE: zero-argument super outside original class body")?;let receiver=self.receiver.clone().ok_or("E_SCOPE: original super receiver absent")?;(owner.clone(),receiver)},[class,receiver]=>{let anchor=resolve_ctor(self.modules,self.classes,self.module,class).ok_or("E_SCOPE: explicit original super class not source-owned")?;let receiver=self.materialize(receiver,pre)?;(anchor,receiver)},_=>return Err("E_SCOPE: original super requires zero or two source operands".into())};
  self.require_handle(&receiver,pre);Ok(Some((anchor,receiver)))
 }
 pub(super) fn super_call(&mut self,call:&Value,pre:&mut Vec<String>)->R<Option<String>>{
  if k(call)!="Call"||k(&call["func"])!="Attribute"{return Ok(None);}
  let func=&call["func"];let Some((anchor,receiver))=self.super_anchor(&func["value"],pre)?else{return Ok(None);};let method=func["attr"].as_str().ok_or("E_SCOPE: original super method name")?;
  let args=self.arguments_shared(call,pre)?;self.invoke_super(&anchor,method,&receiver,args,pre).map(Some)
 }
 pub(super) fn invoke_super(&mut self,anchor:&Key,method:&str,receiver:&str,args:Vec<String>,pre:&mut Vec<String>)->R<String>{
  let mut branches=BTreeMap::<Option<Key>,Vec<String>>::new();for actual in self.roles.hierarchy.keys().filter(|actual|self.roles.is_subclass(actual,anchor)){
   let target=inheritance::super_method(&self.roles.hierarchy,self.classes,actual,anchor,method).filter(|(_,m)|!m.property).map(|(owner,_)|owner);branches.entry(target).or_default().push(class_tag(self.modules,actual));
  }
  self.dispatch_branches(method,receiver,args,branches,true,pre)
 }
 pub(super) fn explicit_class_call(&mut self,call:&Value,pre:&mut Vec<String>)->R<Option<String>>{
  if k(call)!="Call"||k(&call["func"])!="Attribute"||!source_global_callable(&self.env,&call["func"]["value"]){return Ok(None);}
  let f=&call["func"];let Some(class)=resolve_ctor(self.modules,self.classes,self.module,&f["value"])else{return Ok(None);};let m=f["attr"].as_str().ok_or("E_SCOPE: explicit original class method name")?;
  let Some((declaring,method))=self.declared_method(&class,m)else{return Ok(None);};if method.property{return Err("E_SCOPE: original class property descriptor is not a callable method".into());}
  let position=call["args"].as_array().ok_or("E_SCOPE: explicit source class method operands")?;let Some(first)=position.first()else{return Err("E_SCOPE: explicit source method requires original receiver operand".into());};if k(first)=="Starred"{return Err("E_SCOPE: explicit method receiver expansion not yet source-resolved".into());}
  let receiver=self.materialize(first,pre)?;self.require_handle(&receiver,pre);let mut rest=call.clone();rest["args"]=json!(position.iter().skip(1).collect::<Vec<_>>());let args=self.arguments_shared(&rest,pre)?;
  self.invoke_declared(&declaring,m,&receiver,args,pre).map(Some)
 }
 pub(super) fn source_truth(&mut self,receiver:&str,class:&Key,pre:&mut Vec<String>)->R<String>{
  let mut groups=BTreeMap::<Option<(Key,String)>,Vec<String>>::new();for actual in self.roles.hierarchy.keys().filter(|actual|self.roles.is_subclass(actual,class)){
   let selected=inheritance::method(&self.roles.hierarchy,self.classes,actual,"__bool__").map(|(owner,_)|(owner,"__bool__".into())).or_else(||inheritance::method(&self.roles.hierarchy,self.classes,actual,"__len__").map(|(owner,_)|(owner,"__len__".into())));groups.entry(selected).or_default().push(class_tag(self.modules,actual));
  }
  if groups.keys().all(Option::is_none){return Ok(format!("({receiver}) is not None"));}
  let output=self.fresh("actual_source_truth");pre.push(format!("if ({receiver}) is None:"));pre.push(format!("    {output} = False"));
  for (selected,tags) in groups{pre.push(format!("elif {}:",self.receiver_tags(receiver,&tags)));let mut body=vec![];
   if let Some((declaring,name))=selected{let result=self.invoke_declared(&declaring,&name,receiver,vec![],&mut body)?;if name=="__bool__"{Self::block_lines(&mut body,&format!("type({result}) is not bool"),vec!["raise TypeError('original __bool__ returned non-boolean')".into()],vec![]);body.push(format!("{output} = {result}"));}else{self.require_length(&result,&mut body);body.push(format!("{output} = {result} != 0"));}}
   else{body.push(format!("{output} = True"));}pre.extend(body.into_iter().map(|line|format!("    {line}")));
  }
  pre.push("else:".into());pre.push("    raise TypeError('original truth receiver is outside source class ancestry')".into());Ok(output)
 }
 fn require_length(&self,result:&str,pre:&mut Vec<String>){Self::block_lines(pre,&format!("type({result}) is not int and type({result}) is not bool"),vec!["raise TypeError('original __len__ returned non-integer')".into()],vec![]);Self::block_lines(pre,&format!("{result} < 0"),vec!["raise ValueError('original __len__ returned negative length')".into()],vec![]);}
 pub(super) fn source_length(&mut self,receiver:&str,class:&Key,pre:&mut Vec<String>)->R<String>{let result=self.invoke_dynamic(class,"__len__",receiver,vec![],pre)?;self.require_length(&result,pre);Ok(result)}
 pub(super) fn source_type_comparison(&mut self,v:&Value,pre:&mut Vec<String>)->R<Option<String>>{
  if k(v)!="Compare"||v["ops"].as_array().is_none_or(|a|a.len()!=1)||v["comparators"].as_array().is_none_or(|a|a.len()!=1){return Ok(None);}
  let negative=match k(&v["ops"][0]){"Eq"|"Is"=>false,"NotEq"|"IsNot"=>true,_=>return Ok(None)};let left=&v["left"];let right=&v["comparators"][0];
  let is_type=|n:&Value|k(n)=="Call"&&name(&n["func"])==Some("type")&&self.original_builtin("type")&&n["args"].as_array().is_some_and(|a|a.len()==1)&&n["keywords"].as_array().is_some_and(Vec::is_empty);
  let (call,class)=if is_type(left){(left,right)}else if is_type(right){(right,left)}else{return Ok(None);};let Some(expected)=resolve_ctor(self.modules,self.classes,self.module,class)else{return Ok(None);};let operand=&call["args"][0];let role=self.role(operand);let value=self.materialize(operand,pre)?;
  if role.instance().is_none(){return if matches!(role,Role::Scalar|Role::Null){Ok(Some(if negative{"True"}else{"False"}.into()))}else{Err("E_SCOPE: original type identity operand role unresolved".into())};}
  let test=format!("({value}) is not None and {}[{value}]['class'] == {}",self.heap,quote(&class_tag(self.modules,&expected)));Ok(Some(if negative{format!("not ({test})")}else{test}))
 }
 pub(super) fn source_isinstance(&mut self,call:&Value,pre:&mut Vec<String>)->R<Option<String>>{
  if k(call)!="Call"||!matches!(name(&call["func"]),Some("isinstance"))||!self.original_builtin("isinstance"){return Ok(None);}
  let args=call["args"].as_array().ok_or("E_SCOPE: original isinstance operands")?;if args.len()!=2||call["keywords"].as_array().is_none_or(|a|!a.is_empty()){return Ok(None);}
  let raw=if k(&args[1])=="Tuple"{args[1]["elts"].as_array().ok_or("E_SCOPE: original isinstance class tuple")?.iter().collect::<Vec<_>>()}else{vec![&args[1]]};
  let expected=raw.iter().map(|r|resolve_ctor(self.modules,self.classes,self.module,r)).collect::<Option<Vec<_>>>();let Some(expected)=expected else{return Ok(None);};
  let role=self.role(&args[0]);let Some(class)=role.instance().cloned()else{return if matches!(role,Role::Scalar|Role::Null){let _=self.materialize(&args[0],pre)?;Ok(Some("False".into()))}else{Err("E_SCOPE: source isinstance operand has unresolved class role".into())};};
  let receiver=self.materialize(&args[0],pre)?;let tags=self.roles.hierarchy.keys().filter(|actual|self.roles.is_subclass(actual,&class)&&expected.iter().any(|base|self.roles.is_subclass(actual,base))).map(|actual|class_tag(self.modules,actual)).collect::<Vec<_>>();
  Ok(Some(format!("({receiver}) is not None and ({})",self.receiver_tags(&receiver,&tags))))
 }
}
