//! Optional independent read-only inquiry over the original canonical
//! conversation meaning and the current shared proof memory. A new source
//! may settle an earlier unresolved question without the owner asking again.
//! Nothing here obtains new data, asserts facts or satisfies the current goal.
use super::*;
use crate::cognition::semantic::meaning_graph::{Admission,Expression,SpeechForce,ScopeMode,Modality};
fn proof_refs(s:&Interaction,live:&Live,proof:&Value,old:&BTreeSet<String>,time:Option<i64>,remaining:&mut u64,c:&AtomicBool)->Result<Option<(BTreeSet<String>,Vec<Value>,Vec<Atom>,BTreeSet<String>)>,String>{
 let mut roots=BTreeSet::<String>::new();let mut refs=BTreeMap::<String,Value>::new();let mut statements=BTreeMap::<String,Atom>::new();let mut witness_ids=BTreeSet::new();let mut newly_relevant=false;
 for node in proof["actualProofNodes"].as_array().into_iter().flatten(){for row in node["proof"]["proofs"].as_array().into_iter().flatten(){let actual=&row["actualCurrentProof"];if actual["closureComplete"]!=true{return Ok(None);}
  for witness in actual["positive"].as_array().into_iter().flatten().chain(actual["negative"].as_array().into_iter().flatten()){
   stop(c)?;if *remaining==0{return Ok(None);}*remaining-=1;let Ok(atom)=serde_json::from_value::<Atom>(witness["atom"].clone())else{return Ok(None);};let Some(id)=witness["belief"].as_str()else{return Ok(None);};let sources=strings(&witness["sources"]);
   if sources.is_empty()||!sources.is_subset(&live.roots)||atom.validate(true).is_err(){return Ok(None);}
   let Some(b)=s.knowledge.live_relation_beliefs(&atom.predicate,atom.arguments.len(),time).find(|b|b.id==id&&b.atom==atom&&b.sources==sources&&!b.epistemic.conditional())else{return Ok(None);};
   roots.extend(sources.iter().cloned());witness_ids.insert(id.to_owned());statements.entry(atom.key()).or_insert(atom);
   if sources.contains(&s.source){newly_relevant=true;}
   for root in &sources{if !live.reviewed_roots.contains(root){continue;}for base in &b.bases{if *remaining==0{return Ok(None);}*remaining-=1;let Some(r)=live.proof_ref(root,base)else{continue;};
     if !old.contains(root){newly_relevant=true;}refs.insert(hash(&r),r);
   }}
  }
 }}
 if !newly_relevant||witness_ids.is_empty(){return Ok(None);}
 Ok(Some((roots,refs.into_values().collect(),statements.into_values().collect(),witness_ids)))
}
fn wording(language:&str,status:&str)->(&'static str,&'static str){match(language,status){
 ("fr","supported")=>("Les éléments actuels permettent de répondre positivement à une question précédente.","Le raisonnement s’appuie notamment sur :"),
 ("fr","refuted")=>("Les éléments actuels permettent de répondre négativement à une question précédente.","Le raisonnement s’appuie notamment sur :"),
 ("fr",_)=>("Une question précédente présente maintenant des preuves contradictoires.","Voici un élément pertinent :"),
 ("de","supported")=>("Die aktuellen Belege erlauben eine positive Antwort auf eine frühere Frage.","Ein Grund dafür ist:"),
 ("de","refuted")=>("Die aktuellen Belege erlauben eine negative Antwort auf eine frühere Frage.","Ein Grund dafür ist:"),
 ("de",_)=>("Zu einer früheren Frage liegen jetzt widersprüchliche Belege vor.","Ein relevanter Hinweis ist:"),
 ("ja","supported")=>("以前の質問に対して、現在の証拠から肯定的な答えが得られます。","根拠の一つは："),
 ("ja","refuted")=>("以前の質問に対して、現在の証拠から否定的な答えが得られます。","根拠の一つは："),
 ("ja",_)=>("以前の質問について、現在は相反する根拠があります。","関連する根拠の一つは："),
 (_,"supported")=>("The current evidence supports a positive answer to an earlier question.","Part of the supporting reasoning is:"),
 (_,"refuted")=>("The current evidence supports a negative answer to an earlier question.","Part of the supporting reasoning is:"),
 _=>("There is now conflicting evidence about an earlier question.","One relevant part of the evidence is:")}}
