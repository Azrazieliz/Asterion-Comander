//! Original implementation correction from a duplicated *effectful* native
//! IR expression. Reconstruct the IR constructor, single-evaluation binder,
//! private Rust method, and its actual mutable callers from selected source.
//! A candidate is an isolated source proposition, never a compiled result.
use super::*;
use quote::ToTokens;
use syn::{Expr,Item,ImplItem,ImplItemFn,Pat,Stmt,spanned::Spanned,visit::{self,Visit}};
type R<T>=Result<T,String>;
fn pin(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn raw_pin(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn ir_value<'a>(v:&'a Value,key:&str)->Option<&'a Value>{
 (v["op"]=="at"&&v["key"]["op"]=="const"&&v["key"]["value"]==key).then(||&v["value"])
}
fn has_mutation(v:&Value)->bool{
 if v["op"]=="const"{return false}
 if v["op"]=="source.container.method"&&matches!(v["method"].as_str(),Some("append"|"extend"|"insert"|"pop"|"remove"|"clear"|"reverse"|"sort"|"setdefault"|"update"|"popitem"))||
 matches!(v["op"].as_str(),Some("source.cell.write"|"source.container.assign"|"source.container.delete"|"source.container.augment")){return true}
 match v{Value::Array(a)=>a.iter().any(has_mutation),Value::Object(o)=>o.values().any(has_mutation),_=>false}
}
#[derive(Clone)]struct Duplication{predicate_literal:String,normalized_literal:String,retained_field:String,expression_pin:String,ir_path:Vec<Value>}
fn duplications(v:&Value,path:&mut Vec<Value>,out:&mut Vec<Duplication>){
 if v["op"]=="const"{return}
 if v["op"]=="if"&&v["then"]["op"]=="record"{
  let e=&v["else"];let c=&v["condition"];let t=&v["then"]["fields"];
  if let Some(args)=c["args"].as_array().filter(|v|v.len()==2){
   if let Some(repeated)=ir_value(&args[0],"kind").filter(|x|*x==e){let literal=args[1]["items"].as_array().and_then(|a|if a.len()==1{a[0]["value"].as_str()}else{None}).or_else(||args[1]["value"].as_str());
    let normalized=t["kind"]["value"].as_str();
    if let(Some(predicate_literal),Some(normalized_literal),Some(fields))=(literal,normalized,t.as_object()){
     if has_mutation(repeated){for (field,value) in fields{if ir_value(value,field)==Some(e){out.push(Duplication{predicate_literal:predicate_literal.into(),normalized_literal:normalized_literal.into(),retained_field:field.clone(),expression_pin:pin(e),ir_path:path.clone()});}}}
    }
   }
  }
 }
 match v{Value::Object(o)=>for(k,v)in o{path.push(json!(k));duplications(v,path,out);path.pop();},Value::Array(a)=>for(i,v)in a.iter().enumerate(){path.push(json!(i));duplications(v,path,out);path.pop();},_=>{}}
}
fn ty_value(t:&syn::Type)->bool{matches!(t,syn::Type::Path(p)if p.qself.is_none()&&p.path.segments.last().is_some_and(|s|s.ident=="Value"))}
fn parameter(p:&syn::FnArg)->Option<String>{let syn::FnArg::Typed(p)=p else{return None};let Pat::Ident(i)=p.pat.as_ref()else{return None};ty_value(&p.ty).then(||i.ident.to_string())}
fn name(e:&Expr)->Option<String>{match e{Expr::Path(p)if p.qself.is_none()&&p.path.segments.len()==1=>Some(p.path.segments[0].ident.to_string()),Expr::Paren(p)=>name(&p.expr),_=>None}}
fn single_expression(block:&syn::Block)->Option<&Expr>{match block.stmts.as_slice(){[Stmt::Expr(e,None)]=>Some(e),_=>None}}
fn type_owner(t:&syn::Type)->String{if let syn::Type::Path(p)=t{p.path.segments.last().map(|x|x.ident.to_string()).unwrap_or_default()}else{String::new()}}
fn compact(s:&str)->String{s.chars().filter(|c|!c.is_whitespace()).collect()}
#[derive(Clone)]struct Unit{path:String,source:String,sha:String,parsed:syn::File}
#[derive(Clone)]struct Helper{path:String,name:String,span:[usize;2],sha:String}
fn helper(unit:&Unit,f:&syn::ItemFn,form:&str)->Option<Helper>{
 let sp=f.span().byte_range();let exact=unit.source.get(sp.clone())?;let compact=compact(exact);
 let valid=match form{"if"=>f.sig.inputs.len()==3&&f.sig.inputs.iter().all(|p|parameter(p).is_some())&&compact.contains(r#"json!({"op":"if","condition":"#)&&compact.contains(r#""then":"#)&&compact.contains(r#""else":"#),"let"=>f.sig.inputs.len()==2&&compact.contains(r#"json!({"op":"let","bindings":"#)&&compact.contains(r#""body":"#),_=>false};
 valid.then(||Helper{path:unit.path.clone(),name:f.sig.ident.to_string(),span:[sp.start,sp.end],sha:unit.sha.clone()})
}
struct LiteralUse{strings:BTreeSet<String>,names:BTreeSet<String>}
impl<'a> Visit<'a> for LiteralUse{
 fn visit_lit_str(&mut self,s:&'a syn::LitStr){self.strings.insert(s.value());}
 fn visit_expr_path(&mut self,p:&'a syn::ExprPath){if p.qself.is_none()&&p.path.segments.len()==1{self.names.insert(p.path.segments[0].ident.to_string());}}
 fn visit_item(&mut self,_:&'a Item){}
}
fn use_of(e:&Expr)->LiteralUse{let mut v=LiteralUse{strings:BTreeSet::new(),names:BTreeSet::new()};v.visit_expr(e);v}
fn binder(unit:&Unit,f:&ImplItemFn,owner:&str)->Option<(String,Helper)>{
 let receiver=f.sig.receiver()?;if receiver.reference.is_none()||receiver.mutability.is_none()||f.sig.inputs.len()!=2||parameter(f.sig.inputs.iter().nth(1)?).is_none(){return None;}
 let syn::ReturnType::Type(_,t)=&f.sig.output else{return None};let syn::Type::Tuple(t)=t.as_ref()else{return None};if t.elems.len()!=2||!t.elems.iter().all(ty_value){return None;}
 let span=f.span().byte_range();let exact=unit.source.get(span.clone())?;let compact=compact(exact);
 if !(compact.contains(r#"json!({"name":"#)&&compact.contains(r#""value":"#)&&compact.contains("variable(&")){return None;}
 Some((owner.into(),Helper{path:unit.path.clone(),name:f.sig.ident.to_string(),span:[span.start,span.end],sha:unit.sha.clone()}))
}
fn owns_module(parent:&Unit,child:&Unit)->bool{
 if parent.path==child.path{return true;}
 let prefix=parent.path.rsplit_once('/').map(|(p,_)|p).unwrap_or("");
 let child_imports_super=child.parsed.items.iter().any(|i|matches!(i,Item::Use(u)if matches!(&u.tree,syn::UseTree::Path(p)if p.ident=="super"&&matches!(p.tree.as_ref(),syn::UseTree::Glob(_)))));
 if !child_imports_super{return false;}
 parent.parsed.items.iter().any(|i|{let Item::Mod(m)=i else{return false;};m.attrs.iter().any(|attr|{if !attr.path().is_ident("path"){return false;}let syn::Meta::NameValue(n)=&attr.meta else{return false;};let Some(relative)=(match &n.value{Expr::Lit(l)=>match &l.lit{syn::Lit::Str(v)=>Some(v.value()),_=>None},_=>None})else{return false;};
  let actual=if prefix.is_empty(){relative}else{format!("{prefix}/{relative}")};actual==child.path
 })})
}
struct Callers{name:String,rows:Vec<(String,[usize;2])>,unknown:bool}
impl<'a> Visit<'a> for Callers{
 fn visit_expr_method_call(&mut self,c:&'a syn::ExprMethodCall){
  if c.method==self.name{if name(&c.receiver).as_deref()!=Some("self"){self.unknown=true;}let sp=c.span().byte_range();self.rows.push((c.method.to_string(),[sp.start,sp.end]));}visit::visit_expr_method_call(self,c);
 }
 fn visit_expr_path(&mut self,p:&'a syn::ExprPath){if p.path.segments.last().is_some_and(|s|s.ident==self.name){self.unknown=true;}}
}
#[derive(Clone)]struct Match{unit:usize,owner:String,parameter:String,name:String,constructor:String,receiver:[usize;2],body:[usize;2],function:[usize;2],ir:Vec<Duplication>}
fn helper_json(h:&Helper)->Value{json!({"actualOriginalSourcePath":h.path,"actualOriginalSourceSha256":h.sha,"actualOriginalSourceSpan":h.span,"actualOriginalFunction":h.name})}
pub(super) fn propose(snapshot:&Value,observed:&Value,memory:u64,c:&AtomicBool)->R<Option<Value>>{
 let program=&observed["actualOriginalLoweredProgram"];let request=&observed["actualNativeExecutionRequest"];let outcome=&observed["actualObservedNativeExecution"];
 if program.is_null()||request["program"]!=*program||request["operation"]!="cognition.program.run"||outcome["state"]!="completed"||
  !outcome["receipt"]["sourceProgramDigest"].as_str().is_some_and(|r|r.len()==64)||observed["externalEffectsAuthorized"]!=false{return Ok(None)}
 let mut ir=vec![];duplications(program,&mut vec![],&mut ir);if ir.is_empty(){return Ok(None)}
 let mut units=vec![];let mut original_files=vec![];let mut extent=0u64;for f in snapshot["files"].as_array().into_iter().flatten(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original IR duplication source investigation".into())}
  let Some(path)=f["path"].as_str().filter(|p|p.ends_with(".rs"))else{continue};let Some(source)=f["source"].as_str()else{continue};let sha=raw_pin(source);
  if f["sha256"]!=sha{return Err("E_INTEGRITY: original native compiler source changed".into())}
  original_files.push((path.to_owned(),source.to_owned(),sha.clone()));
  let relevant=ir.iter().any(|d|source.contains(&format!("\"{}\"",d.predicate_literal))&&source.contains(&format!("\"{}\"",d.normalized_literal))&&source.contains(&format!("\"{}\"",d.retained_field)))||
    (source.contains("\"condition\"")&&source.contains("\"then\"")&&source.contains("\"else\"")&&source.contains("json!"))||
    (source.contains("\"bindings\"")&&source.contains("\"body\"")&&source.contains("json!"))||
    (source.contains("variable(&")&&source.contains("\"name\"")&&source.contains("\"value\""));
  if !relevant{continue;}

  extent=extent.saturating_add((source.len()as u64).saturating_mul(16));if extent>memory/3{return Ok(None)}
  let Ok(parsed)=syn::parse_file(source)else{continue;};units.push(Unit{path:path.into(),source:source.into(),sha,parsed});
 }
 let mut constructors=vec![];let mut scopes=vec![];let mut binders=vec![];
 for unit in &units{for item in &unit.parsed.items{match item{
  Item::Fn(f)=>{if let Some(h)=helper(unit,f,"if"){constructors.push(h);}if let Some(h)=helper(unit,f,"let"){scopes.push(h);}},
  Item::Impl(i)=>{let owner=type_owner(&i.self_ty);if i.trait_.is_none(){for f in &i.items{if let ImplItem::Fn(f)=f{if let Some(v)=binder(unit,f,&owner){binders.push(v);}}}}},
  _=>{}
 }}}
 
 let mut matches=vec![];
 for (unit_no,unit) in units.iter().enumerate(){for item in &unit.parsed.items{let Item::Impl(i)=item else{continue};if i.trait_.is_some(){continue;}let owner=type_owner(&i.self_ty);if owner.is_empty(){continue;}
  for f in &i.items{let ImplItem::Fn(f)=f else{continue};let Some(receiver)=f.sig.receiver()else{continue};if receiver.reference.is_none()||receiver.mutability.is_some()||!matches!(f.vis,syn::Visibility::Inherited)||f.sig.inputs.len()!=2{continue;}
   let Some(parameter)=parameter(f.sig.inputs.iter().nth(1).unwrap())else{continue};let syn::ReturnType::Type(_,output)=&f.sig.output else{continue};if !ty_value(output){continue;}
   let Some(Expr::Call(call))=single_expression(&f.block)else{continue};let Some(ctor_name)=name(&call.func)else{continue;};
   if call.args.len()!=3||name(&call.args[2]).as_deref()!=Some(parameter.as_str()){continue;}
   let available=constructors.iter().filter(|h|h.name==ctor_name&&units.iter().find(|p|p.path==h.path).is_some_and(|parent|owns_module(parent,unit))).collect::<Vec<_>>();if available.len()!=1{continue;}
   let condition=use_of(&call.args[0]);let branch=use_of(&call.args[1]);if !condition.names.contains(&parameter)||!branch.names.contains(&parameter){continue;}
   let witness=ir.iter().filter(|d|condition.strings.contains(&d.predicate_literal)&&branch.strings.contains(&d.normalized_literal)&&branch.strings.contains(&d.retained_field)).cloned().collect::<Vec<_>>();if witness.is_empty(){continue;}
   let recv=receiver.span().byte_range();let body=call.span().byte_range();let func=f.span().byte_range();matches.push(Match{unit:unit_no,owner:owner.clone(),parameter,name:f.sig.ident.to_string(),constructor:ctor_name,receiver:[recv.start,recv.end],body:[body.start,body.end],function:[func.start,func.end],ir:witness});
  }
 }}
 let [target]=matches.as_slice()else{return Ok(None)};let target_unit=&units[target.unit];
 let constructors=constructors.iter().filter(|h|h.name==target.constructor&&units.iter().find(|p|p.path==h.path).is_some_and(|p|owns_module(p,target_unit))).collect::<Vec<_>>();
 let [constructor]=constructors.as_slice()else{return Ok(None);};
 let scopes=scopes.iter().filter(|h|h.path==constructor.path).collect::<Vec<_>>();let [local]=scopes.as_slice()else{return Ok(None);};
 let Some((_,bind))=binders.iter().find(|(owner,h)|owner==&target.owner&&h.path==constructor.path)else{return Ok(None)};
 if binders.iter().filter(|(owner,h)|owner==&target.owner&&h.path==constructor.path).count()!=1{return Ok(None)}
 // Examine every additional source file containing the discovered private
 // method name; no caller is excluded merely by the initial source rank.
 for (path,source,sha) in &original_files{
  if units.iter().any(|u|u.path==*path)||!source.contains(&target.name){continue;}
  extent=extent.saturating_add((source.len()as u64).saturating_mul(16));if extent>memory/3{return Ok(None);}
  let Ok(parsed)=syn::parse_file(source)else{return Ok(None);};
  units.push(Unit{path:path.clone(),source:source.clone(),sha:sha.clone(),parsed});
 }
 let mut calls=vec![];for unit in &units{for item in &unit.parsed.items{let Item::Impl(i)=item else{continue};let owner=type_owner(&i.self_ty);
  for f in &i.items{let ImplItem::Fn(f)=f else{continue};if f.sig.ident==target.name&&owner==target.owner{continue;}let mut call=Callers{name:target.name.clone(),rows:vec![],unknown:false};call.visit_block(&f.block);
   if call.unknown{return Ok(None)}if !call.rows.is_empty(){
    if owner!=target.owner||f.sig.receiver().is_none_or(|r|r.reference.is_none()||r.mutability.is_none()){return Ok(None)}
    for(_,at)in call.rows{calls.push(json!({"actualOriginalCaller":f.sig.ident.to_string(),"actualOriginalCallerPath":unit.path,"actualOriginalSourceSpan":at,"actualOriginalCallerOwnsMutableCompilerReceiver":true}));}
   }
  }
 }}
 if calls.is_empty(){return Ok(None)}
 let unit=&units[target.unit];let Some(receiver)=unit.source.get(target.receiver[0]..target.receiver[1])else{return Ok(None)};if compact(receiver)!="&self"{return Ok(None)}
 let Some(original)=unit.source.get(target.body[0]..target.body[1])else{return Ok(None)};let mut fresh="__original_evaluation_binding".to_owned();while original.contains(&fresh)||target.parameter==fresh{fresh.push('_');}
 let replacement=format!("{{ let ({fresh}, {}) = self.{}({}); {}(vec![{fresh}], {original}) }}",target.parameter,bind.name,target.parameter,local.name);
 let mut after=unit.source.clone();after.replace_range(target.body[0]..target.body[1],&replacement);after.replace_range(target.receiver[0]..target.receiver[1],"&mut self");syn::parse_file(&after).map_err(|e|format!("E_SYNTAX: isolated single-evaluation source candidate: {e}"))?;
 let edits=json!([{"path":unit.path,"startByte":target.receiver[0],"endByte":target.receiver[1],"before":receiver,"after":"&mut self"},{"path":unit.path,"startByte":target.body[0],"endByte":target.body[1],"before":original,"after":replacement}]);
 let proof=json!({"actualOriginalSourceMethod":target.name,"actualOriginalSourcePath":unit.path,"actualOriginalSourceSha256":unit.sha,"actualOriginalSourceDeclarationSpan":target.function,"actualOriginalConditionalConstructor":helper_json(constructor),"actualAcquiredSingleEvaluationScopeConstructor":helper_json(local),"actualAcquiredCompilerLocalBindingMechanism":helper_json(bind),"actualOriginalMutableCallerSourceWitnesses":calls,"actualOriginalDuplicatedNativeIRWitnesses":target.ir.iter().map(|d|json!({"actualOriginalSourceProgramIRPath":d.ir_path,"actualDuplicateEffectfulExpressionSha256":d.expression_pin,"actualOriginalPredicateLiteral":d.predicate_literal,"actualOriginalNormalizedLiteral":d.normalized_literal,"actualOriginalRetainedField":d.retained_field})).collect::<Vec<_>>(),"actualOriginalObservedExecutionReceipt":outcome["receipt"],"actualOriginalObservedExecutionOutputDigest":pin(&outcome["result"]),"actualOriginalNativeExecutionRequestDigest":pin(request),"actualOriginalSelectedRustSourceCallerSearchCount":original_files.len(),"actualOriginalObservedExecutionOutputDigest":pin(&outcome["result"]),"actualOriginalNativeExecutionRequestDigest":pin(request),"actualOriginalMethodExternalSignatureNotChanged":true,"actualOriginalRuntimeDefectOrRepairQualificationStillRequiresIndependentExecution":true});
 Ok(Some(json!({"schema":"asterion.control.native-single-evaluation-source-repair-candidate/1","state":"native-original-source-repair-candidate-unverified","actualOriginalNativeProgramSha256":pin(program),"actualExactSourceEdits":edits,"actualOriginalSourceSingleEvaluationProof":proof,"path":unit.path,"beforeSha256":unit.sha,"afterSha256":raw_pin(&after),"candidateSource":after,"actualIndependentCompilerExecutionRequired":true,"actualIndependentBehavioralQualificationRequired":true,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false})))
}
