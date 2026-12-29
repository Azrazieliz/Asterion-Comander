//! Link admitted pure Rust call closures across exact source module units.
//! Module declarations and explicit import paths are resolved, never guessed
//! from a matching filename alone. Unexpanded macros and compiler-dependent
//! dispatch stay outside this source-only semantic profile.
use super::{python_source::raw_digest,repository,rust_source,required};
use serde_json::{json,Value};
use quote::ToTokens;
use std::{cell::{Cell,OnceCell,RefCell},collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
use syn::{spanned::Spanned,visit::{self,Visit},visit_mut::{self,VisitMut},Item,ItemFn,Expr};

#[derive(Default)]
struct Metadata{
    imports:BTreeMap<String,BTreeSet<String>>,functions:BTreeMap<String,usize>,ambiguous:BTreeSet<String>,external_modules:BTreeSet<String>,explicit_module_paths:BTreeMap<String,String>,
    shadow_json:bool,shadow_format:bool,glob_imported:bool,shadow_value:bool,variant_shadows:BTreeSet<String>,try_from_local_shadowed:bool,
}
// A source-only module linker cannot infer an active Cargo configuration.
// Admit only explicit feature names declared by a hashed original Cargo.toml,
// in a standard src-root crate, and only the simple cfg(feature="...") form.
// A subsequent actual compiler still establishes the complete build context.
fn build_features(snapshot:&Value,root:&str)->Result<(BTreeSet<String>,Value),String>{
 let Some(context)=snapshot.get("rustBuildContext")else{return Ok((BTreeSet::new(),Value::Null));};let directory=root.rsplit_once('/').ok_or("E_SCOPE: original Rust crate root path")?.0;let prefix=if directory=="src"{""}else{directory.strip_suffix("/src").ok_or("E_UNSUPPORTED: explicit Cargo feature proof requires a standard source-root layout")?};let expected=if prefix.is_empty(){"Cargo.toml".to_owned()}else{format!("{prefix}/Cargo.toml")};if context["manifestPath"]!=expected||context["edition"]!="2021"{return Err("E_EVIDENCE: exact original Cargo feature manifest and admitted edition context required".into());}
 let mut matches=snapshot["files"].as_array().into_iter().flatten().filter(|r|r["path"]==expected);let row=matches.next().ok_or("E_SCOPE: original Cargo feature manifest bytes absent")?;let source=row["source"].as_str().ok_or("E_SCOPE: exact Cargo feature manifest text")?;let sha=raw_digest(source);if matches.next().is_some()||context["manifestSha256"]!=sha||row.get("sha256").is_some()&&row["sha256"]!=sha{return Err("E_INTEGRITY: original Cargo feature manifest identity changed".into());}
 if source.contains("\"\"\"")||source.contains("'''"){return Err("E_UNSUPPORTED: explicit Cargo feature proof does not admit multiline manifest strings".into());}
 let mut declared=BTreeSet::new();let mut edition=false;let mut feature_section=false;let mut section="";for line in source.lines(){let t=line.trim();if t.starts_with('#')||t.is_empty(){continue;}if t.starts_with('[')&&t.ends_with(']'){section=t;if section=="[features]"{if feature_section{return Err("E_SCOPE: duplicate original Cargo feature section".into());}feature_section=true;}continue;}
  let Some((raw_key,value))=t.split_once('=')else{if section=="[features]"{return Err("E_UNSUPPORTED: explicit Cargo feature proof requires inline declared feature arrays".into());}continue;};let key=raw_key.trim();let key=if key.starts_with('"')&&key.ends_with('"')&&key.len()>=2{&key[1..key.len()-1]}else if key.starts_with('\'')&&key.ends_with('\'')&&key.len()>=2{&key[1..key.len()-1]}else{key};let value=value.trim().split('#').next().unwrap_or("").trim();
  if section=="[package]"&&key=="edition"{if edition||!matches!(value,"\"2021\""|"'2021'"){return Err("E_SCOPE: unsupported or duplicate original Cargo source edition declaration".into());}edition=true;}
  if section=="[features]"{if key.is_empty()||!key.bytes().all(|c|c.is_ascii_alphanumeric()||matches!(c,b'-'|b'_'|b'.'))||!value.starts_with('[')||!value.ends_with(']'){return Err("E_UNSUPPORTED: exact inline Cargo feature declaration syntax".into());}let inner=&value[1..value.len()-1];for item in inner.split(','){let item=item.trim();if item.is_empty(){continue;}if item.len()<2||!((item.starts_with('"')&&item.ends_with('"'))||(item.starts_with('\'')&&item.ends_with('\'')))||!item[1..item.len()-1].bytes().all(|c|c.is_ascii_alphanumeric()||matches!(c,b'-'|b'_'|b'.'|b':'|b'/'|b'?'|b'+')){return Err("E_UNSUPPORTED: original Cargo feature array string syntax".into());}}
   if !declared.insert(key.to_owned()){return Err("E_SCOPE: duplicate declared original Cargo feature name".into());}
  }
 }
 let active=context["activeFeatures"].as_array().filter(|v|v.len()<=64).ok_or("E_SCOPE: explicit original Cargo active feature set")?;let mut names=BTreeSet::new();for name in active{let name=name.as_str().ok_or("E_SCOPE: original Cargo active feature name")?;if !declared.contains(name)||!names.insert(name.to_owned()){return Err("E_EVIDENCE: selected Rust feature is not uniquely declared in exact original manifest".into());}}if !edition{return Err("E_EVIDENCE: exact original Cargo edition declaration does not establish selected source build context".into());}Ok((names,json!({"manifestPath":expected,"manifestSha256":sha,"edition":"2021","activeFeatures":active,"explicitFeatureSelection":true,"actualCompilerConfigurationNotEstablishedBySourceLinker":true})))
}
fn cfg_admitted(a:&syn::Attribute,include_tests:bool,features:&BTreeSet<String>)->bool{if !a.path().is_ident("cfg"){return false;}if include_tests&&a.parse_args::<syn::Ident>().is_ok_and(|id|id=="test"){return true;}let Ok(syn::Meta::NameValue(m))=a.parse_args::<syn::Meta>()else{return false;};if !m.path.is_ident("feature"){return false;}let syn::Expr::Lit(l)=m.value else{return false;};let syn::Lit::Str(name)=l.lit else{return false;};features.contains(&name.value())}
/// Rust's explicit external module source path is resolved from the actual
/// declaring file, within the already reviewed original repository extent.
/// No ambient filesystem lookup or guessed module identity is admitted.
pub(super) fn explicit_module_path(owner:&str,attrs:&[syn::Attribute])->Result<Option<String>,String>{
 let mut values=attrs.iter().filter(|a|a.path().is_ident("path"));let Some(a)=values.next()else{return Ok(None);};if values.next().is_some(){return Err("E_SCOPE: multiple explicit Rust module path attributes".into());}
 let syn::Meta::NameValue(m)=&a.meta else{return Err("E_SCOPE: Rust path attribute is not a literal value".into());};let syn::Expr::Lit(l)=&m.value else{return Err("E_SCOPE: Rust path attribute is not a literal value".into());};let syn::Lit::Str(value)=&l.lit else{return Err("E_SCOPE: original Rust module path is not a string".into());};let value=value.value();if value.is_empty()||value.starts_with('/')||value.contains('\\')||value.chars().any(char::is_control){return Err("E_SCOPE: external Rust module source path must be canonical within reviewed original files".into());}
 let mut components=owner.rsplit_once('/').map(|(dir,_)|dir.split('/').map(str::to_owned).collect::<Vec<_>>()).unwrap_or_default();for part in value.split('/'){match part{""|"."=>{},".."=>{if components.pop().is_none(){return Err("E_SCOPE: Rust explicit source module escapes reviewed repository".into());}},p=>components.push(p.to_owned())}}
 let path=components.join("/");if !repository::path_ok(&path)||!path.ends_with(".rs"){return Err("E_SCOPE: exact Rust explicit module original source path".into());}Ok(Some(path))
}
fn module_directory(path:&str,explicit:bool,root:bool)->String{let dir=path.rsplit_once('/').map(|(dir,_)|dir).unwrap_or("");if explicit||root||path.ends_with("/mod.rs")||path=="mod.rs"{dir.into()}else{path.strip_suffix(".rs").unwrap_or(path).into()}}
fn module_paths(directory:&str,child:&str)->(String,String){let base=if directory.is_empty(){child.to_owned()}else{format!("{directory}/{child}")};(format!("{base}.rs"),format!("{base}/mod.rs"))}
fn contains_explicit_path(source:&str)->bool{source.match_indices("#[").any(|(i,_)|source[i+2..].trim_start().starts_with("path"))}
struct Unit<'a>{path:String,directory:String,source_declared_layout:bool,source:&'a str,file:OnceCell<Result<syn::File,String>>,meta:OnceCell<Result<Metadata,String>>}
impl<'a> Unit<'a>{
    fn file(&self,memory:&Cell<u64>,cancel:&AtomicBool)->Result<&syn::File,String>{
        self.file.get_or_init(||{
            let charge=crate::reasoning::source::admit_rust_source(self.source,memory.get(),cancel)?;
            memory.set(memory.get().saturating_sub(charge));syn::parse_file(self.source).map_err(|e|format!("E_SOURCE: Rust module {} syntax: {e}",self.path))
        }).as_ref().map_err(Clone::clone)
    }
    fn meta(&self,memory:&Cell<u64>,cancel:&AtomicBool,include_tests:bool,features:&BTreeSet<String>,explicit_features:bool)->Result<&Metadata,String>{
        self.meta.get_or_init(||{let file=self.file(memory,cancel)?;let mut result=Metadata::default();
            result.try_from_local_shadowed=super::rust_primitive_conversion::locally_shadowed(file);let mut module_declarations=BTreeMap::<String,usize>::new();
            for item in &file.items{if let Item::Mod(m)=item{*module_declarations.entry(m.ident.to_string()).or_default()+=1;}}
            for (index,item) in file.items.iter().enumerate(){
                let id=match item{Item::Type(x)=>Some(&x.ident),Item::Struct(x)=>Some(&x.ident),Item::Enum(x)=>Some(&x.ident),Item::Const(x)=>Some(&x.ident),Item::Static(x)=>Some(&x.ident),Item::Mod(x)=>Some(&x.ident),Item::Fn(x)=>Some(&x.sig.ident),_=>None};
                if let Some(id)=id{if ["Ok","Err","Some","None","Result","Option","String","BTreeMap","BTreeSet","std","core","i64","u64","i32","u32","usize","TryFrom"].contains(&id.to_string().as_str()){result.variant_shadows.insert(id.to_string());}}
                match item{
                Item::Use(u)=>{result.glob_imported|=rust_source::use_has_glob(&u.tree);rust_source::uses(&u.tree,"",&mut result.imports);},
                Item::Fn(f)if !explicit_features||f.attrs.iter().filter(|a|a.path().is_ident("cfg")).all(|a|cfg_admitted(a,include_tests,features))=>{let name=f.sig.ident.to_string();if result.functions.insert(name.clone(),index).is_some(){result.ambiguous.insert(name);}},
                Item::Mod(m) if m.ident=="serde_json"=>return Err("E_SCOPE: local module shadows Rust JSON ownership".into()),
                Item::Mod(m) if m.content.is_none()&&module_declarations.get(&m.ident.to_string())==Some(&1)&&m.attrs.iter().all(|a|
                    ["doc","allow","warn","deny","forbid","path"].contains(&rust_source::path(a.path()).as_str())||
                    cfg_admitted(a,include_tests,features))=>{let name=m.ident.to_string();if let Some(path)=explicit_module_path(&self.path,&m.attrs)?{result.explicit_module_paths.insert(name.clone(),path);}result.external_modules.insert(name);},
                Item::Macro(m) if m.ident.as_ref().is_some_and(|id|id=="json")=>result.shadow_json=true,
                Item::Macro(m) if m.ident.as_ref().is_some_and(|id|id=="format")=>result.shadow_format=true,
                Item::Type(t) if t.ident=="Value"=>result.shadow_value=true,Item::Struct(t) if t.ident=="Value"=>result.shadow_value=true,Item::Enum(t) if t.ident=="Value"=>result.shadow_value=true,
                _=>{}
            }}
            if result.imports.contains_key("serde_json")&&!rust_source::exact_import(&result.imports,"serde_json","serde_json"){return Err("E_SCOPE: Rust JSON module alias unresolved".into());}
            Ok(result)
        }).as_ref().map_err(Clone::clone)
    }
}
struct Link<'a>{units:BTreeMap<String,Unit<'a>>,memory:Cell<u64>,cancel:&'a AtomicBool,verified:RefCell<BTreeSet<String>>,
    pending:BTreeSet<(String,String)>,routes:Vec<Value>,include_tests:bool,active_features:BTreeSet<String>,feature_context:Value}
