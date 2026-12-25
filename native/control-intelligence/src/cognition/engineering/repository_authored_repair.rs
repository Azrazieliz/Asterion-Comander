//! Candidate evaluation grounded in exact original repository-authored
//! return-literal assertions. A test's expected result is independent of the
//! currently defective native source model, but once used in candidate
//! selection it is not an independent held-out test. Unspecified original
//! observations are replayed as behavior-change evidence, not manufactured
//! intended requirements.
use super::repository_authored_evidence;
use serde_json::{json,Value};

pub(super) fn qualified(row:&Value)->bool{
 let e=&row["repositoryAuthoredEvidence"];row["state"]=="observed-completion"&&matches!(e["expected"]["kind"].as_str(),Some("return-literal"|"cpp-original-observation-clauses"))&&e["originalRepositoryAuthoredEvidence"]==true&&e["independentOfCurrentNativeObjectiveGeneration"]==true&&e["actualOriginalHostTestExecutedByNativeInference"]==false&&e["input"]==row["input"]&&row["repositoryAuthoredAssessment"]["matched"].is_boolean()
}
pub(super) fn contradicted(report:&Value)->bool{report["cases"].as_array().into_iter().flatten().any(|r|qualified(r)&&r["repositoryAuthoredAssessment"]["matched"]==false)}
pub(super) fn expected(row:&Value)->Option<Value>{qualified(row).then(||{let e=&row["repositoryAuthoredEvidence"]["expected"];if e["kind"]=="cpp-original-observation-clauses"{e.clone()}else{e["value"].clone()}})}
fn ts_input_equal(a:&Value,b:&Value)->bool{match(a,b){(Value::Number(a),Value::Number(b))=>a.as_f64().zip(b.as_f64()).is_some_and(|(x,y)|x.to_bits()==y.to_bits()),(Value::Array(a),Value::Array(b))=>a.len()==b.len()&&a.iter().zip(b).all(|(a,b)|ts_input_equal(a,b)),(Value::Object(a),Value::Object(b))=>a.len()==b.len()&&a.keys().eq(b.keys())&&a.iter().all(|(n,v)|ts_input_equal(v,&b[n])),_=>a==b}}
fn same_input(a:&Value,b:&Value,language:&str)->bool{if language=="typescript"{ts_input_equal(a,b)}else{a==b}}
/// The same exact original test input cannot simultaneously demand the
/// defective original output as a generic preservation expectation. A
/// separate distinct authored case retains its own source identity.
pub(super) fn input_covered(row:&Value,report:&Value)->bool{let language=report["entry"]["language"].as_str().unwrap_or("");report["cases"].as_array().into_iter().flatten().any(|test|qualified(test)&&same_input(&row["input"],&test["input"],language))}
pub(super) fn validate(report:&Value)->Result<(),String>{let rows=report["cases"].as_array().ok_or("E_EVIDENCE: original authored case report unavailable")?.iter().filter(|r|qualified(r)).collect::<Vec<_>>();let language=report["entry"]["language"].as_str().unwrap_or("");
 for a in &rows{for objective in a["objectiveAssessment"].as_array().into_iter().flatten(){let matches=repository_authored_evidence::assess(&a["repositoryAuthoredEvidence"],&json!({"state":"observed-completion","output":objective["expected"]}));if matches["matched"]!=true{return Err("E_OBJECTIVE: explicit original objective conflicts with exact original authored assertion".into());}}}
 for (i,a)in rows.iter().enumerate(){for b in rows.iter().skip(i+1){if same_input(&a["input"],&b["input"],language){let e=&a["repositoryAuthoredEvidence"];let ae=&e["expected"];let be=&b["repositoryAuthoredEvidence"]["expected"];
  if ae["kind"]=="cpp-original-observation-clauses"&&be["kind"]=="cpp-original-observation-clauses"{
   if control_source_compiler::c_values::cpp_constraints_conflict(ae,be)!=Some(false){return Err("E_EVIDENCE: original authored C++ constraints conflict or are malformed".into());}continue;
  }let matches=repository_authored_evidence::assess(e,&json!({"state":"observed-completion","output":b["repositoryAuthoredEvidence"]["expected"]["value"]}));if matches["matched"]!=true{return Err("E_EVIDENCE: original repository-authored return assertions conflict on the same admitted input".into());}}}}Ok(())}
pub(super) fn matches(row:&Value,result:&Value)->Option<bool>{if !qualified(row){return None}if result["state"]!="completed"{return Some(false)}let report=repository_authored_evidence::assess(&row["repositoryAuthoredEvidence"],&json!({"state":"observed-completion","output":result["result"]}));report["matched"].as_bool()}
pub(super) fn summary(entries:&Value,assessment:&Value)->Value{
 let authored=entries.as_array().into_iter().flatten().flat_map(|r|r["cases"].as_array().into_iter().flatten()).filter(|r|qualified(r)).collect::<Vec<_>>();let rows=assessment.as_array().into_iter().flatten().filter(|r|r["phase"]=="final"&&r["originalRepositoryAuthoredExpectation"]==true).collect::<Vec<_>>();json!({"qualifiedOriginalAuthoredAssertions":authored.len(),"originalAuthoredContradictions":authored.iter().filter(|r|r["repositoryAuthoredAssessment"]["matched"]==false).count(),"originalAuthoredMatches":authored.iter().filter(|r|r["repositoryAuthoredAssessment"]["matched"]==true).count(),"candidateOriginalAuthoredAssertionsReplayed":rows.len(),"candidateOriginalAuthoredFailures":rows.iter().filter(|r|r["matched"]!=true).count(),"originalAuthoredEvidenceUsedForCandidateSelection":assessment.as_array().is_some_and(|v|!v.is_empty()),"independentOriginalHostTestExecuted":false,"independentHeldOutTestQualificationEstablished":false,"unwrittenSourceRequiresSeparateIndependentHostQualification":true})
}
