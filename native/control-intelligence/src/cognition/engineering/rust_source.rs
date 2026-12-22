//! Exact original Rust value constructors lowered to the existing native WP09
//! program representation. This is a conservative pure JSON projection, not
//! a Rust compiler, arbitrary macro expander, or a host execution interface.
use super::{analysis,digest,nonempty,program,required,python_source::raw_digest};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
use syn::{spanned::Spanned,parse::{Parse,ParseStream},Expr,FnArg,Item,ItemFn,Pat,Stmt,Type,ReturnType};

fn path(p:&syn::Path)->String{p.segments.iter().map(|s|s.ident.to_string()).collect::<Vec<_>>().join("::")}
fn uses(tree:&syn::UseTree,prefix:&str,out:&mut BTreeMap<String,BTreeSet<String>>){
    match tree{
        syn::UseTree::Path(p)=>uses(&p.tree,&format!("{prefix}{}::",p.ident),out),
        syn::UseTree::Name(n)=>{out.entry(n.ident.to_string()).or_default().insert(format!("{prefix}{}",n.ident));},
        syn::UseTree::Rename(n)=>{out.entry(n.rename.to_string()).or_default().insert(format!("{prefix}{}",n.ident));},
        syn::UseTree::Group(g)=>for item in &g.items{uses(item,prefix,out);},
        syn::UseTree::Glob(_)=>{},
    }
}
fn exact_import(imports:&BTreeMap<String,BTreeSet<String>>,name:&str,target:&str)->bool{
    imports.get(name).is_some_and(|v|v.len()==1&&v.contains(target))
}
fn constant(v:Value)->Value{json!({"op":"const","value":v})}
fn variable(name:&str)->Value{json!({"op":"var","name":name})}
fn input(name:&str)->Value{json!({"op":"input","path":format!("/{}",name.replace('~',"~0").replace('/',"~1"))})}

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
struct Compiler<'a>{
    imports:BTreeMap<String,BTreeSet<String>>,functions:BTreeMap<String,&'a ItemFn>,pending:BTreeSet<String>,ambiguous:BTreeSet<String>,
    json_local_shadowed:bool,value_local_shadowed:bool,serial:u64,cancel:&'a AtomicBool,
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
    fn signature(&self,f:&ItemFn)->Result<Vec<String>,String>{
        if f.sig.asyncness.is_some()||f.sig.unsafety.is_some()||f.sig.abi.is_some()||!f.sig.generics.params.is_empty()||f.sig.generics.where_clause.is_some()||f.sig.variadic.is_some()||
            f.attrs.iter().any(|a|!["doc","inline","allow","warn","deny","forbid","deprecated","must_use"].contains(&path(a.path()).as_str())){
            return Err("E_UNSUPPORTED: Rust function requires language/compiler authority beyond the pure source projection".into());
        }
        if !matches!(&f.sig.output,ReturnType::Type(_,ty) if matches!(ty.as_ref(),Type::Path(p) if self.value_type(&p.path))){return Err("E_UNSUPPORTED: admitted Rust constructor must return serde_json::Value".into());}
        let mut names=Vec::new();for arg in &f.sig.inputs{
            let FnArg::Typed(arg)=arg else{return Err("E_UNSUPPORTED: Rust receiver binding".into());};
            let Pat::Ident(name)=arg.pat.as_ref()else{return Err("E_UNSUPPORTED: destructured Rust parameters".into());};
            if name.mutability.is_some()||name.by_ref.is_some()||name.subpat.is_some()||!self.admitted_type(&arg.ty){return Err("E_UNSUPPORTED: Rust parameter is not an immutable admitted JSON projection".into());}
            let name=name.ident.to_string();if names.contains(&name){return Err("E_SCOPE: duplicate Rust parameter".into());}names.push(name);
        }Ok(names)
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
            Expr::Reference(r) if r.mutability.is_none()=>self.expr(&r.expr,env,nested)?,
            Expr::Array(a)=>json!({"op":"array","items":a.elems.iter().map(|v|self.expr(v,env,nested)).collect::<Result<Vec<_>,_>>()?}),
            Expr::Macro(m) if self.json_macro(&m.mac.path)=>self.json(syn::parse2::<JsonTree>(m.mac.tokens.clone()).map_err(|e|format!("E_UNSUPPORTED: exact Rust JSON constructor syntax: {e}"))?,env,nested)?,
            Expr::MethodCall(m) if m.method=="clone"&&m.args.is_empty()&&m.turbofish.is_none()=>self.expr(&m.receiver,env,nested)?,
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
                    _=>return Err("E_UNSUPPORTED: Rust numeric/bitwise operator requires exact type and overflow semantics".into()),
                }
            },
            _=>return Err("E_UNSUPPORTED: Rust source expression outside admitted pure JSON value constructors".into()),
        })
    }
    fn block(&mut self,block:&syn::Block,incoming:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
        if depth>256{return Err("E_RESOURCE: native Rust block stack admission".into());}self.check()?;
        let mut env=incoming.clone();let mut bindings=Vec::new();let mut result=None;
        for (index,statement) in block.stmts.iter().enumerate(){self.check()?;
            match statement{
                Stmt::Local(local)=>{
                    let Pat::Ident(id)=&local.pat else{return Err("E_UNSUPPORTED: Rust local binding pattern".into());};
                    if id.mutability.is_some()||id.by_ref.is_some()||id.subpat.is_some(){return Err("E_SCOPE: mutable or borrowed local Rust binding".into());}
                    let init=local.init.as_ref().filter(|i|i.diverge.is_none()).ok_or("E_UNSUPPORTED: Rust local initializer")?;
                    let value=self.expr(&init.expr,&env,depth+1)?;
                    self.serial=self.serial.checked_add(1).ok_or("E_RESOURCE: Rust local identity")?;let native=format!("rust-local:{}",self.serial);
                    env.insert(id.ident.to_string(),variable(&native));bindings.push(json!({"name":native,"value":value}));
                },
                Stmt::Expr(Expr::Return(r),_) if index+1==block.stmts.len()=>result=Some(self.expr(r.expr.as_deref().ok_or("E_TYPE: Rust JSON return missing value")?,&env,depth+1)?),
                Stmt::Expr(value,None) if index+1==block.stmts.len()=>result=Some(self.expr(value,&env,depth+1)?),
                _=>return Err("E_UNSUPPORTED: Rust statement requires mutation, effects, or additional control flow semantics".into()),
            }
        }
        let body=result.ok_or("E_TYPE: Rust JSON constructor has no tail value")?;
        // Nest lets rather than depending on simultaneous binding semantics.
        Ok(bindings.into_iter().rev().fold(body,|body,binding|json!({"op":"let","bindings":[binding],"body":body})))
    }
}

