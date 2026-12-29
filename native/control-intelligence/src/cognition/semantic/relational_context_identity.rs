//! Shared value-free identity of one *actual independently assessed* source
//! relation case. A source schema match, destination role map or model
//! hypothesis is never itself a comparable observation. Exact actual
//! input/question/outcome/source identities determine comparison scope.
use super::{Atom,variable};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
pub(in crate::cognition) fn anonymous_query_pin(query:&Atom)->String{
 fn term(value:&Value,slots:&mut BTreeMap<String,usize>)->Value{
  if let Some(name)=variable(value){let at=slots.len();let id=*slots.entry(name.to_owned()).or_insert(at);return json!({"var":format!("role_{id}")});}
  match value{Value::Array(a)=>Value::Array(a.iter().map(|x|term(x,slots)).collect()),Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|(k.clone(),term(x,slots))).collect()),_=>value.clone()}
 }
 let mut slots=BTreeMap::new();hash(&json!({"predicate":query.predicate,"negative":query.negative,"arguments":query.arguments.iter().map(|x|term(x,&mut slots)).collect::<Vec<_>>()}))
}
pub(in crate::cognition) fn fact_snapshot_pin(facts:&[super::Fact])->String{
 let mut rows=facts.iter().map(|f|json!({"actualFactId":f.id,"atom":f.atom,"epistemic":f.epistemic,"sources":f.sources.iter().cloned().collect::<BTreeSet<_>>(),"valid":f.valid})).collect::<Vec<_>>();rows.sort_by_key(Value::to_string);rows.dedup();hash(&json!(rows))
}
fn sealed(body:Value)->Value{json!({"digest":hash(&body),"body":body})}
/// One held original structured case may contain its own input and
/// observed outcome. Its original source must be held out of construction.
pub(in crate::cognition) fn original_record_case(source:&str,facts:&str,query:&str,expected:&Value)->Value{
 if ![source,facts,query].into_iter().all(hex){return Value::Null;}
 sealed(json!({"schema":"asterion.control.exact-independent-relational-case/1","scopeKind":"held-original-structured-complete-relation-case","originalIndependentSourceContentPins":[source],"canonicalOriginalFactRelationDigest":facts,"canonicalOriginalQueryRoleDigest":query,"actualObservedCompleteOutcomeDigest":hash(expected),"actualOutcomeType":if expected.is_boolean(){"boolean"}else if expected.is_array(){"array"}else{"structured"},"historicalValuesRetained":false}))
}
/// Current ordinary reasoning has a different scope: actual current
/// source premise observations and the independent actual outcome may
/// come from different sources. Include the exact source fact/time
/// snapshots; do not merge this with a held same-record experiment.
pub(in crate::cognition) fn current_source_case(input:&BTreeSet<String>,held:&BTreeSet<String>,facts:&str,query:&str,input_snapshot:&str,outcome_snapshot:&str,expected:bool)->Value{
 if input.is_empty()||held.is_empty()||!input.is_disjoint(held)||!input.iter().chain(held).all(|p|hex(p))||![facts,query,input_snapshot,outcome_snapshot].into_iter().all(hex){return Value::Null;}
 sealed(json!({"schema":"asterion.control.exact-independent-relational-case/1","scopeKind":"source-separated-current-native-relation-query","originalCurrentInputSourceContentPins":input,"originalIndependentSourceContentPins":held,"canonicalOriginalFactRelationDigest":facts,"canonicalOriginalQueryRoleDigest":query,"exactCurrentInputFactTimeScopeDigest":input_snapshot,"exactIndependentOutcomeFactTimeScopeDigest":outcome_snapshot,"actualObservedCompleteOutcomeDigest":hash(&json!(expected)),"actualOutcomeType":"boolean","historicalValuesRetained":false}))
}
/// Original source-connected conversational/document/perceptual
/// observations may form a case across multiple related original roots.
/// This is distinct from a single structured input record and from a
/// source-separated current query. The exact case identity is independent
/// of the learned candidate or the particular source-family retrieval.
pub(in crate::cognition) fn held_source_component_case(source:&BTreeSet<String>,facts:&str,query:&str,input_snapshot:&str,outcome_snapshot:&str,expected:bool)->Value{
 if source.is_empty()||!source.iter().all(|v|hex(v))||![facts,query,input_snapshot,outcome_snapshot].into_iter().all(hex){return Value::Null;}
 sealed(json!({"schema":"asterion.control.exact-independent-relational-case/1","scopeKind":"held-original-source-connected-relation-case","originalIndependentSourceContentPins":source,"canonicalOriginalFactRelationDigest":facts,"canonicalOriginalQueryRoleDigest":query,"exactCurrentInputFactTimeScopeDigest":input_snapshot,"exactIndependentOutcomeFactTimeScopeDigest":outcome_snapshot,"actualObservedCompleteOutcomeDigest":hash(&json!(expected)),"actualOutcomeType":"boolean","historicalValuesRetained":false}))
}
pub(in crate::cognition) fn verified_case_pin(case:&Value,fit:&BTreeSet<String>,held:&BTreeSet<String>)->Option<String>{
 let b=&case["body"];let pin=case["digest"].as_str().filter(|x|hex(x))?;
 if pin!=hash(b)||b["schema"]!="asterion.control.exact-independent-relational-case/1"||b["historicalValuesRetained"]!=false||fit.is_empty()||held.is_empty()||!fit.is_disjoint(held)||!["canonicalOriginalFactRelationDigest","canonicalOriginalQueryRoleDigest","actualObservedCompleteOutcomeDigest"].iter().all(|k|b[*k].as_str().is_some_and(hex)){return None;}
 let source=b["originalIndependentSourceContentPins"].as_array()?.iter().map(|p|p.as_str().filter(|x|hex(x)).map(str::to_owned)).collect::<Option<BTreeSet<_>>>()?;
 if source.is_empty()||!source.is_subset(held){return None;}
 match b["scopeKind"].as_str()?{
  "held-original-structured-complete-relation-case"=>{if source.len()!=1{return None;}},
  "held-original-source-connected-relation-case"=>{if !["exactCurrentInputFactTimeScopeDigest","exactIndependentOutcomeFactTimeScopeDigest"].iter().all(|k|b[*k].as_str().is_some_and(hex)){return None;}},
  "source-separated-current-native-relation-query"=>{let input=b["originalCurrentInputSourceContentPins"].as_array()?.iter().map(|p|p.as_str().filter(|x|hex(x)).map(str::to_owned)).collect::<Option<BTreeSet<_>>>()?;if input.is_empty()||!input.is_subset(fit)||!input.is_disjoint(&source)||!["exactCurrentInputFactTimeScopeDigest","exactIndependentOutcomeFactTimeScopeDigest"].iter().all(|k|b[*k].as_str().is_some_and(hex)){return None;}},
  _=>return None,
 }Some(pin.into())
}
