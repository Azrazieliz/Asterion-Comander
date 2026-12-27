//! Lower source-owned local mutable ordered collections to pure persistent
//! state. The map never escapes as a reference and every finite loop carries
//! explicit success/error state, so an original early Result return bypasses
//! all later statements rather than being approximated as a predicate.
use super::*;
fn get(state:Value,key:&str)->Value{native_at(state,constant(json!(key)))}
fn state(map:Value,failed:Value,error:Value)->Value{json!({"op":"record","fields":{"map":map,"failed":failed,"error":error}})}
fn normal(map:Value)->Value{state(map,constant(json!(false)),constant(Value::Null))}
fn failure(current:Value,error:Value)->Value{state(get(current,"map"),constant(json!(true)),error)}
fn member(map:Value,key:Value)->Value{json!({"op":"compare","operator":"in","args":[key,{"op":"keys","value":map}]})}
fn put(map:Value,key:Value,value:Value)->Value{json!({"op":"merge","replace":true,"args":[map,{"op":"object","entries":{"op":"array","items":[{"op":"array","items":[key,value]}]}}]})}
fn named(expr:&Expr,name:&str)->bool{matches!(expr,Expr::Path(p)if p.qself.is_none()&&path(&p.path)==name)}
impl Compiler<'_>{
    fn local_string(&mut self,expr:&Expr,env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
        if matches!(self.expression_type(expr),Some(Projection::Str|Projection::String)){return self.expr(expr,env,depth+1);}
        if let Expr::MethodCall(m)=expr{if ["into","to_owned","to_string"].contains(&m.method.to_string().as_str())&&m.args.is_empty()&&m.turbofish.is_none()&&matches!(self.expression_type(&m.receiver),Some(Projection::Str|Projection::String)){return self.expr(&m.receiver,env,depth+1);}}
        Err("E_UNSUPPORTED: local Rust ordered collection key/value must be exact source string".into())
    }
    fn source_collection_new(&self,expr:&Expr,kind:&str)->bool{
        let Expr::Call(call)=expr else{return false;};let Expr::Path(p)=call.func.as_ref()else{return false;};if p.qself.is_some()||!call.args.is_empty(){return false;}
        self.collection_constructor(&p.path,kind)
    }
    fn finite_source_values(&mut self,expr:&Expr,env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
        if self.expression_type(expr)==Some(Projection::ValueSlice){return self.expr(expr,env,depth+1);}
        if let Some(iter)=self.iterator_expr(expr,env,depth+1)?{if iter.element_types==vec![Projection::BorrowedValue]{return Ok(iter.program);}}
        if let Expr::MethodCall(flatten)=expr{if flatten.method=="flatten"&&flatten.args.is_empty()&&flatten.turbofish.is_none(){
            if let Expr::MethodCall(into)=flatten.receiver.as_ref(){if into.method=="into_iter"&&into.args.is_empty()&&into.turbofish.is_none(){
                if let Some(option)=self.option_expr(&into.receiver,env,depth+1)?{if option.element_types==vec![Projection::JsonArray]{
                    let n=self.fresh_native()?;let pair=variable(&n);
                    return Ok(native_let(&n,option.program,native_choice(option_present(pair.clone()),option_value(pair),constant(json!([])))));
                }}
            }}
        }}
        Err("E_UNSUPPORTED: local Rust for-loop requires admitted finite source array/slice iterator".into())
    }
    fn local_insert_condition(&mut self,expr:&Expr,env:&BTreeMap<String,Value>,map_name:&str,current:Value,depth:usize)->Result<Option<(Value,Value)>,String>{
        let Expr::MethodCall(present)=expr else{return Ok(None);};if present.method!="is_some"||!present.args.is_empty()||present.turbofish.is_some(){return Ok(None);}
        let Expr::MethodCall(insert)=present.receiver.as_ref()else{return Ok(None);};if insert.method!="insert"||insert.args.len()!=2||insert.turbofish.is_some()||!named(&insert.receiver,map_name){return Ok(None);}
        if !self.source_collection_new(&insert.args[1],"BTreeSet"){return Err("E_UNSUPPORTED: original ordered map insert requires exact local empty set initializer".into());}
        let key=self.local_string(&insert.args[0],env,depth+1)?;let map=get(current,"map");
        // Source insert returns the prior value; is_some therefore observes
        // membership before the same actual local map mutation.
        Ok(Some((member(map.clone(),key.clone()),normal(put(map,key,constant(json!([])))))))
    }
    fn local_set_insert(&mut self,m:&syn::ExprMethodCall,env:&BTreeMap<String,Value>,map_name:&str,current:Value,depth:usize)->Result<Option<Value>,String>{
        if m.method!="insert"||m.args.len()!=1||m.turbofish.is_some(){return Ok(None);}
        let Expr::MethodCall(unwrap)=m.receiver.as_ref()else{return Ok(None);};if unwrap.method!="unwrap"||!unwrap.args.is_empty()||unwrap.turbofish.is_some(){return Ok(None);}
        let Expr::MethodCall(lookup)=unwrap.receiver.as_ref()else{return Ok(None);};if lookup.method!="get_mut"||lookup.args.len()!=1||lookup.turbofish.is_some()||!named(&lookup.receiver,map_name){return Ok(None);}
        let key=self.local_string(&lookup.args[0],env,depth+1)?;let value=self.local_string(&m.args[0],env,depth+1)?;let map=get(current,"map");
        let set=native_at(map.clone(),key.clone());
        // Canonical JSON encoding order is not Rust String::Ord for
        // escaped bytes. Use native JSON ordered object keys instead, with
        // a unique-key set map and replacement merge for duplicate insert.
        let item=self.fresh_native()?;let index=self.fresh_native()?;
        let entries=json!({"op":"map","value":set,"itemName":item,"indexName":index,"body":{"op":"array","items":[variable(&item),constant(json!(true))]}});
        let set_map=json!({"op":"object","entries":entries});
        let next=json!({"op":"keys","value":put(set_map,value,constant(json!(true)))});
        // The original consumed get_mut(...).unwrap() is exactly scoped to
        // this local map. No reference is exposed. Missing membership is
        // declared source panic, not a fabricated Result::Err.
        Ok(Some(json!({"op":"assert","condition":member(map.clone(),key.clone()),"value":normal(put(map,key,next)),"code":"RUST_DECLARED_OPTION_UNWRAP_PANIC: original local collection key absent"})))
    }
    fn local_flow(&mut self,stmts:&[Stmt],map_name:&str,incoming:Value,in_env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
        if depth>256{return Err("E_RESOURCE: original Rust local state continuation".into());}self.check()?;
        let n=self.fresh_native()?;let current=variable(&n);let mut env=in_env.clone();env.insert(map_name.into(),get(current.clone(),"map"));
        let saved=self.types.clone();self.types.insert(map_name.into(),Projection::OrderedSetMap);
        let work=if let Some((first,rest))=stmts.split_first(){match first{
            Stmt::Local(l)=>{
                let (id,explicit)=match &l.pat{Pat::Ident(id)=>(id,None),Pat::Type(t)=>{let Pat::Ident(id)=t.pat.as_ref()else{return Err("E_UNSUPPORTED: Rust local state typed binder".into());};(id,Some(self.known_projection(&t.ty).ok_or("E_UNSUPPORTED: Rust local state exact local type")?))},_=>return Err("E_UNSUPPORTED: Rust local state destructuring".into())};
                if id.mutability.is_some()||id.by_ref.is_some()||id.subpat.is_some()||id.ident==map_name{return Err("E_SCOPE: additional mutation, reference escape or local map shadowing".into());}
                let init=l.init.as_ref().filter(|v|v.diverge.is_none()).ok_or("E_UNSUPPORTED: Rust local state initializer")?;
                let local=self.fresh_native()?;let name=id.ident.to_string();let mut next=env.clone();next.insert(name.clone(),variable(&local));
                if let Expr::Try(t)=&*init.expr{
                    let (tagged,payload,success,failed)=self.try_value(&t.expr,&env,depth+1)?;
                    if failed!="Err"||explicit.is_some_and(|p|p!=payload)||payload==Projection::OrderedSetMap{return Err("E_UNSUPPORTED: Rust local state fallible lexical payload projection".into());}
                    let sum_name=self.fresh_native()?;let sum=variable(&sum_name);self.types.insert(name,payload);
                    let continuation=self.local_flow(rest,map_name,current.clone(),&next,depth+1)?;
                    native_let(&sum_name,tagged,native_choice(native_equal(variant_tag(sum.clone()),constant(json!(success))),native_let(&local,variant_payload(sum.clone(),success),continuation),failure(current.clone(),variant_payload(sum,failed))))
                }else{let ty=explicit.or_else(||self.expression_type(&init.expr)).ok_or("E_UNSUPPORTED: Rust local state immutable type unknown")?;
                    if ty==Projection::OrderedSetMap{return Err("E_SCOPE: local map alias cannot escape".into());}
                    let value=self.expr(&init.expr,&env,depth+1)?;self.types.insert(name,ty);let continuation=self.local_flow(rest,map_name,current.clone(),&next,depth+1)?;native_let(&local,value,continuation)}
            },
            Stmt::Expr(Expr::If(branch),_)=>{
                let (cond,before)=if let Some(mutation)=self.local_insert_condition(&branch.cond,&env,map_name,current.clone(),depth+1)?{mutation}else{(self.expr(&branch.cond,&env,depth+1)?,current.clone())};
                let yes=self.local_flow(&branch.then_branch.stmts,map_name,before.clone(),&env,depth+1)?;
                let no=if let Some((_,otherwise))=&branch.else_branch{let Expr::Block(b)=otherwise.as_ref()else{return Err("E_UNSUPPORTED: local Rust state else branch outside exact block profile".into());};self.local_flow(&b.block.stmts,map_name,before.clone(),&env,depth+1)?}else{before};
                self.local_flow(rest,map_name,native_choice(cond,yes,no),&env,depth+1)?
            },
            Stmt::Expr(Expr::ForLoop(loop_),_)=>{
                if loop_.label.is_some(){return Err("E_UNSUPPORTED: labeled Rust local state loop".into());}
                let Pat::Ident(id)=loop_.pat.as_ref()else{return Err("E_UNSUPPORTED: original Rust local finite iteration binding".into());};if id.mutability.is_some()||id.by_ref.is_some()||id.subpat.is_some()||id.ident==map_name{return Err("E_SCOPE: local collection loop binding alias".into());}
                let values=self.finite_source_values(&loop_.expr,&env,depth+1)?;
                let item=self.fresh_native()?;let index=self.fresh_native()?;let acc=self.fresh_native()?;let mut body_env=env.clone();let name=id.ident.to_string();body_env.insert(name.clone(),variable(&item));
                let prior=self.types.clone();self.types.insert(name,Projection::BorrowedValue);
                let body=self.local_flow(&loop_.body.stmts,map_name,variable(&acc),&body_env,depth+1)?;self.types=prior;
                let folded=json!({"op":"fold","value":values,"initial":current,"itemName":item,"indexName":index,"accumulatorName":acc,"body":body});
                self.local_flow(rest,map_name,folded,&env,depth+1)?
            },
            Stmt::Expr(Expr::Return(r),_)=>{
                let Some(Expr::Call(call))=r.expr.as_deref()else{return Err("E_UNSUPPORTED: Rust local state only explicit early Err return".into());};let Expr::Path(p)=call.func.as_ref()else{return Err("E_UNSUPPORTED: Rust local state result constructor".into());};
                if self.exact_variant(&p.path)!=Some("Err")||call.args.len()!=1{return Err("E_UNSUPPORTED: Rust local state early successful or nonstandard return".into());}
                failure(current.clone(),self.error_string(&call.args[0],&env,depth+1)?)
            },
            Stmt::Expr(Expr::MethodCall(m),_)=>{
                let updated=self.local_set_insert(m,&env,map_name,current.clone(),depth+1)?.ok_or("E_UNSUPPORTED: original Rust state mutation is outside qualified local collection operations")?;
                self.local_flow(rest,map_name,updated,&env,depth+1)?
            },
            _=>return Err("E_UNSUPPORTED: Rust local state statement requires additional ownership/control flow semantics".into()),
        }}else{current.clone()};
        self.types=saved;
        Ok(native_let(&n,incoming,native_choice(get(current.clone(),"failed"),current,work)))
    }
}
pub(super) fn compile(c:&mut Compiler<'_>,block:&syn::Block,env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
    let Some((Stmt::Local(initial),rest))=block.stmts.split_first()else{return Err("E_UNSUPPORTED: original Rust local mutable map declaration".into());};
    let Pat::Ident(id)=&initial.pat else{return Err("E_UNSUPPORTED: original Rust local map needs simple binding".into());};
    if id.mutability.is_none()||id.by_ref.is_some()||id.subpat.is_some(){return Err("E_SCOPE: original Rust map ownership is not a unique mutable local".into());}
    let init=initial.init.as_ref().filter(|i|i.diverge.is_none()).ok_or("E_UNSUPPORTED: Rust local map initializer")?;
    if !c.source_collection_new(&init.expr,"BTreeMap"){return Err("E_UNSUPPORTED: original Rust local map needs exact BTreeMap::new".into());}
    let map_name=id.ident.to_string();let Some((last,work))=rest.split_last()else{return Err("E_UNSUPPORTED: original Rust local map result missing".into());};
    let Stmt::Expr(Expr::Call(call),None)=last else{return Err("E_UNSUPPORTED: original Rust local map terminal result".into());};
    let Expr::Path(p)=call.func.as_ref()else{return Err("E_UNSUPPORTED: original Rust local map terminal call".into());};
    if c.exact_variant(&p.path)!=Some("Ok")||call.args.len()!=1||!named(&call.args[0],&map_name){return Err("E_SCOPE: local map can only escape as original owned Result value".into());}
    let computation=c.local_flow(work,&map_name,normal(constant(json!({}))),env,depth+1)?;
    let result=c.fresh_native()?;let current=variable(&result);
    Ok(native_let(&result,computation,native_choice(get(current.clone(),"failed"),native_variant("Err",Some(get(current.clone(),"error"))),native_variant("Ok",Some(get(current,"map"))))))
}