pub(crate) fn import(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let source=required(q,"source")?.as_str().ok_or("E_TYPE: exact original Rust source")?;let entry=nonempty(q,"entry")?;
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let admitted=crate::reasoning::source::admit_rust_source(source,memory,cancel)?;
    let file=syn::parse_file(source).map_err(|e|format!("E_SOURCE: native Rust syntax: {e}"))?;
    let mut imports=BTreeMap::new();let mut functions=BTreeMap::new();let mut ambiguous=BTreeSet::new();let mut json_local_shadowed=false;let mut value_local_shadowed=false;
    for item in &file.items{match item{
        Item::Use(u)=>uses(&u.tree,"",&mut imports),
        Item::Fn(f)=>{if functions.insert(f.sig.ident.to_string(),f).is_some(){ambiguous.insert(f.sig.ident.to_string());}},
        Item::Macro(m) if m.ident.as_ref().is_some_and(|id|id=="json")=>json_local_shadowed=true,
        Item::Type(t) if t.ident=="Value"=>value_local_shadowed=true,Item::Struct(t) if t.ident=="Value"=>value_local_shadowed=true,Item::Enum(t) if t.ident=="Value"=>value_local_shadowed=true,
        Item::Mod(m) if m.ident=="serde_json"=>return Err("E_SCOPE: local module shadows Rust JSON source ownership".into()),
        _=>{}
    }}
    if imports.contains_key("serde_json")&&!exact_import(&imports,"serde_json","serde_json"){return Err("E_SCOPE: aliased serde_json module requires independent source linkage".into());}
    let mut compiler=Compiler{imports,functions,pending:BTreeSet::new(),ambiguous,json_local_shadowed,value_local_shadowed,serial:0,cancel};
    if compiler.ambiguous.contains(&entry){return Err("E_SCOPE: ambiguous Rust entry declaration or cfg definitions".into());}
    let root=*compiler.functions.get(&entry).ok_or("E_SOURCE: original named Rust function absent")?;
    let parameters=compiler.signature(root)?;let env=parameters.iter().map(|n|(n.clone(),input(n))).collect::<BTreeMap<_,_>>();
    let body=compiler.block(&root.block,&env,0)?;let mut functions=BTreeMap::new();
    while let Some(name)=compiler.pending.pop_first(){compiler.check()?;if functions.contains_key(&name){continue;}
        let f=*compiler.functions.get(&name).ok_or("E_DEPENDENCY: owned Rust function missing")?;
        let parameters=compiler.signature(f)?;let env=parameters.iter().map(|n|(n.clone(),variable(n))).collect::<BTreeMap<_,_>>();
        let body=compiler.block(&f.block,&env,0)?;functions.insert(name,json!({"parameters":parameters,"body":body}));
    }
    let compiled=program(body,&functions);if admitted.saturating_add(super::resident_bytes(&compiled)?.saturating_mul(4))>memory{return Err("E_RESOURCE: native Rust semantic projection memory admission".into());}analysis::pure_closed(&compiled)?;
    let span=root.block.span().byte_range();let original_body=source.get(span.clone()).ok_or("E_SOURCE: Rust original body outside exact source bytes")?;
    Ok(json!({"state":"imported","schema":"asterion.control.rust-source-semantics/1","program":compiled,"binding":{
        "schema":"asterion.control.rust-source-binding/1","sourcePath":q["sourcePath"],"sourceSha256":raw_digest(source),"entry":entry,"parameters":parameters,
        "bodyStartByte":span.start,"bodyEndByte":span.end,"originalBody":original_body,"programDigest":digest("control.engineering.source",&compiled)?,
        "profile":"pure Rust JSON value constructor functions with owned calls, immutable bindings, value conditionals and exact JSON macro composition"},
        "semantics":analysis::analyze_program(&compiled,None)?,"parserAuthority":"native syn syntax from exact source bytes; Rust compiler/type-checker not invoked",
        "ambientModuleCodeExecuted":false,"generalRustEngineeringQualified":false,"publicationAuthorized":false}))
}
