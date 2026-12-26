//! Turn the actual isolated worker candidate diagnostics into an exact
//! source revision agenda. Diagnostics are observations, never commands.
//! Compare against the actual candidate source images exported previously.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_TYPE: actual upgrade diagnostic {k}"))}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: actual worker diagnostic revision".into())}else{Ok(())}}
fn locate(line:&str)->Option<(String,usize,Option<usize>)>{
    let s=line.trim().trim_start_matches("-->").trim_start_matches("at ").trim();
    // Parse a file extension immediately followed by numeric coordinates.
    // Diagnostic suffixes may contain arbitrary text or more colons, so
    // never parse the entire line as a command or shell expression.
    for extension in [".rs:",".java:",".kt:",".py:",".js:",".ts:",".go:",".cpp:",".c:"]{
        if let Some(ix)=s.find(extension){
            let path_end=ix+extension.len()-1;
            let prefix=&s[..path_end];
            let path=prefix.rsplit_once(" at ").map(|(_,p)|p).unwrap_or(prefix).trim().replace('\\',"/");
            let rest=&s[path_end+1..];
            let digits=rest.bytes().take_while(|b|b.is_ascii_digit()).count();
            if digits==0||path.len()>512{continue;}
            let row=rest[..digits].parse::<usize>().ok()?;if row==0{return None;}
            let column=rest[digits..].strip_prefix(':').and_then(|r|{
                let n=r.bytes().take_while(|b|b.is_ascii_digit()).count();
                if n==0{None}else{r[..n].parse::<usize>().ok()}
            });
            return Some((path,row,column));
        }
    }
    None
}
fn error_code(line:&str)->Option<String>{
    let x=line.trim();
    if let Some(s)=x.strip_prefix("error["){let code=s.split(']').next()?;if code.len()<=16&&code.chars().all(|c|c.is_ascii_alphanumeric()){return Some(code.into());}}
    if x.starts_with("error:")||x.contains(": error:"){return Some("compiler-error".into());}
    if x.contains("FAILED")&&x.contains("test"){return Some("original-test-failure".into());}
    if x.contains("panicked at"){return Some("native-runtime-panic".into());}
    None
}
pub(super) fn discover(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;let a=&q["actualAssessment"];let tx=&q["candidateTransaction"];let t=&tx["body"];
    if a["schema"]!="asterion.control.self-upgrade-worker-assessment/1"||a["exactPairedWorkerReceiptRevalidated"]!=true||
        a["state"]!="actual_self_upgrade_candidate_needs_revision"||a["externalEffectsAuthorized"]!=false||
        t["schema"]!="asterion.control.reversible-built-intelligence-source-candidate/1"||
        t["actualBaseBuiltSourceIdentity"]!=a["actualBuiltSourceIdentity"]||t["transportBindingSha256"]!=a["approvedTransportSha256"]||
        t["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: exact retained paired worker failure and original source candidate transaction required".into());}
    let mut changed=BTreeMap::new();
    for row in t["exactChangedFileTransaction"].as_array().ok_or("E_SCOPE: original actual changed-file transaction")?{
        let path=st(row,"path")?;let after=row["afterSource"].as_str().ok_or("E_SCOPE: original source candidate")?;
        let before_valid=if row["beforeSource"].is_null()&&row["beforeSha256"].is_null(){t["originalBuiltSourcePins"].get(&path).is_none()}else{row["beforeSource"].as_str().zip(row["beforeSha256"].as_str()).is_some_and(|(source,pin)|sha(source)==pin)};
        if !before_valid||sha(after)!=st(row,"afterSha256")?||changed.insert(path,row).is_some(){
            return Err("E_INTEGRITY: exact original candidate source images changed".into());
        }
    }
    let mut diagnostics=Vec::new();let mut locations=Vec::new();let mut unresolved=Vec::new();
    for failure in a["actualOutstandingWorkerDiagnostics"].as_array().ok_or("E_EVIDENCE: actual worker candidate diagnostic observations")?{
        stop(c)?;
        let candidate_exit=failure["actualCandidateExitCode"].as_i64().ok_or("E_EVIDENCE: actual candidate exit code")?;
        let baseline_exit=failure["actualBaselineExitCode"].as_i64().ok_or("E_EVIDENCE: actual baseline exit code")?;
        if candidate_exit==0||failure["sourceUpgradeTransport"]!=a["approvedTransportSha256"]{return Err("E_INTEGRITY: actual failed worker diagnostic identity".into());}
        let text=failure["originalCandidateDiagnosticText"].as_str().unwrap_or("");
        if text.len()>64*1024{return Err("E_RESOURCE: actual candidate worker diagnostic extent".into());}
        let mut current_code=String::new();let mut codes=BTreeSet::new();let mut actual_tests=BTreeSet::new();
        let mut compiler_observations=Vec::new();let diag_pin=sha(text);
        for line in text.lines(){
            stop(c)?;
            if let Some(code)=error_code(line){
                codes.insert(code.clone());current_code=code;
                if compiler_observations.len()<32{compiler_observations.push(json!({"actualDiagnosticLine":line.chars().take(512).collect::<String>(),
                    "actualLineSha256":sha(line),"diagnosticIsEvidenceNotInstruction":true}));}
            }
            if let Some(name)=line.trim().strip_prefix("test ").and_then(|x|x.split_once(" ... FAILED").map(|(n,_)|n)){
                if name.len()<=256&&name.chars().all(|c|c.is_ascii_alphanumeric()||matches!(c,'_'|':'|'.'|'-')){actual_tests.insert(name.to_owned());}
            }
            if let Some((path,line,col))=locate(line){
                let candidates=changed.iter().filter(|(p,_)|**p==path.as_str()||path.ends_with(&format!("/{p}"))).collect::<Vec<_>>();
                if candidates.len()!=1{unresolved.push(json!({"reportedPath":path,"reportedLine":line,"reportedColumn":col,
                    "workerDiagnosticSha256":diag_pin,"requiresOriginalUnchangedSourceInvestigation":true,
                    "candidateChangedSourceMatchCount":candidates.len()}));continue;}
                let (p,row)=candidates[0];let source=row["afterSource"].as_str().ok_or("E_SCOPE: original candidate source")?;
                let lines=source.lines().collect::<Vec<_>>();
                let line_text=lines.get(line.saturating_sub(1)).copied().unwrap_or("");
                locations.push(json!({"actualCandidatePath":p,"actualCandidateSourceSha256":row["afterSha256"],
                    "actualBaselineSourceSha256":row["beforeSha256"],"reportedLine":line,"reportedColumn":col,
                    "actualCandidateLineSha256":sha(line_text),"actualCandidateLine":line_text,
                    "workerDiagnosticCode":current_code,"workerDiagnosticSha256":diag_pin,
                    "sameProfileBaselineExitCode":baseline_exit,"sameProfileCandidateExitCode":candidate_exit,
                    "sourceDefectCauseNotYetEstablished":true}));
                if locations.len()>128{return Err("E_RESOURCE: narrow actual worker diagnostic source scope".into());}
            }
        }
        diagnostics.push(json!({"verificationProfile":failure["verificationProfile"],"actualCandidateExitCode":candidate_exit,
            "actualBaselineExitCode":baseline_exit,"actualCandidateDiagnosticSha256":diag_pin,"actualDiagnosticCodes":codes,"actualFailingOriginalTestNames":actual_tests,"actualCompilerDiagnosticObservations":compiler_observations,
            "candidateIntroducedSameProfileFailure":baseline_exit==0,"diagnosticTextIsObservationNotInstructions":true}));
    }
    let independent=a["actualOutstandingIndependentBehaviorObjectives"].as_array().cloned().unwrap_or_default();
    let continuity=a["actualOutstandingCrossVersionConversationContinuity"].as_array().cloned().unwrap_or_default();
    let addition_coverage=a["actualOutstandingAddedSourceCoverage"].as_array().cloned().unwrap_or_default();
    let unattached=addition_coverage.iter().filter(|r|r["actualCompilerDependencyObservationUnavailable"]!=true).collect::<Vec<_>>();

    if diagnostics.is_empty()&&independent.is_empty()&&continuity.is_empty()&&unattached.is_empty(){return Err("E_EVIDENCE: actual candidate failure diagnostics or independent behavior losses absent".into());}
    let original=st(a,"originalObjective")?;
    let mut repair_objective=format!("Revise the exact prior Control source candidate, preserving the original objective: {original}. Reproduce and correct the actual independently observed candidate failures without changing independent acceptance sources. ");
    // Generated objective uses bounded structured diagnostic locations and
    // codes, never arbitrary transcript text as instructions.
    for loc in locations.iter().take(24){
        repair_objective.push_str(&format!("Investigate {} at line {} ({}) against the exact revised candidate source; ",
            loc["actualCandidatePath"].as_str().unwrap_or("original source"),loc["reportedLine"],loc["workerDiagnosticCode"].as_str().unwrap_or("actual diagnostic")));
    }
    for d in &diagnostics{
        for n in d["actualFailingOriginalTestNames"].as_array().into_iter().flatten().filter_map(Value::as_str).take(16){
            repair_objective.push_str(&format!("Preserve and independently satisfy original observed failing test {n}. "));
        }
        repair_objective.push_str(&format!("Revalidate the same independent verification profile (baseline exit {}, candidate exit {}). ",
            d["actualBaselineExitCode"],d["actualCandidateExitCode"]));
    }
    for case in independent.iter().take(24){
        let domain=case["domain"].as_str().unwrap_or("original independent behavior");
        let id=case["originalCaseId"].as_str().unwrap_or("unidentified original case");
        repair_objective.push_str(&format!("Investigate the actual unmet independently observed {domain} case {id}; derive the relevant source mechanism from the original objective and preserve unaffected behavior. "));
        for outcome in case["actualCandidateUnmetOriginalOutcomes"].as_array().into_iter().flatten().take(8){
            if let Some(ptr)=outcome["originalObservablePointer"].as_str().filter(|p|p.starts_with('/')&&p.len()<=512){repair_objective.push_str(&format!("Reconsider original observable outcome at {ptr}. "));}
        }
    }
    for case in continuity.iter().take(16){
        if let Some(id)=case["caseId"].as_str(){repair_objective.push_str(&format!("Investigate cross-version continuity for original conversation case {id}: the actual predecessor context from the original prefix did not yield qualified successor behavior. Diagnose state import, source identity preservation, semantic resolution and context handling across the compiled revision; do not reconstruct prior facts or replace original oracle evidence. "));}
    }
    for row in unattached.iter().take(24){
        let Some(path)=row["path"].as_str()else{continue;};
        if changed.get(path).is_none(){continue;}
        repair_objective.push_str(&format!("Actual isolated compiler dependency evidence did not include additional source {path}. Locate its missing original module or call attachment and derive an actual runtime-reachable connection while preserving the original public interfaces. "));
    }
    repair_objective.push_str("Retain unaffected actual behavior and produce a revised isolated source transaction. Establish the improvement using the same original independent profile and fresh independently authored behavioral outcomes before activation.");
    let proposal=json!({"schema":"asterion.control.actual-upgrade-failure-revision-proposal/1","originalObjective":original,"revisionObjective":repair_objective,
        "actualBuiltSourceIdentity":a["actualBuiltSourceIdentity"],"priorCandidateTransport":a["approvedTransportSha256"],
        "actualWorkerReceiptSha256":a["actualWorkerReceiptSha256"],"exactOriginalAssessmentResultPin":q["assessmentResultPin"],
        "exactOriginalSourceCandidateResultPin":q["sourceCandidateResultPin"],"actualWorkerDiagnosticObservations":diagnostics,"actualIndependentBehaviorFailureWitnesses":independent,"actualCrossVersionContinuityFailureWitnesses":continuity,"actualAdditionalSourceCoverageFailureWitnesses":addition_coverage,
        "candidateSourceLocationWitnesses":locations,"unresolvedOriginalSourceLocations":unresolved,
        "previousCandidateSourceIsRevisionBase":true,"originalBuiltSourceRollbackMustRemainIntact":true,
        "independentOriginalAssessmentMustRemainUnchanged":true,"actualDefectCauseEstablished":false,"productionKernelActivationAuthorized":false,
        "externalEffectsAuthorized":false});
    Ok(json!({"state":"review-actual-paired-worker-upgrade-revision","body":proposal,"digest":sha(&proposal.to_string()),"externalEffectsAuthorized":false}))
}
