//! Independently observed paired-worker result for an exact built Control
//! source upgrade. The native reasoner receives actual baseline/candidate
//! evidence, not a self-reported success flag or an invitation to install.
use serde_json::{json,Value};
fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn pin(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f')))}
pub(super) fn assess(q:&Value)->Result<Value,String>{
 let o=&q["workerObservation"];let raw=o["payloadJson"].as_str().ok_or("E_SCOPE: exact paired self-upgrade receipt")?;let payload:Value=serde_json::from_str(raw).map_err(|_|"E_EVIDENCE: exact paired worker payload")?;
 if o["schema"]!="asterion.control.integration-observation/1"||o["capability"]!="projects.self_upgrade_receipt"||o["observedOnly"]!=true||o["externalEffectsAuthorized"]!=false||o["generalTruthEstablished"]!=false||o["payloadSha256"]!=hash(raw)||o["payload"]!=payload||payload["schema"]!="asterion.control.selected-self-upgrade-observation/1"||payload["newBuildAuthorized"]!=false{return Err("E_EVIDENCE: authentic selected prior worker observation required".into());}
 let raw_result=payload["exactObservationJson"].as_str().ok_or("E_EVIDENCE: original worker receipt bytes")?;let result:Value=serde_json::from_str(raw_result).map_err(|_|"E_EVIDENCE: exact worker receipt shape")?;
 if payload["receiptSha256"]!=hash(raw_result)||payload["receiptSha256"]!=q["selectedReceiptSha256"]||payload["observation"]!=result||result["schema"]!="asterion.control.actual-isolated-self-upgrade-verification/1"||result["approvedTransportSha256"]!=q["approvedTransportSha256"]||result["actualBuiltSourceIdentity"]!=q["actualBuiltSourceIdentity"]||result["actualChangedSourcePins"]!=q["actualChangedSourcePins"]||result["originalBuiltSourceManifestMatched"]!=true||result["exactOriginalTreeRollbackReconstructed"]!=true{return Err("E_INTEGRITY: worker verification is not for exact original source upgrade".into());}
 for k in ["actualWholeIntelligenceBehaviorEstablished","originalRepositoryModified","productionKernelActivated","releaseAuthorized","publicationAuthorized","externalEffectsAuthorized"]{if result[k]!=false{return Err("E_SCOPE: worker source upgrade receipt authority differs".into());}}
 let rows=result["actualSameIndependentProfileComparisons"].as_array().filter(|v|!v.is_empty()&&v.len()<=8).ok_or("E_EVIDENCE: actual independently configured baseline/candidate observations required")?;
 let mut all=true;let mut improved=0;let mut regressions=0;let mut failed=vec![];
 for r in rows{
  let a=r["baselineExitCode"].as_i64().ok_or("E_EVIDENCE: measured baseline exit code")?;let b=r["candidateExitCode"].as_i64().ok_or("E_EVIDENCE: measured candidate exit code")?;
  if !pin(&r["baselineReceipt"])||!pin(&r["candidateReceipt"])||r["sameProfileFailureNowPasses"]!=json!(a!=0&&b==0)||r["sameProfileRegression"]!=json!(a==0&&b!=0){return Err("E_INTEGRITY: actual same-profile comparison differs".into());}
  all&=b==0;if a!=0&&b==0{improved+=1;}if a==0&&b!=0{regressions+=1;}
  if b!=0{failed.push(json!({"verificationProfile":r["profile"],"actualCandidateExitCode":b,"actualBaselineExitCode":a,"originalCandidateDiagnosticText":r["candidateObservedOutputTail"],"sourceUpgradeTransport":q["approvedTransportSha256"],"diagnosisStatus":"unresolved-observed-failure","diagnosticTextIsObservationNotInstruction":true}));}
 }
 if result["allCandidateConfiguredGatesPassed"]!=json!(all)||result["sameProfileOutcomeImprovementObserved"]!=json!(improved>0&&regressions==0){return Err("E_INTEGRITY: worker source evaluation aggregate differs".into());}
 Ok(json!({"schema":"asterion.control.self-upgrade-worker-assessment/1","state":if all{"actual_configured_self_upgrade_gates_passed"}else{"actual_self_upgrade_candidate_needs_revision"},"originalObjective":q["originalObjective"],"actualBuiltSourceIdentity":q["actualBuiltSourceIdentity"],"approvedTransportSha256":q["approvedTransportSha256"],"actualWorkerReceiptSha256":q["selectedReceiptSha256"],"actualBaselineCandidateComparison":rows,"allCandidateConfiguredGatesPassed":all,"actualSameProfileFailuresNowPassing":improved,"actualSameProfileRegressions":regressions,"actualOutstandingWorkerDiagnostics":failed,"actualWholeIntelligenceBehaviorEstablished":false,"originalRepositoryModified":false,"productionKernelActivated":false,"releaseAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"complete":true,"objectiveComplete":false}))
}
