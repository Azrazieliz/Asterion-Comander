//! One ordinary turn contains independent communicative acts, not one
//! winning renderer. Bind the actual original native response receipts and
//! exact new source-linked reasoning into a directed delivery graph. The
//! graph organizes communication only: no answer truth, permission, scope
//! fulfillment or owner satisfaction can be established by this transport.
use super::*;
const SCHEMA:&str="asterion.control.source-scoped-dialogue-delivery-graph/1";
fn sha(text:&str)->String{asterion_store::persistence::hash(text.as_bytes())}
fn current_pin(s:&Interaction)->Result<String,String>{digest("control.current-source-scoped-dialogue-delivery",&json!([s.source,sha(&s.text),s.source_text_origin_offset,s.language,s.time,s.knowledge.revision,s.meaning,super::source_scope(s)]))}
fn source_scopes(s:&Interaction,exact_text:&str)->Vec<Value>{
 let mut scopes=BTreeMap::<String,Value>::new();
 // The native compound producer binds entire independently evaluated
 // clause surfaces to exact original source coordinates. Reuse those
 // identities, never assume that an arbitrary response answers all asks.
 for row in s.answers["clauses"].as_array().into_iter().flatten(){
  let raw=row["originalText"].as_str().or_else(||row["clause"]["text"].as_str());
  let span=row.get("sourceSpan").cloned().unwrap_or_else(||json!([row["clause"]["startByte"],row["clause"]["endByte"]]));
  let(Some(a),Some(b),Some(raw))=(span[0].as_u64().and_then(|n|usize::try_from(n).ok()),span[1].as_u64().and_then(|n|usize::try_from(n).ok()),raw)else{continue;};
  if a>=b||s.text.get(a..b)!=Some(raw){continue;}
  let answer=row["answer"].as_str().or_else(||row["answerText"].as_str());if answer!=Some(exact_text){continue;}
  let item=json!({"originalSource":s.source,"actualOriginalByteSpan":[a,b],"actualOriginalTextSha256":sha(raw),"actualProducerMeaning":row["meaning"],"actualProducerReceiptDigest":digest("control.exact-independent-conversational-source-scope",row).ok(),"actualNativeAnswered":row["answered"],"actualIndependentlyEvaluated":row["actualSourceQuestionEvaluatedIndependently"],"scopeFulfillmentNotReclassifiedByDelivery":true});
  scopes.insert(json!([a,b,sha(raw)]).to_string(),item);
 }
 scopes.into_values().collect()
}
fn segment(s:&Interaction,direct:&Value)->Result<Vec<Value>,String>{
 let operator=direct["operator"].as_str().unwrap_or("");
 if operator=="source-current-conversational-exchange"{
  if direct["actualOriginalOwnerUtteranceSource"]!=s.source||direct["actualOriginalOwnerUtteranceSha256"]!=sha(&s.text)||direct["actualKnowledgeRevision"]!=s.knowledge.revision||direct["actualAdditionalConversationalContentNotReplacementOfOriginalAnswer"]!=true{return Ok(vec![]);}
  let rows=direct["actualExactDeliverySegments"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  let joined=rows.iter().filter_map(|row|row["text"].as_str()).collect::<Vec<_>>().join("\n\n");
  if direct["text"]!=joined||rows.iter().any(|r|r["actualProof"].is_null()||r["actualAdditionalContentNotOriginalFulfillment"]!=true){return Ok(vec![]);}
  return Ok(rows.to_vec());
 }
 if operator=="source-verified-correction-conversation"&&direct["actualRevisionRecord"]==s.answers["sourceRevisionConversationRecord"]&&direct["allReplacementsCurrentlySupported"]==true&&direct["priorClaimsNoLongerSupported"]==true{
  let Some(full)=direct["text"].as_str()else{return Ok(vec![]);};let explanation=&direct["actualSourceRevisionSemanticExplanation"];
  // The actual correction transition is a new explainable semantic move;
  // the generic acknowledgment surrounding it is just an alternate surface.
  let mut out=vec![];for text in explanation["actualSourceQualifiedTransitionTextBlocks"].as_array().into_iter().flatten().filter_map(Value::as_str){
   if !text.trim().is_empty()&&full.contains(text){out.push(json!({"text":text,"semanticMove":"source-verified-correction-transition","actualProof":{"actualRevisionRecord":direct["actualRevisionRecord"],"currentProofs":direct["currentProofs"],"actualOriginalSemanticExplanation":explanation},"actualAdditionalContentNotOriginalFulfillment":true}));}
  }return Ok(out);
 }
 // An alternative rendering of the same primary native answer is not a
 // distinct proposition. Never duplicate it or drop original proof surfaces.
 Ok(vec![])
}
fn extra_rows(s:&mut Interaction,direct:&Value,typed:&mut Vec<Value>)->Result<(),String>{
 for move_row in segment(s,direct)?{
  let Some(text)=move_row["text"].as_str().filter(|v|!v.trim().is_empty())else{continue;};
  // All source-specific proof receipts remain even when a prior original
  // response already emitted this exact surface. No text similarity or
  // basis-based deduplication can suppress a distinct original result.
  let proof_pin=digest("control.source-linked-dialogue-segment",&move_row)?;
  let existing=s.responses.iter().enumerate().find(|(_,r)|r["text"].as_str()==Some(text)&&r["actualNativeSupplementalProofDigest"]==proof_pin).map(|(i,_)|i);
  let index=if let Some(index)=existing{index}else{
   let index=s.responses.len();s.responses.push(json!({"text":text,"basis":"native-source-linked-dialogue-continuation","actualSourceLinkedSemanticMove":move_row["semanticMove"],"actualNativeSupplementalProofDigest":proof_pin,"actualAdditionalContentNotOriginalFulfillment":true}));index
  };
  let mut typed_row=move_row.clone();typed_row["actualNativeResponseOrdinal"]=json!(index);typed_row["actualExistingResponseExactTextReused"]=json!(existing.is_some());typed.push(typed_row);
 }
 Ok(())
}
fn follow_up_question(row:&Value,typed:&[Value])->bool{
 let Some(text)=row["text"].as_str()else{return false;};typed.iter().any(|m|m["text"]==text&&m["operator"]=="source-grounded-next-inquiry"&&m["hypothesisNotFact"]==true&&m["sourceGap"]["observationEstablished"]==false)
}
pub(super) fn build(s:&mut Interaction,typed:&mut Vec<Value>,direct:&[Value])->Result<Value,String>{
 for alternative in direct{extra_rows(s,alternative,typed)?;}
 // If native processing returned only an independently revalidated full
 // direct renderer, preserve that text as an actual response receipt, not
 // an unsealed outer formatter. This is intentionally narrow.
 if s.responses.is_empty(){for d in direct{
  if d["actualAllOriginalJoinedAnswerBindingsDelivered"]==true&&d["actualOriginalSource"]==s.source&&d["actualKnowledgeRevision"]==s.knowledge.revision&&d["actualEvaluationTime"]==json!(s.time){if let Some(text)=d["text"].as_str().filter(|t|!t.trim().is_empty()&&d["actualOutputTextSha256"]==sha(t)){s.responses.push(json!({"text":text,"basis":"native-binding-partitioned-answer"}));break;}}
 }}
 let pin=current_pin(s)?;let mut nodes=Vec::<Value>::new();let mut original=vec![];let mut supplements=vec![];let mut inquiries=vec![];
 for (ordinal,row) in s.responses.iter().enumerate(){
  let Some(text)=row["text"].as_str().filter(|v|!v.trim().is_empty())else{continue;};let receipt=digest("control.source-turn-response",row)?;
  let id=digest("control.source-conversation-delivery-node",&json!([pin,ordinal,receipt]))?;
  // Exact ordinals and producer proof are the identity; identical wording
  // in different independent original objectives is not one result.
  let proposals=typed.iter().filter(|m|m["actualNativeResponseOrdinal"].as_u64()==Some(ordinal as u64)||m["actualNativeResponseOrdinal"].is_null()&&m["text"]==text&&m["operator"]!="existing-native-response").map(|m|json!({"actualSemanticMove":m["semanticMove"].as_str().or_else(||m["operator"].as_str()),"actualProducerReceiptDigest":digest("control.source-conversation-move-producer",m).ok(),"actualOriginalProofOrUnresolvedStatePreserved":true})).collect::<Vec<_>>();
  let supplemental=row["actualAdditionalContentNotOriginalFulfillment"]==true&&row["actualNativeSupplementalProofDigest"].is_string();
  let inquiry=follow_up_question(row,typed);
  if supplemental{supplements.push(id.clone());}else if inquiry{inquiries.push(id.clone());}else{original.push(id.clone());}
  nodes.push(json!({"id":id,"actualNativeResponseOrdinal":ordinal,"actualResponseReceiptDigest":receipt,"actualSurfaceSha256":sha(text),"actualOriginalSourceScopes":source_scopes(s,text),"actualProducerSemanticMoves":proposals,"actualIndependentSupplementalContent":supplemental,"actualOptionalInquiryAfterEvidence":inquiry,"actualResponseTransportNotNewProof":true}));
 }
 // Keep exact original result order. Source-derived explanation follows
 // what it expands, and an explicitly typed next-information question
 // follows the available explanation, not before it. Every other original
 // move remains in the producer's order and is never omitted by a whitelist.
 let mut edges=Vec::<Value>::new();let mut predecessor:Option<String>=None;
 for id in original.iter().chain(&supplements).chain(&inquiries){if let Some(prev)=predecessor.take(){edges.push(json!({"from":prev,"to":id,"relation":"preserve-result-before-independent-context-before-typed-inquiry"}));}predecessor=Some(id.clone());}
 let body=json!({"schema":SCHEMA,"actualCurrentSourcePin":pin,"actualNativeResponseNodes":nodes,"actualSourceScopedDeliveryEdges":edges,"actualNoUnprovenOriginalScopeCoverage":true,"actualAlternativePrimaryRenderings":direct.iter().filter_map(|v|digest("control.alternative-source-dialogue-realization",v).ok()).collect::<Vec<_>>(),"actualScopeFulfillmentNotReclassified":true,"externalEffectsAuthorized":false});
 Ok(json!({"body":body,"digest":digest("control.source-scoped-dialogue-delivery-graph",&body)?}))
}
/// Reopen the exact receipt graph when native result delivery actually
/// happens. New independent producer rows appended after this observer
/// are retained, not silently discarded. A stale graph changes no output.
pub(super) fn delivery(s:&Interaction)->Option<String>{
 let record=&s.answers["sourceConversationalTurnPlan"]["actualSourceScopedDialogueDeliveryGraph"];let body=&record["body"];
 if body["schema"]!=SCHEMA||body["actualCurrentSourcePin"]!=current_pin(s).ok()?||record["digest"]!=digest("control.source-scoped-dialogue-delivery-graph",body).ok()?{return None;}
 let mut nodes=BTreeMap::<String,(usize,&str)>::new();let mut ordinals=BTreeSet::<usize>::new();
 for row in body["actualNativeResponseNodes"].as_array()?{
  let id=row["id"].as_str()?.to_owned();let ordinal=usize::try_from(row["actualNativeResponseOrdinal"].as_u64()?).ok()?;let current=s.responses.get(ordinal)?;let text=current["text"].as_str()?;
  if !ordinals.insert(ordinal)||sha(text)!=row["actualSurfaceSha256"].as_str()?||digest("control.source-turn-response",current).ok()?.as_str()!=row["actualResponseReceiptDigest"].as_str()?||nodes.insert(id,(ordinal,text)).is_some(){return None;}
 }
 let mut incoming=nodes.keys().cloned().map(|k|(k,0usize)).collect::<BTreeMap<_,_>>();let mut outgoing=BTreeMap::<String,BTreeSet<String>>::new();
 for edge in body["actualSourceScopedDeliveryEdges"].as_array()?{let a=edge["from"].as_str()?;let b=edge["to"].as_str()?;if a==b||!nodes.contains_key(a)||!nodes.contains_key(b){return None;}if outgoing.entry(a.into()).or_default().insert(b.into()){*incoming.get_mut(b)?+=1;}}
 let mut frontier=incoming.iter().filter(|(_,count)|**count==0).map(|(id,_)|(nodes[id].0,id.clone())).collect::<BTreeSet<_>>();let mut output=vec![];
 while let Some((_,id))=frontier.pop_first(){output.push(nodes.get(&id)?.1);for next in outgoing.get(&id).into_iter().flatten(){let count=incoming.get_mut(next)?;*count=count.checked_sub(1)?;if *count==0{frontier.insert((nodes[next].0,next.clone()));}}}
 if output.len()!=nodes.len(){return None;}
 for (i,row)in s.responses.iter().enumerate(){if !ordinals.contains(&i){if let Some(text)=row["text"].as_str().filter(|v|!v.trim().is_empty()){output.push(text);}}}
 (!output.is_empty()).then(||output.join("\n"))
}
