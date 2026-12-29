//! Keep one recoverable strongest observed source revision between exact
//! owner-reviewed compiler candidates. The rollback journal stores only the
//! source units that differ from the current candidate, revalidates every
//! original preimage and prior receipt summary, and never authorizes an
//! external build, installation, publication or fresh qualification.
use super::*;

#[derive(Clone)]pub(super) struct Incumbent{files:BTreeMap<String,String>,record:Value}
impl Incumbent{pub(super) fn observation(&self)->&Value{&self.record}}
fn observed_record(body:&Value,history:&Value)->Result<Value,String>{
 let generation=history["generation"].as_u64().ok_or("E_SCOPE: original observed incumbent generation")?;
 let matched=history["matchedOriginalProbeIds"].as_array().cloned().ok_or("E_SCOPE: original observed incumbent matched probes")?;
 let actual=history["actualReportedProbeObservations"].as_array().ok_or("E_SCOPE: original observed incumbent probe receipts")?;
 let expected=body["independentProbePlan"].as_array().ok_or("E_SCOPE: original incumbent probe plan")?.len();
 let complete=actual.len()==expected&&actual.iter().all(|r|r["actualWorkerObservationPresent"]==true);
 let compiled=history["compilerExitCode"]==0;
 let fresh=compiled&&expected>0&&complete&&matched.len()==expected&&history["actualIndependentAcceptanceExitCode"]==0&&history["actualProbeEvidenceRole"]=="independent-original";
 Ok(json!({"actualObservedGeneration":generation,"actualOriginalSourceManifest":history["sourceManifest"],"actualOriginalWorkerReceiptSha256":history["workerReceiptSha256"],"actualOriginalApprovedPlanSha256":history["approvedPlanSha256"],"actualOriginalWorkerProfileSha256":history["workerProfileSha256"],"actualOriginalWorkerImageDigest":history["workerImageDigest"],"actualOriginalReportedCompilerAccepted":compiled,"actualOriginalMatchedProbeIds":matched,"actualAllOriginalProbeObservationsPresent":complete,"actualFreshIndependentOriginalBehaviorReported":fresh,"actualNativeHostAuthenticationEstablished":false}))
}
fn matched(v:&Value)->BTreeSet<String>{v["actualOriginalMatchedProbeIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn record_manifest(v:&Value)->&Value{&v["actualOriginalSourceManifest"]}
/// A retained incumbent is meaningful only if exact reconstructed source
/// bytes match a previous actual source-manifest and receipt summary. The
/// current candidate's own claimed score cannot establish the incumbent.
pub(super) fn reopen(body:&Value,current:&BTreeMap<String,String>,history:&[Value])->Result<Option<Incumbent>,String>{
 let sealed=&body["retainedOriginalSourceIncumbent"];if sealed.is_null(){return Ok(None);}if u64::try_from(history.len()).ok()!=body["generation"].as_u64()||history.iter().enumerate().any(|(i,r)|r["generation"].as_u64()!=u64::try_from(i).ok()){return Err("E_INTEGRITY: original incumbent prior generation lineage changed".into());}let row=&sealed["body"];
 if row["schema"]!="asterion.control.original-source-incumbent-recovery/1"||sealed["digest"]!=digest("control.original-source-incumbent-recovery",row)?||row["actualOriginalObjectiveSha256"]!=body["originalObjectiveSha256"]||row["actualCurrentCandidateSourceManifest"]!=json!(adapter::manifest(current))||row["externalEffectsAuthorized"]!=false||row["productionActivationAuthorized"]!=false||row["publicationAuthorized"]!=false{return Err("E_INTEGRITY: exact original source incumbent recovery changed".into());}
 let record=&row["actualOriginalIncumbentObservation"];let generation=record["actualObservedGeneration"].as_u64().ok_or("E_SCOPE: retained original incumbent generation")?;let prior=history.iter().find(|r|r["generation"]==json!(generation)).ok_or("E_INTEGRITY: retained original incumbent observation absent from source lineage")?;
 if observed_record(body,prior)?!=*record{return Err("E_INTEGRITY: retained source incumbent receipt summary changed".into());}
 let manifest=record_manifest(record).as_object().ok_or("E_SCOPE: original incumbent source manifest")?;if current.keys().ne(manifest.keys()){return Err("E_INTEGRITY: original incumbent candidate source unit scope changed".into());}
 let mut files=current.clone();let mut seen=BTreeSet::new();for patch in row["actualRecoverableOriginalSourceUnits"].as_array().ok_or("E_SCOPE: original incumbent rollback journal")?{let path=nonempty(patch,"path")?;let original=patch["originalIncumbentSource"].as_str().ok_or("E_SCOPE: exact retained original incumbent bytes")?;let active=current.get(&path).ok_or("E_INTEGRITY: original incumbent current source unit absent")?;
  if !seen.insert(path.clone())||patch["actualCurrentSourceSha256"]!=adapter::sha(active)||patch["actualOriginalIncumbentSourceSha256"]!=adapter::sha(original)||manifest.get(&path)!=Some(&patch["actualOriginalIncumbentSourceSha256"])||original==active{return Err("E_INTEGRITY: exact incumbent source journal preimage changed".into());}files.insert(path,original.to_owned());}
 if json!(adapter::manifest(&files))!=*record_manifest(record){return Err("E_INTEGRITY: original incumbent recovery omitted changed source units".into());}Ok(Some(Incumbent{files,record:record.clone()}))
}
/// Retain the incumbent unless an actual source observation dominates its
/// observed capability set. Incomparable partial results do not overwrite
/// prior stronger behavior. Compiler-only success stays a separate fact.
pub(super) fn choose(body:&Value,current:&BTreeMap<String,String>,history:&[Value],prior:Option<Incumbent>)->Result<(Incumbent,Value),String>{
 let latest=history.last().ok_or("E_INTEGRITY: original current observation history missing")?;let candidate=observed_record(body,latest)?;if record_manifest(&candidate)!=&json!(adapter::manifest(current)){return Err("E_INTEGRITY: current observation source manifest changed".into());}
 let Some(prior)=prior else{return Ok((Incumbent{files:current.clone(),record:candidate},json!({"actualOriginalRecoveryBaselineEstablished":true,"actualPriorIncumbentSuperseded":false})));};
 let old=matched(&prior.record);let new=matched(&candidate);let preserves=old.is_subset(&new);let old_compiled=prior.record["actualOriginalReportedCompilerAccepted"]==true;let new_compiled=candidate["actualOriginalReportedCompilerAccepted"]==true;
 let old_fresh=prior.record["actualFreshIndependentOriginalBehaviorReported"]==true;let new_fresh=candidate["actualFreshIndependentOriginalBehaviorReported"]==true;
 let stronger=preserves&&(!old_compiled||new_compiled)&&(!old_fresh||new_fresh)&&(new_compiled&&!old_compiled||new.len()>old.len()&&new_compiled||new_fresh&&!old_fresh);
 let comparison=json!({"actualPriorIncumbentObservation":prior.record,"actualCurrentCandidateObservation":candidate,"actualPreviouslyObservedIncumbentProbeSetPreserved":preserves,"actualCurrentCandidateAddsPreviouslyUnmatchedProbeIds":new.difference(&old).collect::<Vec<_>>(),"actualCurrentCandidateLosesIncumbentProbeIds":old.difference(&new).collect::<Vec<_>>(),"actualCurrentAndIncumbentBehaviorSetsIncomparable":!preserves&&!new.is_subset(&old),"actualPriorIncumbentSuperseded":stronger,"actualIndependentCompetenceNotInferredFromCompilerSuccess":true});
 Ok((if stronger{Incumbent{files:current.clone(),record:candidate}}else{prior},comparison))
}
pub(super) fn seal_for(incumbent:&Incumbent,candidate:&BTreeMap<String,String>,objective:&Value)->Result<Value,String>{
 if incumbent.files.keys().ne(candidate.keys()){return Err("E_INTEGRITY: next source candidate changes original incumbent recovery inventory".into());}
 let changes=incumbent.files.iter().filter(|(p,s)|candidate.get(*p)!=Some(*s)).map(|(p,s)|json!({"path":p,"actualCurrentSourceSha256":adapter::sha(&candidate[p]),"actualOriginalIncumbentSourceSha256":adapter::sha(s),"originalIncumbentSource":s})).collect::<Vec<_>>();
 let body=json!({"schema":"asterion.control.original-source-incumbent-recovery/1","actualOriginalObjectiveSha256":objective,"actualCurrentCandidateSourceManifest":adapter::manifest(candidate),"actualOriginalIncumbentObservation":incumbent.record,"actualRecoverableOriginalSourceUnits":changes,"actualSingleRecoverableObservedSourceIncumbentRetained":true,"actualUnchangedSourceUnitsNotDuplicated":true,"actualNativeHostAuthenticationEstablished":false,"externalEffectsAuthorized":false,"productionActivationAuthorized":false,"publicationAuthorized":false});Ok(json!({"body":body,"digest":digest("control.original-source-incumbent-recovery",&body)?}))
}
/// An observed stronger source revision is exposed as an exact isolated
/// recovery artifact, not applied as a side effect. Existing review remains
/// mandatory for any actual repository modification or new worker execution.
pub(super) fn recovery(incumbent:&Incumbent,current:&BTreeMap<String,String>,body:&Value)->Result<Option<Value>,String>{
 if &incumbent.files==current{return Ok(None);}let transaction=current.iter().filter(|(p,s)|incumbent.files.get(*p)!=Some(*s)).map(|(p,s)|{let original=&incumbent.files[p];json!({"path":p,"beforeSource":s,"beforeSha256":adapter::sha(s),"afterSource":original,"afterSha256":adapter::sha(original)})}).collect::<Vec<_>>();
 let result=json!({"schema":"asterion.control.original-observed-source-incumbent-recovery-candidate/1","state":"native-exact-prior-source-recovery-awaits-existing-review","originalObjective":body["originalObjective"],"originalObligationContract":body["originalObligationContract"],"actualOriginalCandidateSourceManifest":adapter::manifest(current),"candidateSourceManifest":adapter::manifest(&incumbent.files),"candidateSourceFiles":adapter::pack(&incumbent.files),"actualSourceTransaction":{"sourceEdits":transaction},"actualPriorOriginalObservedSourceIncumbent":incumbent.record,"actualOriginalReviewedWorkerProfileKind":body["requiredWorkerProfileKind"],"actualOriginalSourceBytesExactlyRecoverable":true,"actualNewCompilerOrBehaviorExecutionEstablished":false,"actualOriginalPreviousObservationNotFreshQualification":true,"actualNativeHostAuthenticationEstablished":false,"ownerApprovalRequired":true,"newBuildAuthorized":false,"originalRepositoryModified":false,"externalEffectsAuthorized":false,"productionActivationAuthorized":false,"publicationAuthorized":false});Ok(Some(result))
}
