//! Exact Rust syntax projection through syn; no compilation, macro expansion,
//! build scripts, dynamic dispatch, or target execution is performed.
use proc_macro2::Span;
use serde_json::{json,Value};
use syn::{spanned::Spanned,visit::{self,Visit}};
use std::sync::atomic::{AtomicBool,Ordering};

struct Graph<'a>{
    path:&'a str,source:&'a str,cancel:&'a AtomicBool,
    symbols:Vec<Value>,calls:Vec<Value>,imports:Vec<Value>,parents:Vec<String>,caller:Option<String>,error:Option<String>,memory:u64,resident:u64,
}
impl<'a> Graph<'a>{
    fn live(&mut self)->bool{
        if self.cancel.load(Ordering::Acquire){self.error=Some("E_CANCELLED: native Rust source parse graph".into());}
        self.error.is_none()
    }
    fn admit(&mut self,row:&Value)->bool{
        let bytes=serde_json::to_vec(row).map_or(u64::MAX,|value|(value.len()as u64).saturating_mul(4).saturating_add(256));
        let next=self.resident.saturating_add(bytes);
        if next>self.memory{self.error=Some("E_RESOURCE: native Rust source graph output admission".into());false}else{self.resident=next;true}
    }
    fn span(&mut self,span:Span)->Option<(usize,usize,usize,usize)>{
        let range=span.byte_range();let line=span.start().line;let last=span.end().line;
        if range.start>range.end||range.end>self.source.len()||!self.source.is_char_boundary(range.start)||!self.source.is_char_boundary(range.end)||line==0||last<line{
            self.error=Some("E_SOURCE: Rust syntax span outside exact original bytes".into());return None;
        }
        Some((range.start,range.end,line,last))
    }
    fn symbol(&mut self,name:String,kind:&str,span:Span,body:bool,callable:bool,attributes:&[syn::Attribute],f:impl FnOnce(&mut Self)){
        if !self.live(){return;}
        let Some((start,end,line,last))=self.span(span)else{return;};
        let id=asterion_store::persistence::hash(format!("{}:{start}:{name}:{kind}",self.path).as_bytes());
        let attributes=attributes.iter().map(|attribute|path_name(attribute.path())).collect::<Vec<_>>();
        let row=json!({"id":id,"name":name,"kind":kind,"path":self.path,"line":line,"end_line":last,
            "byte_start":start,"byte_end":end,"parent":self.parents.last(),"has_body":body,"attributes":attributes,
            "syntaxAuthority":"native Rust syntax; conditional compilation not evaluated"});
        if !self.admit(&row){return;}self.symbols.push(row);
        self.parents.push(id.clone());let prior=self.caller.take();if callable{self.caller=Some(id);}
        f(self);self.caller=prior;self.parents.pop();
    }
    fn call(&mut self,target:String,qualifier:Option<String>,span:Span,kind:&str){
        if !self.live(){return;}
        let Some(caller)=self.caller.clone()else{return;};let Some((start,end,line,_))=self.span(span)else{return;};
        let row=json!({"caller":caller,"target":target,"qualifier":qualifier,"path":self.path,"line":line,
            "byte_start":start,"byte_end":end,"callKind":kind,"evidence":"native parsed invocation syntax","resolution":"unresolved"});
        if self.admit(&row){self.calls.push(row);}
    }
    fn dependency(&mut self,target:String,alias:Option<String>,span:Span,kind:&str){
        if !self.live(){return;}let Some((start,end,line,_))=self.span(span)else{return;};
        let row=json!({"path":self.path,"line":line,"byte_start":start,"byte_end":end,"target":target,"alias":alias,
            "kind":kind,"owner":self.parents.last(),"evidence":"native parsed declaration; runtime binding not established"});
        if self.admit(&row){self.imports.push(row);}
    }
    fn use_tree(&mut self,tree:&syn::UseTree,prefix:&str){
        if !self.live(){return;}
        match tree{
            syn::UseTree::Path(path)=>self.use_tree(&path.tree,&format!("{prefix}{}::",path.ident)),
            syn::UseTree::Name(name)=>self.dependency(format!("{prefix}{}",name.ident),None,name.span(),"use"),
            syn::UseTree::Rename(rename)=>self.dependency(format!("{prefix}{}",rename.ident),Some(rename.rename.to_string()),rename.span(),"use"),
            syn::UseTree::Glob(glob)=>self.dependency(format!("{prefix}*"),None,glob.span(),"use-glob"),
            syn::UseTree::Group(group)=>for item in &group.items{self.use_tree(item,prefix);},
        }
    }
}
fn path_name(path:&syn::Path)->String{
    format!("{}{}",if path.leading_colon.is_some(){"::"}else{""},path.segments.iter().map(|s|s.ident.to_string()).collect::<Vec<_>>().join("::"))
}
fn type_name(ty:&syn::Type)->String{if let syn::Type::Path(path)=ty{path_name(&path.path)}else{"<structured type>".into()}}
impl<'ast> Visit<'ast> for Graph<'_>{
    fn visit_expr(&mut self,node:&'ast syn::Expr){if self.live(){visit::visit_expr(self,node);}}
    fn visit_item(&mut self,node:&'ast syn::Item){if self.live(){visit::visit_item(self,node);}}
    fn visit_item_fn(&mut self,node:&'ast syn::ItemFn){self.symbol(node.sig.ident.to_string(),"function",node.span(),true,true,&node.attrs,|g|visit::visit_item_fn(g,node));}
    fn visit_impl_item_fn(&mut self,node:&'ast syn::ImplItemFn){self.symbol(node.sig.ident.to_string(),"function",node.span(),true,true,&node.attrs,|g|visit::visit_impl_item_fn(g,node));}
    fn visit_trait_item_fn(&mut self,node:&'ast syn::TraitItemFn){self.symbol(node.sig.ident.to_string(),"function",node.span(),node.default.is_some(),node.default.is_some(),&node.attrs,|g|visit::visit_trait_item_fn(g,node));}
    fn visit_foreign_item_fn(&mut self,node:&'ast syn::ForeignItemFn){self.symbol(node.sig.ident.to_string(),"function",node.span(),false,false,&node.attrs,|g|visit::visit_foreign_item_fn(g,node));}
    fn visit_item_impl(&mut self,node:&'ast syn::ItemImpl){
        let ty=type_name(&node.self_ty);let name=if let Some((_,path,_))=&node.trait_{format!("{} for {ty}",path_name(path))}else{ty};
        self.symbol(name,"impl",node.span(),true,false,&node.attrs,|g|visit::visit_item_impl(g,node));
    }
    fn visit_item_trait(&mut self,node:&'ast syn::ItemTrait){self.symbol(node.ident.to_string(),"trait",node.span(),true,false,&node.attrs,|g|visit::visit_item_trait(g,node));}
    fn visit_item_struct(&mut self,node:&'ast syn::ItemStruct){self.symbol(node.ident.to_string(),"struct",node.span(),true,false,&node.attrs,|g|visit::visit_item_struct(g,node));}
    fn visit_item_enum(&mut self,node:&'ast syn::ItemEnum){self.symbol(node.ident.to_string(),"enum",node.span(),true,false,&node.attrs,|g|visit::visit_item_enum(g,node));}
    fn visit_item_union(&mut self,node:&'ast syn::ItemUnion){self.symbol(node.ident.to_string(),"union",node.span(),true,false,&node.attrs,|g|visit::visit_item_union(g,node));}
    fn visit_item_type(&mut self,node:&'ast syn::ItemType){self.symbol(node.ident.to_string(),"type",node.span(),false,false,&node.attrs,|g|visit::visit_item_type(g,node));}
    fn visit_item_const(&mut self,node:&'ast syn::ItemConst){self.symbol(node.ident.to_string(),"constant",node.span(),true,false,&node.attrs,|g|visit::visit_item_const(g,node));}
    fn visit_item_static(&mut self,node:&'ast syn::ItemStatic){self.symbol(node.ident.to_string(),"static",node.span(),true,false,&node.attrs,|g|visit::visit_item_static(g,node));}
    fn visit_item_mod(&mut self,node:&'ast syn::ItemMod){
        let inline=node.content.is_some();if !inline{self.dependency(node.ident.to_string(),None,node.span(),"module-declaration");}
        self.symbol(node.ident.to_string(),"module",node.span(),inline,false,&node.attrs,|g|visit::visit_item_mod(g,node));
    }
    fn visit_item_use(&mut self,node:&'ast syn::ItemUse){self.use_tree(&node.tree,if node.leading_colon.is_some(){"::"}else{""});}
    fn visit_expr_call(&mut self,node:&'ast syn::ExprCall){
        let (target,qualifier)=if let syn::Expr::Path(path)=node.func.as_ref(){
            let segments=path.path.segments.iter().map(|s|s.ident.to_string()).collect::<Vec<_>>();
            let target=segments.last().cloned().unwrap_or_else(||"<dynamic callable>".into());
            let qualifier=if segments.len()>1{Some(segments[..segments.len()-1].join("::"))}else{None};(target,qualifier)
        }else{("<dynamic callable>".into(),None)};
        self.call(target,qualifier,node.span(),"expression-call");if self.live(){visit::visit_expr_call(self,node);}
    }
    fn visit_expr_method_call(&mut self,node:&'ast syn::ExprMethodCall){
        let qualifier=if let syn::Expr::Path(path)=node.receiver.as_ref(){Some(path_name(&path.path))}else{None};
        self.call(node.method.to_string(),qualifier,node.span(),"method-call");if self.live(){visit::visit_expr_method_call(self,node);}
    }
    fn visit_macro(&mut self,node:&'ast syn::Macro){self.dependency(path_name(&node.path),None,node.span(),"opaque-macro");}
}
pub(super) fn analyze(source:&str,path:&str,memory:u64,cancel:&AtomicBool)->Result<(Vec<Value>,Vec<Value>,Vec<Value>),String>{
    let estimate=(source.len()as u64).saturating_mul(96).saturating_add(65536);
    if estimate>memory{return Err("E_RESOURCE: native Rust syntax graph memory admission".into());}
    if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native Rust source syntax".into());}
    // Avoid handing a deeply nested untrusted file to a recursive parser on
    // the phone's finite native stack. The original source remains retained.
    let tokens=super::tokens(source,"rust",cancel)?;let mut nesting=0usize;
    for token in &tokens{match token.word.as_str(){"("|"["|"{"=>{nesting+=1;if nesting>512{return Err("E_RESOURCE: native Rust parser stack admission".into());}},")"|"]"|"}"=>nesting=nesting.saturating_sub(1),_=>{}}}
    drop(tokens);
    let parsed=syn::parse_file(source).map_err(|error|format!("E_SOURCE: native Rust syntax: {error}"))?;
    let mut graph=Graph{path,source,cancel,symbols:vec![],calls:vec![],imports:vec![],parents:vec![],caller:None,error:None,memory,resident:estimate};graph.visit_file(&parsed);
    if let Some(error)=graph.error{return Err(error);}
    Ok((graph.symbols,graph.calls,graph.imports))
}
