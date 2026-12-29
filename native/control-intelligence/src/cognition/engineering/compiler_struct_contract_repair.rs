//! Reconstruct an unfamiliar Rust aggregate constructor from its actual
//! module/declaration and in-scope typed dependencies after a reviewed
//! compiler missing-field diagnostic. Preserve all original field
//! expressions and ownership: only exact same-name Copy/shared reference
//! bindings are proposed. No invented defaults, test edits or runtime claim.
use super::*;
use quote::ToTokens;
use syn::{spanned::Spanned,visit::{self,Visit}};

fn span(s:proc_macro2::Span)->(usize,usize){let r=s.byte_range();(r.start,r.end)}
fn encloses(s:proc_macro2::Span,a:usize,z:usize)->bool{let(x,y)=span(s);x<=a&&y>=z}
fn copy_type(t:&syn::Type)->bool{match t{syn::Type::Path(p)if p.qself.is_none()&&p.path.leading_colon.is_none()&&p.path.segments.len()==1=>matches!(p.path.segments[0].ident.to_string().as_str(),"bool"|"char"|"i8"|"i16"|"i32"|"i64"|"i128"|"isize"|"u8"|"u16"|"u32"|"u64"|"u128"|"usize"|"f32"|"f64"),syn::Type::Reference(r)=>r.mutability.is_none(),_=>false}}
fn simple_path(path:&syn::Path)->Option<Vec<String>>{if path.leading_colon.is_some()||path.segments.iter().any(|s|!matches!(s.arguments,syn::PathArguments::None)){return None;}Some(path.segments.iter().map(|s|s.ident.to_string()).collect())}
fn qualify(owner:&str,mut names:Vec<String>)->Option<String>{
 let mut base=owner.split("::").map(str::to_owned).collect::<Vec<_>>();
 match names.first().map(String::as_str){Some("crate")=>{base=vec!["crate".into()];names.remove(0);},Some("self")=>{names.remove(0);},Some("super")=>while names.first().is_some_and(|x|x=="super"){if base.len()<=1{return None;}base.pop();names.remove(0);},_=>{}}
 if names.is_empty(){return None;}base.extend(names);Some(base.join("::"))
}
fn flatten(tree:&syn::UseTree,prefix:Vec<String>,out:&mut Vec<(String,Vec<String>)>){
 match tree{
  syn::UseTree::Path(p)=>{let mut next=prefix;next.push(p.ident.to_string());flatten(&p.tree,next,out);}
  syn::UseTree::Name(n)=>{let name=n.ident.to_string();if name=="self"{if let Some(key)=prefix.last().cloned(){out.push((key,prefix));}}else{let mut p=prefix;p.push(name.clone());out.push((name,p));}}
  syn::UseTree::Rename(r)=>{let mut p=prefix;if r.ident!="self"{p.push(r.ident.to_string());}out.push((r.rename.to_string(),p));}
  syn::UseTree::Group(g)=>for item in &g.items{flatten(item,prefix.clone(),out);},
  syn::UseTree::Glob(_)=>{}
 }
}
fn has_glob(tree:&syn::UseTree)->bool{match tree{syn::UseTree::Glob(_)=>true,syn::UseTree::Path(p)=>has_glob(&p.tree),syn::UseTree::Group(g)=>g.items.iter().any(has_glob),_=>false}}
pub(super) fn resolved_path(owner:&str,ast:&syn::File,path:&syn::Path)->Option<String>{
 let names=simple_path(path)?;let first=names.first()?.to_owned();
 if matches!(first.as_str(),"crate"|"self"|"super"){return qualify(owner,names);}
 let mut imports=vec![];for item in &ast.items{if let syn::Item::Use(u)=item{if has_glob(&u.tree){return None;}if u.leading_colon.is_none()&&u.attrs.is_empty(){flatten(&u.tree,vec![],&mut imports);}}}
 let applicable=imports.into_iter().filter(|(alias,_)|alias==&first).collect::<Vec<_>>();
 if applicable.len()>1{return None;}
 if let Some((_,mut source))=applicable.into_iter().next(){if !source.first().is_some_and(|s|matches!(s.as_str(),"crate"|"self"|"super")){return None;}source.extend(names.into_iter().skip(1));return qualify(owner,source);}
 qualify(owner,names)
}
#[derive(Clone)]struct Constructor{expr:syn::ExprStruct,formals:Vec<syn::FnArg>,ordinary_locals:Vec<syn::Local>,shadows:BTreeMap<String,usize>}
#[derive(Default)]struct ScopeCounts{bindings:BTreeMap<String,usize>,uncertain:bool}
impl<'a> Visit<'a> for ScopeCounts{fn visit_pat_ident(&mut self,p:&'a syn::PatIdent){*self.bindings.entry(p.ident.to_string()).or_default()+=1;visit::visit_pat_ident(self,p);}fn visit_macro(&mut self,_:&'a syn::Macro){self.uncertain=true;}fn visit_item(&mut self,_:&'a syn::Item){self.uncertain=true;}}
struct Target{a:usize,z:usize,found:Vec<Constructor>}
struct Within<'a>{a:usize,z:usize,formals:Vec<syn::FnArg>,locals:Vec<syn::Local>,shadows:&'a BTreeMap<String,usize>,out:&'a mut Vec<Constructor>}
impl<'ast> Visit<'ast> for Within<'_>{
 fn visit_expr_struct(&mut self,e:&'ast syn::ExprStruct){if encloses(e.span(),self.a,self.z){self.out.push(Constructor{expr:e.clone(),formals:self.formals.clone(),ordinary_locals:self.locals.clone(),shadows:self.shadows.clone()});}visit::visit_expr_struct(self,e);}
 fn visit_expr_closure(&mut self,_:&'ast syn::ExprClosure){}fn visit_expr_async(&mut self,_:&'ast syn::ExprAsync){}fn visit_item(&mut self,_:&'ast syn::Item){}
}
impl Target{
 fn function(&mut self,s:&syn::Signature,body:&syn::Block){
  if !encloses(body.span(),self.a,self.z){return;}let mut counts=ScopeCounts::default();counts.visit_block(body);if counts.uncertain{return;}
  let locals=body.stmts.iter().filter_map(|st|if let syn::Stmt::Local(local)=st{if span(local.span()).1<=self.a&&local.init.is_some(){Some(local.clone())}else{None}}else{None}).collect();
  Within{a:self.a,z:self.z,formals:s.inputs.iter().cloned().collect(),locals,shadows:&counts.bindings,out:&mut self.found}.visit_block(body);
 }
}
impl<'ast> Visit<'ast> for Target{fn visit_item_fn(&mut self,f:&'ast syn::ItemFn){self.function(&f.sig,&f.block);}fn visit_impl_item_fn(&mut self,f:&'ast syn::ImplItemFn){self.function(&f.sig,&f.block);}fn visit_item_mod(&mut self,_:&'ast syn::ItemMod){}}
fn bindings(c:&Constructor)->BTreeMap<String,String>{
 let mut out=BTreeMap::new();for arg in &c.formals{let syn::FnArg::Typed(a)=arg else{continue;};let syn::Pat::Ident(p)=a.pat.as_ref()else{continue;};let name=p.ident.to_string();if p.by_ref.is_none()&&p.subpat.is_none()&&copy_type(&a.ty)&&!c.shadows.contains_key(&name){out.insert(name,a.ty.to_token_stream().to_string());}}
 for local in &c.ordinary_locals{let syn::Pat::Type(t)=&local.pat else{continue;};let syn::Pat::Ident(p)=t.pat.as_ref()else{continue;};let name=p.ident.to_string();if p.by_ref.is_none()&&p.subpat.is_none()&&copy_type(&t.ty)&&c.shadows.get(&name)==Some(&1){out.insert(name,t.ty.to_token_stream().to_string());}}
 out
}
pub(super) fn candidates(f:&BTreeMap<String,String>,d:&Value,c:&AtomicBool)->Result<Vec<Edit>,String>{
 if d["compilerCode"]!="E0063"||d["extentVerifiedFromExactSource"]!=true{return Ok(vec![]);}
 let path=nonempty(d,"path")?;let source=f.get(&path).ok_or("E_INTEGRITY: original aggregate diagnostic source unavailable")?;
 if !path.ends_with(".rs")||!production_source(&path){return Ok(vec![]);}
 let (Some(a),Some(z),Some(token))=(d["startByte"].as_u64(),d["endByte"].as_u64(),d["exactToken"].as_str())else{return Ok(vec![]);};let(a,z)=(a as usize,z as usize);
 if d["sourceSha256"]!=adapter::sha(source)||source.get(a..z)!=Some(token){return Err("E_INTEGRITY: original aggregate diagnostic byte evidence changed".into());}
 let modules=rust_owned_modules(f,&path,c);if c.load(Ordering::Acquire){return Err("E_CANCELLED: exact original aggregate module ownership".into());}let Some(owner)=modules.get(&path)else{return Ok(vec![]);};let Ok(ast)=syn::parse_file(source)else{return Ok(vec![]);};
 let mut target=Target{a,z,found:vec![]};target.visit_file(&ast);
 // The narrowest constructor owns the exact primary source extent.
 target.found.sort_by_key(|row|{let(a,z)=span(row.expr.span());z-a});let Some(row)=target.found.first()else{return Ok(vec![]);};if row.expr.rest.is_some()||!row.expr.attrs.is_empty(){return Ok(vec![]);}
 let Some(qualified)=resolved_path(owner,&ast,&row.expr.path)else{return Ok(vec![]);};let Some((module,name))=qualified.rsplit_once("::")else{return Ok(vec![]);};
 let source_files=modules.iter().filter(|(p,m)|m.as_str()==module&&production_source(p)).collect::<Vec<_>>();if source_files.len()!=1{return Ok(vec![]);}
 let declaration_path=source_files[0].0;let Ok(declarations)=syn::parse_file(&f[declaration_path])else{return Ok(vec![]);};
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: original aggregate dependency repair".into());}
 let matching=declarations.items.iter().filter_map(|i|if let syn::Item::Struct(s)=i{if s.ident==name&&s.generics.params.is_empty()&&s.attrs.iter().all(|a|!a.path().is_ident("cfg")&&!a.path().is_ident("cfg_attr")){Some(s)}else{None}}else{None}).collect::<Vec<_>>();
 if matching.len()!=1{return Ok(vec![]);}let declaration=matching[0];let syn::Fields::Named(fields)=&declaration.fields else{return Ok(vec![]);};
 let present=row.expr.fields.iter().filter_map(|field|if let syn::Member::Named(n)=&field.member{Some(n.to_string())}else{None}).collect::<BTreeSet<_>>();
 if present.len()!=row.expr.fields.len()||present.iter().any(|name|!fields.named.iter().any(|field|field.ident.as_ref().is_some_and(|n|n==name.as_str()))){return Ok(vec![]);}
 let local=bindings(row);let mut added=vec![];
 for field in &fields.named{let Some(name)=field.ident.as_ref().map(ToString::to_string)else{return Ok(vec![]);};if present.contains(&name){continue;}
  if !field.attrs.is_empty()||!copy_type(&field.ty)||local.get(&name)!=Some(&field.ty.to_token_stream().to_string())||module!=owner&&!matches!(field.vis,syn::Visibility::Public(_)){return Ok(vec![]);}added.push(name);
 }
 if added.is_empty(){return Ok(vec![]);}
 let (start,end)=span(row.expr.span());let Some(before)=source.get(start..end)else{return Err("E_INTEGRITY: exact original aggregate constructor extent".into());};let Some(interior)=before.strip_suffix('}')else{return Ok(vec![]);};
 let comma=if row.expr.fields.is_empty()||row.expr.fields.trailing_punct(){""}else{","};
 // Insert the separator before any possible trailing line comment; if a
 // comment lies after the final expression, retain it verbatim after comma.
 let mut replacement=interior.to_owned();if !comma.is_empty(){let Some(last)=row.expr.fields.last()else{return Ok(vec![]);};let at=span(last.span()).1.checked_sub(start).ok_or("E_INTEGRITY: aggregate field extent")?;if at>replacement.len()||!replacement.is_char_boundary(at){return Ok(vec![]);}replacement.insert_str(at,comma);}
 replacement.push_str("\n    ");replacement.push_str(&added.join(",\n    "));replacement.push_str(",\n}");
 let decl_span=span(declaration.span());let basis=json!({"kind":"original-aggregate-typed-dependency-from-real-compiler","actualCompilerCode":"E0063","actualResolvedModule":module,"actualOriginalStruct":name,"actualOriginalDeclarationPath":declaration_path,"actualOriginalDeclarationSpan":decl_span,"actualOriginalAddedSameNameCopyBindings":added,"actualOriginalExistingFieldExpressionsUnchanged":true,"actualOriginalNoDefaultOrValueInvented":true});
 Ok(vec![Edit{path,start,end,before:before.into(),after:replacement,basis:basis.to_string()}])
}
