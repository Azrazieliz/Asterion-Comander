//! Reify an independently derived state-transition architecture within the
//! original repository's real operation interfaces. A transition returns an
//! explicit outcome; it never creates a second state owner, invents a journal,
//! silently commits a result, or obtains authority to perform effects.
use super::*;

fn state_ids(graph:&Value,objective:&str,span:&Value)->Option<(BTreeSet<u64>,usize,usize)>{
 let a=usize::try_from(span[0].as_u64()?).ok()?;let z=usize::try_from(span[1].as_u64()?).ok()?;
 if a>=z||objective.get(a..z)?.trim().is_empty(){return None;}
 let mut ids=BTreeSet::new();
 for r in rows(&graph["body"],"originalRequirementNodes"){
  let Some((x,y))=r["predicateSpan"][0].as_u64().zip(r["predicateSpan"][1].as_u64())else{continue;};
  if x<z as u64&&y>a as u64{
   if r["negativeDirectiveSignal"]==true||x<a as u64||y>z as u64{return None;}
   ids.insert(r["sourceClauseId"].as_u64()?);
  }
 }
 if ids.is_empty(){return None;}Some((ids,a,z))
}
fn object(fields:BTreeMap<String,Value>)->Value{json!({"kind":"record","fields":fields,"additional":false})}
pub(super) fn components(route:&Value,graph:&Value,objective:&str,b:&mut Budget,c:&AtomicBool)->R<(Vec<Mechanism>,Value)>{
 let r=&route["result"];let architecture=&r["actualOriginalMultiStateContractArchitecture"];
 if architecture["schema"]!="asterion.control.original-state-contract-transaction-architecture/1"||architecture["originalObjectiveSha256"]!=hash(objective)||r["originalRequirementGraphDigest"]!=graph["digest"]||r["actualOriginalSourceOnlyStatefulProjectConstructed"]!=true||r["actualNativeStateTransitionProgram"]!=r["program"]||architecture["actualOriginalAtomicTransactionGraphConstructed"]!=true||architecture["actualOriginalUnmodifiedStateSlotsPreservedByProjection"]!=true{return Ok((vec![],Value::Null));}
 let Some(slots)=architecture["actualOriginalStateSlots"].as_object()else{return Ok((vec![],Value::Null));};let app=&architecture["actualOriginalTypedStateShape"];
 if app!=&object(slots.iter().map(|(k,v)|(k.clone(),v.clone())).collect())||!required_shape(app){return Ok((vec![],Value::Null));}
 let assessment=&architecture["actualOriginalIndependentEvaluationObligations"];
 if assessment["originalObjectiveSha256"]!=hash(objective)||assessment["originalRequirementGraphDigest"]!=graph["digest"]||assessment["expectedBehaviorLabelsSuppliedByCandidate"]!=false{return Ok((vec![],Value::Null));}
 let p=&r["actualNativeStateTransitionProgram"];if p["schema"]!="asterion.program/1"||p["numericPolicy"]!="strict-reference-v1"||analysis::pure_closed(p).is_err(){return Ok((vec![],Value::Null));}
 let mut out=vec![];let mut seen=BTreeSet::new();let mut pending=Value::Null;let mut resident=0u64;
 for stage in rows(architecture,"actualOriginalOperationComponents"){
  stop(c)?;if let Err(e)=b.spend(1,1){pending=json!({"actualOriginalStateTransitionAttachmentResourceRenewal":e,"actualEarlierOperationSourcesRetained":true});break;}
  let(Some(name),Some(entry))=(stage["actualOriginalCommandIdentity"].as_str(),stage["actualExecutionModule"].as_str())else{continue;};
  if !seen.insert(name){continue;}
  let Some((ids,a,z))=state_ids(graph,objective,&stage["originalSpan"])else{continue;};
  let Some(program)=component(p,entry)else{continue;};let args=&stage["actualTypedArgumentShape"];let result=&architecture["actualOriginalCommandResultInterfaces"][name];
  if architecture["actualOriginalCommandInterfaces"][name]!=*args||!required_shape(args)||!required_shape(result){continue;}
  let (Some(reads),Some(writes))=(stage["actualStateInputBindings"].as_object(),stage["actualStateOutputBindings"].as_object())else{continue;};
  if reads.values().any(|slot|slot.as_str().is_none_or(|s|!slots.contains_key(s)))||writes.iter().any(|(slot,output)|slots.get(slot).is_none_or(|shape|output.as_str().and_then(|n|result["fields"].get(n)).is_none_or(|t|!control_source_compiler::value_projection::implies(t,shape).unwrap_or(false)))){continue;}
  let assessments=rows(assessment,"actualOriginalOperationObligations").iter().filter(|o|o["originalOperation"]==name&&o["originalRequirementSpan"]==stage["originalSpan"]&&o["originalSourceText"]==&objective[a..z]&&o["originalStateRolesRead"]==stage["actualStateInputBindings"]&&o["originalStateRolesWritten"]==stage["actualStateOutputBindings"]).collect::<Vec<_>>();
  let [original]=assessments.as_slice()else{continue;};
  let input=object(BTreeMap::from([("data".into(),app.clone()),("arguments".into(),args.clone())]));
  let output=object(BTreeMap::from([("status".into(),json!({"kind":"string"})),("data".into(),app.clone()),("result".into(),json!({"kind":"union","options":[result,{"kind":"null"}]}))]));
  if !required_shape(&input)||!required_shape(&output){continue;}
  let mechanism=Mechanism{ids,program,input,output,lineage:json!({"actualOriginalRoute":route["route"],"actualOriginalStateTransitionAttachment":true,"actualOriginalOperationSourceSpan":[a,z],"actualOriginalOperationSource":&objective[a..z],"actualOriginalStateArchitectureSourceDigest":hash(&architecture.to_string()),"actualOriginalStateOperation":stage,"actualOriginalIndependentOperationAssessment":original,"actualOriginalCrossOperationAssessment":rows(assessment,"actualOriginalCrossOperationHistoryObligations"),"actualOriginalCrossStateInvariantAssessment":rows(assessment,"actualOriginalCrossStateInvariantObligations"),"actualOriginalInfrastructureObligationsUnresolved":assessment["actualDerivedInfrastructureObligations"],"actualWholeOriginalStateDispatcherSha256":hash(&p.to_string()),"actualOriginalStateOwnerOrJournalNotInvented":true})};
  resident=resident.saturating_add([&mechanism.program,&mechanism.input,&mechanism.output,&mechanism.lineage].into_iter().map(|x|x.to_string().len() as u64).sum::<u64>().saturating_mul(4));
  if resident>b.memory_limit()/3{pending=json!({"actualOriginalStateTransitionAttachmentResourceRenewal":"E_RESOURCE: exact operation closure and original state assessment retention","actualEarlierOperationSourcesRetained":true});break;}out.push(mechanism);
 }Ok((out,pending))
}

