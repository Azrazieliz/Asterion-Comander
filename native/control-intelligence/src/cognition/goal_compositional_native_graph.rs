//! Renewable typed native dataflow invention. The frontier is a graph
//! abstraction search, not a catalog of pair or task templates. Every new
//! port is the observed output of an admitted pure callable, including a
//! previously acquired multi-stage graph. Arbitrarily many such ports can
//! become inputs of another callable. Search is progressively renewed by
//! actual physical grants; there is no predetermined stage depth.
use super::{cross_capsule as pair,direct_search as graph,input_identity,engineering,native_skill,grammar_type,esc,sha,st,R};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};

const FRONTIER:&str="asterion.control.compositional-native-graph-frontier/1";
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native compositional graph invention".into())}else{Ok(())}}
fn hash(v:&Value)->String{sha(&v.to_string())}
fn seal(body:Value)->Value{json!({"body":body,"digest":hash(&body)})}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn role_of(path:&str)->Option<String>{Some(path.strip_prefix('/')?.split('/').next()?.replace("~1","/").replace("~0","~"))}
fn state_key(nodes:&[Value])->String{hash(&json!(nodes.iter().filter_map(|n|n["role"].as_str()).collect::<BTreeSet<_>>()))}
fn original_roles(mapping:&Value)->BTreeSet<String>{mapping["inputRoles"].as_array().into_iter().flatten().filter_map(|r|r["role"].as_str()).map(str::to_owned).collect()}
fn dependencies(donor:&Value,known:&[Value])->R<BTreeSet<String>>{
 let available=known.iter().filter_map(|n|n["role"].as_str()).collect::<BTreeSet<_>>();
 let bindings=donor["actualFrozenWholeGraphDonor"]["currentInputRoleCorrespondence"].as_object().ok_or("E_INTEGRITY: original native graph role correspondence")?;
 Ok(bindings.values().filter_map(Value::as_str).filter_map(role_of).filter(|r|available.contains(r.as_str())).collect())
}
fn mapped_input(input:&Value,nodes:&[Value],deps:&BTreeSet<String>,at:usize)->R<Value>{
 let mut record=input.as_object().cloned().ok_or("E_SCOPE: original graph input record required")?;
 for role in deps{
  let node=nodes.iter().find(|n|n["role"]==role.as_str()).ok_or("E_INTEGRITY: actual graph prerequisite unavailable")?;
  let value=node["fitValues"].as_array().and_then(|a|a.get(at)).ok_or("E_INTEGRITY: original graph computed input observation unavailable")?;
  if record.insert(role.clone(),value["value"].clone()).is_some(){return Err("E_INTEGRITY: generated graph role collides with original source".into());}
 }
 Ok(Value::Object(record))
}
fn mapping_for(mapping:&Value,nodes:&[Value])->R<Value>{
 let mut v=mapping.clone();let roles=v["inputRoles"].as_array_mut().ok_or("E_SCOPE: original typed input contract")?;
 for node in nodes{let role=st(node,"role")?;let kind=grammar_type(&node["shape"]).ok_or("E_TYPE: discovered native intermediate output type unavailable")?;
  if roles.iter().any(|r|r["role"]==role){return Err("E_INTEGRITY: duplicate invented graph role".into());}
  roles.push(json!({"role":role,"type":kind,"shape":node["shape"],"actualComputedIntermediateNotOriginalSourceField":true}));
 }
 Ok(v)
}
fn reopen_node(arena:&[Value],state:usize)->R<Value>{
 let n=arena.get(state.checked_sub(1).ok_or("E_INTEGRITY: original native graph state")?).ok_or("E_INTEGRITY: original native graph state position")?;
 let Some(origin)=n["actualObservationOriginState"].as_u64().and_then(|v|usize::try_from(v).ok())else{return Ok(n.clone());};
 if origin==0||origin>=state{return Err("E_INTEGRITY: original computation observation arena alias changed".into());}
 let source=arena.get(origin-1).filter(|r|r["actualObservationOriginState"].is_null()).ok_or("E_INTEGRITY: graph observation arena origin changed")?;
 if n["role"]!=source["role"]||n["actualReusedOriginalComputationIdentity"]!=hash(&json!([source["role"],source["donor"]["program"],source["shape"],source["dependencies"],source["fitValues"]])){return Err("E_INTEGRITY: graph observation alias source changed".into());}
 let mut value=source.clone();value["parentState"]=n["parentState"].clone();value["stateKey"]=n["stateKey"].clone();value["actualObservationOriginState"]=json!(origin);Ok(value)
}
fn chain(arena:&[Value],state:usize)->R<Vec<Value>>{
 let mut result=vec![];let mut next=state;
 while next>0{
  let node=arena.get(next-1).ok_or("E_INTEGRITY: composed native graph arena position")?;
  let parent=node["parentState"].as_u64().and_then(|x|usize::try_from(x).ok()).ok_or("E_INTEGRITY: composed native graph parent")?;
  if parent>=next{return Err("E_INTEGRITY: cyclic original native graph frontier".into());}
  result.push(reopen_node(arena,next)?);next=parent;
 }
 result.reverse();let mut known=BTreeSet::new();
 for(i,node)in result.iter().enumerate(){let deps=strings(&node["dependencies"]);let role=st(node,"role")?;
  if !deps.is_subset(&known)||deps!=dependencies(&node["donor"],&result[..i])?||!role.starts_with(&format!("__native_computation_{}",hash(&json!([node["donor"]["program"],node["shape"],deps]))))||!known.insert(role.into()){return Err("E_INTEGRITY: computed graph prerequisite or role identity changed".into());}
 }
 Ok(result)
}
fn reachable(nodes:&[Value])->R<Vec<Value>>{
 let terminal=nodes.last().ok_or("E_INTEGRITY: native graph terminal absent")?;let mut needed=BTreeSet::from([st(terminal,"role")?.to_owned()]);
 for n in nodes.iter().rev(){if needed.contains(st(n,"role")?){needed.extend(strings(&n["dependencies"]));}}
 let selected=nodes.iter().filter(|n|n["role"].as_str().is_some_and(|r|needed.contains(r))).cloned().collect::<Vec<_>>();
 if selected.len()!=needed.len(){return Err("E_INTEGRITY: native graph dependency closure incomplete".into());}Ok(selected)
}
pub(in super::super) fn available(q:&Value)->bool{q["skills"].as_object().is_some_and(|m|m.iter().any(|(k,v)|(k.starts_with("project:")||k.starts_with("transient-study:"))&&v["digest"].is_string()))}
fn qualified_node_lineage(nodes:&[Value])->bool{
 nodes.len()>=2&&nodes.iter().all(|n|{let d=&n["donor"];!strings(&d["sourceLineage"]).is_empty()&&!strings(&d["sourceContentLineage"]).is_empty()&&d["actualFrozenWholeGraphDonor"]["originalCapsuleDigest"].is_string()&&d["retainedSourceEvidence"].as_array().into_iter().flatten().any(|r|r["supportKind"]=="independent-assessment")})
}
fn has_independent_sources(nodes:&[Value])->bool{
 for(i,a)in nodes.iter().enumerate(){for b in nodes.iter().skip(i+1){
  let a=&a["donor"];let b=&b["donor"];
  let p=strings(&a["sourceContentLineage"]);let q=strings(&b["sourceContentLineage"]);
  let r=strings(&a["sourceLineage"]);let s=strings(&b["sourceLineage"]);
  if a["actualFrozenWholeGraphDonor"]["originalCapsuleDigest"]!=b["actualFrozenWholeGraphDonor"]["originalCapsuleDigest"]&&!p.is_empty()&&!q.is_empty()&&!r.is_empty()&&!s.is_empty()&&p.is_disjoint(&q)&&r.is_disjoint(&s){return true;}
 }}false
}
fn descriptor(node:&Value)->Value{
 let mut result=json!({"role":node["role"],"shape":node["shape"],"dependencies":node["dependencies"],"donor":node["donor"]});
 if let Some(rows)=node["fitValues"].as_array(){result["actualOriginalFitComputationWitnesses"]=json!(rows.iter().map(|r|json!({"originalCaseId":r["originalCaseId"],"actualOriginalMappedInputDigest":r["actualOriginalMappedInputDigest"],"actualOutputDigest":hash(&r["value"]),"actualNativeExecutionReceiptDigest":r["actualNativeExecutionReceiptDigest"]})).collect::<Vec<_>>());}
 result
}
fn variable(role:&str)->Value{json!({"op":"var","name":format!("computed_graph_{}",&sha(role)[..40])})}
fn wire(nodes:&[Value],override_role:Option<&str>)->R<Value>{
 let last=nodes.last().ok_or("E_SCOPE: native graph terminal computation")?;let id=hash(&json!(nodes.iter().map(|n|json!([n["role"],n["dependencies"],n["donor"]["program"]])).collect::<Vec<_>>()));
 let mut functions=BTreeMap::new();let mut let_bindings=vec![];let mut available=BTreeSet::new();let mut variable_names=BTreeSet::new();
 let original=if override_role.is_some(){json!({"op":"input","path":"/originalInput"})}else{json!({"op":"input","path":""})};
 for node in nodes{
  let role=st(node,"role")?;let deps=strings(&node["dependencies"]);
  if !deps.is_subset(&available)||!available.insert(role.to_owned())||!variable_names.insert(variable(role)["name"].to_string()){return Err("E_INTEGRITY: native graph dependency or generated variable identity changed".into());}
  let value=if override_role==Some(role){json!({"op":"input","path":"/contrastingComputedValue"})}else{
   let(f,call)=engineering::link_pure_mechanism(&node["donor"]["program"],&format!("native-compositional-graph:{id}:{role}"))?;
   for(k,v)in f{if functions.insert(k,v).is_some(){return Err("E_INTEGRITY: original native graph callable collision".into());}}
   let args=if deps.is_empty(){original.clone()}else{let fields=deps.iter().map(|r|(r.clone(),variable(r))).collect::<BTreeMap<_,_>>();json!({"op":"merge","replace":false,"args":[original,{"op":"record","fields":fields}]})};
   json!({"op":"call","name":call,"args":[args]})
  };
  let_bindings.push(json!({"name":variable(role)["name"],"value":value}));
 }
 let program=engineering::program(json!({"op":"let","bindings":let_bindings,"body":variable(st(last,"role")?)}),&functions);engineering::validate_owned_execution(&program)?;Ok(program)
}
fn next_target(v:&mut Value){v["targetAt"]=json!(v["targetAt"].as_u64().unwrap_or(0)+1);v["activeNode"]=Value::Null;v["vm"]=Value::Null;}
fn next_state(v:&mut Value){v["stateAt"]=json!(v["stateAt"].as_u64().unwrap_or(0)+1);v["planAt"]=json!(0);v["bindingCursor"]=graph::empty_assignment();v["assignment"]=Value::Null;v["targetAt"]=json!(0);v["activeNode"]=Value::Null;v["vm"]=Value::Null;}
fn report(v:&Value)->Value{json!({"actualNativeRoleGraphStatesInvented":v["arena"].as_array().map_or(0,Vec::len),"actualNativeRoleGraphStateAt":v["stateAt"],"actualComputedRoleCandidates":v["attempted"],"actualExactFitRoleObservationReuses":v["reusedFitRoleObservations"],"actualMaximumExpandedGraphNodeCount":v["maxDepth"],"actualOriginalGraphDepthNotPermanentlyBounded":true,"actualFitGraphInterventionContradictions":v["interventionContradictions"],"actualIndependentOutcomeLabelsRead":false,"externalEffectsAuthorized":false})}
fn suspend(v:&Value,blocker:Value)->Value{json!({"state":"suspended","checkpoint":v,"reason":blocker,"receipt":report(v)})}
fn candidate(v:&Value,nodes:&[Value],fit:&[Value])->R<Value>{
 let mut covered=BTreeSet::new();for node in nodes.iter().take(nodes.len().saturating_sub(1)){
  let role=st(node,"role")?;let mut cases=BTreeSet::new();
  for w in v["intervention"]["witnesses"].as_array().into_iter().flatten().filter(|w|w["actualComputedRole"]==role){
   let i=fit.iter().position(|r|r["id"]==w["actualOriginalCaseId"]).ok_or("E_INTEGRITY: original composed graph intervention case")?;
   let j=fit.iter().position(|r|r["id"]==w["actualContrastingCaseId"]).ok_or("E_INTEGRITY: original contrasting graph intervention case")?;
   if i==j||!cases.insert(i)||w["actualOriginalValueDigest"]!=hash(&node["fitValues"][i]["value"])||w["actualContrastingValueDigest"]!=hash(&node["fitValues"][j]["value"])||w["actualOriginalValueDigest"]==w["actualContrastingValueDigest"]||w["actualOriginalOutputDigest"]!=hash(&fit[i]["output"])||w["actualOriginalOutputDigest"]==w["actualIntervenedOutputDigest"]||!w["actualNativeExecutionReceiptDigest"].is_string(){return Err("E_INTEGRITY: original compositional graph causal fit intervention changed".into());}
  }
  if cases.len()<2{return Err("E_INTEGRITY: actual graph dependency intervention coverage incomplete".into());}covered.insert(role);
 }
 if covered.len()+1!=nodes.len(){return Err("E_INTEGRITY: original compositional graph role closure intervention extent".into());}
 let program=wire(nodes,None)?;let mut roots=BTreeSet::new();let mut content=BTreeSet::new();let mut sources=vec![];
 for node in nodes{let d=&node["donor"];roots.extend(strings(&d["sourceLineage"]));content.extend(strings(&d["sourceContentLineage"]));sources.extend(d["retainedSourceEvidence"].as_array().into_iter().flatten().cloned());}
 let mut seen=BTreeSet::new();sources.retain(|r|seen.insert(r.to_string()));
 let id=hash(&program);let proof=seal(json!({"schema":"asterion.control.invented-native-computational-role-graph/1","actualOriginalFitDigest":v["originalFitDigest"],"actualFrozenWholeProgramContentSha256":id,"actualOriginalTypedComputationNodes":nodes.iter().map(descriptor).collect::<Vec<_>>(),"actualOriginalTerminalRole":nodes.last().unwrap()["role"],"actualComputedOriginalTerminalDependencyClosureComplete":true,"actualFitInterventionWitnesses":v["intervention"]["witnesses"],"actualSourceQualifiedMechanismCallCount":nodes.len(),"actualAtLeastTwoSourceDisjointDonorFamiliesReused":has_independent_sources(nodes),"actualRepeatedDonorEvidenceNotMultipleIndependentVotes":true,"actualNoPredeterminedPairOrStageDepth":true,"actualIndependentOutcomeLabelsRead":false,"externalEffectsAuthorized":false}));
 let donor=json!({"sourceRoot":format!("qualified-compositional-native-graph:{id}"),"sourceLineage":roots,"sourceContentLineage":content,"retainedSourceEvidence":sources,"program":program,"actualFrozenCompositionalNativeGraph":proof});
 roots.extend(fit.iter().filter_map(|r|r["sourceRoot"].as_str()).map(str::to_owned));
 let candidate=json!({"program":program,"programDigest":engineering::digest("control.engineering.source",&program)?,"trainingRoots":roots,"fit":{"allObservedCasesMatched":false,"actualOriginalComposedNodeFitObserved":true,"actualWholeCompiledGraphReplayStillRequired":true},"actualFrozenCompositionalNativeGraph":proof,"independentOutcomeLabelsConsulted":false});
 let mut remaining=v.clone();remaining["intervention"]=Value::Null;
 Ok(json!({"state":"candidate","candidate":candidate,"actualCrossCapsuleDonor":donor,"receipt":report(v),"checkpoint":remaining}))
}
/// Fresh graph source scope has the same exact retained program and fit
/// provenance as the original pair mechanism. The arena preserves parent
/// indices rather than duplicating every prior computation into each state.
pub(in super::super) fn resume(q:&Value,mapping:&Value,corpus:&Value,fit:&Value,checkpoint:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 stop(c)?;let rows=fit.as_array().filter(|a|a.len()>=2).ok_or("E_SCOPE: original compositional construction rows")?;
 if rows.iter().any(|r|r["partition"]!="fit"||!r["input"].is_object())||rows.iter().filter_map(|r|r["id"].as_str()).collect::<BTreeSet<_>>().len()!=rows.len(){return Err("E_SCOPE: exact fit-only native graph observations required".into());}
 let scope=pair::scope(q,mapping,corpus,fit);let fh=hash(fit);
 let mut v=if checkpoint.is_null(){json!({"schema":FRONTIER,"scope":scope,"originalFitDigest":fh,"arena":[],"seenStates":[],"stateAt":0,"planAt":0,"bindingCursor":graph::empty_assignment(),"assignment":null,"targetAt":0,"activeNode":null,"vm":null,"attempted":0,"reusedFitRoleObservations":0,"maxDepth":0,"interventionContradictions":0,"intervention":null})}else{checkpoint.clone()};
 if v["schema"]!=FRONTIER||v["scope"]!=scope||v["originalFitDigest"]!=fh{return Err("E_REVISION: original acquired graph construction scope changed".into());}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut work=grant["steps"].as_u64().unwrap_or(0);
 let mut seen=strings(&v["seenStates"]);let arena=v["arena"].as_array().ok_or("E_INTEGRITY: native graph arena")?;
 if seen.len()!=arena.len()||arena.iter().filter_map(|n|n["stateKey"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>()!=seen{return Err("E_INTEGRITY: original composed graph state identity inventory changed".into());}
 let mut role_cache=BTreeMap::<String,usize>::new();for(i,n)in arena.iter().enumerate(){if n["actualObservationOriginState"].is_null(){role_cache.entry(st(n,"role")?.into()).or_insert(i+1);}}

 let mut cache:Option<(usize,Vec<Value>,Value,Vec<Value>,u64)>=None;let mut checked_node=String::new();let mut intervention_program:Option<(usize,String,Value)>=None;let mut intervention_nodes:Option<(usize,Vec<Value>,u64)>=None;
 while work>0{
  stop(c)?;let used=engineering::resident_bytes(&v)?.saturating_mul(2);if used>=memory{return Ok(suspend(&v,json!({"kind":"memory","minimumMemoryBytes":used.saturating_add(1),"actualComposedNativeGraphFrontierRetained":true})));}
  if v["intervention"].is_object(){
   let state=v["intervention"]["state"].as_u64().unwrap_or(u64::MAX)as usize;
   if intervention_nodes.as_ref().is_none_or(|(s,_,_)|*s!=state){let nodes=reachable(&chain(v["arena"].as_array().unwrap(),state)?)?;let bytes=engineering::resident_bytes(&json!(nodes))?.saturating_mul(2);intervention_nodes=Some((state,nodes,bytes));}
   let (_,closed,closed_bytes)=intervention_nodes.as_ref().unwrap();
   if v["intervention"]["closureDigest"]!=state_key(closed)||!qualified_node_lineage(closed){return Err("E_INTEGRITY: frozen original computational graph closure changed".into());}
   let at=v["intervention"]["nodeAt"].as_u64().unwrap_or(u64::MAX)as usize;
   if at>=closed.len(){return Err("E_INTEGRITY: native graph intervention position changed".into());}
   if at+1==closed.len(){match candidate(&v,closed,rows){Ok(result)=>return Ok(result),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(suspend(&v,json!({"kind":"resource","actualComposedNativeGraphLinkBlocker":e}))),Err(e)if e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{v["intervention"]=Value::Null;continue;}}}
   let row_at=v["intervention"]["caseAt"].as_u64().unwrap_or(u64::MAX)as usize;
   if row_at>=rows.len(){
    // No held result selects a different graph. This is only a fresh fit
    // counterexample showing the computed node was not discriminating.
    v["interventionContradictions"]=json!(v["interventionContradictions"].as_u64().unwrap_or(0)+1);v["intervention"]=Value::Null;continue;
   }
   let node=&closed[at];let original=&node["fitValues"][row_at]["value"];
   let Some(other)=node["fitValues"].as_array().into_iter().flatten().position(|w|w["value"]!=*original)else{v["intervention"]=Value::Null;continue;};
   let role=st(node,"role")?;
   if intervention_program.as_ref().is_none_or(|(s,r,_)|*s!=state||r!=role){intervention_program=Some((state,role.into(),wire(closed,Some(role))?));}
   let program=&intervention_program.as_ref().unwrap().2;
   let live=used.saturating_add(*closed_bytes).saturating_add(engineering::resident_bytes(program)?.saturating_mul(2));
   if live>=memory{return Ok(suspend(&v,json!({"kind":"memory","minimumMemoryBytes":live.saturating_add(1),"actualIndependentLabelsNotConsulted":true})));}
   let input=json!({"originalInput":rows[row_at]["input"],"contrastingComputedValue":node["fitValues"][other]["value"]});
   let actual=pair::run(&mut v["intervention"]["vm"],program,&input,&mut work,memory-live,c)?;
   if actual["state"]=="frontier"{return Ok(suspend(&v,actual["blocker"].clone()));}
   if actual["state"]=="completed"&&actual["result"]!=rows[row_at]["output"]{
    let witness=json!({"actualComputedRole":role,"actualOriginalCaseId":rows[row_at]["id"],"actualContrastingCaseId":rows[other]["id"],"actualOriginalValueDigest":hash(original),"actualContrastingValueDigest":hash(&node["fitValues"][other]["value"]),"actualOriginalOutputDigest":hash(&rows[row_at]["output"]),"actualIntervenedOutputDigest":hash(&actual["result"]),"actualNativeExecutionReceiptDigest":hash(&actual["receipt"])});
    v["intervention"]["witnesses"].as_array_mut().unwrap().push(witness);
   }
   v["intervention"]["caseAt"]=json!(row_at+1);
   if v["intervention"]["witnesses"].as_array().unwrap().iter().filter(|w|w["actualComputedRole"]==role).count()>=2{v["intervention"]["nodeAt"]=json!(at+1);v["intervention"]["caseAt"]=json!(0);}
   continue;
  }
  let state=v["stateAt"].as_u64().unwrap_or(u64::MAX)as usize;let arena=v["arena"].as_array().ok_or("E_INTEGRITY: native graph frontier arena")?;
  if state>arena.len(){return Ok(json!({"state":"exhausted","receipt":report(&v)}));}
  if cache.as_ref().is_none_or(|(s,_,_,_,_)|*s!=state){
   if work==0{break;}work-=1;let nodes=chain(arena,state)?;
   for(i,node)in nodes.iter().enumerate(){let deps=strings(&node["dependencies"]);let values=node["fitValues"].as_array().filter(|a|a.len()==rows.len()).ok_or("E_INTEGRITY: prior native computed graph fit extent changed")?;
    for(j,r)in values.iter().enumerate(){if r["originalCaseId"]!=rows[j]["id"]||r["actualOriginalMappedInputDigest"]!=hash(&mapped_input(&rows[j]["input"],&nodes[..i],&deps,j)?)||!r["actualNativeExecutionReceiptDigest"].is_string(){return Err("E_INTEGRITY: reopened graph computed source input changed".into());}}
   }
   let m=mapping_for(mapping,&nodes)?;
   let plans=match graph::prepare(q,&m,corpus,true,true,true,true,true,c){Ok(p)=>p,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(suspend(&v,json!({"kind":"resource","actualNativeGraphRolePlanBlocker":e}))),Err(e)=>return Err(e)};
   let extent=engineering::resident_bytes(&json!([nodes,m,plans]))?.saturating_mul(2);cache=Some((state,nodes,m,plans,extent));
  }
  let (_,nodes,m,plans,extent)=cache.as_ref().unwrap();
  let total=used.saturating_add(*extent);if total>=memory{return Ok(suspend(&v,json!({"kind":"memory","minimumMemoryBytes":total.saturating_add(1)})));}
  let plan_at=v["planAt"].as_u64().unwrap_or(u64::MAX)as usize;if plan_at>plans.len(){return Err("E_INTEGRITY: computed role plan position changed".into());}
  if plan_at==plans.len(){next_state(&mut v);continue;}
  let plan=&plans[plan_at];let targets=plan["targets"].as_array().ok_or("E_INTEGRITY: original native output role alternatives")?;
  if v["assignment"].is_null(){
   if let Some(a)=graph::next_assignment(plan,&mut v["bindingCursor"],&mut work)?{v["assignment"]=a;v["targetAt"]=json!(0);}
   else if v["bindingCursor"]["done"]==true{v["planAt"]=json!(plan_at+1);v["bindingCursor"]=graph::empty_assignment();continue;}else{break;}
  }
  let at=v["targetAt"].as_u64().unwrap_or(u64::MAX)as usize;if at>targets.len(){return Err("E_INTEGRITY: native computed target role position changed".into());}
  if at==targets.len(){v["assignment"]=Value::Null;continue;}
  let target=&targets[at];let mut sub=m.clone();sub["outputShape"]=target["outputShape"].clone();sub["outputType"]=json!(grammar_type(&target["outputShape"]).ok_or("E_TYPE: original computed output role type")?);
  let key=hash(&json!([state,plan["capsuleDigest"],target,v["assignment"]]));
  if v["activeNode"].is_null()||checked_node!=key{
   let donor=match graph::candidate(q,plan,&v["assignment"],target,&sub){Ok(d)=>d,Err(e)if e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{next_target(&mut v);continue;}};
   let deps=dependencies(&donor,nodes)?;let base=hash(&json!([donor["program"],target["outputShape"],deps]));let mut role=format!("__native_computation_{base}");
   let original=original_roles(mapping);while original.contains(&role){role.push('_');}
   if nodes.iter().any(|n|n["role"]==role){next_target(&mut v);continue;}
   let mut names=nodes.iter().filter_map(|n|n["role"].as_str()).collect::<BTreeSet<_>>();names.insert(&role);let state_id=hash(&json!(names));
   if seen.contains(&state_id){next_target(&mut v);continue;}
   if v["activeNode"].is_null(){
    if work==0{break;}work-=1;
    let mut node=json!({"parentState":state,"role":role,"shape":target["outputShape"],"dependencies":deps,"donor":donor,"stateKey":state_id,"fitValues":[]});
    if let Some(origin)=role_cache.get(&role).copied(){let source=&v["arena"][origin-1];let values=source["fitValues"].as_array().filter(|a|a.len()==rows.len()).ok_or("E_INTEGRITY: reusable actual original fit role observation extent changed")?;
     if source["donor"]["program"]!=node["donor"]["program"]||source["shape"]!=node["shape"]||source["dependencies"]!=node["dependencies"]{return Err("E_INTEGRITY: source computation identity collided".into());}
     let mut identical=true;for(i,w)in values.iter().enumerate(){if w["originalCaseId"]!=rows[i]["id"]||w["actualOriginalMappedInputDigest"]!=hash(&mapped_input(&rows[i]["input"],nodes,&deps,i)?){identical=false;break;}}
     if !identical{return Err("E_INTEGRITY: same original computed-role identity mapped different current fit observations".into());}
     node["fitValues"]=json!(values);node["actualObservationOriginState"]=json!(origin);v["reusedFitRoleObservations"]=json!(v["reusedFitRoleObservations"].as_u64().unwrap_or(0)+1);
    }
    v["activeNode"]=node;v["attempted"]=json!(v["attempted"].as_u64().unwrap_or(0)+1);
   }else if v["activeNode"]["parentState"]!=state||v["activeNode"]["role"]!=role||v["activeNode"]["donor"]!=donor||v["activeNode"]["shape"]!=target["outputShape"]||v["activeNode"]["stateKey"]!=state_id||v["activeNode"]["dependencies"]!=json!(deps){return Err("E_INTEGRITY: frozen original computed role hypothesis changed".into());}
   checked_node=key;
  }
  let count=v["activeNode"]["fitValues"].as_array().ok_or("E_INTEGRITY: computed role original fit observations")?.len();
  if count>rows.len(){return Err("E_INTEGRITY: computed role fit extent changed".into());}
  let deps=strings(&v["activeNode"]["dependencies"]);
  for(i,w)in v["activeNode"]["fitValues"].as_array().unwrap().iter().enumerate(){if w["originalCaseId"]!=rows[i]["id"]||w["actualOriginalMappedInputDigest"]!=hash(&mapped_input(&rows[i]["input"],nodes,&deps,i)?)||!w["actualNativeExecutionReceiptDigest"].is_string(){return Err("E_INTEGRITY: source-bound computed-role observation changed".into());}}
  if count<rows.len(){
   let input=mapped_input(&rows[count]["input"],nodes,&deps,count)?;let program=v["activeNode"]["donor"]["program"].clone();
   let actual=pair::run(&mut v["vm"],&program,&input,&mut work,memory-total,c)?;
   if actual["state"]=="frontier"{return Ok(suspend(&v,actual["blocker"].clone()));}
   if actual["state"]!="completed"{next_target(&mut v);continue;}
   v["activeNode"]["fitValues"].as_array_mut().unwrap().push(json!({"originalCaseId":rows[count]["id"],"actualOriginalMappedInputDigest":hash(&input),"value":actual["result"],"actualNativeExecutionReceiptDigest":hash(&actual["receipt"])}));continue;
  }
  // Constant fit intermediates cannot establish their own usefulness on
  // varied observed contexts. Do not invent a latent role from one value.
  let values=v["activeNode"]["fitValues"].as_array().unwrap();let varied=values.iter().map(|r|hash(&r["value"])).collect::<BTreeSet<_>>().len()>=2;
  let fits=values.iter().zip(rows).all(|(r,f)|r["value"]==f["output"])&&(native_skill::compatible(&v["activeNode"]["shape"],&mapping["outputShape"])||native_skill::compatible(&mapping["outputShape"],&v["activeNode"]["shape"]));
  if !varied&&!fits{next_target(&mut v);continue;}
  let node=v["activeNode"].take();let key=node["stateKey"].clone();
  if !seen.insert(st(&node,"stateKey")?.to_owned()){return Err("E_INTEGRITY: duplicate computed-role graph state insertion".into());}
  let fresh=v["arena"].as_array().unwrap().len()+1;let role=st(&node,"role")?.to_owned();
  let stored=if let Some(origin)=node["actualObservationOriginState"].as_u64(){json!({"parentState":node["parentState"],"role":node["role"],"stateKey":node["stateKey"],"actualObservationOriginState":origin,"actualReusedOriginalComputationIdentity":hash(&json!([node["role"],node["donor"]["program"],node["shape"],node["dependencies"],node["fitValues"]]))})}else{role_cache.entry(role).or_insert(fresh);node};
  v["seenStates"].as_array_mut().unwrap().push(key);v["arena"].as_array_mut().unwrap().push(stored);
  v["maxDepth"]=json!((nodes.len()as u64+1).max(v["maxDepth"].as_u64().unwrap_or(0)));next_target(&mut v);
  if fits{
   let closed=reachable(&chain(v["arena"].as_array().unwrap(),fresh)?)?;
   if qualified_node_lineage(&closed){v["intervention"]=json!({"state":fresh,"closureDigest":state_key(&closed),"nodeAt":0,"caseAt":0,"vm":null,"witnesses":[]});}
  }
 }
 Ok(suspend(&v,json!({"kind":"work-grant","actualComposedNativeGraphFrontierPending":true})))
}

fn checked_nodes(candidate:&Value)->R<Vec<Value>>{
 let proof=&candidate["actualFrozenCompositionalNativeGraph"];let b=&proof["body"];let nodes=b["actualOriginalTypedComputationNodes"].as_array().filter(|a|a.len()>=2).ok_or("E_SCOPE: original frozen computational role graph required")?;
 if proof["digest"]!=hash(b)||b["schema"]!="asterion.control.invented-native-computational-role-graph/1"||b["actualFrozenWholeProgramContentSha256"]!=hash(&candidate["program"])||b["actualComputedOriginalTerminalDependencyClosureComplete"]!=true||b["actualIndependentOutcomeLabelsRead"]!=false||b["externalEffectsAuthorized"]!=false||candidate["programDigest"]!=engineering::digest("control.engineering.source",&candidate["program"])?||wire(nodes,None)?!=candidate["program"]||!qualified_node_lineage(nodes)||b["actualAtLeastTwoSourceDisjointDonorFamiliesReused"]!=json!(has_independent_sources(nodes))||b["actualRepeatedDonorEvidenceNotMultipleIndependentVotes"]!=true||b["actualSourceQualifiedMechanismCallCount"].as_u64()!=Some(nodes.len()as u64)||nodes.last().unwrap()["role"]!=b["actualOriginalTerminalRole"]||reachable(nodes)?.len()!=nodes.len(){return Err("E_INTEGRITY: original composed native role graph changed".into());}
 for(i,node)in nodes.iter().enumerate(){if dependencies(&node["donor"],&nodes[..i])?!=strings(&node["dependencies"]){return Err("E_INTEGRITY: frozen original composed role inputs changed".into());}}
 let expected=nodes.iter().take(nodes.len()-1).filter_map(|n|n["role"].as_str()).collect::<BTreeSet<_>>();
 let mut observed=BTreeMap::<String,BTreeSet<String>>::new();for w in b["actualFitInterventionWitnesses"].as_array().into_iter().flatten(){
  let role=st(w,"actualComputedRole")?;if !expected.contains(role)||w["actualOriginalValueDigest"]==w["actualContrastingValueDigest"]||w["actualOriginalOutputDigest"]==w["actualIntervenedOutputDigest"]||!observed.entry(role.into()).or_default().insert(st(w,"actualOriginalCaseId")?.into()){return Err("E_INTEGRITY: frozen computed-role intervention evidence changed".into());}
 }
 if expected.iter().any(|r|observed.get(*r).is_none_or(|c|c.len()<2)){return Err("E_INTEGRITY: original composed native role intervention incomplete".into());}
 Ok(nodes.clone())
}
fn mapped_protected(original:&Value,nodes:&[Value],values:&Value,deps:&BTreeSet<String>,at:usize)->R<Value>{
 let mut record=original.as_object().cloned().ok_or("E_SCOPE: original protected graph input record")?;
 for role in deps{
  if !nodes.iter().any(|n|n["role"]==role.as_str()){return Err("E_INTEGRITY: protected computed intermediate role unavailable".into());}
  let value=values[role.as_str()].as_array().and_then(|a|a.get(at)).ok_or("E_INTEGRITY: protected actual computed value unavailable")?;
  if record.insert(role.clone(),value["value"].clone()).is_some(){return Err("E_INTEGRITY: protected computed role conflicts original input".into());}
 }
 Ok(Value::Object(record))
}
fn component_inputs(nodes:&[Value],proofs:&Value)->Option<Value>{
 let rows=proofs.as_array()?;if rows.len()!=nodes.len(){return None;}
 let mut by_capsule=BTreeMap::<String,(BTreeSet<String>,BTreeSet<String>)>::new();let mut overlap=vec![];
 for(n,r)in nodes.iter().zip(rows){
  let b=&r["proof"]["body"];let id=n["donor"]["actualFrozenWholeGraphDonor"]["originalCapsuleDigest"].as_str()?;
  if r["role"]!=n["role"]||r["proof"]["digest"]!=hash(b)||b["originalCapsuleDigest"]!=id||b["actualIndependentMappedInputsSourceNovelWithinRetainedWitnesses"]!=true||b["exactFrozenAdapterProgramContentSha256"]!=hash(&n["donor"]["program"])||b["independentOutcomeLabelsRead"]!=false{return None;}
  let entry=by_capsule.entry(id.into()).or_default();
  for w in b["actualOriginalFitGraphInputWitnesses"].as_array()?{entry.0.insert(w["actualMappedGraphInputWitnessDigest"].as_str()?.into());}
  for w in b["actualOriginalIndependentGraphInputWitnesses"].as_array()?{entry.1.insert(w["actualMappedGraphInputWitnessDigest"].as_str()?.into());}
 }
 let by_capsule=by_capsule.into_iter().map(|(id,(a,b))|{let shared=a.intersection(&b).cloned().collect::<Vec<_>>();if !shared.is_empty(){overlap.push(json!({"actualOriginalCapsuleDigest":id,"actualRepeatedMappedInputWitnesses":shared}));}json!({"actualOriginalCapsuleDigest":id,"actualOriginalDistinctFitMappedInputWitnesses":a,"actualOriginalDistinctIndependentMappedInputWitnesses":b})}).collect::<Vec<_>>();
 Some(json!({"actualRepeatedInputsAcrossCallsToSameCapsule":overlap,"actualPerCapsuleSourceMappedInputGroups":by_capsule,"actualAllRepeatedCallsRespectIndependentInputBoundary":overlap.is_empty()}))
}
/// Independent outcome labels are deliberately removed from the projected
/// rows before any source computation. Repeated calls to the same original
/// capsule contribute one mapped-input cohort rather than independent votes.
pub(in super::super) fn protect(q:&Value,candidate:&Value,fit:&Value,held:&Value,checkpoint:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 stop(c)?;let nodes=checked_nodes(candidate)?;
 let fit=fit.as_array().ok_or("E_SCOPE: original fit input rows")?.iter().map(pair::original_case).collect::<Vec<_>>();
 let held=held.as_array().ok_or("E_SCOPE: original independent input rows")?.iter().map(pair::original_case).collect::<Vec<_>>();
 if fit.iter().any(|r|r["partition"]!="fit")||held.iter().any(|r|r["partition"]!="evaluation"){return Err("E_SCOPE: original graph input partitions changed".into());}
 let original=fit.iter().chain(held.iter()).collect::<Vec<_>>();let scope=hash(&json!([candidate["actualFrozenCompositionalNativeGraph"]["digest"],fit,held]));
 let mut v=if checkpoint.is_null(){json!({"scope":scope,"nodeAt":0,"caseAt":0,"values":{},"componentInputProofs":[],"vm":null})}else{checkpoint.clone()};
 if v["scope"]!=scope{return Err("E_REVISION: original protected graph inputs changed".into());}
 let mut work=grant["steps"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let initial=v["nodeAt"].as_u64().unwrap_or(u64::MAX)as usize;if initial>nodes.len()||v["componentInputProofs"].as_array().is_none_or(|a|a.len()<initial||a.len()>initial.saturating_add(1)||a.len()>nodes.len()){return Err("E_INTEGRITY: original protected graph component frontier changed".into());}
 let prior=v["componentInputProofs"].as_array().unwrap();for(i,p)in prior.iter().enumerate(){
  let node=&nodes[i];let role=st(node,"role")?;let proof=&p["proof"];let b=&proof["body"];let deps=strings(&node["dependencies"]);
  if p["role"]!=role||proof["digest"]!=hash(b)||b["originalCapsuleDigest"]!=node["donor"]["actualFrozenWholeGraphDonor"]["originalCapsuleDigest"]||b["exactFrozenAdapterProgramContentSha256"]!=hash(&node["donor"]["program"])||b["actualIndependentMappedInputsSourceNovelWithinRetainedWitnesses"]!=true||b["independentOutcomeLabelsRead"]!=false{return Err("E_INTEGRITY: frozen original composed role mapped input proof changed".into());}
  if i+1==nodes.len(){continue;}
  let values=v["values"][role].as_array().ok_or("E_INTEGRITY: actual protected computed role value inventory")?;
  let expected=if i<initial{original.len()}else{v["caseAt"].as_u64().unwrap_or(u64::MAX)as usize};
  if expected>original.len()||values.len()!=expected{return Err("E_INTEGRITY: protected original computed value extent changed".into());}
  for(j,w)in values.iter().enumerate(){
   let r=original[j];let current=mapped_protected(&r["input"],&nodes[..i],&v["values"],&deps,j)?;
   if w["originalCaseId"]!=r["id"]||w["partition"]!=r["partition"]||w["actualOriginalMappedInputDigest"]!=hash(&current)||!w["actualNativeExecutionReceiptDigest"].is_string()||r["partition"]=="fit"&&!node["actualOriginalFitComputationWitnesses"].as_array().into_iter().flatten().any(|f|f["originalCaseId"]==r["id"]&&f["actualOriginalMappedInputDigest"]==w["actualOriginalMappedInputDigest"]&&f["actualOutputDigest"]==hash(&w["value"])){return Err("E_INTEGRITY: protected original role computation changed".into());}
  }
 }
 while work>0{
  stop(c)?;let at=v["nodeAt"].as_u64().unwrap_or(u64::MAX)as usize;if at==nodes.len(){break;}let node=&nodes[at];let role=st(node,"role")?;let deps=strings(&node["dependencies"]);
  let extent=engineering::resident_bytes(&v)?.saturating_mul(2);if extent>=memory{return Ok(json!({"state":"suspended","checkpoint":v,"blocker":{"kind":"memory","minimumMemoryBytes":extent.saturating_add(1)}}));}
  if v["componentInputProofs"].as_array().unwrap().len()==at{
   work-=1;let mut projected=vec![];let mut projection_bytes=0u64;for(i,row)in original.iter().enumerate(){stop(c)?;let mut r=(**row).clone();r["input"]=mapped_protected(&r["input"],&nodes[..at],&v["values"],&deps,i)?;projection_bytes=projection_bytes.saturating_add(engineering::resident_bytes(&r)?.saturating_mul(2));if extent.saturating_add(projection_bytes)>=memory{return Ok(json!({"state":"suspended","checkpoint":v,"blocker":{"kind":"memory","minimumMemoryBytes":extent.saturating_add(projection_bytes).saturating_add(1)}}));}projected.push(r);}
   let proof=input_identity::verify(q,&node["donor"],&projected[..fit.len()],&projected[fit.len()..],c)?;
   if proof["body"]["actualIndependentMappedInputsSourceNovelWithinRetainedWitnesses"]!=true{return Ok(json!({"state":"independent-input-unresolved","actualOriginalComputedRole":role,"actualFrozenComponentInputIdentity":proof,"actualHeldIdentityDidNotSelectAlternativeCandidate":true,"externalEffectsAuthorized":false}));}
   v["componentInputProofs"].as_array_mut().unwrap().push(json!({"role":role,"proof":proof}));
   if at+1==nodes.len(){v["nodeAt"]=json!(at+1);continue;}
   v["values"][role]=json!([]);
  }
  let case_at=v["caseAt"].as_u64().unwrap_or(u64::MAX)as usize;
  if case_at>original.len()||v["values"][role].as_array().is_none_or(|r|r.len()!=case_at){return Err("E_INTEGRITY: original computed graph value frontier changed".into());}
  if case_at==original.len(){v["nodeAt"]=json!(at+1);v["caseAt"]=json!(0);continue;}
  let row=original[case_at];let input=mapped_protected(&row["input"],&nodes[..at],&v["values"],&deps,case_at)?;
  let actual=pair::run(&mut v["vm"],&node["donor"]["program"],&input,&mut work,memory-extent,c)?;
  if actual["state"]=="frontier"{return Ok(json!({"state":"suspended","checkpoint":v,"blocker":actual["blocker"]}));}
  if actual["state"]!="completed"{return Ok(json!({"state":"independent-input-unresolved","actualOriginalComputedRole":role,"actualOriginalCaseId":row["id"],"actualNativeComponentExecutionReceipt":actual["receipt"],"actualHeldIdentityDidNotSelectAlternativeCandidate":true,"externalEffectsAuthorized":false}));}
  if row["partition"]=="fit"&&!node["actualOriginalFitComputationWitnesses"].as_array().into_iter().flatten().any(|w|w["originalCaseId"]==row["id"]&&w["actualOriginalMappedInputDigest"]==hash(&input)&&w["actualOutputDigest"]==hash(&actual["result"])){return Err("E_INTEGRITY: original computed fit output diverged during protected graph projection".into());}
  v["values"][role].as_array_mut().unwrap().push(json!({"originalCaseId":row["id"],"actualOriginalMappedInputDigest":hash(&input),"value":actual["result"],"actualNativeExecutionReceiptDigest":hash(&actual["receipt"]),"partition":row["partition"]}));v["caseAt"]=json!(case_at+1);
 }
 if v["nodeAt"].as_u64()!=Some(nodes.len()as u64){return Ok(json!({"state":"suspended","checkpoint":v,"blocker":{"kind":"work-grant"}}));}
 let aggregate=component_inputs(&nodes,&v["componentInputProofs"]).ok_or("E_INTEGRITY: composed native graph original input identity proofs")?;
 if aggregate["actualAllRepeatedCallsRespectIndependentInputBoundary"]!=true{return Ok(json!({"state":"independent-input-unresolved","actualOriginalRepeatedCapsuleInputAssessment":aggregate,"actualHeldIdentityDidNotSelectAlternativeCandidate":true,"externalEffectsAuthorized":false}));}
 let receipt=seal(json!({"schema":"asterion.control.protected-invented-native-role-graph/1","actualOriginalFrozenComponentProofDigest":candidate["actualFrozenCompositionalNativeGraph"]["digest"],"actualFrozenWholeProgramContentSha256":hash(&candidate["program"]),"actualOriginalComponentMappedInputProofs":v["componentInputProofs"],"actualOriginalRepeatedCapsuleInputAssessment":aggregate,"actualNativeComputedRoleProjectionWitnesses":v["values"].as_object().into_iter().flatten().map(|(role,rows)|json!({"actualComputedRole":role,"actualMappedCaseProjectionReceipts":rows.as_array().into_iter().flatten().map(|r|json!({"originalCaseId":r["originalCaseId"],"partition":r["partition"],"actualOriginalMappedInputDigest":r["actualOriginalMappedInputDigest"],"actualComputedValueDigest":hash(&r["value"]),"actualNativeExecutionReceiptDigest":r["actualNativeExecutionReceiptDigest"]})).collect::<Vec<_>>()})).collect::<Vec<_>>(),"actualIndependentOriginalOutcomeLabelsRead":false,"actualFrozenGraphNoAlternativeCandidateAfterHeldInputs":true,"historicalValuesRetained":false,"externalEffectsAuthorized":false}));
 Ok(json!({"state":"protected","proof":receipt}))
}
pub(in super::super) fn valid_protected(candidate:&Value,receipt:&Value)->bool{
 let Ok(nodes)=checked_nodes(candidate)else{return false;};let b=&receipt["body"];
 receipt["digest"]==hash(b)&&b["schema"]=="asterion.control.protected-invented-native-role-graph/1"&&b["actualOriginalFrozenComponentProofDigest"]==candidate["actualFrozenCompositionalNativeGraph"]["digest"]&&b["actualFrozenWholeProgramContentSha256"]==hash(&candidate["program"])&&b["actualIndependentOriginalOutcomeLabelsRead"]==false&&b["actualFrozenGraphNoAlternativeCandidateAfterHeldInputs"]==true&&b["historicalValuesRetained"]==false&&b["externalEffectsAuthorized"]==false&&component_inputs(&nodes,&b["actualOriginalComponentMappedInputProofs"]).is_some_and(|p|p==b["actualOriginalRepeatedCapsuleInputAssessment"]&&p["actualAllRepeatedCallsRespectIndependentInputBoundary"]==true)
}
