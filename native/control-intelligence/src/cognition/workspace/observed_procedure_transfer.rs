//! Reopen a retained pure source-observation procedure as an actual
//! executable candidate. Native current meaning selects the operation;
//! fresh original typed field roles select the operands. Historical data,
//! prior source paths and connector authority never cross this boundary.
use super::*;
use crate::cognition::relational_observation::execute_portable_role_contract;
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: observed procedure transfer".into())}else{Ok(())}}
fn prior(s:&Interaction)->Vec<Value>{
 let project=super::super::meaning_context::project_identity(s);let mut result=vec![];
 for task in s.discourse["sourceSemanticTaskContinuity"].as_array().into_iter().flatten(){
  let mut unsigned=task.clone();if let Some(o)=unsigned.as_object_mut(){o.remove("digest");}
  if task["schema"]!="asterion.control.source-semantic-task-continuity/1"||task["digest"].as_str()!=digest("control.source-task-continuity",&unsigned).ok().as_deref()||task["projectIdentity"]!=json!(project)||task["externalEffectsAuthorized"]!=false{continue;}
  let p=&task["actualObservedReusableProcedure"];let b=&p["body"];let contract=&b["actualPortableTypedProcedure"];let body=&contract["body"];
  if b["schema"]!="asterion.control.actual-original-connector-procedure-experience/1"||p["digest"]!=asterion_store::persistence::hash(b.to_string().as_bytes())||
     b["actualPureObservedComputationCompleted"]!=true||b["historicalValuesRetained"]!=false||b["connectorInvocationAuthorityRetained"]!=false||b["externalEffectsAuthorized"]!=false||
     body["schema"]!="asterion.control.portable-observed-relational-procedure/1"||contract["digest"]!=asterion_store::persistence::hash(body.to_string().as_bytes())||
     b["observedProcedureOperation"]!=body["operation"]{continue;}
  result.push(p.clone());
 }
 result
}
pub(super) fn available(s:&Interaction)->bool{!prior(s).is_empty()}
fn ontology()->Value{
 let rows=[("count",vec!["count","enumerate","tally"],vec!["count","number"]),("sum",vec!["sum","total","add"],vec!["sum","total"]),
  ("mean",vec!["average"],vec!["average","mean"]),("min",vec!["minimize","minimise"],vec!["minimum","smallest"]),("max",vec!["maximize","maximise"],vec!["maximum","largest"]),
  ("ratio",vec!["divide"],vec!["ratio"]),("percentage",vec!["compute","calculate"],vec!["percentage","proportion"])];
 json!(rows.into_iter().map(|(op,verbs,nouns)|{
  let mut anchors=verbs.into_iter().map(|lemma|json!({"lemma":lemma,"partOfSpeech":"v","sourceRole":"predicate"})).collect::<Vec<_>>();
  anchors.extend(["compute","calculate","determine","find"].into_iter().map(|lemma|json!({"lemma":lemma,"partOfSpeech":"v","sourceRole":"predicate"})));
  anchors.extend(nouns.into_iter().map(|lemma|json!({"lemma":lemma,"partOfSpeech":"n","sourceRole":"argument"})));
  json!({"operationId":op,"requiresOriginalArgumentRole":true,"anchorConcepts":anchors})
 }).collect::<Vec<_>>())
}
fn fresh_hints(s:&Interaction,intent:&Value,lang:&str,memory:u64,c:&AtomicBool)->Result<(BTreeMap<String,BTreeSet<String>>,Value),String>{
 let contract=&intent["actualOriginalRequestContract"];let qualified=&intent["actualQualifiedRequestedOperationScopes"][0]["actualOriginalSourceOwnedOperationScope"];let clause=qualified["originalClauseId"].clone();
 let Some(scope)=contract["candidateObligations"].as_array().into_iter().flatten().find(|r|r["clauseId"]==clause)else{return Ok((BTreeMap::new(),Value::Null));};
 let args=scope["originalArgumentRoles"].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut hints=BTreeMap::<String,BTreeSet<String>>::new();let mut mappings=vec![];
 let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/3);
 for role in args{
  stop(c)?;let role_name=role["role"].as_str().unwrap_or("");if role_name.starts_with("nsubj")||role_name=="subject"{continue;}
  let Some((a,b))=role["originalSpan"][0].as_u64().zip(role["originalSpan"][1].as_u64())else{continue;};
  let Some(raw)=s.text.get(a as usize..b as usize)else{continue;};if raw.trim().is_empty(){continue;}
  let mut terms=BTreeSet::from([raw.to_owned()]);
  // A unique native original lexical concept may add equivalent source
  // field labels across languages; competing senses are not guessed.
  if lang!="en"{
   for tok in contract["sourceTokens"].as_array().into_iter().flatten().filter(|t|t["originalSpan"][0].as_u64().zip(t["originalSpan"][1].as_u64()).is_some_and(|(x,y)|a<=x&&y<=b)){
    let part=match tok["partOfSpeech"].as_str(){Some("NOUN"|"PROPN")=>"n",Some("ADJ")=>"a",_=>continue};
    let Some(text)=tok["originalText"].as_str()else{continue;};
    let senses=match bank.english_senses(lang,&text.to_lowercase(),Some(part),c){Ok(r)=>r,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>continue};
    let ids=senses.iter().filter_map(|r|r["englishSourceSynset"].as_str()).collect::<BTreeSet<_>>();
    if ids.len()!=1{continue;}
    for member in senses.iter().flat_map(|r|r["englishOriginalConcept"]["originalSynset"]["members"].as_array().into_iter().flatten()).filter_map(Value::as_str){terms.insert(member.to_owned());}
    mappings.push(json!({"actualOriginalTokenSpan":tok["originalSpan"],"actualOriginalSourceLexicalConcept":ids,"actualEquivalentFieldLabelCandidates":terms,"actualNoCompetingSenseSelected":true}));
   }
  }
  let lower=raw.to_lowercase();let grouped=["by ","par ","nach "].iter().any(|prefix|lower.starts_with(prefix));
  if grouped&&matches!(role_name,"obl"|"nmod"|"obl:arg"|"oblique"){hints.entry("groupBy".into()).or_default().extend(terms);}
  else{hints.entry("collectionPath".into()).or_default().extend(terms.iter().cloned());hints.entry("measure".into()).or_default().extend(terms);}
 }
 // Preserve exact current ordered textual role spans for a ratio. If the
 // native contract did not expose both original operand roles, do not infer
 // direction from a prior procedure.
 if matches!(intent["actualQualifiedRequestedOperationScopes"][0]["actualRequestedNativeOperation"].as_str(),Some("ratio"|"percentage")){
  if let Some((left,right))=s.text.split_once(" to "){
   let boundary=left.len()as u64;
   let before=args.iter().any(|r|r["originalSpan"][1].as_u64().is_some_and(|v|v<=boundary));
   let after=args.iter().any(|r|r["originalSpan"][0].as_u64().is_some_and(|v|v>=boundary+4));
   if before&&after{hints.insert("numeratorPath".into(),BTreeSet::from([left.to_owned()]));hints.insert("denominatorPath".into(),BTreeSet::from([right.to_owned()]));}
  }
 }
 Ok((hints,json!(mappings)))
}
pub(super) fn execute(s:&mut Interaction,inputs:&[(Source,Vec<EvidenceFact>)],grant:&Value,c:&AtomicBool)->Result<Option<(Source,Value,String,Vec<Value>,Value)>,String>{
 let procedures=prior(s);if procedures.is_empty()||inputs.is_empty(){return Ok(None);}
 let language=super::super::source_requested_operation::language_for_structure(s,grant)?;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let model=if language=="en"{control_language_structure::embedded::model(memory/2).ok()}else{control_language_structure::multilingual_pack::get(&language,memory/2).ok().flatten().map(|p|&p.model)};
 let Some(model)=model else{return Ok(None);};
 let intent=super::super::source_requested_operation::select(s,model,&ontology(),grant,c)?;
 if intent["actualOriginalOperationGroundingComplete"]!=true||intent["actualOtherPrimaryRequestedOperationPresent"]==true{return Ok(None);}
 let scopes=intent["actualQualifiedRequestedOperationScopes"].as_array().map(Vec::as_slice).unwrap_or(&[]);let [scope]=scopes else{return Ok(None);};if super::super::source_requested_operation::operation_is_explanatory_inquiry(scope){return Ok(None);}let Some(op)=scope["actualRequestedNativeOperation"].as_str()else{return Ok(None);};
 let (hints,lexical)=fresh_hints(s,&intent,&language,memory,c)?;
 let mut successful=BTreeMap::<String,(Source,Value,String,Vec<Value>,Vec<Value>)>::new();
 for(source,facts)in inputs{
  stop(c)?;let mut unique=BTreeMap::<String,Vec<&Value>>::new();
  for prior in &procedures{
   let b=&prior["body"];if b["observedProcedureOperation"]!=op||b["sourceReceiptSha256"]==source.sha||b["sourceDependencies"].as_array().into_iter().flatten().any(|v|v.as_str()==Some(source.root.as_str())){continue;}
   let contract=&b["actualPortableTypedProcedure"];let Some(id)=contract["digest"].as_str()else{continue;};
   unique.entry(id.into()).or_default().push(prior);
  }
  for(id,priors)in unique{
   stop(c)?;let contract=&priors[0]["body"]["actualPortableTypedProcedure"];
   let result=match execute_portable_role_contract(&s.text,op,source,facts,contract,&hints){Ok(r)=>r,Err(e)if e.starts_with("E_INPUT")=>continue,Err(e)=>return Err(e)};let Some((plan,answer,witnesses))=result else{continue;};
   if serialized_extent(&witnesses)?.saturating_mul(8)>memory/2{continue;}
   let identity=digest("control.current-observed-procedure-result",&json!([source.root,source.sha,plan,witnesses]))?;
   let witness=json!({"actualPortableProcedureDigest":id,"originalObservedProcedureWitnesses":priors.iter().map(|p|json!({"digest":p["digest"],"sourceDependencies":p["body"]["sourceDependencies"],"originalSourceReceiptSha256":p["body"]["sourceReceiptSha256"]})).collect::<Vec<_>>(),"actualOriginalSourceRoleGraph":contract["body"],"actualCurrentOriginalSourceAndReceipt":json!([source.root,source.sha]),"actualHistoricalValuesReused":false});
   successful.entry(identity).or_insert_with(||(source.clone(),plan,answer,witnesses,vec![])).4.push(witness);
  }
 }
 if successful.len()!=1{return Ok(None);}
 let (_, (source,plan,answer,witnesses,proof))=successful.into_iter().next().unwrap();
 let receipt=json!({"actualRetainedTypedProcedureExecuted":true,"actualCurrentNativeOperationIntent":intent,"actualCurrentRoleHints":hints,"actualCurrentIndependentLexicalRoleEvidence":lexical,
   "actualPriorProcedureWitnesses":proof,"actualPriorProgramSourceDisjointFromCurrent":true,"actualFreshFieldsAndCriterionFromCurrentOriginalEstablished":true,
   "actualComputationOfCurrentOriginalObservationCompleted":true,"historicalValuesReused":false,"independentSourceTruthEstablished":false,"newConnectorInvocationAuthorized":false,"externalEffectsAuthorized":false});
 Ok(Some((source,plan,answer,witnesses,receipt)))
}