/// Source caller observations identify the actual outcome envelope consumed.
/// An annotation of generic dict is insufficient to infer that a caller
/// expects state and status, rather than only the business result.
pub(super) fn source_consumer_fields(u:&Unit,caller:&Value,node:&Value)->Vec<Value>{
 let Some(call_span)=span(node,u.source)else{return vec![];};let body=rows(caller,"body");let mut name=None;let mut assignment_end=None;let mut result=vec![];
 // Only a dominating straight-line binding is evidence for later result
 // accesses. Nested lexical scopes and branch-local aliases are not merged.
 for n in body{
  if !matches!(k(n),"Assign"|"AnnAssign")||span(&n["value"],u.source)!=Some(call_span){continue;}
  let targets:Vec<&Value>=if k(n)=="Assign"{rows(n,"targets").iter().collect()}else{vec![&n["target"]]};
  if let [target]=targets.as_slice(){if k(target)=="Name"{name=target["id"].as_str().map(str::to_owned);assignment_end=span(n,u.source).map(|(_,z)|z);}}
 }
 if name.as_ref().is_some_and(|name|{let mut writes=0usize;walk(&caller["body"],&mut |n|{if k(n)=="Name"&&n["id"]==*name&&matches!(k(&n["ctx"]),"Store"|"Del"){writes=writes.saturating_add(1);}});writes!=1}){name=None;}
 fn lexical(v:&Value,f:&mut impl FnMut(&Value)){if matches!(k(v),"FunctionDef"|"AsyncFunctionDef"|"ClassDef"|"Lambda"|"ListComp"|"SetComp"|"DictComp"|"GeneratorExp"){return;}f(v);match v{Value::Object(o)=>for x in o.values(){lexical(x,f)},Value::Array(a)=>for x in a{lexical(x,f)},_=>{}}}
 lexical(&caller["body"],&mut |n|{
  if k(n)!="Subscript"||k(&n["ctx"])!="Load"||k(&n["slice"])!="Constant"{return;}
  let Some(field)=n["slice"]["value"].as_str()else{return;};let Some((a,z))=span(n,u.source)else{return;};
  let base=&n["value"];let direct=span(base,u.source)==Some(call_span);
  let named=k(base)=="Name"&&base["id"].as_str().is_some_and(|id|name.as_deref()==Some(id))&&assignment_end.is_some_and(|end|a>=end);
  if direct||named{result.push(json!({"field":field,"actualOriginalConsumerSourceSpan":[a,z],"actualOriginalConsumerSource":&u.source[a..z],"actualOriginalCallSpan":call_span,"actualSingleAssignmentResultBinding":named}));}
 });
 result
}
pub(super) fn envelope_supported(m:&Mechanism,calls:&[Call])->bool{
 if m.lineage["actualOriginalStateTransitionAttachment"]!=true{return true;}
 // Both control decision and replacement state must be observed in the
 // original interface. We cannot insert an unobserved write or pretend that
 // a newly returned state would be used by old callers.
 let fields=calls.iter().flat_map(|call|rows(&call.evidence,"actualOriginalConsumerResultFieldPaths")).filter_map(|r|r["field"].as_str()).collect::<BTreeSet<_>>();
 fields.contains("status")&&fields.contains("data")&&fields.iter().all(|n|m.output["fields"].get(*n).is_some())
}

