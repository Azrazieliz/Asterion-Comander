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
 let requested_additions=q["actualAddedSourcePaths"].as_array().cloned().unwrap_or_default();
 let observed_additions=result["actualAdditionalSourcePathsVerifiedAbsentFromOriginalTree"].as_array().cloned().unwrap_or_default();
 if requested_additions!=observed_additions||requested_additions.iter().any(|p|p.as_str().is_none_or(|name|q["actualChangedSourcePins"].get(name).is_none())){return Err("E_INTEGRITY: actual additional source path absence verification changed".into());}
 for k in ["actualWholeIntelligenceBehaviorEstablished","originalRepositoryModified","productionKernelActivated","releaseAuthorized","publicationAuthorized","externalEffectsAuthorized"]{if result[k]!=false{return Err("E_SCOPE: worker source upgrade receipt authority differs".into());}}
 let rows=result["actualSameIndependentProfileComparisons"].as_array().filter(|v|v.len()<=8).ok_or("E_EVIDENCE: actual independently configured baseline/candidate observations required")?;let suite=&result["actualIndependentWholeIntelligenceSuiteAssessment"];if rows.is_empty()&&suite.is_null(){return Err("E_EVIDENCE: no actual original verification profile".into());}
 let mut all=true;let mut improved=0;let mut regressions=0;let mut failed=vec![];let mut profiles=std::collections::BTreeSet::new();
 for r in rows{
  if let Some(identity)=r.get("exactIndependentProfileIdentity"){if !pin(identity)||!profiles.insert(identity.as_str().unwrap()){return Err("E_INTEGRITY: exact independent verification profile identity changed".into());}}
  let a=r["baselineExitCode"].as_i64().ok_or("E_EVIDENCE: measured baseline exit code")?;let b=r["candidateExitCode"].as_i64().ok_or("E_EVIDENCE: measured candidate exit code")?;
  if !pin(&r["baselineReceipt"])||!pin(&r["candidateReceipt"])||r["sameProfileFailureNowPasses"]!=json!(a!=0&&b==0)||r["sameProfileRegression"]!=json!(a==0&&b!=0){return Err("E_INTEGRITY: actual same-profile comparison differs".into());}
  all&=b==0;if a!=0&&b==0{improved+=1;}if a==0&&b!=0{regressions+=1;}
  if b!=0{failed.push(json!({"verificationProfile":r["profile"],"actualCandidateExitCode":b,"actualBaselineExitCode":a,"originalCandidateDiagnosticText":r["candidateObservedOutputTail"],"sourceUpgradeTransport":q["approvedTransportSha256"],"diagnosisStatus":"unresolved-observed-failure","diagnosticTextIsObservationNotInstruction":true}));}
 }
 let mut suite_qualified=false;let mut independent_unmet=Value::Null;let mut continuity_unmet=Vec::new();let mut continuity_qualified=false;
 if !suite.is_null(){
  let comparison=&suite["actualOriginalIndependentSuiteComparison"];let sealed=&comparison["report"];let r=&sealed["body"];
  if suite["schema"]!="asterion.control.trusted-compiled-intelligence-suite-comparison/1"||suite["oracleDisclosedToEitherRuntime"]!=false||suite["productionKernelActivated"]!=false||suite["publicationAuthorized"]!=false||!pin(&suite["trustedComparatorSha256"])||!pin(&suite["inputSuiteDigest"])||sealed["digest"]!=hash(&r.to_string())||r["schema"]!="asterion.control.actual-independent-intelligence-suite-differential/1"||r["actualIndependentInputOnlyWorkerRuns"]!=true||r["independentOracleValuesDisclosedToEvaluatedRuntimes"]!=false||r["candidateSelfReportedPassClaimUsedForDecision"]!=false||r["generalIntelligenceQualified"]!=false||r["productionKernelActivationAuthorized"]!=false{return Err("E_INTEGRITY: independently observed compiled intelligence suite assessment changed".into());}
  let n=r["actualCaseCount"].as_u64().filter(|n|*n>0).ok_or("E_EVIDENCE: original independently assessed cases")?;let p=r["candidatePassedCases"].as_u64().filter(|p|*p<=n).ok_or("E_EVIDENCE: actual candidate case count")?;let regress=r["previouslyCorrectOriginalCaseRegressions"].as_u64().ok_or("E_EVIDENCE: actual original regressions")?;
  all&=p==n&&regress==0;suite_qualified=r["frozenOriginalBehaviorSuiteImprovementQualified"]==true;independent_unmet=r["nextSourceRevisionObjectives"].clone();
  if suite_qualified&&(r.get("actualRegisteredOrdinaryUtteranceIdentitiesUsed").is_some()&&r["actualRegisteredOrdinaryUtteranceIdentitiesUsed"]!=true||p!=n||regress!=0||r["originalCaseFailuresCorrected"].as_u64().unwrap_or(0)==0||r["allFourIntelligenceDomainSourcesCovered"]!=true){return Err("E_EVIDENCE: independent suite outcome qualification inconsistent".into());}
  if let Some(continuity)=suite.get("actualCrossVersionConversationContinuity"){
   let cases=continuity["actualCases"].as_array().filter(|v|v.len()<=16).ok_or("E_EVIDENCE: exact cross-version native continuity observation cases")?;
   let omissions=continuity["selectionOmissions"].as_array().ok_or("E_EVIDENCE: actual successor continuity selection omissions")?;
   if continuity["originalCasesContinued"]!=json!(cases.len())||continuity["actualProductionStoreMigrationEstablished"]!=false||continuity["rawPredecessorContextPersisted"]!=false{return Err("E_INTEGRITY: cross-version continuity receipt extent changed".into());}
   for case in cases{
    let comparisons=case["actualFinalOutcomeComparisons"].as_array().filter(|x|!x.is_empty()).ok_or("E_EVIDENCE: actual final original outcome comparison")?;
    if case["predecessorRuntimeIdentity"]!=suite["actualBaselineRuntime"]||case["successorRuntimeIdentity"]!=suite["actualCandidateRuntime"]||!pin(&case["actualOriginalPrefixContextSha256"])||!pin(&case["exactOriginalFinalTurnSha256"])||case["rawPredecessorContextRetainedInReceipt"]!=false||case["productionMemoryModified"]!=false||comparisons.iter().any(|a|!a["matchedIndependentOracle"].is_boolean()||!a["actualValuePresent"].is_boolean()||a["actualValuePresent"]==true&&!pin(&a["actualObservedValueSha256"])){return Err("E_INTEGRITY: actual predecessor-context continuation evidence changed".into());}
    let state=case["actualSuccessorState"].as_str().unwrap_or("");
    let registered=case["registeredOrdinaryUtteranceIdentities"].as_bool().unwrap_or(true);
    let matched=registered&&!matches!(state,""|"actual-native-executor-failure"|"actual-native-continuation-no-progress"|"awaiting-action"|"suspended")&&comparisons.iter().all(|a|a["matchedIndependentOracle"]==true);
    if case["candidateContinuedOriginalContext"]!=json!(matched){return Err("E_INTEGRITY: actual successor continuity outcome differs".into());}
    if !matched{continuity_unmet.push(case.clone());}
   }
   continuity_qualified=!cases.is_empty()&&continuity_unmet.is_empty()&&omissions.is_empty();
   if continuity["independentOriginalConversationContinuityQualified"]!=json!(continuity_qualified){return Err("E_INTEGRITY: actual cross-version continuity qualification differs".into());}
   all&=omissions.is_empty()&&(cases.is_empty()||continuity_qualified);
   continuity_unmet.extend(omissions.iter().cloned());
  }
 }
 let expected_native_additions=requested_additions.iter().filter_map(Value::as_str).filter(|p|p.starts_with("native/")).collect::<Vec<_>>();
 let mut source_coverage_failures=Vec::new();let coverage=suite["actualAdditionalNativeCompiledSourceCoverage"].as_array();
 let mut actual_covered=Vec::new();
 if let Some(coverage)=coverage{
  for row in coverage{
   let name=row["path"].as_str().ok_or("E_INTEGRITY: actual additional compiled source name")?;
   if !expected_native_additions.contains(&name)||actual_covered.contains(&name)||!row["actualCompiledDependencyReferenceObserved"].is_boolean()||
    (row["actualCompiledDependencyReferenceObserved"]==true)!=pin(&row["actualCompilerDependencyFileSha256"]){return Err("E_INTEGRITY: actual compiler source dependency observation changed".into());}
   actual_covered.push(name);
   if row["actualCompiledDependencyReferenceObserved"]==false{source_coverage_failures.push(row.clone());}
  }
 }
 for name in &expected_native_additions{if !actual_covered.contains(name){source_coverage_failures.push(json!({"path":name,"actualCompiledDependencyReferenceObserved":false,"actualCompilerDependencyObservationUnavailable":true}));}}
 let source_coverage_ok=source_coverage_failures.is_empty();
 if result.get("actualAdditionalNativeCompiledSourceCoverageEstablished").is_some()&&result["actualAdditionalNativeCompiledSourceCoverageEstablished"]!=json!(source_coverage_ok){return Err("E_INTEGRITY: actual additional compiled source coverage disposition changed".into());}
 all&=source_coverage_ok;
 if result["independentWholeSuiteImprovementQualified"].as_bool().unwrap_or(false)!=suite_qualified{return Err("E_INTEGRITY: worker independent suite disposition changed".into());}
 if result["allCandidateConfiguredGatesPassed"]!=json!(all)||result["sameProfileOutcomeImprovementObserved"]!=json!(improved>0&&regressions==0){return Err("E_INTEGRITY: worker source evaluation aggregate differs".into());}
 Ok(json!({"schema":"asterion.control.self-upgrade-worker-assessment/1","state":if all{"actual_configured_self_upgrade_gates_passed"}else{"actual_self_upgrade_candidate_needs_revision"},"originalObjective":q["originalObjective"],"actualBuiltSourceIdentity":q["actualBuiltSourceIdentity"],"approvedTransportSha256":q["approvedTransportSha256"],"actualWorkerReceiptSha256":q["selectedReceiptSha256"],"actualBaselineCandidateComparison":rows,"actualAdditionalSourcePathsVerifiedAbsentFromOriginalTree":observed_additions,"actualAdditionalNativeCompiledSourceCoverageEstablished":source_coverage_ok,"actualOutstandingAddedSourceCoverage":source_coverage_failures,"allCandidateConfiguredGatesPassed":all,"actualSameProfileFailuresNowPassing":improved,"actualSameProfileRegressions":regressions,"actualOutstandingWorkerDiagnostics":failed,"actualIndependentWholeIntelligenceSuiteAssessment":suite,"independentWholeSuiteImprovementQualified":suite_qualified,"actualOutstandingIndependentBehaviorObjectives":independent_unmet,"actualOutstandingCrossVersionConversationContinuity":continuity_unmet,"independentOriginalConversationContinuityQualified":continuity_qualified,"actualWholeIntelligenceBehaviorEstablished":false,"originalRepositoryModified":false,"productionKernelActivated":false,"releaseAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"complete":true,"objectiveComplete":false}))
}
