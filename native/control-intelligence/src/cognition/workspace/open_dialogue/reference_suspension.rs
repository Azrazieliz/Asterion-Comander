//! Retain a completely parsed, evidence-backed question when just one referent
//! is still unknown. Its source predicate need not be in a fixed vocabulary.
//! This is an unexecuted reading under a bound variable; candidate truth is
//! never used to guess the owner’s referent. A reply is checked by reparsing
//! the original bytes with the selected referent in the original discourse.
use super::*;
const FIELD:&str="originalUnresolvedSourceFrame";
fn graphs<'a>(base:&'a Value,lattice:&'a Value)->impl Iterator<Item=(usize,&'a Value)>{
 std::iter::once(base).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate()
}
pub(super) fn offer(s:&mut Interaction,m:&control_language_structure::StructureModel,base:&Value,lattice:&Value,memory:u64,cancel:&AtomicBool,lex:&mut LexicalRecovery,already_unresolved:Option<&Value>)->Result<bool,String>{
 // If the caller has no discourse referents, no suspended reading is possible.
 if s.discourse["focus"].as_array().is_none_or(|v|v.is_empty())||!s.text.trim_end().ends_with('?'){return Ok(false);}
 let independent=already_unresolved.and_then(|d|dialogue::contrastive_source_question_template(s,d));
 let mut unique=BTreeMap::new();
 for (rank,g) in graphs(base,lattice){
  for r in derive_scoped(s,m,g,rank,memory,true,true,cancel,lex)?{
   if !structurally_admitted(&r)||r["meaning"]["act"]!="query"||r["unresolvedReference"].is_null()||r["unresolvedReference"]["options"].as_array().is_none_or(|v|v.len()<2){continue;}
   if independent.as_ref().is_some_and(|v|v["templateAtoms"]!=r["meaning"]["atoms"]){continue;}
   let key=json!([r["meaning"]["atoms"],r["unresolvedReference"],r["sourceRoles"]]).to_string();unique.entry(key).or_insert(r);
  }
 }
 if unique.len()!=1{return Ok(false);}let r=unique.into_values().next().unwrap();let mut detail=r["unresolvedReference"].clone();
 if let Some(old)=already_unresolved{
  // Do not replace a real symbolic ambiguity with a differently localized
  // open-structure hypothesis. Require identical participants AND role.
  if ["kind","slot","mention","options"].iter().any(|k|old[*k]!=detail[*k]){return Ok(false);}
 }
 detail[FIELD]=json!({"schema":"asterion.control.original-open-reference-suspension/1","originalSource":s.source,"allOriginallyParsedReferences":detail["options"],"textFingerprint":digest("control.open-reference-source",&json!(&s.text))?,"queryTemplate":r["meaning"],"originalSemanticRoleSpans":r["sourceRoles"],"originalLexicalEvidence":r["lexicalEvidence"],"sourceTokensCovered":r["sourceTokensCovered"],"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 if let Some(agreement)=independent{detail[FIELD]["independentContrastiveQuestionReading"]=agreement;}
 answer_invariance::stage(s,&r,&detail)?;Ok(true)
}
pub(crate) fn revalidate(s:&Interaction,pending:&Value,choice:&Value,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let detail=&pending["detail"];let frame=&detail[FIELD];
 if frame["schema"]!="asterion.control.original-open-reference-suspension/1"||frame["originalSource"]!=pending["requestSource"]||frame["textFingerprint"]!=digest("control.open-reference-source",&json!(&s.text))?{return Ok(None);}
 let Some(slot)=detail["slot"].as_u64().filter(|v|*v<2).map(|v|v as usize)else{return Ok(None);};
 let mut expected=frame["queryTemplate"].clone();if expected["act"]!="query"||expected["atoms"].as_array().is_none_or(|a|a.len()!=1)||expected["atoms"][0]["arguments"][slot]["var"]!=format!("unresolved_reference_{slot}"){return Ok(None);}
 if choice["mention"]!=detail["mention"]||choice["slot"]!=detail["slot"]||!detail["options"].as_array().is_some_and(|v|v.contains(&choice["value"]))||!choice["value"].is_string(){return Ok(None);}
 expected["atoms"][0]["arguments"][slot]=choice["value"].clone();
 let witnessed=&frame["independentContrastiveQuestionReading"];
 let independent=if witnessed.is_object(){if witnessed["schema"]!="asterion.control.independent-contrastive-question-reading/1"||witnessed["originalQuestionFingerprint"]!=frame["textFingerprint"]||witnessed["slot"]!=detail["slot"]||witnessed["templateAtoms"]!=frame["queryTemplate"]["atoms"]||witnessed["everyOriginalOptionRecomposed"]!=frame["allOriginallyParsedReferences"]{return Ok(None);}
  let Some(replayed)=dialogue::plain_query_atoms(s)else{return Ok(None);};if replayed!=expected["atoms"]{return Ok(None);}Some(replayed)
 }else{None};
 let newly=if control_language_structure::embedded::loaded(){0}else{control_language_structure::embedded::RESIDENT_BYTES};let m=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let budget=memory.saturating_sub(newly);let base=control_language_structure::analyze(m,&s.text,budget,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(m,&s.text,6,8,budget/4,cancel)?;let mut lex=LexicalRecovery::new(budget);let mut meanings=BTreeSet::new();let mut witness=None;
 for(rank,g)in graphs(&base,&lattice){for r in derive_scoped(s,m,g,rank,budget,true,false,cancel,&mut lex)?{
  if !structurally_admitted(&r)||independent.as_ref().is_some_and(|v|v!=&r["meaning"]["atoms"]){continue;}meanings.insert(r["meaning"].to_string());
  if r["meaning"]==expected&&r["sourceRoles"]==frame["originalSemanticRoleSpans"]&&r["lexicalEvidence"]==frame["originalLexicalEvidence"]{witness=Some(r);}
 }}
 if meanings.len()!=1{return Ok(None);}let Some(r)=witness else{return Ok(None);};
 expected["openSourceAdmission"]=json!({"completeSourceCoverage":true,"independentStructuralWitness":true,"originalSource":frame["originalSource"],"sourceSemanticRoleSpans":r["sourceRoles"],"reparsedOriginalQuestion":true,"choiceDidNotAssertWorldFact":true,"sourceLexicalEvidence":r["lexicalEvidence"],"externalEffectsAuthorized":false});Ok(Some(expected))
}

#[path="reference_suspension/answer_invariance.rs"] mod answer_invariance;
pub(crate) use answer_invariance::finish as finish_answer_invariance;

/// Reuse native source roles for an ambiguity the older fixed conversational
/// grammar already detected. This makes the common-answer reasoning available
/// to both acquired and familiar predicates, without guessing word meanings.
pub(crate) fn from_symbolic(s:&mut Interaction,detail:&Value,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !s.objective_analysis_authorized||!registered_utterance(&s.source)||!s.text.trim_end().ends_with('?')||!s.meaning.is_null()||detail["kind"]!="reference-resolution"||detail["options"].as_array().is_none_or(|v|!(2..=12).contains(&v.len())){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let newly=if control_language_structure::embedded::loaded(){0}else{control_language_structure::embedded::RESIDENT_BYTES};let m=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};
 let budget=memory.saturating_sub(newly);if budget<12<<20{return Ok(false);}
 let result=(||{let base=control_language_structure::analyze(m,&s.text,budget,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(m,&s.text,6,8,budget/4,cancel)?;let mut lex=LexicalRecovery::new(budget);offer(s,m,&base,&lattice,budget,cancel,&mut lex,Some(detail))})();
 match result{Err(e)if e.starts_with("E_RESOURCE")=>Ok(false),other=>other}
}

/// A useful owner answer can leave two referents but settle the original
/// question. Re-read the actual original words, not the words "yes"/"no".
/// Only the observation's verified branch may narrow exactly the original
/// witness; neither a likely answer nor a client-supplied template selects
/// the entity. The following turn still runs normal reasoning and proof replay.
pub(crate) fn narrow_after_observation(s:&mut Interaction,pending:&Value,next:&Value,observation:&Value,roots:&BTreeSet<String>,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let frame=&next[FIELD];let(Some(text),Some(origin),Some(kept),Some(previous),Some(all))=(pending["text"].as_str(),pending["requestSource"].as_str(),next["options"].as_array(),pending["detail"]["options"].as_array(),frame["allOriginallyParsedReferences"].as_array())else{return Ok(false);};
 if !s.objective_analysis_authorized||!registered_utterance(origin)||!registered_utterance(&s.source)||text.len()>16384||frame["originalSource"]!=origin||frame["textFingerprint"]!=digest("control.open-reference-source",&json!(text))?||kept.len()<2||kept.len()>=previous.len()||!kept.iter().all(|k|k.is_string()&&previous.contains(k)&&all.contains(k))||observation["narrowedAlternatives"]!=next["options"]||observation["replySource"]!=s.source{return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let newly=if control_language_structure::embedded::loaded(){0}else{control_language_structure::embedded::RESIDENT_BYTES};let m=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};
 let budget=memory.saturating_sub(newly);if budget<12<<20{return Ok(false);}let reply=std::mem::replace(&mut s.text,text.to_owned());let reply_source=std::mem::replace(&mut s.source,origin.to_owned());
 let attempt=(||->Result<Option<Value>,String>{let graph=control_language_structure::analyze(m,&s.text,budget,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(m,&s.text,6,8,budget/4,cancel)?;let mut lex=LexicalRecovery::new(budget);let mut readings=BTreeMap::new();
  for(rank,g)in graphs(&graph,&lattice){for r in derive_scoped(s,m,g,rank,budget,true,true,cancel,&mut lex)?{
   if !structurally_admitted(&r)||r["meaning"]["act"]!="query"{continue;}let k=json!([r["meaning"],r["sourceRoles"],r["unresolvedReference"]]).to_string();readings.entry(k).or_insert(r);
  }}
  if readings.len()!=1{return Ok(None);}let mut r=readings.into_values().next().unwrap();
  if r["meaning"]!=frame["queryTemplate"]||r["sourceRoles"]!=frame["originalSemanticRoleSpans"]||r["lexicalEvidence"]!=frame["originalLexicalEvidence"]||r["sourceTokensCovered"]!=frame["sourceTokensCovered"]||r["unresolvedReference"]["options"]!=frame["allOriginallyParsedReferences"]||["slot","mention","kind"].iter().any(|k|r["unresolvedReference"][*k]!=next[*k]){return Ok(None);}
  r["unresolvedReference"]["options"]=json!(kept);Ok(Some(r))
 })();
 s.source=reply_source;s.text=reply;
 let r=match attempt{Ok(Some(v))=>v,Ok(None)=>return Ok(false),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};
 answer_invariance::stage(s,&r,next)?;s.meaning["originalClarifiedText"]=json!(text);s.meaning["originalClarifiedSource"]=json!(origin);s.meaning["narrowingObservation"]=observation.clone();s.meaning["referenceSources"]=json!(roots);
 if let Some(d)=s.discourse.as_object_mut(){d.remove("clarification");}Ok(true)
}