fn formal_shape(shape:&Value,formals:&BTreeSet<String>,bindings:&mut BTreeMap<String,Value>,paths:&mut BTreeMap<String,Vec<String>>,path:&mut Vec<String>)->Option<String>{
 if let Some(name)=path.last().filter(|name|formals.contains(*name)){
  if bindings.insert(name.clone(),shape.clone()).is_some(){return None;}paths.insert(name.clone(),path.clone());return Some(name.clone());
 }
 if shape["kind"]!="record"||shape["additional"]!=false{return None;}
 let fields=shape["fields"].as_object()?;let mut result=vec![];
 for(name,field)in fields{
  if source_projection::record_field_optional(shape,name){return None;}path.push(name.clone());let value=formal_shape(field,formals,bindings,paths,path)?;path.pop();result.push(format!("{}: {value}",py_string(name)));
 }
 Some(format!("{{{}}}",result.join(", ")))
}
/// Build original interdependent input structures from actual named
/// formals rather than requiring users to restructure their original API to
/// match the internal native record representation. All fields are consumed
/// once; no mandatory state or argument is manufactured.
pub(super) fn nested_existing_abi(f:&Value,m:&Mechanism,calls:&[Call])->Option<Abi>{
 let formals=["posonlyargs","args","kwonlyargs"].iter().flat_map(|key|rows(&f["args"],key).iter()).map(|r|r["arg"].as_str().map(str::to_owned)).collect::<Option<BTreeSet<_>>>()?;
 if formals.is_empty()||!formals.iter().all(|n|ident(n)){return None;}
 let mut fields=BTreeMap::new();let mut paths=BTreeMap::new();let input=formal_shape(&m.input,&formals,&mut fields,&mut paths,&mut vec![])?;
 if fields.keys().cloned().collect::<BTreeSet<_>>()!=formals||paths.values().all(|p|p.len()==1){return None;}
 let mut flattened=m.clone();flattened.input=object(fields);let mut abi=existing_abi(f,&flattened,calls)?;
 abi.input=input;abi.proof["actualOriginalNestedFormalRolePaths"]=json!(paths);abi.proof["actualOriginalNestedInputShape"]=m.input.clone();abi.proof["actualOriginalProjectionPreservesEveryRequiredRole"]=json!(true);Some(abi)
}

