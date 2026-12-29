//! Attach genuinely newly constructed native computation to an original
//! owned Rust callable through its source-declared ABI and actual crate
//! module layout, even when the old implementation cannot be translated by
//! the native interpreter. Unknown original effect semantics produce an
//! isolated typed companion, not a bypass of existing behavior. Every
//! candidate remains subject to real compiler and independent owner review.
use super::*;
use super::super::operator_synthesis::{typed_input_expr,target_result,JSON_BRIDGE,sensitive};
use super::super::super::{analysis,mechanism_rust,rust_linker,source_projection};
use syn::{spanned::Spanned,visit::{self,Visit},Item,Expr,Pat};
use quote::ToTokens;

fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native source ABI mechanism attachment".into())}else{Ok(())}}
fn exact_source_path(expr:&Expr)->Option<(String,Vec<String>)>{match expr{
 Expr::Path(p)if p.qself.is_none()&&p.path.segments.len()==1=>Some((p.path.segments[0].ident.to_string(),vec![])),
 Expr::Index(v)=>{let(mut root,mut path)=exact_source_path(&v.expr)?;let Expr::Lit(l)=v.index.as_ref()else{return None;};let syn::Lit::Str(k)=&l.lit else{return None;};path.push(k.value());Some((std::mem::take(&mut root),path))},
 Expr::MethodCall(v)if v.method=="get"&&v.args.len()==1=>{let(root,mut path)=exact_source_path(&v.receiver)?;let Expr::Lit(l)=v.args.first()?else{return None;};let syn::Lit::Str(k)=&l.lit else{return None;};path.push(k.value());Some((root,path))},
 Expr::Paren(v)=>exact_source_path(&v.expr),Expr::Group(v)=>exact_source_path(&v.expr),_=>None,
}}
#[derive(Default)]struct JsonPaths{rows:BTreeMap<(String,Vec<String>),Vec<(usize,usize)>>}
impl<'a> Visit<'a> for JsonPaths{
 fn visit_expr(&mut self,v:&'a Expr){if let Some((root,path))=exact_source_path(v).filter(|(_,p)|!p.is_empty()){let range=v.span().byte_range();self.rows.entry((root,path)).or_default().push((range.start,range.end));}visit::visit_expr(self,v);}
}
#[derive(Clone)]struct Binding{name:String,param:String,path:Vec<String>,expr:String,proof:Value}
fn structural_guard(s:&Value,v:&str)->Option<String>{
 let positive=match s["kind"].as_str()?{
  "any"=>"true".into(),"null"=>format!("matches!({v},V::Null)"),"boolean"=>format!("matches!({v},V::Bool(_))"),"string"=>format!("matches!({v},V::Text(_))"),"number"=>format!("matches!({v},V::Int(_)|V::UInt(_)|V::Float(_))"),
  "integer"=>format!("matches!({v},V::Int(x) if *x >= {}i64 && *x <= {}i64)",s["minimum"].as_i64().unwrap_or(i64::MIN),s["maximum"].as_i64().unwrap_or(i64::MAX)),
  "unsignedInteger"=>{let lo=s["minimum"].as_u64().unwrap_or(0);let hi=s["maximum"].as_u64().unwrap_or(u64::MAX);format!("match {v}{{V::Int(x)=>u64::try_from(*x).is_ok_and(|n|n>={lo}u64&&n<={hi}u64),V::UInt(x)=>*x>={lo}u64&&*x<={hi}u64,_=>false}}")},
  "array"=>{let length=s.get("length").and_then(Value::as_u64).map(|n|format!("u64::try_from(items.len()).is_ok_and(|n|n=={n}u64)&&")).unwrap_or_default();format!("match {v}{{V::List(items)=>{length}items.iter().all(|nested|{}),_=>false}}",structural_guard(&s["items"],"nested")?)},
  "record"=>{let fields=s["fields"].as_object()?;let mut clauses=vec![];for(k,t)in fields{let check=structural_guard(t,"nested")?;clauses.push(if source_projection::record_field_optional(s,k){format!("fields.get({k:?}).is_none_or(|nested|{check})")}else{format!("fields.get({k:?}).is_some_and(|nested|{check})")});}
   if s["additional"]==false{clauses.push(if fields.is_empty(){"fields.is_empty()".into()}else{format!("fields.keys().all(|k|matches!(k.as_str(),{}))",fields.keys().map(|k|format!("{k:?}")).collect::<Vec<_>>().join("|"))});}
   format!("match {v}{{V::Record(fields)=>{},_=>false}}",if clauses.is_empty(){"true".into()}else{clauses.join("&&")})},
  "union"=>{let rows=s["options"].as_array()?.iter().map(|t|structural_guard(t,v)).collect::<Option<Vec<_>>>()?;if rows.is_empty(){return None;}rows.join("||")},
  _=>return None,
 };Some(format!("({positive})"))
}
fn native_arg(ty:&str,name:&str,module:&str)->Option<String>{
 match ty{"ValueVector"|"ValueSlice"=>Some(format!("{module}::V::List({name}.iter().map({module}::from_json).collect::<::std::result::Result<Vec<_>,String>>()?)")),_=>typed_input_expr(ty,name,module)}
}
fn projections(function:&syn::ItemFn,signature:&Value,input:&Value,module:&str,source:&str,b:&mut Budget,c:&AtomicBool)->R<(Vec<Vec<Binding>>,bool)>{
 let Some(params)=signature["parameters"].as_object()else{return Ok((vec![],true));};if input["kind"]!="record"{return Ok((vec![],true));}let Some(fields)=input["fields"].as_object()else{return Ok((vec![],true));};
 let mut paths=JsonPaths::default();paths.visit_block(&function.block);let mut slots=vec![];
 for(name,shape)in fields{stop(c)?;b.spend(1,1)?;let mut options=vec![];
  if let Some(ty)=params.get(name).and_then(Value::as_str){if let Some(expr)=native_arg(ty,name,module){let actual=&signature["inputProjection"]["shape"]["fields"][name];let compatible=actual["kind"]=="any"||shape["kind"]=="any"||control_source_compiler::value_projection::implies(actual,shape).unwrap_or(false)||control_source_compiler::value_projection::implies(shape,actual).unwrap_or(false);if compatible{options.push(Binding{name:name.clone(),param:name.clone(),path:vec![],expr,proof:json!({"actualOriginalTypedFormal":name,"actualOriginalStaticFormalShape":actual,"actualOriginalExactFormalRoleIdentity":true,"actualCandidateRequiredShape":shape})});}}}
  for((param,path),sites)in &paths.rows{stop(c)?;b.spend(1,1)?;if path.last()!=Some(name)||!matches!(params.get(param).and_then(Value::as_str),Some("Value"|"BorrowedValue")){continue;}
   let mut projection=if params[param]=="Value"{format!("&{param}")}else{param.clone()};for key in path{projection=format!("({projection}).get({key:?}).ok_or(\"exact original JSON role unavailable\")?");}
   let proof=sites.iter().filter_map(|(a,z)|source.get(*a..*z).map(|s|json!({"actualOriginalSourceSpan":[a,z],"actualOriginalSourceSha256":hash(s),"exactOriginalProjectionSource":s}))).collect::<Vec<_>>();if proof.is_empty(){continue;}
   options.push(Binding{name:name.clone(),param:param.clone(),path:path.clone(),expr:format!("{module}::from_json({projection})?"),proof:json!({"actualOriginalTypedFormal":param,"actualExactOriginalJSONRolePath":path,"actualOriginalSourceProjectionWitnesses":proof,"actualCandidateRequiredShape":shape})});
  }
  options.sort_by_key(|r|(r.param.clone(),r.path.clone()));options.dedup_by(|a,z|a.param==z.param&&a.path==z.path);
  if options.is_empty(){if source_projection::record_field_optional(input,name){continue;}return Ok((vec![],true));}slots.push(options);
 }
 let mut states=vec![vec![]];let mut complete=true;for slot in slots{let extent=(states.len()as u64).saturating_mul(slot.len()as u64);if extent>b.remaining_steps()||extent>b.remaining_primitive(){complete=false;break;}b.spend(extent,extent)?;let mut next=vec![];let mut bytes=0u64;for prior in &states{for option in &slot{let mut proposal:Vec<Binding>=prior.clone();proposal.push(option.clone());bytes=bytes.saturating_add(proposal.iter().map(|r|(r.expr.len()+r.name.len()+r.proof.to_string().len()+128)as u64).sum::<u64>().saturating_mul(4));if bytes>b.memory_limit()/8{return Ok((vec![],false));}next.push(proposal);}}states=next;}
 if !complete{return Ok((vec![],false));}Ok((states,true))
}
fn result_adapter(projection:&str,module:&str,local:&str)->Option<String>{
 if let Some(direct)=target_result(projection,module){return Some(direct.replace("candidate",local));}
 let (kind,payload)=projection.split_once('-')?;let convert=match payload{
  "boolean"=>format!("if let {module}::V::Bool(v)=value"),
  "i64"=>format!("if let {module}::V::Int(v)=value"),
  "string"=>format!("if let {module}::V::Text(v)=value"),
  "json"=>format!("if let Some(v)={module}::to_json(value)"),
  _=>return None,
 };
 let success=match kind{"result"=>format!("if tag==\"Ok\"{{if let Some(value)=fields.remove(\"value\"){{{convert}{{return ::std::result::Result::Ok(v);}}}}}}"),"option"=>format!("if tag==\"Some\"{{if let Some(value)=fields.remove(\"value\"){{{convert}{{return ::std::option::Option::Some(v);}}}}}}else if tag==\"None\"{{return ::std::option::Option::None;}}"),_=>return None};
 Some(format!("if let Ok({module}::V::Record(mut fields))={local}{{if let Some({module}::V::Text(tag))=fields.remove(\"variant\"){{{success}}}}}"))
}
#[derive(Default)]struct Locals{names:BTreeSet<String>}
impl<'a> Visit<'a> for Locals{fn visit_pat_ident(&mut self,p:&'a syn::PatIdent){self.names.insert(p.ident.to_string());visit::visit_pat_ident(self,p);}}
fn place(v:&Expr)->Option<&syn::Ident>{match v{Expr::Path(p)if p.qself.is_none()&&p.path.segments.len()==1=>Some(&p.path.segments[0].ident),Expr::Field(f)=>place(&f.base),Expr::Index(i)=>place(&i.expr),Expr::Paren(p)=>place(&p.expr),_=>None}}
struct Effects<'a>{locals:BTreeSet<String>,parameters:&'a serde_json::Map<String,Value>,calls:BTreeSet<Vec<String>>,unknown:BTreeSet<String>}
impl<'a,'ast> Visit<'ast> for Effects<'a>{
 fn visit_expr_path(&mut self,p:&'ast syn::ExprPath){if p.qself.is_some()||p.path.segments.len()!=1||!self.locals.contains(&p.path.segments[0].ident.to_string()){self.unknown.insert(format!("unresolved-value-origin:{}",p.path.to_token_stream()));}}
 fn visit_expr_call(&mut self,row:&'ast syn::ExprCall){if let Expr::Path(p)=row.func.as_ref(){if p.qself.is_none(){self.calls.insert(p.path.segments.iter().map(|v|v.ident.to_string()).collect());}else{self.unknown.insert("compiler-dependent-call".into());}}else{self.unknown.insert("dynamic-call".into());}for a in &row.args{self.visit_expr(a);}}
 fn visit_expr_method_call(&mut self,row:&'ast syn::ExprMethodCall){
  let receiver=place(&row.receiver).map(|n|n.to_string());let ty=receiver.as_ref().and_then(|n|self.parameters.get(n)).and_then(Value::as_str);let method=row.method.to_string();
  // Exact immutable primitive and JSON value operations. Other method
  // resolution is delegated to the real compiler/review route, never
  // interpreted as source effect proof merely from its spelling.
  let admitted=match ty{Some("Value"|"BorrowedValue")=>matches!(method.as_str(),"get"|"as_str"|"as_i64"|"as_u64"|"as_bool"|"as_f64"|"as_array"|"as_object"|"is_null"|"is_string"|"is_boolean"|"is_number"|"clone"),Some("ValueVector"|"ValueSlice"|"Str"|"String")=>matches!(method.as_str(),"len"|"is_empty"|"get"|"first"|"last"|"clone"|"to_owned"|"trim"|"starts_with"|"ends_with"|"contains"),Some("I64"|"I32"|"U64"|"U32"|"Usize")=>matches!(method.as_str(),"checked_add"|"checked_sub"|"checked_mul"|"checked_div"|"checked_rem"|"saturating_add"|"saturating_sub"|"saturating_mul"|"min"|"max"),_=>false};
  if !admitted||!matches!(row.receiver.as_ref(),Expr::Path(_)){self.unknown.insert(format!("compiler-dependent-method:{method}"));}
  self.visit_expr(&row.receiver);for a in &row.args{self.visit_expr(a);}
 }
 fn visit_expr_assign(&mut self,row:&'ast syn::ExprAssign){if place(&row.left).is_none_or(|p|!self.locals.contains(&p.to_string())){self.unknown.insert("nonlocal-write".into());}visit::visit_expr_assign(self,row);}
 fn visit_expr_binary(&mut self,row:&'ast syn::ExprBinary){if matches!(&row.op,syn::BinOp::AddAssign(_)|syn::BinOp::SubAssign(_)|syn::BinOp::MulAssign(_)|syn::BinOp::DivAssign(_)|syn::BinOp::RemAssign(_)|syn::BinOp::BitXorAssign(_)|syn::BinOp::BitAndAssign(_)|syn::BinOp::BitOrAssign(_)|syn::BinOp::ShlAssign(_)|syn::BinOp::ShrAssign(_))&&place(&row.left).is_none_or(|p|!self.locals.contains(&p.to_string())){self.unknown.insert("nonlocal-compound-write".into());}visit::visit_expr_binary(self,row);}
 fn visit_expr_reference(&mut self,row:&'ast syn::ExprReference){if row.mutability.is_some(){self.unknown.insert("mutable-reference-effect".into());}visit::visit_expr_reference(self,row);}
 fn visit_expr_struct(&mut self,row:&'ast syn::ExprStruct){self.unknown.insert(format!("compiler-dependent-aggregate-effects:{}",row.path.to_token_stream()));visit::visit_expr_struct(self,row);}
 fn visit_expr_closure(&mut self,_:&'ast syn::ExprClosure){self.unknown.insert("compiler-dependent-closure-capture-effects".into());}
 fn visit_expr_unsafe(&mut self,_:&'ast syn::ExprUnsafe){self.unknown.insert("unsafe-source-effect".into());}
 fn visit_expr_async(&mut self,_:&'ast syn::ExprAsync){self.unknown.insert("async-source-effect".into());}
 fn visit_expr_await(&mut self,_:&'ast syn::ExprAwait){self.unknown.insert("await-source-effect".into());}
 fn visit_expr_macro(&mut self,row:&'ast syn::ExprMacro){self.unknown.insert(format!("unexpanded-source-macro:{}",row.mac.path.to_token_stream()));}
 fn visit_stmt_macro(&mut self,row:&'ast syn::StmtMacro){self.unknown.insert(format!("unexpanded-source-statement-macro:{}",row.mac.path.to_token_stream()));}
 fn visit_item(&mut self,_:&'ast Item){self.unknown.insert("nested-source-item-semantics".into());}
}
fn placeholder(function:&syn::ItemFn)->bool{let [stmt]=function.block.stmts.as_slice()else{return false;};let mac=match stmt{syn::Stmt::Macro(m)=>&m.mac,syn::Stmt::Expr(Expr::Macro(m),_)=>&m.mac,_=>return false;};matches!(mac.path.segments.iter().map(|s|s.ident.to_string()).collect::<Vec<_>>().join("::").as_str(),"std::todo"|"core::todo"|"std::unimplemented"|"core::unimplemented")&&mac.path.leading_colon.is_some()}
fn function_in<'a>(tree:&'a syn::File,symbol:&str)->Option<&'a syn::ItemFn>{let mut options=tree.items.iter().filter_map(|i|if let Item::Fn(f)=i{(f.sig.ident.to_string()==symbol).then_some(f)}else{None});let first=options.next()?;options.next().is_none().then_some(first)}
fn effect_closure(snapshot:&Value,path:&str,symbol:&str,b:&mut Budget,c:&AtomicBool)->R<Value>{
 let mut agenda=vec![(path.to_owned(),symbol.to_owned())];let mut seen=BTreeSet::new();let mut proofs=vec![];let mut unresolved=vec![];
 while let Some((path,symbol))=agenda.pop(){stop(c)?;b.spend(1,1)?;if !seen.insert((path.clone(),symbol.clone())){continue;}
  let Some(row)=source_file(snapshot,&path)else{unresolved.push(json!({"path":path,"symbol":symbol,"reason":"source declaration absent"}));continue;};let source=row["source"].as_str().ok_or("E_SCOPE: original callable source")?;
  if !allowed(&path)||sensitive(&symbol){unresolved.push(json!({"path":path,"symbol":symbol,"reason":"separate source effect/authority review required"}));continue;}
  let binding=match rust_linker::static_callable_binding(snapshot,&path,&symbol,b.memory_limit()/4,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>{unresolved.push(json!({"path":path,"symbol":symbol,"reason":e}));continue;}};
  let parsed=match syn::parse_file(source){Ok(v)=>v,Err(e)=>{unresolved.push(json!({"path":path,"symbol":symbol,"reason":e.to_string()}));continue;}};let Some(function)=function_in(&parsed,&symbol)else{unresolved.push(json!({"path":path,"symbol":symbol,"reason":"exact original source function unresolved"}));continue;};
  let body=binding["originalBody"].as_str().unwrap_or("");if sensitive(body){unresolved.push(json!({"path":path,"symbol":symbol,"reason":"original source contains separately governed operations"}));continue;}
  if placeholder(function){proofs.push(json!({"actualOriginalCallable":symbol,"path":path,"actualOriginalBodyIsExplicitUnimplementedPlaceholder":true,"actualOriginalSourceSha256":binding["sourceSha256"]}));continue;}
  let Some(params)=binding["actualDeclaredTypedInterface"]["parameters"].as_object()else{unresolved.push(json!({"path":path,"symbol":symbol,"reason":"exact original declared typed interface unresolved"}));continue;};let mut locals=Locals::default();locals.visit_item_fn(function);let mut audit=Effects{locals:locals.names,parameters:params,calls:BTreeSet::new(),unknown:BTreeSet::new()};audit.visit_block(&function.block);
  let routes=match rust_linker::production_contract_routes(snapshot,&path,&audit.calls.iter().cloned().collect::<Vec<_>>(),b.memory_limit()/4,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(_)=>BTreeMap::new()};
  for call in &audit.calls{let name=call.join("::");if let Some((owner,name))=routes.get(&name){agenda.push((owner.clone(),name.clone()));}else{audit.unknown.insert(format!("unresolved-original-call:{name}"));}}
  if !audit.unknown.is_empty(){unresolved.push(json!({"path":path,"symbol":symbol,"actualUnresolvedSourceEffects":audit.unknown}));}
  proofs.push(json!({"actualOriginalCallable":symbol,"actualOriginalOwnedSourcePath":path,"actualOriginalSourceSha256":binding["sourceSha256"],"actualOriginalOwnedSourceCallRoutes":routes,"actualSourceBodySpan":[binding["bodyStartByte"],binding["bodyEndByte"]]}));
 }
 Ok(json!({"actualOriginalSourceLocalEffectClosureEstablished":unresolved.is_empty()&&!proofs.is_empty(),"actualOriginalSourceCallableEffectWitnesses":proofs,"actualOriginalEffectClosureUnresolved":unresolved,"actualRuntimeEffectsIndependentlyEstablished":false}))
}
fn normalize_shape(s:&Value)->Option<Value>{
 let k=s["kind"].as_str()?;let mut result=match k{
 "record"=>{let fields=s["fields"].as_object()?.iter().map(|(name,t)|Some((name.clone(),normalize_shape(t)?))).collect::<Option<BTreeMap<_,_>>>()?;let mut optional=s["optionalFields"].as_array().cloned().unwrap_or_default();for(name,t)in s["fields"].as_object()?{if t["optional"]==true&&!optional.iter().any(|v|v==name){optional.push(json!(name));}}json!({"kind":k,"fields":fields,"additional":s["additional"].as_bool().unwrap_or(true),"optionalFields":optional})},
 "array"=>{let mut v=json!({"kind":k,"items":normalize_shape(s.get("items").or_else(||s.get("item"))?)?});if let Some(n)=s["length"].as_u64(){v["length"]=json!(n);}v},
 "union"=>json!({"kind":k,"options":s.get("options").or_else(||s.get("variants"))?.as_array()?.iter().map(normalize_shape).collect::<Option<Vec<_>>>()?}),
 "integer"|"unsignedInteger"=>{let mut v=json!({"kind":k});for key in ["minimum","maximum"]{if let Some(t)=s.get(key){v[key]=t.clone();}}v},
 "string"|"number"|"boolean"|"null"|"any"=>json!({"kind":k}),_=>return None};
 if s["nullable"]==true&&k!="null"{result=json!({"kind":"union","options":[result,{"kind":"null"}]});}Some(result)
}
fn call_dependencies(v:&Value,deps:&mut BTreeSet<String>){
 if v["op"]=="const"{return;}
 if v["op"]=="call"{if let Some(name)=v["name"].as_str(){deps.insert(name.to_owned());}}
 match v{Value::Array(a)=>for item in a{call_dependencies(item,deps)},Value::Object(o)=>for item in o.values(){call_dependencies(item,deps)},_=>{}}
}
fn component_program(program:&Value,entry:&str)->Option<Value>{
 let all=program["functions"].as_object()?;let function=all.get(entry)?;if function["parameters"].as_array()?.len()!=1{return None;}
 let mut pending=BTreeSet::from([entry.to_owned()]);let mut selected=BTreeMap::new();while let Some(name)=pending.pop_first(){if selected.contains_key(&name){continue;}let function=all.get(&name)?.clone();let mut deps=BTreeSet::new();call_dependencies(&function["body"],&mut deps);pending.extend(deps);selected.insert(name,function);}
 let result=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":selected,"body":{"op":"call","name":entry,"args":[{"op":"input","path":""}]}});
 analysis::pure_closed(&result).ok()?;Some(result)
}
fn exact_target(roles:&Value,ids:&BTreeSet<u64>)->Option<Value>{
 if ids.is_empty(){return None;}let mut chosen:Option<&Value>=None;
 for id in ids{let mut rows=roles["actualOriginalUnexecutedSourceRoleBindings"].as_array()?.iter().filter(|r|r["originalRequirement"]["sourceClauseId"]==*id);let row=rows.next()?;if rows.next().is_some()||row["originalRequirement"]["negativeDirectiveSignal"]==true{return None;}
 let key=row["actualUniqueSourceRoleHypothesis"].as_str()?;let target=roles["actualAllOriginalSourceDeclarationsRetained"].get(key)?;if target["actualOriginalSourceLanguage"]!="rust"||target["actualOriginalHasBody"]!=true||target["actualEligibleForOriginalGoalSourceRoleHypothesis"]!=true{return None;}
 if chosen.is_some_and(|prior|prior!=target){return None;}chosen=Some(target);
 }chosen.cloned()
}
fn source_scope(route:&Value)->BTreeSet<u64>{route["actualOriginalRequirementSourceScope"]["actualOriginalScopedMechanismRequirements"].as_array().into_iter().flatten().filter(|r|r["actualExactSourceMechanismScope"]==true||r["actualSoleOriginalObjectiveScope"]==true).filter_map(|r|r["actualOriginalRequirement"].as_u64()).collect()}
struct ProgramScope{program:Value,input:Value,output:Value,ids:BTreeSet<u64>,whole:bool,lineage:Value}
fn programs(route:&Value,all_ids:&BTreeSet<u64>)->Vec<ProgramScope>{
 let candidate=route.get("result").unwrap_or(route);let Some(program)=candidate.get("program").or_else(||candidate.get("nativeFeatureProgram")).filter(|v|v["schema"]=="asterion.program/1"&&v["numericPolicy"]=="strict-reference-v1")else{return vec![];};if candidate["externalEffectsAuthorized"]!=false||candidate["publicationAuthorized"]!=false||candidate["productionActivationAuthorized"]==true{return vec![];}
 let scope=source_scope(route);if scope.is_empty(){return vec![];}let mut proposals=vec![];
 let graph=&candidate["proposedGraphDerivedArchitecture"]["componentSourceGraph"];for row in graph.as_array().into_iter().flatten(){let Some(id)=row["sourceRequirement"].as_u64()else{continue;};let ids=row["originalRequirementIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).chain(std::iter::once(id)).collect::<BTreeSet<_>>();if !ids.is_subset(&scope){continue;}let Some(entry)=row["nativeStaticComponentEntry"].as_str()else{continue;};let mut sources=candidate["actualIsolatedComponentSourceArtifacts"].as_array().into_iter().flatten().filter(|r|r["originalRequirement"]==id&&r["actualGeneratedSource"].is_array());let Some(source)=sources.next()else{continue;};if sources.next().is_some(){continue;}let Some(p)=component_program(program,entry)else{continue;};let(Some(input),Some(output))=(normalize_shape(&source["typedInput"]),normalize_shape(&source["typedOutput"]))else{continue;};
 proposals.push(ProgramScope{program:p,input,output,ids,whole:false,lineage:json!({"actualOriginalGraphComponent":row,"actualOriginalComponentSourceIdentity":source["sourceIdentity"],"actualOriginalGraphProgramSha256":hash(&program.to_string())})});}
 // The full computation is not a callable replacement merely because a
 // specialist found one obligation. Require the exact complete positive
 // requirement scope before considering a whole-program ABI attachment.
 if &scope==all_ids&&route["actualOriginalRequirementSourceScope"]["actualEveryOriginalRequirementHasScopedSourceProposal"]==true{if let(Some(input),Some(output))=(candidate.get("derivedPublicInputInterface").or_else(||candidate.get("publicInput")).and_then(normalize_shape),candidate.get("derivedPublicOutputInterface").or_else(||candidate.get("publicOutput")).and_then(normalize_shape)){proposals.push(ProgramScope{program:program.clone(),input,output,ids:scope,whole:true,lineage:json!({"actualOriginalWholeSourceCandidateState":candidate["state"],"actualOriginalWholeSourceCandidateDigest":candidate["frozenProgramDigest"],"actualOriginalCandidateSourceScope":route["actualOriginalRequirementSourceScope"]})});}}
 proposals
}
fn named_arguments(function:&syn::ItemFn)->Option<Vec<String>>{function.sig.inputs.iter().map(|arg|{let syn::FnArg::Typed(arg)=arg else{return None;};let Pat::Ident(p)=arg.pat.as_ref()else{return None;};if p.by_ref.is_some()||p.subpat.is_some(){return None;}Some(p.ident.to_string())}).collect()}
fn edit(path:&str,before:Option<&str>,after:&str,reason:Value)->Value{json!({"path":path,"beforeSource":before,"beforeSha256":before.map(hash),"afterSource":after,"afterSha256":hash(after),"reason":reason})}
fn materialize(snapshot:&Value,objective:&str,scope:&ProgramScope,target:&Value,b:&mut Budget,c:&AtomicBool)->R<Vec<Value>>{
 let Some(path)=target["actualOriginalSourcePath"].as_str().filter(|p|allowed(p))else{return Ok(vec![]);};let Some(symbol)=target["originalName"].as_str().and_then(|v|v.rsplit("::").next()).filter(|v|!sensitive(v))else{return Ok(vec![]);};if syn::parse_str::<syn::Ident>(symbol).is_err(){return Ok(vec![]);}
 let Some(file)=source_file(snapshot,path)else{return Ok(vec![]);};let source=file["source"].as_str().ok_or("E_SCOPE: exact source ABI owner bytes")?;if file["sha256"]!=hash(source)||file["sha256"]!=target["actualOriginalSourceSha256"]{return Err("E_INTEGRITY: static source ABI target predecessor changed".into());}
 let binding=match rust_linker::static_callable_binding(snapshot,path,symbol,b.memory_limit()/4,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(_)=>return Ok(vec![])};
 if binding["sourceSha256"]!=file["sha256"]{return Err("E_INTEGRITY: exact static callable source differs from index".into());}
 let Some(body)=binding["originalBody"].as_str().filter(|s|!sensitive(s))else{return Ok(vec![]);};let(Some(a),Some(z))=(binding["bodyStartByte"].as_u64(),binding["bodyEndByte"].as_u64())else{return Ok(vec![]);};let(a,z)=(a as usize,z as usize);if source.get(a..z)!=Some(body){return Err("E_INTEGRITY: exact original callable body preimage changed".into());}
 let (Some(da),Some(dz))=(target["actualOriginalDeclarationSpan"][0].as_u64(),target["actualOriginalDeclarationSpan"][1].as_u64())else{return Ok(vec![]);};if da>a as u64||dz<z as u64{return Ok(vec![]);}
 let root=binding["crateRoot"].as_str().filter(|p|allowed(p)).ok_or("E_SCOPE: exact original static ABI crate root")?;let Some(root_file)=source_file(snapshot,root)else{return Ok(vec![]);};let root_source=root_file["source"].as_str().ok_or("E_SCOPE: exact original crate module owner")?;if root_file["sha256"]!=hash(root_source){return Err("E_INTEGRITY: original crate root bytes changed".into());}
 let tree=match syn::parse_file(source){Ok(v)=>v,Err(_)=>return Ok(vec![])};let Some(function)=function_in(&tree,symbol)else{return Ok(vec![]);};let Some(args)=named_arguments(function)else{return Ok(vec![]);};
 if function.sig.asyncness.is_some()||function.sig.unsafety.is_some()||function.sig.constness.is_some()||function.sig.abi.is_some()||!function.sig.generics.params.is_empty()||function.sig.variadic.is_some()||function.attrs.iter().any(|a|!a.path().is_ident("doc")&&!a.path().is_ident("allow")&&!a.path().is_ident("inline")){return Ok(vec![]);}
 let signature=&binding["actualDeclaredTypedInterface"];let params=signature["parameters"].as_object().ok_or("E_SCOPE: exact original static typed parameters")?;
 let projection=binding["returnProjection"].as_str().ok_or("E_SCOPE: exact static original return projection")?;
 let out_shape=&signature["returnProjection"]["shape"];if out_shape["kind"]!="any"&&!control_source_compiler::value_projection::implies(&scope.output,out_shape).unwrap_or(false)&&!control_source_compiler::value_projection::implies(out_shape,&scope.output).unwrap_or(false){return Ok(vec![]);}
 if analysis::pure_closed(&scope.program).is_err(){return Ok(vec![]);}let id=digest("control.self-development.static-source-mechanism",&json!({"program":scope.program,"target":target,"rootSha256":root_file["sha256"],"input":scope.input,"output":scope.output}))?;let name=format!("control_goal_mechanism_{}",&id[..20]);let module=format!("crate::{name}");let Some((dir,_))=root.rsplit_once('/')else{return Ok(vec![]);};let new_path=format!("{dir}/{name}.rs");if root_source.contains(&name)||source_file(snapshot,&new_path).is_some()||!allowed(&new_path){return Ok(vec![]);}
 let (plans,exhaustive)=projections(function,signature,&scope.input,&module,source,b,c)?;if plans.is_empty(){return Ok(vec![]);}
 let effects=effect_closure(snapshot,path,symbol,b,c)?;let(mut compiled,Some(input_guard),Some(output_guard))=(match mechanism_rust::compile(&scope.program){Ok(v)=>v,Err(_)=>return Ok(vec![])},structural_guard(&scope.input,"input"),structural_guard(&scope.output,"&result"))else{return Ok(vec![]);};
 let needs_json=projection.contains("json")||params.values().any(|v|matches!(v.as_str(),Some("Value"|"BorrowedValue"|"ValueVector"|"ValueSlice")));if needs_json{compiled.push_str(JSON_BRIDGE);}
 compiled.push_str(&format!("\npub(super) fn candidate(input:&V)->R{{if !({input_guard}){{return Err(\"original typed input boundary\".into());}}let result=solve(input)?;if !({output_guard}){{return Err(\"original typed result boundary\".into());}}Ok(result)}}\n"));
 if syn::parse_file(&compiled).is_err()||(compiled.len()as u64).saturating_mul(4)>b.memory_limit()/4{return Ok(vec![]);}
 let mut local=format!("control_mechanism_result_{}",&id[..16]);while source.contains(&local){local.push('_');}let Some(adapter)=result_adapter(projection,&module,&local)else{return Ok(vec![]);};
 let unique_plan=plans.len()==1;let mut candidates=vec![];for plan in plans{stop(c)?;b.spend(1,1)?;
 let bindings=plan.iter().map(|x|format!("({:?}, {})",x.name,x.expr)).collect::<Vec<_>>().join(",");
 let bridge=format!("let {local}=(||->::std::result::Result<{module}::V,::std::string::String>{{{module}::candidate(&{module}::record(vec![{bindings}]))}})();\n {adapter}");
 let formal_identity=plan.len()==params.len()&&plan.iter().all(|v|v.path.is_empty()&&v.name==v.param)&&plan.iter().map(|v|v.param.as_str()).collect::<BTreeSet<_>>().len()==params.len();
 let explicitly_named=objective.split(|ch:char|!(ch.is_alphanumeric()||ch=='_')).any(|part|part==symbol);
 let direct=scope.whole&&exhaustive&&unique_plan&&formal_identity&&explicitly_named&&effects["actualOriginalSourceLocalEffectClosureEstablished"]==true;
 let revised=if direct{format!("{}{{\n {bridge}\n {body}\n}}{}",&source[..a],&source[z..])}else{
 // Unknown compiler-dependent effects are never bypassed. The companion
 // has the exact source ABI and falls through to the unchanged incumbent.
 let mut sig=function.sig.clone();let companion=format!("control_source_candidate_{}",&id[..20]);if source.contains(&companion){continue;}sig.ident=syn::parse_str::<syn::Ident>(&companion).map_err(|e|e.to_string())?;format!("{source}\n#[allow(dead_code)]\npub(crate) {} {{\n {bridge}\n {symbol}({})\n}}\n",sig.to_token_stream(),args.join(","))};
 let marker=format!("\nmod {name};\n");let mut updates=vec![(path,source,if path==root{format!("{revised}{marker}")}else{revised})];if path!=root{updates.push((root,root_source,format!("{root_source}{marker}")));}
 if updates.iter().any(|(_,before,after)|syn::parse_file(after).is_err()||!preserves_authority_statements(before,after)){continue;}
 let proof=json!({"actualOriginalStaticCallableBinding":binding,"actualOriginalTargetRoleHypothesis":target,"actualExactOriginalRequirementIds":scope.ids,"actualOriginalProgramLineage":scope.lineage,"actualFrozenNewNativeProgram":scope.program,"actualFrozenNewNativeProgramDigest":digest("control.target-source-program",&scope.program)?,"actualOriginalTypedRoleBindings":plan.iter().map(|r|&r.proof).collect::<Vec<_>>(),"actualOriginalSourceEffectAnalysis":effects,"actualOriginalRoleAssignmentAlternativesExhaustivelyExamined":exhaustive,"actualOriginalFullFormalIdentityPreserved":formal_identity,"actualOriginalProductionCallableUnchanged":!direct,"actualIndependentSourceBehaviorPreservationEstablished":false,"actualOriginalImplementationRetainedAsFallback":true,"actualOriginalNewPrivateModule":new_path,"actualNativeInterpreterTranslationRequired":false,"actualNewMechanismRequiresRealCompilerAndIndependentReview":true,"actualMissingIntegrationScopeAndEffectsUnresolved":!direct});
 let mut tx=updates.iter().map(|(p,old,new)|edit(p,Some(old),new,proof.clone())).collect::<Vec<_>>();tx.push(edit(&new_path,None,&compiled,json!({"actualNewPrivateCrateModule":name,"actualOriginalProgramDigest":id})));
 let candidate=json!({"state":if direct{"native-isolated-original-static-abi-mechanism-proposal"}else{"native-isolated-original-static-abi-companion-proposal"},"isolatedSourceTransaction":{"sourceEdits":tx,"independentAcceptanceSourcesModified":false},"actualSourceMechanismMigration":proof,"frozenNativeProgramDigest":digest("control.target-source-program",&scope.program)?,"actualCandidateCompilerExecutionEstablished":false,"actualIndependentWholeSourceHostAcceptanceStillRequired":true,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 b.memory(&candidate)?;candidates.push(candidate);
 }
 Ok(candidates)
}
pub(super) fn proposals(q:&Value,result:&Value,b:&mut Budget,c:&AtomicBool)->R<Vec<Value>>{
 let objective=result["originalObjective"].as_str().unwrap_or("");let graph=&result["originalRequirementIntelligenceGraph"];if objective.is_empty()||graph["body"]["originalObjectiveSha256"]!=hash(objective)||graph["digest"]!=hash(&graph["body"].to_string()){return Ok(vec![]);}
 let ids=graph["body"]["originalRequirementNodes"].as_array().into_iter().flatten().filter(|r|r["negativeDirectiveSignal"]!=true).filter_map(|r|r["sourceClauseId"].as_u64()).collect::<BTreeSet<_>>();
 let roles=&result["earlierOriginalRepositoryArchitectureInvestigation"]["actualOriginalGoalStaticArchitecture"]["originalSourceRoleArchitecture"];if !roles["actualOriginalUnexecutedSourceRoleBindings"].is_array(){return Ok(vec![]);}
 let mut candidates=vec![];for route in result["nativeEngineeringRouteResults"].as_array().into_iter().flatten(){stop(c)?;for scope in programs(route,&ids){let Some(target)=exact_target(roles,&scope.ids)else{continue;};match materialize(&q["snapshot"],objective,&scope,&target,b,c){Ok(mut v)=>candidates.append(&mut v),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(candidates),Err(e)=>return Err(e)}}}
 Ok(candidates)
}
