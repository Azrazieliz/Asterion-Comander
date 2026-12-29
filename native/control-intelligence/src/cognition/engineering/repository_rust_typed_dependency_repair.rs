//! Reconstruct real cross-module Rust call contracts from the validated
//! original source index and exact source syntax. Missing formal arguments
//! can be introduced only from an unshadowed, identically typed source-owned
//! caller binding with a known non-moving value interface. Preserve exact
//! source order and all existing operands; do not infer missing values or
//! dynamic target ownership.
use super::*;
use syn::visit::{self,Visit};

struct Calls{rows:Vec<syn::ExprCall>,shadowed:BTreeMap<String,usize>,has_macro:bool}
impl<'a> Visit<'a> for Calls{
 fn visit_expr_call(&mut self,v:&'a syn::ExprCall){self.rows.push(v.clone());visit::visit_expr_call(self,v);}
 fn visit_pat_ident(&mut self,v:&'a syn::PatIdent){*self.shadowed.entry(v.ident.to_string()).or_default()+=1;visit::visit_pat_ident(self,v);}
 fn visit_item(&mut self,_:&'a syn::Item){/* nested items have independent declaration scope */}
 fn visit_expr_closure(&mut self,_:&'a syn::ExprClosure){/* deferred closure owner remains unresolved */}
 fn visit_expr_async(&mut self,_:&'a syn::ExprAsync){/* deferred async owner remains unresolved */}
 fn visit_macro(&mut self,_:&'a syn::Macro){self.has_macro=true;}
}
fn identifier(expr:&syn::Expr)->Option<String>{
 let syn::Expr::Path(p)=expr else{return None;};if p.qself.is_some()||p.path.leading_colon.is_some()||p.path.segments.len()!=1||!matches!(p.path.segments[0].arguments,syn::PathArguments::None){return None;}Some(p.path.segments[0].ident.to_string())
}
fn called(expr:&syn::Expr)->Option<String>{let syn::Expr::Path(p)=expr else{return None;};if p.qself.is_some(){return None;}Some(p.path.segments.last()?.ident.to_string())}
fn copy_type(ty:&syn::Type)->bool{match ty{syn::Type::Path(v)if v.qself.is_none()&&v.path.segments.len()==1=>matches!(v.path.segments[0].ident.to_string().as_str(),"bool"|"char"|"i8"|"i16"|"i32"|"i64"|"i128"|"isize"|"u8"|"u16"|"u32"|"u64"|"u128"|"usize"|"f32"|"f64"),syn::Type::Reference(r)=>r.mutability.is_none(),_=>false}}
#[derive(Clone)]
struct Binding{ty:String,copy:bool,source:Value}
fn dominating_bindings(source:&str,f:&syn::ItemFn,call_start:usize,shadows:&BTreeMap<String,usize>)->BTreeMap<String,Binding>{
 let mut out=BTreeMap::new();
 for arg in &f.sig.inputs{let syn::FnArg::Typed(a)=arg else{continue;};let syn::Pat::Ident(p)=a.pat.as_ref()else{continue;};let name=p.ident.to_string();if shadows.get(&name).copied().unwrap_or(0)!=0{continue;}let range=a.span().byte_range();out.insert(name,Binding{ty:a.ty.to_token_stream().to_string(),copy:copy_type(&a.ty),source:json!({"actualOriginalBindingKind":"typed-caller-formal","actualOriginalBindingByteSpan":[range.start,range.end],"actualOriginalBindingSource":source.get(range)})});}
 // A top-level initialized declaration before the original call dominates
 // any reached call in a later ordinary statement. Conditional, shadowed,
 // destructured and deferred-scope locals are deliberately not acquired.
 for statement in &f.block.stmts{let syn::Stmt::Local(local)=statement else{continue;};let range=local.span().byte_range();if range.end>call_start||local.init.is_none(){continue;}let syn::Pat::Type(typed)=&local.pat else{continue;};let syn::Pat::Ident(p)=typed.pat.as_ref()else{continue;};let name=p.ident.to_string();if shadows.get(&name).copied()!=Some(1)||p.by_ref.is_some()||p.subpat.is_some()||!copy_type(&typed.ty){continue;}out.insert(name,Binding{ty:typed.ty.to_token_stream().to_string(),copy:true,source:json!({"actualOriginalBindingKind":"dominating-explicitly-typed-local","actualOriginalBindingByteSpan":[range.start,range.end],"actualOriginalBindingSource":source.get(range)})});}
 out
}
fn owned_line(source:&str,call:&syn::ExprCall)->Option<u64>{let range=call.func.span().byte_range();let before=source.get(..range.start)?;Some(before.bytes().filter(|x|*x==b'\n').count()as u64+1)}
fn original_production(path:&str)->bool{!path.split('/').any(|p|matches!(p,"test"|"tests"|"fixtures"|"acceptance"|"assessment"))&&!path.rsplit('/').next().is_some_and(|p|p.starts_with("test_")||p.ends_with("_test.rs"))}
fn edit_call(source:&str,caller:&Symbol,callee:&Symbol,caller_fn:&syn::ItemFn,callee_fn:&syn::ItemFn,call:&syn::ExprCall,shadows:&BTreeMap<String,usize>,edge:&Value)->Result<Option<Edit>,String>{
 let(Some(_),Some(target_types),Some(target_order))=(rust_params(caller_fn),rust_params(callee_fn),rust_order(callee_fn))else{return Ok(None);};
 let caller_bindings=dominating_bindings(source,caller_fn,call.span().byte_range().start,shadows);
 if call.args.len()>=target_order.len(){return Ok(None);}
 let mut present=Vec::new();for arg in &call.args{let Some(name)=identifier(arg)else{return Ok(None);};present.push(name);}
 if present.iter().collect::<BTreeSet<_>>().len()!=present.len(){return Ok(None);}
 let mut cursor=0;let mut added=Vec::new();
 for name in &target_order{
  if !caller_bindings.get(name).is_some_and(|binding|binding.copy&&target_types.get(name)==Some(&binding.ty)){return Ok(None);}
  if present.get(cursor)==Some(name){cursor+=1;}else{added.push(name.clone());}
 }
 if cursor!=present.len()||added.is_empty(){return Ok(None);}
 let span=call.span().byte_range();let before=source.get(span.clone()).ok_or("E_INTEGRITY: exact original Rust call expression extent")?;
 if before.contains("//")||before.contains("/*"){return Ok(None);}
 let callee_range=call.func.span().byte_range();let exact_callee=source.get(callee_range).ok_or("E_INTEGRITY: original Rust callable expression extent")?;
 let after=format!("{}({})",exact_callee,target_order.join(", "));
 // All existing operands remain the same original lexical names in
 // their existing order. Added shared references or primitive Copy values
 // cannot move another caller-owned value out of scope.
 let reason=json!({"kind":"original-rust-typed-missing-formal-source-repair","actualOriginalResolvedCallBinding":edge,"actualOriginalCallerDominatingTypedBindings":caller_bindings.iter().map(|(name,v)|(name,json!({"type":v.ty,"actualCopyOrSharedReference":v.copy,"actualOriginalSourceBinding":v.source}))).collect::<BTreeMap<_,_>>(),"actualOriginalTargetTypedFormals":target_types,"actualOriginalTargetParameterOrder":target_order,"actualExistingOriginalOperandsPreservedInOrder":present,"actualAddedUnshadowedCopySourceFormals":added,"actualOriginalSourceCallIdentity":exact_callee,"actualOriginalNoArgumentComputationOrDefaultInvented":true,"actualOriginalDynamicCallBehaviorEstablished":false,"actualOriginalCompileAndIndependentBehaviorRequired":true});
 Ok(Some(Edit{path:caller.path.clone(),start:span.start,end:span.end,before:before.into(),after,source:caller.id.clone(),target:callee.id.clone(),reason}))
}
pub(super) fn propose(snapshot:&Value,index:&Value,objective:&str,memory:u64,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 super::repository::validate_completed_index(snapshot,index,c)?;
 let (symbols,edges,ambiguities)=source_graph(index,c)?;
 let mut edits=Vec::<Edit>::new();let mut unresolved=Vec::new();let mut seen=BTreeSet::new();
 for (from,links) in &edges{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original Rust typed dependency repair".into());}
  let Some(caller)=symbols.get(from).filter(|s|s.language=="rust"&&original_production(&s.path)&&!sensitive(s)&&s.raw["parent"].is_null())else{continue;};
  let source=file(snapshot,&caller.path)?;let caller_fn=match rust_function(snapshot,caller){Ok(v)=>v,Err(_)=>continue;};
  let mut visitor=Calls{rows:Vec::new(),shadowed:BTreeMap::new(),has_macro:false};visitor.visit_block(&caller_fn.block);
  // A macro can introduce a shadowing binding or a call not represented by
  // the original source index. Leave that function unresolved, never guess.
  if visitor.has_macro{continue;}
  for (target,edge) in links{
   b.spend(1,1)?;
   let Some(callee)=symbols.get(target).filter(|s|s.language=="rust"&&original_production(&s.path)&&!sensitive(s)&&s.raw["parent"].is_null())else{continue;};
   let line=edge["line"].as_u64();let rows=visitor.rows.iter().filter(|v|called(&v.func).as_deref()==Some(callee.name.as_str())&&owned_line(source,v)==line).collect::<Vec<_>>();
   if rows.len()!=1{if !rows.is_empty(){unresolved.push(json!({"actualOriginalCaller":from,"actualOriginalTarget":target,"actualAmbiguousExactCallSiteSource":edge}));}continue;}
   let call=rows[0];let range=call.span().byte_range();if !seen.insert((caller.path.clone(),range.start,range.end)){continue;}
   let callee_fn=match rust_function(snapshot,callee){Ok(v)=>v,Err(_)=>continue;};
   if let Some(edit)=edit_call(source,caller,callee,&caller_fn,&callee_fn,call,&visitor.shadowed,edge)?{edits.push(edit);}
  }
 }
 if edits.is_empty(){return Ok(None);}
 edits.sort_by_key(|e|(e.path.clone(),e.start,e.end));
 if edits.windows(2).any(|p|p[0].path==p[1].path&&p[0].end>p[1].start){return Ok(None);}
 let (candidate,transaction)=materialize(snapshot,&edits,memory,c)?;
 let changed=edits.iter().map(|e|e.source.clone()).collect::<BTreeSet<_>>();let mut reverse=BTreeMap::<String,BTreeSet<String>>::new();for(from,links)in &edges{for(to,_)in links{reverse.entry(to.clone()).or_default().insert(from.clone());}}
 let mut affected=changed.clone();let mut pending=VecDeque::from_iter(changed.iter().cloned());while let Some(n)=pending.pop_front(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original Rust source dependent review scope".into());}b.spend(1,1)?;for p in reverse.get(&n).into_iter().flatten(){if affected.insert(p.clone()){pending.push_back(p.clone());}}}
 let source_obligations=affected.iter().filter_map(|id|symbols.get(id)).map(|s|json!({"actualOriginalDependentSourceRole":symbol_row(s),"actualIndependentOriginalBehaviorObservationRequired":true})).collect::<Vec<_>>();
 let frozen=digest("control.original-rust-typed-dependency-repair",&json!({"objective":hash(objective),"originalSourceManifest":transaction["originalSourceManifest"],"candidateSourceManifest":transaction["candidateSourceManifest"],"sourceEdits":transaction["sourceEdits"]}))?;
 let result=json!({"schema":"asterion.control.original-rust-typed-dependency-repair/1","state":"native-original-rust-typed-dependency-source-candidate-unverified","originalObjective":objective,"candidateSnapshot":candidate,"actualSourceTransaction":transaction,"sourceProposal":transaction,"frozenCandidateDigest":frozen,"actualOriginalChangedSourceRoles":changed,"actualOriginalTransitiveDependentSourceRoles":affected,"actualNativeDerivedIndependentSourceReviewObligations":source_obligations,"actualUnresolvedCompetingOriginalSourceCalls":ambiguities,"actualUnresolvedExactCallSiteObligations":unresolved,"actualOriginalSourcePreimagesVerified":true,"actualOriginalNativeInterpreterRequired":false,"actualHostCompilationEstablished":false,"actualIndependentOriginalBehaviorEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false,"productionActivationAuthorized":false,"publicationAuthorized":false});
 b.memory(&result)?;Ok(Some(result))
}
