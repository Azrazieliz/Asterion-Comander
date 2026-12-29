//! Exact value-free case witnesses for any native executable capability.
//! The original evaluator already separates construction and outcome
//! labels. Only after its complete execution do we retain input, output,
//! original source-scope and actual execution identities for cumulative
//! cross-mechanism comparison. No historical value is reusable as input.
use crate::cognition::engineering;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
type R<T>=Result<T,String>;
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn source_pins(r:&Value)->BTreeSet<String>{r["sourceSha256"].as_str().into_iter().map(str::to_owned).chain(strings(&r["originalIndependentWitnessSha256s"])).filter(|p|hex(p)).collect()}
/// Reconstruct the frozen exact evaluator case inventory, not merely a
/// reported status. An observed native error is distinct from a completed
/// output comparison and cannot establish semantic behavioral dominance.
pub(in crate::cognition) fn assessed_cases(assessment:&Value,observations:&Value,source_rows:&[Value],mapping:&Value,construction:&BTreeSet<String>)->R<Value>{
 if assessment["state"]!="evaluated"||assessment["complete"]!=true||!assessment["passed"].is_boolean(){return Ok(Value::Null);}
 let cases=engineering::observations(observations,false)?;
 if engineering::digest("control.engineering.independent-cases",&json!(cases))?!=assessment["evidenceDigest"].as_str().unwrap_or(""){return Err("E_INTEGRITY: exact native independently assessed case inventory changed".into());}
 let Some(results)=assessment["results"].as_array().filter(|a|a.len()==cases.len())else{return Err("E_INTEGRITY: complete native source evaluation result extent".into());};
 let expected_result_digest=engineering::digest("control.engineering.observed-evaluation",&json!({"program":assessment["programDigest"],"evidence":assessment["evidenceDigest"],"results":results}))?;
 if assessment["resultDigest"]!=expected_result_digest||results.iter().all(|r|r["passed"]==true)!=(assessment["passed"]==true){return Err("E_INTEGRITY: actual complete source evaluation digest changed".into());}
 let mut sources=BTreeMap::<String,Value>::new();for row in source_rows.iter().filter(|r|r["supportKind"]=="independent-assessment"){
  let Some(root)=row["sourceId"].as_str()else{return Ok(Value::Null);};let Some(content)=row["sourceSha256"].as_str().filter(|p|hex(p))else{return Ok(Value::Null);};let Some(scope)=row["sourceScopeDigest"].as_str().filter(|p|hex(p))else{return Ok(Value::Null);};let pins=source_pins(row);if pins.is_empty()||!pins.is_disjoint(construction){return Ok(Value::Null);}
  let identity=json!({"sourceRoot":root,"sourceSha256":content,"sourceScopeDigest":scope,"originalIndependentContentPins":pins});
  if sources.get(root).is_some_and(|x|x!=&identity){return Ok(Value::Null);}sources.insert(root.into(),identity);
 }
 if sources.is_empty()||construction.is_empty(){return Ok(Value::Null);}
 let Some(output_role)=mapping["fieldRole"].as_str().filter(|x|!x.is_empty())else{return Ok(Value::Null);};
 let mut rows=Vec::new();for(case,result)in cases.iter().zip(results){
  let Some(source)=sources.get(&case.source_root)else{return Ok(Value::Null);};
  if case.partition!="evaluation"||result["observation"]!=case.id||result["sourceRoot"]!=case.source_root||result["partition"]!=case.partition{return Err("E_INTEGRITY: native independent source case/result identity changed".into());}
  let expected=hash(&case.output);let input=hash(&case.input);let stage_input=super::super::native_skill::stage_input_witness_digest(&case.input)?;let stage_output=asterion_store::operative::digest("control.native-skill.stage-output",&json!({(output_role):case.output})).map_err(|e|e.to_string())?;let fields=case.input.as_object().map(|o|o.keys().cloned().collect::<BTreeSet<_>>());
  let interface=hash(&json!({"currentOriginalOutputRole":output_role,"actualCurrentExternalInputFields":fields,"actualSeparatelyExecutedContext":case.execution_input.is_some(),"actualExternallyProvidedExecutionScope":case.execution_scope.is_some()}));
  let case_body=json!({"schema":"asterion.control.exact-independent-executable-source-case/1","originalIndependentSource":source,"actualOriginalCaseIdentity":case.id,"actualExternalRoleContractDigest":interface,"actualSelectedOriginalInputDigest":input,"actualSeparateExecutionInputDigest":case.execution_input.as_ref().map(hash),"actualSeparateExecutionScopeDigest":case.execution_scope.as_ref().map(|v|hash(&json!(v))),"actualObservedCompleteOutcomeDigest":expected,"historicalValuesRetained":false});
  let exact_case=json!({"digest":hash(&case_body),"body":case_body});
  let actual=result.get("actual");let compared=actual.is_some();if compared&&result["passed"]!=json!(actual==Some(&case.output)){return Err("E_INTEGRITY: actual independent source output comparison changed".into());}
  if !compared&&result["passed"]!=false{return Err("E_INTEGRITY: independent native case reported success without actual output".into());}
  let relational=super::relational_application_contract::profile(case,mapping,result);
  let structure=super::executable_scope_learning::features(&case.input);let structure_digest=hash(&json!(structure));
  rows.push(json!({"actualRelationalApplicationProfile":relational,"actualAnonymousInputStructuralFeatures":structure,"actualAnonymousInputStructuralFeatureDigest":structure_digest,"actualExactIndependentExecutableCase":exact_case,"actualOriginalPortableStageInputWitnessDigest":stage_input,"actualOriginalPortableStageExpectedOutputWitnessDigest":stage_output,"actualEvaluatedProgramDigest":assessment["programDigest"],"actualOriginalCaseResultDigest":hash(result),"actualNativeCompleteOutputObserved":compared,"actualNativeObservedOutputDigest":actual.map(hash),"actualNativeExecutionFailureReceiptDigest":if compared{Value::Null}else{json!(hash(&json!([result["error"],result["constructionError"]])))},"actualCompleteOutcomeMatched":result["passed"],"semanticBehaviorComparisonEstablished":compared}));
 }
 let body=json!({"schema":"asterion.control.actual-independent-executable-case-study/1","actualOriginalFrozenAssessmentEvidenceDigest":assessment["evidenceDigest"],"actualNativeAssessmentDigest":assessment["resultDigest"],"actualEvaluatedProgramDigest":assessment["programDigest"],"actualIndependentCaseCount":rows.len(),"actualCompleteOutputComparisonCount":rows.iter().filter(|r|r["semanticBehaviorComparisonEstablished"]==true).count(),"actualFullOutcomePassed":assessment["passed"],"actualIndependentExecutableCaseComparisons":rows,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
 Ok(json!({"digest":hash(&body),"body":body}))
}
pub(in crate::cognition) fn verified_pin(row:&Value,fit:&BTreeSet<String>,held:&BTreeSet<String>)->Option<(String,BTreeSet<String>,bool)>{
 let case=&row["actualExactIndependentExecutableCase"];let b=&case["body"];let pin=case["digest"].as_str().filter(|p|hex(p))?;let source=&b["originalIndependentSource"];
 if pin!=hash(b)||b["schema"]!="asterion.control.exact-independent-executable-source-case/1"||b["historicalValuesRetained"]!=false||fit.is_empty()||held.is_empty()||!fit.is_disjoint(held)||
   !["actualOriginalCaseIdentity","actualExternalRoleContractDigest","actualSelectedOriginalInputDigest","actualObservedCompleteOutcomeDigest"].iter().all(|k|b[*k].as_str().is_some_and(hex))||
   source["sourceRoot"].as_str().is_none_or(str::is_empty)||!source["sourceScopeDigest"].as_str().is_some_and(hex)||!source["sourceSha256"].as_str().is_some_and(hex){return None;}
 let pins=strings(&source["originalIndependentContentPins"]);if pins.is_empty()||!pins.is_subset(held)||!pins.contains(source["sourceSha256"].as_str()?)||!pins.iter().all(|p|hex(p))||row["semanticBehaviorComparisonEstablished"]!=true||row["actualNativeCompleteOutputObserved"]!=true{return None;}
 let actual=row["actualNativeObservedOutputDigest"].as_str().filter(|p|hex(p))?;let passed=row["actualCompleteOutcomeMatched"].as_bool()?;if passed!=(actual==b["actualObservedCompleteOutcomeDigest"].as_str()?)||!row["actualEvaluatedProgramDigest"].as_str().is_some_and(hex)||!row["actualOriginalCaseResultDigest"].as_str().is_some_and(hex){return None;}
 Some((pin.into(),pins,passed))
}
