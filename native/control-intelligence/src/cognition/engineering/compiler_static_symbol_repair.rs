//! Candidate repair of exact source-bound compiler diagnostics without
//! requiring the native interpreter. Local lexical bindings and original
//! module declarations supply the candidate names and source preimages,
//! not a global spelling table or synthetic compiler/runtime evidence.
use super::*;
use syn::{spanned::Spanned,visit::{self,Visit}};
fn extent(s:proc_macro2::Span)->(usize,usize){let r=s.byte_range();(r.start,r.end)}
fn contains(s:proc_macro2::Span,a:usize,z:usize)->bool{let(s,e)=extent(s);s<=a&&e>=z}
fn near(a:&str,z:&str)->bool{
 if a==z{return false;}if a.eq_ignore_ascii_case(z){return true;}let a=a.chars().collect::<Vec<_>>();let z=z.chars().collect::<Vec<_>>();
 if a.len().min(z.len())<3||a.len().abs_diff(z.len())>1{return false;}
 if a.len()==z.len(){let mismatches=a.iter().zip(&z).enumerate().filter(|(_, (x,y))|x!=y).map(|(i,_)|i).collect::<Vec<_>>();return mismatches.len()==1||mismatches.len()==2&&mismatches[1]==mismatches[0]+1&&a[mismatches[0]]==z[mismatches[1]]&&a[mismatches[1]]==z[mismatches[0]];}
 let(s,l)=if a.len()<z.len(){(&a,&z)}else{(&z,&a)};let i=s.iter().zip(l).position(|(a,z)|a!=z).unwrap_or(s.len());s[i..]==l[i+1..]
}
#[derive(Clone)]struct Binding{name:String,a:usize,z:usize,depth:usize,callable:bool}
#[derive(Default)]struct Patterns(Vec<(String,usize,usize)>);
impl<'ast> Visit<'ast> for Patterns{fn visit_pat_ident(&mut self,p:&'ast syn::PatIdent){if p.subpat.is_none(){let(a,z)=extent(p.ident.span());self.0.push((p.ident.to_string(),a,z));}visit::visit_pat_ident(self,p);}}
struct Local<'a>{a:usize,z:usize,source:&'a str,depth:usize,target:bool,called:bool,bindings:Vec<Binding>}
impl Local<'_>{fn bind(&mut self,p:&syn::Pat,callable:bool){let mut patterns=Patterns::default();patterns.visit_pat(p);for(name,a,z)in patterns.0{if z<=self.a&&self.source.get(a..z)==Some(name.as_str()){self.bindings.push(Binding{name,a,z,depth:self.depth,callable});}}}
 fn parameters(&mut self,s:&syn::Signature){for a in &s.inputs{if let syn::FnArg::Typed(a)=a{self.bind(&a.pat,matches!(a.ty.as_ref(),syn::Type::BareFn(_)));}}}
}
impl<'ast> Visit<'ast> for Local<'_>{
 fn visit_item_fn(&mut self,f:&'ast syn::ItemFn){if !contains(f.block.span(),self.a,self.z){return;}self.bindings.clear();self.depth+=1;self.parameters(&f.sig);self.visit_block(&f.block);self.depth-=1;}
 fn visit_impl_item_fn(&mut self,f:&'ast syn::ImplItemFn){if !contains(f.block.span(),self.a,self.z){return;}self.bindings.clear();self.depth+=1;self.parameters(&f.sig);self.visit_block(&f.block);self.depth-=1;}
 fn visit_trait_item_fn(&mut self,f:&'ast syn::TraitItemFn){if let Some(block)=&f.default{if contains(block.span(),self.a,self.z){self.bindings.clear();self.depth+=1;self.parameters(&f.sig);self.visit_block(block);self.depth-=1;}}}
 fn visit_expr_closure(&mut self,e:&'ast syn::ExprClosure){if !contains(e.body.span(),self.a,self.z){return;}self.depth+=1;for p in &e.inputs{self.bind(p,false);}self.visit_expr(&e.body);self.depth-=1;}
 fn visit_block(&mut self,b:&'ast syn::Block){if !contains(b.span(),self.a,self.z){return;}self.depth+=1;
  for stmt in &b.stmts{if let syn::Stmt::Local(local)=stmt{let(_,end)=extent(local.span());if end<=self.a&&local.init.is_some(){let callable=local.init.as_ref().is_some_and(|x|matches!(x.expr.as_ref(),syn::Expr::Closure(_)));self.bind(&local.pat,callable);}}if contains(stmt.span(),self.a,self.z){self.visit_stmt(stmt);}}
  self.depth-=1;}
 fn visit_expr_path(&mut self,p:&'ast syn::ExprPath){if p.qself.is_none()&&p.path.leading_colon.is_none()&&p.path.segments.len()==1&&extent(p.path.segments[0].ident.span())==(self.a,self.z){self.target=true;}}
 fn visit_expr_call(&mut self,e:&'ast syn::ExprCall){if extent(e.func.span())==(self.a,self.z){self.called=true;}visit::visit_expr_call(self,e);}
}
fn module_edits(f:&BTreeMap<String,String>,path:&str,source:&str,ast:&syn::File,d:&Value,a:usize,z:usize,name:&str)->Vec<Edit>{
 let code=d["compilerCode"].as_str().or_else(||d["compilerDiagnosticCode"].as_str()).unwrap_or("");let message=d["compilerMessage"].as_str().unwrap_or("");if code!="E0583"&&!message.contains("file not found for module"){return vec![];}
 let modules=ast.items.iter().filter_map(|i|if let syn::Item::Mod(m)=i{if m.content.is_none()&&m.attrs.is_empty()&&m.ident==name&&contains(m.span(),a,z){Some(m)}else{None}}else{None}).collect::<Vec<_>>();
 if modules.len()!=1||!matches!(path.rsplit('/').next(),Some("main.rs"|"lib.rs"|"mod.rs")){return vec![];}let (at,_)=extent(modules[0].span());if !source.is_char_boundary(at){return vec![];}
 let parent=path.rsplit_once('/').map(|r|r.0).unwrap_or("");let conventional=if parent.is_empty(){format!("{name}.rs")}else{format!("{parent}/{name}.rs")};
 let nested=if parent.is_empty(){format!("{name}/mod.rs")}else{format!("{parent}/{name}/mod.rs")};if f.contains_key(&conventional)||f.contains_key(&nested){return vec![];}
 let mut out=vec![];for p in f.keys(){if p==path||!production_source(p){continue;}let named=p.rsplit('/').next()==Some(format!("{name}.rs").as_str())||p.ends_with(&format!("/{name}/mod.rs"));if !named{continue;}let Some(original)=f.get(p)else{continue;};if syn::parse_file(original).is_err(){continue;}let relative=relative(path,p);let replacement=format!("#[path = {relative:?}]\n");out.push(Edit{path:path.into(),start:at,end:at,before:String::new(),after:replacement,basis:format!("compiler-observed-original-module-path-alternative:{p}")});}out
}
pub(super) fn candidates(f:&BTreeMap<String,String>,d:&Value,c:&AtomicBool)->Result<Vec<Edit>,String>{
 let path=nonempty(d,"path")?;let source=f.get(&path).ok_or("E_INTEGRITY: original compiler diagnostic source missing")?;let(Some(a),Some(z),Some(name))=(d["startByte"].as_u64(),d["endByte"].as_u64(),d["exactToken"].as_str())else{return Ok(vec![]);};let(a,z)=(a as usize,z as usize);
 if d["sourceSha256"]!=adapter::sha(source)||source.get(a..z)!=Some(name){return Err("E_INTEGRITY: original compiler diagnostic source token changed".into());}
 if !path.ends_with(".rs")||!ident(name)||!production_source(&path){return Ok(vec![]);}if c.load(Ordering::Acquire){return Err("E_CANCELLED: original compiler lexical repair candidates".into());}
 let Ok(ast)=syn::parse_file(source)else{return Ok(vec![]);};let mut edits=module_edits(f,&path,source,&ast,d,a,z,name);
 if d["kind"]!="unresolved-symbol"{return Ok(edits);}let mut local=Local{a,z,source,depth:0,target:false,called:false,bindings:vec![]};local.visit_file(&ast);
 if !local.target{return Ok(edits);}let mut active=BTreeMap::<String,Binding>::new();
 for binding in local.bindings{if active.get(&binding.name).is_none_or(|old|(old.depth,old.a)<(binding.depth,binding.a)){active.insert(binding.name.clone(),binding);}}
 if active.contains_key(name){return Ok(edits);}
 for binding in active.values(){if near(name,&binding.name)&&(!local.called||binding.callable){edits.push(Edit{path:path.clone(),start:a,end:z,before:name.into(),after:binding.name.clone(),basis:format!("exact-original-in-scope-source-binding-alternative:{}..{}",binding.a,binding.z)});}}
 Ok(edits)
}
