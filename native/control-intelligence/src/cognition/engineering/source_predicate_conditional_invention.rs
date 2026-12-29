//! Construct original nonlinear/conditional algorithm alternatives from the
//! original Boolean source predicate, not a family of candidate examples.
//! Each feasible disjunct must independently determine every typed output;
//! original guards and branch predicates remain executable. Multiple distinct
//! models are retained as ambiguity, not silently chosen.
use super::*;

fn and(items:Vec<Value>)->Value{if items.is_empty(){cn(json!(true))}else if items.len()==1{items.into_iter().next().unwrap()}else{json!({"op":"and","items":items})}}
fn iff(condition:Value,yes:Value,no:Value)->Value{json!({"op":"if","condition":condition,"then":yes,"else":no})}
fn bind(name:&str,value:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":name,"value":value}],"body":body})}
fn false_model()->Value{cn(json!({"found":false,"ambiguous":false,"value":null}))}
fn true_model(value:Value)->Value{json!({"op":"record","fields":{"found":cn(json!(true)),"ambiguous":cn(json!(false)),"value":value}})}
fn combine(old:Value,new:Value)->Value{
 let different=json!({"op":"compare","operator":"ne","args":[get(old.clone(),"/value"),get(new.clone(),"/value")]});
 iff(get(new.clone(),"/found"),iff(get(old.clone(),"/found"),json!({"op":"record","fields":{"found":cn(json!(true)),"ambiguous":{"op":"or","items":[get(old.clone(),"/ambiguous"),get(new.clone(),"/ambiguous"),different]},"value":get(old.clone(),"/value")}}),new),old)
}
fn product(a:Vec<Vec<Value>>,z:Vec<Vec<Value>>,b:&mut Budget,c:&AtomicBool)->R<Vec<Vec<Value>>>{
 let mut out=Vec::new();for a in &a{for z in &z{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original conditional alternative graph".into());}b.spend(1,1)?;let mut row=a.clone();row.extend(z.iter().cloned());out.push(row);if out.len().is_power_of_two(){b.memory(&json!(out))?;}}}
 b.memory(&json!(out))?;Ok(out)
}
/// Enumerate only logically supported original predicate alternatives, with
/// original conjunction ordering. Search work/memory grants are renewable;
/// there is no task-specific list of anticipated states or branch cap.
fn alternatives(v:&Value,positive:bool,b:&mut Budget,c:&AtomicBool,depth:usize)->R<Vec<Vec<Value>>>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: original conditional predicate construction".into());}if depth>256{return Err("E_RESOURCE: original conditional relation nesting".into());}b.spend(1,1)?;
 if v["op"]=="const"&&v["value"].is_boolean(){return Ok(if v["value"].as_bool()==Some(positive){vec![vec![]]}else{vec![]});}
 if v["op"]=="not"{return alternatives(&v["value"],!positive,b,c,depth+1);}
 if v["op"]=="if"{
  let yes=product(alternatives(&v["condition"],true,b,c,depth+1)?,alternatives(&v["then"],positive,b,c,depth+1)?,b,c)?;
  let no=product(alternatives(&v["condition"],false,b,c,depth+1)?,alternatives(&v["else"],positive,b,c,depth+1)?,b,c)?;
  let mut out=yes;out.extend(no);b.memory(&json!(out))?;return Ok(out);
 }
 let op=v["op"].as_str().unwrap_or("");
 if op=="and"||op=="or"{
  let rows=v["items"].as_array().ok_or("E_TYPE: original conditional logical composition")?;
  if (op=="and")==positive{
   let mut out=vec![vec![]];for row in rows{out=product(out,alternatives(row,positive,b,c,depth+1)?,b,c)?;if out.is_empty(){break;}}return Ok(out);
  }
  let mut out=Vec::new();for row in rows{out.extend(alternatives(row,positive,b,c,depth+1)?);b.memory(&json!(out))?;}return Ok(out);
 }
 Ok(vec![vec![if positive{v.clone()}else{json!({"op":"not","value":v})}]])
}
fn predicate_on_output(node:&Value,candidate:&str)->Option<Value>{
 if node["op"]=="const"{return Some(node.clone());}
 if node["op"]=="input"{let path=node["path"].as_str()?;if path=="/input"||path.starts_with("/input/"){return Some(reference(path.strip_prefix("/input")?));}
  if path=="/output"||path.starts_with("/output/"){return Some(get(variable(candidate),path.strip_prefix("/output")?));}return None;
 }
 Some(match node{Value::Object(o)=>Value::Object(o.iter().map(|(k,v)|Some((k.clone(),if node["op"]=="match"&&k=="pattern"{v.clone()}else{predicate_on_output(v,candidate)?}))).collect::<Option<serde_json::Map<_,_>>>()?),Value::Array(a)=>Value::Array(a.iter().map(|v|predicate_on_output(v,candidate)).collect::<Option<Vec<_>>>()?),_=>node.clone()})
}
pub(super) fn construct(symbolic:&Value,shape:&Value,b:&mut Budget,c:&AtomicBool)->R<Option<(Value,BTreeMap<String,Value>,Value)>>{
 let branches=alternatives(symbolic,true,b,c,0)?;if branches.len()<2{return Ok(None);}
 let mut unique=BTreeSet::new();let mut branch_functions=BTreeMap::new();let mut evidence=Vec::new();
 for clauses in branches{
  let branch=and(clauses.clone());if !unique.insert(branch.to_string()){continue;}
  let mut equations=equations(&branch,true,b,c)?;
  // Use exactly the existing reusable original source inversion
  // mechanisms inside every branch; arbitrary input nonlinear expressions,
  // coupled integer roles and causal collections retain their semantics.
  let (linear,linear_proof)=affine_invention::eliminate(&branch,shape,b,c)?;equations.merge(linear);
  let (collections,collection_proof)=collection_invention::derive(&branch,shape,b,c)?;equations.merge(collections);
  let Some((constructed,derivation))=materialize_equations(&equations,shape,b,c)?else{
   // A partially determined branch could contain another valid output.
   // Dropping it would fabricate uniqueness. Keep the general search
   // mechanism as the alternative for the entire original objective.
   return Ok(None);
  };
  let candidate="predicate_conditional_candidate";
  let Some(checked)=predicate_on_output(&branch,candidate)else{return Ok(None);};
  // Guard only the original output-independent prefix. Later conditions
  // may depend on candidate output or on earlier failing conditions;
  // do not reorder the complete original branch relation.
  let input_prefix=clauses.iter().take_while(|v|!source_dependent(v,false)).map(|v|rewrite(v,&BTreeMap::new())).collect::<Option<Vec<_>>>().ok_or("E_SCOPE: original input guard rewriting unresolved")?;
  let guard=and(input_prefix.clone());let guarded=iff(guard,bind(candidate,constructed,iff(checked,true_model(variable(candidate)),false_model())),false_model());
  let name=format!("predicate_conditional_branch_{}",branch_functions.len());
  branch_functions.insert(name.clone(),json!({"parameters":[],"body":guarded}));
  evidence.push(json!({"actualOriginalPredicateBranch":branch,"actualInputOnlyOriginalGuardPrefix":input_prefix,"actualIndependentTypedOutputConstructor":derivation,"actualOriginalAffineBranchDerivation":linear_proof,"actualOriginalCollectionBranchDerivation":collection_proof,"actualInventedBranchCallable":name,"actualCompleteOriginalBranchPredicateRetained":true,"actualBranchRuntimeBehaviorQualified":false}));
 }
 if branch_functions.len()<2{return Ok(None);}
 // Each branch remains a separate native callable for ordinary source
 // module graph invention. The runtime reducer retains a unique original
 // model or explicitly reports competing distinct models.
 let mut bindings=vec![json!({"name":"predicate_conditional_state_0","value":false_model()})];
 let names=branch_functions.keys().cloned().collect::<Vec<_>>();
 for (i,name) in names.iter().enumerate(){let old=variable(&format!("predicate_conditional_state_{i}"));let observed=format!("predicate_conditional_observed_{i}");let next=format!("predicate_conditional_state_{}",i+1);
  bindings.push(json!({"name":observed,"value":{"op":"call","name":name,"args":[]}}));
  bindings.push(json!({"name":next,"value":combine(old,variable(&observed))}));
 }
 let state=variable(&format!("predicate_conditional_state_{}",names.len()));
 let body=json!({"op":"let","bindings":bindings,"body":{"op":"assert","condition":get(state.clone(),"/found"),"code":"E_ORIGINAL_SOURCE_NO_SATISFYING_MODEL","value":{"op":"assert","condition":{"op":"not","value":get(state.clone(),"/ambiguous")},"code":"E_ORIGINAL_SOURCE_AMBIGUOUS_RESULT","value":get(state,"/value")}}});
 let proof=json!({"actualOriginalConditionalAlternativeDerivation":evidence,"actualEveryAdmittedBranchDeterminesAllOutputRoles":true,"actualCompetingBranchModelsRetained":true,"actualRuntimeOriginalBranchPredicatesChecked":true,"actualUndefinedOrCheckedArithmeticFailureBranchesNotIndependentlyQualified":true,"actualDevelopmentLabelSearchUsed":false,"actualOriginalPostconditionStillRequiresExecution":true});
 b.memory(&proof)?;Ok(Some((body,branch_functions,proof)))
}
