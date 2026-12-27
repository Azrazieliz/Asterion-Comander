//! Shared request act admission. Lexical concepts inside an explanation,
//! noun phrase, quoted source or hypothetical premise can contextualize the
//! ordinary meaning, but do not by themselves request a specialized action.
use super::*;
const FIELD:&str="actualNativeRequestedOperationContract";
fn pin(text:&str)->String{asterion_store::persistence::hash(text.as_bytes())}
fn primary(o:&Value,rows:&[Value])->bool{
 let mut current=o;let mut seen=BTreeSet::new();
 loop{
  if current["predictedParent"].as_u64()==Some(0)||current["parentRelation"]=="root"{return true;}
  if current["parentRelation"]!="conj"{return false;}
  let Some(p)=current["predictedParent"].as_u64()else{return false;};if !seen.insert(p){return false;}
  let Some(parent)=rows.iter().find(|r|r["clauseId"].as_u64()==Some(p))else{return false;};current=parent;
 }
}
fn contains_scope(outer:&Value,inner:&Value)->bool{
 let bounds=|v:&Value|v[0].as_u64().zip(v[1].as_u64());
 bounds(outer).zip(bounds(inner)).is_some_and(|((a,b),(x,y))|a<=x&&x<y&&y<=b)
}
fn request_force(scope:&Value,tokens:&[Value])->bool{
 if scope["negativeDirectiveSignal"]==true{return false;}
 if scope["directiveMorphology"]==true{return true;}
 let addressed=scope["originalArgumentRoles"].as_array().into_iter().flatten().filter(|a|a["role"].as_str().is_some_and(|x|x.starts_with("nsubj")||x=="subject")).any(|a|tokens.iter().any(|t|contains_scope(&a["originalSpan"],&t["originalSpan"])&&t["observedStructuralTag"].as_str().is_some_and(|tag|tag.contains("Person=2"))));
 let interrogative=scope["sourceSpans"].as_array().into_iter().flatten().any(|span|tokens.iter().any(|t|contains_scope(span,&t["originalSpan"])&&t["observedStructuralTag"].as_str().is_some_and(|tag|tag.contains("PronType=Int")||tag.contains("Mood=Int"))));
 addressed||interrogative
}
pub(super) fn select(s:&mut Interaction,model:&control_language_structure::StructureModel,ontology:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let source=s.source.clone();let sha=pin(&s.text);
 let previous=&s.discourse[FIELD];let valid=previous["actualOriginalRequestSha256"]==sha&&previous["actualOriginalSource"]==source&&previous["actualNativeStructureRevision"]==model.revision&&previous["actualOriginalRequestContractSha256"]==pin(&previous["actualOriginalRequestContract"].to_string());
 let contract=if valid{previous["actualOriginalRequestContract"].clone()}else{
  let graph=match control_language_structure::analyze(model,&s.text,memory/2,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>Value::Null};
  if graph.is_null(){return Ok(Value::Null);}
  let contract=control_language_structure::objective::source_contract_from_graph(model,&s.text,&graph,&Value::Null)?;
  if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FIELD]=json!({"actualOriginalRequestSha256":sha,"actualOriginalSource":source,"actualNativeStructureRevision":model.revision,"actualOriginalRequestContractSha256":pin(&contract.to_string()),"actualOriginalRequestContract":contract});
  contract
 };
 let rows=contract["candidateObligations"].as_array().map(Vec::as_slice).unwrap_or(&[]);let tokens=contract["sourceTokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let primary_requests=rows.iter().filter(|o|primary(o,rows)&&request_force(o,tokens)).map(|o|o["clauseId"].clone()).collect::<Vec<_>>();
 if primary_requests.is_empty(){return Ok(json!({"actualOriginalRequestContract":contract,"actualQualifiedRequestedOperationScopes":[],"actualOtherPrimaryRequestedOperationPresent":false,"actualOriginalOperationGroundingComplete":false,"effectAuthorityGranted":false}));}
 let mut selected_contract=contract.clone();selected_contract["candidateObligations"]=json!(rows.iter().filter(|o|primary_requests.contains(&o["clauseId"])).collect::<Vec<_>>());
 let acquired=match control_language_structure::operation_grounding::acquire(model,&s.text,&selected_contract,ontology,None,grant["work"].as_u64().unwrap_or(4096)/3,memory/2,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>Value::Null};
 let mut candidates=vec![];
 for r in acquired["actualNativeOperationReadings"].as_array().into_iter().flatten(){
  if r["actualOriginalNegativeDirective"]==true||!primary_requests.contains(&r["originalClauseId"]){continue;}
  let Some(id)=r["uniquePredicateOperationReading"].as_str().or_else(||r["actualUniqueJointSourceScopeCandidate"].as_str())else{continue;};
  let Some(candidate)=r["candidateOperations"].as_array().into_iter().flatten().find(|x|x["operationId"]==id)else{continue;};
  let declaration=ontology.as_array().into_iter().flatten().find(|x|x["operationId"]==id);
  let required=declaration.and_then(|d|d["requiresOriginalArgumentRole"].as_bool()).unwrap_or(true);
  let witnesses=candidate["originalAcquiredRoleWitnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  let exact=|w:&Value|w["sharedOriginalLexicalConceptIds"].as_array().is_some_and(|a|!a.is_empty())&&w["actualOriginalRoleAttachment"]!="competing-original-structural-role-head";
  let predicate=witnesses.iter().any(|w|w["actualSourceRole"]=="predicate"&&exact(w));
  let object=witnesses.iter().any(|w|w["actualSourceRole"].as_str().is_some_and(|role|role!="predicate"&&role!="modifier"&&!role.starts_with("nsubj")&&role!="subject")&&exact(w));
  if predicate&&(!required||object){candidates.push(json!({"actualRequestedNativeOperation":id,"actualOriginalSourceOwnedOperationScope":r,"actualOriginalArgumentRoleGrounded":object,"actualPrimarySourceRequestForceEstablished":true}));}
 }
 let other=primary_requests.iter().any(|o|!candidates.iter().any(|r|r["actualOriginalSourceOwnedOperationScope"]["originalClauseId"]==*o));
 Ok(json!({"actualOriginalRequestContract":contract,"actualQualifiedRequestedOperationScopes":candidates,"actualOtherPrimaryRequestedOperationPresent":other,"actualOriginalOperationGroundingComplete":acquired["complete"],"effectAuthorityGranted":false}))
}
