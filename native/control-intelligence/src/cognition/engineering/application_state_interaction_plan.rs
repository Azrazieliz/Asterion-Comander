//! Derive application-specific state navigation and affordances from the
//! original command ABI and actual source-derived command histories. No screen
//! or business entity family is predeclared; unresolved row identity and
//! source effect authority remain distinct from presentation.
use super::*;
use control_source_compiler::value_projection::{guaranteed_fields,implies};
#[path="application_workflow_surface.rs"] mod workflow_surface;
pub(super) fn compile_surfaces(plan:&Value)->(String,String){workflow_surface::compile(plan)}

fn history_rows<'a>(histories:&'a Value)->Vec<(&'a Value,&'a Value,&'a Value)>{
 let mut out=vec![];for history in histories.as_array().into_iter().flatten(){for row in history["actualComposedSourceStateTrajectory"].as_array().into_iter().flatten(){if row["input"]["state"].is_object()&&row["actualNativeComposedOutput"]["state"].is_object(){out.push((&row["input"]["state"],&row["input"]["event"],&row["actualNativeComposedOutput"]["state"]));}}}
 // Single resource construction keeps direct source command replays.
 for row in histories.as_array().into_iter().flatten(){if row["actualOriginalPreState"].is_object()&&row["actualComposedSourceStateAndResult"]["state"].is_object(){out.push((&row["actualOriginalPreState"],&row["actualPublicEvent"],&row["actualComposedSourceStateAndResult"]["state"]));}}out
}
fn named_role(oper:&Value,slot:&str)->bool{
 if let Some(r)=oper["actualOriginalStateSlotReads"].as_object(){return r.values().any(|v|v==slot)||oper["actualOriginalStateSlotWrites"].get(slot).is_some();}
 slot=="value"&&oper["actualOriginalStateFormal"].is_string()
}
fn key_candidates(shape:&Value,observations:&[&Value])->Vec<Value>{
 let Ok(fields)=guaranteed_fields(&shape["items"])else{return vec![];};let mut keys=vec![];for(k,t)in fields{if !matches!(t["kind"].as_str(),Some("string"|"integer"|"unsignedInteger")){continue;}
  let mut valid=true;let mut enough=BTreeSet::new();let mut population=BTreeSet::new();for row in observations{let Some(items)=row.as_array()else{valid=false;break;};let mut seen=BTreeSet::new();for item in items{let Some(v)=item.get(&k)else{valid=false;break;};if !source_projection::matches_value_shape(&t,v).unwrap_or(false)||!seen.insert(v.to_string()){valid=false;break;}population.insert(v.to_string());}if items.len()>=2{enough.insert(row.to_string());}}
  if valid&&enough.len()>=2&&population.len()>=2{keys.push(json!({"field":k,"shape":t,"actualDistinctObservedValues":population.len(),"actualMultiRecordStateObservationCount":enough.len(),"actualIdentityGloballyEstablished":false}));}
 }keys
}
fn observed_bindings(op:&Value,slot:&str,key:&Value,rows:&[(&Value,&Value,&Value)])->Vec<Value>{
 let Some(name)=key["field"].as_str()else{return vec![];};let Some(formal)=op["actualOriginalTypedArguments"]["fields"].get(name)else{return vec![];};
 if source_projection::record_field_optional(&op["actualOriginalTypedArguments"],name)||!implies(&key["shape"],formal).unwrap_or(false){return vec![];}
 let mut distinct=BTreeSet::new();let mut relevant=0usize;let mut all=true;
 for(before,event,_)in rows.iter().filter(|(_,e,_)|e["operation"]==op["actualCommandIdentity"]){let Some(value)=event["arguments"].get(name)else{all=false;break;};let Some(items)=before[slot].as_array()else{all=false;break;};if items.iter().filter(|v|v.get(name)==Some(value)).count()!=1{all=false;break;}relevant+=1;distinct.insert(value.to_string());}
 if !all||relevant<2||distinct.len()<2{return vec![];}
 vec![json!({"actualSourceCommand":op["actualCommandIdentity"],"actualExactNamedArgument":name,"actualSelectedOriginalRecordField":name,"actualMatchingSourceTrajectoryCount":relevant,"actualDistinctOriginalArgumentValueCount":distinct.len(),"actualObservedRowToCommandProjection":true,"actualOriginalSemanticIdentityIndependentlyEstablished":false})]
}
pub(super) fn derive(objective:&str,architecture:&Value,histories:&Value)->Result<Value,String>{
 let rows=history_rows(histories);let shape=&architecture["stateShape"];let fields=guaranteed_fields(shape)?;let operations=architecture["actualOriginalCommandInterfaces"].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut views=vec![];let mut unassociated=vec![];
 for(slot,ty)in fields{let relevant=operations.iter().filter(|o|named_role(o,&slot)).collect::<Vec<_>>();let observed=rows.iter().flat_map(|(a,_,z)|[a.get(&slot),z.get(&slot)]).flatten().collect::<Vec<_>>();let observed_changed=rows.iter().filter(|(a,_,z)|a.get(&slot)!=z.get(&slot)).filter_map(|(_,event,_)|event["operation"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
  let title=if slot=="value"{let names=relevant.iter().filter_map(|r|r["actualOriginalStateFormal"].as_str()).collect::<BTreeSet<_>>();if names.len()==1{names.iter().next().unwrap().to_string()}else{slot.clone()}}else{slot.clone()};
  let presentation=if ty["kind"]=="array"&&ty["items"]["kind"]=="record"{"record-collection"}else if ty["kind"]=="record"{"named-record"}else if ty["kind"]=="array"{"value-collection"}else{"value"};
  let columns=if presentation=="record-collection"{guaranteed_fields(&ty["items"])?.into_iter().map(|(k,v)|json!({"field":k,"shape":v})).collect::<Vec<_>>()}else{vec![]};
  let keys=if presentation=="record-collection"{key_candidates(&ty,&observed)}else{vec![]};let mut bindings=vec![];for key in &keys{for op in &relevant{bindings.extend(observed_bindings(op,&slot,key,&rows));}}
  // Only unique exact row-to-argument evidence is exposed as an actual
  // explicit prefill affordance. Competing aliases stay reviewable.
  let mut by_command=BTreeMap::<String,Vec<Value>>::new();for b in bindings{if let Some(id)=b["actualSourceCommand"].as_str(){by_command.entry(id.into()).or_default().push(b);}}
  let mut unique=vec![];let mut competing=vec![];for(id,mut alternatives)in by_command{if alternatives.len()==1{unique.push(alternatives.pop().unwrap());}else{competing.push(json!({"actualSourceCommand":id,"actualCompetingRecordRoleBindings":alternatives}));}}
  let command_routes=relevant.iter().map(|o|json!({"command":o["actualCommandIdentity"],"title":o["actualSourceOperation"],"actualSourceObservedStateChange":o["actualCommandIdentity"].as_str().is_some_and(|id|observed_changed.contains(id))})).collect::<Vec<_>>();
  views.push(json!({"viewId":format!("source-state-slot-{}",views.len()),"title":title,"actualStateSlot":slot,"typedStateShape":ty,"presentation":presentation,"actualGuaranteedRecordColumns":columns,"actualSourceObservedRecordIdentityHypotheses":keys,"actualSourceBoundRowCommandAffordances":unique,"actualCompetingRecordRoleBindings":competing,"actualOriginalRelatedSourceOperations":command_routes,"actualOriginalProjectedStateObservationExtent":observed.len(),"actualOriginalSourceStateChangeOperations":observed_changed}));
 }
 for op in operations{if !views.iter().any(|v|v["actualOriginalRelatedSourceOperations"].as_array().into_iter().flatten().any(|r|r["command"]==op["actualCommandIdentity"])){unassociated.push(op["actualCommandIdentity"].clone());}}
 let workflow=workflow_surface::derive(objective,architecture,histories,&mut views,&rows);
 let body=json!({"actualDerivedWorkflowSurfaces":workflow,"schema":"asterion.control.original-source-state-interaction-plan/1","originalObjectiveSha256":hash(objective),"actualTypedApplicationStateViews":views,"unassociatedSourceOperationIdentities":unassociated,"actualSourceDevelopmentTransitionEvidenceExtent":rows.len(),"actualApplicationSpecificNavigationInferredFromOriginalStateAndOperations":true,"actualHostUiExecutionEstablished":false,"actualOriginalOwnerPresentationMeaningIndependentlyEstablished":false,"actualExternalEffectsAuthorized":false});
 Ok(json!({"body":body,"digest":digest("control.application-state-interaction-plan",&body)?}))
}
