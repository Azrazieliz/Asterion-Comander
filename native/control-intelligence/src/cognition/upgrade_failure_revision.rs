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
/// Longitudinal comparison is by exact original input and independent oracle
/// witness, or by the same configured profile on the identical built baseline.
/// Missing prior observations are unknown, not successes. This prevents a
/// self-evolution cycle from counting changed test selection as improvement.
fn observations(row:&Value)->R<BTreeMap<String,(String,bool)>>{
    let mut out=BTreeMap::new();
    let mut add=|identity:Value,label:String,passed:bool|->R<()>{
        let key=sha(&identity.to_string());if out.insert(key,(label,passed)).is_some(){return Err("E_INTEGRITY: duplicate longitudinal evolution outcome identity".into());}Ok(())
    };
    for r in row["profiles"].as_array().ok_or("E_SCOPE: exact profile lineage outcomes")?{
        let profile=st(r,"profile")?;let baseline=r["baselineExitCode"].as_i64().ok_or("E_SCOPE: exact baseline profile outcome")?;
        let candidate=r["candidateExitCode"].as_i64().ok_or("E_SCOPE: exact successor profile outcome")?;
        add(json!(["profile",st(r,"exactIndependentProfileIdentity")?,baseline]),format!("configured verification profile {profile}"),candidate==0)?;
    }
    for r in row["cases"].as_array().ok_or("E_SCOPE: exact independent lineage outcomes")?{
        let case=st(r,"caseId")?;let domain=st(r,"domain")?;
        if !r["originalInputWitness"].is_object()||!r["independentOriginalOracleWitness"].is_object(){return Err("E_EVIDENCE: exact comparable original case witnesses".into());}
        add(json!(["case",case,domain,r["originalInputWitness"],r["independentOriginalOracleWitness"]]),format!("independent {domain} case {case}"),r["candidateMatchedOriginalOracle"].as_bool().ok_or("E_EVIDENCE: measured independent lineage outcome")?)?;
    }
    for r in row["continuity"].as_array().ok_or("E_SCOPE: exact continuity lineage outcomes")?{
        let case=st(r,"caseId")?;
        add(json!(["continuity",case,st(r,"actualOriginalPrefixContextSha256")?,st(r,"exactOriginalFinalTurnSha256")?]),format!("cross-version conversation {case}"),r["candidateContinuedOriginalContext"].as_bool().ok_or("E_EVIDENCE: measured continuity lineage outcome")?)?;
    }
    Ok(out)
}
/// Compare actual source-change edges with the exact same independent
/// behavior observed at both endpoints. A changed path co-occurring with a
/// regression is a diagnostic hypothesis, not a causal proof. Control
/// compares all cochanged files and unchanged-outcome controls before
/// suggesting a genuinely differential next investigation.
fn source_outcome_associations(rows:&[Value],maps:&[BTreeMap<String,(String,bool)>],c:&AtomicBool)->R<Value>{
    type State=Option<String>;
    fn pins(row:&Value)->R<Option<BTreeMap<String,(State,String)>>>{
        let Some(p)=row.get("actualCandidateChangedSourcePins")else{return Ok(None);};let p=p.as_object().ok_or("E_SCOPE: exact assessed source change pins")?;
        if p.len()>1024{return Err("E_RESOURCE: assessed source change extent".into());}
        let mut out=BTreeMap::new();for(path,entry)in p{
            let hex=|s:&str|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit());
            if path.is_empty()||path.len()>512||path.starts_with('/')||path.split('/').any(|p|matches!(p,""|"."|"..")){return Err("E_SCOPE: assessed source path".into());}
            let after=st(entry,"afterSha256")?;let before=entry["beforeSha256"].as_str().map(str::to_owned);
            if !hex(after)||(!entry["beforeSha256"].is_null()&&before.as_ref().is_none_or(|p|!hex(p))){return Err("E_INTEGRITY: assessed source change pin".into());}
            out.insert(path.clone(),(before,after.to_owned()));
        }Ok(Some(out))
    }
    let mut images=Vec::new();for r in rows{images.push(pins(r)?);}
    let mut edges=Vec::new();let mut hypotheses=BTreeMap::<(String,String),(usize,usize,usize,usize,BTreeSet<usize>)>::new();
    for i in 0..rows.len().saturating_sub(1){stop(c)?;
        let(Some(new),Some(old))=(&images[i],&images[i+1])else{continue;};
        let union=new.keys().chain(old.keys()).cloned().collect::<BTreeSet<_>>();
        let mut delta=BTreeSet::new();for path in union{
            let a=new.get(&path);let b=old.get(&path);
            if a.zip(b).is_some_and(|(x,y)|x.0!=y.0){return Err("E_INTEGRITY: assessed original source baseline changed".into());}
            let current=a.map(|x|Some(x.1.clone())).unwrap_or_else(||b.and_then(|x|x.0.clone()));
            let prior=b.map(|x|Some(x.1.clone())).unwrap_or_else(||a.and_then(|x|x.0.clone()));
            if current!=prior{delta.insert(path);}
        }
        let mut differences=Vec::new();
        for(key,(label,pass))in &maps[i]{let Some((_,previous))=maps[i+1].get(key)else{continue;};
            let changed=*pass!=*previous;if changed{differences.push(json!({"exactObservation":key,"label":label,"olderPassed":previous,"newerPassed":pass}));}
            for path in &delta{let item=hypotheses.entry((key.clone(),path.clone())).or_default();item.4.insert(i);
                match (*previous,*pass){(true,false)=>{item.0+=1;if delta.len()==1{item.3+=1;}},(false,true)=>item.1+=1,_=>item.2+=1}
            }
        }
        edges.push(json!({"newerCandidateTransport":rows[i]["candidateTransport"],"olderCandidateTransport":rows[i+1]["candidateTransport"],"exactDifferingSourcePaths":delta,"sameOriginalObservationOutcomeChanges":differences,"unmatchedObservationsExcluded":true}));
    }
    let mut candidates=Vec::new();for((key,path),(regressed,improved,stable,isolated,edge_ids))in hypotheses{
        let Some((label,false))=maps.first().and_then(|m|m.get(&key))else{continue;};
        if regressed==0{continue;}
        let controls=edges.len().saturating_sub(edge_ids.len());
        candidates.push((isolated,regressed,stable, path.clone(),json!({"actualOriginalObservationIdentity":key,"originalObservationLabel":label,"candidateSourcePath":path,"observedRegressionWhileChanged":regressed,"observedImprovementWhileChanged":improved,"observedStableOutcomeWhileChanged":stable,"singleChangedPathRegressionTransitions":isolated,"otherObservedSourceTransitions":controls,"independentCausalDefectEstablished":false,"freshDifferentialSourceInvestigationRequired":true})));
    }
    candidates.sort_by(|a,b|b.0.cmp(&a.0).then(b.1.cmp(&a.1)).then(a.2.cmp(&b.2)).then(a.3.cmp(&b.3)));
    Ok(json!({"actualComparedAdjacentSourceTransitions":edges,"leadingCurrentRegressionSourceHypotheses":candidates.into_iter().take(32).map(|p|p.4).collect::<Vec<_>>(),"sourceChangeIsNotEstablishedCausality":true,"independentOracleValuesCopied":false}))
}
fn longitudinal(q:&Value,a:&Value,c:&AtomicBool)->R<(String,Value)>{
    let Some(history)=q.get("actualEvolutionLineage")else{return Ok((st(a,"originalObjective")?.to_owned(),Value::Null));};
    if history["schema"]!="asterion.control.actual-source-upgrade-lineage/1"||history["allLinkedActualRecordsRevalidated"]!=true||history["actualOriginalBuiltSourceIdentity"]!=a["actualBuiltSourceIdentity"]{return Err("E_SCOPE: actual reviewed evolution ancestry required".into());}
    let mut unsigned=history.clone();unsigned.as_object_mut().ok_or("E_SCOPE: actual evolution ancestry object")?.remove("digest");
    if history["digest"]!=sha(&unsigned.to_string()){return Err("E_INTEGRITY: exact actual evolution ancestry body changed".into());}
    let rows=history["latestToEarliest"].as_array().filter(|v|!v.is_empty()&&v.len()<=64).ok_or("E_SCOPE: bounded linked actual evolution ancestry")?;
    let newest=&rows[0];if newest["assessmentResultPin"]!=q["assessmentResultPin"]||newest["candidateResultPin"]!=q["sourceCandidateResultPin"]||newest["candidateTransport"]!=a["approvedTransportSha256"]||newest["workerReceiptSha256"]!=a["actualWorkerReceiptSha256"]{return Err("E_INTEGRITY: newest actual upgrade ancestry row changed".into());}
    let mut maps=Vec::new();let mut unique=BTreeSet::new();for row in rows{stop(c)?;if !unique.insert(st(row,"assessmentTaskId")?){return Err("E_INTEGRITY: cyclic actual upgrade lineage".into());}maps.push(observations(row)?);}
    let mut comparisons=Vec::new();for (k,(label,current)) in &maps[0]{stop(c)?;
        let previous=maps.iter().skip(1).find_map(|m|m.get(k));let consecutive_failures=if *current{0}else{maps.iter().take_while(|m|m.get(k).is_some_and(|(_,passed)|!*passed)).count()};
        if previous.is_none()&&consecutive_failures<=1{continue;}
        let old=previous.map(|(_,v)|*v);comparisons.push(json!({"exactComparableObservationIdentity":k,"originalObservationLabel":label,"latestActualOutcomePassed":current,"priorActualComparableOutcomePassed":old,"consecutiveActuallyObservedFailures":consecutive_failures,"actualPreviouslyObservedImprovement":old==Some(false)&&*current,"actualPreviouslyObservedRegression":old==Some(true)&&!*current}));
    }
    let repeated=rows.iter().skip(1).any(|row|row["candidateTransport"]==newest["candidateTransport"]);
    let source_associations=source_outcome_associations(rows,&maps,c)?;
    Ok((st(history,"originalOwnerObjective")?.to_owned(),json!({"schema":"asterion.control.longitudinal-source-evolution-observations/1","exactActualEvolutionLineageDigest":history["digest"],"actualLinkedRevisionAssessments":rows.len(),"actualComparablePriorOutcomes":comparisons,"actualSourceChangeOutcomeAssociations":source_associations,"identicalFailedCandidateTransportPreviouslyObserved":repeated,"missingObservationsAreUnknown":true,"independentOracleValuesCopied":false})))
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
    let (original,longitudinal)=longitudinal(q,a,c)?;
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
            if let Some(ptr)=outcome["originalObservablePointer"].as_str().or_else(||outcome["originalAssertion"]["outputPointer"].as_str()).filter(|p|p.starts_with('/')&&p.len()<=512){repair_objective.push_str(&format!("Reconsider original observable outcome at {ptr}. "));}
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
    if let Some(prior)=longitudinal["actualComparablePriorOutcomes"].as_array(){
        for r in prior.iter().filter(|r|r["actualPreviouslyObservedRegression"]==true||r["consecutiveActuallyObservedFailures"].as_u64().unwrap_or(0)>1).take(24){
            let label=r["originalObservationLabel"].as_str().unwrap_or("independent observation");
            if r["actualPreviouslyObservedRegression"]==true{repair_objective.push_str(&format!("Recover previously actually correct behavior in {label} without losing other verified improvements. "));}
            else{repair_objective.push_str(&format!("{label} remained incorrect in {} consecutive actually observed source candidates. Investigate the shared representation, dependency architecture or execution mechanism; derive a different source approach rather than repeating the previous revision. ",r["consecutiveActuallyObservedFailures"]));}
        }
    }
    for row in longitudinal["actualSourceChangeOutcomeAssociations"]["leadingCurrentRegressionSourceHypotheses"].as_array().into_iter().flatten().take(8){
        if row["singleChangedPathRegressionTransitions"].as_u64().unwrap_or(0)>0||row["observedRegressionWhileChanged"].as_u64().unwrap_or(0)>1{
            repair_objective.push_str(&format!("Investigate the differential source change {} against the original comparable behavior {}; this source changed during observed regression, but causality requires independent investigation. Preserve other verified mechanisms. ",row["candidateSourcePath"].as_str().unwrap_or("original source"),row["originalObservationLabel"].as_str().unwrap_or("original behavior")));
        }
    }
    if longitudinal["identicalFailedCandidateTransportPreviouslyObserved"]==true{repair_objective.push_str("This exact failed source candidate has already been observed. Derive a materially different source solution. ");}
    repair_objective.push_str("Retain unaffected actual behavior and produce a revised isolated source transaction. Establish the improvement using the same original independent profile and fresh independently authored behavioral outcomes before activation.");
    let proposal=json!({"schema":"asterion.control.actual-upgrade-failure-revision-proposal/1","originalObjective":original,"revisionObjective":repair_objective,
        "actualBuiltSourceIdentity":a["actualBuiltSourceIdentity"],"priorCandidateTransport":a["approvedTransportSha256"],
        "actualWorkerReceiptSha256":a["actualWorkerReceiptSha256"],"exactOriginalAssessmentResultPin":q["assessmentResultPin"],
        "exactOriginalSourceCandidateResultPin":q["sourceCandidateResultPin"],"actualWorkerDiagnosticObservations":diagnostics,"actualIndependentBehaviorFailureWitnesses":independent,"actualCrossVersionContinuityFailureWitnesses":continuity,"actualAdditionalSourceCoverageFailureWitnesses":addition_coverage,
        "candidateSourceLocationWitnesses":locations,"unresolvedOriginalSourceLocations":unresolved,"actualLongitudinalEvolutionObservations":longitudinal,
        "previousCandidateSourceIsRevisionBase":true,"originalBuiltSourceRollbackMustRemainIntact":true,
        "independentOriginalAssessmentMustRemainUnchanged":true,"actualDefectCauseEstablished":false,"productionKernelActivationAuthorized":false,
        "externalEffectsAuthorized":false});
    Ok(json!({"state":"review-actual-paired-worker-upgrade-revision","body":proposal,"digest":sha(&proposal.to_string()),"externalEffectsAuthorized":false}))
}
