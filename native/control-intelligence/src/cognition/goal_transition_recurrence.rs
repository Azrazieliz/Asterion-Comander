//! Reuse a genuinely acquired local transition on a novel, exact original
//! ordered collection by making distinct native stage instances. This is a
//! bounded, reviewable goal graph over the original retained executable,
//! not a task-specific response, learned fold claim, or copied old inputs.
use super::*;

struct Operand{role:String,value:Value,proof:Value}
fn operand_proof(e:&Evidence)->Value{json!({"kind":"exact-observed-source-field","source":ev_ref(e)})}
fn explicit_proof(key:&str,value:&Value)->Value{json!({"kind":"explicit-owner-input","inputKey":key,"valueSha256":sha(&value.to_string())})}
/// Source role aliases here are structural candidates only. Exact names or
/// a named collection/initial-state role whose actual words include the
/// transition role may be reviewed; never choose between equally plausible
/// original sources or infer elements from values alone.
fn role_related(a:&str,b:&str)->bool{
 if named_role(a,b){return true;}
 let normalize=|s:&str|terms(&leaf(s)).into_iter().map(|w|if w.len()>3&&w.ends_with('s'){w[..w.len()-1].to_owned()}else{w}).collect::<BTreeSet<_>>();
 let x=normalize(a);let y=normalize(b);!y.is_empty()&&y.is_subset(&x)
}
fn operands(evidence:&[Evidence],inputs:&Value,path:&str,shape:&Value,sequence:bool)->Vec<Operand>{
 let accepted=|v:&Value|if sequence{v.as_array().is_some_and(|a|(1..=16).contains(&a.len())&&a.iter().all(|e|accepts(e,shape,0)))}else{accepts(v,shape,0)};
 let mut out=Vec::new();
 for e in evidence{
  let role=e.root_array_role.as_deref().unwrap_or(&e.path);
  if role_related(role,path)&&accepted(&e.value){out.push(Operand{role:leaf(role),value:e.value.clone(),proof:operand_proof(e)});}
 }
 for(k,v)in inputs.as_object().into_iter().flatten(){if role_related(k,path)&&accepted(v){
  // When the exact explicit value corroborates a single selected original
  // source observation, retain the original source witness, not a second
  // competing producer.
  if out.len()==1&&out[0].value==*v&&named_role(&out[0].role,k){continue;}
  out.push(Operand{role:k.clone(),value:v.clone(),proof:explicit_proof(k,v)});
 }}
 out
}
fn binding(node:&str,path:&str,o:&Operand)->Value{
 let mut b=o.proof.clone();b["node"]=json!(node);b["inputPath"]=json!(path);b
}
fn sequence_binding(node:&str,path:&str,o:&Operand,index:usize,role:&str,value:&Value)->Value{
 json!({"node":node,"inputPath":path,"kind":"exact-original-sequence-derived-input","sequenceOperand":o.proof,
   "originalSequenceCount":o.value.as_array().map(Vec::len).unwrap_or(0),"originalElementIndex":index,"derivation":role,
   "valueSha256":sha(&value.to_string()),"historicalValuesReused":false,"externalEffectsAuthorized":false})
}
fn lexical_role_witness(objective:&str,role:&str)->bool{
 let words=terms(objective.split(" with {").next().unwrap_or(objective));
 let r=terms(role);!r.is_empty()&&r.is_subset(&words)
}
pub(super) fn propose(q:&Value,caps:&[Capability],evidence:&[Evidence],inputs:&Value,ordinary:&Value,c:&AtomicBool)->R<Option<Value>>{
 let objective=st(q,"objective")?;
 let analysis=&q["nativeObjectiveAnalysis"];let contract=&analysis["sourceObligationContract"];
 if !contract.is_object(){return Ok(None);}
 let mut choices=Vec::new();
 for cap in caps{
  stop(c)?;if !cap.id.starts_with("project:")&&!cap.id.starts_with("transient-study:"){continue;}
  let capsule=&q["skills"][cap.id.as_str()];let proof=&capsule["body"]["originalObservedTransitionInterface"];
  if proof["body"]["actualIndependentOriginalTransitionsPassed"]!=true||proof["body"]["freshDestinationSequenceOutcomeEstablished"]!=false{continue;}
  let roles=&proof["body"]["roles"];let state_path=st(roles,"stateInputPath")?;let output_path=st(roles,"stateOutputPath")?;let element_path=st(roles,"orderedElementInputPath")?;
  // The actual original objective must specifically identify the desired
  // output of this retained transition. Type-compatible arrays alone have
  // no authority to imply iteration. Current sequence interpretation will
  // be shown as a concrete review, never a hidden automatic recurrence.
  let Some((score,_,port,witness))=target_scores(objective,std::slice::from_ref(cap),analysis).into_iter().find(|(_,_,p,w)|p.path==output_path&&w["literalOutputRoleEstablished"]==true&&w["matchedIntentTerms"].as_array().is_some_and(|a|!a.is_empty()))else{continue;};
  let arrays=operands(evidence,inputs,element_path,&roles["orderedElementInputShape"],true);
  let [sequence]=arrays.as_slice()else{continue;};
  if !lexical_role_witness(objective,&sequence.role)&&!sequence.proof["inputKey"].is_string(){continue;}
  let initial=operands(evidence,inputs,state_path,&roles["stateInputShape"],false);let [initial]=initial.as_slice()else{continue;};
  if initial.proof==sequence.proof{continue;}
  let context_path=roles["unchangedContextInputPath"].as_str();
  let context=if let Some(path)=context_path{
    let Some(p)=cap.input_records.iter().chain(&cap.inputs).find(|p|p.path==path)else{continue;};
    let contexts=operands(evidence,inputs,path,&p.shape,false);let [one]=contexts.as_slice()else{continue;};Some(Operand{role:one.role.clone(),value:one.value.clone(),proof:one.proof.clone()})
  }else{None};
  let events=sequence.value.as_array().unwrap();
  let extent=capsule.to_string().len().saturating_mul(events.len());if extent as u64>q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20)/8{continue;}
  let mut nodes=Vec::new();let mut links=Vec::new();let mut bindings=Vec::new();let mut node_ids=Vec::new();
  for(i,event)in events.iter().enumerate(){
   stop(c)?;let node=format!("transition-step-{}",i+1);let mut data=json!({});
   if i==0{set_path(&mut data,state_path,initial.value.clone())?;bindings.push(binding(&node,state_path,initial));}
   else{links.push(json!({"fromNode":node_ids[i-1],"fromPath":output_path,"toNode":node,"toPath":state_path}));}
   set_path(&mut data,element_path,event.clone())?;bindings.push(sequence_binding(&node,element_path,sequence,i,"ordered-element",event));
   if let Some(path)=roles["sequenceIndexInputPath"].as_str(){let index=json!(i);set_path(&mut data,path,index.clone())?;bindings.push(sequence_binding(&node,path,sequence,i,"zero-based-original-position",&index));}
   if let Some(path)=roles["precedingSequenceInputPath"].as_str(){let prefix=json!(events[..i]);set_path(&mut data,path,prefix.clone())?;bindings.push(sequence_binding(&node,path,sequence,i,"original-preceding-prefix",&prefix));}
   if let (Some(path),Some(ctx))=(context_path,&context){set_path(&mut data,path,ctx.value.clone())?;bindings.push(binding(&node,path,ctx));}
   nodes.push(json!({"id":node,"capabilityId":cap.id,"capabilityDigest":cap.digest,"kind":"native","inputs":data}));node_ids.push(node);
  }
  let mut witness=witness;let mut terms_from_source=witness["matchedIntentTerms"].as_array().cloned().unwrap_or_default();
  for term in terms(&sequence.role){if terms(objective).contains(&term)&&!terms_from_source.contains(&json!(term)){terms_from_source.push(json!(term));}}
  witness["matchedIntentTerms"]=json!(terms_from_source);
  witness["actualOrderedSourceSequenceRole"]=json!(sequence.role);witness["sourceRecurrenceInterpretationRequiresConfirmation"]=json!(true);
  let target=json!({"node":node_ids.last().unwrap(),"capabilityId":cap.id,"outputPath":output_path,"shape":port.shape,"selectionWitness":witness});
  let mut trace=source_trace(contract,&target,&bindings,&links);
  // A structurally attached total quantifier is represented only when every
  // actual original item is included, once and in source order. Unrelated
  // quantities, negative scope and ordinal constraints remain unresolved.
  for modifier in contract["sourceModifierSignals"].as_array().into_iter().flatten(){
   let token=&modifier["token"];let head=token["predictedParent"].as_u64();
   if modifier["quantitySignal"]==true&&modifier["negativePolaritySignal"]!=true&&token["observedStructuralTag"].as_str().is_some_and(|s|s.contains("PronType=Tot"))&&
      contract["sourceTokens"].as_array().into_iter().flatten().find(|t|t["tokenId"].as_u64()==head).and_then(|t|t["originalText"].as_str()).is_some_and(|text|role_related(text,&sequence.role)){
    if !trace.iter().any(|r|r["originalSpan"]==token["originalSpan"]){trace.push(json!({"originalSpan":token["originalSpan"],"originalText":token["originalText"],"basis":"all actual original selected sequence elements represented once in original order"}));}
   }
  }
  let review=super::super::objective_audit::review_contract(&json!({"originalObjective":objective,"originalSha256":sha(objective),"candidateOriginalObjective":objective,"candidateTrace":trace,"producerClaimsObjectiveComplete":false}),contract,c)?;
  let mut body=ordinary.clone();
  body["status"]=json!("review-source-derived-workflow");body["selectedGoal"]=target;body["nodes"]=json!(nodes);body["links"]=json!(links);
  body["inputBindings"]=json!(bindings);body["missingEvidence"]=json!([]);body["missingCompetence"]=Value::Null;
  body["dependencySelectionWitnesses"]=json!([{"basis":"actual independently assessed local transition role topology and exact current ordered source items; recurrence meaning remains reviewable",
    "capabilityDigest":cap.digest,"transitionInterfaceDigest":proof["digest"],"actualTypedStateRoundtripEstablished":true,"historicalValuesReused":false,"externalEffectsAuthorized":false}]);
  body["originalSourceTrace"]=json!(trace);body["independentOriginalObjectiveCoverageReview"]=review;
  body["evaluationPlan"]=json!([{"obligation":"execute-ordered-original-source-items-and-check-every-state-transition","actualOriginalItemCount":events.len(),"requestedOutputPath":output_path,"passEstablished":false},
    {"obligation":"independent-original-objective-evaluation","expectedAnswerInvented":false,"passEstablished":false}]);
  body["originalObservedTransitionRecurrence"]=json!({"schema":"asterion.control.original-source-transition-recurrence-proposal/1","capabilityId":cap.id,"capabilityDigest":cap.digest,
    "transitionInterfaceDigest":proof["digest"],"sequenceOperand":sequence.proof,"initialStateOperand":initial.proof,"contextOperand":context.as_ref().map(|x|&x.proof),
    "originalSequenceRole":sequence.role,"originalSequenceCount":events.len(),"orderedInstanceNodeIds":node_ids,"requiresExactMeaningConfirmation":true,
    "actualCurrentSourceOrderPreserved":true,"newSequenceBehaviorIndependentlyQualified":false,"historicalValuesReused":false,"externalEffectsAuthorized":false});
  choices.push((score,body));
 }
 choices.sort_by(|a,b|b.0.cmp(&a.0));
 if choices.len()!=1{return Ok(None);}Ok(choices.pop().map(|(_,b)|b))
}
/// Exact current source parent array or explicit input revalidation. A
/// recurrence-derived index/prefix is always recomputed from that array,
/// never trusted as static historical input or forged observed source data.
fn reopen_operand(q:&Value,explicit:&Value,proof:&Value)->R<Value>{
 let (value,expected)=match proof["kind"].as_str(){
  Some("explicit-owner-input")=>(explicit.get(st(proof,"inputKey")?).ok_or("E_SCOPE: original ordered explicit input absent")?.clone(),st(proof,"valueSha256")?),
  Some("exact-observed-source-field")=>{
   let e=&proof["source"];let row=q["sourceObservations"].as_array().into_iter().flatten().find(|r|r["sourceId"]==e["sourceId"]&&r["sourceSha256"]==e["sourceSha256"]&&r["sourceScopeDigest"]==e["sourceScopeDigest"]&&r["sourceKind"]==e["sourceKind"]&&r["originalSourceSelected"]==true&&r["externalEffectsAuthorized"]==false).ok_or("E_SCOPE: original recurrence source no longer selected")?;
   let raw=st(row,"sourceJson")?;let source_pins=|r:&Value|r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
   if sha(raw)!=st(e,"sourceSha256")?||source_pins(row)!=source_pins(e){return Err("E_INTEGRITY: original recurrence source bytes or upstream pins changed".into());}
   let ptr=e["originalPointer"].as_str().ok_or("E_TYPE: exact original recurrence source pointer")?;
   if row.get("selectedPointers").is_some_and(|p|!p.as_array().is_some_and(|a|a.iter().filter_map(Value::as_str).any(|s|ptr==s||ptr.strip_prefix(s).is_some_and(|tail|tail.starts_with('/'))))){return Err("E_SCOPE: original recurrence source scope narrowed".into());}
   let doc:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: original recurrence source body")?;
   if ptr.is_empty(){
    let role=st(e,"exactRootArrayRole")?;
    let explicit=e["actualExplicitlySelectedWholeOriginalRoot"]==true&&row["selectedPointers"].as_array().is_some_and(|v|v.iter().any(|p|p.as_str()==Some("")));
    let legacy=e["actualExplicitlySelectedWholeOriginalRoot"]!=true&&row.get("selectedPointers").is_none();
    if !doc.is_array()||!(explicit||legacy)||q["sourceScopes"].as_array().into_iter().flatten().filter(|s|s["sourceId"]==e["sourceId"]&&s["scopeDigest"]==e["sourceScopeDigest"]&&s["sourceKind"]==e["sourceKind"]&&s["name"]==role&&s["ownerSelected"]==true&&s["externalEffectsAuthorized"]==false).count()!=1{return Err("E_SCOPE: original recurrence root collection role changed".into());}
   }
   (doc.pointer(ptr).ok_or("E_SCOPE: original recurrence source field missing")?.clone(),st(e,"observedValueSha256")?)
  },_=>return Err("E_SCOPE: unreviewed recurrence source operand".into())
 };
 if sha(&value.to_string())!=expected{return Err("E_INTEGRITY: original recurrence input value changed".into());}Ok(value)
}
pub(in crate::cognition) fn validate_plan(q:&Value,draft:&Value,graph:&Value,explicit:&Value)->R<()>{
 let p=&draft["body"]["originalObservedTransitionRecurrence"];
 if p.is_null(){if draft["body"]["inputBindings"].as_array().into_iter().flatten().any(|r|r["kind"]=="exact-original-sequence-derived-input"){return Err("E_SCOPE: sequence-derived inputs require exact recurrence proposal".into());}return Ok(());}
 if p["schema"]!="asterion.control.original-source-transition-recurrence-proposal/1"||p["requiresExactMeaningConfirmation"]!=true||p["externalEffectsAuthorized"]!=false||p["historicalValuesReused"]!=false{return Err("E_INTEGRITY: original recurrence proposal changed".into());}
 let source=reopen_operand(q,explicit,&p["sequenceOperand"])?;
 let events=source.as_array().filter(|a|(1..=16).contains(&a.len())).ok_or("E_SCOPE: bounded original ordered transition source")?;
 let initial=reopen_operand(q,explicit,&p["initialStateOperand"])?;
 let ctx=if p["contextOperand"].is_null(){None}else{Some(reopen_operand(q,explicit,&p["contextOperand"])?)};
 let ns=graph["nodes"].as_array().ok_or("E_INTEGRITY: original recurrence graph nodes")?;
 let ids=p["orderedInstanceNodeIds"].as_array().ok_or("E_INTEGRITY: ordered recurrence instance identities")?;
 if ns.len()!=events.len()||ids.len()!=events.len()||p["originalSequenceCount"]!=events.len(){return Err("E_INTEGRITY: original recurrence item extent changed".into());}
 let cap=&ns[0]["capsule"];let interface=&cap["body"]["originalObservedTransitionInterface"];let roles=&interface["body"]["roles"];
 if cap["digest"]!=p["capabilityDigest"]||interface["digest"]!=p["transitionInterfaceDigest"]||interface["body"]["actualIndependentOriginalTransitionsPassed"]!=true{return Err("E_SCOPE: original independently assessed transition capsule changed".into());}
 let state=st(roles,"stateInputPath")?;let output=st(roles,"stateOutputPath")?;let element=st(roles,"orderedElementInputPath")?;
 let mut links=Vec::new();let mut count=0usize;
 let proofs=draft["body"]["inputBindings"].as_array().ok_or("E_INTEGRITY: original recurrence input bindings")?;
 for(i,n)in ns.iter().enumerate(){
  let node=st(n,"id")?;if n["id"]!=ids[i]||n["capsule"]["digest"]!=cap["digest"]||n["kind"]!="native"{return Err("E_INTEGRITY: ordered recurrence native mechanism changed".into());}
  if i==0{if n["inputs"].pointer(state)!=Some(&initial){return Err("E_INTEGRITY: original recurrence initial state changed".into());}
   let mut expected=p["initialStateOperand"].clone();expected["node"]=json!(node);expected["inputPath"]=json!(state);
   if proofs.iter().filter(|b|*b==&expected).count()!=1{return Err("E_INTEGRITY: original recurrence initial state witness changed".into());}
  }
  else{if n["inputs"].pointer(state).is_some(){return Err("E_SCOPE: recurrent state cannot be supplied instead of actual prior output".into());}links.push(json!({"fromNode":ids[i-1],"fromPath":output,"toNode":node,"toPath":state}));}
  let mut derived=vec![(element,"ordered-element",events[i].clone())];
  if let Some(path)=roles["sequenceIndexInputPath"].as_str(){derived.push((path,"zero-based-original-position",json!(i)));}
  if let Some(path)=roles["precedingSequenceInputPath"].as_str(){derived.push((path,"original-preceding-prefix",json!(events[..i])));}
  for(path,kind,value)in derived{
   if n["inputs"].pointer(path)!=Some(&value){return Err("E_INTEGRITY: original recurrence derived input changed".into());}
   let matches=proofs.iter().filter(|b|b["node"]==node&&b["inputPath"]==path&&b["kind"]=="exact-original-sequence-derived-input"&&b["sequenceOperand"]==p["sequenceOperand"]&&b["originalSequenceCount"]==events.len()&&b["originalElementIndex"]==i&&b["derivation"]==kind&&b["valueSha256"].as_str()==Some(sha(&value.to_string()).as_str())&&b["externalEffectsAuthorized"]==false&&b["historicalValuesReused"]==false).count();
   if matches!=1{return Err("E_INTEGRITY: original recurrence derived input witness changed".into());}count+=1;
  }
  if let Some(path)=roles["unchangedContextInputPath"].as_str(){
   if n["inputs"].pointer(path)!=ctx.as_ref(){return Err("E_INTEGRITY: original recurrence context input changed".into());}
   let mut expected=p["contextOperand"].clone();expected["node"]=json!(node);expected["inputPath"]=json!(path);
   if proofs.iter().filter(|b|*b==&expected).count()!=1{return Err("E_INTEGRITY: original recurrence context witness changed".into());}
  }
 }
 if graph["links"]!=json!(links)||proofs.iter().filter(|b|b["kind"]=="exact-original-sequence-derived-input").count()!=count||
    draft["body"]["selectedGoal"]["node"]!=*ids.last().unwrap()||draft["body"]["selectedGoal"]["outputPath"]!=output{return Err("E_INTEGRITY: original ordered recurrence boundary changed".into());}
 Ok(())
}
