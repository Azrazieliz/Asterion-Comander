//! Exact original Rust value constructors lowered to the existing native WP09
//! program representation. This is a conservative pure JSON projection, not
//! a Rust compiler, arbitrary macro expander, or a host execution interface.
use super::{analysis,digest,nonempty,program,required,python_source::raw_digest};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
use syn::{spanned::Spanned,parse::{Parse,ParseStream},Expr,FnArg,Item,ItemFn,Pat,Stmt,Type,ReturnType};
#[path="rust_local_state.rs"] mod local_state;
#[path="rust_owned_state.rs"] mod owned_state;

pub(super) fn path(p:&syn::Path)->String{p.segments.iter().map(|s|s.ident.to_string()).collect::<Vec<_>>().join("::")}
pub(super) fn uses(tree:&syn::UseTree,prefix:&str,out:&mut BTreeMap<String,BTreeSet<String>>){
    match tree{
        syn::UseTree::Path(p)=>uses(&p.tree,&format!("{prefix}{}::",p.ident),out),
        syn::UseTree::Name(n)=>{out.entry(n.ident.to_string()).or_default().insert(format!("{prefix}{}",n.ident));},
        syn::UseTree::Rename(n)=>{out.entry(n.rename.to_string()).or_default().insert(format!("{prefix}{}",n.ident));},
        syn::UseTree::Group(g)=>for item in &g.items{uses(item,prefix,out);},
        syn::UseTree::Glob(_)=>{},
    }
}
pub(super) fn use_has_glob(tree:&syn::UseTree)->bool{match tree{syn::UseTree::Glob(_)=>true,syn::UseTree::Path(p)=>use_has_glob(&p.tree),syn::UseTree::Group(g)=>g.items.iter().any(use_has_glob),_=>false}}
pub(super) fn exact_import(imports:&BTreeMap<String,BTreeSet<String>>,name:&str,target:&str)->bool{
    imports.get(name).is_some_and(|v|v.len()==1&&v.contains(target))
}
fn constant(v:Value)->Value{json!({"op":"const","value":v})}
fn variable(name:&str)->Value{json!({"op":"var","name":name})}
fn input(name:&str)->Value{json!({"op":"input","path":format!("/{}",name.replace('~',"~0").replace('/',"~1"))})}