pub(super) fn needs(s:&Interaction,live:&Live,previous_presence:&[Value],grant:&Value,c:&AtomicBool,answer:&str)->Result<(Vec<Need>,BTreeMap<String,Value>),String>{
 let mut result=vec![];let mut proofs=BTreeMap::new();
 if s.phase!="done"||!matches!(s.language.as_str(),"en"|"fr"|"de"|"ja")||s.plan["kind"].is_string()||s.evidence.source_packet_lease().is_none(){return Ok((result,proofs));}
 let rows=dialogue::live_question_receipts(s);if rows.is_empty(){return Ok((result,proofs));}
 let prior_reviewed=previous_presence.iter().flat_map(|r|strings(&r["actualReviewedPerceptualRoots"]).into_iter().chain(strings(&r["actualProposedInitiativeSourceRoots"]))).filter(|r|live.reviewed_roots.contains(r)).collect::<BTreeSet<_>>();
 let Some(graph)=meaning_context::retained(s)?else{return Ok((result,proofs));};let mut remaining=grant["work"].as_u64().unwrap_or(4096)/12;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/32;
 for row in rows{stop(c)?;if remaining<16{break;}remaining-=1;
  let Some(source)=row["originalSource"].as_str()else{continue;};let prior=row["verifiedAnswerStatus"].as_str().unwrap_or("");if !matches!(prior,"unknown"|"conditional"|"supported"|"refuted"|"inconsistent"){continue;}
  let Some((lo,hi))=row["originalUtteranceByteSpan"][0].as_u64().zip(row["originalUtteranceByteSpan"][1].as_u64())else{continue;};
  let eligible=graph.alternatives.iter().filter(|a|matches!(a.admission,Admission::IndependentlyAdmitted|Admission::CompetingCompleteReading)&&graph.sources.get(&a.original_source_pin).is_some_and(|p|p.root==source&&p.modality==Modality::OwnerUtterance&&p.original_byte_span==Some([lo,hi]))).collect::<Vec<_>>();
  let distinct=eligible.iter().map(|a|a.expression.as_str()).collect::<BTreeSet<_>>();if distinct.len()!=1||!eligible.iter().any(|a|a.admission==Admission::IndependentlyAdmitted){continue;}let root=*distinct.first().unwrap();let Some(n)=graph.expressions.get(root)else{continue;};
  if n.scope.project_identity!=meaning_context::project_identity(s)||n.scope.mode!=ScopeMode::NativeContext||!matches!(&n.expression,Expression::Speech{force:SpeechForce::Question,..}){continue;}
  if n.source_pins.iter().any(|id|graph.sources.get(id).is_none_or(|p|!live.roots.contains(&p.root))){continue;}
  let mut old=strings(&row["sourceRoots"]);old.extend(prior_reviewed.iter().cloned());let current_utterance=s.source.as_str();
  // Avoid a new full proof replay when the current shared source has no
  // relevant newly available native witness. Exact semantic query atoms
  // are the index demand, not lexical overlap with the current utterance.
  let Some((_,atoms))=graph.exact_native_query(root)else{continue;};if atoms.is_empty()||atoms.iter().any(|a|a.validate(true).is_err()){continue;}
  let mut fresh=false;for atom in &atoms{for b in s.knowledge.live_relation_beliefs(&atom.predicate,atom.arguments.len(),n.scope.time){if remaining==0{break;}remaining-=1;if b.epistemic.conditional()||!(b.atom==*atom||b.atom==atom.opposite()){continue;}if b.sources.contains(current_utterance)||b.sources.iter().any(|r|live.reviewed_roots.contains(r)&&!old.contains(r)){fresh=true;break;}}if fresh{break;}}
  if !fresh{continue;}
  let Some((support,proof,cursor))=graph.evaluate_ground_dag(root,&s.knowledge,n.scope.time,None,&mut remaining,c)?else{continue;};let status=support.status();if cursor.is_some()||proof["boundedIncomplete"]!=false||status==prior||!matches!(status,"supported"|"refuted"|"inconsistent"){continue;}
  let Some((mut roots,refs,statements,witnesses))=proof_refs(s,live,&proof,&old,n.scope.time,&mut remaining,c)?else{continue;};
  roots.insert(source.into());roots.insert(s.source.clone());let key=need_key("native-live-memory-proof-reassessment",source,&json!([root,status,witnesses]));
  let mut surface=None;for atom in statements{stop(c)?;if remaining<8{break;}remaining-=8;let mut local=grant.clone();local["work"]=json!(remaining.min(512));local["memoryBytes"]=json!(grant["memoryBytes"]);let v=match dialogue::realize_document_conclusion_receipt(s,&json!(atom),&local,c){Ok(Some(v))=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),_=>continue};let Some(t)=v["text"].as_str().filter(|v|!v.trim().is_empty()&&!answer.contains(v.trim()))else{continue;};surface=Some((t.trim().to_owned(),v));break;}
  let Some((surface,leaf))=surface else{continue;};let (intro,evidence)=wording(&s.language,status);let text=format!("{intro} {evidence} {surface}");
  let locale=if matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){s.language.as_str()}else{"en"};
  let context=json!({"actualPreviousQuestionSource":source,"actualNativeCanonicalGoalExpression":root,"actualOriginalSourceRoots":roots,"actualIndependentlyCurrentWitnesses":witnesses});
  let fragments=vec![super::super::source_speech_expression::generated_source_language_fragment(intro,locale),super::super::source_speech_expression::generated_source_language_fragment(evidence,locale),leaf];
  let speech=super::super::source_speech_expression::source_explanation_language_map(&text,&fragments,&[json!({"text":surface,"origin":context,"actualPronunciationContextLanguage":locale})],&context);
  let receipt=json!({"actualPreviousQuestionSource":source,"actualOriginalQuestionSpan":[lo,hi],"actualOriginalQuestionReceiptDigest":row["digest"],"actualNativeCanonicalGoalExpression":root,"actualPriorAnswerStatus":prior,"actualCurrentAnswerStatus":status,"actualGroundBooleanProof":proof,"actualIndependentlyCurrentWitnesses":witnesses,"actualOriginalSourceRoots":roots,"actualExactReviewedSourceFactReferences":refs,"actualSurfaceLanguage":locale,"actualInitiativeSpeechPresentation":speech,"actualOwnerSourceAttributionNotNewIndependentObservation":true,"actualOriginalCurrentObjectiveFulfillmentUnchanged":true,"newCaptureOrExternalExecutionAuthorized":false});
  if crate::cognition::engineering::resident_bytes(&receipt)?.saturating_mul(2)>memory{continue;}
  proofs.insert(key.clone(),receipt);result.push(Need{key,source:source.into(),text,kind:"native-live-memory-proof-reassessment".into(),roots,refs,score:12});
  // Optional foreground initiative should compete on one complete proof,
  // not delay the current core response by re-running every older question.
  break;
 }
 Ok((result,proofs))
}
