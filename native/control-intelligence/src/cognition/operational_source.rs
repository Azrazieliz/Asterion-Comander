//! Derive declared native dispatch behavior from original built source bytes,
//! not a manually maintained capability list. Structural analysis does not
//! imply execution, availability or independent qualification.
use serde_json::{json,Value};
use std::collections::BTreeMap;
use syn::{Expr,ExprBinary,ExprMethodCall,ExprMatch,Pat,Lit,Item,visit::Visit};
use syn::spanned::Spanned;
#[path="operational_source/route_graph.rs"] mod route_graph;
fn is_operation(e:&Expr)->bool{match e{Expr::Path(p)=>p.path.segments.last().is_some_and(|s|s.ident=="op"||s.ident=="operation"),Expr::Try(t)=>is_operation(&t.expr),Expr::Call(c)=>matches!(c.func.as_ref(),Expr::Path(p) if p.path.segments.last().is_some_and(|s|s.ident=="field"))&&c.args.last().and_then(literal).as_deref()==Some("operation"),_=>false}}
fn literal(e:&Expr)->Option<String>{if let Expr::Lit(l)=e{if let Lit::Str(s)=&l.lit{return Some(s.value());}}None}
struct Dispatch{exact:BTreeMap<String,Value>,prefix:BTreeMap<String,Value>}
impl Dispatch{fn record(&mut self,operation:String,kind:&str,line:usize){if operation.is_empty()||!operation.bytes().all(|v|v.is_ascii_alphanumeric()||matches!(v,b'.'|b'_'|b'-')){return;}let map=if kind=="exact"{&mut self.exact}else{&mut self.prefix};map.entry(operation.clone()).or_insert(json!({"operationIdentity":operation,"dispatchKind":kind,"sourceLine":line,"sourceDeclaredOnly":true}));}}
fn pattern_values(pattern:&Pat,out:&mut Vec<String>){match pattern{Pat::Lit(l)=>if let Lit::Str(s)=&l.lit{out.push(s.value());},Pat::Or(o)=>for p in &o.cases{pattern_values(p,out);},_=>{}}}
impl<'ast> Visit<'ast> for Dispatch{
 fn visit_expr_match(&mut self,node:&'ast ExprMatch){if is_operation(&node.expr){for arm in &node.arms{let mut values=Vec::new();pattern_values(&arm.pat,&mut values);for value in values{self.record(value,"exact",arm.span().start().line);}}}syn::visit::visit_expr_match(self,node);}
 fn visit_expr_binary(&mut self,node:&'ast ExprBinary){if matches!(&node.op,syn::BinOp::Eq(_)){if is_operation(&node.left){if let Some(value)=literal(&node.right){self.record(value,"exact",node.span().start().line);}}else if is_operation(&node.right){if let Some(value)=literal(&node.left){self.record(value,"exact",node.span().start().line);}}}syn::visit::visit_expr_binary(self,node);}
 fn visit_expr_method_call(&mut self,node:&'ast ExprMethodCall){if node.method=="starts_with"&&is_operation(&node.receiver)&&node.args.len()==1{if let Some(value)=node.args.first().and_then(literal){self.record(value,"prefix",node.span().start().line);}}syn::visit::visit_expr_method_call(self,node);}
}
pub(super) fn analyze(source:&Value,index_identity:&Value)->Result<Value,String>{
 let content=source["content"].as_str().ok_or("E_TYPE: original built dispatch source text")?;let sha=asterion_store::persistence::hash(content.as_bytes());if source["sha256"]!=sha||source["identity"]!=*index_identity||source["bytes"]!=content.len(){return Err("E_INTEGRITY: built dispatch source identity changed".into());}
 let path=source["path"].as_str().ok_or("E_TYPE: original built source path")?;let parsed=syn::parse_file(content).map_err(|e|format!("E_SOURCE: built Rust dispatch source {e}"))?;let mut result=Dispatch{exact:BTreeMap::new(),prefix:BTreeMap::new()};for item in &parsed.items{if let Item::Fn(f)=item{if matches!(f.sig.ident.to_string().as_str(),"execute"|"execute_cancelable"){result.visit_block(&f.block);}}}
 let rows=result.exact.into_values().chain(result.prefix.into_values()).collect::<Vec<_>>();let behavior=route_graph::analyze(&parsed,path);Ok(json!({"schema":"asterion.control.own-source-dispatch-evidence/1","builtSourcePath":path,"builtSourceSha256":sha,"builtSourceIndexIdentity":index_identity,"declaredDispatchCount":rows.len(),"declaredDispatches":rows,"actualSourceBehaviorGraph":behavior,"actualExecutionEstablished":false,"independentQualificationEstablished":false}))
}
