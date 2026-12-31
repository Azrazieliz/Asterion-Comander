//! Static source effect and control-flow acquisition from exact Rust syntax.
//! This is an analysis of source possibilities, not a Rust interpreter,
//! macro expansion, compiler result, or assertion of runtime referent identity.
use super::*;
use quote::ToTokens;
use syn::{spanned::Spanned,visit::{self,Visit},Block,Expr,FnArg,ImplItem,Item,Pat,Signature,Stmt};
type Scope=BTreeMap<String,String>;
type R<T>=Result<T,String>;
struct RustUnit{base:Unit,file:syn::File}
struct Declaration<'a>{id:String,path:String,module:String,owner:String,name:String,span:(usize,usize),score:usize,conditions:Vec<String>,test_only:bool,sig:&'a Signature,body:&'a Block}
fn exact_span(unit:&Unit,sp:proc_macro2::Span)->Option<(usize,usize)>{
 fn point(unit:&Unit,p:proc_macro2::LineColumn)->Option<usize>{
  let start=*unit.lines.get(p.line.checked_sub(1)?)?;
  let end=unit.lines.get(p.line).copied().unwrap_or(unit.source.len());
  let line=unit.source.get(start..end)?;
  let at=if p.column==line.len(){p.column}else if p.column<=line.len()&&line.is_char_boundary(p.column){p.column}else{return None;};
  Some(start.checked_add(at)?)
 }
 let a=point(unit,sp.start())?;let z=point(unit,sp.end())?;(a<=z).then_some((a,z))
}
fn tokens(t:&impl ToTokens)->String{t.to_token_stream().to_string()}
fn path_name(path:&syn::Path)->String{path.segments.iter().map(|s|s.ident.to_string()).collect::<Vec<_>>().join("::")}
fn module_name(path:&str)->String{
 let tail=path.split("/src/").last().unwrap_or(path).trim_start_matches("src/").trim_end_matches(".rs");
 let mut parts=tail.split('/').filter(|s|!s.is_empty()).collect::<Vec<_>>();
 if parts.last().is_some_and(|v|matches!(*v,"lib"|"main"|"mod")){parts.pop();}
 if parts.is_empty(){"crate".into()}else{format!("crate::{}",parts.join("::"))}
}
fn source_scope(module:&str,part:&str)->String{if module.is_empty(){part.into()}else{format!("{module}::{part}")}}
fn push_declaration<'a>(unit:&'a RustUnit,sig:&'a Signature,body:&'a Block,module:&str,owner:&str,conditions:&[String],out:&mut Vec<Declaration<'a>>,goal:&BTreeSet<String>){
 if let Some(span)=exact_span(&unit.base,sig.span()).zip(exact_span(&unit.base,body.span())).map(|(a,z)|(a.0,z.1)){
  let name=sig.ident.to_string();let qualified=source_scope(owner,&name);
  let body_terms=unit.base.source.get(span.0..span.1).map(stems).unwrap_or_default();
  let score=stems(&name).intersection(goal).count()*100+stems(owner).intersection(goal).count()*25+body_terms.intersection(goal).count()*8;
  let id=format!("{}::{}@{}",unit.base.path,qualified,span.0);
  out.push(Declaration{id,path:unit.base.path.clone(),module:module.to_owned(),owner:owner.to_owned(),name,span,score,conditions:conditions.to_vec(),test_only:conditions.iter().any(|c|c=="cfg (test)"||c=="cfg(test)"),sig,body});
 }
}
fn conditions(parent:&[String],attrs:&[syn::Attribute])->Vec<String>{let mut out=parent.to_vec();out.extend(attrs.iter().filter(|a|a.path().is_ident("cfg")||a.path().is_ident("cfg_attr")).map(|a|tokens(&a.meta)));out}
fn declarations<'a>(unit:&'a RustUnit,items:&'a[Item],module:&str,conditional:&[String],out:&mut Vec<Declaration<'a>>,goal:&BTreeSet<String>,depth:usize,c:&AtomicBool)->R<()>{
 if depth>64{return Err("E_RESOURCE: Rust original declaration scope depth".into())}
 for item in items{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native Rust source declaration acquisition".into())}
  match item{
   Item::Fn(f)=>push_declaration(unit,&f.sig,&f.block,module,module,&conditions(conditional,&f.attrs),out,goal),
   Item::Impl(i)=>{let own=source_scope(module,&tokens(&*i.self_ty));for it in &i.items{if let ImplItem::Fn(f)=it{push_declaration(unit,&f.sig,&f.block,module,&own,&conditions(&conditions(conditional,&i.attrs),&f.attrs),out,goal);}}},
   Item::Trait(t)=>{let own=source_scope(module,&t.ident.to_string());for it in &t.items{if let syn::TraitItem::Fn(f)=it{if let Some(b)=&f.default{push_declaration(unit,&f.sig,b,module,&own,&conditions(&conditions(conditional,&t.attrs),&f.attrs),out,goal);}}}},
   Item::Mod(m)=>if let Some((_,children))=&m.content{let nested=source_scope(module,&m.ident.to_string());declarations(unit,children,&nested,&conditions(conditional,&m.attrs),out,goal,depth+1,c)?;},
   _=>{}
  }
 }Ok(())
}
fn named_path(path:&syn::Path,scope:&Scope)->String{
 let name=path_name(path);if path.segments.len()==1{scope.get(&name).cloned().unwrap_or(name)}else{name}
}
fn lexical(e:&Expr,s:&Scope)->Option<String>{
 match e{
  Expr::Path(p) if p.qself.is_none()=>Some(named_path(&p.path,s)),
  Expr::Field(f)=>Some(format!("{}.{}",lexical(&f.base,s)?,tokens(&f.member))),
  Expr::Index(i)=>Some(format!("{}[{}]",lexical(&i.expr,s)?,tokens(&*i.index))),
  Expr::Paren(p)=>lexical(&p.expr,s),Expr::Group(p)=>lexical(&p.expr,s),
  Expr::Unary(u) if matches!(u.op,syn::UnOp::Deref(_))=>Some(format!("*{}",lexical(&u.expr,s)?)),
  _=>None
 }
}
fn bind_pat(p:&Pat,s:&mut Scope,a:&mut Access,unit:&Unit){
 struct Names<'a>{names:Vec<&'a syn::PatIdent>}
 impl<'a> Visit<'a> for Names<'a>{fn visit_pat_ident(&mut self,p:&'a syn::PatIdent){self.names.push(p);visit::visit_pat_ident(self,p);}}
 let mut v=Names{names:vec![]};v.visit_pat(p);
 for p in v.names{let name=p.ident.to_string();let offset=exact_span(unit,p.ident.span()).map(|x|x.0).unwrap_or(0);
  let scoped=format!("{name}@{offset}");s.insert(name,scoped.clone());a.writes.insert(scoped);}
}
fn effect_category(tail:&str)->&'static str{
 match tail{
  "open"|"read"|"read_to_string"|"read_to_end"|"read_dir"|"metadata"|"get"|"load"|"query"=>"possible-resource-observation",
  "write"|"write_all"|"flush"|"sync_all"|"rename"|"remove_file"|"create_dir"|"commit"|"rollback"|"store"|"execute"=>"possible-resource-state-change",
  "push"|"extend"|"insert"|"remove"|"clear"|"pop"|"append"|"retain"|"sort"|"replace"|"get_mut"|"borrow_mut"=>"possible-object-mutation",
  "spawn"|"join"|"sleep"|"wait"|"lock"|"try_lock"|"recv"|"send"=>"possible-concurrent-or-time-boundary",
  _=>"unresolved-call-effect-boundary"
 }
}
struct Observe<'a>{scope:&'a Scope,access:Access,unit:&'a Unit,opaque:bool}
impl Observe<'_>{
 fn call(&mut self,callee:Option<String>,receiver:Option<String>,sp:proc_macro2::Span,category:&str){
  self.access.effects.insert(category.into());
  if matches!(category,"possible-object-mutation"|"possible-resource-state-change"){if let Some(r)=&receiver{self.access.mutates.insert(r.clone());}}
  self.access.calls.push(json!({"callee":callee,"receiverIdentity":receiver,"actualSourceSpan":exact_span(self.unit,sp).map(|(a,z)|[a,z]),"possibleEffectClass":category,"actualEffectEstablished":false}));
 }
}
impl<'ast> Visit<'ast> for Observe<'_>{
 fn visit_expr_path(&mut self,e:&'ast syn::ExprPath){if e.qself.is_none(){self.access.reads.insert(named_path(&e.path,self.scope));}}
 fn visit_expr_field(&mut self,e:&'ast syn::ExprField){if let Some(r)=lexical(&Expr::Field(e.clone()),self.scope){self.access.reads.insert(r);}else{visit::visit_expr_field(self,e);}}
 fn visit_expr_index(&mut self,e:&'ast syn::ExprIndex){if let Some(r)=lexical(&Expr::Index(e.clone()),self.scope){self.access.reads.insert(r);}self.visit_expr(&e.index);}
 fn visit_expr_assign(&mut self,e:&'ast syn::ExprAssign){self.visit_expr(&e.right);if let Some(r)=lexical(&e.left,self.scope){self.access.writes.insert(r);}else{self.visit_expr(&e.left);self.opaque=true;}}
 fn visit_expr_binary(&mut self,e:&'ast syn::ExprBinary){visit::visit_expr_binary(self,e);if matches!(e.op,syn::BinOp::AddAssign(_)|syn::BinOp::SubAssign(_)|syn::BinOp::MulAssign(_)|syn::BinOp::DivAssign(_)|syn::BinOp::RemAssign(_)|syn::BinOp::BitXorAssign(_)|syn::BinOp::BitAndAssign(_)|syn::BinOp::BitOrAssign(_)|syn::BinOp::ShlAssign(_)|syn::BinOp::ShrAssign(_)){if let Some(r)=lexical(&e.left,self.scope){self.access.writes.insert(r);}else{self.opaque=true;}}}
 fn visit_expr_reference(&mut self,e:&'ast syn::ExprReference){visit::visit_expr_reference(self,e);if e.mutability.is_some(){if let Some(r)=lexical(&e.expr,self.scope){self.access.mutates.insert(r);}self.access.effects.insert("possible-mutable-borrow".into());}}
 fn visit_expr_call(&mut self,e:&'ast syn::ExprCall){let name=if let Expr::Path(p)=&*e.func{Some(path_name(&p.path))}else{lexical(&e.func,self.scope)};let tail=name.as_deref().and_then(|v|v.rsplit("::").next()).unwrap_or("");let kind=effect_category(tail);self.call(name,None,e.span(),kind);self.visit_expr(&e.func);for arg in &e.args{self.visit_expr(arg);}}
 fn visit_expr_method_call(&mut self,e:&'ast syn::ExprMethodCall){let receiver=lexical(&e.receiver,self.scope);let method=e.method.to_string();self.call(receiver.as_ref().map(|v|format!("{v}.{method}")),receiver,e.span(),effect_category(&method));self.visit_expr(&e.receiver);for a in &e.args{self.visit_expr(a);}}
 fn visit_expr_await(&mut self,e:&'ast syn::ExprAwait){self.access.effects.insert("suspension-boundary".into());self.visit_expr(&e.base);}
 fn visit_expr_try(&mut self,e:&'ast syn::ExprTry){self.access.effects.insert("possible-early-error-return".into());self.visit_expr(&e.expr);}
 fn visit_macro(&mut self,m:&'ast syn::Macro){let name=path_name(&m.path);let tail=name.rsplit("::").next().unwrap_or("");let category=if matches!(tail,"assert"|"assert_eq"|"debug_assert"|"debug_assert_eq"|"panic"|"unreachable"|"todo"){ "possible-abort-boundary" }else{"opaque-unexpanded-Rust-macro"};self.call(Some(name),None,m.span(),category);self.opaque=true;}
 // Closure creation is not execution of its body. A later call remains a
 // separate, unresolved call binding unless original syntax identifies it.
 fn visit_expr_closure(&mut self,_:&'ast syn::ExprClosure){self.access.effects.insert("deferred-closure-body".into());}
 fn visit_expr_async(&mut self,_:&'ast syn::ExprAsync){self.access.effects.insert("deferred-async-body".into());}
 fn visit_block(&mut self,_:&'ast Block){self.opaque=true;}
}
fn observe(e:&Expr,s:&Scope,u:&Unit)->(Access,bool){let mut v=Observe{scope:s,unit:u,access:Access::default(),opaque:false};v.visit_expr(e);(v.access,v.opaque)}
fn guard_candidate(e:&Expr)->bool{matches!(e,Expr::If(_)|Expr::Match(_)|Expr::Let(_))||matches!(e,Expr::Macro(m) if path_name(&m.mac.path).rsplit("::").next().is_some_and(|n|matches!(n,"assert"|"assert_eq"|"debug_assert"|"debug_assert_eq")))}
fn add_node(cfg:&mut Cfg<'_>,kind:&str,loc:Option<(usize,usize)>,a:Access,scope:&[String],guard:bool,cert:bool)->R<usize>{
 if cfg.nodes.len()>=cfg.limit{return Err("E_RESOURCE: Rust original control-flow node admission".into())}
 let id=cfg.nodes.len();cfg.nodes.push(Node{id,kind:kind.into(),loc,access:a,phase:scope.to_vec(),certification:cert,invariant:guard,failure_outcome:None});Ok(id)
}
fn empty(cfg:&mut Cfg<'_>,kind:&str,p:&[String])->R<usize>{add_node(cfg,kind,None,Access::default(),p,false,false)}
fn merge(a:&mut Exits,b:Exits){a.normal.extend(b.normal);a.breaks.extend(b.breaks);a.continues.extend(b.continues);a.terminal.extend(b.terminal);}
fn node_expr(cfg:&mut Cfg<'_>,e:&Expr,s:&Scope,p:&[String],kind:&str,prior:&[usize],cert:bool)->R<usize>{
 let (access,opaque)=observe(e,s,cfg.unit);let guarded=guard_candidate(e);
 let try_return=access.effects.contains("possible-early-error-return");
 let n=add_node(cfg,kind,exact_span(cfg.unit,e.span()),access,p,guarded,cert)?;
 if cert{let value=match e{Expr::Return(r)=>r.expr.as_deref(),other=>Some(other)};cfg.nodes[n].failure_outcome=value.and_then(|v|match v{Expr::Lit(x)if matches!(&x.lit,syn::Lit::Bool(b)if !b.value)=>Some("explicit-false-result"),Expr::Call(x)if matches!(&*x.func,Expr::Path(p)if p.path.segments.last().is_some_and(|s|s.ident=="Err"))=>Some("possible-explicit-error-result"),_=>None});}
 cfg.connect(prior,n,"normal");
 if opaque{cfg.unresolved.push(json!({"node":n,"reason":"unexpanded macro, deferred expression body or unresolved original expression effect"}));}
 if try_return{cfg.unresolved.push(json!({"node":n,"reason":"operator ? may propagate an error or residual before the following statement"}));}
 Ok(n)
}
fn flow_block(cfg:&mut Cfg<'_>,b:&Block,incoming:Vec<usize>,outer:&Scope,phase:&[String],depth:usize,c:&AtomicBool,tail_returns:bool)->R<Exits>{
 if depth>64{return Err("E_RESOURCE: Rust original flow nesting".into())}
 let mut scope=outer.clone();let mut current=incoming;let mut result=Exits::default();
 for (i,stmt) in b.stmts.iter().enumerate(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original Rust source control flow".into())}
  match stmt{
   Stmt::Local(l)=>{
    let mut init_exit=current.clone();
    if let Some(init)=&l.init{
     let r=flow_expr(cfg,&init.expr,init_exit,&scope,phase,depth+1,c,false)?;
     init_exit=r.normal;result.terminal.extend(r.terminal);result.breaks.extend(r.breaks);result.continues.extend(r.continues);
     if let Some((_,diverge))=&init.diverge{
      let branch=empty(cfg,"let-else-pattern-test",phase)?;cfg.connect(&init_exit,branch,"normal");let success=empty(cfg,"pattern-matched",phase)?;let failure=empty(cfg,"pattern-not-matched",phase)?;cfg.edge(branch,success,"pattern-matched");cfg.edge(branch,failure,"pattern-not-matched");
      let mut fail_phase=phase.to_vec();fail_phase.push(format!("let-else:{branch}:failure"));
      let r=flow_expr(cfg,diverge,vec![failure],&scope,&fail_phase,depth+1,c,false)?;
      if !r.normal.is_empty(){cfg.unresolved.push(json!({"node":branch,"reason":"let-else diverging branch returned a possible normal path; original type semantics remain unresolved"}));}
      result.terminal.extend(r.terminal);result.breaks.extend(r.breaks);result.continues.extend(r.continues);init_exit=vec![success];
     }
    }
    let mut a=Access::default();bind_pat(&l.pat,&mut scope,&mut a,cfg.unit);
    let id=add_node(cfg,"local-binding",exact_span(cfg.unit,l.span()),a,phase,false,false)?;cfg.connect(&init_exit,id,"normal");current=vec![id];
   }
   Stmt::Expr(e,semicolon)=>{let tail=tail_returns&&i+1==b.stmts.len()&&semicolon.is_none();let r=flow_expr(cfg,e,current,&scope,phase,depth+1,c,tail)?;current=r.normal;result.terminal.extend(r.terminal);result.breaks.extend(r.breaks);result.continues.extend(r.continues);}
   Stmt::Item(it)=>{let id=add_node(cfg,"local-item-declaration",exact_span(cfg.unit,it.span()),Access::default(),phase,false,false)?;cfg.connect(&current,id,"normal");cfg.unresolved.push(json!({"node":id,"reason":"local declarations are not executed while encountered"}));current=vec![id];}
   Stmt::Macro(m)=>{let mut o=Observe{scope:&scope,access:Access::default(),unit:cfg.unit,opaque:false};o.visit_macro(&m.mac);let id=add_node(cfg,"macro-statement",exact_span(cfg.unit,m.span()),o.access,phase,false,false)?;cfg.connect(&current,id,"normal");cfg.unresolved.push(json!({"node":id,"reason":"macro expansion requires exact compiler source"}));current=vec![id];}
  }
 }
 result.normal=current;Ok(result)
}
fn flow_expr(cfg:&mut Cfg<'_>,e:&Expr,incoming:Vec<usize>,s:&Scope,p:&[String],d:usize,c:&AtomicBool,tail:bool)->R<Exits>{
 if d>64{return Err("E_RESOURCE: Rust original expression branch nesting".into())}
 let mut result=Exits::default();
 match e{
  Expr::Block(b)=>return flow_block(cfg,&b.block,incoming,s,p,d+1,c,tail),
  Expr::If(i)=>{
   let test= node_expr(cfg,&i.cond,s,p,"if-condition",&incoming,false)?;cfg.nodes[test].invariant=true;if cfg.nodes[test].access.effects.contains("possible-early-error-return"){result.terminal.push(test);}
   let yes=empty(cfg,"branch-true",p)?;let no=empty(cfg,"branch-false",p)?;cfg.edge(test,yes,"condition-true");cfg.edge(test,no,"condition-false");
   let mut ys=s.clone();if let Expr::Let(l)=&*i.cond{let mut a=Access::default();bind_pat(&l.pat,&mut ys,&mut a,cfg.unit);cfg.nodes[yes].access.writes.extend(a.writes);}
   let mut py=p.to_vec();py.push(format!("if:{test}:true"));let mut pn=p.to_vec();pn.push(format!("if:{test}:false"));
   merge(&mut result,flow_block(cfg,&i.then_branch,vec![yes],&ys,&py,d+1,c,tail)?);
   merge(&mut result,if let Some((_,e))=&i.else_branch{flow_expr(cfg,e,vec![no],s,&pn,d+1,c,tail)?}else{Exits{normal:vec![no],..Default::default()}});
  }
  Expr::Match(m)=>{
   let test=node_expr(cfg,&m.expr,s,p,"match-subject",&incoming,false)?;if cfg.nodes[test].access.effects.contains("possible-early-error-return"){result.terminal.push(test);}
   for (ordinal,arm) in m.arms.iter().enumerate(){
    let mut branch=s.clone();let mut a=Access::default();bind_pat(&arm.pat,&mut branch,&mut a,cfg.unit);
    let mut ap=p.to_vec();ap.push(format!("match:{test}:arm:{ordinal}"));
    let entry=add_node(cfg,"match-pattern",exact_span(cfg.unit,arm.pat.span()),a,&ap,true,false)?;cfg.edge(test,entry,"possible-pattern-match");
    let start=if let Some((_,g))=&arm.guard{let g=node_expr(cfg,g,&branch,&ap,"match-guard",&[entry],false)?;cfg.unresolved.push(json!({"node":g,"reason":"guard failure may continue to a later original match arm"}));g}else{entry};
    merge(&mut result,flow_expr(cfg,&arm.body,vec![start],&branch,&ap,d+1,c,tail)?);
   }
   cfg.unresolved.push(json!({"node":test,"reason":"original pattern exhaustiveness, guard ordering and type-dependent moves need Rust type evidence"}));
  }
  Expr::Loop(l)=>{let entry=empty(cfg,"loop-entry",p)?;cfg.connect(&incoming,entry,"normal");let x=flow_block(cfg,&l.body,vec![entry],s,p,d+1,c,false)?;cfg.connect(&x.normal,entry,"loop-next");cfg.connect(&x.continues,entry,"loop-continue");result.normal=x.breaks;result.terminal=x.terminal;if l.label.is_some(){cfg.unresolved.push(json!({"node":entry,"reason":"labeled break resolution not established"}));}}
  Expr::While(w)=>{let test=node_expr(cfg,&w.cond,s,p,"while-condition",&incoming,false)?;let entry=empty(cfg,"loop-iteration",p)?;let done=empty(cfg,"loop-condition-false",p)?;cfg.edge(test,entry,"condition-true");cfg.edge(test,done,"condition-false");let mut child=s.clone();if let Expr::Let(l)=&*w.cond{let mut a=Access::default();bind_pat(&l.pat,&mut child,&mut a,cfg.unit);cfg.nodes[entry].access.writes.extend(a.writes);}let x=flow_block(cfg,&w.body,vec![entry],&child,p,d+1,c,false)?;cfg.connect(&x.normal,test,"loop-next");cfg.connect(&x.continues,test,"loop-continue");result.normal=vec![done];result.normal.extend(x.breaks);result.terminal=x.terminal;if w.label.is_some(){cfg.unresolved.push(json!({"node":test,"reason":"labeled loop resolution not established"}));}}
  Expr::ForLoop(f)=>{let iterable=node_expr(cfg,&f.expr,s,p,"for-iteration-source",&incoming,false)?;let test=empty(cfg,"iterator-next",p)?;cfg.edge(iterable,test,"iterator-creation");let mut child=s.clone();let mut a=Access::default();bind_pat(&f.pat,&mut child,&mut a,cfg.unit);let entry=add_node(cfg,"loop-pattern-binding",exact_span(cfg.unit,f.pat.span()),a,p,false,false)?;let done=empty(cfg,"loop-exhausted",p)?;cfg.edge(test,entry,"possible-next-item");cfg.edge(test,done,"iterator-exhausted");let x=flow_block(cfg,&f.body,vec![entry],&child,p,d+1,c,false)?;cfg.connect(&x.normal,test,"possible-next-item");cfg.connect(&x.continues,test,"loop-continue");result.normal=vec![done];result.normal.extend(x.breaks);result.terminal=x.terminal;cfg.unresolved.push(json!({"node":test,"reason":"iterator next, drop and labeled exits are possible static paths, not proven trait dispatch"}));}
  Expr::Return(r)=>{let id=node_expr(cfg,e,s,p,"explicit-return",&incoming,true)?;if r.expr.as_ref().is_some_and(|e|matches!(&**e,Expr::If(_)|Expr::Match(_)|Expr::Block(_))){cfg.unresolved.push(json!({"node":id,"reason":"nested return-value computation requires further expression flow"}));}result.terminal.push(id);}
  Expr::Break(b)=>{let id=node_expr(cfg,e,s,p,"break",&incoming,false)?;if b.label.is_some(){cfg.unresolved.push(json!({"node":id,"reason":"labeled break target unresolved"}));}result.breaks.push(id);}
  Expr::Continue(x)=>{let id=node_expr(cfg,e,s,p,"continue",&incoming,false)?;if x.label.is_some(){cfg.unresolved.push(json!({"node":id,"reason":"labeled continue target unresolved"}));}result.continues.push(id);}
  _=>{let id=node_expr(cfg,e,s,p,"expression",&incoming,tail)?;if cfg.nodes[id].access.effects.contains("possible-early-error-return"){result.terminal.push(id);}result.normal.push(id);}
 }Ok(result)
}
fn parameter_rows(sig:&Signature,scope:&mut Scope,entry:&mut Access,unit:&Unit)->Vec<Value>{
 let mut rows=vec![];for a in &sig.inputs{match a{FnArg::Receiver(r)=>{let id=format!("self@{}",exact_span(unit,r.span()).map(|v|v.0).unwrap_or(0));scope.insert("self".into(),id.clone());entry.writes.insert(id.clone());rows.push(json!({"identity":id,"actualOriginalReceiver":tokens(r)}));},FnArg::Typed(t)=>{bind_pat(&t.pat,scope,entry,unit);rows.push(json!({"pattern":tokens(&*t.pat),"actualOriginalType":tokens(&*t.ty)}));}}}rows
}
fn candidates(callee:&str,f:&Declaration<'_>,decls:&[Declaration<'_>])->(Vec<String>,&'static str){
 if callee.contains('.') {return (vec![],"unresolved-Rust-method-trait-or-dynamic-call")}
 let mut exact=BTreeSet::new();
 if !callee.contains("::"){for d in decls{if d.name==callee&&(d.owner==f.owner||d.owner==f.module){exact.insert(d.id.clone());}}}
 else{
  let original=callee.strip_prefix("self::").map(|r|source_scope(&f.module,r)).or_else(||callee.strip_prefix("super::").and_then(|r|f.module.rsplit_once("::").map(|(parent,_)|source_scope(parent,r)))).unwrap_or_else(||callee.to_owned());
  for d in decls{if source_scope(&d.owner,&d.name)==original{exact.insert(d.id.clone());}}
 }
 let class=match exact.len(){0=>"unresolved-Rust-import-or-external-binding",1=>"exact-static-Rust-declaration-candidate",_=>"ambiguous-Rust-source-declaration-candidates"};
 (exact.into_iter().collect(),class)
}
pub(super) fn acquire(files:&[Value],manifest:&BTreeMap<String,String>,goal:&BTreeSet<String>,focus:&BTreeSet<(String,usize)>,memory:u64,c:&AtomicBool,remaining_functions:usize,remaining_nodes:usize,remaining_output:u64)->R<(usize,Vec<Value>,Vec<Value>,Vec<Value>,usize,u64)>{
 let mut units=Vec::new();let mut skipped=Vec::new();let mut retained=0u64;
 let mut rows=files.iter().filter(|r|r["path"].as_str().is_some_and(|p|p.ends_with(".rs"))).collect::<Vec<_>>();
 rows.sort_by_key(|r|(Reverse(focus.iter().any(|(path,_)|r["path"]==*path)),Reverse(stems(r["path"].as_str().unwrap_or("")).intersection(goal).count()),r["path"].as_str().unwrap_or("").to_owned()));
 for row in rows{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native Rust source acquisition".into())}
  let path=nonempty(row,"path")?;let source=row["source"].as_str().ok_or("E_SCOPE: original Rust source bytes")?;
  let estimate=(source.len()as u64).saturating_mul(16);
  if retained.saturating_add(estimate)>memory/3{skipped.push(json!({"path":path,"reason":"original Rust AST physical memory grant deferred"}));continue;}
  let file=match syn::parse_file(source){Ok(f)=>f,Err(e)=>{skipped.push(json!({"path":path,"actualSourceParseDiagnostic":e.to_string()}));continue;}};
  retained=retained.saturating_add(estimate);let mut lines=vec![0];for(i,b)in source.bytes().enumerate(){if b==b'\n'{lines.push(i+1);}}
  let sha=manifest.get(&path).ok_or("E_SCOPE: original Rust source manifest")?.clone();
  let module=module_name(&path);units.push(RustUnit{base:Unit{path,module,source:source.into(),sha,lines,ast:Value::Null,imports:BTreeMap::new()},file});
 }
 let mut decls=vec![];for u in &units{declarations(u,&u.file.items,&u.base.module,&[],&mut decls,goal,0,c)?;}
 let total=decls.len();let test_requested=goal.iter().any(|v|matches!(v.as_str(),"test"|"qualif"|"regression"));decls.sort_by_key(|d|(d.test_only&&!test_requested,Reverse(d.score),d.id.clone()));
 let mut reports=vec![];let mut links=vec![];let mut nodes=0usize;let mut bytes=0u64;
 let mut visited=BTreeSet::<String>::new();let mut preferred=BTreeMap::<String,usize>::new();
 // Source-derived failed guard witnesses are an independent observation
 // of a relevant declaration. Follow exact possible incoming calls as
 // well as outgoing dependencies, without calling unknown runtime code.
 if !focus.is_empty(){
  struct Calls{names:BTreeSet<String>}
  impl<'a> Visit<'a> for Calls{fn visit_expr_call(&mut self,call:&'a syn::ExprCall){if let Expr::Path(p)=call.func.as_ref(){if p.qself.is_none(){self.names.insert(path_name(&p.path));}}visit::visit_expr_call(self,call);}fn visit_item(&mut self,_:&'a Item){}}
  let max_score=decls.iter().map(|d|d.score).max().unwrap_or(0).saturating_mul(3).saturating_add(100);
  let mut incoming=BTreeMap::<String,BTreeSet<String>>::new();let mut scanned=0u64;
  for d in &decls{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source guard dependency acquisition".into());}scanned=scanned.saturating_add(d.span.1.saturating_sub(d.span.0)as u64);if scanned>memory/12{break;}
   let mut calls=Calls{names:BTreeSet::new()};calls.visit_block(d.body);
   for callee in calls.names{let (target,_)=candidates(&callee,d,&decls);if let [target]=target.as_slice(){incoming.entry(target.clone()).or_default().insert(d.id.clone());}}
  }
  let mut frontier=std::collections::VecDeque::new();
  for d in &decls{if focus.contains(&(d.path.clone(),d.span.0)){preferred.insert(d.id.clone(),max_score);frontier.push_back((d.id.clone(),max_score));}}
  while let Some((at,weight))=frontier.pop_front(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: source guard caller frontier".into());}let next=weight/2;if next==0{continue;}for caller in incoming.get(&at).into_iter().flatten(){let slot=preferred.entry(caller.clone()).or_default();if next>*slot{*slot=next;frontier.push_back((caller.clone(),next));}}}
 }

 while reports.len()<remaining_functions{
  let next=decls.iter().filter(|d|!visited.contains(&d.id)).max_by_key(|d|(!d.test_only||test_requested,preferred.get(&d.id).copied().unwrap_or(0).saturating_add(d.score),Reverse(d.id.clone())));
  let Some(f)=next else{break};visited.insert(f.id.clone());
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original Rust source effect computation".into())}
  if nodes>=remaining_nodes{break;}
  let unit=&units.iter().find(|u|u.base.path==f.path).unwrap().base;
  let mut cfg=Cfg{unit,nodes:vec![],edges:BTreeSet::new(),unresolved:vec![],limit:remaining_nodes.saturating_sub(nodes).min((f.span.1.saturating_sub(f.span.0)/12).saturating_add(64))};
  let mut scope=Scope::new();let mut access=Access::default();let parameters=parameter_rows(f.sig,&mut scope,&mut access,unit);
  let entry=add_node(&mut cfg,"function-entry",None,access,&[],false,false)?;
  let mut complete=true;
  let result=match flow_block(&mut cfg,f.body,vec![entry],&scope,&[],0,c,true){Ok(v)=>Some(v),Err(e)if e.starts_with("E_RESOURCE")=>{complete=false;cfg.unresolved.push(json!({"reason":e,"actualPartialSourceGraphPreserved":true}));None},Err(e)=>return Err(e)};
  if let Some(result)=result{
   match empty(&mut cfg,"function-exit",&[]){Ok(exit)=>{cfg.connect(&result.normal,exit,"possible-normal-return");cfg.connect(&result.terminal,exit,"explicit-or-residual-return");},Err(e)=>{complete=false;cfg.unresolved.push(json!({"reason":e,"actualPartialSourceGraphPreserved":true}));}}
   if !result.breaks.is_empty()||!result.continues.is_empty(){cfg.unresolved.push(json!({"reason":"original loop abrupt target unresolved"}));}
  }
  let mut call_links=vec![];for n in &mut cfg.nodes{for call in &mut n.access.calls{
   let (targets,class)=call["callee"].as_str().map(|v|candidates(v,f,&decls)).unwrap_or((vec![],"unresolved-Rust-computed-call"));
   if targets.len()==1{
    call_links.push(json!({"caller":f.id,"sourceNode":n.id,"possibleTarget":targets[0],"sourceResolution":class,"runtimeBindingEstablished":false}));
    // Follow exact original call declarations before another unrelated
    // lexical match. Priority decays along the actual source path.
    let inherited=preferred.get(&f.id).copied().unwrap_or(0);
    let next=f.score.saturating_mul(2).saturating_add(inherited/2);
    preferred.entry(targets[0].clone()).and_modify(|v|*v=(*v).max(next)).or_insert(next);
   }
   call["candidateSourceFunctions"]=json!(targets);call["sourceResolution"]=json!(class);
  }}
  let flow=match dataflow(&cfg,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>json!({"state":"bounded-dataflow-unresolved","reason":e}),Err(e)=>return Err(e)};let frontiers=invariant_frontier(&cfg,c)?;
  let graph=cfg.nodes.iter().map(|n|json!({"node":n.id,"statementKind":n.kind,"actualSourceSpan":n.loc.map(|(a,z)|[a,z]),"actualSourcePhasePath":n.phase,"readIdentities":n.access.reads,"writtenIdentities":n.access.writes,"possibleMutatedReceiverIdentities":n.access.mutates,"observedCallableExpressions":n.access.calls,"possibleEffectClasses":n.access.effects,"actualSourceInvariantGuard":n.invariant,"actualSourceReturnCertificationCandidate":n.certification,"actualExplicitFailureOutcome":n.failure_outcome,"sourceRuntimeEffectEstablished":false})).collect::<Vec<_>>();
  let edges=cfg.edges.iter().map(|(a,b,k)|json!({"from":a,"to":b,"possibleControlFlow":k})).collect::<Vec<_>>();
  let(failure_frontiers,failure_complete)=failure_effect_frontiers(&cfg,remaining_output.saturating_sub(bytes)/2,c)?;let report=json!({"actualFunctionId":f.id,"actualSourcePath":f.path,"actualSourceSha256":unit.sha,"actualDeclarationSpan":[f.span.0,f.span.1],"sourceRoleScore":f.score,"actualOriginalSourceConfigurationConditions":f.conditions,"actualTestOnlySourceDeclaration":f.test_only,"actualCompleteSourceControlFlowGraph":complete,"sourceDeclaredParameters":parameters,"sourceLanguage":"rust","pureTypedEntryNotRequired":true,"actualRustTraitOrBorrowResolutionEstablished":false,"actualControlFlowNodes":graph,"possibleControlFlowEdges":edges,"lexicalDataflow":flow,"possibleInvariantInvalidationFrontiers":frontiers,"possibleOriginalFailureEffectFrontiers":failure_frontiers,"actualFailureEffectFrontiersComplete":failure_complete,"unresolvedControlSemantics":cfg.unresolved});
  let extent=resident_bytes(&report)?;if bytes.saturating_add(extent)>remaining_output{skipped.push(json!({"actualFunction":f.id,"reason":"original Rust graph physical output grant deferred"}));break;}bytes+=extent;nodes+=cfg.nodes.len();links.extend(call_links);reports.push(report);
 }
 let retained=reports.iter().filter_map(|r|r["actualFunctionId"].as_str()).collect::<BTreeSet<_>>();
 let deferred=decls.iter().filter(|d|!retained.contains(d.id.as_str())).map(|d|json!({"actualFunctionId":d.id,"actualSourcePath":d.path,"actualSourceDeclarationSpan":[d.span.0,d.span.1],"actualSourceRoleScore":d.score,"actualDiscoveredSourceDependencyPriority":preferred.get(&d.id),"actualOriginalConditionalConfiguration":d.conditions})).collect::<Vec<_>>();
 if !deferred.is_empty(){skipped.push(json!({"reason":"original Rust source frontier deferred by current physical graph reservation","actualDeferredOriginalDeclarations":deferred,"actualSourceLimitIsWorkingReservation":true}));}
 Ok((total,reports,links,skipped,nodes,bytes))
}
