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
pub(super) fn offer(s:&mut Interaction,m:&control_language_structure::StructureModel,base:&Value,lattice:&Value,memory:u64,cancel:&AtomicBool,lex:&mut LexicalRecovery)->Result<bool,String>{
 // If the caller has no discourse referents, no suspended reading is possible.
 if s.discourse["focus"].as_array().is_none_or(|v|v.is_empty())||!s.text.trim_end().ends_with('?'){return Ok(false);}
 let mut unique=BTreeMap::new();
 for (rank,g) in graphs(base,lattice){
  for r in derive_scoped(s,m,g,rank,memory,true,true,cancel,lex)?{
   if !structurally_admitted(&r)||r["meaning"]["act"]!="query"||r["unresolvedReference"].is_null(){continue;}
   let key=json!([r["meaning"]["atoms"],r["unresolvedReference"],r["sourceRoles"]]).to_string();unique.entry(key).or_insert(r);
  }
 }
 if unique.len()!=1{return Ok(false);}let r=unique.into_values().next().unwrap();let mut detail=r["unresolvedReference"].clone();
 detail[FIELD]=json!({"schema":"asterion.control.original-open-reference-suspension/1","originalSource":s.source,"textFingerprint":digest("control.open-reference-source",&json!(&s.text))?,"queryTemplate":r["meaning"],"originalSemanticRoleSpans":r["sourceRoles"],"originalLexicalEvidence":r["lexicalEvidence"],"sourceTokensCovered":r["sourceTokensCovered"],"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 dialogue::offer_open_reference(s,detail,memory,cancel)?;Ok(true)
}
pub(crate) fn revalidate(s:&Interaction,pending:&Value,choice:&Value,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let detail=&pending["detail"];let frame=&detail[FIELD];
 if frame["schema"]!="asterion.control.original-open-reference-suspension/1"||frame["originalSource"]!=pending["requestSource"]||frame["textFingerprint"]!=digest("control.open-reference-source",&json!(&s.text))?{return Ok(None);}
 let Some(slot)=detail["slot"].as_u64().filter(|v|*v<2).map(|v|v as usize)else{return Ok(None);};
 let mut expected=frame["queryTemplate"].clone();if expected["act"]!="query"||expected["atoms"].as_array().is_none_or(|a|a.len()!=1)||expected["atoms"][0]["arguments"][slot]["var"]!=format!("unresolved_reference_{slot}"){return Ok(None);}
 if choice["mention"]!=detail["mention"]||choice["slot"]!=detail["slot"]||!detail["options"].as_array().is_some_and(|v|v.contains(&choice["value"]))||!choice["value"].is_string(){return Ok(None);}
 expected["atoms"][0]["arguments"][slot]=choice["value"].clone();
 let newly=if control_language_structure::embedded::loaded(){0}else{control_language_structure::embedded::RESIDENT_BYTES};let m=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let budget=memory.saturating_sub(newly);let base=control_language_structure::analyze(m,&s.text,budget,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(m,&s.text,6,8,budget/4,cancel)?;let mut lex=LexicalRecovery::new(budget);let mut meanings=BTreeSet::new();let mut witness=None;
 for(rank,g)in graphs(&base,&lattice){for r in derive_scoped(s,m,g,rank,budget,true,false,cancel,&mut lex)?{
  if !structurally_admitted(&r){continue;}meanings.insert(r["meaning"].to_string());
  if r["meaning"]==expected&&r["sourceRoles"]==frame["originalSemanticRoleSpans"]&&r["lexicalEvidence"]==frame["originalLexicalEvidence"]{witness=Some(r);}
 }}
 if meanings.len()!=1{return Ok(None);}let Some(r)=witness else{return Ok(None);};
 expected["openSourceAdmission"]=json!({"completeSourceCoverage":true,"independentStructuralWitness":true,"originalSource":frame["originalSource"],"sourceSemanticRoleSpans":r["sourceRoles"],"reparsedOriginalQuestion":true,"choiceDidNotAssertWorldFact":true,"sourceLexicalEvidence":r["lexicalEvidence"],"externalEffectsAuthorized":false});Ok(Some(expected))
}
