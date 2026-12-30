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
fn writer(receiver:&str,method_name:&str,method:&Method,bindings:&Bindings,aliases:&BTreeMap<String,usize>)->Option<Writer>{
 if !method.closed||sensitive(method_name)||method_name.starts_with("__")||!method.deletes.is_empty()||method.guaranteed.is_empty()||!method.guaranteed.is_subset(&method.writes){return None;}
 let signature=&method.signature;if !signature["vararg"].is_null()||!signature["kwarg"].is_null(){return None;}
 let positional_only=body(signature,"posonlyargs").len();let positionals=body(signature,"posonlyargs").iter().chain(body(signature,"args")).collect::<Vec<_>>();if positionals.is_empty(){return None;}
 let defaults=body(signature,"defaults");let required=positionals.len().checked_sub(defaults.len())?;let mut arguments=vec![];let mut evidence=vec![];
 for(i,a)in positionals.iter().enumerate().skip(1){let n=a["arg"].as_str()?;
  if i<required{let proof=usable(n,bindings,aliases)?;arguments.push(if i<positional_only{n.to_owned()}else{format!("{n}={n}")});evidence.push(json!({"actualInitializerFormal":n,"actualOriginalCallerValueBinding":proof,"actualPositionalOnly":i<positional_only,"actualArgumentExpression":n,"actualOriginalExactNameRoleBinding":true}));}
  else{let d=defaults.get(i-required)?;if !literal_default(d){return None;}evidence.push(json!({"actualInitializerFormal":n,"actualExistingSourceDeclaredDefault":d,"actualDefaultNotOverwritten":true}));}
 }
 for(i,a)in body(signature,"kwonlyargs").iter().enumerate(){let n=a["arg"].as_str()?;let default=signature["kw_defaults"].get(i)?;if default.is_null(){let proof=usable(n,bindings,aliases)?;arguments.push(format!("{n}={n}"));evidence.push(json!({"actualInitializerFormal":n,"actualOriginalCallerValueBinding":proof,"actualOriginalExactNameRoleBinding":true,"actualOriginalKeywordOnly":true,"actualArgumentExpression":n}));}else{if !literal_default(default){return None;}evidence.push(json!({"actualInitializerFormal":n,"actualExistingSourceDeclaredDefault":default,"actualDefaultNotOverwritten":true}));}}
 Some(Writer{name:method_name.to_owned(),call:format!("{receiver}.{method_name}({})",arguments.join(", ")),arguments:json!(evidence),requires:method.requires.clone(),reads:method.reads.clone(),writes:method.writes.clone(),guaranteed:method.guaranteed.clone(),source:method.source.clone()})
}
fn existing_calls(unit:&Unit,function:&Value,scope:&call_summary::Scope,locals:&BTreeSet<String>,excluded:&BTreeSet<(usize,usize)>,b:&mut Budget,c:&AtomicBool)->Result<BTreeSet<String>,String>{
 fn scan(unit:&Unit,v:&Value,out:&mut BTreeSet<String>,scope:&call_summary::Scope,locals:&BTreeSet<String>,excluded:&BTreeSet<(usize,usize)>,b:&mut Budget,c:&AtomicBool)->Result<(),String>{if !v.is_object()&&!v.is_array(){return Ok(());}check(b,c)?;if span(&unit.source,v).is_some_and(|(a,z)|excluded.iter().any(|(x,y)|*x<=a&&z<=*y)){return Ok(());}
  if matches!(k(v),"FunctionDef"|"AsyncFunctionDef"|"ClassDef"|"Lambda"){return Ok(());}
  if k(v)=="Call"{if k(&v["func"])=="Attribute"{if let Some(n)=v["func"]["attr"].as_str(){out.insert(n.to_owned());}}let(projected,_)=projected(v,scope,locals);if let Some((_,method))=method_call(&projected){out.insert(method.to_owned());}}
  match v{Value::Object(o)=>for(key,x)in o{if !key.starts_with("_")&&!matches!(key.as_str(),"lineno"|"col_offset"|"end_lineno"|"end_col_offset"){scan(unit,x,out,scope,locals,excluded,b,c)?;}},Value::Array(a)=>for x in a{scan(unit,x,out,scope,locals,excluded,b,c)?;},_=>{}}Ok(())
 }
 let mut names=BTreeSet::new();for row in body(function,"body"){scan(unit,row,&mut names,scope,locals,excluded,b,c)?;if matches!(k(row),"Return"|"Raise"){break;}}Ok(names)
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
 let mut required=missing.clone();for i in order.iter().rev(){let w=&writers[*i];if w.guaranteed.is_disjoint(&required)||!w.writes.is_subset(&required){return false;}required.retain(|f|!w.guaranteed.contains(f));required.extend(w.requires.difference(initial).cloned());}required.is_empty()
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
 let previous=existing_calls(unit,function,scope,locals,excluded,b,c)?;let mut writers=vec![];
 for(n,m)in &class.methods{check(b,c)?;if n==consumer||previous.contains(n){continue;}let Some(w)=writer(receiver,n,m,bindings,aliases)else{continue;};
  if !w.writes.is_disjoint(&state.possible_fields)||w.writes.intersection(&use_method.writes).any(|f|!missing.contains(f))||w.requires.iter().any(|f|state.possible_fields.contains(f)&&!state.fields.contains(f)){continue;}writers.push(w);
 }
 // Acquire dependencies backwards from the actual missing receiver field
 // obligations, not from a fixed operation vocabulary.
 let mut needed=missing.clone();loop{let before=needed.len();for w in &writers{check(b,c)?;if !w.guaranteed.is_disjoint(&needed){needed.extend(w.requires.difference(&state.fields).cloned());}}if needed.len()==before{break;}}
 writers.retain(|w|!w.guaranteed.is_disjoint(&needed)&&w.writes.is_subset(&needed));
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
 let proof=json!({"actualOriginalCallerPath":unit.path,"actualOriginalCaller":function["name"],"actualOriginalConsumerSourceSite":span(&unit.source,row),"actualOriginalTerminalConsumer":k(row)=="Return","actualOriginalImportedClassPath":class.path,"actualOriginalImportedClassName":class.name,"actualOriginalClassAllocation":state.allocation,"actualOriginalReceiver":receiver,"actualOriginalDefiniteStateBeforeMissingProcedure":state.fields,"actualOriginalPossibleStateBeforeMissingProcedure":state.possible_fields,"actualOriginalMissingRequiredFields":missing,"actualOriginalCausallyRequiredInitializerFields":needed,"actualOriginalConsumerMethodOrFieldRead":use_method.source,"actualNewClosedLocalInitializerCallsDerived":true,"actualNoIdentifiedExistingCallsOfChosenMethodsOnOriginalNormallyReachableCallerSource":true,"actualExactMutuallyExclusiveSourceBranchSpansExcludedFromCallInventory":excluded,"actualAllOtherPossibleFutureCallerSourceCallsRetained":true,"actualOriginalInventedCausalInitializerProcedure":order.iter().map(|i|json!({"actualOriginalWriterMethod":writers[*i].name,"actualExistingSourceMethodDeclaration":writers[*i].source,"actualDerivedCallerInvocation":writers[*i].call,"actualOriginalDefiniteArgumentBindings":writers[*i].arguments,"actualOriginalRequiredPriorState":writers[*i].requires,"actualOriginalGuaranteedWrites":writers[*i].guaranteed,"actualOriginalPossibleWrites":writers[*i].writes})).collect::<Vec<_>>(),"actualOriginalInitializerSearchStatesExpanded":expanded,"actualIndependentSourceEquivalentOrderingAlternativesCollapsed":equivalent,"actualCompetingDistinctMinimalOriginalSourceProceduresAbsentInCompletedSearch":true,"actualPriorExistingSourceStatementsUnchanged":true,"actualNoExistingReceiverFieldsOverwritten":true,"actualSourceConditionalConsumerRequiresRuntimeIndependenceReview":true,"actualOriginalClassStateSummary":class.proof,"actualOriginalUserObjectiveSha256":hash(objective),"actualExternalEffectsIntroduced":false,"actualOriginalOwnerIntentIndependentlyEstablished":false,"actualRuntimeBehaviorEstablished":false});
 Ok(Some(Patch{path:unit.path.clone(),start:a,end:a,before:String::new(),after,proof}))
}