/// A missing declaration may use a flattened interface only when every
/// formal role is independently named by every original call site.
pub(super) fn nested_missing_abis(m:&Mechanism,calls:&[Call],b:&mut Budget,c:&AtomicBool)->R<(Vec<Abi>,bool)>{
 let called=|call:&Call|->Option<BTreeSet<String>>{
  let names=call.args.iter().map(|(n,_)|n.clone()).collect::<Option<Vec<_>>>()?;
  let roles=names.into_iter().chain(call.keywords.keys().cloned()).collect::<BTreeSet<_>>();
  (roles.len()==call.args.len()+call.keywords.len()&&roles.iter().all(|n|ident(n))).then_some(roles)
 };
 let Some(formals)=calls.first().and_then(called)else{return Ok((vec![],true));};
 if formals.is_empty()||calls.iter().any(|call|called(call).as_ref()!=Some(&formals)){return Ok((vec![],true));}
 let mut fields=BTreeMap::new();let mut paths=BTreeMap::new();let Some(input)=formal_shape(&m.input,&formals,&mut fields,&mut paths,&mut vec![])else{return Ok((vec![],true));};
 if fields.keys().cloned().collect::<BTreeSet<_>>()!=formals||paths.values().all(|p|p.len()==1){return Ok((vec![],true));}
 let mut flattened=m.clone();flattened.input=object(fields);let (mut abis,exhaustive)=missing_abis(&flattened,calls,b,c)?;
 // All original observed source arguments supplied distinct exact names.
 // Only flattened ABI alternatives carrying those names preserve this proof.
 abis.retain(|a|a.proof["actualDerivedMissingOriginalFormalRoles"].is_object());
 for abi in &mut abis{abi.input=input.clone();abi.proof["actualOriginalNestedFormalRolePaths"]=json!(paths);abi.proof["actualOriginalNestedInputShape"]=m.input.clone();abi.proof["actualOriginalProjectionPreservesEveryRequiredRole"]=json!(true);}
 Ok((abis,exhaustive))
}

/// A source-derived state graph carries interoperation history assessment,
/// not just successful isolated calls. Retain the graph's actual independent
/// pre/post source obligations and exact operation preimages for future
/// separately reviewed execution. A missing operation remains unresolved.
pub(super) fn assessment(drafts:&[Draft])->Value{
 let mut groups=BTreeMap::<String,Vec<&Draft>>::new();
 for d in drafts{let l=&d.proof["actualMechanism"]["actualOriginalSourceMechanismLineage"];if l["actualOriginalStateTransitionAttachment"]==true{if let Some(pin)=l["actualOriginalStateArchitectureSourceDigest"].as_str(){groups.entry(pin.into()).or_default().push(d);}}}
 let mut output=vec![];
 for(pin,ds)in groups{
  let first=&ds[0].proof["actualMechanism"]["actualOriginalSourceMechanismLineage"];
  let selected=ds.iter().filter_map(|d|d.proof["actualMechanism"]["actualOriginalSourceMechanismLineage"]["actualOriginalStateOperation"]["actualOriginalCommandIdentity"].as_str().map(|n|(n,d))).collect::<BTreeMap<_,_>>();
  let mut chains=vec![];for edge in rows(first,"actualOriginalCrossOperationAssessment"){
   let (Some(a),Some(z))=(edge["actualOriginalProducerOperation"].as_str(),edge["actualOriginalConsumerOperation"].as_str())else{continue;};let owners=selected.get(a).zip(selected.get(z));
   chains.push(json!({"actualOriginalSourceHistoryObligation":edge,"actualOriginalProducerSource":owners.map(|(x,_)|&x.proof["actualOriginalTarget"]),"actualOriginalConsumerSource":owners.map(|(_,x)|&x.proof["actualOriginalTarget"]),"actualBothOriginalOperationSourcesProposed":owners.is_some(),"actualOriginalRepositoryStateOwnerCommitBehaviorRequiresIndependentInspection":true,"actualExpectedHistoryValuesNotInventedByCandidate":true}));
  }
  output.push(json!({"actualOriginalStateArchitectureSourceDigest":pin,"actualOperationSourceBindings":selected.iter().map(|(n,d)|json!({"operation":n,"source":d.proof["actualOriginalTarget"],"generatedModule":d.new_module,"actualIndependentSourceOperationObligations":d.proof["actualMechanism"]["actualOriginalSourceMechanismLineage"]["actualOriginalIndependentOperationAssessment"]})).collect::<Vec<_>>(),"actualOriginalCrossOperationHistoryAssessment":chains,"actualOriginalCrossStateInvariantAssessment":first["actualOriginalCrossStateInvariantAssessment"],"actualOriginalInfrastructureObligationsUnresolved":first["actualOriginalInfrastructureObligationsUnresolved"],"actualRecordSuccessorNeverImplicitlyCommitted":true,"actualOriginalWholeHistoryAndStorageBehaviorUnverified":true,"actualIndependentAssessmentExecuted":false}));
 }
 json!(output)
}