fn qualified(module:&str,symbol:&str)->String{format!("_asterion_rust_{}_{}",&raw_digest(module)[..20],symbol.strip_prefix("r#").unwrap_or(symbol))}
impl<'a> Link<'a>{
    fn unit(&self,module:&str)->Result<&Unit<'a>,String>{
        if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native Rust module linkage".into());}
        let unit=self.units.get(module).ok_or_else(||format!("E_DEPENDENCY: exact Rust source module {module} is unavailable"))?;
        if !self.verified.borrow().contains(module){
            if module!="crate"{
                let (parent,child)=module.rsplit_once("::").ok_or("E_SCOPE: Rust module ancestry")?;
                let owner=self.unit(parent)?;let meta=owner.meta(&self.memory,self.cancel,self.include_tests,&self.active_features,self.feature_context.is_object())?;if !meta.external_modules.contains(child){return Err(format!("E_DEPENDENCY: Rust module {module} lacks a source-proven unambiguous external mod declaration"));}if let Some(expected)=meta.explicit_module_paths.get(child){if expected!=&unit.path{return Err("E_DEPENDENCY: Rust explicit external module source ownership changed".into());}}else{let (a,b)=module_paths(&owner.directory,child);if unit.path!=a&&unit.path!=b{return Err("E_DEPENDENCY: Rust ordinary module directory ownership changed".into());}}
            }
            self.verified.borrow_mut().insert(module.into());
        }Ok(unit)
    }
    fn metadata(&self,module:&str)->Result<&Metadata,String>{self.unit(module)?.meta(&self.memory,self.cancel,self.include_tests,&self.active_features,self.feature_context.is_object())}
    fn function(&self,module:&str,symbol:&str)->Result<&ItemFn,String>{
        let unit=self.unit(module)?;let meta=unit.meta(&self.memory,self.cancel,self.include_tests,&self.active_features,self.feature_context.is_object())?;
        if meta.ambiguous.contains(symbol){return Err("E_SCOPE: Rust conditional or duplicate function definition".into());}
        let index=*meta.functions.get(symbol).ok_or("E_DEPENDENCY: Rust owned function not declared")?;
        match &unit.file(&self.memory,self.cancel)?.items[index]{Item::Fn(f)=>Ok(f),_=>Err("E_INVARIANT: Rust declaration identity".into())}
    }
    fn resolve(&self,module:&str,segments:Vec<String>,seen:&mut BTreeSet<(String,String)>)->Result<(String,String),String>{
        if segments.is_empty(){return Err("E_SCOPE: empty Rust callable path".into());}
        let key=(module.to_owned(),segments.join("::"));if !seen.insert(key){return Err("E_DEPENDENCY: cyclic static Rust import alias".into());}
        let first=&segments[0];let meta=self.metadata(module)?;
        if segments.len()==1&&meta.functions.contains_key(first){self.function(module,first)?;return Ok((module.into(),first.clone()));}
        if let Some(paths)=meta.imports.get(first){
            if paths.len()!=1{return Err("E_DEPENDENCY: conflicting explicit Rust import aliases".into());}
            let mut path=paths.iter().next().unwrap().split("::").map(str::to_owned).collect::<Vec<_>>();path.extend(segments.into_iter().skip(1));return self.resolve(module,path,seen);
        }
        let mut base=module.to_owned();let mut offset=0;
        if first=="crate"{base="crate".into();offset=1;}else if first=="self"{offset=1;}else{
            while segments.get(offset).is_some_and(|x|x=="super"){
                base=base.rsplit_once("::").ok_or("E_SCOPE: Rust super escapes owned crate")?.0.to_owned();offset+=1;
            }
        }
        let rest=&segments[offset..];if rest.is_empty(){return Err("E_SCOPE: Rust callable symbol missing".into());}
        if rest.len()==1{return if base==module&&offset==0{Err(format!("E_DEPENDENCY: unresolved static Rust callable {}",rest[0]))}else{self.resolve(&base,rest.to_vec(),seen)};}
        // Module qualifiers are resolved one declaration at a time; the final
        // name may be an explicit re-export alias in that original unit.
        for part in &rest[..rest.len()-1]{base=format!("{base}::{part}");self.unit(&base)?;}
        self.resolve(&base,vec![rest.last().unwrap().clone()],seen)
    }
}
#[derive(Default)]struct Locals{names:BTreeSet<String>}
impl<'ast> Visit<'ast> for Locals{fn visit_pat_ident(&mut self,node:&'ast syn::PatIdent){self.names.insert(node.ident.to_string());visit::visit_pat_ident(self,node);}}
struct Rewrite<'l,'a>{link:&'l mut Link<'a>,module:String,from:String,locals:BTreeSet<String>,error:Option<String>}
impl Rewrite<'_,'_>{
    fn normalize_value(&self,id:&str)->bool{self.link.metadata(&self.module).is_ok_and(|m|!m.shadow_value&&rust_source::exact_import(&m.imports,id,"serde_json::Value"))}
    fn normalize_json(&self,id:&str)->bool{id=="serde_json::json"||self.link.metadata(&self.module).is_ok_and(|m|!m.shadow_json&&rust_source::exact_import(&m.imports,id,"serde_json::json"))}
    fn standard_prelude(&self,first:&str)->bool{self.link.metadata(&self.module).is_ok_and(|m|{
        if m.glob_imported||m.variant_shadows.contains(first){return false;}if !m.imports.contains_key(first){return true;}
        match first{"String"=>rust_source::exact_import(&m.imports,first,"std::string::String"),"Result"=>rust_source::exact_import(&m.imports,first,"std::result::Result")||rust_source::exact_import(&m.imports,first,"core::result::Result"),"Option"=>rust_source::exact_import(&m.imports,first,"std::option::Option")||rust_source::exact_import(&m.imports,first,"core::option::Option"),_=>false}
    })}
    fn normalize_variant(&self,p:&syn::Path)->Option<syn::Path>{
        let kind=rust_source::standard_variant(p)?;let id=rust_source::path(p);if !(p.leading_colon.is_some()&&(id.starts_with("std::")||id.starts_with("core::")))&&!self.standard_prelude(id.split("::").next()?){return None;}
        syn::parse_str(match kind{"Ok"=>"::std::result::Result::Ok","Err"=>"::std::result::Result::Err","Some"=>"::std::option::Option::Some","None"=>"::std::option::Option::None",_=>return None}).ok()
    }
}
impl VisitMut for Rewrite<'_,'_>{
    fn visit_expr_call_mut(&mut self,node:&mut syn::ExprCall){
        if self.error.is_some(){return;}
        let Expr::Path(p)=node.func.as_mut()else{self.error=Some("E_UNSUPPORTED: dynamic Rust invocation in source closure".into());return;};
        if p.qself.is_some()||p.path.segments.iter().any(|s|!s.arguments.is_empty())||(p.path.segments.len()==1&&self.locals.contains(&p.path.segments[0].ident.to_string())){
            self.error=Some("E_SCOPE: Rust call requires lexical/type dispatch beyond static source linkage".into());return;}
        let original=rust_source::path(&p.path);
        if rust_source::standard_variant(&p.path).is_some(){
            if let Some(exact)=self.normalize_variant(&p.path){p.path=exact;visit_mut::visit_expr_call_mut(self,node);return;}
        }
        if let Some(target)=super::rust_primitive_conversion::target(&p.path){
            let exact=self.link.metadata(&self.module).is_ok_and(|m|!m.glob_imported&&!m.try_from_local_shadowed&&!m.variant_shadows.contains(&target)&&!m.variant_shadows.contains("TryFrom")&&!m.imports.contains_key(&target)&&(!m.imports.contains_key("TryFrom")||rust_source::exact_import(&m.imports,"TryFrom","std::convert::TryFrom")||rust_source::exact_import(&m.imports,"TryFrom","core::convert::TryFrom")));
            let mut ancestor=self.module.as_str();let mut original_prelude=true;while let Some((parent,_))=ancestor.rsplit_once("::"){if !self.link.metadata(parent).is_ok_and(|m|!m.try_from_local_shadowed){original_prelude=false;break;}ancestor=parent;}
            if !exact||!original_prelude{self.error=Some("E_SCOPE: original primitive TryFrom source ownership unresolved".into());return;}
            p.path=syn::parse_str(&format!("::core::primitive::{target}::try_from")).unwrap();visit_mut::visit_expr_call_mut(self,node);return;
        }
        for collection in ["BTreeMap","BTreeSet"]{
            let qualified=format!("std::collections::{collection}::new");let bare=format!("{collection}::new");
            if original==qualified||original==bare{
                let exact=if original==qualified{p.path.leading_colon.is_some()||self.standard_prelude("std")}else{self.link.metadata(&self.module).is_ok_and(|m|!m.glob_imported&&!m.variant_shadows.contains(collection)&&rust_source::exact_import(&m.imports,collection,&format!("std::collections::{collection}")))};
                if exact{p.path=syn::parse_str(&format!("::{qualified}")).unwrap();visit_mut::visit_expr_call_mut(self,node);return;}
            }
        }
        let segments=p.path.segments.iter().map(|s|s.ident.to_string()).collect::<Vec<_>>();
        match self.link.resolve(&self.module,segments,&mut BTreeSet::new()){
            Ok((module,symbol))=>{let id=qualified(&module,&symbol);self.link.pending.insert((module.clone(),symbol.clone()));
                self.link.routes.push(json!({"fromModule":self.module,"fromSymbol":self.from,"originalCall":original,"targetModule":module,"targetSymbol":symbol,"qualifiedSymbol":id}));
                p.path=syn::parse_str(&id).expect("derived Rust function identity");},
            Err(error)=>{self.error=Some(error);return;}
        }
        visit_mut::visit_expr_call_mut(self,node);
    }
    fn visit_type_path_mut(&mut self,node:&mut syn::TypePath){
        if node.qself.is_none()&&node.path.segments.len()==1&&self.normalize_value(&rust_source::path(&node.path)){node.path=syn::parse_str("::serde_json::Value").unwrap();}
        if node.qself.is_none()&&node.path.segments.len()==1{let name=rust_source::path(&node.path);if ["Result","Option","String"].contains(&name.as_str()){
            if !self.standard_prelude(&name){self.error=Some(format!("E_SCOPE: original Rust {name} has a shadowed or imported type identity"));return;}
            let arguments=std::mem::replace(&mut node.path.segments.last_mut().unwrap().arguments,syn::PathArguments::None);
            let exact=match name.as_str(){"Result"=>"::std::result::Result","Option"=>"::std::option::Option",_=>"::std::string::String"};
            node.path=syn::parse_str(exact).unwrap();node.path.segments.last_mut().unwrap().arguments=arguments;
        }}
        if node.qself.is_none()&&node.path.segments.len()==1{
            let name=rust_source::path(&node.path);
            if ["BTreeMap","BTreeSet"].contains(&name.as_str()){
                let exact=self.link.metadata(&self.module).is_ok_and(|m|!m.glob_imported&&!m.variant_shadows.contains(&name)&&rust_source::exact_import(&m.imports,&name,&format!("std::collections::{name}")));
                if exact{let args=std::mem::replace(&mut node.path.segments.last_mut().unwrap().arguments,syn::PathArguments::None);node.path=syn::parse_str(&format!("::std::collections::{name}")).unwrap();node.path.segments.last_mut().unwrap().arguments=args;}
            }
        }
        visit_mut::visit_type_path_mut(self,node);
    }
    fn visit_expr_path_mut(&mut self,node:&mut syn::ExprPath){
        let path=rust_source::path(&node.path);
        if rust_source::standard_variant(&node.path)==Some("None")&&!self.locals.contains(&path){
            if let Some(exact)=self.normalize_variant(&node.path){node.path=exact;}else{self.error=Some("E_SCOPE: original Rust None variant identity unavailable".into());return;}
        }
        if let Some(prefix)=path.strip_suffix("::Null"){if self.normalize_value(prefix){node.path=syn::parse_str("::serde_json::Value::Null").unwrap();}}
        visit_mut::visit_expr_path_mut(self,node);
    }
    fn visit_pat_tuple_struct_mut(&mut self,node:&mut syn::PatTupleStruct){
        if rust_source::standard_variant(&node.path).is_some(){if let Some(exact)=self.normalize_variant(&node.path){node.path=exact;}else{self.error=Some("E_SCOPE: original Rust sum pattern has unresolved variant identity".into());return;}}
        visit_mut::visit_pat_tuple_struct_mut(self,node);
    }
    fn visit_pat_ident_mut(&mut self,node:&mut syn::PatIdent){
        // Bare None may be parsed as a lexical pattern rather than a path.
        // Never reinterpret an actually shadowed name as the standard variant.
        if node.ident=="None"&&!self.standard_prelude("None"){self.error=Some("E_SCOPE: original Rust None pattern has unresolved identity".into());return;}
        visit_mut::visit_pat_ident_mut(self,node);
    }
    fn visit_expr_macro_mut(&mut self,node:&mut syn::ExprMacro){
        if self.error.is_some(){return;}
        let macro_name=rust_source::path(&node.mac.path);
        if macro_name=="format"||macro_name=="std::format"{
            let exact=if macro_name=="std::format"{node.mac.path.leading_colon.is_some()||self.standard_prelude("std")}else{self.link.metadata(&self.module).is_ok_and(|m|!m.shadow_format&&!m.glob_imported&&!m.imports.contains_key("format"))};
            if !exact{self.error=Some("E_SCOPE: original Rust format macro has unresolved identity".into());return;}
            node.mac.path=syn::parse_str("::std::format").unwrap();
            // The original literal format references lexical source captures
            // by name. Explicit argument expressions are rewritten using the
            // original owned call resolver, never macro expansion.
            use syn::parse::Parser;
            if let Ok(mut args)=syn::punctuated::Punctuated::<Expr,syn::Token![,]>::parse_terminated.parse2(node.mac.tokens.clone()){
                for expr in &mut args{self.visit_expr_mut(expr);}node.mac.tokens=args.into_token_stream();
            }else{self.error=Some("E_UNSUPPORTED: original Rust format argument syntax".into());}
            return;
        }
        if self.normalize_json(&rust_source::path(&node.mac.path)){
            node.mac.path=syn::parse_str("::serde_json::json").unwrap();
            if let Err(error)=rust_source::rewrite_json_macro(&mut node.mac,self){self.error=Some(error);}
        }
    }
}

/// Only standard external-module paths under an original crate root are
/// admitted. A duplicate lib/main root is not silently selected.
fn layout<'a>(snapshot:&'a Value,path:&str,memory:u64,cancel:&'a AtomicBool,include_tests:bool)->Result<(String,String,Link<'a>),String>{
    let rows=snapshot["files"].as_array().ok_or("E_SOURCE: exact Rust source units")?;
    let mut roots=rows.iter().filter_map(|row|{let root=row["path"].as_str()?;let (directory,name)=root.rsplit_once('/')?;
        if ["lib.rs","main.rs"].contains(&name)&&path.starts_with(&format!("{directory}/")){Some((directory.to_owned(),root.to_owned()))}else{None}}).collect::<Vec<_>>();
    roots.sort_by_key(|(directory,_)|std::cmp::Reverse(directory.len()));
    let (directory,root)=roots.first().ok_or("E_DEPENDENCY: Rust cross-module linkage needs an exact original crate root")?.clone();
    if roots.iter().filter(|(dir,_)|dir==&directory).count()!=1{return Err("E_SCOPE: multiple Rust crate roots require explicit root selection".into());}
    let prefix=format!("{directory}/");let mut units=BTreeMap::new();let mut original=BTreeMap::<String,&str>::new();for row in rows{let Some(p)=row["path"].as_str().filter(|p|p.ends_with(".rs")&&repository::path_ok(p))else{continue;};let Some(t)=row["source"].as_str()else{continue;};if row.get("sha256").is_some()&&row["sha256"]!=raw_digest(t)||original.insert(p.into(),t).is_some(){return Err("E_INTEGRITY: duplicate or changed original Rust module source".into());}}
    for row in rows{
        let Some(unit_path)=row["path"].as_str()else{continue;};let Some(relative)=unit_path.strip_prefix(&prefix)else{continue;};
        if !relative.ends_with(".rs"){continue;}
        let module=if unit_path==root{"crate".into()}else{
            let stem=relative.strip_suffix(".rs").unwrap();let mut parts=stem.split('/').collect::<Vec<_>>();if parts.last()==Some(&"mod"){parts.pop();}
            if parts.is_empty()||parts.iter().any(|p|syn::parse_str::<syn::Ident>(p).is_err()){continue;}
            format!("crate::{}",parts.join("::"))
        };
        let source=required(row,"source")?.as_str().ok_or("E_TYPE: exact Rust source bytes")?;
        if units.insert(module,Unit{path:unit_path.into(),directory:module_directory(unit_path,false,unit_path==root),source_declared_layout:false,source,file:OnceCell::new(),meta:OnceCell::new()}).is_some(){return Err("E_SCOPE: duplicate original Rust module file paths".into());}
    }
    let (active_features,feature_context)=build_features(snapshot,&root)?;let remaining=Cell::new(memory);
    // A standard path alone cannot establish module ownership. Discover
    // exact explicit original source aliases, recursively resolving actual
    // ordinary child declarations of relocated modules. Unrelated ordinary
    // source files are not reparsed merely to create the initial index.
    let mut pending=units.iter().filter(|(_,u)|contains_explicit_path(u.source)).map(|(m,u)|(m.clone(),u.path.clone())).collect::<Vec<_>>();let mut visited=BTreeSet::new();
    while let Some((module,physical))=pending.pop(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original Rust explicit source layout".into());}if !visited.insert((module.clone(),physical.clone())){continue;}
      let Some(unit)=units.get(&module).filter(|u|u.path==physical)else{continue;};let meta=unit.meta(&remaining,cancel,include_tests,&active_features,feature_context.is_object())?;let mut edges=Vec::new();
      for child in &meta.external_modules{let explicit=meta.explicit_module_paths.get(child);if explicit.is_none()&&!unit.source_declared_layout{continue;}let target=if let Some(p)=explicit{if !original.contains_key(p){continue;}p.clone()}else{let (a,b)=module_paths(&unit.directory,child);match(original.contains_key(&a),original.contains_key(&b)){(true,false)=>a,(false,true)=>b,_=>continue}};edges.push((format!("{module}::{child}"),target,explicit.is_some()));}
      for (logical,target,explicit) in edges{if target==physical||units.iter().any(|(ancestor,u)|logical.strip_prefix(ancestor.as_str()).is_some_and(|p|p.starts_with("::"))&&u.path==target){continue;}let Some(&source)=original.get(&target)else{continue;};let dir=module_directory(&target,explicit,false);let unchanged=units.get(&logical).is_some_and(|u|u.path==target&&u.directory==dir&&u.source_declared_layout);if !unchanged{if let Some(current)=units.get_mut(&logical).filter(|u|u.path==target){current.directory=dir;current.source_declared_layout=true;}else{units.insert(logical.clone(),Unit{path:target.clone(),directory:dir,source_declared_layout:true,source,file:OnceCell::new(),meta:OnceCell::new()});}}pending.push((logical,target));}
    }
    let candidates=units.iter().filter(|(_,u)|u.path==path).map(|(module,_)|module.clone()).collect::<Vec<_>>();
    let link=Link{units,memory:remaining,cancel,verified:RefCell::new(BTreeSet::new()),pending:BTreeSet::new(),routes:vec![],include_tests,active_features,feature_context};let mut actual=Vec::new();for module in candidates{match link.unit(&module){Ok(_)=>actual.push(module),Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{}}}let [module]=actual.as_slice()else{return Err("E_SCOPE: selected Rust source requires exactly one original attached module identity".into());};
    Ok((root,module.clone(),link))
}
/// Static original call ownership for test contracts. The explicit test-only
/// external module route is admitted here, never in production call linkage.
pub(super) fn contract_routes(snapshot:&Value,path:&str,target_path:&str,target_symbol:&str,paths:&[Vec<String>],memory:u64,cancel:&AtomicBool)->Result<BTreeSet<String>,String>{
    let(_,module,link)=layout(snapshot,path,memory,cancel,true)?;
    let owner=link.units.iter().find(|(_,unit)|unit.path==target_path).map(|(module,_)|module.clone()).ok_or("E_DEPENDENCY: target is outside original test crate")?;
    link.function(&owner,target_symbol)?;
    let mut accepted=BTreeSet::new();
    for path in paths{
        match link.resolve(&module,path.clone(),&mut BTreeSet::new()){
            Ok((resolved,symbol)) if resolved==owner&&symbol==target_symbol=>{accepted.insert(path.join("::"));},
            Err(error) if error.starts_with("E_RESOURCE")||error.starts_with("E_CANCELLED")=>return Err(error),
            _=>{},
        }
    }
    Ok(accepted)
}
/// Resolve actual production caller paths under the original active source
/// module layout, never admitting test-only external module identities.
pub(super) fn production_contract_routes(snapshot:&Value,path:&str,paths:&[Vec<String>],memory:u64,cancel:&AtomicBool)->Result<BTreeMap<String,(String,String)>,String>{
    let(_,module,link)=layout(snapshot,path,memory,cancel,false)?;let mut accepted=BTreeMap::new();
    for path in paths{match link.resolve(&module,path.clone(),&mut BTreeSet::new()){
        Ok((owner,symbol))=>{match link.function(&owner,&symbol){Ok(_)=>{let unit=link.unit(&owner)?;accepted.insert(path.join("::"),(unit.path.clone(),symbol));},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{}}},
        Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{},
    }}Ok(accepted)
}
/// Reify a new original source-owned Rust call spelling only through the
/// actual attached crate module layout and original declaration visibility.
pub(super) fn production_callable_spelling(snapshot:&Value,caller_path:&str,target_path:&str,target_symbol:&str,memory:u64,cancel:&AtomicBool)->Result<Option<String>,String>{
    let(_,caller,link)=layout(snapshot,caller_path,memory,cancel,false)?;let owners=link.units.iter().filter(|(_,u)|u.path==target_path).map(|(m,_)|m.clone()).collect::<Vec<_>>();let [owner]=owners.as_slice()else{return Ok(None);};let f=link.function(owner,target_symbol)?;
    if owner!=&caller&&!matches!(&f.vis,syn::Visibility::Public(_))&&!matches!(&f.vis,syn::Visibility::Restricted(v)if v.path.is_ident("crate")){return Ok(None);}
    let mut parts=owner.split("::").map(str::to_owned).collect::<Vec<_>>();parts.push(target_symbol.into());match link.resolve(&caller,parts.clone(),&mut BTreeSet::new())?{(resolved,symbol)if &resolved==owner&&symbol==target_symbol=>Ok(Some(parts.join("::"))),_=>Ok(None)}
}
pub(super) fn import(snapshot:&Value,path:&str,symbol:&str,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
    let(root,module,mut link)=layout(snapshot,path,memory,cancel,false)?;
    link.pending.insert((module.clone(),symbol.into()));
    let mut reached=BTreeSet::new();let mut symbols=Vec::new();let mut joined=String::new();let mut original_binding=Value::Null;
    while let Some((owner,name))=link.pending.pop_first(){
        if !reached.insert((owner.clone(),name.clone())){continue;}
        let function=link.function(&owner,&name)?;let unit=link.unit(&owner)?;
        let span=function.span().byte_range();let body=function.block.span().byte_range();
        let original=unit.source.get(span.clone()).ok_or("E_SOURCE: original Rust function span")?;
        if owner==module&&name==symbol{original_binding=json!({"sourcePath":unit.path,"sourceSha256":raw_digest(unit.source),"entry":symbol,"module":owner,
            "bodyStartByte":body.start,"bodyEndByte":body.end,"originalBody":unit.source.get(body).ok_or("E_SOURCE: exact original Rust body")?});}
        let id=qualified(&owner,&name);symbols.push(json!({"module":owner,"symbol":name,"qualifiedSymbol":id,"path":unit.path,"sourceSha256":raw_digest(unit.source)}));
        let mut copied=syn::parse_str::<ItemFn>(original).map_err(|e|format!("E_SOURCE: exact reached Rust function syntax: {e}"))?;
        let mut locals=Locals::default();locals.visit_item_fn(&copied);
        let mut rewrite=Rewrite{link:&mut link,module:owner,from:name,locals:locals.names,error:None};rewrite.visit_item_fn_mut(&mut copied);
        if let Some(error)=rewrite.error{return Err(error);}
        copied.sig.ident=syn::parse_str(&id).expect("derived Rust function identity");joined.push_str(&copied.into_token_stream().to_string());joined.push('\n');
        if (joined.len()as u64).saturating_mul(96)>link.memory.get(){return Err("E_RESOURCE: native linked Rust semantic closure admission".into());}
    }
    let imported=rust_source::import(&json!({"source":joined,"sourcePath":"<exact-rust-linked-closure>","entry":qualified(&module,symbol),"grant":{"memoryBytes":link.memory.get()}}),cancel)?;
    let mut binding=imported["binding"].clone();for (key,value) in original_binding.as_object().ok_or("E_INVARIANT: original Rust entry mapping")?{binding[key]=value.clone();}
    let closure=link.units.iter().filter(|(_,unit)|unit.file.get().is_some()).map(|(module,unit)|json!({"module":module,"path":unit.path,"sourceSha256":raw_digest(unit.source)})).collect::<Vec<_>>();
    let mut result=json!({"state":"linked","program":imported["program"],"binding":binding,"semantics":imported["semantics"],"sourceClosure":closure,"resolvedSymbols":symbols,"dependencyRoutes":link.routes,
        "crateRoot":root,"parserAuthority":"native static Rust module declarations, explicit import linkage and original-source syntax; no Rust compiler or macro expansion"});if link.feature_context.is_object(){result["actualExplicitRustBuildContext"]=link.feature_context;result["parserAuthority"]=json!("native static Rust module declarations, explicit selected original Cargo feature gates, import linkage and original-source syntax; no Rust compiler or macro expansion");}Ok(result)
}

/// Resolve exact original crate module ownership and the ordinary typed
/// callable declaration without translating its body into the native
/// interpreter. This is a source construction/real compiler boundary, not
/// proof that the original implementation is pure or executable.
pub(super) fn static_callable_binding(snapshot:&Value,path:&str,symbol:&str,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
 let(root,module,link)=layout(snapshot,path,memory,cancel,false)?;let function=link.function(&module,symbol)?;let unit=link.unit(&module)?;let parsed=unit.file(&link.memory,cancel)?;
 let profiles=rust_source::declaration_profiles(parsed,cancel)?;let signature=profiles.get(symbol).ok_or("E_UNSUPPORTED: original Rust callable has no exact static typed value interface")?;
 let projection=control_source_compiler::rust_semantics::exact_return_projection(unit.source,symbol,cancel)?;
 let body=function.block.span().byte_range();let declaration=function.span().byte_range();let original_body=unit.source.get(body.clone()).ok_or("E_INTEGRITY: exact static Rust callable body source span")?;
 if unit.source.get(declaration.clone()).is_none(){return Err("E_INTEGRITY: exact static Rust callable declaration source span".into());}
 let closure=link.units.iter().filter(|(_,u)|u.file.get().is_some()).map(|(module,u)|json!({"module":module,"path":u.path,"sourceSha256":raw_digest(u.source)})).collect::<Vec<_>>();
 Ok(json!({"crateRoot":root,"module":module,"sourcePath":path,"sourceSha256":raw_digest(unit.source),"entry":symbol,"actualOriginalDeclarationSpan":[declaration.start,declaration.end],"bodyStartByte":body.start,"bodyEndByte":body.end,"originalBody":original_body,"actualDeclaredTypedInterface":signature,"returnProjection":projection,"actualOriginalModuleSourceOwnership":closure,"actualExplicitRustBuildContext":link.feature_context,"actualNativeInterpreterTranslationRequired":false,"actualOriginalBodyRuntimeBehaviorEstablished":false,"actualCompilerEstablished":false}))
}
