//! Strict static original Rust assertion extraction. Same-module resolution
//! only; never execute build scripts, test macros, fixture functions or tests.
use serde_json::{json,Value};use std::{collections::BTreeMap,sync::atomic::{AtomicBool,Ordering}};
use syn::{Expr,Item,ItemFn,Pat,Stmt,Macro,UseTree,parse::Parser,punctuated::Punctuated,Token,spanned::Spanned};
fn path_names(path:&syn::Path)->Option<Vec<String>>{if path.leading_colon.is_some()||path.segments.iter().any(|s|!s.arguments.is_empty()){return None;}Some(path.segments.iter().map(|s|s.ident.to_string()).collect())}
fn literal(expr:&Expr,locals:&BTreeMap<String,Value>,source:&str,json_macro:bool)->Option<Value>{
 match expr{
  Expr::Reference(v)if v.mutability.is_none()=>literal(&v.expr,locals,source,json_macro),
  Expr::Paren(v)=>literal(&v.expr,locals,source,json_macro),
  Expr::Lit(v)=>match &v.lit{syn::Lit::Bool(x)=>Some(json!(x.value)),syn::Lit::Str(x)=>Some(json!(x.value())),syn::Lit::Char(x)=>Some(json!(x.value().to_string())),syn::Lit::Int(x)=>x.base10_parse::<i64>().ok().map(|n|json!(n)).or_else(||x.base10_parse::<u64>().ok().map(|n|json!(n))),_=>None},
  Expr::Unary(v)if matches!(v.op,syn::UnOp::Neg(_))=>Some(json!(literal(&v.expr,locals,source,json_macro)?.as_i64()?.checked_neg()?)),
  Expr::Array(v)=>Some(json!(v.elems.iter().map(|x|literal(x,locals,source,json_macro)).collect::<Option<Vec<_>>>()?)),
  Expr::Path(v)if v.qself.is_none()=>{let names=path_names(&v.path)?;if names.len()==1{locals.get(&names[0]).cloned()}else{None}},
  Expr::Macro(v)if json_macro&&path_names(&v.mac.path).is_some_and(|p|p==["json"]||p==["serde_json","json"])=>{
   // Only JSON lexical data, not Rust expressions or interpolations.
   let lo=v.mac.delimiter.span().open().byte_range().end;let hi=v.mac.delimiter.span().close().byte_range().start;
   serde_json::from_str(source.get(lo..hi)?).ok()
  }
  _=>None,
 }
}
fn names_in_use(tree:&UseTree,prefix:&[String],result:&mut Vec<Vec<String>>){match tree{
 UseTree::Path(p)=>{let mut n=prefix.to_vec();n.push(p.ident.to_string());names_in_use(&p.tree,&n,result);},
 UseTree::Name(p)=>{let mut n=prefix.to_vec();n.push(p.ident.to_string());result.push(n);},
 UseTree::Glob(_)=>{let mut n=prefix.to_vec();n.push("*".into());result.push(n);},
 UseTree::Group(g)=>for item in &g.items{names_in_use(item,prefix,result);},
 UseTree::Rename(p)=>{let mut n=prefix.to_vec();n.push("<rename>".into());n.push(p.rename.to_string());result.push(n);},
}}
fn test_attrs(f:&ItemFn)->bool{f.attrs.iter().any(|a|a.path().is_ident("test"))&&f.attrs.iter().all(|a|matches!(a.path().get_ident().map(ToString::to_string).as_deref(),Some("test"|"doc")))&&f.sig.inputs.is_empty()&&f.sig.asyncness.is_none()&&f.sig.unsafety.is_none()}
fn call_input(expr:&Expr,target:&str,unqualified:bool,nested:bool,locals:&BTreeMap<String,Value>,params:&[String],source:&str,json_macro:bool)->Option<Value>{
 let Expr::Call(call)=expr else{return None};let Expr::Path(path)=call.func.as_ref()else{return None};if path.qself.is_some(){return None;}let names=path_names(&path.path)?;
 if !(unqualified&&names==[target]&&!locals.contains_key(target)||nested&&names==["super",target]||!nested&&names==["self",target])||call.args.len()!=params.len(){return None;}
 Some(Value::Object(params.iter().cloned().zip(call.args.iter().map(|x|literal(x,locals,source,json_macro)).collect::<Option<Vec<_>>>()?).collect()))
}
fn assertion(mac:&Macro,target:&str,unqualified:bool,nested:bool,locals:&BTreeMap<String,Value>,params:&[String],source:&str,json_macro:bool)->Option<(Value,Value)>{
 let name=mac.path.get_ident()?.to_string();
 let args=Punctuated::<Expr,Token![,]>::parse_terminated.parse2(mac.tokens.clone()).ok()?.into_iter().collect::<Vec<_>>();
 let input=|expr:&Expr|call_input(expr,target,unqualified,nested,locals,params,source,json_macro);
 match name.as_str(){
  "assert" if !args.is_empty()=>if let Expr::Unary(neg)=&args[0]{if matches!(neg.op,syn::UnOp::Not(_)){Some((input(&neg.expr)?,json!(false)))}else{None}}else{Some((input(&args[0])?,json!(true)))},
  "assert_eq" if args.len()>=2=>input(&args[0]).zip(literal(&args[1],locals,source,json_macro)).or_else(||input(&args[1]).zip(literal(&args[0],locals,source,json_macro))),
  _=>None,
 }
}
fn inspect_functions(items:&[Item],target:&str,nested:bool,params:&[String],source:&str,path:&str,results:&mut Vec<Value>,counts:&mut (usize,usize),cancel:&AtomicBool)->Result<(),String>{
 let mut uses=vec![];for item in items{if let Item::Use(u)=item{names_in_use(&u.tree,&[],&mut uses);}}
 let qualified_json=uses.iter().any(|p|p==&["serde_json","json"]||p==&["serde_json","*"]);
 // No other glob, local shadowing of target, or user assertion macro.
 let target_shadow=items.iter().any(|i|matches!(i,Item::Fn(f)if nested&&f.sig.ident==target)||matches!(i,Item::Const(f)if f.ident==target)||matches!(i,Item::Static(f)if f.ident==target));
 let macro_shadow=items.iter().any(|i|matches!(i,Item::Macro(_)))||uses.iter().any(|p|p.last().is_some_and(|n|matches!(n.as_str(),"assert"|"assert_eq"|"assert_ne"|"json"))&&p!=&["serde_json","json"]);if macro_shadow{return Ok(())}
 let super_import=uses.iter().any(|p|p==&["super","*"]||p==&["super",target]);
 let ambiguous_import=uses.iter().any(|p|p.last().is_some_and(|n|n==target||n=="*")&&p!=&["super",target]&&p!=&["super","*"]&&p!=&["serde_json","*"]);
 let unqualified=!target_shadow&&!ambiguous_import&&(!nested||super_import);
 for item in items{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original Rust assertion extraction".into());}
  let Item::Fn(f)=item else{continue};if !test_attrs(f){continue;}counts.0+=1;
  let mut locals=BTreeMap::new();let mut cases=vec![];let mut valid=true;
  for stmt in &f.block.stmts{match stmt{
   Stmt::Local(l)=>{let Pat::Ident(p)=&l.pat else{valid=false;break;};if p.mutability.is_some()||p.by_ref.is_some()||p.subpat.is_some()||l.attrs.len()>0{valid=false;break;}let Some(init)=&l.init else{valid=false;break;};if init.diverge.is_some(){valid=false;break;}
    let Some(value)=literal(&init.expr,&locals,source,qualified_json)else{valid=false;break;};if locals.insert(p.ident.to_string(),value).is_some(){valid=false;break;}
   },
   Stmt::Macro(m)=>{if !m.mac.path.get_ident().is_some_and(|n|n=="assert"||n=="assert_eq"||n=="assert_ne"){valid=false;break;}if let Some((input,expected))=assertion(&m.mac,target,unqualified,nested,&locals,params,source,qualified_json){cases.push((m.span().byte_range(),input,expected,locals.clone()));}},
   Stmt::Expr(Expr::Macro(m),_)=>{if !m.mac.path.get_ident().is_some_and(|n|n=="assert"||n=="assert_eq"||n=="assert_ne"){valid=false;break;}if let Some((input,expected))=assertion(&m.mac,target,unqualified,nested,&locals,params,source,qualified_json){cases.push((m.span().byte_range(),input,expected,locals.clone()));}},
   _=>{valid=false;break;}
  }}
  if !valid||cases.is_empty(){continue;}counts.1+=1;
  for(span,input,expected,fixture)in cases{let body=json!({"sourcePath":path,"sourceSha256":super::python_source::raw_digest(source),"testSymbol":f.sig.ident.to_string(),"testByteSpan":[f.span().byte_range().start,f.span().byte_range().end],"assertionByteSpan":[span.start,span.end],"targetSymbol":target,"literalFixtureBindings":fixture,"input":input,"expected":{"kind":"return-literal","operator":"RustExact","value":expected},"originalRepositoryAuthoredEvidence":true,"independentOfCurrentNativeObjectiveGeneration":true,"actualOriginalHostTestExecutedByNativeInference":false,"authorIdentityVerified":false});
   results.push(json!({"id":super::digest("control.source.repository.authored-evidence",&body)?,"evidence":body}));}
 }
 Ok(())
}
pub(super) fn discover(snapshot:&Value,entry:&Value,_binding:&Value,memory:u64,cancel:&AtomicBool)->Result<(Vec<Value>,Value),String>{
 let path=entry["path"].as_str().ok_or("E_SOURCE: Rust original authored source path")?;let target=entry["symbol"].as_str().ok_or("E_SOURCE: Rust original target symbol")?;
 let file=snapshot["files"].as_array().into_iter().flatten().find(|f|f["path"]==path).ok_or("E_SOURCE: exact authored Rust source missing")?;
 let source=file["source"].as_str().ok_or("E_SOURCE: exact authored Rust source bytes")?;
 if (source.len()as u64).saturating_mul(64)>memory{return Err("E_RESOURCE: Rust authored test source admission".into());}
 let parsed=syn::parse_file(source).map_err(|e|format!("E_SOURCE: original Rust assertion syntax: {e}"))?;
 let candidates=parsed.items.iter().filter_map(|i|if let Item::Fn(f)=i{(f.sig.ident==target).then_some(f)}else{None}).collect::<Vec<_>>();
 if candidates.len()!=1{return Ok((vec![],json!({"state":"ambiguous-original-rust-target-declaration"})));}
 let params=candidates[0].sig.inputs.iter().map(|i|if let syn::FnArg::Typed(t)=i{if let Pat::Ident(p)=t.pat.as_ref(){Some(p.ident.to_string())}else{None}}else{None}).collect::<Option<Vec<_>>>().ok_or("E_SOURCE: unsupported original Rust parameter binding")?;
 let mut results=vec![];let mut counts=(0,0);
 inspect_functions(&parsed.items,target,false,&params,source,path,&mut results,&mut counts,cancel)?;
 for i in &parsed.items{if let Item::Mod(m)=i{if let Some((_,items))=&m.content{if m.attrs.iter().any(|a|a.path().is_ident("cfg")&&a.parse_args::<syn::Ident>().is_ok_and(|n|n=="test")){inspect_functions(items,target,true,&params,source,path,&mut results,&mut counts,cancel)?;}}}}
 let count=results.len();Ok((results,json!({"state":"original-rust-static-authored-evidence-extracted","originalTestFunctionsSeen":counts.0,"qualifiedTestFunctions":counts.1,"unqualifiedTestFunctions":counts.0-counts.1,"qualifiedAssertionCases":count,"sameOriginalFileAndExactTargetDeclaration":true,"actualOriginalHostTestExecuted":false})))
}
