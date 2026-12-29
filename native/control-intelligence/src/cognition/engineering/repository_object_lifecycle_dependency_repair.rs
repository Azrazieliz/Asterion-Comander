//! Derive a causal initialization plan from original caller dataflow. An
//! earlier missing state can be established by several existing producers,
//! including producers that depend on each other and are separated by
//! independent statements. Move only the requisite original closed calls;
//! preserve exact statement order for every other source operation.
use super::*;

#[derive(Clone,Default)]struct Effect{
 instance:Option<usize>,requires:BTreeSet<String>,reads:BTreeSet<String>,writes:BTreeSet<String>,guaranteed:BTreeSet<String>,deletes:BTreeSet<String>,conditional_consumer:bool,
 locals_read:BTreeSet<String>,locals_write:BTreeSet<String>,initializer:Option<String>,source:Value,forwarding:Value,
}
fn local_read(v:&Value,out:&mut BTreeSet<String>)->bool{match k(v){"Constant"=>true,"Name"=>name(v).is_some_and(|n|{out.insert(n.to_owned());true}),_=>false}}
fn args_read(call:&Value,out:&mut BTreeSet<String>)->bool{let Some(names)=expression_effects::call_argument_names(call)else{return false;};out.extend(names);true}
fn receiver_effect(id:usize,receiver:&str,target:Option<&str>,m:&Method)->Effect{let mut effect=Effect{instance:Some(id),requires:m.requires.clone(),reads:m.reads.clone(),writes:m.writes.clone(),guaranteed:m.guaranteed.clone(),deletes:m.deletes.clone(),conditional_consumer:!m.closed,source:m.source.clone(),..Effect::default()};effect.locals_read.insert(receiver.to_owned());if let Some(t)=target{effect.locals_write.insert(t.to_owned());}effect}
fn prior_binding(v:&Value,target:&str)->bool{
 if k(v)=="Name"&&name(v)==Some(target)&&matches!(k(&v["ctx"]),"Store"|"Del"){return true;}
 if matches!(k(v),"ClassDef"|"FunctionDef"|"AsyncFunctionDef"|"ExceptHandler"|"MatchAs"|"MatchStar")&&v["name"]==target{return true;}
 if k(v)=="MatchMapping"&&v["rest"]==target{return true;}
 if matches!(k(v),"Import"|"ImportFrom")&&body(v,"names").iter().any(|a|a["asname"].as_str().or_else(||a["name"].as_str().and_then(|n|n.split('.').next()))==Some(target)){return true;}
 match v{Value::Object(o)=>o.values().any(|x|prior_binding(x,target)),Value::Array(a)=>a.iter().any(|x|prior_binding(x,target)),_=>false}
}
pub(super) fn target_safe(function:&Value,row:&Value,target:Option<&str>,aliases:&BTreeMap<String,usize>)->bool{let Some(t)=target else{return true;};if let Some(id)=aliases.get(t){if aliases.iter().any(|(n,i)|n!=t&&i==id){return true;}}
 // A first local binding in the ordinary function body cannot release an
 // arbitrary prior external object. Nested/loop bindings may have earlier
 // iterations and are not assumed fresh.
 if arg_names(function).is_none_or(|a|a.contains(t)){return false;}
 let Some(at)=body(function,"body").iter().position(|v|v==row)else{return false;};!body(function,"body")[..at].iter().any(|v|prior_binding(v,t))
}
fn next_statement(function:&Value,row:&Value,aliases:&mut BTreeMap<String,usize>,instances:&BTreeMap<usize,Instance>,classes:&BTreeMap<(String,String),Class>,scope:&call_summary::Scope,locals:&BTreeSet<String>)->Option<Effect>{
 if let Some((target,actual_call))=assigned_call(row){if !target_safe(function,row,target,aliases){return None;}let (call,forwarding)=projected(actual_call,scope,locals);let call=&call;let(receiver,method)=method_call(call)?;let id=*aliases.get(receiver)?;let instance=instances.get(&id)?;let class=classes.get(&instance.class)?;let m=class.methods.get(method)?;
  if method=="__init__"||!m.closed||!simple_call_args(call)||!call_arity(m,call)||!no_instance_argument(call,aliases){return None;}
  let mut effect=receiver_effect(id,receiver,target,m);effect.conditional_consumer|=!forwarding.is_null();effect.forwarding=forwarding;if !args_read(call,&mut effect.locals_read){return None;}
  if target.is_none()&&!effect.guaranteed.is_empty()&&effect.deletes.is_empty(){effect.initializer=Some(method.to_owned());}
  if let Some(t)=target{aliases.remove(t);}return Some(effect);
 }
 if let Some((target,receiver,field,read))=field_read(row){if !target_safe(function,row,target,aliases){return None;}let id=*aliases.get(receiver)?;let inst=instances.get(&id)?;let class=classes.get(&inst.class)?;if field.starts_with("__")||sensitive(field)||class.proof["actualOriginalMethodStateAndLifecycleSummaries"].as_array().into_iter().flatten().any(|r|r["originalMethod"]==field){return None;}
  let mut effect=Effect{instance:Some(id),requires:BTreeSet::from([field.to_owned()]),reads:BTreeSet::from([field.to_owned()]),source:json!({"actualOriginalDirectInstanceFieldRead":field,"actualOriginalFieldReadAst":read}),..Effect::default()};effect.locals_read.insert(receiver.to_owned());if let Some(t)=target{effect.locals_write.insert(t.to_owned());aliases.remove(t);}return Some(effect);
 }
 if k(row)=="Assign"{if let [target]=body(row,"targets"){let t=name(target)?;if !target_safe(function,row,Some(t),aliases){return None;}let mut effect=Effect::default();if !local_read(&row["value"],&mut effect.locals_read){return None;}effect.locals_write.insert(t.to_owned());let inherited=name(&row["value"]).and_then(|n|aliases.get(n).copied());aliases.remove(t);if let Some(id)=inherited{aliases.insert(t.to_owned(),id);}effect.source=json!({"actualOriginalLocalBindingAst":row});return Some(effect);}}
 if k(row)=="Pass"||k(row)=="Expr"&&k(&row["value"])=="Constant"{return Some(Effect{source:json!({"actualOriginalInertStatementAst":row}),..Effect::default()});}
 // Control flow, unknown calls, allocation, dynamic dispatch and arbitrary
 // external operations are barriers, not assumed independent statements.
 None
}
fn write_roles(e:&Effect)->BTreeSet<String>{e.writes.union(&e.deletes).cloned().collect()}
/// A moved initializer can cross an original statement only when ordinary
/// local dataflow and exact object effects agree. The first failing consumer
/// is the sole exception to write/read independence, for the precise state
/// coordinates the original caller lacked. No other dependency is inverted.
fn independent(before:&Effect,moved:&Effect,repair_edge:Option<&BTreeSet<String>>)->bool{
 if !before.locals_write.is_disjoint(&moved.locals_read)||!before.locals_read.is_disjoint(&moved.locals_write)||!before.locals_write.is_disjoint(&moved.locals_write){return false;}
 if before.instance!=moved.instance||before.instance.is_none(){return true;}
 let before_writes=write_roles(before);let moved_writes=write_roles(moved);
 if !before_writes.is_disjoint(&moved_writes)||!before_writes.is_disjoint(&moved.requires){return false;}
 let inverted=moved_writes.intersection(&before.reads).cloned().collect::<BTreeSet<_>>();
 inverted.is_empty()||repair_edge.is_some_and(|r|inverted.is_subset(r))
}
fn ready_plan(effects:&[Effect],order:&[usize],instances:&BTreeMap<usize,Instance>)->bool{
 let mut states=instances.iter().map(|(i,x)|(*i,x.fields.clone())).collect::<BTreeMap<_,_>>();for i in order{let e=&effects[*i];if let Some(id)=e.instance{let Some(fields)=states.get_mut(&id)else{return false;};if !e.requires.is_subset(fields){return false;}for key in &e.deletes{fields.remove(key);}fields.extend(e.guaranteed.iter().cloned());}}
 true
}
/// Backward source liveness identifies only calls whose guaranteed writes
/// participate in closing the actual failing consumer's prerequisites. Keep
/// competing source producers until the actual dependency-order proof can
/// admit one. A blocked newest producer never hides an earlier valid path.
#[derive(Clone)]struct PlanState{cursor:usize,required:BTreeSet<String>,selected:Vec<usize>,needed:BTreeSet<String>}
fn search_plans<F>(effects:&[Effect],state:&Instance,id:usize,missing:&BTreeSet<String>,b:&mut Budget,c:&AtomicBool,mut admit:F)->Result<Option<Patch>,String>where F:FnMut(&[usize],&BTreeSet<String>)->Option<Patch>{
 let mut frontier=vec![PlanState{cursor:effects.len()-1,required:missing.clone(),selected:vec![],needed:missing.clone()}];let mut resident=0u64;
 while let Some(mut plan)=frontier.pop(){check(b,c)?;let size=|p:&PlanState|((p.required.iter().chain(&p.needed).map(|s|s.len().saturating_add(64)).sum::<usize>()).saturating_add(p.selected.len().saturating_mul(16)).saturating_add(128))as u64;resident=resident.saturating_sub(size(&plan));
  if plan.required.is_empty(){if plan.selected.first().copied()!=Some(effects.len()-1){continue;}plan.selected.reverse();let work=effects.len()as u64;b.spend(1,work.saturating_mul(plan.selected.len()as u64))?;if let Some(patch)=admit(&plan.selected,&plan.needed){return Ok(Some(patch));}continue;}
  if plan.cursor==0{continue;}let i=plan.cursor;plan.cursor-=1;let e=&effects[i];let eligible=e.instance==Some(id)&&e.initializer.is_some()&&!e.guaranteed.is_disjoint(&plan.required);
  if eligible{let mut chosen=plan.clone();chosen.required.retain(|field|!e.guaranteed.contains(field));for key in &e.requires{if !state.fields.contains(key){chosen.required.insert(key.clone());chosen.needed.insert(key.clone());}}chosen.selected.push(i);
   // The final source statement must participate in this new prefix; if it
   // is skipped the exact same shorter prefix was already investigated.
   if i!=effects.len()-1{resident=resident.saturating_add(size(&plan));frontier.push(plan);}
   resident=resident.saturating_add(size(&chosen));frontier.push(chosen);
  }else if i!=effects.len()-1{resident=resident.saturating_add(size(&plan));frontier.push(plan);}
  if resident>b.memory_limit()/4{return Err("E_RESOURCE: competing original lifecycle source producer plans need renewed memory".into());}
 }
 Ok(None)
}
fn plan_patch(unit:&Unit,function:&Value,rows:&[Value],effects:&[Effect],selected:&[usize],needed:&BTreeSet<String>,state:&Instance,id:usize,aliases:&BTreeMap<String,usize>,instances:&BTreeMap<usize,Instance>,class:&Class,roles:&Value,objective:&str,consumer:&str,missing:&BTreeSet<String>)->Option<Patch>{
 let moved=selected.iter().copied().collect::<BTreeSet<_>>();let end=*selected.last()?;
 if end==1&&selected.len()==1{return None;} // Existing adjacent proof is retained.
 if end+1!=rows.len(){return None;}
 if !selected.iter().any(|i|effects[*i].initializer.as_deref().is_some_and(|n|relevant(roles,objective,unit,function,class,consumer,n,missing))){return None;}
 for i in selected{for j in 0..*i{if moved.contains(&j){continue;}if !independent(&effects[j],&effects[*i],(j==0).then_some(missing)){return None;}}}
 let order=selected.iter().copied().chain((0..rows.len()).filter(|i|!moved.contains(i))).collect::<Vec<_>>();if !ready_plan(effects,&order,instances){return None;}
 let spans=rows.iter().map(|row|span(&unit.source,row)).collect::<Option<Vec<_>>>()?;let (a,_)=*spans.first()?;let (_,z)=*spans.last()?;let indent=unit.source[..a].rsplit('\n').next()?;
 if spans.iter().any(|(start,_)|unit.source[..*start].rsplit('\n').next()!=Some(indent)){return None;}
 let gaps=spans.windows(2).map(|p|{let gap=unit.source.get(p[0].1..p[1].0)?;if !gap.contains('\n')||!gap.chars().all(char::is_whitespace){return None;}Some(gap)}).collect::<Option<Vec<_>>>()?;
 let mut replacement=String::new();for(pos,i)in order.iter().enumerate(){if pos>0{replacement.push_str(gaps[pos-1]);}replacement.push_str(unit.source.get(spans[*i].0..spans[*i].1)?);}
 let conditional=effects.iter().any(|e|e.conditional_consumer);let proof=json!({"actualOriginalCallerPath":unit.path,"actualOriginalCaller":function["name"],"actualOriginalImportedClassPath":class.path,"actualOriginalImportedClassName":class.name,"actualOriginalImportedClassModule":class.module,"actualOriginalClassAllocation":state.allocation,"actualOriginalReceiverAliases":aliases.iter().filter(|(_,key)|**key==id).map(|(n,_)|n).collect::<Vec<_>>(),"actualDefiniteSourceStateBeforeConsumer":state.fields,"actualOriginalMissingRequiredFields":missing,"actualOriginalCausallyRequiredInitializerFields":needed,"actualOriginalConsumerMethodOrFieldRead":effects[0].source,"actualOriginalExistingInitializerMethods":selected.iter().map(|i|json!({"originalStatementOrdinal":i,"method":effects[*i].initializer,"actualClosedSourceSummary":effects[*i].source,"actualOriginalForwardingWitness":effects[*i].forwarding})).collect::<Vec<_>>(),"actualOriginalCallerDataflow":effects.iter().enumerate().map(|(i,e)|json!({"originalStatementOrdinal":i,"instance":e.instance,"requires":e.requires,"reads":e.reads,"conditionedOnUnresolvedDynamicConsumerEvaluation":e.conditional_consumer,"possibleWrites":e.writes,"guaranteedWrites":e.guaranteed,"possibleDeletes":e.deletes,"localReads":e.locals_read,"localWrites":e.locals_write,"actualOriginalStatementSpan":spans[i],"actualSourceStatementSha256":hash(&unit.source[spans[i].0..spans[i].1]),"actualOriginalStateProof":e.source,"actualOriginalForwardingSourceWitness":e.forwarding})).collect::<Vec<_>>(),"actualOriginalStatementOrder":(0..rows.len()).collect::<Vec<_>>(),"actualDerivedStatementOrder":order,"actualOriginalAllStatementsRetainedExactlyOnce":true,"actualNonInitializerOriginalRelativeOrderRetained":true,"actualOriginalReadWriteDependenciesPreservedExceptPreciselyMissingConsumerState":!conditional,"actualSourceConditionalConsumerRequiresRuntimeIndependenceReview":conditional,"actualExternalEffectIndependenceEstablishedBySource":!conditional,"actualDerivedNormalStatePathEstablishedByStaticSourceEffects":!conditional,"actualOriginalClassStateSummary":class.proof,"actualOriginalUserObjectiveSha256":hash(objective),"actualExternalEffectsIntroduced":false,"actualRuntimeBehaviorEstablished":false});
 Some(Patch{path:unit.path.clone(),start:a,end:z,before:unit.source.get(a..z)?.to_owned(),after:replacement,proof})
}
pub(super) fn propose(unit:&Unit,function:&Value,rows:&[Value],target:Option<&str>,consumer:&str,use_method:&Method,state:&Instance,id:usize,aliases:&BTreeMap<String,usize>,instances:&BTreeMap<usize,Instance>,class:&Class,classes:&BTreeMap<(String,String),Class>,roles:&Value,objective:&str,missing:&BTreeSet<String>,scope:&call_summary::Scope,locals:&BTreeSet<String>,b:&mut Budget,c:&AtomicBool)->Result<Option<Patch>,String>{
 let Some(first)=rows.first()else{return Ok(None);};let mut current_aliases=aliases.clone();let mut initial=if let Some((_,actual_call))=assigned_call(first){let (call,forwarding)=projected(actual_call,scope,locals);let Some((receiver,_))=method_call(&call)else{return Ok(None);};let mut e=receiver_effect(id,receiver,target,use_method);if !args_read(&call,&mut e.locals_read){return Ok(None);}e.conditional_consumer|=!simple_call_args(&call)||!forwarding.is_null();e.forwarding=forwarding;e}else if let Some((_,receiver,_,_))=field_read(first){receiver_effect(id,receiver,target,use_method)}else{return Ok(None);};initial.initializer=None;initial.conditional_consumer|=!target_safe(function,first,target,aliases);
 if let Some(t)=target{current_aliases.remove(t);}let mut effects=vec![initial];
 for(i,row)in rows.iter().enumerate().skip(1){check(b,c)?;let Some(effect)=next_statement(function,row,&mut current_aliases,instances,classes,scope,locals)else{break;};let candidate=effect.instance==Some(id)&&effect.initializer.is_some();effects.push(effect);
  if !candidate{continue;}if let Some(patch)=search_plans(&effects,state,id,missing,b,c,|selected,needed|plan_patch(unit,function,&rows[..=i],&effects,selected,needed,state,id,aliases,instances,class,roles,objective,consumer,missing))?{return Ok(Some(patch));}
 }
 Ok(None)
}
