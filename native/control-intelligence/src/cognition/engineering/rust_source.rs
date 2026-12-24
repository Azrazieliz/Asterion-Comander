//! Exact original Rust value constructors lowered to the existing native WP09
//! program representation. This is a conservative pure JSON projection, not
//! a Rust compiler, arbitrary macro expander, or a host execution interface.
use super::{analysis,digest,nonempty,program,required,python_source::raw_digest};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
use syn::{spanned::Spanned,parse::{Parse,ParseStream},Expr,FnArg,Item,ItemFn,Pat,Stmt,Type,ReturnType};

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
pub(super) fn exact_import(imports:&BTreeMap<String,BTreeSet<String>>,name:&str,target:&str)->bool{
    imports.get(name).is_some_and(|v|v.len()==1&&v.contains(target))
}
fn constant(v:Value)->Value{json!({"op":"const","value":v})}
fn variable(name:&str)->Value{json!({"op":"var","name":name})}
fn input(name:&str)->Value{json!({"op":"input","path":format!("/{}",name.replace('~',"~0").replace('/',"~1"))})}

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
    json_local_shadowed:bool,value_local_shadowed:bool,boolean_local_shadowed:bool,numeric_local_shadowed:BTreeSet<String>,types:BTreeMap<String,Projection>,serial:u64,cancel:&'a AtomicBool,
}
impl<'a> Compiler<'a>{
    fn check(&self)->Result<(),String>{if self.cancel.load(Ordering::Acquire){Err("E_CANCELLED: native Rust source semantics".into())}else{Ok(())}}
    fn json_macro(&self,p:&syn::Path)->bool{let id=path(p);id=="serde_json::json"||!self.json_local_shadowed&&exact_import(&self.imports,&id,"serde_json::json")}
    fn value_type(&self,p:&syn::Path)->bool{let id=path(p);id=="serde_json::Value"||!self.value_local_shadowed&&exact_import(&self.imports,&id,"serde_json::Value")}
    fn admitted_type(&self,ty:&Type)->bool{match ty{
        Type::Reference(r)=>r.mutability.is_none()&&self.admitted_type(&r.elem),
        Type::Path(p)=>p.qself.is_none()&&p.path.segments.iter().all(|s|s.arguments.is_empty())&&(self.value_type(&p.path)||["str","String","std::string::String","bool","i64","u64","i32","u32","usize"].contains(&path(&p.path).as_str())),
        _=>false,
    }}
    fn return_projection(&self,f:&ItemFn)->Result<&'static str,String>{
        let ReturnType::Type(_,ty)=&f.sig.output else{return Err("E_UNSUPPORTED: original Rust function must return an admitted owned value".into());};
        let Type::Path(p)=ty.as_ref() else{return Err("E_UNSUPPORTED: original Rust return projection".into());};
        if p.qself.is_some()||p.path.segments.iter().any(|s|!s.arguments.is_empty()){return Err("E_UNSUPPORTED: original Rust generic return projection".into());}
        if self.value_type(&p.path){return Ok("json");}
        let name=path(&p.path);
        if matches!(name.as_str(),"core::primitive::bool"|"std::primitive::bool")||name=="bool"&&!self.boolean_local_shadowed&&!self.imports.contains_key("bool"){return Ok("boolean");}
        Err("E_UNSUPPORTED: original Rust return requires another exact typed value projection".into())
    }
    fn signature(&self,f:&ItemFn)->Result<Vec<String>,String>{
        if f.sig.asyncness.is_some()||f.sig.unsafety.is_some()||f.sig.abi.is_some()||!f.sig.generics.params.is_empty()||f.sig.generics.where_clause.is_some()||f.sig.variadic.is_some()||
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
            Expr::Paren(p)=>self.expression_type(&p.expr),Expr::Group(p)=>self.expression_type(&p.expr),Expr::Macro(m) if self.json_macro(&m.mac.path)=>Some(Projection::Value),
            Expr::Unary(u)=>match u.op{syn::UnOp::Not(_) if self.expression_type(&u.expr)==Some(Projection::Bool)=>Some(Projection::Bool),syn::UnOp::Neg(_)=>if let Expr::Lit(l)=u.expr.as_ref(){if let syn::Lit::Int(i)=&l.lit{Projection::from_suffix(i.suffix()).filter(|ty|ty.integer()&&integer_literal_fits(node,*ty))}else{None}}else{None},_=>None},
            Expr::Binary(b) if matches!(b.op,syn::BinOp::Eq(_)|syn::BinOp::Ne(_)|syn::BinOp::And(_)|syn::BinOp::Or(_)|syn::BinOp::Lt(_)|syn::BinOp::Le(_)|syn::BinOp::Gt(_)|syn::BinOp::Ge(_))=>Some(Projection::Bool),
            Expr::Call(call)=>{let Expr::Path(callee)=call.func.as_ref()else{return None;};let f=self.functions.get(&path(&callee.path))?;match self.return_projection(f).ok()?{"boolean"=>Some(Projection::Bool),"json"=>Some(Projection::Value),_=>None}},
            Expr::Index(index) if matches!(self.expression_type(&index.expr),Some(Projection::Value|Projection::BorrowedValue))=>Some(Projection::BorrowedValue),
            Expr::MethodCall(m) if ["is_some","is_none","is_some_and","is_null","is_string","is_boolean","is_number","is_i64","is_u64","is_array","is_object","is_empty","any","all"].contains(&m.method.to_string().as_str())=>Some(Projection::Bool),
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
    fn option_expr(&mut self,node:&Expr,env:&BTreeMap<String,Value>,depth:usize)->Result<Option<OptionProjection>,String>{
        if depth>256{return Err("E_RESOURCE: original Rust option projection nesting".into());}
        let Expr::MethodCall(m)=node else{return Ok(None);};if m.turbofish.is_some(){return Ok(None);}
        let method=m.method.to_string();if self.json_value_receiver(&m.receiver){
            if m.args.is_empty(){let ty=match method.as_str(){"as_str"=>Some(Projection::Str),"as_bool"=>Some(Projection::Bool),"as_i64"=>Some(Projection::I64),"as_u64"=>Some(Projection::U64),"as_array"=>Some(Projection::JsonArray),"as_object"=>Some(Projection::JsonObject),_=>None};if let Some(ty)=ty{return self.option_scalar(&m.receiver,env,depth,ty).map(Some);}}
            if method=="get"&&m.args.len()==1{return self.json_lookup_option(&m.receiver,&m.args[0],env,depth).map(Some);}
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
        let Expr::MethodCall(m)=node else{return Ok(None);};if m.turbofish.is_some()||!m.args.is_empty(){return Ok(None);}
        let method=m.method.to_string();let Some(ty)=self.expression_type(&m.receiver)else{return Ok(None);};
        if method=="iter"&&ty==Projection::JsonArray{return Ok(Some(IteratorProjection{program:self.expr(&m.receiver,env,depth+1)?,element_types:vec![Projection::BorrowedValue]}));}
        if (method=="iter"||method=="values")&&ty==Projection::JsonObject{
            let source=self.expr(&m.receiver,env,depth+1)?;let entries=json!({"op":"entries","value":source});
            if method=="iter"{return Ok(Some(IteratorProjection{program:entries,element_types:vec![Projection::Str,Projection::BorrowedValue]}));}
            let item=self.fresh_native()?;let body=native_at(variable(&item),constant(json!(1)));
            return Ok(Some(IteratorProjection{program:json!({"op":"map","value":entries,"itemName":item,"indexName":self.fresh_native()?,"body":body}),element_types:vec![Projection::BorrowedValue]}));
        }
        Ok(None)
    }
    fn method_value(&mut self,m:&syn::ExprMethodCall,env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
        if m.turbofish.is_some(){return Err("E_UNSUPPORTED: original Rust generic method source projection".into());}
        let method=m.method.to_string();
        if method=="is_empty"&&m.args.is_empty()&&matches!(self.expression_type(&m.receiver),Some(Projection::JsonArray|Projection::JsonObject|Projection::Str|Projection::String)){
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
    fn match_value(&mut self,m:&syn::ExprMatch,env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
        let ty=self.expression_type(&m.expr).ok_or("E_UNSUPPORTED: Rust match requires an exact original source subject")?;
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
                if id=="serde_json::Value::Null"||id.strip_suffix("::Null").is_some_and(|v|!self.value_local_shadowed&&exact_import(&self.imports,v,"serde_json::Value")){constant(Value::Null)}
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
            Expr::Macro(m) if self.json_macro(&m.mac.path)=>self.json(syn::parse2::<JsonTree>(m.mac.tokens.clone()).map_err(|e|format!("E_UNSUPPORTED: exact Rust JSON constructor syntax: {e}"))?,env,nested)?,
            Expr::MethodCall(m) if m.method=="clone"&&m.args.is_empty()&&m.turbofish.is_none()=>self.expr(&m.receiver,env,nested)?,
            Expr::MethodCall(m)=>self.method_value(m,env,nested)?,
            Expr::Index(index) if self.json_value_receiver(&index.expr)=>{
                let option=self.json_lookup_option(&index.expr,&index.index,env,nested)?;let pair=self.fresh_native()?;let value=variable(&pair);
                native_let(&pair,option.program,native_choice(option_present(value.clone()),option_value(value),constant(Value::Null)))
            },
            Expr::Match(m)=>self.match_value(m,env,nested)?,

            Expr::Call(call)=>{
                let Expr::Path(callee)=call.func.as_ref()else{return Err("E_UNSUPPORTED: dynamic Rust callable".into());};
                let id=path(&callee.path);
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
    fn block(&mut self,block:&syn::Block,incoming:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{self.block_statements(&block.stmts,incoming,depth)}
    fn block_statements(&mut self,statements:&[Stmt],incoming:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
        if depth>256{return Err("E_RESOURCE: native Rust block stack admission".into());}self.check()?;
        let original_types=self.types.clone();let mut env=incoming.clone();let mut bindings=Vec::new();let mut result=None;
        for (index,statement) in statements.iter().enumerate(){self.check()?;
            match statement{
                Stmt::Local(local)=>{
                    let (id,explicit)=match &local.pat{Pat::Ident(id)=>(id,None),Pat::Type(typed)=>{let Pat::Ident(id)=typed.pat.as_ref()else{return Err("E_UNSUPPORTED: Rust typed local binding pattern".into());};(id,Some(self.known_projection(&typed.ty).ok_or("E_UNSUPPORTED: original Rust local type projection")?))},_=>return Err("E_UNSUPPORTED: Rust local binding pattern".into())};
                    if id.mutability.is_some()||id.by_ref.is_some()||id.subpat.is_some(){return Err("E_SCOPE: mutable or borrowed local Rust binding".into());}
                    let init=local.init.as_ref().filter(|i|i.diverge.is_none()).ok_or("E_UNSUPPORTED: Rust local initializer")?;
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

fn source_compiler<'a>(file:&'a syn::File,cancel:&'a AtomicBool)->Result<Compiler<'a>,String>{
    let mut imports=BTreeMap::new();let mut functions=BTreeMap::new();let mut ambiguous=BTreeSet::new();let mut json_local_shadowed=false;let mut value_local_shadowed=false;let mut boolean_local_shadowed=false;let mut numeric_local_shadowed=BTreeSet::new();
    for item in &file.items{match item{
        Item::Use(u)=>uses(&u.tree,"",&mut imports),
        Item::Fn(f)=>{if functions.insert(f.sig.ident.to_string(),f).is_some(){ambiguous.insert(f.sig.ident.to_string());}},
        Item::Macro(m) if m.ident.as_ref().is_some_and(|id|id=="json")=>json_local_shadowed=true,
        Item::Type(t) if t.ident=="Value"=>value_local_shadowed=true,Item::Struct(t) if t.ident=="Value"=>value_local_shadowed=true,Item::Enum(t) if t.ident=="Value"=>value_local_shadowed=true,
        Item::Type(t) if t.ident=="bool"=>boolean_local_shadowed=true,Item::Struct(t) if t.ident=="bool"=>boolean_local_shadowed=true,Item::Enum(t) if t.ident=="bool"=>boolean_local_shadowed=true,
        Item::Mod(m) if m.ident=="serde_json"=>return Err("E_SCOPE: local module shadows Rust JSON source ownership".into()),
        Item::Type(t) if Projection::from_suffix(&t.ident.to_string()).is_some()=>{numeric_local_shadowed.insert(t.ident.to_string());},
        Item::Struct(t) if Projection::from_suffix(&t.ident.to_string()).is_some()=>{numeric_local_shadowed.insert(t.ident.to_string());},
        Item::Enum(t) if Projection::from_suffix(&t.ident.to_string()).is_some()=>{numeric_local_shadowed.insert(t.ident.to_string());},
        _=>{}
    }}
    if imports.contains_key("serde_json")&&!exact_import(&imports,"serde_json","serde_json"){return Err("E_SCOPE: aliased serde_json module requires independent source linkage".into());}
    Ok(Compiler{imports,functions,pending:BTreeSet::new(),ambiguous,json_local_shadowed,value_local_shadowed,boolean_local_shadowed,numeric_local_shadowed,types:BTreeMap::new(),serial:0,cancel})
 }
fn original_value_declaration(compiler:&Compiler<'_>,function:&ItemFn)->Option<Value>{
    let names=compiler.signature(function).ok()?;let typed=compiler.parameter_types(function);if names.len()!=typed.len(){return None;}
    let parameters=typed.iter().map(|(name,ty)|(name.clone(),json!(format!("{ty:?}")))).collect::<serde_json::Map<_,_>>();
    let profile=json!({"parameters":parameters,"usizeBits":usize::BITS});
    let input=super::source_projection::rust(&profile).ok()?;
    let output=match compiler.return_projection(function).ok()?{"boolean"=>json!({"kind":"boolean"}),"json"=>json!({"kind":"any"}),_=>return None};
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
    compiler.types=compiler.parameter_types(root);let body=compiler.block(&root.block,&env,0)?;let mut functions=BTreeMap::new();
    while let Some(name)=compiler.pending.pop_first(){compiler.check()?;if functions.contains_key(&name){continue;}
        let f=*compiler.functions.get(&name).ok_or("E_DEPENDENCY: owned Rust function missing")?;
        let parameters=compiler.signature(f)?;let env=parameters.iter().map(|n|(n.clone(),variable(n))).collect::<BTreeMap<_,_>>();
        compiler.types=compiler.parameter_types(f);let body=compiler.block(&f.block,&env,0)?;functions.insert(name,json!({"parameters":parameters,"body":body}));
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
        "originalDeclaredValueSignature":declaration,"inputProjection":declaration.as_ref().map(|d|d["inputProjection"].clone()),
        "profile":"pure Rust boolean and JSON value functions with owned calls, immutable bindings, value conditionals and exact JSON macro composition"},
        "semantics":analysis::analyze_program(&compiled,None)?,"parserAuthority":"native syn syntax from exact source bytes; Rust compiler/type-checker not invoked",
        "ambientModuleCodeExecuted":false,"generalRustEngineeringQualified":false,"publicationAuthorized":false}))
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Projection{Value,BorrowedValue,Str,String,Bool,I64,U64,I32,U32,Usize,JsonArray,JsonObject}
impl Projection{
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
    let emitter=Emitter{parameters,functions,call_names:BTreeMap::new(),lexical:BTreeMap::new(),next_local:0};let expression=if original["binding"]["returnProjection"]=="boolean"{emitter.boolean(&native["body"],0)}else{emitter.value(&native["body"],0)}.map_err(candidate_projection_error)?;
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
                Projection::Value|Projection::BorrowedValue=>true,
                Projection::Str|Projection::String=>value.is_string(),
                Projection::Bool=>value.is_boolean(),
                Projection::I64=>value.as_i64().is_some(),Projection::U64=>value.as_u64().is_some(),
                Projection::I32=>value.as_i64().is_some_and(|v|i32::try_from(v).is_ok()),
                Projection::U32=>value.as_u64().is_some_and(|v|u32::try_from(v).is_ok()),
                Projection::Usize=>value.as_u64().is_some_and(|v|usize::try_from(v).is_ok()),
                Projection::JsonArray|Projection::JsonObject=>false,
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
    let emitter=Emitter{parameters,functions,call_names,lexical:BTreeMap::new(),next_local:0};let expression=if binding["returnProjection"]=="boolean"{emitter.boolean(&native["body"],0)}else{emitter.value(&native["body"],0)}.map_err(candidate_projection_error)?;
    let start=binding["bodyStartByte"].as_u64().ok_or("E_SOURCE: original linked Rust body start")? as usize;let end=binding["bodyEndByte"].as_u64().ok_or("E_SOURCE: original linked Rust body end")? as usize;
    let old=source.get(start..end).ok_or("E_SOURCE: original linked Rust body span")?;if binding["originalBody"]!=old{return Err("E_REVISION: original linked Rust body changed".into());}
    let replacement=format!("{{\n    {expression}\n}}");let revised=format!("{}{replacement}{}",&source[..start],&source[end..]);
    Ok(json!({"schema":"asterion.control.rust-source-repair-proposal/1","state":"source-proposed","sourcePath":path,"entry":entry,
        "beforeSha256":sha,"afterSha256":raw_digest(&revised),"replacementSource":revised,"patch":{"startByte":start,"endByte":end,"before":old,"after":replacement},
        "originalEntrySignaturePreserved":true,"originalOwnedHelpersPreserved":true,"originalCallRoutesPreserved":true,
        "constructedProgramDigest":candidate["programDigest"],"nativeReconstructionReparsed":false,"nativeAssessmentPending":true,"hostCompilerQualificationPending":true,
        "written":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
