//! Discover typed interaction hypotheses before an exact effect contract exists.
//! All behavioral invariants are constructed from actual original observations
//! and replayed as native programs; source-role hypotheses never grant effects.
use super::*;
use super::super::finite_domain_program_synthesis::{and,c,cmp,filter,fold,g,len,v};
use super::super::repository_system_invention::{Example,examples,shape};
#[derive(Clone)]struct PortPath{path:String,name:String,kind:Value}
fn projections(s:&Value,p:&str,name:&str,out:&mut Vec<PortPath>,depth:usize){
 if depth>8||out.len()>=64{return;}if !p.is_empty(){out.push(PortPath{path:p.into(),name:name.into(),kind:s.clone()});}
 if let Some(fields)=s["fields"].as_object(){for(k,t)in fields{if !source_projection::record_field_optional(s,k){projections(t,&format!("{p}/{}",esc(k)),k,out,depth+1);}}}
}
fn observed(rows:&[Example],path:&str,out:bool)->Option<Vec<Value>>{rows.iter().map(|e|(if out{e.output.pointer(path)}else{e.input.pointer(path)}).cloned()).collect()}
fn scalar(s:&Value)->bool{matches!(s["kind"].as_str(),Some("string"|"integer"|"boolean"))}
fn association(name:&str,objective:&str,graph:&Value)->Vec<Value>{
 let n=words(name);if n.is_empty(){return vec![];}let mut out=vec![];
 for entity in graph["entityRoleHypotheses"].as_array().into_iter().flatten(){
  let terms=entity["sourceHeadForms"].as_array().into_iter().flatten().chain(entity["compoundSourceRole"].as_array().into_iter().flatten()).filter_map(Value::as_str).flat_map(words).collect::<BTreeSet<_>>();
  if !terms.is_disjoint(&n){out.push(json!({"sourceEntityRole":entity["roleId"],"exactOriginalMentions":entity["originalMentions"],"semanticIdentityEstablished":false}));}
 }
 if out.is_empty()&&!words(objective).is_disjoint(&n){out.push(json!({"originalObjectiveTermOverlap":words(objective).intersection(&n).collect::<Vec<_>>(),"semanticIdentityEstablished":false}));}out
}
fn inpath(path:&str)->Value{json!({"op":"input","path":path})}
fn invariant(body:Value,rows:&[Example],b:&mut Budget,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let p=program(body,&BTreeMap::new());analysis::pure_closed(&p)?;let mut observations=vec![];
 for row in rows{
  let x=json!({"before":row.input,"after":row.output});
  match b.run(&p,&x,cancel){Ok(r)if r["output"]==true=>observations.push(json!({"sourceSpan":[row.span.0,row.span.1],"actual":true,"receipt":r["receipt"]})),Ok(_)=>return Ok(None),Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>return Ok(None),Err(e)=>return Err(e)}
 }
 Ok(Some(json!({"program":p,"actualOriginalFitReplays":observations,"independentInvariantEstablished":false})))
}
fn distinct_array(path:&str,key:&str)->Value{
 let seq=inpath(path);let key_a=g(v("candidate"),key);let equal=cmp("eq",key_a,g(v("prior"),key));
 let matches=filter(seq.clone(),"prior","prior_index",equal);
 let only_one=cmp("eq",len(matches),c(json!(1)));
 fold(seq,c(json!(true)),"candidate","all_distinct",and(vec![v("all_distinct"),only_one]))
}
fn reference_array(child:&str,child_key:&str,parent:&str,parent_key:&str)->Value{
 let vals=filter(inpath(parent),"parent","parent_index",cmp("eq",g(v("parent"),parent_key),g(v("child"),child_key)));
 fold(inpath(child),c(json!(true)),"child","valid",and(vec![v("valid"),cmp("gt",len(vals),c(json!(0)))]))
}
fn array_key_candidates(rows:&[Example],p:&PortPath,out:bool)->Vec<(String,Value)>{
 if p.kind["kind"]!="array"||p.kind["items"]["kind"]!="record"{return vec![];}
 let Some(values)=observed(rows,&p.path,out)else{return vec![];};let Some(fields)=p.kind["items"]["fields"].as_object()else{return vec![];};
 fields.iter().filter(|(_,t)|matches!(t["kind"].as_str(),Some("string"|"integer"))).filter_map(|(name,t)|{
  let key=format!("/{}",esc(name));let mut total=0;let mut populated=0;let mut distinct=true;
  for value in &values{let a=value.as_array()?;if a.len()>1{populated+=1;}let mut seen=BTreeSet::new();for row in a{let x=row.pointer(&key)?;total+=1;distinct&=seen.insert(x.to_string());}}
  (distinct&&total>=4&&populated>=2).then_some((key,t.clone()))
 }).collect()
}
fn discriminator(rows:&[Example],p:&PortPath,states:&[(String,String)])->Option<Value>{
 if !scalar(&p.kind){return None;}let vals=observed(rows,&p.path,false)?;
 let counts=vals.iter().map(Value::to_string).collect::<BTreeSet<_>>();if counts.len()<2||counts.len()>6||counts.len()>=rows.len(){return None;}
 let mut groups=BTreeMap::<String,BTreeSet<String>>::new();for (row,val) in rows.iter().zip(vals){let changed=states.iter().filter(|(a,z)|row.input.pointer(a)!=row.output.pointer(z)).map(|(_,z)|z.clone()).collect::<BTreeSet<_>>();groups.entry(val.to_string()).or_default().insert(json!(changed).to_string());}
 let patterns=groups.values().flat_map(|x|x.iter().cloned()).collect::<BTreeSet<_>>();
 if patterns.len()<2{return None;}Some(json!({"candidateInputDiscriminator":p.path,"observedValuesToChangedStateRoles":groups,"allObservedGroupsDeterministicChangeFootprint":groups.values().all(|v|v.len()==1),"actualEventMeaningEstablished":false}))
}
fn source_probes(catalog:&[Owned],rows:&[Example],objective:&str,b:&mut Budget,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let mut out=vec![];let wanted=words(objective);
 for owned in catalog.iter().filter(|o|!words(o.port.declaration.entry["symbol"].as_str().unwrap_or("")).is_disjoint(&wanted)).take(8){
  let s=&owned.port.signature["inputProjection"]["shape"];let Some(fields)=s["fields"].as_object()else{continue;};let mut executed=vec![];
  for row in rows.iter().take(6){
   let Some(args)=fields.keys().map(|k|row.input.get(k).map(|v|(k.clone(),v.clone()))).collect::<Option<BTreeMap<_,_>>>()else{continue;};let input=json!(args);
   if !source_projection::matches_value_shape(s,&input)?{continue;}match b.run(&owned.port.program,&input,cancel){Ok(actual)=>{
    let mut matched=vec![];let mut paths=vec![];projections(&shape(&[row.output.clone()]),"","",&mut paths,0);
    for p in paths{if row.output.pointer(&p.path)==Some(&actual["output"]){matched.push(p.path);}}
    executed.push(json!({"originalObjectiveSourceSpan":[row.span.0,row.span.1],"actualCallInput":input,"actualSourceReturn":actual["output"],"coincidentOriginalOutputProjections":matched,"actualExecutionReceipt":actual["receipt"]}));
   },Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>{},Err(e)=>return Err(e)}
  }
  if executed.len()>=2{out.push(json!({"actualSourceRole":owned_row(owned),"actualObservedSourceReplays":executed,"sourceReturnCoincidenceEstablishesSemantics":false}));}
 }Ok(out)
}
fn source_interfaces(catalog:&[Owned],objective:&str,graph:&Value)->Value{
 let want=words(objective);let mut ports=vec![];for o in catalog.iter().filter(|o|!words(o.port.declaration.entry["symbol"].as_str().unwrap_or("")).is_disjoint(&want)).take(24){
 let mut args=vec![];let mut returns=vec![];projections(&o.port.signature["inputProjection"]["shape"],"","",&mut args,0);projections(&o.port.signature["returnProjection"]["shape"],"","",&mut returns,0);
 ports.push((o,args,returns));}
 let mut edges=vec![];for(a,_,outputs)in &ports{for(z,inputs,_)in &ports{if a.port.program_digest==z.port.program_digest{continue;}for out in outputs{for input in inputs{
  if out.name==input.name&&compatible(&out.kind,&input.kind)&&!association(&out.name,objective,graph).is_empty(){edges.push(json!({"producer":a.port.declaration.name,"consumer":z.port.declaration.name,"producerProjection":out.path,"consumerProjection":input.path,"typedCompatibility":true,"actualOriginalEntityRoleEvidence":association(&out.name,objective,graph),"directionAndSemanticDependencyEstablished":false}));if edges.len()>=128{break;}}
 }if edges.len()>=128{break;}}if edges.len()>=128{break;}}if edges.len()>=128{break;}}
 json!({"sourceDeclaredInterfaces":ports.iter().map(|(o,_,_)|owned_row(o)).collect::<Vec<_>>(),"candidateExactTypedRoleDependencies":edges,"allDependenciesAreHypotheses":true})
}
fn effect_hypotheses(q:&Value,objective:&str,graph:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let mut out=vec![];let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 let terms=words(objective);
 if !terms.iter().any(|x|matches!(x.as_str(),"background"|"concurrent"|"async"|"asynchronous"|"persist"|"persistent"|"restart"|"resume"|"read"|"write"|"network"|"download"|"upload"|"queue"|"service")){return Ok(out);}
 let snapshots=std::iter::once(&q["snapshot"]).chain(q["reviewedSourceRepositories"].as_array().into_iter().flatten().map(|r|&r["snapshot"]));
 for snapshot in snapshots.filter(|s|s["files"].as_array().is_some_and(|a|a.iter().any(|f|f["path"].as_str().is_some_and(|p|p.ends_with(".py"))))).take(2){
  let observed=match super::super::repository_investigation::effect_graph(snapshot,objective,memory,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{out.push(json!({"actualSourceEffectAnalysisUnresolved":e}));continue;}};
  for f in observed["actualFunctionEffectGraphs"].as_array().into_iter().flatten().filter(|f|f["sourceRoleScore"].as_u64().unwrap_or(0)>0).take(16){
   let mut nodes=vec![];for n in f["actualControlFlowNodes"].as_array().into_iter().flatten(){let classes=n["possibleEffectClasses"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|s|matches!(*s,"possible-resource-observation"|"possible-resource-state-change"|"possible-concurrent-or-time-boundary"|"suspension-boundary")).collect::<Vec<_>>();
    if classes.is_empty()&&n["actualSourceInvariantGuard"]!=true{continue;}let identities=n["readIdentities"].as_array().into_iter().flatten().chain(n["possibleMutatedReceiverIdentities"].as_array().into_iter().flatten()).filter_map(Value::as_str).filter_map(|name|{let a=association(name,objective,graph);(!a.is_empty()).then_some(json!({"sourceLexicalIdentity":name,"originalEntityRoleEvidence":a}))}).collect::<Vec<_>>();
    nodes.push(json!({"actualSourceSpan":n["actualSourceSpan"],"candidateEffectClasses":classes,"associatedResourceIdentityHypotheses":identities,"actualSourceInvariantGuard":n["actualSourceInvariantGuard"],"originalObservedCallableExpressions":n["observedCallableExpressions"],"actualEffectOrResourceIdentityEstablished":false}));
   }
   if !nodes.is_empty(){out.push(json!({"actualSourceFunction":f["actualFunctionId"],"exactSourcePath":f["actualSourcePath"],"exactSourceSha256":f["actualSourceSha256"],"possibleResourceAndConcurrencyBoundaries":nodes,"possibleControlFlowEdges":f["possibleControlFlowEdges"],"possibleInvariantInvalidationFrontiers":f["possibleInvariantInvalidationFrontiers"],"runtimeEffectBindingEstablished":false}));}
  }
 }
 Ok(out)
}
pub(super) fn discover(q:&Value,objective:&str,graph:&Value,catalog:&[Owned],b:&mut Budget,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let graph=&graph["body"];let fit=examples(objective)?;
 let interfaces=source_interfaces(catalog,objective,graph);
 let effect=effect_hypotheses(q,objective,graph,cancel)?;
 if fit.len()<3&&interfaces["sourceDeclaredInterfaces"].as_array().is_none_or(|a|a.is_empty())&&effect.is_empty(){return Ok(None);}
 let mut report=json!({"schema":"asterion.control.original-interaction-contract-discovery/1","originalObjectiveSha256":hash(objective),"actualSourceInterfacesAndDependencyHypotheses":interfaces,"actualSourceEffectBoundaryHypotheses":effect,"originalTypedInteractionContractEstablished":false,"actualResourceAuthorityAcquired":false,"externalEffectsAuthorized":false});
 if fit.len()<3{report["unresolvedOriginalRequirements"]=json!(["original state and event types","original effect request and response behavior","independent original outcome evidence"]);return Ok(Some(report));}
 let input=shape(&fit.iter().map(|e|e.input.clone()).collect::<Vec<_>>());let output=shape(&fit.iter().map(|e|e.output.clone()).collect::<Vec<_>>());
 let(mut ins,mut outs)=(vec![],vec![]);projections(&input,"","",&mut ins,0);projections(&output,"","",&mut outs,0);
 report["observedInputInterface"]=input;report["observedOutputInterface"]=output;
 let mut state_pairs=vec![];let mut state_roles=vec![];let mut invariants=vec![];
 for a in &ins{for z in &outs{
  if a.name!=z.name||!compatible(&a.kind,&z.kind)||!compatible(&z.kind,&a.kind){continue;}
  let Some(before)=observed(&fit,&a.path,false)else{continue;};let Some(after)=observed(&fit,&z.path,true)else{continue;};
  let changed=before.iter().zip(&after).filter(|(x,y)|x!=y).count();let vary=before.iter().map(Value::to_string).collect::<BTreeSet<_>>().len()>1||after.iter().map(Value::to_string).collect::<BTreeSet<_>>().len()>1;
  if !vary{continue;}let evidence=association(&a.name,objective,graph);if evidence.is_empty(){continue;}
  state_roles.push(json!({"candidateBeforePath":a.path,"candidateAfterPath":z.path,"observedType":a.kind,"actualChangedExampleCount":changed,"actualPreservedExampleCount":fit.len()-changed,"originalEntityRoleEvidence":evidence,"actualStateRoleEstablished":false}));
  if changed>0{state_pairs.push((a.path.clone(),z.path.clone()));}
  if invariants.len()>=12{continue;}
  let lhs=inpath(&format!("/before{}",a.path));let rhs=inpath(&format!("/after{}",z.path));
  let relation=if changed==0{Some("eq")}else if a.kind["kind"]=="integer"&&before.iter().zip(&after).all(|(x,y)|x.as_i64().zip(y.as_i64()).is_some_and(|(x,y)|x<=y)){Some("le")}else if a.kind["kind"]=="integer"&&before.iter().zip(&after).all(|(x,y)|x.as_i64().zip(y.as_i64()).is_some_and(|(x,y)|x>=y)){Some("ge")}else{None};
  if let Some(op)=relation{if let Some(mut law)=invariant(cmp(op,lhs,rhs),&fit,b,cancel)?{law["hypothesis"]=json!({"before":a.path,"after":z.path,"observedRelation":op});invariants.push(law);}}
 }}
 report["candidateStateRoundtripRoles"]=json!(state_roles);
 report["candidateEventDiscriminators"]=json!(ins.iter().filter_map(|p|discriminator(&fit,p,&state_pairs)).collect::<Vec<_>>());
 // Resource keys and relational dependencies are inferred from actual
 // collection records; coincident keys remain competing candidates.
 let mut keys=vec![];let mut retained=vec![];let mut foreign=vec![];
 for (is_output,ports) in [(false,&ins),(true,&outs)]{for p in ports{
  let path=format!("/{}{}",if is_output{"after"}else{"before"},p.path);
  if p.kind["kind"]=="array"&&p.kind["items"]["kind"]=="record"{if let Some(fields)=p.kind["items"]["fields"].as_object(){
   let support=observed(&fit,&p.path,is_output).map(|a|a.iter().filter_map(|x|x.as_array().map(Vec::len)).sum::<usize>()).unwrap_or(0);
   if support>=4{for (k,t) in fields{if matches!(t["kind"].as_str(),Some("string"|"integer"))&&foreign.len()<32{foreign.push((path.clone(),format!("/{}",esc(k)),t.clone(),p.name.clone()));}}}
  }}
  for (key,t) in array_key_candidates(&fit,p,is_output){if retained.len()>=12{break;}let path=format!("/{}{}",if is_output{"after"}else{"before"},p.path);
   if let Some(mut law)=invariant(distinct_array(&path,&key),&fit,b,cancel)?{law["hypothesis"]=json!({"collectionPath":path,"uniqueKeyProjection":key,"observedKeyType":t,"actualResourceIdentityEstablished":false});retained.push((path.clone(),key.clone(),t.clone(),p.name.clone()));keys.push(law);}
  }
 }}
 let mut refs=vec![];for (a,ka,ta,na) in &foreign{for(z,kz,tz,nz)in &retained{
  if a==z||ta!=tz||na==nz||refs.len()>=8{continue;}
  let child_terms=words(ka);let parent_terms=words(kz);let parent_role=words(nz);
  if ka!=kz&&child_terms.is_disjoint(&parent_role)&&child_terms.is_disjoint(&parent_terms){continue;}
  if let Some(mut law)=invariant(reference_array(a,ka,z,kz),&fit,b,cancel)?{law["hypothesis"]=json!({"candidateChildCollection":a,"candidateParentCollection":z,"childKey":ka,"parentKey":kz,"originalReferentialIdentityEstablished":false});refs.push(law);}
 }}
 report["candidateExecutableStateInvariants"]=json!(invariants);report["candidateExecutableResourceIdentityInvariants"]=json!(keys);report["candidateExecutableReferentialDependencies"]=json!(refs);
 report["actualSourceMechanismObservationReplay"]=json!(source_probes(catalog,&fit,objective,b,cancel)?);
 report["unresolvedOriginalRequirements"]=json!(["independently determine which coincident state, event, and identity hypotheses are intended","infer or review actual capability request/response semantics and effect access modes","independently validate ordering, persistence, failure and concurrency histories","actual effect host execution authority and runtime integration"]);
 report["nativeFitInvariantProgramsAreNotIndependentEvidence"]=json!(true);
 Ok(Some(report))
}
/// Use the inferred state interaction shape to initiate actual original
/// program search, not to manufacture transition labels or capability scope.
pub(super) fn synthesize(q:&Value,objective:&str,discovery:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if discovery["candidateStateRoundtripRoles"].as_array().is_none_or(|a|!a.iter().any(|r|r["actualChangedExampleCount"].as_u64().unwrap_or(0)>0))||discovery["candidateEventDiscriminators"].as_array().is_none_or(Vec::is_empty){return Ok(None);}
 let fit=examples(objective)?;let mut task=q.clone();for k in ["independentEvaluationDocument","independentEffectWorkflowDocument","reviewedServiceContractDocument"]{task.as_object_mut().unwrap().remove(k);}
 // No independently authored labels enter search. The observations below
 // retain their original source ranges, and fitted invariant hypotheses are
 // never substituted for missing behavior.
 let model=json!({"fitEvidence":{"actualOriginalTransitionExamples":fit.iter().map(|e|json!({"input":e.input,"output":e.output,"sourceSpan":[e.span.0,e.span.1]})).collect::<Vec<_>>(),"inferredInteractionContract":discovery,"independentOriginalEvidence":false},"falsificationCases":[]});
 let mut candidate=super::super::repository_system_invention::run_with_fit(&task,fit.clone(),Some(&model),cancel)?;
 if !candidate["program"].is_object(){candidate["originalInteractionContractDiscovery"]=discovery.clone();return Ok(Some(candidate));}
 if let Some(doc)=q.get("independentEvaluationDocument").filter(|d|!d.is_null()){
  let (r,text,pin)=super::super::source_effect_architecture::exact_document(doc)?;
  if r==q["sourceRoot"]||pin==hash(objective)||q["reviewedSourceRepositories"].as_array().into_iter().flatten().any(|v|v["sourceRoot"]==r){return Err("E_PROVENANCE: independent original interaction observations must be distinct".into());}
  let held=examples(&text)?;let mut b=Budget::new(q)?;let mut actual=vec![];let mut all=true;
  for e in held{if fit.iter().any(|f|f.input==e.input){return Err("E_PROVENANCE: independent original interaction input repeats fit".into());}
   let r=b.run(&candidate["program"],&e.input,cancel)?;let matched=r["output"]==e.output;all&=matched;
   let module=if candidate["synthesizedSourceModuleGraph"]["moduleReassembledNativeProgram"].is_object(){let m=b.run(&candidate["synthesizedSourceModuleGraph"]["moduleReassembledNativeProgram"],&e.input,cancel)?;let equal=m["output"]==e.output;all&=equal;json!({"actual":m["output"],"matched":equal,"receipt":m["receipt"]})}else{Value::Null};
   let ui=super::super::repository_system_invention::replay_synthesized_ui_action(&candidate["synthesizedInteractionNavigation"],&e.input,&e.output,&mut b,cancel)?;
   actual.push(json!({"actual":r["output"],"expected":e.output,"matched":matched,"originalIndependentSourceSpan":[e.span.0,e.span.1],"receipt":r["receipt"],"actualIndependentReassembledModuleReplay":module,"actualIndependentSynthesizedUiActionAdapterReplay":ui}));}
  candidate["independentFrozenInteractionReplay"]=json!({"originalSourceRoot":r,"originalSourceSha256":pin,"actualObservations":actual,"allMatched":all,"receipt":b.receipt()});
  candidate["actualIndependentNativeInteractionBehaviorEstablished"]=json!(all&&actual.len()>=2);
  if candidate["synthesizedInteractionNavigation"].is_object(){let ok=actual.len()>=2&&actual.iter().all(|r|r["actualIndependentSynthesizedUiActionAdapterReplay"]["matched"]==true);candidate["actualIndependentSynthesizedUiAdapterBehaviorEstablished"]=json!(ok);if !ok{if let Some(files)=candidate["generatedFiles"].as_array_mut(){files.retain(|f|!f["path"].as_str().is_some_and(|p|p.starts_with("interaction_ui/")));}candidate["actualInteractionUiSourceGenerated"]=json!(false);}}
  if !all{candidate["generatedFiles"]=json!([]);candidate["state"]=json!("native-frozen-interaction-candidate-failed-independent-original-evaluation");}
 }
 candidate["originalInteractionContractDiscovery"]=discovery.clone();candidate["actualExternalEffectsEstablished"]=json!(false);candidate["actualWholeOriginalObjectiveFulfillmentEstablished"]=json!(false);Ok(Some(candidate))
}
