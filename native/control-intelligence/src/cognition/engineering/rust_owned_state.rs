//! Pure state-threading compiler for original Rust owned sets/vectors and
//! monotone length-bounded while loops. No mutable aliases leave this
//! representation; a Result return completes state and suppresses all later
//! source instructions. The actual original loop proves its own finite bound.
use super::*;
type Locals=BTreeMap<String,Projection>;
fn get(record:Value,key:&str)->Value{native_at(record,constant(json!(key)))}
fn set_key(record:Value,key:Value,value:Value)->Value{json!({"op":"merge","replace":true,"args":[record,{"op":"object","entries":{"op":"array","items":[{"op":"array","items":[key,value]}]}}]})}
fn local_value(state:Value,name:&str)->Value{get(get(state,"locals"),name)}
fn state(locals:Value,done:bool,failed:bool,value:Value)->Value{json!({"op":"record","fields":{"locals":locals,"done":constant(json!(done)),"failed":constant(json!(failed)),"value":value}})}
fn update(current:Value,name:&str,value:Value)->Value{state(set_key(get(current,"locals"),constant(json!(name)),value),false,false,constant(Value::Null))}
fn returned(current:Value,failed:bool,value:Value)->Value{state(get(current,"locals"),true,failed,value)}
fn path_name(expr:&Expr)->Option<String>{if let Expr::Path(p)=expr{if p.qself.is_none()&&p.path.segments.len()==1&&p.path.segments[0].arguments.is_empty(){return Some(path(&p.path));}}None}
fn method_receiver(expr:&Expr,method:&str)->Option<String>{if let Expr::MethodCall(m)=expr{if m.method==method&&m.args.is_empty()&&m.turbofish.is_none(){return path_name(&m.receiver);}}None}
fn is_err_return(c:&Compiler<'_>,statement:&Stmt)->bool{if let Stmt::Expr(Expr::Return(r),_)=statement{if let Some(Expr::Call(call))=r.expr.as_deref(){if let Expr::Path(p)=call.func.as_ref(){return c.exact_variant(&p.path)==Some("Err")&&call.args.len()==1;}}}false}
fn proof_of_progress(c:&Compiler<'_>,loop_:&syn::ExprWhile,mutable:&Locals)->Option<(String,String)>{
 let Expr::Binary(guard)=loop_.cond.as_ref()else{return None;};if !matches!(guard.op,syn::BinOp::Lt(_))||loop_.label.is_some(){return None;}
 let growing=method_receiver(&guard.left,"len")?;let fixed=method_receiver(&guard.right,"len")?;
 if !matches!(mutable.get(&growing),Some(Projection::LocalVector|Projection::ValueVector))||mutable.contains_key(&fixed)||!matches!(c.types.get(&fixed),Some(Projection::ValueVector|Projection::ValueSlice)){return None;}
 // A successful original iteration must pass a prior exact nonempty
 // guard and perform an unconditional push to the growing vector for
 // every item in that same finite collection. Reject all other mutations
 // of the bound vector and all alternate/block control paths in that push.
 let mut guarded=BTreeSet::new();let mut witnessed_push=false;
 for stmt in &loop_.body.stmts{
  if let Stmt::Expr(Expr::If(i),_)=stmt{if i.else_branch.is_none()&&i.then_branch.stmts.len()==1&&is_err_return(c,&i.then_branch.stmts[0]){
    if let Some(name)=method_receiver(&i.cond,"is_empty"){guarded.insert(name);}
  }}
  if let Stmt::Expr(Expr::ForLoop(for_),_)=stmt{let Some(collection)=path_name(&for_.expr)else{continue;};if !guarded.contains(&collection){continue;}
    if !matches!(for_.pat.as_ref(),Pat::Ident(id)if id.mutability.is_none()&&id.by_ref.is_none()&&id.subpat.is_none()){continue;}
    if for_.body.stmts.iter().any(|s|matches!(s,Stmt::Expr(Expr::If(_)|Expr::ForLoop(_)|Expr::While(_)|Expr::Loop(_)|Expr::Break(_)|Expr::Continue(_)|Expr::Return(_),_))){continue;}
    let pushes=for_.body.stmts.iter().filter(|s|matches!(s,Stmt::Expr(Expr::MethodCall(m),_)if m.method=="push"&&m.args.len()==1&&path_name(&m.receiver).as_deref()==Some(growing.as_str()))).count();
    if pushes==1{witnessed_push=true;}
  }
 }
 if !witnessed_push{return None;}
 // Source lexical binding/mutation scan rejects any mutation except push
 // of growing (including assignment or another escaping mutable reference).
 struct Writes<'a>{name:&'a str,valid:bool}
 impl<'ast> syn::visit::Visit<'ast> for Writes<'_>{
  fn visit_expr_method_call(&mut self,n:&'ast syn::ExprMethodCall){
   if path_name(&n.receiver).as_deref()==Some(self.name)&&!(n.method=="len"||n.method=="push"){self.valid=false;}syn::visit::visit_expr_method_call(self,n);
  }
  fn visit_expr_assign(&mut self,n:&'ast syn::ExprAssign){if path_name(&n.left).as_deref()==Some(self.name){self.valid=false;}syn::visit::visit_expr_assign(self,n);}
  fn visit_expr_reference(&mut self,n:&'ast syn::ExprReference){if n.mutability.is_some()&&path_name(&n.expr).as_deref()==Some(self.name){self.valid=false;}syn::visit::visit_expr_reference(self,n);}
  fn visit_local(&mut self,n:&'ast syn::Local){if matches!(&n.pat,Pat::Ident(id)if id.ident==self.name){self.valid=false;}syn::visit::visit_local(self,n);}
 }
 let mut writes=Writes{name:&growing,valid:true};syn::visit::Visit::visit_block(&mut writes,&loop_.body);writes.valid.then_some((growing,fixed))
}
impl Compiler<'_>{
 fn owned_bind_env(&self,env:&BTreeMap<String,Value>,mutable:&Locals,current:&Value)->BTreeMap<String,Value>{let mut out=env.clone();for name in mutable.keys(){out.insert(name.clone(),local_value(current.clone(),name));}out}
 fn owned_local_init(&mut self,expr:&Expr,env:&BTreeMap<String,Value>,depth:usize)->Result<(Value,Projection),String>{
  if let Expr::Call(call)=expr{if let Expr::Path(p)=call.func.as_ref(){if call.args.is_empty(){
   if self.collection_constructor(&p.path,"BTreeSet"){return Ok((constant(json!([])),Projection::StringSet));}
   if self.vector_constructor(&p.path){return Ok((constant(json!([])),Projection::LocalVector));}
  }}}
  if self.expression_type(expr)==Some(Projection::LocalVector){return Ok((self.expr(expr,env,depth+1)?,Projection::LocalVector));}
  Err("E_UNSUPPORTED: original owned Rust local collection initializer has no exact type or finite iterator source".into())
 }
 fn owned_string(&mut self,expr:&Expr,env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
  if matches!(self.expression_type(expr),Some(Projection::Str|Projection::String)){return self.expr(expr,env,depth+1);}
  if let Expr::MethodCall(m)=expr{if ["into","to_owned","clone"].contains(&m.method.to_string().as_str())&&m.args.is_empty()&&m.turbofish.is_none()&&matches!(self.expression_type(&m.receiver),Some(Projection::Str|Projection::String)){return self.expr(&m.receiver,env,depth+1);}}
  Err("E_UNSUPPORTED: original owned Rust set insertion string projection".into())
 }
 fn owned_set_add(&mut self,set:Value,value:Value)->Result<Value,String>{
  let item=self.fresh_native()?;let index=self.fresh_native()?;
  let entries=json!({"op":"map","value":set,"itemName":item,"indexName":index,"body":{"op":"array","items":[variable(&item),constant(json!(true))]}});
  Ok(json!({"op":"keys","value":set_key(json!({"op":"object","entries":entries}),value,constant(json!(true)))}))
 }
 fn owned_sort_key(&mut self,expr:&Expr,env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
  let Expr::Closure(c)=expr else{return Err("E_UNSUPPORTED: Rust stable sort requires literal lexical key closure".into());};
  if c.asyncness.is_some()||c.capture.is_some()||c.inputs.len()!=1||!matches!(c.output,ReturnType::Default){return Err("E_UNSUPPORTED: original Rust stable key closure".into());}
  let Pat::Ident(id)=c.inputs.first().unwrap()else{return Err("E_UNSUPPORTED: original Rust sort-key item binder".into());};
  if id.mutability.is_some()||id.by_ref.is_some()||id.subpat.is_some(){return Err("E_SCOPE: original Rust sort-key closure mutation".into());}
  // Source default untyped integer key literals are exact i32, including
  // a value conditional with literal integer branches. No float or
  // speculative comparable-object order.
  fn typed_key(e:&Expr)->bool{match e{Expr::If(i)=>i.then_branch.stmts.len()==1&&matches!(&i.then_branch.stmts[0],Stmt::Expr(x,None)if typed_key(x))&&i.else_branch.as_ref().is_some_and(|(_,x)|typed_key(x)),Expr::Block(b)=>b.block.stmts.len()==1&&matches!(&b.block.stmts[0],Stmt::Expr(x,None)if typed_key(x)),other=>integer_literal_fits(other,Projection::I32)}}
  if !typed_key(&c.body){return Err("E_UNSUPPORTED: original Rust stable sort key needs exact integer literal projection".into());}
  let name=id.ident.to_string();let mut next=env.clone();next.insert(name.clone(),variable("item"));let saved=self.types.clone();self.types.insert(name,Projection::BorrowedValue);
  let result=self.expr(&c.body,&next,depth+1)?;self.types=saved;Ok(result)
 }
 fn owned_mutation(&mut self,m:&syn::ExprMethodCall,env:&BTreeMap<String,Value>,mutable:&Locals,current:Value,depth:usize)->Result<Value,String>{
  let name=path_name(&m.receiver).ok_or("E_SCOPE: original Rust mutation receiver must be exact owned local")?;
  let ty=*mutable.get(&name).ok_or("E_SCOPE: original Rust mutation receiver is not a unique local collection")?;
  let before=local_value(current.clone(),&name);
  let after=match m.method.to_string().as_str(){
   "push" if matches!(ty,Projection::LocalVector|Projection::ValueVector)&&m.args.len()==1&&m.turbofish.is_none()=>{
    let value=self.expr(&m.args[0],env,depth+1)?;json!({"op":"concat","args":[before,{"op":"array","items":[value]}]})
   },
   "insert" if ty==Projection::StringSet&&m.args.len()==1&&m.turbofish.is_none()=>{let value=self.owned_string(&m.args[0],env,depth+1)?;self.owned_set_add(before,value)?},
   "sort_by_key" if matches!(ty,Projection::LocalVector|Projection::ValueVector)&&m.args.len()==1&&m.turbofish.is_none()=>{
    let key=self.owned_sort_key(&m.args[0],env,depth+1)?;json!({"op":"sort","order":"numeric","value":before,"key":key})
   },
   _=>return Err("E_UNSUPPORTED: original Rust owned local mutation outside finite represented vector/set profile".into())
  };Ok(update(current,&name,after))
 }
 fn owned_flow(&mut self,stmts:&[Stmt],mutable:&Locals,incoming:Value,in_env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
  if depth>256{return Err("E_RESOURCE: Rust owned state extensive continuation".into());}self.check()?;
  let state_name=self.fresh_native()?;let current=variable(&state_name);let env=self.owned_bind_env(in_env,mutable,&current);let saved=self.types.clone();for (n,t)in mutable{self.types.insert(n.clone(),*t);}
  let work=if let Some((first,rest))=stmts.split_first(){match first{
   Stmt::Local(l)=>{let Pat::Ident(id)=&l.pat else{return Err("E_UNSUPPORTED: original Rust owned state binding pattern".into());};if id.by_ref.is_some()||id.subpat.is_some(){return Err("E_SCOPE: original Rust reference capture in mutable state".into());}
    let name=id.ident.to_string();if env.contains_key(&name)||mutable.contains_key(&name){return Err("E_SCOPE: Rust owned mutable state lexical shadowing".into());}
    let init=l.init.as_ref().filter(|v|v.diverge.is_none()).ok_or("E_UNSUPPORTED: original Rust state lexical initializer")?;
    if id.mutability.is_some(){let (value,ty)=self.owned_local_init(&init.expr,&env,depth+1)?;let mut next=mutable.clone();next.insert(name,ty);self.owned_flow(rest,&next,update(current.clone(),&id.ident.to_string(),value),&env,depth+1)?}
    else{
     let local=self.fresh_native()?;let mut next=env.clone();next.insert(name.clone(),variable(&local));
     let try_operand=match init.expr.as_ref(){Expr::Try(t)=>Some((t.expr.as_ref(),false)),Expr::MethodCall(m)if ["to_owned","into","clone"].contains(&m.method.to_string().as_str())&&m.args.is_empty()&&m.turbofish.is_none()=>if let Expr::Try(t)=m.receiver.as_ref(){Some((t.expr.as_ref(),true))}else{None},_=>None};
     if let Some((operand,owned_string))=try_operand{let (tagged,payload,success,failure)=self.try_value(operand,&env,depth+1)?;if failure!="Err"||owned_string&&!matches!(payload,Projection::Str|Projection::String){return Err("E_UNSUPPORTED: Rust local fallible conversion projection".into());}
      let sum_name=self.fresh_native()?;let sum=variable(&sum_name);self.types.insert(name,if owned_string{Projection::String}else{payload});
      let continuation=self.owned_flow(rest,mutable,current.clone(),&next,depth+1)?;
      native_let(&sum_name,tagged,native_choice(native_equal(variant_tag(sum.clone()),constant(json!(success))),native_let(&local,variant_payload(sum.clone(),success),continuation),returned(current.clone(),true,variant_payload(sum,failure))))
     }else{let ty=self.expression_type(&init.expr).ok_or("E_UNSUPPORTED: original Rust owned state immutable lexical type")?;let value=self.expr(&init.expr,&env,depth+1)?;self.types.insert(name,ty);let continuation=self.owned_flow(rest,mutable,current.clone(),&next,depth+1)?;native_let(&local,value,continuation)}
    }
   },
   Stmt::Expr(Expr::If(i),_)=>{let cond=self.expr(&i.cond,&env,depth+1)?;let yes=self.owned_flow(&i.then_branch.stmts,mutable,current.clone(),&env,depth+1)?;let no=if let Some((_,otherwise))=&i.else_branch{let Expr::Block(b)=otherwise.as_ref()else{return Err("E_UNSUPPORTED: original Rust local state else profile".into());};self.owned_flow(&b.block.stmts,mutable,current.clone(),&env,depth+1)?}else{current.clone()};self.owned_flow(rest,mutable,native_choice(cond,yes,no),&env,depth+1)?},
   Stmt::Expr(Expr::While(loop_),_)=>{
    let (progress,fixed)=proof_of_progress(self,loop_,mutable).ok_or("E_UNSUPPORTED: original Rust while lacks proven finite monotonic source length progress")?;let span=loop_.span().byte_range();self.state_proofs.push(json!({"originalLoopSourceByteSpan":[span.start,span.end],"growingVector":progress,"immutableBoundCollection":fixed,"boundAuthority":"actual original length guard, earlier exact nonempty iteration guard with Err return, and direct unconditional push in original finite for-loop","runtimeProgressAsserted":true,"nativeIterationCompletionAsserted":true,"arbitraryStaticLoopCapUsed":false}));
    let acc=self.fresh_native()?;let index=self.fresh_native()?;let loop_state=variable(&acc);let loop_env=self.owned_bind_env(&env,mutable,&loop_state);
    let condition=json!({"op":"and","items":[{"op":"not","value":get(loop_state.clone(),"done")},self.expr(&loop_.cond,&loop_env,depth+1)?]});
    let body=self.owned_flow(&loop_.body.stmts,mutable,loop_state.clone(),&loop_env,depth+1)?;
    let next_name=self.fresh_native()?;let next=variable(&next_name);let increasing=native_numeric("gt",json!({"op":"length","value":local_value(next.clone(),&progress)}),json!({"op":"length","value":local_value(loop_state,&progress)}));
    let body=native_let(&next_name,body,json!({"op":"assert","condition":{"op":"or","items":[get(next.clone(),"done"),increasing]},"value":next,"code":"E_SOURCE: original Rust monotonic length progress violated"}));
    let maximum=json!({"op":"length","value":env.get(&fixed).ok_or("E_SCOPE: original Rust immutable loop extent")?});
    let iterate=json!({"op":"iterate","stateName":acc,"indexName":index,"initial":current,"maximum":maximum,"condition":condition,"body":body});
    let done_name=self.fresh_native()?;let done=variable(&done_name);let checked=native_let(&done_name,iterate,json!({"op":"assert","condition":get(done.clone(),"complete"),"value":get(done,"state"),"code":"E_SOURCE: original Rust proven finite while bound exhausted"}));
    self.owned_flow(rest,mutable,checked,&env,depth+1)?
   },
   Stmt::Expr(Expr::ForLoop(loop_),_)=>{
    let Pat::Ident(id)=loop_.pat.as_ref()else{return Err("E_UNSUPPORTED: original Rust owned for binder".into());};if loop_.label.is_some()||id.mutability.is_some()||id.by_ref.is_some()||id.subpat.is_some(){return Err("E_SCOPE: mutable or labeled original Rust finite loop binder".into());}
    let (values,ty)=if let Some(v)=self.iterator_expr(&loop_.expr,&env,depth+1)?{if v.element_types.len()!=1{return Err("E_UNSUPPORTED: original Rust finite tuple loop binder".into());}(v.program,v.element_types[0])}else if matches!(self.expression_type(&loop_.expr),Some(Projection::ValueVector|Projection::LocalVector|Projection::ValueSlice)){(self.expr(&loop_.expr,&env,depth+1)?,Projection::BorrowedValue)}else{return Err("E_UNSUPPORTED: original Rust owned finite loop source".into());};
    let item=self.fresh_native()?;let index=self.fresh_native()?;let acc=self.fresh_native()?;let mut body_env=env.clone();let name=id.ident.to_string();body_env.insert(name.clone(),variable(&item));let prior=self.types.clone();self.types.insert(name,ty);
    let body=self.owned_flow(&loop_.body.stmts,mutable,variable(&acc),&body_env,depth+1)?;self.types=prior;
    let fold=json!({"op":"fold","value":values,"initial":current,"itemName":item,"indexName":index,"accumulatorName":acc,"body":body});self.owned_flow(rest,mutable,fold,&env,depth+1)?
   },
   Stmt::Expr(Expr::MethodCall(m),_)=>{let next=self.owned_mutation(m,&env,mutable,current.clone(),depth+1)?;self.owned_flow(rest,mutable,next,&env,depth+1)?},
   Stmt::Expr(Expr::Return(r),_)=>{let Some(Expr::Call(call))=r.expr.as_deref()else{return Err("E_UNSUPPORTED: Rust owned state early explicit Result constructor".into());};let Expr::Path(p)=call.func.as_ref()else{return Err("E_UNSUPPORTED: Rust owned state early Result path".into());};if self.exact_variant(&p.path)!=Some("Err")||call.args.len()!=1{return Err("E_UNSUPPORTED: Rust owned state early return must be exact Err".into());}returned(current.clone(),true,self.error_string(&call.args[0],&env,depth+1)?)},
   Stmt::Expr(Expr::Call(call),None)if rest.is_empty()=>{let Expr::Path(p)=call.func.as_ref()else{return Err("E_UNSUPPORTED: original Rust state terminal result constructor".into());};if self.exact_variant(&p.path)!=Some("Ok")||call.args.len()!=1||self.expression_type(&call.args[0])!=Some(Projection::VectorJsonPair){return Err("E_SCOPE: original Rust state terminal owned tuple result type".into());}returned(current.clone(),false,self.expr(&call.args[0],&env,depth+1)?)},
   _=>return Err("E_UNSUPPORTED: original Rust owned state additional control flow or aliasing required".into()),
  }}else{current.clone()};
  self.types=saved;Ok(native_let(&state_name,incoming,native_choice(get(current.clone(),"done"),current,work)))
 }
}
pub(super) fn compile(c:&mut Compiler<'_>,block:&syn::Block,env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
 let initial=state(constant(json!({})),false,false,constant(Value::Null));let flow=c.owned_flow(&block.stmts,&BTreeMap::new(),initial,env,depth+1)?;
 let name=c.fresh_native()?;let result=variable(&name);
 let value=native_choice(get(result.clone(),"failed"),native_variant("Err",Some(get(result.clone(),"value"))),native_variant("Ok",Some(get(result.clone(),"value"))));
 Ok(native_let(&name,flow,json!({"op":"assert","condition":get(result,"done"),"value":value,"code":"E_SOURCE: original Rust owned state did not return Result"})))
}
