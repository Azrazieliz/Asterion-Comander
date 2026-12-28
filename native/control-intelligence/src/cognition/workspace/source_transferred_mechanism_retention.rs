//! A destination rule becomes reusable through independent current
//! source behavior, not by inheriting its origin's qualification. Retain
//! exact value-free executable rules only after two different destination
//! input/outcome cohorts validate the same frozen program. Prior qualified
//! mechanism witnesses and contrary destination comparisons remain intact.
use super::*;
use std::collections::{BTreeMap,BTreeSet};
use serde_json::{json,Value};
fn value_free(v:&Value)->bool{
 if v.as_object().is_some_and(|o|o.len()==1&&o.get("var").is_some_and(Value::is_string)){return true;}
 match v{Value::Array(a)=>a.iter().all(value_free),Value::Object(o)=>o.values().all(value_free),_=>false}
}
pub(super) fn portable_candidate(rule:&Rule,program:&str)->bool{
 std::iter::once(&rule.conclusion).chain(rule.premises.iter()).all(|a|a.arguments.iter().all(value_free))&&
 crate::cognition::semantic::rule_program::reopen_qualified_rule(rule,program).is_ok()
}
pub(super) fn consolidate(rows:&mut BTreeMap<String,Value>){
 let mut groups=BTreeMap::<String,Vec<Value>>::new();
 for row in rows.values(){
  if row["kind"]!="native-inductive-rule-outcome"||row["independentQualificationEstablished"]!=true||row["externalEffectsAuthorized"]!=false||row["historicalValuesRetained"]!=false{continue;}
  let e=&row["originalEvidenceReceipt"];let Some(program)=e["actualFreshCurrentProgramDigest"].as_str().filter(|x|hex(x))else{continue;};
  let Ok(rule)=serde_json::from_value::<Rule>(e["actualFrozenDestinationValueFreeRule"].clone())else{continue;};if !portable_candidate(&rule,program){continue;}
  if !matches!(row["epistemicState"].as_str(),Some("independently-observed-conditional-mechanism-comparison"|"contradicted-on-current-observations")){continue;}
  groups.entry(program.into()).or_default().push(row.clone());
 }
 for(program,mut observations)in groups{
  observations.sort_by_key(|r|r["witnessDigest"].to_string());
  let mut support=Vec::<Value>::new();let mut negative=Vec::new();let mut full_content=BTreeSet::<String>::new();let mut roots=BTreeSet::new();let mut case_inputs=BTreeSet::<String>::new();let mut fresh_lineage=BTreeSet::<String>::new();
  for r in &observations{
   let e=&r["originalEvidenceReceipt"];let input=pins(&e["actualCurrentDestinationInputContentPins"]);let held=pins(&e["actualIndependentDestinationOutcomeContentPins"]);let original=pins(&e["actualHistoricalOriginContentPins"]);
   if input.is_empty()||held.is_empty()||original.is_empty()||!input.is_disjoint(&held)||!input.is_disjoint(&original)||!held.is_disjoint(&original){continue;}
   let Some(compare)=e["actualCompactIndependentOutcomeComparisons"].as_array().and_then(|a|a.first())else{continue;};
   let Some(input_digest)=compare["exactOriginalInputRelationDigest"].as_str().filter(|p|hex(p))else{continue;};
   if compare["actualPredictionMatched"]!=true{negative.push(r["witnessDigest"].clone());continue;}
   if compare["actualFrozenCandidatePrediction"]!=true||compare["actualObservedOutcomePolarity"]!=true||case_inputs.contains(input_digest){continue;}
   let lineage=input.union(&held).cloned().collect::<BTreeSet<_>>();if !lineage.is_disjoint(&fresh_lineage){continue;}
   case_inputs.insert(input_digest.into());fresh_lineage.extend(lineage);full_content.extend(original);full_content.extend(input);full_content.extend(held);roots.extend(strings(&r["sourceDependencies"]));
   support.push(r.clone());
  }
  // Existing incumbents are never revoked here. A new measured challenger
  // with an observed contradiction remains a scoped candidate.
  if support.len()<2||!negative.is_empty(){continue;}
  let first=&support[0]["originalEvidenceReceipt"];let Ok(rule)=serde_json::from_value::<Rule>(first["actualFrozenDestinationValueFreeRule"].clone())else{continue;};
  let mut slots=BTreeMap::new();let family=json!({"kind":"native-relation-computation","premises":rule.premises.iter().map(|a|atom(a,&mut slots)).collect::<Vec<_>>(),"conclusion":atom(&rule.conclusion,&mut slots)});
  let first_input=first["actualCompactIndependentOutcomeComparisons"][0]["exactOriginalInputRelationDigest"].as_str().unwrap_or("").to_owned();if !hex(&first_input){continue;}
  let fit_inputs=BTreeSet::from([first_input.clone()]);let independent_inputs=case_inputs.difference(&fit_inputs).cloned().collect::<BTreeSet<_>>();
  let supporting_witnesses=support.iter().map(|r|r["witnessDigest"].clone()).collect::<Vec<_>>();
  let mut construction=pins(&first["actualHistoricalOriginContentPins"]);construction.extend(pins(&first["actualCurrentDestinationInputContentPins"]));construction.extend(pins(&first["actualIndependentDestinationOutcomeContentPins"]));
  let mut held=BTreeSet::new();for r in support.iter().skip(1){let e=&r["originalEvidenceReceipt"];construction.extend(pins(&e["actualHistoricalOriginContentPins"]));held.extend(pins(&e["actualCurrentDestinationInputContentPins"]));held.extend(pins(&e["actualIndependentDestinationOutcomeContentPins"]));}
  if !construction.is_disjoint(&held)||independent_inputs.is_empty(){continue;}
  let e=json!({"actualComparisonDigest":hash(&json!([program,supporting_witnesses])),"originalSourceDependencies":roots,"conditionalCandidateRule":rule,"actualIndependentlyQualifiedOwnedProgramDigest":program,"actualOwnedProgramIndependentComparisonDigests":supporting_witnesses,"actualOwnedProgramIndependentComparisonCount":support.len(),"actualSupportingConditionalCount":support.len(),"actualContraryConditionalCount":0,"originalFitInputRelationPins":fit_inputs,"originalIndependentHeldInputRelationPins":independent_inputs,"constructionContentPins":construction,"independentHeldContentPins":held,"actualDestinationExecutableIndependentlyRequalified":true,"actualOriginalMemberWitnessDigests":supporting_witnesses,"actualHistoricalOriginMechanismRetainedAsPredecessor":first["actualRetainedOriginArtifactIdentity"],"conditionalMechanismNotSemanticTruth":true});
  insert(rows,witness(&family,&program,&family,&roots,&full_content,&e,"independently-qualified-conditional-relation-mechanism",true,"native-inductive-rule-outcome"));
  // Scope-qualified source observations remain individually recoverable.
  // Only repeated cumulative qualification manifests are consolidated,
  // retaining the strongest and one predecessor of this exact program.
  let mut versions=rows.iter().filter(|(_,r)|r["artifactIdentity"]==program.as_str()&&r["epistemicState"]=="independently-qualified-conditional-relation-mechanism"&&r["originalEvidenceReceipt"]["actualDestinationExecutableIndependentlyRequalified"]==true).map(|(id,r)|(r["originalEvidenceReceipt"]["actualOwnedProgramIndependentComparisonCount"].as_u64().unwrap_or(0),id.clone())).collect::<Vec<_>>();
  versions.sort_by_key(|(count,id)|(std::cmp::Reverse(*count),id.clone()));for(_,id)in versions.into_iter().skip(2){rows.remove(&id);}

 }
}
