//! Reuse actual source Boolean query mechanisms as computational planning
//! goal predicates. Their exact source interface and return projection are
//! frozen before source observations; no new goal semantics or truth values
//! are inferred from superficially similar application names.
use super::*;
use control_source_compiler::value_projection::guaranteed_fields;

#[derive(Clone)]
pub(super) struct PredicateDomain{pub id:String,pub command:String,pub result_path:String,pub args:Value,pub evidence:Value,pub observed_goals:Vec<Value>,title:String}
impl PredicateDomain{
 pub(super) fn manifest(&self)->Value{json!({"actualGoalIdentity":self.id,"actualSourceCommand":self.command,"actualSourceOperation":self.title,"actualOriginalTypedArguments":self.args,"actualBooleanSourceResultProjection":self.result_path,"actualOriginalPredicateEvidence":self.evidence,"actualOriginalSourcePredicateDoesNotCommitState":true,"actualOriginalOwnerGoalTruthEstablished":false})}
}
fn paths(shape:&Value,path:&str,out:&mut Vec<String>)->R<()>{if shape["kind"]=="boolean"{out.push(path.into());return Ok(());}for(k,t)in guaranteed_fields(shape)?{paths(&t,&format!("{path}/{}",esc(&k)),out)?;}Ok(())}
fn direct_read_only(op:&Value)->bool{if let Some(writes)=op["actualOriginalStateSlotWrites"].as_object(){return writes.is_empty()&&op["actualOriginalStateSlotReads"].as_object().is_some_and(|r|!r.is_empty());}op["actualOriginalStateFormal"].is_string()&&op.get("actualOriginalStateReturnProjection")==Some(&Value::Null)}
fn observed(histories:&Value,command:&str)->Vec<(Value,Value,Value)>{let mut out=vec![];let mut seen=BTreeSet::new();let mut add=|state:&Value,event:&Value,output:&Value|{if state.is_object()&&event["operation"]==command&&output.get("state")==Some(state)&&event["arguments"].is_object()&&seen.insert(json!([state,event]).to_string()){out.push((state.clone(),event.clone(),output.clone()));}};
 for row in histories.as_array().into_iter().flatten(){add(&row["actualOriginalPreState"],&row["actualPublicEvent"],&row["actualComposedSourceStateAndResult"]);for item in row["actualComposedSourceStateTrajectory"].as_array().into_iter().flatten(){add(&item["input"]["state"],&item["input"]["event"],&item["actualNativeComposedOutput"]);}}out
}
pub(super) fn derive(architecture:&Value,source:&Value,histories:&Value,b:&mut Budget,c:&AtomicBool)->R<(Vec<PredicateDomain>,Value)>{
 let mut domains=vec![];let mut unresolved=vec![];
 for op in architecture["actualOriginalCommandInterfaces"].as_array().into_iter().flatten(){let Some(command)=op["actualCommandIdentity"].as_str()else{continue;};if !direct_read_only(op)||op["actualOriginalSourceReturnShape"].is_null(){continue;}let args=&op["actualOriginalTypedArguments"];let output=&op["actualOriginalSourceReturnShape"];let mut result_paths=vec![];paths(output,"",&mut result_paths)?;if result_paths.is_empty(){continue;}
  let inventory=observed(histories,command);if inventory.len()<2{unresolved.push(json!({"actualSourceCommand":command,"actualOriginalBooleanQueryObservationsInsufficient":true}));continue;}
  for path in result_paths{
   let id=digest("control.source-planner-boolean-goal",&json!({"actualSourceCommand":command,"actualOriginalSourceBinding":op["actualOriginalSourceBinding"],"actualResultPath":path,"actualArguments":args}))?;
   let frozen=json!({"actualGoalIdentity":id,"actualSourceCommand":command,"actualOriginalSourceBinding":op["actualOriginalSourceBinding"],"actualBooleanResultProjection":path,"actualOriginalTypedArguments":args});
   let mut distinct=BTreeSet::new();for(_,_,output)in &inventory{if let Some(v)=output["result"].pointer(&path).and_then(Value::as_bool){distinct.insert(v);}}if distinct.len()!=2{unresolved.push(json!({"actualFrozenSourcePredicate":frozen,"actualOriginalBooleanTruthVariationNotObserved":true}));continue;}
   // Freeze source-selected interface first. A fresh exact reducer execution
   // of a distinct query input checks the original Boolean result and the
   // full original state remains unchanged.
   let(state,event,expected)=inventory.last().unwrap();let actual=match b.run(source,&json!({"state":state,"event":event}),c){Ok(x)=>x,Err(e)if e.starts_with("E_RESOURCE")=>{unresolved.push(json!({"actualFrozenSourcePredicate":frozen,"actualIndependentSourcePredicateReplayResourcePending":true}));return Ok((domains,json!({"actualSourcePredicateDiscoveryUnresolved":unresolved,"actualResourcePending":true})));},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{unresolved.push(json!({"actualFrozenSourcePredicate":frozen,"actualFreshOriginalPredicateSourceReplayUnavailable":true}));continue;}};
   if actual["output"]!=*expected||actual["output"]["state"]!=*state{unresolved.push(json!({"actualFrozenSourcePredicate":frozen,"actualFreshOriginalPredicateSourceReplayContradicted":true}));continue;}
   let observed_goals=inventory.iter().filter_map(|(state,event,out)|Some(json!({"state":state,"goal":{"kind":"source-predicate","predicate":id,"arguments":event["arguments"],"equals":out["result"].pointer(&path)?.as_bool()?}}))).collect::<Vec<_>>();
   let evidence=json!({"actualFrozenSourcePredicateDigest":digest("control.source-planner-frozen-boolean-goal",&frozen)?,"actualOriginalBooleanSourceObservationCount":inventory.len(),"actualDistinctOriginalBooleanOutcomes":distinct,"actualFreshOriginalPredicateInputDigest":digest("control.source-planner-query-input",&json!([state,event]))?,"actualFreshOriginalPredicateReducerReceipt":actual["receipt"],"actualOwnerGoalIndependentlyEstablished":false});
   domains.push(PredicateDomain{id,command:command.into(),result_path:path,args:args.clone(),evidence,observed_goals,title:op["actualSourceOperation"].as_str().unwrap_or(command).into()});
  }
 }
 Ok((domains,json!({"actualSourcePredicateDiscoveryUnresolved":unresolved,"actualResourcePending":false})))
}
/// Compile exact source query identity + typed argument invocation into a
/// computational goal. A source predicate rejection does not establish a
/// false result. Non-predicate source failures remain source errors.
pub(super) fn expression(domains:&[PredicateDomain],entry:&str,state:Value,constraint:Value)->Value{
 let mut result=val(json!(false));for d in domains.iter().rev(){
  let condition=eq(field(constraint.clone(),"predicate"),val(json!(d.id)));let selected=v("source_goal_predicate_evaluation");
  let value=field(selected.clone(),"value");let result_value=g(field(value.clone(),"result"),&d.result_path);
  let yes=bind(vec![("source_goal_predicate_evaluation",json!({"op":"attempt","value":call(entry,vec![rec(vec![("state",state.clone()),("event",event(&d.command,field(constraint.clone(),"arguments")))])])}))],iff(field(selected,"accepted"),and(vec![eq(field(value,"state"),state.clone()),eq(result_value,field(constraint.clone(),"equals"))]),val(json!(false))));
  result=iff(condition,yes,result);
 }result
}
pub(super) fn matches(domains:&[PredicateDomain],source:&Value,state:&Value,constraint:&Value,b:&mut Budget,c:&AtomicBool)->R<bool>{
 let Some(d)=domains.iter().find(|d|constraint["predicate"]==d.id)else{return Ok(false);};let expected=constraint["equals"].as_bool().ok_or("E_TYPE: source predicate target truth value")?;let action=json!({"operation":d.command,"arguments":constraint["arguments"]});
 match b.run(source,&json!({"state":state,"event":action}),c){Ok(actual)=>{let r=&actual["output"];Ok(r["state"]==*state&&r["result"].pointer(&d.result_path).and_then(Value::as_bool)==Some(expected))},Err(e)if e.contains("E_PREDICATE")=>Ok(false),Err(e)=>Err(e)}
}
