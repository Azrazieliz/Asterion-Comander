//! Construct missing caller lifecycle mechanisms from independently
//! present source-defined receiver contracts. Unlike reordering, this
//! route may insert a genuinely absent local initialization procedure,
//! but only when exact source prerequisites and caller argument bindings
//! establish one causal plan. No values, external effects or expected
//! behavior labels are invented.
use super::*;
type Bindings=BTreeMap<String,Value>;
pub(super) fn entry_bindings(unit:&Unit,function:&Value)->Bindings{
 let mut result=Bindings::new();
 for key in ["posonlyargs","args","kwonlyargs"]{for a in body(&function["args"],key){if let Some(n)=a["arg"].as_str(){result.insert(n.into(),json!({"actualOriginalCallerFormal":n,"actualOriginalCallerFormalSourceSpan":span(&unit.source,a),"actualOriginalCallerSourcePath":unit.path,"actualOriginalCallerFormalAnnotation":a["annotation"],"actualBindingDefiniteOnFunctionEntry":true}));}}}
 result
}
pub(super) fn bound(unit:&Unit,row:&Value,target:&str,bindings:&mut Bindings){
 let proof=span(&unit.source,row).map(|(a,z)|json!({"actualOriginalCallerLocalBinding":target,"actualOriginalCallerSourcePath":unit.path,"actualOriginalLocalBindingSourceSpan":[a,z],"actualOriginalLocalBindingSha256":hash(&unit.source[a..z]),"actualLocalBindingDefiniteOnOriginalNormalContinuation":true})).unwrap_or(Value::Null);
 if proof.is_null(){bindings.remove(target);}else{bindings.insert(target.into(),proof);}
}
fn literal_default(v:&Value)->bool{k(v)=="Constant"&&!v["value"].is_object()&&!v["value"].is_array()}
fn usable<'a>(name:&str,bindings:&'a Bindings,aliases:&BTreeMap<String,usize>)->Option<&'a Value>{if sensitive(name)||aliases.contains_key(name){None}else{bindings.get(name)}}
#[derive(Clone)]
struct Writer{name:String,call:String,arguments:Value,requires:BTreeSet<String>,reads:BTreeSet<String>,writes:BTreeSet<String>,guaranteed:BTreeSet<String>,source:Value}
fn parameter_role_binding(name:&str,ordinal:Option<usize>,method:&str,bindings:&Bindings,aliases:&BTreeMap<String,usize>,distinct:&[Value])->Option<(String,Value)>{
 let mut candidates=BTreeMap::<String,Vec<Value>>::new();
 if let Some(proof)=usable(name,bindings,aliases){candidates.entry(name.into()).or_default().push(json!({"actualOriginalExactNameRoleBinding":true,"actualOriginalCallerValueBinding":proof}));}
 for prior in distinct.iter().filter(|r|r["actualOriginalMethod"]==method){
  let args=&prior["actualOriginalInvocationArguments"];
  let named=args["keywords"].as_array().into_iter().flatten().filter(|k|k["arg"]==name).map(|k|&k["value"]).collect::<Vec<_>>();
  let expression=match named.as_slice(){[value]=>Some(*value),[]=>ordinal.and_then(|i|args["positional"].get(i)),_=>None};
  let Some(expr)=expression else{continue;};let Some(caller)=super::name(expr)else{continue;};
  let Some(binding)=usable(caller,bindings,aliases)else{continue;};
  candidates.entry(caller.into()).or_default().push(json!({"actualOriginalExistingDistinctReceiverInvocation":prior,"actualOriginalCallerValueBinding":binding,"actualOriginalFormalRoleFromSameMethodInvocation":true,"actualSharedValueIntentRequiresIndependentReview":true}));
 }
 // Different possible caller values are an unresolved original role, not
 // evidence that the first name or the first peer invocation is correct.
 if candidates.len()!=1{return None;}let (actual,proofs)=candidates.into_iter().next()?;
 Some((actual,json!(proofs)))
}
fn writer(receiver:&str,method_name:&str,method:&Method,bindings:&Bindings,aliases:&BTreeMap<String,usize>,distinct:&[Value])->Option<Writer>{
 if !method.closed||sensitive(method_name)||method_name.starts_with("__")||!method.deletes.is_empty()||method.guaranteed.is_empty()||!method.guaranteed.is_subset(&method.writes){return None;}
 let signature=&method.signature;if !signature["vararg"].is_null()||!signature["kwarg"].is_null(){return None;}
 let positional_only=body(signature,"posonlyargs").len();let positionals=body(signature,"posonlyargs").iter().chain(body(signature,"args")).collect::<Vec<_>>();if positionals.is_empty(){return None;}
 let defaults=body(signature,"defaults");let required=positionals.len().checked_sub(defaults.len())?;let mut arguments=vec![];let mut evidence=vec![];
 for(i,a)in positionals.iter().enumerate().skip(1){let n=a["arg"].as_str()?;
  if i<required{let(actual,proof)=parameter_role_binding(n,Some(i-1),method_name,bindings,aliases,distinct)?;arguments.push(if i<positional_only{actual.clone()}else{format!("{n}={actual}")});evidence.push(json!({"actualInitializerFormal":n,"actualOriginalCallerValueBindingAlternatives":proof,"actualPositionalOnly":i<positional_only,"actualArgumentExpression":actual}));}
  else{let d=defaults.get(i-required)?;if !literal_default(d){return None;}evidence.push(json!({"actualInitializerFormal":n,"actualExistingSourceDeclaredDefault":d,"actualDefaultNotOverwritten":true}));}
 }
 for(i,a)in body(signature,"kwonlyargs").iter().enumerate(){let n=a["arg"].as_str()?;let default=signature["kw_defaults"].get(i)?;if default.is_null(){let(actual,proof)=parameter_role_binding(n,None,method_name,bindings,aliases,distinct)?;arguments.push(format!("{n}={actual}"));evidence.push(json!({"actualInitializerFormal":n,"actualOriginalCallerValueBindingAlternatives":proof,"actualOriginalKeywordOnly":true,"actualArgumentExpression":actual}));}else{if !literal_default(default){return None;}evidence.push(json!({"actualInitializerFormal":n,"actualExistingSourceDeclaredDefault":default,"actualDefaultNotOverwritten":true}));}}
 Some(Writer{name:method_name.to_owned(),call:format!("{receiver}.{method_name}({})",arguments.join(", ")),arguments:json!(evidence),requires:method.requires.clone(),reads:method.reads.clone(),writes:method.writes.clone(),guaranteed:method.guaranteed.clone(),source:method.source.clone()})
}
// A method spelling is not an object identity. A call excludes insertion
// only if it can belong to the selected receiver. Calls on definitively
// distinct tracked allocations are ignored only while their original local
// binding survives. Unknown receivers, rebinding, closures and unresolved
// dispatch remain conservative possible matches.
fn existing_calls(unit:&Unit,function:&Value,scope:&call_summary::Scope,locals:&BTreeSet<String>,excluded:&BTreeSet<(usize,usize)>,receiver:&str,aliases:&BTreeMap<String,usize>,bindings:&Bindings,b:&mut Budget,c:&AtomicBool)->Result<(BTreeSet<String>,Vec<Value>),String>{
 fn writes(unit:&Unit,v:&Value,out:&mut BTreeMap<String,Vec<(usize,usize)>>,b:&mut Budget,c:&AtomicBool)->Result<(),String>{
  if !v.is_object()&&!v.is_array(){return Ok(());}check(b,c)?;
  let mut names=vec![];
  match k(v){
   "Name" if matches!(k(&v["ctx"]),"Store"|"Del")=>names.extend(name(v)),
   "FunctionDef"|"AsyncFunctionDef"|"ClassDef"|"ExceptHandler"|"MatchAs"|"MatchStar"=>names.extend(v["name"].as_str()),
   "MatchMapping"=>names.extend(v["rest"].as_str()),
   "Import"|"ImportFrom"=>for a in body(v,"names"){names.extend(a["asname"].as_str().or_else(||a["name"].as_str().and_then(|n|n.split('.').next())));},
   "Global"|"Nonlocal"=>names.extend(body(v,"names").iter().filter_map(Value::as_str)),
   _=>{}
  }
  for n in names{out.entry(n.into()).or_default().push(span(&unit.source,v).unwrap_or((0,unit.source.len())));}
  if matches!(k(v),"FunctionDef"|"AsyncFunctionDef"|"ClassDef"|"Lambda"){return Ok(());}
  match v{Value::Object(o)=>for(key,x)in o{if !key.starts_with("_"){writes(unit,x,out,b,c)?;}},Value::Array(a)=>for x in a{writes(unit,x,out,b,c)?;},_=>{}}Ok(())
 }
 let mut rebindings=BTreeMap::new();for row in body(function,"body"){writes(unit,row,&mut rebindings,b,c)?;}
 let selected=aliases.get(receiver).copied();
 let distinct=|name:&str,call:&Value|->Option<Value>{
  let target=selected?;let other=*aliases.get(name)?;if target==other{return None;}
  let (at,_)=span(&unit.source,call)?;
  let binding=bindings.get(name)?;let recorded=&binding["actualOriginalLocalBindingSourceSpan"];
  let start=usize::try_from(recorded[0].as_u64()?).ok()?;let end=usize::try_from(recorded[1].as_u64()?).ok()?;
  if binding["actualOriginalCallerSourcePath"]!=unit.path||binding["actualLocalBindingDefiniteOnOriginalNormalContinuation"]!=true||end>at||binding["actualOriginalLocalBindingSha256"]!=hash(unit.source.get(start..end)?){return None;}
  if rebindings.get(name).into_iter().flatten().any(|&(a,z)|z>end&&!(start<=a&&z<=end)){return None;}
  Some(json!({"actualDistinctOriginalReceiver":name,"actualDistinctOriginalReceiverAllocationIdentity":other,"actualTargetReceiverAllocationIdentity":target,"actualExactCallSourceSpan":span(&unit.source,call),"actualDistinctOriginalBinding":binding}))
 };
 fn scan(unit:&Unit,v:&Value,out:&mut BTreeSet<String>,ignored:&mut Vec<Value>,scope:&call_summary::Scope,locals:&BTreeSet<String>,excluded:&BTreeSet<(usize,usize)>,distinct:&impl Fn(&str,&Value)->Option<Value>,b:&mut Budget,c:&AtomicBool)->Result<(),String>{
  if !v.is_object()&&!v.is_array(){return Ok(());}check(b,c)?;if span(&unit.source,v).is_some_and(|(a,z)|excluded.iter().any(|(x,y)|*x<=a&&z<=*y)){return Ok(());}
  if matches!(k(v),"FunctionDef"|"AsyncFunctionDef"|"ClassDef"|"Lambda"){return Ok(());}
  if k(v)=="Call"{
   let(projected_call,_)=projected(v,scope,locals);
   let direct=if k(&v["func"])=="Attribute"{v["func"]["attr"].as_str().map(|m|(name(&v["func"]["value"]),m))}else{None};
   let resolved=method_call(&projected_call).map(|(r,m)|(Some(r),m));
   for (r,m) in direct.into_iter().chain(resolved).collect::<BTreeSet<_>>(){
    if let Some(mut proof)=r.and_then(|n|distinct(n,v)){proof["actualOriginalMethod"]=json!(m);let original_invocation=if direct==Some((r,m)){v}else{&projected_call};proof["actualOriginalInvocationArguments"]=json!({"positional":original_invocation["args"],"keywords":original_invocation["keywords"]});if !ignored.contains(&proof){ignored.push(proof);}}
    else{out.insert(m.into());}
   }
  }
  match v{Value::Object(o)=>for(key,x)in o{if !key.starts_with("_")&&!matches!(key.as_str(),"lineno"|"col_offset"|"end_lineno"|"end_col_offset"){scan(unit,x,out,ignored,scope,locals,excluded,distinct,b,c)?;}},Value::Array(a)=>for x in a{scan(unit,x,out,ignored,scope,locals,excluded,distinct,b,c)?;},_=>{}}Ok(())
 }
 let mut names=BTreeSet::new();let mut ignored=vec![];for row in body(function,"body"){scan(unit,row,&mut names,&mut ignored,scope,locals,excluded,&distinct,b,c)?;if matches!(k(row),"Return"|"Raise"){break;}}Ok((names,ignored))
}
// Only an actually generic repair objective without an anchored source
// role may use a unique concrete missing-state source contradiction as a
// proposal. Explicitly targeted other source roles are never broadened.
fn broad_repair_scope(roles:&Value,objective:&str)->bool{
 if roles["actualOriginalUnexecutedSourceRoleBindings"].as_array().into_iter().flatten().any(|r|r["actualUniqueSourceRoleHypothesis"].is_string()){return false;}
 let terms=words(objective);terms.iter().any(|w|matches!(w.as_str(),"fix"|"repair"|"correct"|"debug"))&&terms.iter().any(|w|matches!(w.as_str(),"bug"|"bugs"|"defect"|"defects"|"failure"|"failures"|"repository"|"project"|"software"))
}
#[derive(Clone)]struct State{order:Vec<usize>,definite:BTreeSet<String>,possible:BTreeSet<String>}
fn minimal(order:&[usize],writers:&[Writer],missing:&BTreeSet<String>,initial:&BTreeSet<String>)->bool{
 let mut required=missing.clone();for i in order.iter().rev(){let w=&writers[*i];if w.guaranteed.is_disjoint(&required){return false;}required.retain(|f|!w.guaranteed.contains(f));required.extend(w.requires.difference(initial).cloned());}required.is_empty()
}
fn same_independent_order(a:&[usize],z:&[usize],writers:&[Writer])->bool{
 let sa=a.iter().copied().collect::<BTreeSet<_>>();let sz=z.iter().copied().collect::<BTreeSet<_>>();if sa!=sz{return false;}
 let rank=z.iter().enumerate().map(|(i,k)|(*k,i)).collect::<BTreeMap<_,_>>();
 for(i,x)in a.iter().enumerate(){for y in &a[i+1..]{if rank[x]>rank[y]{let x=&writers[*x];let y=&writers[*y];if !x.writes.is_disjoint(&y.reads)||!y.writes.is_disjoint(&x.reads)||!x.writes.is_disjoint(&y.writes){return false;}}}}
 true
}
pub(super) fn propose(unit:&Unit,function:&Value,row:&Value,receiver:&str,consumer:&str,use_method:&Method,state:&Instance,aliases:&BTreeMap<String,usize>,class:&Class,roles:&Value,objective:&str,missing:&BTreeSet<String>,scope:&call_summary::Scope,locals:&BTreeSet<String>,bindings:&Bindings,b:&mut Budget,c:&AtomicBool)->Result<Option<Patch>,String>{propose_scoped(unit,function,row,receiver,consumer,use_method,state,aliases,class,roles,objective,missing,scope,locals,bindings,&BTreeSet::new(),b,c)}
pub(super) fn propose_scoped(unit:&Unit,function:&Value,row:&Value,receiver:&str,consumer:&str,use_method:&Method,state:&Instance,aliases:&BTreeMap<String,usize>,class:&Class,roles:&Value,objective:&str,missing:&BTreeSet<String>,scope:&call_summary::Scope,locals:&BTreeSet<String>,bindings:&Bindings,excluded:&BTreeSet<(usize,usize)>,b:&mut Budget,c:&AtomicBool)->Result<Option<Patch>,String>{
 // A possible prior field is not proven absent. Inserting a writer could
 // silently overwrite it; only actual absence under the closed source
 // path admits this alternative to reordering.
 if missing.is_empty()||!missing.is_disjoint(&state.possible_fields)||sensitive(receiver)||!bindings.contains_key(receiver)||!use_method.deletes.is_empty(){return Ok(None);}
 let(previous,distinct_calls)=existing_calls(unit,function,scope,locals,excluded,receiver,aliases,bindings,b,c)?;let mut writers=vec![];
 for(n,m)in &class.methods{check(b,c)?;if n==consumer||previous.contains(n){continue;}let Some(w)=writer(receiver,n,m,bindings,aliases,&distinct_calls)else{continue;};
  if !w.writes.is_disjoint(&state.possible_fields)||w.writes.intersection(&use_method.writes).any(|f|!missing.contains(f))||w.requires.iter().any(|f|state.possible_fields.contains(f)&&!state.fields.contains(f)){continue;}writers.push(w);
 }
 // Acquire dependencies backwards from the actual missing receiver field
 // obligations, not from a fixed operation vocabulary.
 let mut needed=missing.clone();loop{let before=needed.len();for w in &writers{check(b,c)?;if !w.guaranteed.is_disjoint(&needed){needed.extend(w.requires.difference(&state.fields).cloned());}}if needed.len()==before{break;}}
 writers.retain(|w|!w.guaranteed.is_disjoint(&needed));
 if writers.is_empty()||!writers.iter().any(|w|relevant(roles,objective,unit,function,class,consumer,&w.name,missing))&&!broad_repair_scope(roles,objective){return Ok(None);}
 // Search real source-defined causal writer chains. A writer may require
 // fields established by a different original method. No chosen writer
 // may overwrite previously existing or newly established state.
 let mut frontier=vec![State{order:vec![],definite:state.fields.clone(),possible:state.possible_fields.clone()}];let mut solution:Option<Vec<usize>>=None;let mut visited=BTreeMap::<(BTreeSet<usize>,BTreeSet<String>),Vec<usize>>::new();let mut expanded=0u64;let mut equivalent=0u64;
 while let Some(s)=frontier.pop(){check(b,c)?;expanded=expanded.saturating_add(1);
  let key=(s.order.iter().copied().collect::<BTreeSet<_>>(),s.definite.clone());if let Some(old)=visited.get(&key){if same_independent_order(old,&s.order,&writers){equivalent=equivalent.saturating_add(1);continue;}}else{visited.insert(key,s.order.clone());}
  if missing.is_subset(&s.definite){if !minimal(&s.order,&writers,missing,&state.fields){continue;}if let Some(old)=&solution{if !same_independent_order(old,&s.order,&writers){return Ok(None);}equivalent=equivalent.saturating_add(1);}else{solution=Some(s.order);}continue;}
  for(i,w)in writers.iter().enumerate().rev(){check(b,c)?;if s.order.contains(&i)||!w.requires.is_subset(&s.definite)||!w.writes.is_disjoint(&s.possible){continue;}let mut next=s.clone();next.order.push(i);next.definite.extend(w.guaranteed.iter().cloned());next.possible.extend(w.writes.iter().cloned());frontier.push(next);}
  let estimate=(frontier.len().saturating_add(visited.len())as u64).saturating_mul(((needed.len().saturating_add(state.possible_fields.len()).saturating_add(writers.len()))as u64).saturating_mul(96).saturating_add(256));
  if estimate>b.memory_limit()/8{return Err("E_RESOURCE: original absent lifecycle procedure synthesis requires renewed search memory".into());}
 }
 let Some(order)=solution else{return Ok(None);};if order.is_empty(){return Ok(None);}
 let(a,_)=span(&unit.source,row).ok_or("E_INTEGRITY: original missing initializer consumer source span absent")?;let indent=unit.source[..a].rsplit('\n').next().unwrap_or("");if !indent.chars().all(|ch|ch==' '||ch=='\t'){return Ok(None);}
 let mut after=String::new();for i in &order{after.push_str(&writers[*i].call);after.push('\n');after.push_str(indent);}
 let proof=json!({"actualOriginalCallerPath":unit.path,"actualOriginalCaller":function["name"],"actualOriginalConsumerSourceSite":span(&unit.source,row),"actualOriginalTerminalConsumer":k(row)=="Return","actualOriginalImportedClassPath":class.path,"actualOriginalImportedClassName":class.name,"actualOriginalClassAllocation":state.allocation,"actualOriginalReceiver":receiver,"actualOriginalDefiniteStateBeforeMissingProcedure":state.fields,"actualOriginalPossibleStateBeforeMissingProcedure":state.possible_fields,"actualOriginalMissingRequiredFields":missing,"actualOriginalCausallyRequiredInitializerFields":needed,"actualOriginalConsumerMethodOrFieldRead":use_method.source,"actualNewClosedLocalInitializerCallsDerived":true,"actualNoIdentifiedExistingCallsOfChosenMethodsOnOriginalNormallyReachableCallerSource":distinct_calls.is_empty(),"actualNoPossibleSameReceiverOriginalCallsOfChosenMethods":true,"actualDistinctReceiverOriginalCallWitnesses":distinct_calls,"actualExactMutuallyExclusiveSourceBranchSpansExcludedFromCallInventory":excluded,"actualAllOtherPossibleFutureCallerSourceCallsRetained":true,"actualOriginalInventedCausalInitializerProcedure":order.iter().map(|i|json!({"actualOriginalWriterMethod":writers[*i].name,"actualExistingSourceMethodDeclaration":writers[*i].source,"actualDerivedCallerInvocation":writers[*i].call,"actualOriginalDefiniteArgumentBindings":writers[*i].arguments,"actualOriginalRequiredPriorState":writers[*i].requires,"actualOriginalGuaranteedWrites":writers[*i].guaranteed,"actualOriginalPossibleWrites":writers[*i].writes})).collect::<Vec<_>>(),"actualOriginalInitializerSearchStatesExpanded":expanded,"actualIndependentSourceEquivalentOrderingAlternativesCollapsed":equivalent,"actualCompetingDistinctMinimalOriginalSourceProceduresAbsentInCompletedSearch":true,"actualPriorExistingSourceStatementsUnchanged":true,"actualNoExistingReceiverFieldsOverwritten":true,"actualSourceConditionalConsumerRequiresRuntimeIndependenceReview":true,"actualOriginalClassStateSummary":class.proof,"actualOriginalUserObjectiveSha256":hash(objective),"actualExternalEffectsIntroduced":false,"actualOriginalOwnerIntentIndependentlyEstablished":false,"actualRuntimeBehaviorEstablished":false});
 Ok(Some(Patch{path:unit.path.clone(),start:a,end:a,before:String::new(),after,proof}))
}
