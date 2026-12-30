//! Derive application-specific visual workspaces and interaction affordances
//! from actual source state transitions, not a catalog of business domains.
//! The structure describes stable object identity, real row deltas, lifecycle
//! categories, typed selected-object argument bindings, and causal navigation.
//! Presentation is a separate proposal; no observation grants execution.
use super::*;

struct Change<'a>{operation:&'a str,event:&'a Value,identity:String,before:Option<&'a Value>,after:Option<&'a Value>,kind:&'static str,transition_index:usize}
fn keyed<'a>(state:&'a Value,slot:&str,key:&str)->Option<BTreeMap<String,&'a Value>>{
 let mut result=BTreeMap::new();
 for row in state.get(slot)?.as_array()?{
  let id=row.get(key)?;if !(id.is_string()||id.is_i64()||id.is_u64()){return None;}
  if result.insert(id.to_string(),row).is_some(){return None;}
 }
 Some(result)
}
fn changes<'a>(rows:&[(&'a Value,&'a Value,&'a Value)],slot:&str,key:&str)->Option<(Vec<Change<'a>>,usize,BTreeSet<String>)>{
 let mut out=vec![];let mut retained=0usize;let mut identities=BTreeSet::new();
 for (transition_index,&(before,event,after)) in rows.iter().enumerate(){
  let (a,z)=(keyed(before,slot,key)?,keyed(after,slot,key)?);
  let Some(operation)=event["operation"].as_str()else{continue;};
  for id in a.keys().chain(z.keys()).cloned().collect::<BTreeSet<_>>(){
   identities.insert(id.clone());
   let x=a.get(&id).copied();let y=z.get(&id).copied();
   if x.is_some()&&y.is_some(){retained=retained.saturating_add(1);}
   let kind=match(x,y){(None,Some(_))=>"created",(Some(_),None)=>"removed",(Some(x),Some(y))if x!=y=>"updated",_=>continue};
   out.push(Change{operation,event,identity:id,before:x,after:y,kind,transition_index});
  }
 }
 Some((out,retained,identities))
}
fn choose_key<'a>(view:&Value,rows:&[(&'a Value,&'a Value,&'a Value)],slot:&str)->(Option<(String,Vec<Change<'a>>)>,Vec<Value>){
 let mut choices=vec![];
 for hypothesis in view["actualSourceObservedRecordIdentityHypotheses"].as_array().into_iter().flatten(){
  let Some(key)=hypothesis["field"].as_str()else{continue;};
  let Some((changes,retained,identities))=changes(rows,slot,key)else{continue;};
  if identities.len()<2||changes.is_empty(){continue;}
  let bindings=view["actualSourceBoundRowCommandAffordances"].as_array().into_iter().flatten().filter(|r|r["actualSelectedOriginalRecordField"]==key).count();
  let same_row_updates=changes.iter().filter(|c|c.kind=="updated").count();
  choices.push(((bindings,same_row_updates,retained,identities.len()),key.to_owned(),changes));
 }
 choices.sort_by_key(|r|(std::cmp::Reverse(r.0),r.1.clone()));
 let evidence=choices.iter().map(|(score,key,changes)|json!({"actualIdentityField":key,"actualSourceIdentityRanking":score,"actualObservedRowChanges":changes.len()})).collect::<Vec<_>>();
 if choices.is_empty()||choices.get(1).is_some_and(|r|r.0==choices[0].0){return (None,evidence);}
 let (_,key,changes)=choices.remove(0);(Some((key,changes)),evidence)
}

fn fields_changed(a:&Value,z:&Value)->BTreeSet<String>{
 a.as_object().into_iter().flat_map(|o|o.keys()).chain(z.as_object().into_iter().flat_map(|o|o.keys())).filter(|k|a.get(*k)!=z.get(*k)).cloned().collect()
}
fn action_surface(view:&Value,operations:&[Value],changes:&[Change<'_>],category:Option<&str>)->Vec<Value>{
 let mut actions=vec![];
 let Some(fields)=view["typedStateShape"]["items"]["fields"].as_object()else{return actions;};
 for row in view["actualOriginalRelatedSourceOperations"].as_array().into_iter().flatten(){
  let Some(id)=row["command"].as_str()else{continue;};
  let Some(op)=operations.iter().find(|r|r["actualCommandIdentity"]==id)else{continue;};
  let examples=changes.iter().filter(|r|r.operation==id).collect::<Vec<_>>();
  let mut kinds=BTreeMap::<String,usize>::new();let mut changed=BTreeSet::new();let mut pre_categories=vec![];let mut states_by_event=BTreeMap::<usize,BTreeSet<String>>::new();
  for e in &examples{
   *kinds.entry(e.kind.into()).or_default()+=1;
   states_by_event.entry(e.transition_index).or_default().insert(e.identity.clone());
   if let(Some(a),Some(z))=(e.before,e.after){changed.extend(fields_changed(a,z));}
   if let Some(value)=category.and_then(|k|e.before.and_then(|v|v.get(k))){if !pre_categories.contains(value){pre_categories.push(value.clone());}}
  }
  let read_binding=view["actualSourceBoundRowCommandAffordances"].as_array().into_iter().flatten().find(|r|r["actualSourceCommand"]==id);
  let bulk=states_by_event.values().any(|ids|ids.len()>1);
  let action_kind=if bulk{"collection-bulk"}else if kinds.len()==1&&kinds.contains_key("created"){"create-record"}else if kinds.len()==1&&kinds.contains_key("removed"){"remove-record"}else if kinds.len()==1&&kinds.contains_key("updated"){"modify-record"}else if kinds.is_empty()&&read_binding.is_some(){"inspect-record"}else{"general-operation"};
  let selected=examples.iter().filter(|e|e.before.is_some()&&e.kind!="created").collect::<Vec<_>>();
  let identity_count=selected.iter().map(|r|r.identity.as_str()).collect::<BTreeSet<_>>().len();
  let mut bindings=vec![];let mut alternatives=vec![];
  if identity_count>=2&&!bulk{
   if let Some(args)=op["actualOriginalTypedArguments"]["fields"].as_object(){
    for(arg,shape)in args{
     let mut candidates=vec![];
     for(field,field_shape)in fields{
      if source_projection::record_field_optional(&view["typedStateShape"]["items"],field)||!implies(field_shape,shape).unwrap_or(false){continue;}
      let mut distinct=BTreeSet::new();let mut equal=true;
      for example in &selected{
       let expected=example.event["arguments"].get(arg);let actual=example.before.and_then(|r|r.get(field));
       if expected.is_none()||expected!=actual{equal=false;break;}distinct.insert(actual.unwrap().to_string());
      }
      if equal&&distinct.len()>=2{candidates.push((field==arg,distinct.len(),field.clone()));}
     }
     candidates.sort_by_key(|r|(std::cmp::Reverse(r.0),std::cmp::Reverse(r.1),r.2.clone()));
     if let Some(first)=candidates.first(){
      if candidates.get(1).is_some_and(|r|(r.0,r.1)==(first.0,first.1)){alternatives.push(json!({"argument":arg,"competingOriginalRecordRoles":candidates.iter().map(|r|&r.2).collect::<Vec<_>>() }));continue;}
      bindings.push(json!({"argument":arg,"selectedOriginalField":first.2,"actualSourceRoleObservationCount":selected.len(),"actualDistinctOriginalValues":first.1,"actualSelectedOriginalRecordIdentityCount":identity_count}));
     }
    }
   }
  }
  if let Some(b)=read_binding{
   let name=&b["actualExactNamedArgument"];
   if !bindings.iter().any(|r|r["argument"]==*name){bindings.push(json!({"argument":name,"selectedOriginalField":b["actualSelectedOriginalRecordField"],"actualOriginalSingleRoleSourceAffordance":b}));}
  }
  actions.push(json!({"command":id,"title":row["title"],"kind":action_kind,"actualSourceRowArgumentBindings":bindings,"actualCompetingRowProjectionRoles":alternatives,"actualObservedRowDeltaCounts":kinds,"actualOriginalChangedRecordFields":changed,"actualObservedPreTransitionCategories":pre_categories,"actualKnownAffordanceDoesNotExcludeOtherSourceOperations":true,"actualOriginalCommandAuthorizationUnchanged":true}));
 }
 actions
}
/// Discover a field whose *same original record* travels through recurring
/// discrete values under actual commands. The source must establish state
/// transitions and category reuse, not simply display a field named status.
fn lifecycle_model(view:&Value,changes:&[Change<'_>],rows:&[(&Value,&Value,&Value)],slot:&str)->(Option<Value>,Vec<Value>){
 let Some(fields)=view["typedStateShape"]["items"]["fields"].as_object()else{return (None,vec![]);};
 let mut candidates=vec![];
 for(field,shape)in fields{
  if !matches!(shape["kind"].as_str(),Some("string"|"boolean"|"integer"|"unsignedInteger")){continue;}
  let mut values=BTreeMap::<String,(Value,BTreeSet<String>)>::new();let mut edges=BTreeMap::<(String,String,String),BTreeSet<String>>::new();let mut support=BTreeSet::new();
  for change in changes{
   for candidate in [change.before,change.after].into_iter().flatten(){if let Some(value)=candidate.get(field){values.entry(value.to_string()).or_insert_with(||(value.clone(),BTreeSet::new())).1.insert(change.identity.clone());}}
   if let(Some(a),Some(z))=(change.before.and_then(|r|r.get(field)),change.after.and_then(|r|r.get(field))){if a!=z{
    edges.entry((a.to_string(),z.to_string(),change.operation.to_owned())).or_default().insert(change.identity.clone());support.insert(change.identity.clone());
   }}
  }
  if values.len()<2||edges.is_empty()||support.len()<2{continue;}
  // Distinct category reuse matters. A free-text description changing in
  // each record cannot qualify as a workflow state axis.
  let repeated=values.values().filter(|(_,r)|r.len()>1).count();
  let repeated_edges=edges.values().filter(|r|r.len()>1).count();
  if repeated<2||repeated_edges==0{continue;}
  let extent=rows.iter().flat_map(|(a,_,z)|[a.get(slot),z.get(slot)]).flatten().filter_map(Value::as_array).map(Vec::len).sum::<usize>();
  let score=(repeated_edges,support.len(),repeated,std::cmp::Reverse(values.len()));
  let category_map=values.into_iter().map(|(k,(v,_))|(k,v)).collect::<BTreeMap<_,_>>();
  let transitions=edges.into_iter().map(|((a,z,operation),ids)|json!({"actualBeforeCategory":category_map.get(&a),"actualAfterCategory":category_map.get(&z),"actualSourceCommand":operation,"actualDistinctOriginalRecordIdentities":ids.len()})).collect::<Vec<_>>();
  candidates.push((score,json!({"actualLifecycleCategoryField":field,"actualObservedCategoryValues":category_map.into_values().collect::<Vec<_>>(),"actualSourceLifecycleTransitions":transitions,"actualDistinctObservedRecordTransitionIdentities":support.len(),"actualOriginalObservationExtent":extent,"actualCategoryEligibilityIndependentlyEstablished":false})));
 }
 candidates.sort_by_key(|r|(std::cmp::Reverse(r.0),r.1["actualLifecycleCategoryField"].to_string()));
 let report=candidates.iter().map(|(_,r)|r.clone()).collect::<Vec<_>>();
 if candidates.is_empty()||candidates.get(1).is_some_and(|r|r.0==candidates[0].0){return (None,report);}
 (Some(candidates.remove(0).1),report)
}
fn display_roles(view:&Value,identity:Option<&str>,category:Option<&str>,rows:&[(&Value,&Value,&Value)],slot:&str,objective:&str)->Value{
 let Some(fields)=view["typedStateShape"]["items"]["fields"].as_object()else{return Value::Null;};
 let want=words(objective);let mut scored=vec![];
 for(k,t)in fields{
  if !matches!(t["kind"].as_str(),Some("string"|"integer"|"unsignedInteger"|"number"|"boolean")){continue;}
  let samples=rows.iter().flat_map(|(a,_,z)|[a.get(slot),z.get(slot)]).flatten().filter_map(Value::as_array).flatten().filter_map(|r|r.get(k)).collect::<Vec<_>>();
  let unique=samples.iter().map(|r|r.to_string()).collect::<BTreeSet<_>>().len();
  let displayability=if t["kind"]=="string"{samples.iter().filter_map(|v|v.as_str()).map(str::len).max().unwrap_or(0)<=120}else{true};
  let score=(usize::from(displayability),usize::from(t["kind"]=="string"&&unique>1&&Some(k.as_str())!=category&&Some(k.as_str())!=identity),words(k).intersection(&want).count(),unique,usize::from(Some(k.as_str())==identity));
  scored.push((score,k.clone()));
 }
 scored.sort_by_key(|r|(std::cmp::Reverse(r.0),r.1.clone()));
 let title=scored.first().map(|r|r.1.clone()).or_else(||identity.map(str::to_owned));
 let mut summary=vec![];
 for k in [title.as_deref(),category,identity].into_iter().flatten(){if !summary.iter().any(|r:&String|r==k){summary.push(k.into());}}
 for (_,k) in scored{if summary.len()>=4{break;}if !summary.contains(&k){summary.push(k);}}
 json!({"titleField":title,"summaryFields":summary,"detailFields":fields.keys().collect::<Vec<_>>(),"summaryDensityIsPresentationOnly":true})
}

fn canonical_state_roles(op:&Value,state:&Value,read:bool)->BTreeSet<String>{
 let declared=state["fields"].as_object();let key=if read{"actualOriginalStateSlotReads"}else{"actualOriginalStateSlotWrites"};
 if let Some(map)=op[key].as_object(){return map.iter().filter_map(|(formal,value)|if read{value.as_str()}else{Some(formal.as_str())}).filter(|role|declared.is_some_and(|fs|fs.contains_key(*role))).map(str::to_owned).collect();}
 if declared.is_some_and(|fs|fs.len()==1&&fs.contains_key("value"))&&op["actualOriginalStateFormal"].is_string()&&(read||op["actualOriginalStateReturnProjection"].is_string()){return BTreeSet::from(["value".to_owned()]);}BTreeSet::new()
}
/// Compact source flow remains useful without any behavioral observations.
/// It records the actual state role shared by source writer and reader, not
/// an asserted command prerequisite, observed transfer or execution order.
fn canonical_source_flow(architecture:&Value)->Vec<Value>{
 let ops=architecture["actualOriginalCommandInterfaces"].as_array().map(Vec::as_slice).unwrap_or(&[]);let state=&architecture["stateShape"];
 let mut flow=BTreeMap::<String,(BTreeSet<String>,BTreeSet<String>)>::new();
 for op in ops{let Some(id)=op["actualCommandIdentity"].as_str()else{continue;};for slot in canonical_state_roles(op,state,true){flow.entry(slot).or_default().1.insert(id.into());}for slot in canonical_state_roles(op,state,false){flow.entry(slot).or_default().0.insert(id.into());}}
 flow.into_iter().map(|(slot,(writers,readers))|json!({"actualCanonicalSourceStateRole":slot,"actualOriginalProducerCommands":writers,"actualOriginalConsumerCommands":readers,"actualProposedSourcePortDataflowEstablished":true,"actualIndependentOriginalMeaningEstablished":false,"actualOriginalSourcePrecedenceObserved":false,"actualOriginalCommandOrderRequired":false})).collect()
}
fn result_projection(shape:&Value,path:&str,out:&mut Vec<(String,Value)>){
 if !matches!(shape["kind"].as_str(),None|Some("any"|"union")){out.push((path.into(),shape.clone()));}
 if let Some(fields)=shape["fields"].as_object(){for(k,v)in fields{
  if !source_projection::record_field_optional(shape,k){result_projection(v,&format!("{path}/{}",k.replace('~',"~0").replace('/',"~1")),out);}
 }}
}
fn next_result_bindings(from:&Value,to:&Value,samples:&[(&Value,&Value)])->Vec<Value>{
 let mut projections=vec![];result_projection(&from["actualOriginalSourceReturnShape"],"",&mut projections);
 let mut out=vec![];let Some(args)=to["actualOriginalTypedArguments"]["fields"].as_object()else{return out;};
 for(arg,shape)in args{
  let mut candidates=vec![];
  for(path,ty)in &projections{
   if !implies(ty,shape).unwrap_or(false){continue;}
   let mut distinct=BTreeSet::new();let mut consistent=true;
   for (result,arguments) in samples{
    let observed=result.pointer(path);let expected=arguments.get(arg);
    if observed.is_none()||observed!=expected{consistent=false;break;}distinct.insert(observed.unwrap().to_string());
   }
   if consistent&&distinct.len()>=2{
    let final_role=path.rsplit('/').next().unwrap_or("").replace("~1","/").replace("~0","~");
    candidates.push((final_role==*arg,distinct.len(),path.clone(),ty.clone()));
   }
  }
  candidates.sort_by_key(|r|(std::cmp::Reverse(r.0),std::cmp::Reverse(r.1),r.2.clone()));
  if let Some(best)=candidates.first(){
   if candidates.get(1).is_some_and(|r|(r.0,r.1)==(best.0,best.1)){continue;}
   out.push(json!({"argument":arg,"originalPreviousResultPath":best.2,"actualOriginalReturnShape":best.3,"actualDistinctOriginalTransferValues":best.1,"actualSourceObservedTransferCount":samples.len(),"actualPrefillRequiresExplicitUserReview":true}));
  }
 }
 out
}
fn navigation_links(architecture:&Value,histories:&Value)->Vec<Value>{
 let ops=architecture["actualOriginalCommandInterfaces"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let mut observed=BTreeMap::<(String,String),(BTreeSet<String>,Vec<(&Value,&Value)>)>::new();
 for h in histories.as_array().into_iter().flatten(){
  let Some(rows)=h["actualComposedSourceStateTrajectory"].as_array()else{continue;};
  for pair in rows.windows(2){
   let a=&pair[0];let z=&pair[1];if a["actualNativeComposedOutput"]["state"]!=z["input"]["state"]{continue;}
   let Some(from)=a["input"]["event"]["operation"].as_str()else{continue;};let Some(to)=z["input"]["event"]["operation"].as_str()else{continue;};
   if from==to{continue;}
   let Some(f)=ops.iter().find(|r|r["actualCommandIdentity"]==from)else{continue;};let Some(t)=ops.iter().find(|r|r["actualCommandIdentity"]==to)else{continue;};
   let writes=canonical_state_roles(f,&architecture["stateShape"],false);let reads=canonical_state_roles(t,&architecture["stateShape"],true);
   let shared=writes.intersection(&reads).collect::<Vec<_>>();
   if shared.is_empty(){continue;}
   let changed=shared.iter().any(|slot|a["input"]["state"].get(slot.as_str())!=a["actualNativeComposedOutput"]["state"].get(slot.as_str()));
   if !changed{continue;}
   let e=observed.entry((from.into(),to.into())).or_default();
   e.0.insert(a["actualNativeComposedOutput"]["state"].to_string());
   e.1.push((&a["actualNativeComposedOutput"]["result"],&z["input"]["event"]["arguments"]));
  }
 }
 observed.into_iter().map(|((a,z),(contexts,samples))|{
  let bindings=ops.iter().find(|o|o["actualCommandIdentity"]==a).zip(ops.iter().find(|o|o["actualCommandIdentity"]==z)).map_or_else(Vec::new,|(from,to)|next_result_bindings(from,to,&samples));
  json!({"fromCommand":a,"toCommand":z,"actualSourceDistinctCausalNavigationContexts":contexts.len(),"actualOriginalSourcePrecedenceObserved":true,"actualTypedPreviousResultArgumentBindings":bindings,"actualSourceCommandPrerequisiteProven":false})
 }).collect()
}
pub(super) fn derive(objective:&str,architecture:&Value,histories:&Value,views:&mut[Value],rows:&[(&Value,&Value,&Value)])->Value{
 let operations=architecture["actualOriginalCommandInterfaces"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let mut primary=vec![];
 let mut source_route_actions=BTreeSet::new();
 let mut surfaces=vec![];
 let want=words(objective);
 for view in views{
  let slot=view["actualStateSlot"].as_str().unwrap_or("").to_owned();
  let collection=view["presentation"]=="record-collection";
  let (key,identity_evidence)=if collection{choose_key(view,rows,&slot)}else{(None,vec![])};
  let identity=key.as_ref().map(|r|r.0.as_str());
  let changes=key.as_ref().map(|r|r.1.as_slice()).unwrap_or(&[]);
  let (lifecycle,lifecycle_competition)=if collection&&identity.is_some(){lifecycle_model(view,changes,rows,&slot)}else{(None,vec![])};
  let category=lifecycle.as_ref().and_then(|r|r["actualLifecycleCategoryField"].as_str());
  let actions=if collection{action_surface(view,operations,changes,category)}else{view["actualOriginalRelatedSourceOperations"].as_array().into_iter().flatten().map(|r|json!({"command":r["command"],"title":r["title"],"kind":"general-operation","actualSourceRowArgumentBindings":[]})).collect()};
  for a in &actions{if let Some(id)=a["command"].as_str(){source_route_actions.insert(id.to_owned());}}
  let layout=if lifecycle.is_some(){"lifecycle-board"}else if collection&&identity.is_some()&&actions.iter().any(|a|matches!(a["kind"].as_str(),Some("modify-record"|"remove-record"|"inspect-record"))){"master-detail"}else if collection{"collection-grid"}else if view["presentation"]=="named-record"{"structured-detail"}else if view["presentation"]=="value-collection"{"value-timeline"}else{"value-focus"};
  let fields=if collection{display_roles(view,identity,category,rows,&slot,objective)}else{Value::Null};
  let surface=json!({"layout":layout,"identityField":identity,"actualIdentityAlternatives":identity_evidence,"actualLifecycleModel":lifecycle,"actualCompetingOriginalLifecycleAxes":lifecycle_competition,"displayRoles":fields,"actions":actions,"actualSourceDerivedAffordanceEvidenceOnly":true,"actualUnknownCategoryActionsRemainAccessible":true,"actualNoOperationAutomaticallyInvoked":true});
  let id=view["viewId"].as_str().unwrap_or("").to_owned();
  let role_score=words(view["title"].as_str().unwrap_or("")).intersection(&want).count()+actions.iter().map(|a|words(a["title"].as_str().unwrap_or("")).intersection(&want).count()).sum::<usize>();
  let flow_score=changes.len()+usize::from(category.is_some())*(changes.len()+1);
  primary.push((role_score,flow_score,id.clone()));
  surfaces.push(json!({"viewId":id,"surface":surface}));
  view["actualWorkflowSurface"]=surface;
 }
 primary.sort_by_key(|r|(std::cmp::Reverse(r.0),std::cmp::Reverse(r.1),r.2.clone()));
 let ordered=primary.iter().map(|r|r.2.clone()).collect::<Vec<_>>();
 let nav=navigation_links(architecture,histories);
 json!({"schema":"asterion.control.application-source-workflow-surfaces/1","actualOrderedPrimaryStateRoutes":ordered,"actualPrimaryStateRoute":ordered.first(),"actualContextualCommandRoutes":source_route_actions,"actualCausalWorkflowNavigationLinks":nav,"actualCanonicalSourceStateFlow":canonical_source_flow(architecture),"actualApplicationSpecificSurfaces":surfaces,"actualOwnerIntendedPresentationIndependentlyEstablished":false,"actualHostUiExecutionEstablished":false,"actualExternalEffectsAuthorized":false})
}

/// Compile per-application component functions rather than publishing a
/// predetermined generic state/command workspace. Each emitted function
/// is pinned to its actual inferred layout, field roles and source actions.
pub(super) fn compile(plan:&Value)->(String,String){
 let mut entries=vec![];
 for row in plan["actualApplicationSpecificSurfaces"].as_array().into_iter().flatten(){
  let Some(id)=row["viewId"].as_str()else{continue;};let surface=&row["surface"];
  let primitive=match surface["layout"].as_str().unwrap_or(""){
   "lifecycle-board"=>"renderLifecycleBoard","master-detail"=>"renderMasterDetail","collection-grid"=>"renderRecordGrid","structured-detail"=>"renderStructuredDetail","value-timeline"=>"renderValueTimeline",_=>"renderValueFocus"
  };
  entries.push(format!("{}:(view,state,ctx)=>{primitive}(view,state,ctx,parseExactSourceJson({}))",json!(id),json!(surface.to_string())));
 }
 let js=format!("const compiledStateRenderers=Object.freeze({{{}}});\nconst compiledStateNavigation=Object.freeze(parseExactSourceJson({}));\n",entries.join(","),json!(plan.to_string()));
 let complex=plan["actualApplicationSpecificSurfaces"].as_array().into_iter().flatten().any(|r|r["surface"]["layout"]=="lifecycle-board");
 let css=if complex{":root{--surface-max:1680px;--surface-gap:1rem;--surface-density:1.05rem;--surface-card:17rem}"}else{":root{--surface-max:1260px;--surface-gap:1.35rem;--surface-density:1.2rem;--surface-card:20rem}"};
 (js,css.into())
}
