//! Reconstruct source-declared dispatch-to-handler and control dependency
//! structure from the actual admitted Rust source. A source-described guard
//! is not a measured runtime condition, and a call in a closure or branch
//! is not an assertion that the call has occurred.
use super::*;use quote::ToTokens;use syn::{Block,ExprIf,ExprClosure,ExprReturn,ExprTry,ExprCall,ExprMacro,Arm,Token};
use syn::parse::{Parse,ParseStream};
fn syntax<T:ToTokens>(v:&T)->String{v.to_token_stream().to_string()}
fn position<T:Spanned>(v:&T)->Value{let span=v.span();let a=span.start();let b=span.end();json!({"line":a.line,"column":a.column,"endLine":b.line,"endColumn":b.column})}
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
struct Matches{value:Expr,pattern:Pat,guard:Option<Expr>}
impl Parse for Matches{fn parse(input:ParseStream<'_>)->syn::Result<Self>{let value=input.parse()?;input.parse::<Token![,]>()?;let pattern=Pat::parse_multi_with_leading_vert(input)?;let guard=if input.peek(Token![if]){input.parse::<Token![if]>()?;Some(input.parse()?)}else{None};if input.peek(Token![,]){input.parse::<Token![,]>()?;}Ok(Self{value,pattern,guard})}}
/// Signed route selection recognizes actual operation comparisons and
/// structural matcher patterns. Complex non-operation guards remain
/// exact source syntax, never a manufactured permission decision.
fn dispatches(condition:&Expr)->Vec<(String,String)>{
 match condition{
  Expr::Binary(b) if matches!(&b.op,syn::BinOp::Eq(_))=>{if is_operation(&b.left){literal(&b.right).map(|v|vec![(v,"exact".into())]).unwrap_or_default()}else if is_operation(&b.right){literal(&b.left).map(|v|vec![(v,"exact".into())]).unwrap_or_default()}else{vec![]}},
  Expr::Binary(b) if matches!(&b.op,syn::BinOp::And(_)|syn::BinOp::Or(_))=>{let mut result=dispatches(&b.left);result.extend(dispatches(&b.right));result},
  Expr::MethodCall(m) if m.method=="starts_with"&&is_operation(&m.receiver)&&m.args.len()==1=>m.args.first().and_then(literal).map(|v|vec![(v,"prefix".into())]).unwrap_or_default(),
  Expr::Macro(m) if m.mac.path.is_ident("matches")=>syn::parse2::<Matches>(m.mac.tokens.clone()).ok().filter(|v|is_operation(&v.value)).map(|v|{let mut out=vec![];pattern_values(&v.pattern,&mut out);out.into_iter().map(|x|(x,"exact-pattern".into())).collect()}).unwrap_or_default(),
  Expr::Paren(p)=>dispatches(&p.expr),Expr::Group(p)=>dispatches(&p.expr),_=>vec![],
 }
}
#[derive(Default)]struct Behavior{guards:Vec<Value>,calls:Vec<Value>,returns:Vec<Value>,failure_paths:Vec<Value>,context:Vec<Value>,functions:BTreeMap<String,Value>}
impl Behavior{
 fn body(&self)->Value{json!({"declaredGuardAlternatives":self.guards,"declaredCallEdges":self.calls,"declaredReturnPaths":self.returns,"declaredFalliblePropagationPaths":self.failure_paths,"actualRuntimeBranchSelectionEstablished":false})}
 fn edge<T:Spanned>(&mut self,callee:String,node:&T,kind:&str){self.calls.push(json!({"callee":callee,"callKind":kind,"sourceSpan":position(node),"actualSourceControlContext":self.context,"runtimeInvocationEstablished":false}));}
}
impl<'a> Visit<'a> for Behavior{
 fn visit_expr_if(&mut self,node:&'a ExprIf){let guard=json!({"conditionSyntax":syntax(&node.cond),"sourceSpan":position(&*node.cond),"kind":"conditional-branch","runtimeConditionValueEstablished":false});self.guards.push(guard.clone());self.visit_expr(&node.cond);self.context.push(json!({"guard":guard,"branch":"then"}));self.visit_block(&node.then_branch);self.context.pop();if let Some((_,expr))=&node.else_branch{self.context.push(json!({"guard":guard,"branch":"else"}));self.visit_expr(expr);self.context.pop();}}
 fn visit_expr_match(&mut self,node:&'a ExprMatch){self.visit_expr(&node.expr);for arm in &node.arms{let guard=json!({"subjectSyntax":syntax(&node.expr),"patternSyntax":syntax(&arm.pat),"guardSyntax":arm.guard.as_ref().map(|(_,e)|syntax(e)),"sourceSpan":position(arm),"kind":"pattern-branch","runtimeConditionValueEstablished":false});self.guards.push(guard.clone());self.context.push(guard);if let Some((_,e))=&arm.guard{self.visit_expr(e);}self.visit_expr(&arm.body);self.context.pop();}}
 fn visit_expr_closure(&mut self,node:&'a ExprClosure){self.context.push(json!({"kind":"nested-callback-body","sourceSpan":position(node),"callbackInvocationEstablished":false}));self.visit_expr(&node.body);self.context.pop();}
 fn visit_expr_call(&mut self,node:&'a ExprCall){self.edge(syntax(&*node.func),node,"function");if matches!(node.func.as_ref(),Expr::Path(p)if p.path.segments.last().is_some_and(|s|s.ident=="Err")){self.failure_paths.push(json!({"kind":"explicit-error-construction","expressionSyntax":syntax(node),"sourceSpan":position(node),"actualSourceControlContext":self.context,"actualFailureOccurred":false}));}syn::visit::visit_expr_call(self,node);}
 fn visit_expr_method_call(&mut self,node:&'a ExprMethodCall){self.edge(format!("{}.{}",syntax(&*node.receiver),node.method),node,"method");syn::visit::visit_expr_method_call(self,node);}
 fn visit_expr_return(&mut self,node:&'a ExprReturn){self.returns.push(json!({"expressionSyntax":node.expr.as_ref().map(|v|syntax(v)),"sourceSpan":position(node),"actualSourceControlContext":self.context,"actualReturnObserved":false}));syn::visit::visit_expr_return(self,node);}
 fn visit_expr_try(&mut self,node:&'a ExprTry){self.failure_paths.push(json!({"kind":"fallible-computation-propagates-failure","expressionSyntax":syntax(&*node.expr),"sourceSpan":position(node),"actualSourceControlContext":self.context,"actualFailureOccurred":false}));syn::visit::visit_expr_try(self,node);}
}
struct Routes{rows:Vec<Value>,context:Vec<Value>,function:String,path:String}
impl Routes{
 fn emit(&mut self,operation:&str,kind:&str,guard:Value,behavior:Behavior,span:Value){if operation.is_empty(){return;}let mut body=json!({"operationIdentity":operation,"dispatchKind":kind,"actualSourceDispatchFunction":self.function,"actualSourcePath":self.path,"sourceSpan":span,"actualOriginalDispatchGuard":guard,"actualEnclosingSourceGuardPath":self.context,"declaredBehavior":behavior.body(),"actualRuntimeInvocationEstablished":false,"actualIndependentQualificationEstablished":false});body["sourceRouteDigest"]=json!(hash(&body));if !self.rows.contains(&body){self.rows.push(body);}}
 fn branch(&mut self,node:&ExprIf){let routes=dispatches(&node.cond);if routes.is_empty(){return;}for(operation,kind)in routes{let mut b=Behavior::default();b.visit_block(&node.then_branch);self.emit(&operation,&kind,json!({"conditionSyntax":syntax(&node.cond),"sourceSpan":position(&*node.cond)}),b,position(node));}}
 fn arm(&mut self,node:&ExprMatch,arm:&Arm){if !is_operation(&node.expr){return;}let mut values=vec![];pattern_values(&arm.pat,&mut values);for operation in values{let mut b=Behavior::default();b.visit_expr(&arm.body);self.emit(&operation,"exact-pattern",json!({"subjectSyntax":syntax(&node.expr),"patternSyntax":syntax(&arm.pat),"guardSyntax":arm.guard.as_ref().map(|(_,e)|syntax(e)),"sourceSpan":position(arm)}),b,position(arm));}}
}
impl<'a> Visit<'a> for Routes{
 fn visit_expr_if(&mut self,node:&'a ExprIf){self.branch(node);self.visit_expr(&node.cond);self.context.push(json!({"conditionSyntax":syntax(&node.cond),"branch":"then"}));self.visit_block(&node.then_branch);self.context.pop();if let Some((_,e))=&node.else_branch{self.context.push(json!({"conditionSyntax":syntax(&node.cond),"branch":"else"}));self.visit_expr(e);self.context.pop();}}
 fn visit_expr_match(&mut self,node:&'a ExprMatch){self.visit_expr(&node.expr);for arm in &node.arms{self.arm(node,arm);self.context.push(json!({"subjectSyntax":syntax(&node.expr),"patternSyntax":syntax(&arm.pat),"guardSyntax":arm.guard.as_ref().map(|(_,e)|syntax(e))}));self.visit_expr(&arm.body);self.context.pop();}}
 fn visit_expr_closure(&mut self,node:&'a ExprClosure){self.context.push(json!({"kind":"nested-callback-body","callbackInvocationEstablished":false}));self.visit_expr(&node.body);self.context.pop();}
}
/// Source functions and their exact outgoing dependency paths are also
/// available when the owner-admitted original handler file is present;
/// the resolver must not invent a missing callee implementation.
pub(super) fn analyze(file:&syn::File,path:&str)->Value{
 let mut routes=Routes{rows:vec![],context:vec![],function:String::new(),path:path.into()};let mut functions=vec![];for item in &file.items{if let Item::Fn(f)=item{let name=f.sig.ident.to_string();routes.function=name.clone();if matches!(name.as_str(),"execute"|"execute_cancelable"){routes.visit_block(&f.block);let mut entry=json!({"actualSourceFunction":name,"actualSourcePath":path,"actualSourceSignature":syntax(&f.sig),"sourceSpan":position(f),"actualSourceDispatchRouteDigests":routes.rows.iter().filter(|r|r["actualSourceDispatchFunction"]==name.as_str()).map(|r|&r["sourceRouteDigest"]).collect::<Vec<_>>(),"actualRuntimeInvocationEstablished":false,"actualIndependentQualificationEstablished":false});entry["sourceFunctionDigest"]=json!(hash(&entry));functions.push(entry);continue;}let mut body=Behavior::default();body.visit_block(&f.block);let mut entry=json!({"actualSourceFunction":name,"actualSourcePath":path,"actualSourceSignature":syntax(&f.sig),"sourceSpan":position(f),"declaredBehavior":body.body(),"actualRuntimeInvocationEstablished":false,"actualIndependentQualificationEstablished":false});entry["sourceFunctionDigest"]=json!(hash(&entry));functions.push(entry);}}
 json!({"actualSourceDispatchRoutes":routes.rows,"actualSourceFunctions":functions,"actualSourceBehaviorNotRuntimeProof":true})
}