pub(super) fn standard_variant(path:&syn::Path)->Option<&'static str>{
 let id=super::rust_source::path(path);
 Some(match id.as_str(){"Ok"|"Result::Ok"|"std::result::Result::Ok"|"core::result::Result::Ok"=>"Ok","Err"|"Result::Err"|"std::result::Result::Err"|"core::result::Result::Err"=>"Err","Some"|"Option::Some"|"std::option::Option::Some"|"core::option::Option::Some"=>"Some","None"|"Option::None"|"std::option::Option::None"|"core::option::Option::None"=>"None",_=>return None})
}
fn native_variant(name:&str,value:Option<Value>)->Value{
 let mut fields=BTreeMap::new();fields.insert("variant",constant(json!(name)));
 if let Some(v)=value{fields.insert(if name=="Err"{"error"}else{"value"},v);}
 json!({"op":"record","fields":fields})
}
fn variant_tag(value:Value)->Value{native_at(value,constant(json!("variant")))}
fn variant_payload(value:Value,name:&str)->Value{native_at(value,constant(json!(if name=="Err"{"error"}else{"value"})))}
fn native_at(value:Value,key:Value)->Value{json!({"op":"at","value":value,"key":key})}
fn native_choice(condition:Value,yes:Value,no:Value)->Value{json!({"op":"if","condition":condition,"then":yes,"else":no})}
fn native_let(name:&str,value:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":name,"value":value}],"body":body})}
fn native_equal(left:Value,right:Value)->Value{json!({"op":"compare","operator":"in","args":[left,{"op":"array","items":[right]}]})}
fn native_type(value:Value,kind:&str)->Value{json!({"op":"get","value":{"op":"match","value":value,"pattern":{"$var":"subject","$type":kind}},"path":"/matched"})}
fn native_numeric(op:&str,left:Value,right:Value)->Value{json!({"op":"compare","operator":op,"numeric":"exact-real","args":[left,right]})}
fn option_pair(present:bool,value:Value)->Value{json!({"op":"array","items":[constant(json!(present)),value]})}
fn option_present(pair:Value)->Value{native_at(pair,constant(json!(0)))}
fn option_value(pair:Value)->Value{native_at(pair,constant(json!(1)))}
fn native_option(condition:Value,value:Value)->Value{native_choice(condition,option_pair(true,value),option_pair(false,constant(Value::Null)))}
/// An Option is an internal nonescaping source projection with explicit
/// presence separate from a JSON null. It never becomes an arbitrary
/// user-visible array merely because JSON has no native Rust Option type.
struct OptionProjection{program:Value,element_types:Vec<Projection>}
/// Exact nonescaping finite iterator projection. It retains original
/// element/tuple binding types; no ambient Rust iterator or callback runs.
struct IteratorProjection{program:Value,element_types:Vec<Projection>}


enum JsonTree{Null,Record(Vec<(String,JsonTree)>),Array(Vec<JsonTree>),Expression(Expr)}
impl Parse for JsonTree{
    fn parse(input:ParseStream)->syn::Result<Self>{
        if input.peek(syn::token::Brace){let content;syn::braced!(content in input);let mut fields=Vec::new();let mut unique=BTreeSet::new();
            while !content.is_empty(){let key=content.parse::<syn::LitStr>()?.value();content.parse::<syn::Token![:]>()?;
                if !unique.insert(key.clone()){return Err(content.error("duplicate JSON constructor field requires explicit semantics"));}
                fields.push((key,content.parse()?));if content.is_empty(){break;}content.parse::<syn::Token![,]>()?;
            }return Ok(Self::Record(fields));}
        if input.peek(syn::token::Bracket){let content;syn::bracketed!(content in input);let mut rows=Vec::new();
            while !content.is_empty(){rows.push(content.parse()?);if content.is_empty(){break;}content.parse::<syn::Token![,]>()?;}
            return Ok(Self::Array(rows));}
        if input.peek(syn::Ident){let fork=input.fork();if fork.parse::<syn::Ident>()?.to_string()=="null"{let _:syn::Ident=input.parse()?;return Ok(Self::Null);}}
        Ok(Self::Expression(input.parse()?))
    }
}
// A static test contract may contain actual JSON literals and immutable
// local literal arguments, but never calls, dynamic index operations or
// evaluation of the test code itself.
pub(super) fn contract_literal(node:&Expr,imports:&BTreeMap<String,BTreeSet<String>>,locals:&BTreeMap<String,Value>,shadow_json:bool)->Option<Value>{
    fn tree(value:JsonTree,imports:&BTreeMap<String,BTreeSet<String>>,locals:&BTreeMap<String,Value>,shadow:bool)->Option<Value>{
        match value{JsonTree::Null=>Some(Value::Null),
            JsonTree::Expression(expression)=>contract_literal(&expression,imports,locals,shadow),
            JsonTree::Array(values)=>Some(Value::Array(values.into_iter().map(|value|tree(value,imports,locals,shadow)).collect::<Option<_>>()?)),
            JsonTree::Record(fields)=>Some(Value::Object(fields.into_iter().map(|(key,value)|Some((key,tree(value,imports,locals,shadow)?))).collect::<Option<_>>()?))}
    }
    match node{
        Expr::Lit(literal)=>match &literal.lit{
            syn::Lit::Str(value)=>Some(json!(value.value())),syn::Lit::Bool(value)=>Some(json!(value.value)),
            syn::Lit::Int(value)=>value.base10_parse::<i64>().map(|n|json!(n)).or_else(|_|value.base10_parse::<u64>().map(|n|json!(n))).ok(),
            _=>None,
        },
        Expr::Path(p) if p.qself.is_none()=>{
            let name=path(&p.path);
            if name=="serde_json::Value::Null"||name.strip_suffix("::Null").is_some_and(|v|exact_import(imports,v,"serde_json::Value")){Some(Value::Null)}
            else{locals.get(&name).cloned()}
        },
        Expr::Paren(p)=>contract_literal(&p.expr,imports,locals,shadow_json),
        Expr::Group(p)=>contract_literal(&p.expr,imports,locals,shadow_json),
        Expr::Reference(r) if r.mutability.is_none()=>contract_literal(&r.expr,imports,locals,shadow_json),
        Expr::Unary(u) if matches!(u.op,syn::UnOp::Neg(_))=>contract_literal(&u.expr,imports,locals,shadow_json)?.as_i64()?.checked_neg().map(|n|json!(n)),
        Expr::Array(a)=>Some(Value::Array(a.elems.iter().map(|v|contract_literal(v,imports,locals,shadow_json)).collect::<Option<_>>()?)),
        Expr::Macro(m)=>{
            let name=path(&m.mac.path);
            if name!="serde_json::json"&&(shadow_json||!exact_import(imports,&name,"serde_json::json")){return None;}
            tree(syn::parse2::<JsonTree>(m.mac.tokens.clone()).ok()?,imports,locals,shadow_json)
        },
        _=>None,
    }
}
/// Reconstruct JSON macro token trees only through the admitted structural
/// constructor grammar. This exposes actual expression positions to the static
/// repository linker without expanding the macro or executing Rust.
pub(super) fn rewrite_json_macro(mac:&mut syn::Macro,visitor:&mut impl syn::visit_mut::VisitMut)->Result<(),String>{
    use quote::{quote,ToTokens};
    fn walk(tree:JsonTree,visitor:&mut impl syn::visit_mut::VisitMut)->proc_macro2::TokenStream{
        match tree{
            JsonTree::Null=>quote!(null),
            JsonTree::Expression(mut expression)=>{visitor.visit_expr_mut(&mut expression);expression.into_token_stream()},
            JsonTree::Array(values)=>{let values=values.into_iter().map(|value|walk(value,visitor)).collect::<Vec<_>>();quote!([#(#values),*])},
            JsonTree::Record(fields)=>{let (keys,values):(Vec<_>,Vec<_>)=fields.into_iter().map(|(key,value)|(syn::LitStr::new(&key,proc_macro2::Span::call_site()),walk(value,visitor))).unzip();quote!({#(#keys : #values),*})},
        }
    }
    mac.tokens=walk(syn::parse2::<JsonTree>(mac.tokens.clone()).map_err(|e|format!("E_UNSUPPORTED: exact Rust JSON constructor syntax: {e}"))?,visitor);Ok(())
}
struct Compiler<'a>{
    imports:BTreeMap<String,BTreeSet<String>>,functions:BTreeMap<String,&'a ItemFn>,pending:BTreeSet<String>,ambiguous:BTreeSet<String>,
    try_from_local_shadowed:bool,
    json_local_shadowed:bool,format_local_shadowed:bool,glob_imported:bool,value_local_shadowed:bool,boolean_local_shadowed:bool,numeric_local_shadowed:BTreeSet<String>,variant_local_shadowed:BTreeSet<String>,types:BTreeMap<String,Projection>,output:Option<Projection>,state_proofs:Vec<Value>,serial:u64,cancel:&'a AtomicBool,
}
impl<'a> Compiler<'a>{
    fn check(&self)->Result<(),String>{if self.cancel.load(Ordering::Acquire){Err("E_CANCELLED: native Rust source semantics".into())}else{Ok(())}}
    fn json_macro(&self,p:&syn::Path)->bool{let id=path(p);id=="serde_json::json"||!self.json_local_shadowed&&exact_import(&self.imports,&id,"serde_json::json")}
    fn format_macro(&self,p:&syn::Path)->bool{
        let id=path(p);if id=="std::format"{return p.leading_colon.is_some()||!self.variant_local_shadowed.contains("std")&&!self.imports.contains_key("std");}
        id=="format"&&!self.format_local_shadowed&&!self.glob_imported&&!self.imports.contains_key("format")
    }
    fn format_value(&mut self,mac:&syn::Macro,env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
        use syn::parse::Parser;
        let args=syn::punctuated::Punctuated::<Expr,syn::Token![,]>::parse_terminated.parse2(mac.tokens.clone()).map_err(|_|"E_UNSUPPORTED: original Rust format syntax")?;
        let Some(Expr::Lit(first))=args.first()else{return Err("E_UNSUPPORTED: Rust format needs original literal pattern".into());};
        let syn::Lit::Str(template)=&first.lit else{return Err("E_UNSUPPORTED: Rust format pattern not a string literal".into());};
        // Exact captured or positional string arguments, including escaped
        // braces. No nondefault formatting specification is invented.
        let mut positional=args.iter().skip(1);let template=template.value();let chars=template.chars().collect::<Vec<_>>();let mut at=0usize;let mut literal=String::new();let mut parts=vec![];
        while at<chars.len(){self.check()?;match chars[at]{
            '{' if chars.get(at+1)==Some(&'{')=>{literal.push('{');at+=2;},
            '}' if chars.get(at+1)==Some(&'}')=>{literal.push('}');at+=2;},
            '{'=>{if !literal.is_empty(){parts.push(constant(json!(std::mem::take(&mut literal))));}at+=1;let start=at;while at<chars.len()&&chars[at]!='}'{at+=1;}if at==chars.len(){return Err("E_UNSUPPORTED: unclosed Rust format capture".into());}
                let name=chars[start..at].iter().collect::<String>();at+=1;
                let captured;let expression=if name.is_empty(){positional.next().ok_or("E_UNSUPPORTED: missing Rust positional format argument")?}
                else{if syn::parse_str::<syn::Ident>(&name).is_err(){return Err("E_UNSUPPORTED: Rust format specifier or nonlexical capture".into());}captured=syn::parse_str::<Expr>(&name).map_err(|_|"E_UNSUPPORTED: original Rust format captured binding")?;&captured};
                if !matches!(self.expression_type(expression),Some(Projection::Str|Projection::String)){return Err("E_UNSUPPORTED: Rust format capture needs exact original string projection".into());}
                parts.push(self.expr(expression,env,depth+1)?);
            },
            '}'=>return Err("E_UNSUPPORTED: unmatched closing Rust format brace".into()),
            ch=>{literal.push(ch);at+=1;}
        }}
        if positional.next().is_some(){return Err("E_UNSUPPORTED: unconsumed Rust format argument".into());}
        if !literal.is_empty()||parts.is_empty(){parts.push(constant(json!(literal)));}
        let mut iter=parts.into_iter();let first=iter.next().unwrap();Ok(iter.fold(first,|left,right|json!({"op":"concat","args":[left,right]})))
    }
    fn value_type(&self,p:&syn::Path)->bool{let id=path(p);id=="serde_json::Value"||!self.value_local_shadowed&&exact_import(&self.imports,&id,"serde_json::Value")}
    fn admitted_type(&self,ty:&Type)->bool{match ty{
        Type::Reference(r)=>r.mutability.is_none()&&(match r.elem.as_ref(){Type::Slice(s)=>matches!(s.elem.as_ref(),Type::Path(p)if self.value_type(&p.path)),other=>self.admitted_type(other)}),
        Type::Path(p)=>self.vector_type(p)||p.qself.is_none()&&p.path.segments.iter().all(|s|s.arguments.is_empty())&&(self.value_type(&p.path)||["str","String","std::string::String","bool","i64","u64","i32","u32","usize"].contains(&path(&p.path).as_str())),
        _=>false,
    }}
    fn exact_variant(&self,p:&syn::Path)->Option<&'static str>{
        let kind=standard_variant(p)?;let id=path(p);
        if id.starts_with("std::")||id.starts_with("core::"){let head=id.split("::").next()?;return (p.leading_colon.is_some()||!self.variant_local_shadowed.contains(head)&&!self.imports.contains_key(head)).then_some(kind);}
        let first=id.split("::").next()?;
        if self.glob_imported||self.variant_local_shadowed.contains(first)||self.imports.contains_key(first)||self.functions.contains_key(first){return None;}Some(kind)
    }
    fn exact_collection_path(&self,p:&syn::Path,kind:&str)->bool{
        let id=path(p);if id==format!("std::collections::{kind}"){return p.leading_colon.is_some()||!self.variant_local_shadowed.contains("std")&&!self.imports.contains_key("std");}
        id==kind&&!self.glob_imported&&!self.variant_local_shadowed.contains(kind)&&exact_import(&self.imports,kind,&format!("std::collections::{kind}"))
    }
    fn vector_path(&self,p:&syn::Path)->bool{
        let name=path(p);if name=="std::vec::Vec"{return p.leading_colon.is_some()||!self.variant_local_shadowed.contains("std")&&!self.imports.contains_key("std");}
        name=="Vec"&&!self.glob_imported&&!self.variant_local_shadowed.contains("Vec")&&(!self.imports.contains_key("Vec")||exact_import(&self.imports,"Vec","std::vec::Vec"))
    }
    fn vector_constructor(&self,p:&syn::Path)->bool{
        if p.segments.iter().any(|s|!s.arguments.is_empty()){return false;}let name=path(p);if name=="std::vec::Vec::new"{return p.leading_colon.is_some()||!self.variant_local_shadowed.contains("std")&&!self.imports.contains_key("std");}
        name=="Vec::new"&&!self.glob_imported&&!self.variant_local_shadowed.contains("Vec")&&(!self.imports.contains_key("Vec")||exact_import(&self.imports,"Vec","std::vec::Vec"))
    }
    fn vector_type(&self,p:&syn::TypePath)->bool{
        if p.qself.is_some()||!self.vector_path(&p.path){return false;}let Some(last)=p.path.segments.last()else{return false;};let syn::PathArguments::AngleBracketed(args)=&last.arguments else{return false;};
        args.args.len()==1&&matches!(args.args.first(),Some(syn::GenericArgument::Type(Type::Path(v)))if self.value_type(&v.path))
    }
    fn vector_collect(&self,m:&syn::ExprMethodCall)->bool{
        if m.method!="collect"||!m.args.is_empty(){return false;}let Some(args)=&m.turbofish else{return false;};if args.args.len()!=1{return false;}
        let Some(syn::GenericArgument::Type(Type::Path(p)))=args.args.first()else{return false;};if !self.vector_path(&p.path){return false;}
        let Some(last)=p.path.segments.last()else{return false;};let syn::PathArguments::AngleBracketed(items)=&last.arguments else{return false;};items.args.len()==1&&matches!(items.args.first(),Some(syn::GenericArgument::Type(Type::Infer(_))))
    }
    fn collection_constructor(&self,p:&syn::Path,kind:&str)->bool{
        let id=path(p);let exact=if id==format!("std::collections::{kind}::new"){p.leading_colon.is_some()||!self.variant_local_shadowed.contains("std")&&!self.imports.contains_key("std")}
        else{id==format!("{kind}::new")&&!self.glob_imported&&!self.variant_local_shadowed.contains(kind)&&exact_import(&self.imports,kind,&format!("std::collections::{kind}"))};
        if !exact{return false;}
        if p.segments.iter().all(|s|s.arguments.is_empty()){return true;}
        // Explicit constructor arguments must match the admitted original
        // collection type, not merely spell a known standard method.
        let mut type_path=syn::parse2::<syn::TypePath>(quote::ToTokens::to_token_stream(p)).ok();let Some(ref mut ty)=type_path else{return false;};ty.path.segments.pop();if ty.path.segments.trailing_punct(){ty.path.segments.pop_punct();}
        self.ordered_collection_projection(ty)==Some(if kind=="BTreeSet"{Projection::StringSet}else{Projection::OrderedSetMap})
    }
    fn ordered_collection_projection(&self,p:&syn::TypePath)->Option<Projection>{
        if p.qself.is_some(){return None;}let last=p.path.segments.last()?;let syn::PathArguments::AngleBracketed(args)=&last.arguments else{return None;};
        let tys=args.args.iter().map(|a|if let syn::GenericArgument::Type(t)=a{Some(t)}else{None}).collect::<Option<Vec<_>>>()?;
        let string=|t:&Type|matches!(t,Type::Path(p)if ["String","std::string::String"].contains(&path(&p.path).as_str())&&!self.variant_local_shadowed.contains("String")&&(!self.imports.contains_key("String")||exact_import(&self.imports,"String","std::string::String")));
        if self.exact_collection_path(&p.path,"BTreeSet")&&tys.len()==1&&string(tys[0]){return Some(Projection::StringSet);}
        if self.exact_collection_path(&p.path,"BTreeMap")&&tys.len()==2&&string(tys[0]){if let Type::Path(v)=tys[1]{if self.ordered_collection_projection(v)==Some(Projection::StringSet){return Some(Projection::OrderedSetMap);}}}
        None
    }
    fn sum_projection(&self,p:&syn::TypePath)->Option<Projection>{
        if p.qself.is_some(){return None;}
        let name=path(&p.path);let last=p.path.segments.last()?;if name.starts_with("std::")||name.starts_with("core::"){let head=name.split("::").next()?;if p.path.leading_colon.is_none()&&(self.variant_local_shadowed.contains(head)||self.imports.contains_key(head)){return None;}}
        let kind=if matches!(name.as_str(),"Result"|"std::result::Result"|"core::result::Result"){"Result"}else if matches!(name.as_str(),"Option"|"std::option::Option"|"core::option::Option"){"Option"}else{return None;};
        if name==kind&&(self.glob_imported||self.variant_local_shadowed.contains(kind)||self.imports.contains_key(kind)&&!exact_import(&self.imports,kind,if kind=="Result"{"std::result::Result"}else{"std::option::Option"})&&!exact_import(&self.imports,kind,if kind=="Result"{"core::result::Result"}else{"core::option::Option"})){return None;}
        if kind=="Result"&&(self.glob_imported||self.variant_local_shadowed.contains("String")||self.imports.contains_key("String")&&!exact_import(&self.imports,"String","std::string::String")){return None;}
        let syn::PathArguments::AngleBracketed(args)=&last.arguments else{return None;};let tys=args.args.iter().map(|a|if let syn::GenericArgument::Type(t)=a{Some(t)}else{None}).collect::<Option<Vec<_>>>()?;
        let payload_type=tys.first()?;
        let payload=if let Type::Path(p)=payload_type{if p.path.segments.iter().any(|s|!s.arguments.is_empty()){self.ordered_collection_projection(p)?}else{self.known_projection(payload_type)?}}else{self.known_projection(payload_type)?};
        if kind=="Result"{if tys.len()!=2||self.known_projection(tys[1])!=Some(Projection::String){return None;}match payload{Projection::Value=>Some(Projection::ResultJson),Projection::Bool=>Some(Projection::ResultBool),Projection::Str=>Some(Projection::ResultStr),Projection::String=>Some(Projection::ResultString),Projection::I64=>Some(Projection::ResultI64),Projection::OrderedSetMap=>Some(Projection::ResultOrderedSetMap),Projection::VectorJsonPair=>Some(Projection::ResultVectorJsonPair),_=>None}}
        else{if tys.len()!=1{return None;}match payload{Projection::Value=>Some(Projection::OptionJson),Projection::Bool=>Some(Projection::OptionBool),Projection::Str=>Some(Projection::OptionStr),Projection::String=>Some(Projection::OptionString),Projection::I64=>Some(Projection::OptionI64),_=>None}}
    }
    fn sum_return_type(&self,f:&ItemFn)->Option<Projection>{let ReturnType::Type(_,ty)=&f.sig.output else{return None;};let Type::Path(p)=ty.as_ref()else{return None;};self.sum_projection(p)}
    fn return_projection(&self,f:&ItemFn)->Result<&'static str,String>{
        let ReturnType::Type(_,ty)=&f.sig.output else{return Err("E_UNSUPPORTED: original Rust function must return an admitted owned value".into());};
        // The original declaration supplies exact primitive representation,
        // not an assumption that all return values are JSON or Boolean.
        if let Some(kind)=self.known_projection(ty){if let Some(name)=direct_primitive_return(kind){return Ok(name);}}
        let Type::Path(p)=ty.as_ref() else{return Err("E_UNSUPPORTED: original Rust return projection".into());};
        if let Some(sum)=self.sum_projection(p){return Ok(match sum{Projection::ResultJson=>"result-json",Projection::ResultBool=>"result-boolean",Projection::OptionJson=>"option-json",Projection::OptionBool=>"option-boolean",Projection::ResultStr=>"result-borrowed-string",Projection::ResultString=>"result-string",Projection::ResultI64=>"result-i64",Projection::ResultOrderedSetMap=>"result-ordered-string-set-map",Projection::ResultVectorJsonPair=>"result-vector-json-pair",Projection::OptionStr=>"option-borrowed-string",Projection::OptionString=>"option-string",Projection::OptionI64=>"option-i64",_=>unreachable!()});}
        if p.qself.is_some()||p.path.segments.iter().any(|s|!s.arguments.is_empty()){return Err("E_UNSUPPORTED: original Rust generic return projection".into());}
        if self.value_type(&p.path){return Ok("json");}
        let name=path(&p.path);
        if matches!(name.as_str(),"core::primitive::bool"|"std::primitive::bool")||name=="bool"&&!self.boolean_local_shadowed&&!self.imports.contains_key("bool"){return Ok("boolean");}
        Err("E_UNSUPPORTED: original Rust return requires another exact typed value projection".into())
    }
    fn signature(&self,f:&ItemFn)->Result<Vec<String>,String>{
        if f.sig.asyncness.is_some()||f.sig.unsafety.is_some()||f.sig.abi.is_some()||f.sig.generics.params.iter().any(|p|!matches!(p,syn::GenericParam::Lifetime(l)if l.bounds.is_empty()))||f.sig.generics.where_clause.is_some()||f.sig.variadic.is_some()||
            f.attrs.iter().any(|a|!["doc","inline","allow","warn","deny","forbid","deprecated","must_use"].contains(&path(a.path()).as_str())){
            return Err("E_UNSUPPORTED: Rust function requires language/compiler authority beyond the pure source projection".into());
        }
        self.return_projection(f)?;
        let mut names=Vec::new();for arg in &f.sig.inputs{
            let FnArg::Typed(arg)=arg else{return Err("E_UNSUPPORTED: Rust receiver binding".into());};
            let Pat::Ident(name)=arg.pat.as_ref()else{return Err("E_UNSUPPORTED: destructured Rust parameters".into());};
            if name.mutability.is_some()||name.by_ref.is_some()||name.subpat.is_some()||!self.admitted_type(&arg.ty){return Err("E_UNSUPPORTED: Rust parameter is not an immutable admitted JSON projection".into());}
            let name=name.ident.to_string();if names.contains(&name){return Err("E_SCOPE: duplicate Rust parameter".into());}names.push(name);
        }Ok(names)
    }
    fn known_projection(&self,ty:&Type)->Option<Projection>{
        if let Type::Path(p)=ty{if self.vector_type(p){return Some(Projection::ValueVector);}if let Some(collection)=self.ordered_collection_projection(p){return Some(collection);}if let Some(sum)=self.sum_projection(p){return Some(sum);}}
        if let Type::Tuple(t)=ty{if t.elems.len()==2&&self.known_projection(&t.elems[0])==Some(Projection::ValueVector)&&self.known_projection(&t.elems[1])==Some(Projection::Value){return Some(Projection::VectorJsonPair);}}
        let value=projection(ty,&self.imports).ok()?;
        if value==Projection::Bool&&(self.boolean_local_shadowed||self.imports.contains_key("bool")){return None;}
        if value.integer(){let name=match ty{Type::Path(p)=>path(&p.path),_=>return None};if self.numeric_local_shadowed.contains(&name)||self.imports.contains_key(&name){return None;}}
        Some(value)
    }
    fn parameter_types(&self,function:&ItemFn)->BTreeMap<String,Projection>{
        function.sig.inputs.iter().filter_map(|arg|{let FnArg::Typed(arg)=arg else{return None;};let Pat::Ident(id)=arg.pat.as_ref()else{return None;};Some((id.ident.to_string(),self.known_projection(&arg.ty)?))}).collect()
    }
    fn expression_type(&self,node:&Expr)->Option<Projection>{
        match node{
            Expr::Path(p) if p.qself.is_none()=>self.types.get(&path(&p.path)).copied(),
            Expr::Lit(l)=>match &l.lit{syn::Lit::Bool(_)=>Some(Projection::Bool),syn::Lit::Str(_)=>Some(Projection::Str),syn::Lit::Int(i)=>Projection::from_suffix(i.suffix()).filter(|ty|ty.integer()&&integer_literal_fits(node,*ty)),_=>None},
            Expr::Paren(p)=>self.expression_type(&p.expr),Expr::Group(p)=>self.expression_type(&p.expr),
            // An immutable typed local may be initialized by an exact
            // conditional value. Establish branch-tail projection before
            // lowering either branch; retain the existing typed control-flow
            // semantics and decline unresolved branch-local inference.
            Expr::Block(b)if b.label.is_none()=>{let [Stmt::Expr(tail,None)]=b.block.stmts.as_slice()else{return None;};self.expression_type(tail)},
            Expr::If(i)=>{if self.expression_type(&i.cond)!=Some(Projection::Bool){return None;}let [Stmt::Expr(tail,None)]=i.then_branch.stmts.as_slice()else{return None;};let yes=self.expression_type(tail)?;let no=self.expression_type(&i.else_branch.as_ref()?.1)?;if yes==no{Some(yes)}else{None}},
            Expr::Macro(m) if self.json_macro(&m.mac.path)=>Some(Projection::Value),Expr::Macro(m) if self.format_macro(&m.mac.path)=>Some(Projection::String),
            Expr::Unary(u)=>match u.op{syn::UnOp::Not(_) if self.expression_type(&u.expr)==Some(Projection::Bool)=>Some(Projection::Bool),syn::UnOp::Neg(_)=>if let Expr::Lit(l)=u.expr.as_ref(){if let syn::Lit::Int(i)=&l.lit{Projection::from_suffix(i.suffix()).filter(|ty|ty.integer()&&integer_literal_fits(node,*ty))}else{None}}else{None},_=>None},
            Expr::Binary(b) if matches!(b.op,syn::BinOp::Eq(_)|syn::BinOp::Ne(_)|syn::BinOp::And(_)|syn::BinOp::Or(_)|syn::BinOp::Lt(_)|syn::BinOp::Le(_)|syn::BinOp::Gt(_)|syn::BinOp::Ge(_))=>Some(Projection::Bool),
            Expr::Call(call)=>{let Expr::Path(callee)=call.func.as_ref()else{return None;};if let Some(kind)=self.exact_variant(&callee.path){return match(kind,self.output){("Ok"|"Err",Some(t))if t.result_sum()=>Some(t),("Some",Some(t))if t.option_sum()=>Some(t),_=>None};}
             let f=self.functions.get(&path(&callee.path))?;match self.return_projection(f).ok()?{"boolean"=>Some(Projection::Bool),"json"=>Some(Projection::Value),name=>primitive_return_type(name).or_else(||self.sum_return_type(f))}},
            Expr::Index(index) if matches!(self.expression_type(&index.expr),Some(Projection::Value|Projection::BorrowedValue))=>Some(Projection::BorrowedValue),
            Expr::Index(index) if self.expression_type(&index.expr)==Some(Projection::OrderedSetMap)=>Some(Projection::StringSet),
            Expr::Tuple(t) if t.elems.len()==2&&matches!(self.expression_type(&t.elems[0]),Some(Projection::ValueVector|Projection::LocalVector))&&self.expression_type(&t.elems[1])==Some(Projection::Value)=>Some(Projection::VectorJsonPair),
            Expr::MethodCall(m) if self.vector_collect(m)=>Some(Projection::LocalVector),
            Expr::MethodCall(m) if self.checked_i64_method(m)=>Some(Projection::OptionI64),
            Expr::MethodCall(m) if m.method=="unwrap"&&m.args.is_empty()=>self.expression_type(&m.receiver)?.payload(),
            Expr::MethodCall(m) if m.method=="len"&&m.args.is_empty()&&matches!(self.expression_type(&m.receiver),Some(Projection::ValueVector|Projection::LocalVector|Projection::ValueSlice|Projection::StringSet|Projection::JsonArray))=>Some(Projection::Usize),
            Expr::MethodCall(m) if ["is_some","is_none","is_ok","is_err","contains","contains_key","is_some_and","is_null","is_string","is_boolean","is_number","is_i64","is_u64","is_array","is_object","is_empty","any","all"].contains(&m.method.to_string().as_str())=>Some(Projection::Bool),
            Expr::MethodCall(m) if m.method=="clone"&&m.args.is_empty()=>self.expression_type(&m.receiver),
            Expr::MethodCall(m) if m.method=="unwrap_or"&&m.args.len()==1=>self.expression_type(&m.args[0]),
            Expr::Match(m)=>{let mut kinds=m.arms.iter().map(|arm|self.expression_type(&arm.body));let first=kinds.next()??;kinds.all(|v|v==Some(first)).then_some(first)},
            _=>None,
        }
    }
    fn exact_ordering_domain(&self,left:&Expr,right:&Expr)->Option<Projection>{
        let a=self.expression_type(left);let b=self.expression_type(right);
        if let Some(ty)=a.filter(|v|v.integer()){if b==Some(ty)||b.is_none()&&integer_literal_fits(right,ty){return Some(ty);}}
        if let Some(ty)=b.filter(|v|v.integer()){if a.is_none()&&integer_literal_fits(left,ty){return Some(ty);}}
        if a.is_none()&&b.is_none()&&integer_literal_fits(left,Projection::I32)&&integer_literal_fits(right,Projection::I32){return Some(Projection::I32);}
        None
    }
    fn fresh_native(&mut self)->Result<String,String>{self.serial=self.serial.checked_add(1).ok_or("E_RESOURCE: Rust lexical native identity")?;Ok(format!("rust-local:{}",self.serial))}
    fn json_value_receiver(&self,node:&Expr)->bool{matches!(self.expression_type(node),Some(Projection::Value|Projection::BorrowedValue))}
    fn error_string(&mut self,node:&Expr,env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
        if self.expression_type(node)==Some(Projection::String){return self.expr(node,env,depth+1);}
        if let Expr::MethodCall(m)=node{if ["into","to_owned","to_string"].contains(&m.method.to_string().as_str())&&m.args.is_empty()&&m.turbofish.is_none(){if matches!(m.receiver.as_ref(),Expr::Lit(l)if matches!(l.lit,syn::Lit::Str(_))){return self.expr(&m.receiver,env,depth+1);}}}
        Err("E_UNSUPPORTED: original Rust error payload is not an exact owned String or standard literal conversion".into())
    }
    fn try_value(&mut self,node:&Expr,env:&BTreeMap<String,Value>,depth:usize)->Result<(Value,Projection,&'static str,&'static str),String>{
        let target=self.output.ok_or("E_UNSUPPORTED: Rust ? needs qualified original Result or Option return")?;
        if let Some(ty)=self.expression_type(node){if target.result_sum()&&ty.result_sum(){return Ok((self.expr(node,env,depth+1)?,ty.payload().unwrap(),"Ok","Err"));}if target.option_sum()&&ty.option_sum(){return Ok((self.expr(node,env,depth+1)?,ty.payload().unwrap(),"Some","None"));}}
        if let Expr::MethodCall(m)=node{if target.result_sum()&&(m.method=="ok_or"||m.method=="ok_or_else")&&m.turbofish.is_none()&&m.args.len()==1{
            let Some(option)=self.option_expr(&m.receiver,env,depth+1)?else{return Err("E_UNSUPPORTED: Rust ok_or needs qualified source Option receiver".into());};
            if option.element_types.len()!=1{return Err("E_UNSUPPORTED: original Rust ? tuple payload".into());}
            if m.method=="ok_or_else"{
                let Expr::Closure(error)=&m.args[0]else{return Err("E_UNSUPPORTED: Rust ok_or_else needs an exact lazy error closure".into());};
                if error.asyncness.is_some()||error.capture.is_some()||!error.inputs.is_empty()||!matches!(error.output,ReturnType::Default){return Err("E_UNSUPPORTED: original Rust lazy error closure projection".into());}
                let err=self.error_string(&error.body,env,depth+1)?;let p=self.fresh_native()?;let pair=variable(&p);
                let tagged=native_choice(option_present(pair.clone()),native_variant("Ok",Some(option_value(pair))),native_variant("Err",Some(err)));
                return Ok((native_let(&p,option.program,tagged),option.element_types[0],"Ok","Err"));
            }
            let error=if matches!(&m.args[0],Expr::Lit(l)if matches!(l.lit,syn::Lit::Str(_))){self.expr(&m.args[0],env,depth+1)?}else{self.error_string(&m.args[0],env,depth+1)?};
            // Evaluate eager original ok_or error expression before selecting
            // the variant; all admitted expressions are pure, but cancellation
            // and execution failures cannot disappear through short-circuiting.
            let p=self.fresh_native()?;let e=self.fresh_native()?;let pair=variable(&p);
            let tagged=native_choice(option_present(pair.clone()),native_variant("Ok",Some(option_value(pair))),native_variant("Err",Some(variable(&e))));
            return Ok((native_let(&p,option.program,native_let(&e,error,tagged)),option.element_types[0],"Ok","Err"));
        }}
        if target.option_sum(){if let Some(option)=self.option_expr(node,env,depth+1)?{if option.element_types.len()!=1{return Err("E_UNSUPPORTED: original Rust Option ? tuple payload".into());}let p=self.fresh_native()?;let pair=variable(&p);let v=native_choice(option_present(pair.clone()),native_variant("Some",Some(option_value(pair))),native_variant("None",None));return Ok((native_let(&p,option.program,v),option.element_types[0],"Some","None"));}}
        // Preserve the original unresolved-owned-call signal so the repository
        // linker can resolve imported dependencies before qualifying the sum.
        if matches!(node,Expr::Call(_)){let _=self.expr(node,env,depth+1)?;}
        Err("E_UNSUPPORTED: Rust ? operand does not resolve to an exact supported original sum".into())
    }
    fn option_scalar(&mut self,receiver:&Expr,env:&BTreeMap<String,Value>,depth:usize,projection:Projection)->Result<OptionProjection,String>{
        let original=self.expr(receiver,env,depth+1)?;let name=self.fresh_native()?;let value=variable(&name);
        let condition=match projection{
            Projection::Str=>native_type(value.clone(),"string"),Projection::Bool=>native_type(value.clone(),"boolean"),
            Projection::JsonArray=>native_type(value.clone(),"array"),Projection::JsonObject=>native_type(value.clone(),"object"),
            Projection::I64=>native_choice(native_type(value.clone(),"integer"),json!({"op":"and","items":[native_numeric("ge",value.clone(),constant(json!(i64::MIN))),native_numeric("le",value.clone(),constant(json!(i64::MAX)))]}),constant(json!(false))),
            Projection::U64=>native_choice(native_type(value.clone(),"integer"),json!({"op":"and","items":[native_numeric("ge",value.clone(),constant(json!(0))),native_numeric("le",value.clone(),constant(json!(u64::MAX)))]}),constant(json!(false))),
            _=>return Err("E_UNSUPPORTED: original Rust JSON scalar option profile".into()),
        };
        Ok(OptionProjection{program:native_let(&name,original,native_option(condition,value)),element_types:vec![projection]})
    }
    fn json_lookup_option(&mut self,receiver:&Expr,key:&Expr,env:&BTreeMap<String,Value>,depth:usize)->Result<OptionProjection,String>{
        if !self.json_value_receiver(receiver){return Err("E_UNSUPPORTED: Rust JSON lookup requires original serde_json Value receiver".into());}
        let string_key=matches!(self.expression_type(key),Some(Projection::Str|Projection::String));
        let index_key=self.expression_type(key)==Some(Projection::Usize)||integer_literal_fits(key,Projection::Usize);
        if !string_key&&!index_key{return Err("E_UNSUPPORTED: Rust JSON lookup requires exact string or usize index".into());}
        let source=self.expr(receiver,env,depth+1)?;let key_expr=self.expr(key,env,depth+1)?;
        let r=self.fresh_native()?;let k=self.fresh_native()?;let object=variable(&r);let key=variable(&k);
        let present=if string_key{native_choice(native_type(object.clone(),"object"),json!({"op":"compare","operator":"in","args":[key.clone(),{"op":"keys","value":object.clone()}]}),constant(json!(false)))}
        else{native_choice(native_type(object.clone(),"array"),native_numeric("lt",key.clone(),json!({"op":"length","value":object.clone()})),constant(json!(false)))};
        let pair=native_option(present,native_at(object,key));
        Ok(OptionProjection{program:native_let(&r,source,native_let(&k,key_expr,pair)),element_types:vec![Projection::BorrowedValue]})
    }
    /// Admit original checked signed arithmetic by exact receiver and operand
    /// type. Bare Rust arithmetic still requires a separately established
    /// overflow profile; these standard checked methods have an explicit
    /// success/None contract on every original i64 input.
    fn checked_i64_method(&self,m:&syn::ExprMethodCall)->bool{
        if m.turbofish.is_some()||self.expression_type(&m.receiver)!=Some(Projection::I64){return false;}
        match m.method.to_string().as_str(){
            "checked_neg"=>m.args.is_empty(),
            "checked_add"|"checked_sub"|"checked_mul"|"checked_div"=>m.args.len()==1&&
                (self.expression_type(&m.args[0])==Some(Projection::I64)||integer_literal_fits(&m.args[0],Projection::I64)),
            _=>false
        }
    }
    fn checked_i64_option(&mut self,m:&syn::ExprMethodCall,env:&BTreeMap<String,Value>,depth:usize)->Result<Option<OptionProjection>,String>{
        if !self.checked_i64_method(m){return Ok(None);}
        let left=self.expr(&m.receiver,env,depth+1)?;let a_name=self.fresh_native()?;let a=variable(&a_name);
        let b_name=self.fresh_native()?;let b=variable(&b_name);let zero=constant(json!(0));
        let min=constant(json!(i64::MIN));let max=constant(json!(i64::MAX));
        let integer=|op:&str,x:Value,y:Value|json!({"op":"integer","operator":op,"args":[x,y]});
        let cmp=|op:&str,x:Value,y:Value|native_numeric(op,x,y);
        let is_zero=|v:Value|native_equal(v,zero.clone());
        let and=|x:Value,y:Value|json!({"op":"and","items":[x,y]});
        let or=|x:Value,y:Value|json!({"op":"or","items":[x,y]});
        let not=|v:Value|json!({"op":"not","value":v});
        let method=m.method.to_string();
        let (condition,operation)=match method.as_str(){
            "checked_neg"=>(not(native_equal(a.clone(),min.clone())),integer("sub",zero.clone(),a.clone())),
            "checked_add"=>(native_choice(cmp("gt",b.clone(),zero.clone()),cmp("le",a.clone(),integer("sub",max.clone(),b.clone())),native_choice(cmp("lt",b.clone(),zero.clone()),cmp("ge",a.clone(),integer("sub",min.clone(),b.clone())),constant(json!(true)))),integer("add",a.clone(),b.clone())),
            "checked_sub"=>(native_choice(cmp("gt",b.clone(),zero.clone()),cmp("ge",a.clone(),integer("add",min.clone(),b.clone())),native_choice(cmp("lt",b.clone(),zero.clone()),cmp("le",a.clone(),integer("add",max.clone(),b.clone())),constant(json!(true)))),integer("sub",a.clone(),b.clone())),
            "checked_mul"=>{
                let nonzero=native_choice(cmp("gt",a.clone(),zero.clone()),native_choice(cmp("gt",b.clone(),zero.clone()),cmp("le",a.clone(),integer("div",max.clone(),b.clone())),cmp("ge",b.clone(),integer("div",min.clone(),a.clone()))),native_choice(cmp("gt",b.clone(),zero.clone()),cmp("ge",a.clone(),integer("div",min.clone(),b.clone())),cmp("ge",a.clone(),integer("div",max.clone(),b.clone()))));
                (native_choice(or(is_zero(a.clone()),is_zero(b.clone())),constant(json!(true)),nonzero),integer("mul",a.clone(),b.clone()))
            },
            "checked_div"=>(and(not(is_zero(b.clone())),not(and(native_equal(a.clone(),min.clone()),native_equal(b.clone(),constant(json!(-1)))))),integer("div",a.clone(),b.clone())),
            _=>return Ok(None)
        };
        // No arithmetic is evaluated on the failure branch, including the
        // MIN/-1 and multiplication-boundary cases.
        let result=native_option(condition,operation);
        let projected=if method=="checked_neg"{native_let(&a_name,left,result)}else{let right=self.expr(&m.args[0],env,depth+1)?;native_let(&a_name,left,native_let(&b_name,right,result))};
        Ok(Some(OptionProjection{program:projected,element_types:vec![Projection::I64]}))
    }
    fn option_expr(&mut self,node:&Expr,env:&BTreeMap<String,Value>,depth:usize)->Result<Option<OptionProjection>,String>{
        if depth>256{return Err("E_RESOURCE: original Rust option projection nesting".into());}
        let Expr::MethodCall(m)=node else{return Ok(None);};if m.turbofish.is_some(){return Ok(None);}
        let method=m.method.to_string();if let Some(option)=self.checked_i64_option(m,env,depth+1)?{return Ok(Some(option));}if self.json_value_receiver(&m.receiver){
            if m.args.is_empty(){let ty=match method.as_str(){"as_str"=>Some(Projection::Str),"as_bool"=>Some(Projection::Bool),"as_i64"=>Some(Projection::I64),"as_u64"=>Some(Projection::U64),"as_array"=>Some(Projection::JsonArray),"as_object"=>Some(Projection::JsonObject),_=>None};if let Some(ty)=ty{return self.option_scalar(&m.receiver,env,depth,ty).map(Some);}}
            if method=="get"&&m.args.len()==1{return self.json_lookup_option(&m.receiver,&m.args[0],env,depth).map(Some);}
        }
        if method=="filter"&&m.args.len()==1{
            let Some(option)=self.option_expr(&m.receiver,env,depth+1)?else{return Ok(None);};
            if option.element_types.len()!=1{return Err("E_UNSUPPORTED: original Rust Option::filter tuple projection".into());}
            let name=self.fresh_native()?;let pair=variable(&name);
            let predicate=self.lexical_predicate(&m.args[0],&option.element_types,option_value(pair.clone()),env,depth+1)?;
            let filtered=native_choice(option_present(pair.clone()),native_option(predicate,option_value(pair)),option_pair(false,constant(Value::Null)));
            return Ok(Some(OptionProjection{program:native_let(&name,option.program,filtered),element_types:option.element_types}));
        }
        if method=="zip"&&m.args.len()==1{
            let Some(left)=self.option_expr(&m.receiver,env,depth+1)?else{return Ok(None);};let Some(right)=self.option_expr(&m.args[0],env,depth+1)?else{return Ok(None);};
            if left.element_types.len()!=1||right.element_types.len()!=1{return Err("E_UNSUPPORTED: nested Rust Option zip tuple projection".into());}
            let a=self.fresh_native()?;let b=self.fresh_native()?;let av=variable(&a);let bv=variable(&b);
            let present=json!({"op":"and","items":[option_present(av.clone()),option_present(bv.clone())]});
            let value=json!({"op":"array","items":[option_value(av),option_value(bv)]});
            return Ok(Some(OptionProjection{program:native_let(&a,left.program,native_let(&b,right.program,native_option(present,value))),element_types:vec![left.element_types[0],right.element_types[0]]}));
        }
        Ok(None)
    }
    fn lexical_predicate(&mut self,predicate:&Expr,types:&[Projection],item:Value,env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
        if let Expr::Path(callee)=predicate{
            let target=path(&callee.path);
            if callee.qself.is_some()||callee.path.segments.len()!=1||!callee.path.segments[0].arguments.is_empty()||env.contains_key(&target)||self.ambiguous.contains(&target)||types.len()!=1{return Err("E_UNSUPPORTED: original owned Rust iterator predicate route".into());}
            let function=*self.functions.get(&target).ok_or("E_DEPENDENCY: unresolved original Rust iterator predicate callable")?;
            let names=self.signature(function)?;let signature=self.parameter_types(function);
            if names.len()!=1||signature.get(&names[0])!=types.first()||self.return_projection(function)?!="boolean"{return Err("E_UNSUPPORTED: original Rust iterator predicate signature projection mismatch".into());}
            self.pending.insert(target.clone());return Ok(json!({"op":"call","name":target,"args":[item]}));
        }
        let Expr::Closure(closure)=predicate else{return Err("E_UNSUPPORTED: original Rust finite predicate requires a lexical closure or exact owned source callable".into());};
        if closure.asyncness.is_some()||closure.capture.is_some()||closure.inputs.len()!=1||!matches!(closure.output,ReturnType::Default){return Err("E_UNSUPPORTED: Rust finite predicate closure shape".into());}
        let pattern=closure.inputs.first().unwrap();let params=match pattern{
            Pat::Ident(id) if types.len()==1=>vec![id],
            Pat::Tuple(tuple) if tuple.elems.len()==types.len()&&types.len()>1=>tuple.elems.iter().map(|p|if let Pat::Ident(id)=p{Ok(id)}else{Err("E_UNSUPPORTED: Rust tuple predicate binding".to_owned())}).collect::<Result<Vec<_>,_>>()?,
            _=>return Err("E_UNSUPPORTED: exact Rust predicate binding profile".into()),
        };
        let saved=self.types.clone();let mut closure_env=env.clone();let mut locals=vec![];
        for(i,(id,ty))in params.iter().zip(types).enumerate(){
            if id.mutability.is_some()||id.by_ref.is_some()||id.subpat.is_some(){return Err("E_UNSUPPORTED: mutable or borrowed Rust predicate binding".into());}
            let name=id.ident.to_string();let native=self.fresh_native()?;closure_env.insert(name.clone(),variable(&native));self.types.insert(name,*ty);
            let bound=if params.len()==1{item.clone()}else{native_at(item.clone(),constant(json!(i)))};locals.push((native,bound));
        }
        if self.expression_type(&closure.body)!=Some(Projection::Bool){return Err("E_UNSUPPORTED: Rust lexical predicate does not establish exact boolean result".into());}
        let mut body=self.expr(&closure.body,&closure_env,depth+1)?;self.types=saved;
        for(name,bound)in locals.into_iter().rev(){body=native_let(&name,bound,body);}Ok(body)
    }
    fn iterator_expr(&mut self,node:&Expr,env:&BTreeMap<String,Value>,depth:usize)->Result<Option<IteratorProjection>,String>{
        if depth>256{return Err("E_RESOURCE: native Rust finite iterator source nesting".into());}
        let Expr::MethodCall(m)=node else{return Ok(None);};if m.turbofish.is_some(){return Ok(None);}
        let method=m.method.to_string();
        if method=="filter"&&m.args.len()==1{let Some(iter)=self.iterator_expr(&m.receiver,env,depth+1)?else{return Ok(None);};let item=self.fresh_native()?;let body=self.lexical_predicate(&m.args[0],&iter.element_types,variable(&item),env,depth+1)?;return Ok(Some(IteratorProjection{program:json!({"op":"filter","value":iter.program,"itemName":item,"indexName":self.fresh_native()?,"body":body}),element_types:iter.element_types}));}
        if !m.args.is_empty(){return Ok(None);}let Some(ty)=self.expression_type(&m.receiver)else{return Ok(None);};
        if method=="iter"&&matches!(ty,Projection::JsonArray|Projection::ValueSlice|Projection::ValueVector|Projection::LocalVector){return Ok(Some(IteratorProjection{program:self.expr(&m.receiver,env,depth+1)?,element_types:vec![Projection::BorrowedValue]}));}
        if method=="iter"&&ty==Projection::StringSet{return Ok(Some(IteratorProjection{program:self.expr(&m.receiver,env,depth+1)?,element_types:vec![Projection::Str]}));}
        if (method=="iter"||method=="values")&&ty==Projection::JsonObject{
            let source=self.expr(&m.receiver,env,depth+1)?;let entries=json!({"op":"entries","value":source});
            if method=="iter"{return Ok(Some(IteratorProjection{program:entries,element_types:vec![Projection::Str,Projection::BorrowedValue]}));}
            let item=self.fresh_native()?;let body=native_at(variable(&item),constant(json!(1)));
            return Ok(Some(IteratorProjection{program:json!({"op":"map","value":entries,"itemName":item,"indexName":self.fresh_native()?,"body":body}),element_types:vec![Projection::BorrowedValue]}));
        }
        Ok(None)
    }
    fn method_value(&mut self,m:&syn::ExprMethodCall,env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
        if self.vector_collect(m){let iter=self.iterator_expr(&m.receiver,env,depth+1)?.ok_or("E_UNSUPPORTED: original Rust Vec collection requires exact finite iterator")?;return Ok(iter.program);}
        if m.turbofish.is_some(){return Err("E_UNSUPPORTED: original Rust generic method source projection".into());}
        let method=m.method.to_string();
        if let Some(option)=self.checked_i64_option(m,env,depth+1)?{let name=self.fresh_native()?;let pair=variable(&name);return Ok(native_let(&name,option.program,native_choice(option_present(pair.clone()),native_variant("Some",Some(option_value(pair))),native_variant("None",None))));}
        if method=="unwrap"&&m.args.is_empty(){if let Some(ty)=self.expression_type(&m.receiver){if ty.result_sum()||ty.option_sum(){let name=self.fresh_native()?;let sum=variable(&name);let kind=if ty.result_sum(){"Ok"}else{"Some"};let v=self.expr(&m.receiver,env,depth+1)?;return Ok(native_let(&name,v,json!({"op":"assert","condition":native_equal(variant_tag(sum.clone()),constant(json!(kind))),"value":variant_payload(sum,kind),"code":"RUST_DECLARED_UNWRAP_PANIC: original standard sum unsuccessful"})));}}}
        if method=="contains"&&m.args.len()==1&&self.expression_type(&m.receiver)==Some(Projection::StringSet){
            if !matches!(self.expression_type(&m.args[0]),Some(Projection::Str|Projection::String)){return Err("E_TYPE: original owned Rust set lookup string projection".into());}return Ok(json!({"op":"compare","operator":"in","args":[self.expr(&m.args[0],env,depth+1)?,self.expr(&m.receiver,env,depth+1)?]}));
        }
        if method=="len"&&m.args.is_empty()&&matches!(self.expression_type(&m.receiver),Some(Projection::ValueVector|Projection::LocalVector|Projection::ValueSlice|Projection::StringSet|Projection::JsonArray)){return Ok(json!({"op":"length","value":self.expr(&m.receiver,env,depth+1)?}));}
        if method=="contains_key"&&m.args.len()==1&&self.expression_type(&m.receiver)==Some(Projection::OrderedSetMap){
            if !matches!(self.expression_type(&m.args[0]),Some(Projection::Str|Projection::String)){return Err("E_UNSUPPORTED: local Rust map membership key type".into());}
            let map=self.expr(&m.receiver,env,depth+1)?;let key=self.expr(&m.args[0],env,depth+1)?;
            return Ok(json!({"op":"compare","operator":"in","args":[key,{"op":"keys","value":map}]}));
        }
        if method=="is_empty"&&m.args.is_empty()&&matches!(self.expression_type(&m.receiver),Some(Projection::JsonArray|Projection::JsonObject|Projection::ValueSlice|Projection::ValueVector|Projection::LocalVector|Projection::StringSet|Projection::Str|Projection::String)){
            let source=self.expr(&m.receiver,env,depth+1)?;return Ok(native_numeric("eq",json!({"op":"length","value":source}),constant(json!(0))));
        }
        if matches!(method.as_str(),"any"|"all")&&m.args.len()==1{
            if let Some(iterator)=self.iterator_expr(&m.receiver,env,depth+1)?{
                let item=self.fresh_native()?;let index=self.fresh_native()?;let acc=self.fresh_native()?;
                let predicate=self.lexical_predicate(&m.args[0],&iterator.element_types,variable(&item),env,depth+1)?;
                let want_any=method=="any";let body=if want_any{native_choice(variable(&acc),constant(json!(true)),predicate)}else{native_choice(variable(&acc),predicate,constant(json!(false)))};
                return Ok(json!({"op":"fold","value":iterator.program,"initial":constant(json!(!want_any)),"itemName":item,"indexName":index,"accumulatorName":acc,"body":body}));
            }
        }
        if self.json_value_receiver(&m.receiver)&&m.args.is_empty(){
            let ty=match method.as_str(){"is_null"=>Some("null"),"is_string"=>Some("string"),"is_boolean"=>Some("boolean"),"is_number"=>Some("number"),"is_array"=>Some("array"),"is_object"=>Some("object"),_=>None};
            if let Some(ty)=ty{return Ok(native_type(self.expr(&m.receiver,env,depth+1)?,ty));}
            if method=="is_i64"||method=="is_u64"{let option=self.option_scalar(&m.receiver,env,depth+1,if method=="is_i64"{Projection::I64}else{Projection::U64})?;return Ok(option_present(option.program));}
        }
        if (method=="ok_or"||method=="ok_or_else")&&m.args.len()==1&&self.output.is_some_and(Projection::result_sum){
            let result=self.output.unwrap();let (tagged,payload,_,_)=self.try_value(&syn::parse2::<Expr>(quote::ToTokens::to_token_stream(m)).map_err(|_|"E_UNSUPPORTED: original Rust ok_or expression")?,env,depth+1)?;
            if result.payload()!=Some(payload)||matches!(&m.args[0],Expr::Lit(l)if matches!(l.lit,syn::Lit::Str(_))){return Err("E_UNSUPPORTED: direct Rust ok_or return requires exact payload and owned String error".into());}
            return Ok(tagged);
        }
        if m.args.is_empty()&&m.turbofish.is_none()&&matches!(method.as_str(),"is_ok"|"is_err"){
            if let Expr::Call(call)=m.receiver.as_ref(){if let Expr::Path(p)=call.func.as_ref(){if p.qself.is_none(){if let Some(target)=super::rust_primitive_conversion::target(&p.path){
                let trait_shadow=self.imports.contains_key("TryFrom")&&!exact_import(&self.imports,"TryFrom","core::convert::TryFrom")&&!exact_import(&self.imports,"TryFrom","std::convert::TryFrom");
                if self.glob_imported||self.try_from_local_shadowed||self.variant_local_shadowed.contains("TryFrom")||trait_shadow||self.numeric_local_shadowed.contains(&target)||self.imports.contains_key(&target)||call.args.len()!=1{return Err("E_SCOPE: original Rust primitive TryFrom ownership or exact arity unresolved".into());}
                let Some(source)=self.expression_type(&call.args[0]).filter(|t|t.integer())else{return Err("E_UNSUPPORTED: original primitive TryFrom source argument requires exact declared integer projection".into());};
                let argument=self.expr(&call.args[0],env,depth+1)?;let local=self.fresh_native()?;return super::rust_primitive_conversion::predicate(argument,&format!("{source:?}"),&target,&local,method=="is_err");
            }}}}
        }
        if m.args.is_empty(){if let Some(ty)=self.expression_type(&m.receiver){let kind=match method.as_str(){"is_ok" if ty.result_sum()=>Some("Ok"),"is_err" if ty.result_sum()=>Some("Err"),"is_some" if ty.option_sum()=>Some("Some"),"is_none" if ty.option_sum()=>Some("None"),_=>None};if let Some(kind)=kind{return Ok(native_equal(variant_tag(self.expr(&m.receiver,env,depth+1)?),constant(json!(kind))));}}}
        let Some(option)=self.option_expr(&m.receiver,env,depth+1)?else{return Err("E_UNSUPPORTED: Rust method outside exact native JSON/Option source profile".into());};
        if m.args.is_empty(){match method.as_str(){"is_some"=>return Ok(option_present(option.program)),"is_none"=>return Ok(json!({"op":"not","value":option_present(option.program)})),_=>{}}}
        let pair=self.fresh_native()?;let value=variable(&pair);
        if method=="unwrap_or"&&m.args.len()==1&&option.element_types.len()==1{
            let ty=option.element_types[0];let fallback=&m.args[0];let known=self.expression_type(fallback);
            if known!=Some(ty)&&!(matches!(ty,Projection::Value|Projection::BorrowedValue)&&matches!(known,Some(Projection::Value|Projection::BorrowedValue)))&&!(ty.integer()&&integer_literal_fits(fallback,ty)){return Err("E_UNSUPPORTED: Rust Option fallback type has no matching original source projection".into());}
            let default=self.expr(fallback,env,depth+1)?;let fallback_name=self.fresh_native()?;
            return Ok(native_let(&pair,option.program,native_let(&fallback_name,default,native_choice(option_present(value.clone()),option_value(value),variable(&fallback_name)))));
        }
        if method=="is_some_and"&&m.args.len()==1{
            let body=self.lexical_predicate(&m.args[0],&option.element_types,option_value(value.clone()),env,depth+1)?;
            return Ok(native_let(&pair,option.program,native_choice(option_present(value),body,constant(json!(false)))));
        }
        Err("E_UNSUPPORTED: original Rust Option value cannot escape its qualified native consumer".into())
    }
    fn match_pattern(&mut self,pattern:&Pat,subject:Value,ty:Projection,env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
        match pattern{
            Pat::Lit(l)=>{
                let expected=match &l.lit{
                    syn::Lit::Str(s) if ty==Projection::Str=>json!(s.value()),
                    syn::Lit::Bool(b) if ty==Projection::Bool=>json!(b.value),
                    syn::Lit::Int(i) if ty.integer()=>{let n=i.base10_parse::<i128>().map_err(|_|"E_UNSUPPORTED: Rust match integer literal extent")?;
                        if !integer_value_fits(n,i.suffix(),ty){return Err("E_UNSUPPORTED: Rust match literal outside exact typed subject".into());}
                        if let Ok(v)=i64::try_from(n){json!(v)}else{json!(u64::try_from(n).map_err(|_|"E_UNSUPPORTED: Rust match numeric literal beyond represented JSON extent")?)}},
                    _=>return Err("E_UNSUPPORTED: Rust match literal outside exact typed subject".into()),
                };Ok(native_equal(subject,constant(expected)))
            },
            Pat::Or(or)=>{let mut items=vec![];for p in &or.cases{items.push(self.match_pattern(p,subject.clone(),ty,env,depth+1)?);}Ok(json!({"op":"or","items":items}))},
            _=>Err("E_UNSUPPORTED: original Rust match pattern requires additional binding semantics".into()),
        }
    }
    fn json_variant(&self,p:&syn::Path)->Option<(&'static str,Option<Projection>)>{
        let id=path(p);let(owner,variant)=id.rsplit_once("::")?;
        if owner!="serde_json::Value"&&(self.value_local_shadowed||!exact_import(&self.imports,owner,"serde_json::Value")){return None;}
        Some(match variant{"Array"=>("array",Some(Projection::JsonArray)),"Object"=>("object",Some(Projection::JsonObject)),"Bool"=>("boolean",Some(Projection::Bool)),"String"=>("string",Some(Projection::String)),"Null"=>("null",None),_=>return None})
    }
    fn match_json_value(&mut self,m:&syn::ExprMatch,env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
        if m.arms.is_empty()||!matches!(m.arms.last().unwrap().pat,Pat::Wild(_))||m.arms.iter().any(|a|a.guard.is_some()){return Err("E_UNSUPPORTED: Rust JSON match requires explicit unguarded exhaustive fallback".into());}
        let original=self.expr(&m.expr,env,depth+1)?;let name=self.fresh_native()?;let subject=variable(&name);
        let mut body=self.expr(&m.arms.last().unwrap().body,env,depth+1)?;
        for arm in m.arms[..m.arms.len()-1].iter().rev(){
            let (kind,branch)=match &arm.pat{
                Pat::TupleStruct(tuple) if tuple.elems.len()==1=>{
                    let (kind,ty)=self.json_variant(&tuple.path).ok_or("E_UNSUPPORTED: Rust JSON variant is not an exact original serde_json declaration")?;
                    let ty=ty.ok_or("E_UNSUPPORTED: original Rust JSON unit variant binding")?;
                    let Pat::Ident(id)=tuple.elems.first().unwrap()else{return Err("E_UNSUPPORTED: Rust JSON variant needs simple lexical binding".into());};
                    if id.mutability.is_some()||id.by_ref.is_some()||id.subpat.is_some(){return Err("E_UNSUPPORTED: mutable or explicitly borrowed Rust JSON variant binding".into());}
                    let local=self.fresh_native()?;let variable_name=id.ident.to_string();let mut branch_env=env.clone();branch_env.insert(variable_name.clone(),variable(&local));
                    let saved=self.types.clone();self.types.insert(variable_name,ty);let branch=self.expr(&arm.body,&branch_env,depth+1)?;self.types=saved;
                    (kind,native_let(&local,subject.clone(),branch))
                },
                Pat::Path(p)=>{let (kind,ty)=self.json_variant(&p.path).ok_or("E_UNSUPPORTED: original Rust JSON unit variant")?;if ty.is_some(){return Err("E_UNSUPPORTED: original Rust JSON variant missing binding".into());}(kind,self.expr(&arm.body,env,depth+1)?)},
                _=>return Err("E_UNSUPPORTED: Rust JSON match pattern outside admitted exact variant binding".into()),
            };
            body=native_choice(native_type(subject.clone(),kind),branch,body);
        }
        Ok(native_let(&name,original,body))
    }
    fn match_sum(&mut self,m:&syn::ExprMatch,ty:Projection,env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
        let expected=if ty.result_sum(){["Ok","Err"]}else{["Some","None"]};
        if m.arms.len()!=2||m.arms.iter().any(|a|a.guard.is_some()){return Err("E_UNSUPPORTED: original Rust sum match needs both exact unguarded variants".into());}
        let source=self.expr(&m.expr,env,depth+1)?;let name=self.fresh_native()?;let subject=variable(&name);let mut branches=BTreeMap::new();
        for arm in &m.arms{
            let (kind,bind)=match &arm.pat{
                Pat::TupleStruct(p)if p.elems.len()==1=>{let k=self.exact_variant(&p.path).ok_or("E_SCOPE: original Rust variant pattern not standard")?;let Pat::Ident(id)=p.elems.first().unwrap()else{return Err("E_UNSUPPORTED: Rust sum payload pattern".into());};if id.mutability.is_some()||id.by_ref.is_some()||id.subpat.is_some(){return Err("E_SCOPE: Rust sum payload binding requires immutable simple local".into());}(k,Some(id.ident.to_string()))},
                Pat::Path(p)=>{let k=self.exact_variant(&p.path).ok_or("E_SCOPE: Rust unit sum variant pattern")?;(k,None)},
                Pat::Ident(id)if id.ident=="None"&&id.mutability.is_none()&&id.by_ref.is_none()&&id.subpat.is_none()&&!env.contains_key("None")&&self.exact_variant(&syn::parse_str("None").unwrap())==Some("None")=>("None",None),
                _=>return Err("E_UNSUPPORTED: original Rust pattern outside exact sum variants".into())
            };
            if !expected.contains(&kind)||branches.contains_key(kind)||((kind=="None")!=bind.is_none()){return Err("E_SCOPE: incomplete or ambiguous Rust original sum pattern".into());}
            let branch=if let Some(local)=bind{let native=self.fresh_native()?;let mut next=env.clone();next.insert(local.clone(),variable(&native));let saved=self.types.clone();self.types.insert(local,if kind=="Err"{Projection::String}else{ty.payload().unwrap()});let value=self.expr(&arm.body,&next,depth+1)?;self.types=saved;native_let(&native,variant_payload(subject.clone(),kind),value)}else{self.expr(&arm.body,env,depth+1)?};
            branches.insert(kind,branch);
        }
        let yes=branches.remove(expected[0]).ok_or("E_SCOPE: missing original positive sum branch")?;let no=branches.remove(expected[1]).ok_or("E_SCOPE: missing original failure sum branch")?;
        Ok(native_let(&name,source,native_choice(native_equal(variant_tag(subject),constant(json!(expected[0]))),yes,no)))
    }
    fn match_value(&mut self,m:&syn::ExprMatch,env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
        let ty=self.expression_type(&m.expr).ok_or("E_UNSUPPORTED: Rust match requires an exact original source subject")?;
        if ty.result_sum()||ty.option_sum(){return self.match_sum(m,ty,env,depth);}
        if matches!(ty,Projection::Value|Projection::BorrowedValue){return self.match_json_value(m,env,depth);}
        if !matches!(ty,Projection::Str|Projection::Bool)&&!ty.integer(){return Err("E_UNSUPPORTED: original Rust match subject projection".into());}
        if m.arms.is_empty()||!matches!(m.arms.last().unwrap().pat,Pat::Wild(_))||m.arms.iter().any(|a|a.guard.is_some()){return Err("E_UNSUPPORTED: Rust match needs explicit unguarded exhaustive fallback".into());}
        let source=self.expr(&m.expr,env,depth+1)?;let name=self.fresh_native()?;let subject=variable(&name);
        let mut body=self.expr(&m.arms.last().unwrap().body,env,depth+1)?;
        for arm in m.arms[..m.arms.len()-1].iter().rev(){let condition=self.match_pattern(&arm.pat,subject.clone(),ty,env,depth+1)?;let branch=self.expr(&arm.body,env,depth+1)?;body=native_choice(condition,branch,body);}
        Ok(native_let(&name,source,body))
    }
    fn json(&mut self,tree:JsonTree,env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
        if depth>256{return Err("E_RESOURCE: native Rust constructor stack admission".into());}self.check()?;
        match tree{
            JsonTree::Null=>Ok(constant(Value::Null)),
            JsonTree::Record(fields)=>Ok(json!({"op":"record","fields":fields.into_iter().map(|(key,value)|Ok((key,self.json(value,env,depth+1)?))).collect::<Result<BTreeMap<_,_>,String>>()?})),
            JsonTree::Array(values)=>Ok(json!({"op":"array","items":values.into_iter().map(|v|self.json(v,env,depth+1)).collect::<Result<Vec<_>,_>>()?})),
            JsonTree::Expression(expression)=>self.expr(&expression,env,depth+1),
        }
    }
    fn expr(&mut self,node:&Expr,env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
        if depth>256{return Err("E_RESOURCE: native Rust expression stack admission".into());}self.check()?;
        let nested=depth+1;
        Ok(match node{
            Expr::Path(p) if p.qself.is_none()=>{
                let id=path(&p.path);
                if self.exact_variant(&p.path)==Some("None")&&self.output.is_some_and(Projection::option_sum)&&!env.contains_key(&id){native_variant("None",None)}
                else if id=="serde_json::Value::Null"||id.strip_suffix("::Null").is_some_and(|v|!self.value_local_shadowed&&exact_import(&self.imports,v,"serde_json::Value")){constant(Value::Null)}
                else{env.get(&id).cloned().ok_or_else(||format!("E_SCOPE: unbound Rust source value {id}"))?}
            },
            Expr::Lit(l)=>constant(match &l.lit{
                syn::Lit::Str(s)=>json!(s.value()),syn::Lit::Bool(b)=>json!(b.value),
                syn::Lit::Int(i)=>if let Ok(v)=i.base10_parse::<i64>(){json!(v)}else{json!(i.base10_parse::<u64>().map_err(|_|"E_UNSUPPORTED: Rust integer beyond JSON projection")?)},
                _=>return Err("E_UNSUPPORTED: Rust literal has no exact admitted JSON projection".into()),
            }),
            Expr::Paren(p)=>self.expr(&p.expr,env,nested)?,Expr::Group(p)=>self.expr(&p.expr,env,nested)?,
            Expr::Unary(u) if matches!(u.op,syn::UnOp::Not(_))&&self.expression_type(&u.expr)==Some(Projection::Bool)=>json!({"op":"not","value":self.expr(&u.expr,env,nested)?}),
            Expr::Unary(u) if matches!(u.op,syn::UnOp::Neg(_))=>{
                let (number,suffix)=integer_literal_number(node).ok_or("E_UNSUPPORTED: Rust signed negative nonliteral requires exact overflow semantics")?;
                if !suffix.is_empty()&&!Projection::from_suffix(suffix).is_some_and(|ty|matches!(ty,Projection::I32|Projection::I64)&&integer_literal_fits(node,ty)){return Err("E_UNSUPPORTED: Rust negative literal is outside its original signed type".into());}
                let value=i64::try_from(number).map_err(|_|"E_UNSUPPORTED: Rust signed literal beyond represented JSON extent")?;
                constant(json!(value))
            },
            Expr::Reference(r) if r.mutability.is_none()=>self.expr(&r.expr,env,nested)?,
            Expr::Array(a)=>json!({"op":"array","items":a.elems.iter().map(|v|self.expr(v,env,nested)).collect::<Result<Vec<_>,_>>()?}),
            Expr::Macro(m) if self.format_macro(&m.mac.path)=>self.format_value(&m.mac,env,nested)?,
            Expr::Macro(m) if self.json_macro(&m.mac.path)=>self.json(syn::parse2::<JsonTree>(m.mac.tokens.clone()).map_err(|e|format!("E_UNSUPPORTED: exact Rust JSON constructor syntax: {e}"))?,env,nested)?,
            Expr::MethodCall(m) if m.method=="clone"&&m.args.is_empty()&&m.turbofish.is_none()=>self.expr(&m.receiver,env,nested)?,
            Expr::MethodCall(m)=>self.method_value(m,env,nested)?,
            Expr::Tuple(t) if self.expression_type(node)==Some(Projection::VectorJsonPair)=>json!({"op":"array","items":t.elems.iter().map(|v|self.expr(v,env,nested)).collect::<Result<Vec<_>,_>>()?}),
            Expr::Index(index) if self.expression_type(&index.expr)==Some(Projection::OrderedSetMap)=>{
                if !matches!(self.expression_type(&index.index),Some(Projection::Str|Projection::String)){return Err("E_TYPE: original Rust ordered map key projection".into());}
                let name=self.fresh_native()?;let key_name=self.fresh_native()?;let map=variable(&name);let key=variable(&key_name);let original=self.expr(&index.expr,env,nested)?;let key_value=self.expr(&index.index,env,nested)?;
                native_let(&name,original,native_let(&key_name,key_value,json!({"op":"assert","condition":{"op":"compare","operator":"in","args":[key.clone(),{"op":"keys","value":map.clone()}]},"value":native_at(map,key),"code":"RUST_DECLARED_MAP_INDEX_PANIC: original ordered map key absent"})))
            },
            Expr::Index(index) if self.json_value_receiver(&index.expr)=>{
                let option=self.json_lookup_option(&index.expr,&index.index,env,nested)?;let pair=self.fresh_native()?;let value=variable(&pair);
                native_let(&pair,option.program,native_choice(option_present(value.clone()),option_value(value),constant(Value::Null)))
            },
            Expr::Match(m)=>self.match_value(m,env,nested)?,

            Expr::Call(call)=>{
                let Expr::Path(callee)=call.func.as_ref()else{return Err("E_UNSUPPORTED: dynamic Rust callable".into());};
                let id=path(&callee.path);
                if let Some(kind)=self.exact_variant(&callee.path){
                    if call.args.len()!=1||env.contains_key(&id){return Err("E_UNSUPPORTED: original Rust variant construction arity or shadowing".into());}
                    let output=self.output.ok_or("E_UNSUPPORTED: Rust sum constructor outside qualified original return")?;
                    let arg=&call.args[0];
                    let value=match kind{"Err" if output.result_sum()=>self.error_string(arg,env,nested)?,
                       "Ok" if output.result_sum()=>{if self.expression_type(arg)!=output.payload()&&!(output.payload().is_some_and(|ty|ty.integer()&&integer_literal_fits(arg,ty))){return Err("E_UNSUPPORTED: Rust Ok payload does not match exact declared return type".into());}self.expr(arg,env,nested)?},
                       "Some" if output.option_sum()=>{if self.expression_type(arg)!=output.payload()&&!(output.payload().is_some_and(|ty|ty.integer()&&integer_literal_fits(arg,ty))){return Err("E_UNSUPPORTED: Rust Some payload does not match exact declared return type".into());}self.expr(arg,env,nested)?},
                       _=>return Err("E_UNSUPPORTED: Rust original variant does not match declared result kind".into())};
                    return Ok(native_variant(kind,Some(value)));
                }
                if callee.qself.is_some()||callee.path.segments.len()!=1||!callee.path.segments[0].arguments.is_empty()||env.contains_key(&id){return Err("E_SCOPE: Rust callable is not a direct owned function".into());}
                if self.ambiguous.contains(&id){return Err("E_SCOPE: ambiguous reached Rust callable declarations".into());}
                let f=*self.functions.get(&id).ok_or_else(||format!("E_DEPENDENCY: unresolved Rust source callable {id}"))?;
                if self.signature(f)?.len()!=call.args.len(){return Err("E_TYPE: owned Rust callable arity".into());}
                self.pending.insert(id.clone());json!({"op":"call","name":id,"args":call.args.iter().map(|a|self.expr(a,env,nested)).collect::<Result<Vec<_>,_>>()?})
            },
            Expr::Block(b)=>self.block(&b.block,env,nested)?,
            Expr::If(i)=>{let other=i.else_branch.as_ref().ok_or("E_UNSUPPORTED: Rust value conditional without else")?;
                json!({"op":"if","condition":self.expr(&i.cond,env,nested)?,"then":self.block(&i.then_branch,env,nested)?,"else":self.expr(&other.1,env,nested)?})},
            Expr::Binary(b)=>{
                let left=self.expr(&b.left,env,nested)?;let right=self.expr(&b.right,env,nested)?;
                match b.op{
                    syn::BinOp::Eq(_)|syn::BinOp::Ne(_)=>{let equal=json!({"op":"compare","operator":"in","args":[left,{"op":"array","items":[right]}]});
                        if matches!(b.op,syn::BinOp::Ne(_)){json!({"op":"not","value":equal})}else{equal}},
                    syn::BinOp::And(_)=>json!({"op":"and","items":[left,right]}),syn::BinOp::Or(_)=>json!({"op":"or","items":[left,right]}),
                    syn::BinOp::Lt(_)|syn::BinOp::Le(_)|syn::BinOp::Gt(_)|syn::BinOp::Ge(_)=>{
                        self.exact_ordering_domain(&b.left,&b.right).ok_or("E_UNSUPPORTED: Rust ordered comparison requires same exact original integer type or representable literal")?;
                        let operator=match b.op{syn::BinOp::Lt(_)=>"lt",syn::BinOp::Le(_)=>"le",syn::BinOp::Gt(_)=>"gt",_=>"ge"};
                        json!({"op":"compare","operator":operator,"numeric":"exact-real","args":[left,right]})
                    },
                    _=>return Err("E_UNSUPPORTED: Rust numeric/bitwise operator requires exact type and overflow semantics".into()),
                }
            },
            _=>return Err("E_UNSUPPORTED: Rust source expression outside admitted pure JSON value constructors".into()),
        })
    }
    fn block(&mut self,block:&syn::Block,incoming:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{if self.output==Some(Projection::ResultVectorJsonPair)&&block.stmts.iter().any(|s|matches!(s,Stmt::Expr(Expr::While(_),_))){return owned_state::compile(self,block,incoming,depth);}if self.output==Some(Projection::ResultOrderedSetMap)&&block.stmts.first().is_some_and(|s|matches!(s,Stmt::Local(l)if matches!(&l.pat,Pat::Ident(id)if id.mutability.is_some()))){return local_state::compile(self,block,incoming,depth);}self.block_statements(&block.stmts,incoming,depth)}
    fn block_statements(&mut self,statements:&[Stmt],incoming:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
        if depth>256{return Err("E_RESOURCE: native Rust block stack admission".into());}self.check()?;
        let original_types=self.types.clone();let mut env=incoming.clone();let mut bindings=Vec::new();let mut result=None;
        for (index,statement) in statements.iter().enumerate(){self.check()?;
            match statement{
                Stmt::Local(local)=>{
                    let (id,explicit)=match &local.pat{Pat::Ident(id)=>(id,None),Pat::Type(typed)=>{let Pat::Ident(id)=typed.pat.as_ref()else{return Err("E_UNSUPPORTED: Rust typed local binding pattern".into());};(id,Some(self.known_projection(&typed.ty).ok_or("E_UNSUPPORTED: original Rust local type projection")?))},_=>return Err("E_UNSUPPORTED: Rust local binding pattern".into())};
                    if id.mutability.is_some()||id.by_ref.is_some()||id.subpat.is_some(){return Err("E_SCOPE: mutable or borrowed local Rust binding".into());}
                    let init=local.init.as_ref().filter(|i|i.diverge.is_none()).ok_or("E_UNSUPPORTED: Rust local initializer")?;
                    if let Expr::Try(t)=&*init.expr{
                        let (tagged,payload,success,failure)=self.try_value(&t.expr,&env,depth+1)?;
                        if explicit.is_some_and(|ty|ty!=payload){return Err("E_UNSUPPORTED: Rust ? payload does not match declared local projection".into());}
                        let sum_name=self.fresh_native()?;let sum=variable(&sum_name);let local=self.fresh_native()?;
                        let name=id.ident.to_string();self.types.insert(name.clone(),payload);
                        let mut next=env.clone();next.insert(name,variable(&local));
                        let continuation=self.block_statements(&statements[index+1..],&next,depth+1)?;
                        let returned=native_variant(failure,(failure=="Err").then(||variant_payload(sum.clone(),failure)));
                        result=Some(native_let(&sum_name,tagged,native_choice(native_equal(variant_tag(sum.clone()),constant(json!(success))),native_let(&local,variant_payload(sum,success),continuation),returned)));break;
                    }
                    let inferred=self.expression_type(&init.expr);
                    if let Some(ty)=explicit{if ty.integer(){if inferred!=Some(ty)&&!integer_literal_fits(&init.expr,ty){return Err("E_UNSUPPORTED: Rust typed local integer initializer has no matching source projection".into());}}else if inferred!=Some(ty){return Err("E_UNSUPPORTED: Rust typed local initializer has no matching source projection".into());}}
                    let value=self.expr(&init.expr,&env,depth+1)?;
                    self.serial=self.serial.checked_add(1).ok_or("E_RESOURCE: Rust local identity")?;let native=format!("rust-local:{}",self.serial);
                    let name=id.ident.to_string();self.types.remove(&name);if let Some(ty)=explicit.or(inferred){self.types.insert(name.clone(),ty);}
                    env.insert(name,variable(&native));bindings.push(json!({"name":native,"value":value}));
                },
                Stmt::Expr(Expr::If(branch),_) if index+1<statements.len()&&branch.else_branch.is_none()&&branch.then_branch.stmts.last().is_some_and(|s|matches!(s,Stmt::Expr(Expr::Return(_),_)))=>{
                    // Only an explicitly terminating branch may bypass the
                    // remaining original statements. Fallthrough gets an
                    // independent lexical continuation; no implicit control
                    // flow or side effect is guessed.
                    let condition=self.expr(&branch.cond,&env,depth+1)?;
                    let returned=self.block(&branch.then_branch,&env,depth+1)?;
                    let continuation=self.block_statements(&statements[index+1..],&env,depth+1)?;
                    result=Some(native_choice(condition,returned,continuation));break;
                },
                Stmt::Expr(Expr::Return(r),_) if index+1==statements.len()=>result=Some(self.expr(r.expr.as_deref().ok_or("E_TYPE: Rust JSON return missing value")?,&env,depth+1)?),
                Stmt::Expr(value,None) if index+1==statements.len()=>result=Some(self.expr(value,&env,depth+1)?),
                _=>return Err("E_UNSUPPORTED: Rust statement requires mutation, effects, or additional control flow semantics".into()),
            }
        }
        let body=result.ok_or("E_TYPE: Rust JSON constructor has no tail value")?;
        self.types=original_types;
        // Nest lets rather than depending on simultaneous binding semantics.
        Ok(bindings.into_iter().rev().fold(body,|body,binding|json!({"op":"let","bindings":[binding],"body":body})))
    }
}

/// A sum's returned representation is not an arbitrary JSON object. Prove
/// every admitted terminal return path is an exact variant constructor or
/// a source-typed owned call, preserving immutable lexical aliases.
fn tagged_terminal(node:&Value,kind:Projection,env:&BTreeMap<String,bool>,returns:&BTreeMap<String,Projection>,depth:usize)->bool{
 if depth>256{return false;}match node["op"].as_str(){
  Some("record")=>{let Some(fields)=node["fields"].as_object()else{return false;};let tag=&node["fields"]["variant"];if tag["op"]!="const"{return false;}match tag["value"].as_str(){Some("Ok")if kind.result_sum()=>fields.len()==2&&fields.contains_key("value"),Some("Err")if kind.result_sum()=>fields.len()==2&&fields.contains_key("error"),Some("Some")if kind.option_sum()=>fields.len()==2&&fields.contains_key("value"),Some("None")if kind.option_sum()=>fields.len()==1,_=>false}},
  Some("if")=>tagged_terminal(&node["then"],kind,env,returns,depth+1)&&tagged_terminal(&node["else"],kind,env,returns,depth+1),
  Some("assert")=>tagged_terminal(&node["value"],kind,env,returns,depth+1),
  Some("let")=>{let mut nested=env.clone();for binding in node["bindings"].as_array().into_iter().flatten(){let Some(name)=binding["name"].as_str()else{return false;};let tag=tagged_terminal(&binding["value"],kind,&nested,returns,depth+1);nested.insert(name.into(),tag);}tagged_terminal(&node["body"],kind,&nested,returns,depth+1)},
  Some("var")=>env.get(node["name"].as_str().unwrap_or("")).copied().unwrap_or(false),
  Some("call")=>returns.get(node["name"].as_str().unwrap_or(""))==Some(&kind),
  _=>false
 }
}
fn source_compiler<'a>(file:&'a syn::File,cancel:&'a AtomicBool)->Result<Compiler<'a>,String>{
    let mut imports=BTreeMap::new();let mut functions=BTreeMap::new();let mut ambiguous=BTreeSet::new();let mut json_local_shadowed=false;let mut format_local_shadowed=false;let mut glob_imported=false;let mut value_local_shadowed=false;let mut boolean_local_shadowed=false;let mut numeric_local_shadowed=BTreeSet::new();let mut variant_local_shadowed=BTreeSet::new();
    for item in &file.items{
        let owned=match item{Item::Type(x)=>Some(&x.ident),Item::Struct(x)=>Some(&x.ident),Item::Enum(x)=>Some(&x.ident),Item::Const(x)=>Some(&x.ident),Item::Static(x)=>Some(&x.ident),Item::Mod(x)=>Some(&x.ident),Item::Fn(x)=>Some(&x.sig.ident),_=>None};
        if let Some(id)=owned{if ["Result","Option","Ok","Err","Some","None","String","BTreeMap","BTreeSet","Vec","std","core","TryFrom"].contains(&id.to_string().as_str()){variant_local_shadowed.insert(id.to_string());}if Projection::from_suffix(&id.to_string()).is_some(){numeric_local_shadowed.insert(id.to_string());}}
        match item{
        Item::Use(u)=>{glob_imported|=use_has_glob(&u.tree);uses(&u.tree,"",&mut imports);},
        Item::Fn(f)=>{if functions.insert(f.sig.ident.to_string(),f).is_some(){ambiguous.insert(f.sig.ident.to_string());}},
        Item::Macro(m) if m.ident.as_ref().is_some_and(|id|id=="json")=>json_local_shadowed=true,
        Item::Macro(m) if m.ident.as_ref().is_some_and(|id|id=="format")=>format_local_shadowed=true,
        Item::Type(t) if t.ident=="Value"=>value_local_shadowed=true,Item::Struct(t) if t.ident=="Value"=>value_local_shadowed=true,Item::Enum(t) if t.ident=="Value"=>value_local_shadowed=true,
        Item::Type(t) if t.ident=="bool"=>boolean_local_shadowed=true,Item::Struct(t) if t.ident=="bool"=>boolean_local_shadowed=true,Item::Enum(t) if t.ident=="bool"=>boolean_local_shadowed=true,
        Item::Mod(m) if m.ident=="serde_json"=>return Err("E_SCOPE: local module shadows Rust JSON source ownership".into()),
        Item::Type(t) if Projection::from_suffix(&t.ident.to_string()).is_some()=>{numeric_local_shadowed.insert(t.ident.to_string());},
        Item::Struct(t) if Projection::from_suffix(&t.ident.to_string()).is_some()=>{numeric_local_shadowed.insert(t.ident.to_string());},
        Item::Enum(t) if Projection::from_suffix(&t.ident.to_string()).is_some()=>{numeric_local_shadowed.insert(t.ident.to_string());},
        _=>{}
    }}
    if imports.contains_key("serde_json")&&!exact_import(&imports,"serde_json","serde_json"){return Err("E_SCOPE: aliased serde_json module requires independent source linkage".into());}
    Ok(Compiler{imports,functions,pending:BTreeSet::new(),ambiguous,try_from_local_shadowed:super::rust_primitive_conversion::locally_shadowed(file),json_local_shadowed,format_local_shadowed,glob_imported,value_local_shadowed,boolean_local_shadowed,numeric_local_shadowed,variant_local_shadowed,types:BTreeMap::new(),output:None,state_proofs:vec![],serial:0,cancel})
 }
fn original_value_declaration(compiler:&Compiler<'_>,function:&ItemFn)->Option<Value>{
    let names=compiler.signature(function).ok()?;let typed=compiler.parameter_types(function);if names.len()!=typed.len(){return None;}
    let parameters=typed.iter().map(|(name,ty)|(name.clone(),json!(format!("{ty:?}")))).collect::<serde_json::Map<_,_>>();
    let profile=json!({"parameters":parameters,"usizeBits":usize::BITS});
    let input=super::source_projection::rust(&profile).ok()?;
    let output=match compiler.return_projection(function).ok()?{"boolean"=>json!({"kind":"boolean"}),"json"=>json!({"kind":"any"}),v if v.starts_with("result-")||v.starts_with("option-")=>json!({"kind":"any"}),v=>primitive_return_shape(v)?};
    Some(json!({"schema":"asterion.control.rust-declared-value-signature/1","parameters":profile["parameters"],"inputProjection":input,"returnProjection":{"shape":output},"originalDeclarationAuthority":"exact native Rust syntax; compiler-dependent behavior not established"}))
}
pub(super) fn declaration_profiles(parsed:&syn::File,cancel:&AtomicBool)->Result<BTreeMap<String,Value>,String>{
    let compiler=match source_compiler(parsed,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(_)=>return Ok(BTreeMap::new())};let mut result=BTreeMap::new();
    for(name,function)in &compiler.functions{compiler.check()?;if compiler.ambiguous.contains(name){continue;}if let Some(profile)=original_value_declaration(&compiler,function){result.insert(name.clone(),profile);}}
    Ok(result)
}
pub(crate) fn import(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let source=required(q,"source")?.as_str().ok_or("E_TYPE: exact original Rust source")?;let entry=nonempty(q,"entry")?;
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let admitted=crate::reasoning::source::admit_rust_source(source,memory,cancel)?;
    let file=syn::parse_file(source).map_err(|e|format!("E_SOURCE: native Rust syntax: {e}"))?;
    let mut compiler=source_compiler(&file,cancel)?;
    if compiler.ambiguous.contains(&entry){return Err("E_SCOPE: ambiguous Rust entry declaration or cfg definitions".into());}
    let root=*compiler.functions.get(&entry).ok_or("E_SOURCE: original named Rust function absent")?;
    let parameters=compiler.signature(root)?;let return_projection=compiler.return_projection(root)?;let declaration=original_value_declaration(&compiler,root);let env=parameters.iter().map(|n|(n.clone(),input(n))).collect::<BTreeMap<_,_>>();
    let sum_returns=compiler.functions.iter().filter_map(|(name,f)|compiler.sum_return_type(f).map(|p|(name.clone(),p))).collect::<BTreeMap<_,_>>();
    compiler.types=compiler.parameter_types(root);compiler.output=compiler.sum_return_type(root);let body=compiler.block(&root.block,&env,0)?;
    if let Some(kind)=compiler.output{if !tagged_terminal(&body,kind,&BTreeMap::new(),&sum_returns,0){return Err("E_TYPE: original Rust sum return lacks exact variant control-flow representation".into());}}let mut functions=BTreeMap::new();
    while let Some(name)=compiler.pending.pop_first(){compiler.check()?;if functions.contains_key(&name){continue;}
        let f=*compiler.functions.get(&name).ok_or("E_DEPENDENCY: owned Rust function missing")?;
        let parameters=compiler.signature(f)?;let env=parameters.iter().map(|n|(n.clone(),variable(n))).collect::<BTreeMap<_,_>>();
        compiler.types=compiler.parameter_types(f);compiler.output=compiler.sum_return_type(f);let body=compiler.block(&f.block,&env,0)?;
        if let Some(kind)=compiler.output{if !tagged_terminal(&body,kind,&BTreeMap::new(),&sum_returns,0){return Err("E_TYPE: original Rust owned sum return lacks exact variant representation".into());}}functions.insert(name,json!({"parameters":parameters,"body":body}));
    }
    // The single-module linker also knows exactly which declared functions
    // it reached. Preserve that native observation just as the repository
    // linker does, rather than losing all symbol ownership for local calls.
    let sha=raw_digest(source);let names=std::iter::once(entry.as_str()).chain(functions.keys().map(String::as_str)).collect::<BTreeSet<_>>();
    let symbols=names.into_iter().map(|name|{
        compiler.check()?;let function=compiler.functions.get(name).ok_or("E_INVARIANT: reached owned Rust symbol")?;
        let span=function.span().byte_range();if source.get(span.clone()).is_none(){return Err("E_SOURCE: reached Rust definition outside exact source bytes".into());}
        Ok(json!({"path":q["sourcePath"],"sourceSha256":sha,"symbol":name,"qualifiedSymbol":name,
            "definitionStartByte":span.start,"definitionEndByte":span.end,"scope":"native single-module owned function"}))
    }).collect::<Result<Vec<_>,String>>()?;
    let compiled=program(body,&functions);if admitted.saturating_add(super::resident_bytes(&compiled)?.saturating_mul(4)).saturating_add(super::resident_bytes(&json!(symbols))?.saturating_mul(2))>memory{return Err("E_RESOURCE: native Rust semantic projection memory admission".into());}analysis::pure_closed(&compiled)?;
    let span=root.block.span().byte_range();let original_body=source.get(span.clone()).ok_or("E_SOURCE: Rust original body outside exact source bytes")?;
    Ok(json!({"state":"imported","schema":"asterion.control.rust-source-semantics/1","program":compiled,"resolvedSymbols":symbols,"binding":{
        "schema":"asterion.control.rust-source-binding/1","sourcePath":q["sourcePath"],"sourceSha256":sha,"entry":entry,"parameters":parameters,"returnProjection":return_projection,
        "bodyStartByte":span.start,"bodyEndByte":span.end,"originalBody":original_body,"programDigest":digest("control.engineering.source",&compiled)?,
        "originalDeclaredValueSignature":declaration,"inputProjection":declaration.as_ref().map(|d|d["inputProjection"].clone()),"originalStateControlProofs":compiler.state_proofs,
        "profile":"pure Rust boolean, JSON, explicitly tagged Result/Option value functions with owned calls, immutable bindings and exact source control flow","resultOptionOutputRepresentation":"record with exact variant and value or error payload; no ambient exception or source host execution"},
        "semantics":analysis::analyze_program(&compiled,None)?,"parserAuthority":"native syn syntax from exact source bytes; Rust compiler/type-checker not invoked",
        "ambientModuleCodeExecuted":false,"generalRustEngineeringQualified":false,"publicationAuthorized":false}))
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Projection{Value,BorrowedValue,Str,String,Bool,I64,U64,I32,U32,Usize,JsonArray,JsonObject,ValueSlice,ValueVector,LocalVector,VectorJsonPair,StringSet,OrderedSetMap,ResultJson,ResultBool,ResultStr,ResultString,ResultI64,ResultOrderedSetMap,ResultVectorJsonPair,OptionJson,OptionBool,OptionStr,OptionString,OptionI64}
fn direct_primitive_return(ty:Projection)->Option<&'static str>{Some(match ty{Projection::I64=>"integer-i64",Projection::I32=>"integer-i32",Projection::U64=>"integer-u64",Projection::U32=>"integer-u32",Projection::Usize=>"integer-usize",Projection::String=>"owned-string",Projection::Str=>"borrowed-string",_=>return None})}
fn primitive_return_type(name:&str)->Option<Projection>{Some(match name{"integer-i64"=>Projection::I64,"integer-i32"=>Projection::I32,"integer-u64"=>Projection::U64,"integer-u32"=>Projection::U32,"integer-usize"=>Projection::Usize,"owned-string"=>Projection::String,"borrowed-string"=>Projection::Str,_=>return None})}
fn primitive_return_shape(name:&str)->Option<Value>{Some(match primitive_return_type(name)?{Projection::I64=>json!({"kind":"integer"}),Projection::I32=>json!({"kind":"integer","minimum":i32::MIN,"maximum":i32::MAX}),Projection::U64=>json!({"kind":"unsignedInteger"}),Projection::U32=>json!({"kind":"unsignedInteger","maximum":u32::MAX}),Projection::Usize=>if usize::BITS==32{json!({"kind":"unsignedInteger","maximum":u32::MAX})}else{json!({"kind":"unsignedInteger"})},Projection::Str|Projection::String=>json!({"kind":"string"}),_=>return None})}

impl Projection{
    fn result_sum(self)->bool{matches!(self,Self::ResultJson|Self::ResultBool|Self::ResultStr|Self::ResultString|Self::ResultI64|Self::ResultOrderedSetMap|Self::ResultVectorJsonPair)}
    fn option_sum(self)->bool{matches!(self,Self::OptionJson|Self::OptionBool|Self::OptionStr|Self::OptionString|Self::OptionI64)}
    fn payload(self)->Option<Self>{match self{Self::ResultJson|Self::OptionJson=>Some(Self::Value),Self::ResultBool|Self::OptionBool=>Some(Self::Bool),Self::ResultStr|Self::OptionStr=>Some(Self::Str),Self::ResultString|Self::OptionString=>Some(Self::String),Self::ResultI64|Self::OptionI64=>Some(Self::I64),Self::ResultOrderedSetMap=>Some(Self::OrderedSetMap),Self::ResultVectorJsonPair=>Some(Self::VectorJsonPair),_=>None}}
    fn integer(self)->bool{matches!(self,Self::I64|Self::U64|Self::I32|Self::U32|Self::Usize)}
    fn from_suffix(name:&str)->Option<Self>{Some(match name{"i64"=>Self::I64,"u64"=>Self::U64,"i32"=>Self::I32,"u32"=>Self::U32,"usize"=>Self::Usize,_=>return None})}
}
fn integer_literal_number(node:&Expr)->Option<(i128,&str)>{
    match node{
        Expr::Lit(l)=>if let syn::Lit::Int(i)=&l.lit{Some((i.base10_parse::<i128>().ok()?,i.suffix()))}else{None},
        Expr::Unary(u) if matches!(u.op,syn::UnOp::Neg(_))=>{let (n,suffix)=integer_literal_number(&u.expr)?;Some((n.checked_neg()?,suffix))},
        Expr::Paren(p)=>integer_literal_number(&p.expr),Expr::Group(p)=>integer_literal_number(&p.expr),_=>None,
    }
}
fn integer_literal_fits(node:&Expr,ty:Projection)->bool{
    let Some((n,suffix))=integer_literal_number(node)else{return false;};integer_value_fits(n,suffix,ty)
}
fn integer_value_fits(n:i128,suffix:&str,ty:Projection)->bool{
    if !suffix.is_empty()&&Projection::from_suffix(suffix)!=Some(ty){return false;}
    match ty{Projection::I64=>i64::try_from(n).is_ok(),Projection::U64=>u64::try_from(n).is_ok(),Projection::I32=>i32::try_from(n).is_ok(),Projection::U32=>u32::try_from(n).is_ok(),Projection::Usize=>usize::try_from(n).is_ok(),_=>false}
}
fn projection(ty:&Type,imports:&BTreeMap<String,BTreeSet<String>>)->Result<Projection,String>{
    if let Type::Path(p)=ty{let name=path(&p.path);if name=="std::vec::Vec"||name=="Vec"&&(!imports.contains_key("Vec")||exact_import(imports,"Vec","std::vec::Vec")){
        if let Some(last)=p.path.segments.last(){if let syn::PathArguments::AngleBracketed(a)=&last.arguments{if a.args.len()==1{if let Some(syn::GenericArgument::Type(Type::Path(v)))=a.args.first(){let n=path(&v.path);if n=="serde_json::Value"||exact_import(imports,&n,"serde_json::Value"){return Ok(Projection::ValueVector);}}}}}
    }}
    if let Type::Reference(r)=ty{if r.mutability.is_none(){if let Type::Slice(s)=r.elem.as_ref(){if let Type::Path(p)=s.elem.as_ref(){let name=path(&p.path);if name=="serde_json::Value"||exact_import(imports,&name,"serde_json::Value"){return Ok(Projection::ValueSlice);}}return Err("E_UNSUPPORTED: Rust borrowed slice exact JSON element projection".into());}}}
    let (p,borrowed)=match ty{Type::Path(p)=>(p,false),Type::Reference(r) if r.mutability.is_none()=>match r.elem.as_ref(){Type::Path(p)=>(p,true),_=>return Err("E_UNSUPPORTED: Rust borrowed parameter type".into())},_=>return Err("E_UNSUPPORTED: Rust parameter type for source reconstruction".into())};
    let name=path(&p.path);
    if name=="serde_json::Value"||exact_import(imports,&name,"serde_json::Value"){return Ok(if borrowed{Projection::BorrowedValue}else{Projection::Value});}
    Ok(match (name.as_str(),borrowed){("str",true)=>Projection::Str,("String"|"std::string::String",false)=>Projection::String,("bool",false)=>Projection::Bool,
        ("i64",false)=>Projection::I64,("u64",false)=>Projection::U64,("i32",false)=>Projection::I32,("u32",false)=>Projection::U32,("usize",false)=>Projection::Usize,
        _=>return Err("E_UNSUPPORTED: Rust signature type has no exact source reconstruction profile".into()),})
}
fn rust_literal(value:&Value)->Result<String,String>{
    Ok(match value{Value::Null=>"null".into(),Value::Bool(b)=>b.to_string(),Value::Number(n) if n.is_i64()||n.is_u64()=>n.to_string(),
        Value::String(s)=>format!("{s:?}"),Value::Array(a)=>format!("[{}]",a.iter().map(rust_literal).collect::<Result<Vec<_>,_>>()?.join(", ")),
        Value::Object(o)=>format!("{{{}}}",o.iter().map(|(k,v)|Ok(format!("{k:?}: {}",rust_literal(v)?))).collect::<Result<Vec<_>,String>>()?.join(", ")),
        _=>return Err("E_UNSUPPORTED: Rust floating-point reconstruction requires an admitted numeric profile".into())})
}
#[derive(Clone)]
struct Emitter{parameters:BTreeMap<String,Projection>,functions:BTreeMap<String,Vec<Projection>>,call_names:BTreeMap<String,String>,
    lexical:BTreeMap<String,(String,Projection)>,next_local:usize}
impl Emitter{
    fn original_input<'a>(&self,node:&'a Value)->Result<(&'a str,Projection),String>{
        let name=node["path"].as_str().and_then(|v|v.strip_prefix('/')).filter(|v|!v.contains('/')&&!v.contains('~')).ok_or("E_SCOPE: Rust native input must name an exact original parameter")?;
        let ty=*self.parameters.get(name).ok_or("E_SCOPE: Rust reconstructed input not in original signature")?;Ok((name,ty))
    }
    fn lexical_value(&self,node:&Value)->Result<(&str,Projection),String>{
        let id=nonempty(node,"name")?;
        self.lexical.get(&id).map(|(name,ty)|(name.as_str(),*ty)).ok_or_else(||"E_SCOPE: reconstructed Rust lexical identity is outside its original scope".into())
    }
    fn local_projection(&self,node:&Value)->Projection{
        match node["op"].as_str(){
            Some("input")=>self.original_input(node).map(|(_,ty)|match ty{Projection::BorrowedValue=>Projection::Value,other=>other}).unwrap_or(Projection::Value),
            Some("var")=>self.lexical_value(node).map(|(_,ty)|ty).unwrap_or(Projection::Value),
            Some("const") if node["value"].is_boolean()=>Projection::Bool,
            Some("const") if node["value"].is_string()=>Projection::Str,
            Some("compare"|"and"|"or")=>Projection::Bool,
            _=>Projection::Value,
        }
    }
    fn local_name(&mut self)->Result<String,String>{
        loop{
            let name=format!("__asterion_local_{}",self.next_local);
            self.next_local=self.next_local.checked_add(1).ok_or("E_RESOURCE: Rust reconstruction lexical identity counter")?;
            if !self.parameters.contains_key(&name)&&!self.functions.contains_key(&name)&&!self.call_names.values().any(|path|path==&name){return Ok(name);}
        }
    }
    fn let_value(&self,node:&Value,depth:usize)->Result<String,String>{
        let bindings=node["bindings"].as_array().ok_or("E_TYPE: Rust lexical reconstruction bindings")?;
        let mut scope=self.clone();let mut statements=Vec::new();
        for binding in bindings{
            let id=nonempty(binding,"name")?;let value=required(binding,"value")?;
            let ty=scope.local_projection(value);
            let expression=scope.argument(value,ty,depth+1)?;
            let name=scope.local_name()?;
            statements.push(format!("let {name} = {expression};"));
            // WP09 bindings are sequential. The next expression sees exactly
            // the new lexical identity; earlier shadowed names are not reused.
            scope.lexical.insert(id,(name,ty));
        }
        let result=scope.value(&node["body"],depth+1)?;
        Ok(format!("{{ {} {result} }}",statements.join(" ")))
    }
    fn value(&self,node:&Value,depth:usize)->Result<String,String>{
        if depth>256{return Err("E_RESOURCE: Rust reconstruction stack admission".into());}
        Ok(match node["op"].as_str().unwrap_or(""){
            "const"=>format!("::serde_json::json!({})",rust_literal(&node["value"]) ?),
            "input"=>{let (name,_)=self.original_input(node)?;format!("::serde_json::json!({name})")},
            "var"=>{let (name,ty)=self.lexical_value(node)?;if ty==Projection::Value{format!("{name}.clone()")}else{format!("::serde_json::json!({name})")}},
            "let"=>self.let_value(node,depth+1)?,
            "record"=>format!("::serde_json::json!({{{}}})",node["fields"].as_object().ok_or("E_TYPE: Rust record reconstruction")?.iter().map(|(k,v)|Ok(format!("{k:?}: {}",self.value(v,depth+1)?))).collect::<Result<Vec<_>,String>>()?.join(", ")),
            "array"=>format!("::serde_json::json!([{}])",node["items"].as_array().ok_or("E_TYPE: Rust array reconstruction")?.iter().map(|v|self.value(v,depth+1)).collect::<Result<Vec<_>,_>>()?.join(", ")),
            "if"=>format!("(if {} {{ {} }} else {{ {} }})",self.boolean(&node["condition"],depth+1)?,self.value(&node["then"],depth+1)?,self.value(&node["else"],depth+1)?),
            "call"=>{
                let f=nonempty(node,"name")?;let types=self.functions.get(&f).ok_or("E_DEPENDENCY: reconstructed Rust callable not owned by exact original source")?;
                let args=node["args"].as_array().filter(|v|v.len()==types.len()).ok_or("E_TYPE: Rust reconstruction arity")?;
                format!("{}({})",self.call_names.get(&f).unwrap_or(&f),args.iter().zip(types).map(|(arg,ty)|self.argument(arg,*ty,depth+1)).collect::<Result<Vec<_>,_>>()?.join(", "))
            },
            "compare"|"and"|"or"=>format!("::serde_json::json!({})",self.boolean(node,depth+1)?),
            _=>return Err("E_UNSUPPORTED: Rust candidate requires additional type-aware source reconstruction".into()),
        })
    }
    fn boolean(&self,node:&Value,depth:usize)->Result<String,String>{
        if depth>256{return Err("E_RESOURCE: Rust boolean reconstruction stack admission".into());}
        Ok(match node["op"].as_str().unwrap_or(""){
            "const"=>node["value"].as_bool().ok_or("E_TYPE: Rust boolean reconstruction")?.to_string(),
            "input"=>{let (name,ty)=self.original_input(node)?;if ty!=Projection::Bool{return Err("E_TYPE: Rust condition not original bool parameter".into());}name.into()},
            "var"=>{let (name,ty)=self.lexical_value(node)?;if ty!=Projection::Bool{return Err("E_TYPE: Rust lexical condition is not an admitted bool".into());}name.into()},
            "compare" if node["operator"]=="in"=>{
                let args=node["args"].as_array().filter(|v|v.len()==2).ok_or("E_TYPE: Rust raw equality reconstruction")?;
                if args[1]["op"]!="array"{return Err("E_UNSUPPORTED: Rust membership is not singleton raw equality".into());}
                let other=args[1]["items"].as_array().filter(|v|v.len()==1).ok_or("E_UNSUPPORTED: Rust membership is not singleton raw equality")?;
                format!("({} == {})",self.value(&args[0],depth+1)?,self.value(&other[0],depth+1)?)
            },
            "and"|"or"=>{
                let op=if node["op"]=="and"{" && "}else{" || "};let values=node["items"].as_array().filter(|v|!v.is_empty()).ok_or("E_TYPE: Rust boolean operation")?;
                format!("({})",values.iter().map(|v|self.boolean(v,depth+1)).collect::<Result<Vec<_>,_>>()?.join(op))
            },
            _=>return Err("E_UNSUPPORTED: Rust conditional expression needs independently admitted typed reconstruction".into()),
        })
    }
    fn argument(&self,node:&Value,expected:Projection,depth:usize)->Result<String,String>{
        match expected{
            Projection::Value=>self.value(node,depth),Projection::BorrowedValue=>Ok(format!("&({})",self.value(node,depth)?)),Projection::Bool=>self.boolean(node,depth),
            Projection::Str|Projection::String=>match node["op"].as_str(){
                Some("const")=>{let v=node["value"].as_str().ok_or("E_TYPE: Rust string argument")?;Ok(if expected==Projection::String{format!("{v:?}.to_owned()")}else{format!("{v:?}")})},
                Some("input")=>{let (n,ty)=self.original_input(node)?;match (ty,expected){(Projection::Str,Projection::Str)=>Ok(n.into()),(Projection::String,Projection::Str)=>Ok(format!("{n}.as_str()")),(Projection::String,Projection::String)=>Ok(format!("{n}.clone()")),(Projection::Str,Projection::String)=>Ok(format!("{n}.to_owned()")),_=>Err("E_TYPE: Rust dynamic string argument requires typed projection".into())}},
                Some("var")=>{let(n,ty)=self.lexical_value(node)?;match (ty,expected){(Projection::String,Projection::String)=>Ok(format!("{n}.clone()")),(Projection::Str,Projection::Str)=>Ok(n.into()),(Projection::String,Projection::Str)=>Ok(format!("&{n}")),_=>Err("E_TYPE: Rust lexical string projection changed".into())}},
                _=>Err("E_UNSUPPORTED: Rust dynamic string argument reconstruction".into()),
            },
            integer=>{
                if node["op"]=="input"{let(n,ty)=self.original_input(node)?;if ty!=integer{return Err("E_TYPE: Rust integer argument type changed".into());}return Ok(n.into());}
                if node["op"]=="var"{let(n,ty)=self.lexical_value(node)?;if ty!=integer{return Err("E_TYPE: Rust lexical integer projection changed".into());}return Ok(n.into());}
                if node["op"]!="const"{return Err("E_UNSUPPORTED: Rust integer expression requires exact overflow semantics".into());}
                let v=&node["value"];let suffix=match integer{
                    Projection::I64 if v.as_i64().is_some()=>"i64",Projection::U64 if v.as_u64().is_some()=>"u64",
                    Projection::I32 if v.as_i64().is_some_and(|n|i32::try_from(n).is_ok())=>"i32",Projection::U32 if v.as_u64().is_some_and(|n|u32::try_from(n).is_ok())=>"u32",
                    Projection::Usize if v.as_u64().is_some_and(|n|u32::try_from(n).is_ok())=>"usize",
                    _=>return Err("E_TYPE: Rust literal outside original portable integer parameter".into()),
                };Ok(format!("{v}{suffix}"))
            }
        }
    }
}

/// Reconstruct only the original owned entry body from a source-bound native
/// repair. Keep its signature and every original helper intact, then reparse
/// the exact revised Rust bytes and prepare source-disjoint execution checks.
pub(crate) fn propose(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let source=required(q,"source")?.as_str().ok_or("E_TYPE: exact original Rust source")?;
    let entry=nonempty(q,"entry")?;let candidate=required(q,"candidate")?;let proposal=required(candidate,"sourceProposal")?;
    let original=import(q,cancel)?;let native=required(candidate,"program")?;
    if original["binding"]["sourceSha256"]!=json!(nonempty(q,"sourceSha256")?)||proposal["beforeDigest"]!=original["binding"]["programDigest"]||
        proposal["afterDigest"]!=candidate["programDigest"]||candidate["programDigest"]!=digest("control.engineering.source",native)?||proposal["replacementProgram"]!=*native||
        proposal["nativeAuthoredReplacement"]!=true||proposal["beforeDigest"]==proposal["afterDigest"]{
        return Err("E_REVISION: repair candidate changed original Rust source identity".into());
    }
    if original["program"]["functions"]!=native["functions"]{return Err(super::repository_revision::candidate_error("E_SCOPE: Rust candidate changes original owned helper semantics".into()));}
    analysis::pure_closed(native)?;
    let parsed=syn::parse_file(source).map_err(|e|format!("E_SOURCE: Rust original syntax: {e}"))?;
    let mut imports=BTreeMap::new();for item in &parsed.items{if let Item::Use(u)=item{uses(&u.tree,"",&mut imports);}}
    let mut parameters=BTreeMap::new();let mut functions=BTreeMap::new();
    for item in &parsed.items{if let Item::Fn(f)=item{
        let name=f.sig.ident.to_string();if name!=entry&&native["functions"].get(&name).is_none(){continue;}
        let mut signature=Vec::new();for arg in &f.sig.inputs{
            let FnArg::Typed(arg)=arg else{return Err("E_SCOPE: Rust source reconstruction receiver".into());};
            let Pat::Ident(id)=arg.pat.as_ref()else{return Err("E_SCOPE: Rust source reconstruction parameter".into());};
            let ty=projection(&arg.ty,&imports)?;signature.push(ty);if name==entry{parameters.insert(id.ident.to_string(),ty);}
        }
        functions.insert(name,signature);
    }}
    let emitter=Emitter{parameters,functions,call_names:BTreeMap::new(),lexical:BTreeMap::new(),next_local:0};if original["binding"]["returnProjection"].as_str().is_some_and(|p|p.starts_with("result-")||p.starts_with("option-")){return Err("E_UNSUPPORTED: Rust tagged result source reconstruction needs an exact source token witness".into());}let expression=if original["binding"]["returnProjection"]=="boolean"{emitter.boolean(&native["body"],0)}else if let Some(ty)=original["binding"]["returnProjection"].as_str().and_then(primitive_return_type){emitter.argument(&native["body"],ty,0)}else{emitter.value(&native["body"],0)}.map_err(candidate_projection_error)?;
    let binding=&original["binding"];let start=binding["bodyStartByte"].as_u64().ok_or("E_SOURCE: Rust body start")? as usize;let end=binding["bodyEndByte"].as_u64().ok_or("E_SOURCE: Rust body end")? as usize;
    let old=source.get(start..end).ok_or("E_SOURCE: Rust original body outside exact source")?;
    if binding["originalBody"]!=old{return Err("E_REVISION: Rust original body changed".into());}
    let replacement=format!("{{\n    {expression}\n}}");let revised=format!("{}{replacement}{}",&source[..start],&source[end..]);
    let relinked=import(&json!({"source":revised,"sourcePath":q["sourcePath"],"entry":entry,"grant":q["grant"]}),cancel)?;
    let cases=required(q,"cases")?;let roots=required(candidate,"trainingRoots")?;
    let rows=super::observations(cases,false)?;
    validate_inputs(source,&entry,rows.iter().map(|row|&row.input))?;
    Ok(json!({"schema":"asterion.control.rust-source-repair-proposal/1","state":"source-proposed","sourcePath":q["sourcePath"],"entry":entry,
        "beforeSha256":raw_digest(source),"afterSha256":raw_digest(&revised),"replacementSource":revised,"patch":{"startByte":start,"endByte":end,"before":old,"after":replacement},
        "originalEntrySignaturePreserved":true,"originalOwnedHelpersPreserved":true,"nativeReconstructionReparsed":true,
        "constructedProgramDigest":candidate["programDigest"],"relinkedProgramDigest":relinked["binding"]["programDigest"],
        "assessmentJobs":{"originalBehavior":super::evaluation::start_evaluation(&json!({"program":original["program"],"cases":cases,"trainingRoots":roots}))?,
            "constructedBehavior":super::evaluation::start_evaluation(&json!({"program":native,"cases":cases,"trainingRoots":roots}))?,
            "relinkedBehavior":super::evaluation::start_evaluation(&json!({"program":relinked["program"],"cases":cases,"trainingRoots":roots}))?},
        "nativeAssessmentPending":true,"hostCompilerQualificationPending":true,"written":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}


fn original_unit<'a>(snapshot:&'a Value,path:&str,sha:&str)->Result<&'a str,String>{
    let source=snapshot["files"].as_array().into_iter().flatten().find(|row|row["path"]==path).and_then(|row|row["source"].as_str()).ok_or("E_SOURCE: linked Rust original unit missing")?;
    if raw_digest(source)!=sha{return Err("E_REVISION: linked Rust original source changed".into());}Ok(source)
}
fn original_signature(source:&str,symbol:&str)->Result<Vec<(String,Projection)>,String>{
    let parsed=syn::parse_file(source).map_err(|e|format!("E_SOURCE: original Rust signature syntax: {e}"))?;
    let mut imports=BTreeMap::new();for item in &parsed.items{if let Item::Use(u)=item{uses(&u.tree,"",&mut imports);}}
    let mut functions=parsed.items.iter().filter_map(|item|if let Item::Fn(f)=item{if f.sig.ident==symbol{Some(f)}else{None}}else{None});
    let function=functions.next().ok_or("E_SOURCE: original Rust function definition missing")?;if functions.next().is_some(){return Err("E_SCOPE: ambiguous original Rust signature".into());}
    function.sig.inputs.iter().map(|arg|{
        let FnArg::Typed(arg)=arg else{return Err("E_SCOPE: unsupported original Rust receiver".into());};
        let Pat::Ident(id)=arg.pat.as_ref()else{return Err("E_SCOPE: unsupported original Rust parameter".into());};
        Ok((id.ident.to_string(),projection(&arg.ty,&imports)?))
    }).collect()
}
/// Validate named JSON argument projections against the original signature,
/// rather than executing an impossible Rust call through an untyped JSON AST.
pub(super) fn validate_inputs<'a>(source:&str,symbol:&str,inputs:impl IntoIterator<Item=&'a Value>)->Result<Value,String>{
    let signature=original_signature(source,symbol)?;
    let mut profile=serde_json::Map::new();
    for(name,ty) in &signature{profile.insert(name.clone(),json!(format!("{ty:?}")));}
    for input in inputs{
        let values=input.as_object().ok_or("E_TYPE: original Rust function input must be a named argument object")?;
        for(name,ty) in &signature{
            let value=values.get(name).ok_or_else(||format!("E_INPUT: original Rust parameter {name} is missing"))?;
            let valid=match ty{
                Projection::Value|Projection::BorrowedValue=>true,Projection::ValueSlice|Projection::ValueVector=>value.is_array(),
                Projection::Str|Projection::String=>value.is_string(),
                Projection::Bool=>value.is_boolean(),
                Projection::I64=>value.as_i64().is_some(),Projection::U64=>value.as_u64().is_some(),
                Projection::I32=>value.as_i64().is_some_and(|v|i32::try_from(v).is_ok()),
                Projection::U32=>value.as_u64().is_some_and(|v|u32::try_from(v).is_ok()),
                Projection::Usize=>value.as_u64().is_some_and(|v|usize::try_from(v).is_ok()),
                Projection::JsonArray|Projection::JsonObject|Projection::LocalVector|Projection::VectorJsonPair|Projection::StringSet|Projection::OrderedSetMap|Projection::ResultOrderedSetMap|Projection::ResultVectorJsonPair|Projection::ResultJson|Projection::ResultBool|Projection::ResultStr|Projection::ResultString|Projection::ResultI64|Projection::OptionJson|Projection::OptionBool|Projection::OptionStr|Projection::OptionString|Projection::OptionI64=>false,
            };
            if !valid{return Err(format!("E_TYPE: original Rust parameter {name} is not representable as {ty:?}"));}
        }
    }
    Ok(json!({"parameters":profile,"usizeBits":usize::BITS,"namedArgumentsValidated":true,"hostCompilerQualificationPending":true}))
}
fn candidate_projection_error(error:String)->String{
    // At this point the original source and native program were pinned and
    // validated. An inexpressible typed argument is a candidate refusal, not
    // a stale source revision or a reason to consume final held evidence.
    if error.starts_with("E_TYPE:")||error.starts_with("E_DEPENDENCY:"){
        format!("{}{error}",super::repository_revision::CANDIDATE_REJECTION)
    }else{super::repository_revision::candidate_error(error)}
}
/// Emit a linked native repair only through directly witnessed original Rust
/// call paths. A newly invented import or a rewritten helper needs separate
/// source ownership and qualification; neither is silently inlined here.
pub(super) fn linked_patch(snapshot:&Value,original:&Value,candidate:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let binding=&original["originalEntryBinding"];let path=nonempty(binding,"sourcePath")?;let sha=nonempty(binding,"sourceSha256")?;
    let entry=nonempty(binding,"entry")?;let module=nonempty(binding,"module")?;let source=original_unit(snapshot,&path,&sha)?;
    let native=required(candidate,"program")?;let proposal=required(candidate,"sourceProposal")?;
    if proposal["beforeDigest"]!=original["programDigest"]||proposal["afterDigest"]!=candidate["programDigest"]||
        candidate["programDigest"]!=digest("control.engineering.source",native)?||proposal["replacementProgram"]!=*native||
        proposal["nativeAuthoredReplacement"]!=true||proposal["beforeDigest"]==proposal["afterDigest"]{
        return Err("E_REVISION: linked Rust repair changed original source identity".into());
    }
    if original["program"]["functions"]!=native["functions"]{return Err(super::repository_revision::candidate_error("E_SCOPE: linked Rust candidate changes original owned helper semantics".into()));}
    analysis::pure_closed(native)?;
    let parameters=original_signature(source,&entry)?.into_iter().collect::<BTreeMap<_,_>>();
    let mut paths:BTreeMap<String,BTreeSet<String>>=BTreeMap::new();
    for route in original["dependencyRoutes"].as_array().ok_or("E_PROVENANCE: original Rust call routes required")?{
        if route["fromModule"]==module&&route["fromSymbol"]==entry{
            paths.entry(nonempty(route,"qualifiedSymbol")?).or_default().insert(nonempty(route,"originalCall")?);
        }
    }
    let mut functions=BTreeMap::new();let mut call_names=BTreeMap::new();
    for symbol in original["resolvedSymbols"].as_array().ok_or("E_PROVENANCE: original Rust source symbols needed")?{
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: linked Rust source reconstruction".into());}
        let id=nonempty(symbol,"qualifiedSymbol")?;
        let Some(names)=paths.get(&id).filter(|names|names.len()==1)else{continue;};
        let name=names.iter().next().unwrap().clone();
        // This path was reported directly from an exact original expression
        // and statically resolved to its owned function. Only Rust path
        // syntax is accepted, not arbitrary source fragments.
        let parsed=syn::parse_str::<syn::Path>(&name).map_err(|_|"E_SOURCE: original Rust call path syntax")?;
        if parsed.segments.iter().any(|part|!part.arguments.is_empty()){return Err("E_UNSUPPORTED: original Rust generic callable path".into());}
        let unit=original_unit(snapshot,&nonempty(symbol,"path")?,&nonempty(symbol,"sourceSha256")?)?;
        let types=original_signature(unit,&nonempty(symbol,"symbol")?)?.into_iter().map(|(_,ty)|ty).collect::<Vec<_>>();
        functions.insert(id.clone(),types);call_names.insert(id,name);
    }
    let emitter=Emitter{parameters,functions,call_names,lexical:BTreeMap::new(),next_local:0};if binding["returnProjection"].as_str().is_some_and(|p|p.starts_with("result-")||p.starts_with("option-")){return Err("E_UNSUPPORTED: linked Rust tagged result source reconstruction needs an exact source token witness".into());}let expression=if binding["returnProjection"]=="boolean"{emitter.boolean(&native["body"],0)}else if let Some(ty)=binding["returnProjection"].as_str().and_then(primitive_return_type){emitter.argument(&native["body"],ty,0)}else{emitter.value(&native["body"],0)}.map_err(candidate_projection_error)?;
    let start=binding["bodyStartByte"].as_u64().ok_or("E_SOURCE: original linked Rust body start")? as usize;let end=binding["bodyEndByte"].as_u64().ok_or("E_SOURCE: original linked Rust body end")? as usize;
    let old=source.get(start..end).ok_or("E_SOURCE: original linked Rust body span")?;if binding["originalBody"]!=old{return Err("E_REVISION: original linked Rust body changed".into());}
    let replacement=format!("{{\n    {expression}\n}}");let revised=format!("{}{replacement}{}",&source[..start],&source[end..]);
    Ok(json!({"schema":"asterion.control.rust-source-repair-proposal/1","state":"source-proposed","sourcePath":path,"entry":entry,
        "beforeSha256":sha,"afterSha256":raw_digest(&revised),"replacementSource":revised,"patch":{"startByte":start,"endByte":end,"before":old,"after":replacement},
        "originalEntrySignaturePreserved":true,"originalOwnedHelpersPreserved":true,"originalCallRoutesPreserved":true,
        "constructedProgramDigest":candidate["programDigest"],"nativeReconstructionReparsed":false,"nativeAssessmentPending":true,"hostCompilerQualificationPending":true,
        "written":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}

// Learned callable invention: reuse the exact original Rust parameter,
// lexical and argument emitter. The new bool-expression renderer below
// handles the original typed pure Boolean/control grammar generically;
// unsupported value ownership and arithmetic are refused. No existing source
// call is guessed, and emitted source requires complete independent re-link.
fn invented_type(ty:Projection)->Result<&'static str,String>{Ok(match ty{Projection::Bool=>"bool",Projection::I64=>"i64",Projection::U64=>"u64",Projection::I32=>"i32",Projection::U32=>"u32",Projection::Usize=>"usize",Projection::Str=>"&str",Projection::String=>"String",Projection::Value=>"serde_json::Value",Projection::BorrowedValue=>"&serde_json::Value",_=>return Err("E_UNSUPPORTED: invented Rust callable parameter projection".into())})}
fn invented_copy_type(ty:&str)->Result<Projection,String>{Ok(match ty{"bool"=>Projection::Bool,"i64"=>Projection::I64,"u64"=>Projection::U64,"i32"=>Projection::I32,"u32"=>Projection::U32,"usize"=>Projection::Usize,"&str"=>Projection::Str,_=>return Err("E_UNSUPPORTED: invented Rust callable captures require an immutable Copy value projection".into())})}
pub(super) fn invented_parameter_types(snapshot:&Value,symbol:&Value)->Result<Vec<Value>,String>{let bytes=original_unit(snapshot,&nonempty(symbol,"path")?,&nonempty(symbol,"sourceSha256")?)?;original_signature(bytes,&nonempty(symbol,"symbol")?)?.into_iter().map(|(_,ty)|Ok(json!(invented_type(ty)?))).collect()}
fn invented_bool_return(source:&str,symbol:&str)->Result<bool,String>{let parsed=syn::parse_file(source).map_err(|e|format!("E_SOURCE: Rust invented return signature {e}"))?;let mut functions=parsed.items.iter().filter_map(|i|if let Item::Fn(f)=i{if f.sig.ident==symbol{Some(f)}else{None}}else{None});let f=functions.next().ok_or("E_SCOPE: original Rust callable declaration missing")?;if functions.next().is_some(){return Err("E_SCOPE: original Rust callable declaration ambiguous".into());}let syn::ReturnType::Type(_,ty)=&f.sig.output else{return Ok(false);};Ok(projection(ty,&BTreeMap::new()).is_ok_and(|v|v==Projection::Bool))}
fn root_to_lexical(v:&mut Value,params:&BTreeSet<String>)->Result<(),String>{match v{Value::Object(o)=>{if o.get("op").and_then(Value::as_str)==Some("const"){return Ok(());}if o.get("op").and_then(Value::as_str)==Some("input"){let name=o.get("path").and_then(Value::as_str).and_then(|p|p.strip_prefix('/')).ok_or("E_SCOPE: original Rust named argument path")?;if !params.contains(name){return Err("E_SCOPE: original Rust root unexpected input projection".into());}*v=json!({"op":"var","name":name});return Ok(());}for child in o.values_mut(){root_to_lexical(child,params)?;}},Value::Array(a)=>for child in a{root_to_lexical(child,params)?;},_=>{}}Ok(())}
fn invented_operand_type(e:&Emitter,node:&Value)->Option<Projection>{match node["op"].as_str(){Some("input")=>e.original_input(node).ok().map(|(_,t)|t),Some("var")=>e.lexical_value(node).ok().map(|(_,t)|t),Some("const") if node["value"].is_boolean()=>Some(Projection::Bool),Some("const") if node["value"].is_string()=>Some(Projection::Str),Some("not"|"and"|"or"|"compare")=>Some(Projection::Bool),_=>None}}
fn invented_bool(e:&Emitter,node:&Value,bool_calls:&BTreeSet<String>,depth:usize)->Result<String,String>{
 if depth>256{return Err("E_RESOURCE: invented Rust expression stack".into());}let op=nonempty(node,"op")?;
 Ok(match op.as_str(){
  "const"|"input"|"var"=>e.boolean(node,depth)?,
  "not"=>format!("!({})",invented_bool(e,&node["value"],bool_calls,depth+1)?),
  "if"=>format!("(if {} {{ {} }} else {{ {} }})",invented_bool(e,&node["condition"],bool_calls,depth+1)?,invented_bool(e,&node["then"],bool_calls,depth+1)?,invented_bool(e,&node["else"],bool_calls,depth+1)?),
  "and"|"or"=>{let join=if op=="and"{" && "}else{" || "};let values=node["items"].as_array().filter(|v|v.len()==2).ok_or("E_UNSUPPORTED: exact binary Rust Boolean linkage")?;format!("({})",values.iter().map(|v|invented_bool(e,v,bool_calls,depth+1)).collect::<Result<Vec<_>,_>>()?.join(join))},
  "compare"=>{let args=node["args"].as_array().filter(|v|v.len()==2).ok_or("E_SCOPE: invented Rust comparison arity")?;let (rhs,operator)=if node["operator"]=="in"&&args[1]["op"]=="array"{(args[1]["items"].as_array().filter(|v|v.len()==1).ok_or("E_UNSUPPORTED: typed Rust equality requires singleton membership")?.first().unwrap(),"eq")}else{(&args[1],node["operator"].as_str().ok_or("E_SCOPE: invented Rust comparison operator")?)};let a=invented_operand_type(e,&args[0]);let b=invented_operand_type(e,rhs);if a.is_some()&&b.is_some()&&a!=b{return Err("E_TYPE: invented Rust comparison projection mismatch".into());}let ty=a.or(b).ok_or("E_UNSUPPORTED: invented Rust scalar comparison requires a typed operand")?;
   let token=match operator{"eq"=>"==","ne"=>"!=","lt" if ty.integer()=>"<","le" if ty.integer()=>"<=","gt" if ty.integer()=>">","ge" if ty.integer()=>">=",_=>return Err("E_UNSUPPORTED: invented Rust comparison operator".into())};
   if !matches!(ty,Projection::Bool|Projection::Str)&&!ty.integer(){return Err("E_UNSUPPORTED: invented Rust scalar comparison value profile".into());}let render=|n:&Value|if ty==Projection::Bool{invented_bool(e,n,bool_calls,depth+1)}else{e.argument(n,ty,depth+1)};format!("({} {token} {})",render(&args[0])?,render(rhs)?)},
  "call"=>{let name=nonempty(node,"name")?;if !bool_calls.contains(&name){return Err("E_UNSUPPORTED: invented Rust owned callable return type not witnessed Boolean".into());}let types=e.functions.get(&name).ok_or("E_SCOPE: invented Rust owned argument signature")?;let args=node["args"].as_array().filter(|a|a.len()==types.len()).ok_or("E_SCOPE: invented Rust call arity")?;let route=e.call_names.get(&name).ok_or("E_SCOPE: invented Rust call source route")?;format!("{route}({})",args.iter().zip(types).map(|(n,t)|if *t==Projection::Bool{invented_bool(e,n,bool_calls,depth+1)}else{e.argument(n,*t,depth+1)}).collect::<Result<Vec<_>,_>>()?.join(", "))},
  _=>return Err(format!("E_UNSUPPORTED: Rust invented callable owned expression {op}"))})
}
pub(super) fn verify_invented_signature(snapshot:&Value,declaration:&Value)->Result<(),String>{let path=nonempty(declaration,"path")?;let symbol=nonempty(declaration,"symbol")?;let source=snapshot["files"].as_array().into_iter().flatten().find(|f|f["path"]==path).and_then(|f|f["source"].as_str()).ok_or("E_SCOPE: invented Rust actual source unit missing")?;let types=original_signature(source,&symbol)?.into_iter().map(|(_,p)|invented_type(p).map(|v|json!(v))).collect::<Result<Vec<_>,_>>()?;if declaration["parameterTypes"]!=json!(types)||declaration["returnType"]!="bool"||!invented_bool_return(source,&symbol)?{return Err("E_EVIDENCE: actual new Rust source callable signature mismatch".into());}Ok(())}
pub(super) fn emit_invented_callable(snapshot:&Value,original:&Value,linked_owner:&Value,program:&Value,declaration:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let owner=&declaration["sourceOwner"];let owner_id=nonempty(declaration,"ownerCallableIdentity")?;let native=nonempty(declaration,"nativeName")?;let source_name=nonempty(declaration,"sourceName")?;let binding=&linked_owner["originalEntryBinding"];let path=nonempty(binding,"sourcePath")?;let sha=nonempty(binding,"sourceSha256")?;let module=nonempty(binding,"module")?;let entry=nonempty(binding,"entry")?;let source=original_unit(snapshot,&path,&sha)?;
 if owner["module"]!=module||owner["symbol"]!=entry||source.contains(source_name.as_str())||syn::parse_str::<syn::Ident>(&source_name).is_err()||!invented_bool_return(source,&entry)?{return Err("E_SCOPE: original Rust callable owner or invented declaration profile unavailable".into());}
 let original_params=original_signature(source,&entry)?;let params=original_params.iter().map(|(n,_)|n.clone()).collect::<BTreeSet<_>>();let mut root=linked_owner["program"]["body"].clone();root_to_lexical(&mut root,&params)?;if root!=original["program"]["functions"][&owner_id]["body"]||original["program"]["functions"][&owner_id]["parameters"]!=json!(original_params.iter().map(|(n,_)|n).collect::<Vec<_>>()){return Err("E_EVIDENCE: independently linked Rust owner body does not reproduce original reached declaration".into());}
 let function=program["functions"].get(&native).ok_or("E_SCOPE: invented Rust native declaration missing")?;let rows=declaration["parameters"].as_array().ok_or("E_SCOPE: invented Rust captures")?;let names=function["parameters"].as_array().filter(|v|v.len()==rows.len()).ok_or("E_SCOPE: invented Rust parameter correspondence")?;let mut types=vec![];let mut capture_lexical=BTreeMap::new();let mut capture_text=vec![];let mut source_types=vec![];
 for (row,n) in rows.iter().zip(names){let name=nonempty(row,"name")?;let ty=nonempty(row,"type")?;if *n!=name||syn::parse_str::<syn::Ident>(&name).is_err(){return Err("E_SCOPE: invented Rust capture identifier".into())};let t=invented_copy_type(&ty)?;if capture_lexical.insert(name.clone(),(name.clone(),t)).is_some(){return Err("E_SCOPE: duplicate invented Rust capture".into());}types.push(t);capture_text.push(format!("{name}: {ty}"));source_types.push(ty);}
 let mut functions=BTreeMap::new();let mut call_names=BTreeMap::new();let mut bool_calls=BTreeSet::new();let mut paths=BTreeMap::<String,BTreeSet<String>>::new();for route in linked_owner["dependencyRoutes"].as_array().ok_or("E_EVIDENCE: original Rust owner dependency routes")?{if route["fromModule"]==module&&route["fromSymbol"]==entry{paths.entry(nonempty(route,"qualifiedSymbol")?).or_default().insert(nonempty(route,"originalCall")?);}}
 for symbol in linked_owner["resolvedSymbols"].as_array().ok_or("E_EVIDENCE: original Rust owner source closure")?{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: invented Rust source callable".into());}let id=nonempty(symbol,"qualifiedSymbol")?;let Some(routes)=paths.get(&id).filter(|v|v.len()==1)else{continue;};let route=routes.iter().next().unwrap().clone();let parsed=syn::parse_str::<syn::Path>(&route).map_err(|_|"E_SCOPE: original Rust callable syntax")?;if parsed.segments.iter().any(|v|!v.arguments.is_empty()){return Err("E_UNSUPPORTED: original Rust generic call path".into());}
  let bytes=original_unit(snapshot,&nonempty(symbol,"path")?,&nonempty(symbol,"sourceSha256")?)?;let name=nonempty(symbol,"symbol")?;if invented_bool_return(bytes,&name)?{bool_calls.insert(id.clone());}functions.insert(id.clone(),original_signature(bytes,&name)?.into_iter().map(|(_,p)|p).collect());call_names.insert(id,route);}
 let closure=Emitter{parameters:BTreeMap::new(),functions:functions.clone(),call_names:call_names.clone(),lexical:capture_lexical,next_local:0};let invented=invented_bool(&closure,&function["body"],&bool_calls,0)?;
 functions.insert(native.clone(),types);call_names.insert(native.clone(),source_name.clone());bool_calls.insert(native.clone());let lexical=original_params.into_iter().map(|(n,t)|(n.clone(),(n,t))).collect();let emitter=Emitter{parameters:BTreeMap::new(),functions,call_names,lexical,next_local:0};let expression=invented_bool(&emitter,&program["functions"][&owner_id]["body"],&bool_calls,0)?;
 let start=binding["bodyStartByte"].as_u64().ok_or("E_SOURCE: original Rust owner body start")? as usize;let end=binding["bodyEndByte"].as_u64().ok_or("E_SOURCE: original Rust owner body end")? as usize;let before=source.get(start..end).ok_or("E_SCOPE: original Rust body byte span")?;if binding["originalBody"]!=before{return Err("E_INTEGRITY: original Rust source owner body changed".into());}
 let body=format!("{{\n    {expression}\n}}");let insertion=format!("\n\nfn {source_name}({}) -> bool {{\n    {invented}\n}}\n",capture_text.join(", "));let replacement=format!("{}{}{}{}",&source[..start],body,insertion,&source[end..]);
 let signature=json!({"path":path,"module":module,"symbol":source_name,"parameterTypes":source_types,"returnType":"bool","nativeName":native,"visibility":"private module"});Ok(json!({"schema":"asterion.control.invented-rust-source-callable/1","state":"source-proposed","language":"rust","sourcePath":path,"entry":entry,"beforeSha256":sha,"afterSha256":raw_digest(&replacement),"replacementSource":replacement,"patch":{"startByte":start,"endByte":end,"before":before,"after":format!("{body}{insertion}")},"helperInsertion":{"originalInsertionByte":end,"newDeclaration":signature,"insertedSource":insertion},"nativeAuthoredSource":true,"nativeInventedCallable":true,"originalOwnedCallRoutesRetained":true,"written":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}

/// Render admitted structured JSON computation using exact typed source
/// conditions, original owned call routes, and recursive data composition.
/// Independent source re-link remains necessary: unsupported semantics are
/// refused rather than silently replaced or delegated.
fn structural_json(e:&Emitter,node:&Value,bool_calls:&BTreeSet<String>,value_calls:&BTreeSet<String>,depth:usize)->Result<String,String>{
 if depth>256{return Err("E_RESOURCE: native structural Rust JSON stack".into());}let op=nonempty(node,"op")?;
 Ok(match op.as_str(){
  "const"|"input"|"var"=>e.value(node,depth)?,
  "record"=>format!("::serde_json::json!({{{}}})",node["fields"].as_object().ok_or("E_SCOPE: structural Rust JSON record fields")?.iter().map(|(k,v)|Ok(format!("{k:?}: {}",structural_json(e,v,bool_calls,value_calls,depth+1)?))).collect::<Result<Vec<_>,String>>()?.join(", ")),
  "array"=>format!("::serde_json::json!([{}])",node["items"].as_array().ok_or("E_SCOPE: structural Rust JSON array items")?.iter().map(|v|structural_json(e,v,bool_calls,value_calls,depth+1)).collect::<Result<Vec<_>,_>>()?.join(", ")),
  "if"=>format!("(if {} {{ {} }} else {{ {} }})",invented_bool(e,&node["condition"],bool_calls,depth+1)?,structural_json(e,&node["then"],bool_calls,value_calls,depth+1)?,structural_json(e,&node["else"],bool_calls,value_calls,depth+1)?),
  "and"|"or"|"not"|"compare"=>format!("::serde_json::json!({})",invented_bool(e,node,bool_calls,depth+1)?),
  "call"=>{let name=nonempty(node,"name")?;if bool_calls.contains(&name){format!("::serde_json::json!({})",invented_bool(e,node,bool_calls,depth+1)?)}else{
   if !value_calls.contains(&name){return Err("E_UNSUPPORTED: structural Rust JSON owned callable return not witnessed".into());}
   let types=e.functions.get(&name).ok_or("E_SCOPE: structural Rust JSON owned callable signature")?;let args=node["args"].as_array().filter(|v|v.len()==types.len()).ok_or("E_SCOPE: structural Rust JSON owned callable arity")?;let route=e.call_names.get(&name).ok_or("E_SCOPE: structural Rust JSON owned callable route")?;
   format!("{route}({})",args.iter().zip(types).map(|(arg,ty)|match ty{Projection::Bool=>invented_bool(e,arg,bool_calls,depth+1),Projection::Value=>structural_json(e,arg,bool_calls,value_calls,depth+1),_=>e.argument(arg,*ty,depth+1)}).collect::<Result<Vec<_>,_>>()?.join(", "))}},
  _=>return Err(format!("E_UNSUPPORTED: native structural Rust JSON expression {op}"))})
}
fn exact_return_projection(source:&str,symbol:&str,cancel:&AtomicBool)->Result<&'static str,String>{let parsed=syn::parse_file(source).map_err(|e|format!("E_SOURCE: Rust original return declaration syntax {e}"))?;let compiler=source_compiler(&parsed,cancel)?;if compiler.ambiguous.contains(symbol){return Err("E_SCOPE: structural Rust callable declaration ambiguous".into());}let f=*compiler.functions.get(symbol).ok_or("E_SCOPE: structural Rust original callable declaration absent")?;compiler.return_projection(f)}
/// Reconstruct a structurally invented expression rooted at an exact original
/// Rust declaration, including JSON representations and original owned calls.
/// Unlike token mutation this admits new expression trees, with no silent
/// change to original signatures. The caller independently re-links all
/// source and must compare the exact frozen semantic program.
pub(super) fn structural_root_patch(snapshot:&Value,original:&Value,program:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let b=&original["originalEntryBinding"];let output=b["returnProjection"].as_str().ok_or("E_SCOPE: structural Rust original result projection")?;if !matches!(output,"boolean"|"json")||original["program"]["functions"]!=program["functions"]{return Err("E_UNSUPPORTED: structural Rust original declaration result or owned closure profile".into());}
 let path=nonempty(b,"sourcePath")?;let sha=nonempty(b,"sourceSha256")?;let entry=nonempty(b,"entry")?;let source=original_unit(snapshot,&path,&sha)?;let parameters=original_signature(source,&entry)?.into_iter().collect();
 let mut functions=BTreeMap::new();let mut call_names=BTreeMap::new();let mut bool_calls=BTreeSet::new();let mut value_calls=BTreeSet::new();let mut routes=BTreeMap::<String,BTreeSet<String>>::new();
 for edge in original["dependencyRoutes"].as_array().into_iter().flatten(){if edge["fromModule"]==b["module"]&&edge["fromSymbol"]==entry{routes.entry(nonempty(edge,"qualifiedSymbol")?).or_default().insert(nonempty(edge,"originalCall")?);}}
 for symbol in original["resolvedSymbols"].as_array().into_iter().flatten(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native structural Rust original callable context".into());}let id=nonempty(symbol,"qualifiedSymbol")?;if program["functions"].get(&id).is_none(){continue;}
  let name=nonempty(symbol,"symbol")?;let call=if original["singleModuleProfile"]==true&&symbol["path"]==path&&!symbol["module"].is_string(){name.clone()}else{let Some(r)=routes.get(&id).filter(|r|r.len()==1)else{continue;};r.iter().next().unwrap().clone()};
  let route=syn::parse_str::<syn::Path>(&call).map_err(|_|"E_SCOPE: structural Rust exact original callable path syntax")?;if route.segments.iter().any(|v|!v.arguments.is_empty()){return Err("E_UNSUPPORTED: structural Rust generic original call path".into());}
  let unit=original_unit(snapshot,&nonempty(symbol,"path")?,&nonempty(symbol,"sourceSha256")?)?;let result=exact_return_projection(unit,&name,cancel)?;match result{"boolean"=>{bool_calls.insert(id.clone());},"json"=>{value_calls.insert(id.clone());},_=>continue};functions.insert(id.clone(),original_signature(unit,&name)?.into_iter().map(|(_,ty)|ty).collect());call_names.insert(id,call);
 }
 let e=Emitter{parameters,functions,call_names,lexical:BTreeMap::new(),next_local:0};let expression=if output=="boolean"{invented_bool(&e,&program["body"],&bool_calls,0)?}else{structural_json(&e,&program["body"],&bool_calls,&value_calls,0)?};
 let start=b["bodyStartByte"].as_u64().ok_or("E_SOURCE: Rust original body start")? as usize;let end=b["bodyEndByte"].as_u64().ok_or("E_SOURCE: Rust original body end")? as usize;let before=source.get(start..end).ok_or("E_SCOPE: Rust original exact source body")?;if b["originalBody"]!=before{return Err("E_INTEGRITY: Rust structural source span changed".into());}
 let body=format!("{{\n    {expression}\n}}");let replacement=format!("{}{}{}",&source[..start],body,&source[end..]);
 Ok(json!({"schema":"asterion.control.rust-structural-source-proposal/1","state":"source-proposed","sourcePath":path,"entry":entry,"language":"rust","beforeSha256":sha,"afterSha256":raw_digest(&replacement),"replacementSource":replacement,"patch":{"startByte":start,"endByte":end,"before":before,"after":body},"nativeAuthoredSource":true,"nativeStructuralRootReconstruction":true,"nativeStructuralBooleanReconstruction":output=="boolean","nativeStructuralValueReconstruction":output=="json","originalEntrySignaturePreserved":true,"originalOwnedHelpersPreserved":true,"originalOwnedCallRoutesRetained":true,"written":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
