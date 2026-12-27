//! Factorized source lexical interpretation domains. A grammatical parse
//! connects exact source occurrences, not word strings. Whole phrase and
//! head senses coexist. Exact lexical frames support syntactic alternatives;
//! absence of a frame is unknown rather than exclusion.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

fn role(rel:&str)->&str{match rel{
 "nsubj:pass"|"csubj:pass"=>"undergoer-candidate",
 "obl:agent"=>"actor-candidate",
 "nsubj"|"csubj"=>"subject",
 "obj"=>"direct-object",
 "iobj"=>"indirect-object",
 _=>rel
}}
fn occurrence(row:&Value)->String{json!([row["originalSourceSpan"],row["originalSurface"]]).to_string()}
fn sense_domains(row:&Value)->Value{
 let mut senses=BTreeMap::<String,Value>::new();
 for r in row["originalLexicalConceptAlternatives"].as_array().into_iter().flatten(){
  let key=json!(["head",r["englishSourceSynset"],r["sourceLemma"],r["unmappedOriginalForeignSense"]]).to_string();
  senses.insert(key,json!({"originalEnglishSynset":r["englishSourceSynset"],"originalInterlingualConcept":r["sharedInterlingualConcept"],"sourceLemma":r["sourceLemma"],"sourceLexicalRoleDomain":r["actualOriginalVerbFrameDomain"],"unmappedOriginalForeignSense":r["unmappedOriginalForeignSense"],"actualOriginalForeignUnmappedSenseInventoryUnavailable":r["actualOriginalForeignUnmappedSenseInventoryUnavailable"],"scope":"head"}));
 }
 let phrase=&row["actualOriginalWholePhraseHypothesis"];
 for r in phrase["originalWholePhraseLexicalConceptAlternatives"].as_array().into_iter().flatten(){
  let key=json!(["whole-phrase",r["englishSourceSynset"],r["sourceLemma"],r["unmappedOriginalForeignSense"]]).to_string();
  senses.insert(key,json!({"originalEnglishSynset":r["englishSourceSynset"],"originalInterlingualConcept":r["sharedInterlingualConcept"],"sourceLemma":r["sourceLemma"],"sourceLexicalRoleDomain":r["actualOriginalVerbFrameDomain"],"unmappedOriginalForeignSense":r["unmappedOriginalForeignSense"],"actualOriginalForeignUnmappedSenseInventoryUnavailable":r["actualOriginalForeignUnmappedSenseInventoryUnavailable"],"scope":"whole-phrase","originalPhraseComponents":phrase["originalPhraseComponents"]}));
 }
 json!({"originalSourceSpan":row["originalSourceSpan"],"originalSurface":row["originalSurface"],"actualOriginalConceptAlternatives":senses.into_values().collect::<Vec<_>>(),"sourceSenseInventoryComplete":row["actualSourceSenseInventoryComplete"],"wholePhraseInventoryComplete":phrase["actualSourceSenseInventoryComplete"],"occurrenceIdentityEstablished":false,"senseSelected":false})
}
fn shape_support(domain:&Value,arity:usize)->Value{
 let mut support=BTreeSet::new();let mut unknown=BTreeSet::new();
 for row in domain["actualOriginalConceptAlternatives"].as_array().into_iter().flatten(){
  let Some(id)=row["originalEnglishSynset"].as_str()else{continue;};
  let codes=row["sourceLexicalRoleDomain"]["originalFrameCodes"].as_array();
  if codes.is_some_and(|v|v.iter().filter_map(Value::as_str).any(|code|if arity==2{code.starts_with("vt")}else if arity==1{code.starts_with("vi")}else{false})){support.insert(id.to_owned());}else{unknown.insert(id.to_owned());}
 }
 json!({"actualSourceGrammarWitnessConcepts":support,"sourceGrammarCoverageUnestablishedConcepts":unknown,"originalSyntacticParticipantCount":arity,"roleFrameAbsenceNotContradiction":true,"semanticRoleEquivalenceNotEstablished":true})
}
pub(super) fn project(frames:&[Value])->Value{
 let mut occurrences=BTreeMap::new();let mut constraints=Vec::new();
 for frame in frames{
  let pred=&frame["predicate"];let key=occurrence(pred);let d=sense_domains(pred);occurrences.entry(key.clone()).or_insert_with(||d.clone());
  let mut args=Vec::new();let mut subject=false;let mut obj=false;let mut passive=false;
  for row in frame["argumentRoles"].as_array().into_iter().flatten(){
   let id=occurrence(row);occurrences.entry(id.clone()).or_insert_with(||sense_domains(row));let rel=row["predictedDependencyRole"].as_str().unwrap_or("");
   subject|=matches!(rel,"nsubj"|"csubj"|"nsubj:pass"|"csubj:pass");obj|=matches!(rel,"obj"|"obl:agent");passive|=matches!(rel,"nsubj:pass"|"csubj:pass"|"obl:agent");
   args.push(json!({"sourceOccurrence":id,"originalDependencyRole":rel,"candidateNormalizedRole":role(rel)}));
  }
  constraints.push(json!({"predicateOccurrence":key,"argumentOccurrenceRoles":args,"actualOriginalGrammaticalFrameSupport":shape_support(&d,(subject as usize)+(obj as usize)),"passiveRoleAlternationCandidate":passive,"originalParentRelation":frame["predictedParentRelation"],"sourceRoleFactorsNotWorldRelationProof":true}));
 }
 json!({"schema":"asterion.control.source-factorized-concept-roles/1","originalOccurrenceDomains":occurrences,"actualRelationalRoleConstraints":constraints,"independentAlternativesNotCartesianExpanded":true,"sourceLexicalIdentityNotEntityIdentity":true,"sourceSenseSelectionEstablished":false})
}
