//! Exact contextual pragmatic questions over already retained native intent.
//! “Why?” asks for an explanation or stated purpose, not resumption of an
//! earlier action. “When?” is not the previous conversation timestamp, and
//! “how/can you?” asks for a method/capability receipt rather than permission.
use super::*;
const SCHEMA:&str="asterion.control.source-contextual-pragmatic-demand/1";
fn sha(text:&str)->String{asterion_store::persistence::hash(text.as_bytes())}
fn demand_classes(rows:&[Value])->BTreeSet<String>{
 let mut classes=BTreeSet::new();for row in rows{for v in row["actualDemandMeaningAlternatives"]["candidateSemanticOperatorFamilies"].as_array().into_iter().flatten().filter_map(Value::as_str){match v{
  "demand-reported-explanation"|"demand-intended-purpose"=>{classes.insert("reason-or-purpose".into());},
  "demand-temporal-relation"|"demand-duration"|"demand-frequency"=>{classes.insert("temporal".into());},
  "demand-method-or-manner"=>{classes.insert("method".into());},
  "demand-capability"|"demand-capability-or-method-scope"|"demand-authority-or-permitted-scope"|"demand-capability-authority-or-modal-condition"=>{classes.insert("capability-or-method".into());},_=>{}
 }}}classes
}
fn pin(body:&Value)->Result<String,String>{digest("control.source-contextual-pragmatic-demand",body)}
pub(super) fn verified(s:&Interaction,witness:&Value)->bool{
 let record=&witness["actualContextualPragmaticDemand"];let body=&record["body"];
 body["schema"]==SCHEMA&&body["actualOriginalSource"]==s.source&&body["actualOriginalSourceSha256"]==sha(&s.text)&&body["actualOriginalSourceOffset"]==json!(s.source_text_origin_offset)&&record["digest"].as_str()==pin(body).ok().as_deref()&&body["actualReadOnlyDemandNotPriorActionAuthorization"]==true&&witness["actualMatrixTokenScopeComplete"]==true&&witness["actualMatrixNegated"]!=true
}
/// Refine only a previously complete contextual interpretation, or an exact
/// unanchored interrogative fragment. No independently specified new event
/// or predicate can be discarded to obtain a prior-context match.
pub(super) fn refine(s:&Interaction,model:&control_language_structure::StructureModel,g:&Value,existing:Option<Value>,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let nodes=g["tokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);if nodes.is_empty(){return Ok(existing);}
 if let Some(old)=existing.as_ref(){if old["actualMatrixNegated"]==true||!old["conditional"].is_null()||old["actualPropositionalReferenceContent"].is_object()||old["actualMatrixTokenScopeComplete"]!=true||!(old["actualImplicitFragmentOperationUnchosen"]==true||old["operation"]=="explain"||old["operation"]=="reconsider"&&old["acquiredOperationWitnesses"]["assess-feasibility"].is_object()){return Ok(existing);}}
 let content=nodes.iter().filter(|n|!matches!(n["partOfSpeech"].as_str(),Some("PUNCT"|"INTJ"))).collect::<Vec<_>>();
 if existing.is_none()&&content.iter().any(|n|matches!(n["partOfSpeech"].as_str(),Some("VERB"|"AUX"|"NOUN"|"PROPN"|"NUM"))){return Ok(None);}
 let original_candidate=existing.as_ref().is_some_and(|r|r["actualImplicitFragmentOperationUnchosen"]==true||r["sourceDeicticReference"]==true||r["explicitPriorReference"]==true||r["sourceReferentialFragment"]==true||r["actualInterruptedNativeSemanticDelivery"].is_object()||r["sourceNominalSpans"].as_array().is_some_and(|v|!v.is_empty()));
 if existing.is_some()&&!original_candidate{return Ok(existing);}
 let scope=control_language_structure::conceptual_roles::interpret_structural_scope(model,g,&s.text,s.source_text_origin_offset,grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4,c)?;
 let rows=scope["actualScopedPragmaticDemandGraph"]["actualExactIndependentDemandOccurrences"].as_array().cloned().unwrap_or_default();let classes=demand_classes(&rows);
 if classes.is_empty()||!original_candidate&&!rows.iter().any(|r|r["actualPriorObjectiveReferenceMayBeRequired"]==true||r["actualUnanchoredPragmaticDemandNotFreshGoal"]==true)&&existing.is_some(){return Ok(existing);}
 let demands=rows.iter().filter_map(|r|r["actualOriginalDemandOccurrence"]["tokenId"].as_u64()).collect::<BTreeSet<_>>();if demands.is_empty(){return Ok(existing);}
 let idset=nodes.iter().filter_map(|n|n["id"].as_u64()).collect::<BTreeSet<_>>();
 if existing.is_none(){
  for n in &content{let Some(id)=n["id"].as_u64()else{return Ok(None);};let tag=n["tag"].as_str().unwrap_or("");if !demands.contains(&id)&&!(matches!(n["partOfSpeech"].as_str(),Some("PRON"|"DET"|"ADV"))&&(tag.contains("PronType=Dem")||tag.contains("PronType=Prs")&&tag.contains("Person=3"))){return Ok(None);}}
 }
 let body=json!({"schema":SCHEMA,"actualOriginalSource":s.source,"actualOriginalSourceSha256":sha(&s.text),"actualOriginalSourceOffset":s.source_text_origin_offset,"actualOriginalNativeScopeDigest":digest("control.contextual-pragmatic-scope-evidence",&scope)?,"actualOriginalDemandOccurrences":rows,"actualDemandClasses":classes,"actualOriginalDemandMayRequirePriorReference":true,"actualReadOnlyDemandNotPriorActionAuthorization":true});
 let record=json!({"body":body,"digest":pin(&body)?});let mut witness=if let Some(row)=existing{row}else{
  let mut contract=control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null)?;contract["originalStructuralScopeGraph"]=scope;
  json!({"sourceLanguage":model.language,"acquiredOperationWitnesses":{},"sourceReferenceTokens":[],"sourceDeicticReference":false,"explicitPriorReference":false,"temporalReferenceScope":"unspecified","acquiredTemporalReferenceWitnesses":{},"sourceNominalSpans":[],"conditional":null,"originalStructure":g,"originalSourceObligationContract":contract,"actualPropositionalReferenceContent":null,"actualMatrixTokenScopeComplete":true,"actualOriginalMatrixTokenIds":idset,"actualMatrixNegated":false,"actualMatrixNegationScopeUnresolved":false,"actualOriginalMatrixPolarityWitnesses":[],"actualOriginalContextQuestionForce":true,"actualOriginalContextImperativeForce":false,"actualImplicitConditionalReference":false,"sourceReferentialFragment":true,"actualInterruptedNativeSemanticDelivery":null,"wholeOriginalMeaningNotAssumed":true})
 };
 witness["operation"]=json!("explain");witness["actualPositiveMatrixOperation"]=json!("explain");witness["actualCompetingMatrixOperationAlternatives"]=json!(["explain"]);witness["actualImplicitFragmentOperationUnchosen"]=json!(false);witness["actualImplicitPragmaticDemandReference"]=json!(true);witness["actualContextualPragmaticDemand"]=record;witness["actualOriginalContextQuestionForce"]=json!(true);Ok(Some(witness))
}
/// Keep competing source-qualified pragmatic meanings when independent
/// grammatical hypotheses differ only on the kind of demanded information.
/// Different original references or matrix scopes are not merged.
pub(super) fn merge(s:&Interaction,readings:&[Value])->Result<Option<Value>,String>{
 let Some(first)=readings.first()else{return Ok(None);};if readings.len()<2||readings.iter().any(|r|!verified(s,r)||r["sourceNominalSpans"]!=first["sourceNominalSpans"]||r["actualOriginalMatrixTokenIds"]!=first["actualOriginalMatrixTokenIds"]||r["temporalReferenceScope"]!=first["temporalReferenceScope"]||r["sourceDeicticReference"]!=first["sourceDeicticReference"]){return Ok(None);}
 let mut result=first.clone();let mut body=first["actualContextualPragmaticDemand"]["body"].clone();let mut classes=BTreeSet::<String>::new();let mut alternatives=vec![];
 for r in readings{classes.extend(r["actualContextualPragmaticDemand"]["body"]["actualDemandClasses"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));alternatives.push(r["actualContextualPragmaticDemand"].clone());}
 body["actualDemandClasses"]=json!(classes);body["actualCompetingOriginalSourceDemandInterpretations"]=json!(alternatives);result["actualContextualPragmaticDemand"]=json!({"body":body,"digest":pin(&body)?});Ok(Some(result))
}
fn original_contracts<'a>(row:&'a Value)->impl Iterator<Item=&'a Value>{let contract=&row["originalSourceObligationContract"];std::iter::once(contract).chain(contract["sourceComponentContracts"].as_array().into_iter().flatten())}
fn original_clause_words(contract:&Value,clause:u64)->Option<Value>{
 let text=contract["originalObjective"].as_str()?;let scope=&contract["originalStructuralScopeGraph"];if scope["originalSourceSha256"]!=sha(text){return None;}let offset=scope["originalSourceOffset"].as_u64().unwrap_or(0);
 let row=scope["clauses"].as_array()?.iter().find(|r|r["clauseTokenId"].as_u64()==Some(clause))?;let mut ids=row["ownedSourceTokenIds"].as_array()?.iter().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
 let mut clauses=BTreeSet::from([clause]);let mut frontier=vec![clause];while let Some(at)=frontier.pop(){for edge in scope["scopeEdges"].as_array().into_iter().flatten().filter(|r|r["parentClauseTokenId"].as_u64()==Some(at)){let Some(child)=edge["childClauseTokenId"].as_u64()else{continue;};if clauses.insert(child){frontier.push(child);if let Some(r)=scope["clauses"].as_array()?.iter().find(|v|v["clauseTokenId"].as_u64()==Some(child)){ids.extend(r["ownedSourceTokenIds"].as_array()?.iter().filter_map(Value::as_u64));}}}}
 let mut spans=vec![];for token in scope["originalSourceTokens"].as_array()?.iter().filter(|v|v["tokenId"].as_u64().is_some_and(|i|ids.contains(&i))){let a=usize::try_from(token["originalSpan"][0].as_u64()?.checked_sub(offset)?).ok()?;let b=usize::try_from(token["originalSpan"][1].as_u64()?.checked_sub(offset)?).ok()?;let raw=text.get(a..b)?;if a>=b||token["originalText"]!=raw{return None;}spans.push((a,b));}
 spans.sort_unstable();if spans.is_empty(){return None;}
 let mut segments:Vec<(usize,usize)>=vec![];for (a,b) in spans{if let Some(last)=segments.last_mut(){if a>=last.1&&text.get(last.1..a).is_some_and(|v|v.chars().all(char::is_whitespace)){last.1=b;continue;}if a<last.1{return None;}}segments.push((a,b));}
 let parts=segments.iter().map(|(a,b)|json!({"originalLocalSpan":[a,b],"exactOriginalText":text.get(*a..*b)})).collect::<Vec<_>>();let quoted=parts.iter().filter_map(|r|r["exactOriginalText"].as_str()).collect::<Vec<_>>().join(" … ");Some(json!({"actualOriginalClauseTokenId":clause,"actualOriginalClauseSourceSegments":parts,"actualSourceAttributedDisplay":quoted,"actualDiscontinuousSourceNotInventedSentence":parts.len()>1}))
}
fn active_roots(contract:&Value)->BTreeSet<u64>{
 let active=contract["actualActiveGoalPredicateSpans"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 contract["candidateObligations"].as_array().into_iter().flatten().filter(|r|if !active.is_empty(){active.contains(&r["predicateSpan"])}else{let force=control_language_structure::discourse::original_clause_request_force(contract,r);force["actualPositiveOriginalRequestForceCandidate"]==true||r["predictedParent"]==0||r["parentRelation"]=="root"}).filter_map(|r|r["clauseId"].as_u64()).collect()
}
fn original_scope_evidence(s:&Interaction,row:&Value,classes:&BTreeSet<String>,c:&AtomicBool)->Result<Vec<Value>,String>{
 let mut out=vec![];let history=super::source_components::History::new(s);
 for contract in original_contracts(row){if c.load(Ordering::Acquire){return Err("E_CANCELLED: contextual original purpose and time source replay".into());}let Some(binding)=super::source_components::scope_indexed(s,row,contract,&history)else{continue;};let scope=&contract["originalStructuralScopeGraph"];let roots=active_roots(contract);if roots.is_empty(){continue;}
  for edge in scope["scopeEdges"].as_array().into_iter().flatten(){let(Some(parent),Some(child))=(edge["parentClauseTokenId"].as_u64(),edge["childClauseTokenId"].as_u64())else{continue;};if !roots.contains(&parent){continue;}
   let candidates=edge["actualCompositionalRelationScopeAlternatives"].as_array().cloned().unwrap_or_else(||edge["originalOperatorMarkers"].as_array().into_iter().flatten().flat_map(|m|m["candidateOperatorMeanings"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(|k|json!({"kind":k,"actualOriginalFastStructuralMarkerCandidateOnly":true})).collect());
   let relevant=candidates.iter().filter_map(|r|r["kind"].as_str()).any(|kind|classes.contains("reason-or-purpose")&&matches!(kind,"subordinate-intended-purpose"|"subordinate-reported-explanation"|"possible-purpose-or-result-adjunct"|"reported-result-or-consequence")||classes.contains("temporal")&&(kind.contains("temporal")||kind.contains("before")));
   if !relevant{continue;}let Some(clause)=original_clause_words(contract,child)else{continue;};let negative=edge["originalOperatorMarkers"].as_array().into_iter().flatten().any(|m|m["actualCompositionalSourceOperatorReading"]["actualNegatedRelationshipNotClauseTruth"]==true||m["actualCompositionalSourceOperatorReading"]["actualUnresolvedMarkerModifierScope"]==true);
   out.push(json!({"actualOriginalSourceScope":binding,"actualOriginalMatrixClauseTokenId":parent,"actualOriginalRelatedClause":clause,"actualOriginalRelationCandidates":candidates,"actualExactSourceOperatorWitnesses":edge["originalOperatorMarkers"],"actualAmbiguousOrNegatedOperatorScope":negative||candidates.len()!=1,"actualOwnerSourceReportedReasonOrPurposeNotPrivateMotive":true,"actualSourceTemporalQualifiersNotConversationTimestamp":true}));
  }
  if classes.contains("temporal"){for qualifier in scope["actualScopedPragmaticDemandGraph"]["actualTemporalQualifierScopes"].as_array().into_iter().flatten(){let Some(root)=qualifier["actualQualifiedClauseTokenId"].as_u64()else{continue;};if !roots.contains(&root){continue;}let Some(clause)=original_clause_words(contract,root)else{continue;};out.push(json!({"actualOriginalSourceScope":binding,"actualOriginalMatrixClauseTokenId":root,"actualOriginalRelatedClause":clause,"actualOriginalTemporalQualifier":qualifier,"actualOriginalTimePhraseNotGroundedAbsoluteDeadline":true}));}}
 }
 Ok(out)
}
/// A new temporal demand may concern the event identified by the original
/// prior read-only question. Reopen its exact original joined bindings,
/// then query actual time-role/relative-time evidence for only those event
/// occurrences. Never use an unrelated event or a conversation timestamp.
fn temporal_event_evidence(s:&Interaction,row:&Value,grant:&Value,work:&mut u64,c:&AtomicBool)->Result<(Vec<Value>,bool),String>{
 let Some(identity)=row["identity"].as_str()else{return Ok((vec![],false));};let Some(question)=discourse_purpose::query_identity(s,identity)else{return Ok((vec![],false));};let q=&question["query"];
 if q["act"]!="query"||q["exactNativeQueryScopeVerified"]!=true||!discourse_purpose::original_query_references_live(s,q){return Ok((vec![],false));}
 let queries=decode::<Vec<Atom>>(&q["atoms"],"prior temporal reference original inquiry")?;if !queries.iter().any(|a|matches!(a.predicate.as_str(),"event_relation"|"event_argument"|"event_grammatical_tense"|"event_before"|"event_overlap"|"event_temporal_association"))||*work==0{return Ok((vec![],false));}
 let time:Option<i64>=decode(&question["originalTime"],"prior temporal reference original evaluation time")?;
 let mut local=grant.clone();local["work"]=json!(*work/2);let result=query::execute(&s.knowledge,&queries,time,None,&local,query::Projection::Bindings,q.get("excludedBinding").filter(|v|!v.is_null()),c)?;*work=work.saturating_sub(result["progress"]["workThisGrant"].as_u64().unwrap_or(0));
 let actual=&result["answer"];if result["complete"]!=true||actual["closureComplete"]!=true||actual["status"]!="supported"{return Ok((vec![],false));}
 let mut occurrences=BTreeMap::<String,Value>::new();for solution in actual["solutions"].as_array().into_iter().flatten(){let bindings=decode::<Bindings>(&solution["bindings"],"prior temporal reference exact current binding")?;
  for original in &queries{if !matches!(original.predicate.as_str(),"event_relation"|"event_argument"|"event_grammatical_tense"){continue;}let atom=semantic::substitute_atom(original,&bindings)?;let Some(event)=atom.arguments.first().and_then(Value::as_str).filter(|v|v.starts_with("event:"))else{continue;};
   let witnesses=solution["evidence"].as_array().into_iter().flatten().filter(|r|r["atom"]==json!(atom)&&r["supportsRequestedPolarity"]==true).cloned().collect::<Vec<_>>();if witnesses.is_empty(){continue;}
   occurrences.entry(event.into()).or_insert_with(||json!({"actualOriginalEventOccurrence":event,"actualOriginalCurrentQuestionBinding":bindings,"actualOriginalCurrentGroundedWitness":witnesses,"actualOriginalQuestionSource":question["originalSource"],"actualOriginalEvaluationTime":time,"eventIdentityNotInferredFromName":true}));
  }
 }
 let expected=occurrences.len();let mut delivered=BTreeSet::<String>::new();let mut complete=true;let mut out=vec![];for (event,origin) in occurrences{
  let ev=json!(event);let var=json!({"var":"temporalValue"});let candidates=[Atom{predicate:"event_argument".into(),arguments:vec![ev.clone(),json!("temporal"),var.clone()],negative:false},Atom{predicate:"event_before".into(),arguments:vec![ev.clone(),var.clone()],negative:false},Atom{predicate:"event_before".into(),arguments:vec![var.clone(),ev.clone()],negative:false},Atom{predicate:"event_overlap".into(),arguments:vec![ev.clone(),var.clone()],negative:false},Atom{predicate:"event_temporal_association".into(),arguments:vec![ev.clone(),var.clone()],negative:false}];
  for candidate in candidates{if *work==0||c.load(Ordering::Acquire){return Ok((out,false));}let mut local=grant.clone();local["work"]=json!(*work);let result=query::execute(&s.knowledge,&[candidate.clone()],time,None,&local,query::Projection::Bindings,None,c)?;*work=work.saturating_sub(result["progress"]["workThisGrant"].as_u64().unwrap_or(0));let answer=&result["answer"];if result["complete"]!=true||answer["closureComplete"]!=true{complete=false;continue;}if answer["status"]!="supported"{continue;}
   for solution in answer["solutions"].as_array().into_iter().flatten(){let binding=decode::<Bindings>(&solution["bindings"],"actual temporal relation binding")?;let Some(value)=binding.get("temporalValue")else{continue;};let ground=semantic::substitute_atom(&candidate,&binding)?;let witnesses=solution["evidence"].as_array().into_iter().flatten().filter(|r|r["atom"]==json!(ground)&&r["supportsRequestedPolarity"]==true).cloned().collect::<Vec<_>>();if witnesses.is_empty(){continue;}
    delivered.insert(event.clone());out.push(json!({"actualOriginalEventBindingScope":origin,"actualTemporalRelation":ground,"actualTemporalValue":value,"actualCurrentSourceTemporalWitnesses":witnesses,"actualAbsoluteEventTimeNotInferred":true}));
   }
  }
 }
 Ok((out,complete&&expected>0&&expected==delivered.len()))
}
fn finish(s:&mut Interaction,row:&Value,witness:&Value,text:String,receipt:Value,language:&str)->bool{
 s.meaning=json!({"act":"source-context-review","originalSource":s.source,"reviewedIntentSource":row["originalSource"],"reviewedIntentIdentity":row["identity"],"sourceIntentWitness":witness,"sourceRoots":row["sourceRoots"],"actualOriginalContextualPragmaticDemand":witness["actualContextualPragmaticDemand"],"readOnly":true,"externalEffectsAuthorized":false});
 s.answers=json!({"status":"source-context-reviewed","sourceIntent":row,"actualContextualPragmaticDemandReview":receipt,"originalObligationCoverageNotFulfillment":true,"externalEffectsAuthorized":false,"actualExecutionInferred":false});s.responses.push(json!({"text":text,"basis":"source-contextual-pragmatic-demand-evidence"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;s.language=language.into();true
}
fn label(language:&str,kind:&str)->&'static str{match(language,kind){
 ("fr","reason-or-purpose")=>"la raison ou le but",("fr","temporal")=>"le moment ou la durée",("fr","method")=>"la méthode",("fr",_)=>"la capacité ou le moyen disponible",
 ("de","reason-or-purpose")=>"den Grund oder Zweck",("de","temporal")=>"den Zeitpunkt oder die Dauer",("de","method")=>"das Vorgehen",("de",_)=>"die Fähigkeit oder das verfügbare Mittel",
 ("ja","reason-or-purpose")=>"理由または目的",("ja","temporal")=>"時期または期間",("ja","method")=>"方法",("ja",_)=>"能力または利用可能な手段",
 (_,"reason-or-purpose")=>"the reason or purpose",(_,"temporal")=>"the time or duration",(_,"method")=>"the method",_=>"the capability or available method"}}
pub(super) fn review(s:&mut Interaction,row:&Value,witness:&Value,grant:&Value,c:&AtomicBool)->Result<Option<bool>,String>{
 if !verified(s,witness){return Ok(None);}let language=witness["sourceLanguage"].as_str().unwrap_or("en");let classes=witness["actualContextualPragmaticDemand"]["body"]["actualDemandClasses"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if classes.is_empty(){return Ok(None);}
 let reason=classes.contains("reason-or-purpose");let time=classes.contains("temporal");let how=classes.contains("method")||classes.contains("capability-or-method");let label_text=row["originalText"].as_str().unwrap_or("");
 if (reason as usize)+(time as usize)+(how as usize)>1{
  let options=classes.iter().map(|k|label(language,k)).collect::<Vec<_>>().join(" / ");let text=match language{"fr"=>format!("Pour « {label_text} », veux-tu préciser : {options} ?"),"de"=>format!("Meinst du zu „{label_text}“: {options}?"),"ja"=>format!("「{label_text}」について、{options} のどれですか？"),_=>format!("For “{label_text},” did you mean {options}?")};return Ok(Some(finish(s,row,witness,text,json!({"actualOriginalDemandClasses":classes,"actualCompetingDemandMeaningUnresolved":true,"actualDemandAnswerNotEstablished":true}),language)));
 }
 let source=original_scope_evidence(s,row,&classes,c)?;
 let already_temporal=original_contracts(row).any(|contract|contract["originalStructuralScopeGraph"]["actualScopedPragmaticDemandGraph"]["actualExactIndependentDemandOccurrences"].as_array().is_some_and(|v|demand_classes(v).contains("temporal")));
 if time&&already_temporal&&row["kind"]=="question"&&source.is_empty(){return Ok(None);}
 // The existing independently established read-only proof question has
 // its own actual explanation mechanism; temporal follow-ups are distinct.
 if matches!(row["kind"].as_str(),Some("question"|"document-question"))&&(reason||how)&&source.is_empty(){return Ok(None);}
 s.language=language.into();let mut paragraphs=Vec::<String>::new();
 for r in &source{let exact=r["actualOriginalRelatedClause"]["actualSourceAttributedDisplay"].as_str().unwrap_or("");if exact.is_empty(){continue;}let candidate=r["actualOriginalRelationCandidates"].as_array().into_iter().flatten().filter_map(|v|v["kind"].as_str()).collect::<Vec<_>>();
  let intro=if time{match language{"fr"=>"La portée temporelle indiquée dans la source originale :","de"=>"Der im ursprünglichen Auftrag genannte Zeitbezug:","ja"=>"元の発言で示された時間の条件：",_=>"The temporal qualification in the original request:"}}else if candidate.iter().all(|v|*v=="subordinate-intended-purpose")&&!candidate.is_empty(){match language{"fr"=>"Le but exprimé dans la demande originale :","de"=>"Der im ursprünglichen Auftrag ausgedrückte Zweck:","ja"=>"元の依頼に示された目的：",_=>"The purpose stated in the original request:"}}else{match language{"fr"=>"Le rapport explicatif exprimé dans la source originale :","de"=>"Die im ursprünglichen Auftrag ausgedrückte erklärende Beziehung:","ja"=>"元の発言で示された説明関係：",_=>"The explanation given in the original source:"}};
  paragraphs.push(format!("{intro} « {exact} »"));
  if r["actualAmbiguousOrNegatedOperatorScope"]==true{paragraphs.push(match language{"fr"=>"La relation admet encore plusieurs portées ; aucune intention certaine n’est établie.","de"=>"Die Beziehung lässt noch mehrere Lesarten zu; keine ist als sichere Absicht festgestellt.","ja"=>"この関係には複数の解釈があり、意図は確定していません。",_=>"The relationship still has competing readings; it does not establish a single certain intent."}.into());}
 }
 let mut routes=vec![];let mut steps=vec![];if how||reason{if let Some(record)=row["originalSource"].as_str().and_then(|src|goal_deliberation::guarded_goal_record(s,src,&row["identity"])){
  if record["knowledgeRevision"]==s.knowledge.revision&&record["independentSymbolicVerification"]["verified"]==true{for step in record["transitionPlan"].as_array().into_iter().flatten(){let Some(action)=step.get("action")else{continue;};let label=action.as_str().or_else(||action["label"].as_str()).or_else(||action["name"].as_str()).map(str::to_owned).unwrap_or_else(||action.to_string());steps.push(json!({"actualOriginalVerifiedRouteStep":step,"actualSourceActionDisplay":label,"actualExecutionNotPerformedByReview":true}));}}
  for route in record["alternatives"].as_array().into_iter().flatten().filter(|v|v["sourceProofGraph"]["independentProofVerified"]==true){routes.push(json!({"actualOriginalVerifiedRoute":route,"actualOriginalUnobservedPrerequisites":route["unobservedPrerequisites"],"actualCurrentRouteRevisionMatches":record["knowledgeRevision"]==s.knowledge.revision,"actualProofOfExternalExecutionNotEstablished":true}));}
 }}
 let mut work=grant["work"].as_u64().unwrap_or(0);let initial=work;let mut current=vec![];let mut realized=vec![];
 let (temporal,temporal_complete)=if time&&row["kind"]=="question"{temporal_event_evidence(s,row,grant,&mut work,c)?}else{(vec![],false)};
 for proof in &temporal{let atom=decode::<Atom>(&proof["actualTemporalRelation"],"exact contextual temporal relation")?;let event=proof["actualOriginalEventBindingScope"]["actualOriginalEventOccurrence"].as_str().unwrap_or("");let value=&proof["actualTemporalValue"];let rendered=value.as_str().map(|v|scoped_subject_label(s,v)).unwrap_or_else(||value.to_string());let relation=if atom.predicate=="event_argument"{"temporal-reference"}else if atom.predicate=="event_before"&&atom.arguments.first().and_then(Value::as_str)==Some(event){"before"}else if atom.predicate=="event_before"{"after"}else{"temporal-relation"};
  let phrase=match (language,relation){("fr","before")=>"avant",("fr","after")=>"après",("de","before")=>"vor",("de","after")=>"nach",("ja","before")=>"より前",("ja","after")=>"より後",(_,"before")=>"before",(_,"after")=>"after",("fr",_)=>"référence temporelle",("de",_)=>"Zeitbezug",("ja",_)=>"時間的な関連",_=>"temporal reference"};let event_surface=if work>0&&proof["actualOriginalEventBindingScope"]["actualOriginalEvaluationTime"]==json!(s.time){let mut local=grant.clone();local["work"]=json!(work);super::super::surface_graph::realize_event(s,event,&local,c)?.and_then(|v|v["text"].as_str().map(str::to_owned))}else{None};paragraphs.push(format!("{} — {phrase}: {rendered}",event_surface.unwrap_or_else(||format!("« {} »",proof["actualOriginalEventBindingScope"]["actualOriginalCurrentQuestionBinding"]))));
 }
 if how||reason&&source.is_empty(){for condition in row["conditions"].as_array().into_iter().flatten(){if work==0||c.load(Ordering::Acquire){break;}let Some(atom)=effective_condition(condition)else{continue;};let proof=super::super::condition_revalidation::evaluate(s,&atom,grant,&mut work,c)?.unwrap_or(Value::Null);let mut item=json!({"actualOriginalIntentCondition":condition,"actualCurrentIndependentNativeConditionProof":proof,"actualConditionEvidenceNotPrivateOwnerMotive":true});
  if proof["closureComplete"]==true&&proof["status"]=="supported"&&atom.validate(true).is_ok()&&work>0{let mut local=grant.clone();local["work"]=json!(work);if let Some(surface)=super::super::surface_graph::realize_multilingual(s,&atom,&local,c)?{if let Some(text)=surface["text"].as_str().filter(|v|!v.trim().is_empty()){realized.push(text.to_owned());}item["actualNativeConditionSurface"]=surface;}}
  current.push(item);
 }}
 if !steps.is_empty(){let intro=match language{"fr"=>"Étapes symboliques actuellement vérifiées, non exécutées :","de"=>"Aktuell symbolisch geprüfte, nicht ausgeführte Schritte:","ja"=>"現在論理的に検証された未実行の手順：",_=>"Currently verified symbolic steps, not executed actions:"};let list=steps.iter().enumerate().filter_map(|(i,r)|r["actualSourceActionDisplay"].as_str().map(|t|format!("{}. {t}",i+1))).collect::<Vec<_>>().join("\n");paragraphs.push(format!("{intro}\n{list}"));}
 if !routes.is_empty(){let intro=match language{"fr"=>"Des procédés natifs ont été vérifiés symboliquement. Une ancienne preuve n’établit pas à elle seule une capacité actuelle ; les conditions non observées restent des prérequis.","de"=>"Symbolische Vorgehensweisen wurden zuvor unabhängig belegt. Ein früherer Nachweis belegt keine aktuelle Fähigkeit; unbeobachtete Voraussetzungen bleiben offen.","ja"=>"以前に独立して検証された論理的な方法があります。以前の根拠だけでは現在の能力を示せず、未観測の前提条件も残ります。",_=>"There are previously independently verified symbolic routes. Earlier proof alone does not establish current capability, and unobserved prerequisites remain requirements."};paragraphs.push(intro.into());}
 if !realized.is_empty(){let intro=match language{"fr"=>"Éléments actuellement étayés :","de"=>"Aktuell belegte Umstände:","ja"=>"現在根拠がある条件：",_=>"What is currently established:"};paragraphs.push(format!("{intro} {}",realized.join("; ")));}
 let unresolved=if time{!temporal_complete}else if reason{source.is_empty()||source.iter().any(|r|r["actualAmbiguousOrNegatedOperatorScope"]==true)}else{steps.is_empty()};
 if unresolved{paragraphs.push(match (language,time,reason){
  ("fr",true,_)=>"Je n’ai pas de moment d’exécution ou d’échéance indépendamment établi ; l’heure de la conversation n’est pas cette information.",("de",true,_)=>"Ein Ausführungszeitpunkt oder Termin ist nicht unabhängig belegt; die Gesprächszeit ist kein solcher Nachweis.",("ja",true,_)=>"実行時刻や期限は独立して確認されていません。会話の時刻はその根拠ではありません。",(_,true,_)=>"I don't have an independently established execution time or deadline; the conversation time is not that evidence.",
  ("fr",_,true)=>"Le motif que vous avez attribué à cet objectif n’est pas établi dans les sources conservées.",("de",_,true)=>"Ein von dir geäußerter Grund für dieses Ziel ist in den erhaltenen Quellen nicht festgestellt.",("ja",_,true)=>"この目標についてあなたが示した理由は、保持された根拠からは確定していません。",(_,_,true)=>"The retained sources don't establish a reason you gave for choosing this objective.",
  ("fr",_,_)=>"La capacité ou la méthode complète n’est pas démontrée pour cet objectif.",("de",_,_)=>"Die vollständige Fähigkeit oder Methode ist für dieses Ziel nicht nachgewiesen.",("ja",_,_)=>"この目標に対する完全な能力や方法は実証されていません。",_=>"The complete capability or method for this objective is not independently established."}.into());}
 let text=format!("« {label_text} »\n{}",paragraphs.join("\n\n"));let receipt=json!({"actualOriginalDemandClasses":classes,"actualReopenedOriginalPurposeOrTemporalSources":source,"actualRetainedIndependentSymbolicRoutes":routes,"actualCurrentlyVerifiedProposedSteps":steps,"actualCurrentConditionEvidence":current,"actualExactPreviousEventTemporalEvidence":temporal,"actualAllPriorEventBindingsHaveCurrentTemporalProof":temporal_complete,"actualDemandAnswerNotFullyEstablished":unresolved,"actualNoConversationTimestampAsEventTime":true,"actualNoPrivateOwnerMotiveInferred":true,"actualNoOldGoalReexecutionAuthorized":true});
 let used=initial.saturating_sub(work);if used>0{experience(s,"language.native-contextual-pragmatic-demand",used,None,Value::Null);}Ok(Some(finish(s,row,witness,text,receipt,language)))
}
