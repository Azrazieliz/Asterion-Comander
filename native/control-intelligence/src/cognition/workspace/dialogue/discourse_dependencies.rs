//! Durable contextual receipts have source identities even when a turn is
//! a query rather than a stored fact. Expose those dependencies to the
//! host's ordinary source withdrawal and context-revision machinery.
use super::*;
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{
 let mut out=discourse_history::reference_sources(&s.meaning);
 for frame in s.discourse["groundedDiscourseHistory"].as_array().into_iter().flatten(){
  if let Some(id)=frame["utteranceSource"].as_str().filter(|v|registered_utterance(v)){out.insert(id.to_owned());}
  for witness in frame["atoms"].as_array().into_iter().flatten().flat_map(|row|row["witnesses"].as_array().into_iter().flatten()){
   out.extend(witness["sources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
  }
 }
 for id in [&s.discourse["lastHypothetical"]["scenarioSource"],&s.meaning["scenarioSource"],&s.discourse["lastDiscoveredPatterns"]["source"],&s.meaning["conjunctiveDiscourseSubstitution"]["priorQuestionSource"]]{
  if let Some(v)=id.as_str().filter(|v|registered_utterance(v)){out.insert(v.to_owned());}
 }
 for witness in s.discourse["lastHypothetical"]["originalAssumptionEvidence"]["exactReplacementEvidence"]["factualWitnesses"].as_array().into_iter().flatten(){
  out.extend(witness["sources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 }
 out
}
