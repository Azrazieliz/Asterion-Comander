//! One owned built-source improvement route. General diagnosis remains the
//! default; independently established original source declarations may also
//! introduce genuinely new attached owned modules. No production source
//! changes, build or install are performed by native computation.
#[path="self_upgrade_differential.rs"] mod differential;
#[path="self_source_development.rs"] mod whole_development;
#[path="self_source_operator_synthesis.rs"] mod operator_synthesis;
use super::{natural_source_project,nonempty,digest,repository_architecture_repair,compiler_diagnostic_adapter,compiler_source_repair,transfer_learning::Budget};
use std::collections::BTreeMap;
use serde_json::{json,Value};
use std::sync::atomic::AtomicBool;

fn actual_compiler_revision(q:&Value,snapshot:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let Some(observation)=q.get("actualOwnedCompilerFailureObservation")else{return Ok(None);};
 if observation["schema"]!="asterion.control.actual-owned-rust-compiler-failure-observation/1"||observation["exactPairedWorkerFailureRevalidated"]!=true||observation["externalEffectsAuthorized"]!=false||observation["actualBuiltSourceIdentity"]!=snapshot["revision"]||observation["priorCandidateTransport"]!=snapshot["priorCandidateTransport"]{return Err("E_INTEGRITY: previous actual owned compiler evidence identity changed".into());}
 let failures=observation["actualObservedFailures"].as_array().filter(|v|!v.is_empty()).ok_or("E_SCOPE: exact prior actual compiler failure observations")?;
 let mut raw=String::new();for row in failures{
  let text=row["originalCandidateDiagnosticText"].as_str().ok_or("E_SCOPE: exact actual compiler transcript")?;
  if row["verificationProfile"]!="reviewed-locked-offline-rust-integration-v1"||row["actualCandidateExitCode"].as_i64().is_none_or(|n|n==0)||row["diagnosticTextSha256"]!=compiler_diagnostic_adapter::sha(text){return Err("E_INTEGRITY: actual prior compiler transcript changed".into());}
  raw.push_str(text);raw.push('\n');
 }
 let mut files=BTreeMap::new();for f in snapshot["files"].as_array().ok_or("E_SCOPE: exact current isolated own source candidate")?{
    let path=nonempty(f,"path")?;let source=f["source"].as_str().ok_or("E_SCOPE: actual source bytes")?;
    if f["sha256"]!=compiler_diagnostic_adapter::sha(source)||files.insert(path,source.to_owned()).is_some(){return Err("E_INTEGRITY: current own source compiler repair preimage changed".into());}
 }
 let mut budget=Budget::new(q)?;budget.memory(q)?;let compiler=json!({"compiler":"cargo","diagnosticText":raw,"diagnosticSha256":compiler_diagnostic_adapter::sha(&raw),"sourceManifest":compiler_diagnostic_adapter::manifest(&files),"exitCode":failures[0]["actualCandidateExitCode"],"diagnosticTranscriptComplete":false});
 let normalized=compiler_diagnostic_adapter::normalize(&compiler,&files,&mut budget,c)?;let repaired=compiler_source_repair::propose(&normalized,&files,&mut budget,c)?;
 let edits=repaired["actualSourceTransaction"].as_array().ok_or("E_SCOPE: actual isolated compiler source transaction")?;
 // A failed implementation may propose exact source corrections, not edit
 // an independent assessment, build configuration or authority catalogue.
 let mut admitted=Vec::new();for edit in edits{
    let path=nonempty(edit,"path")?;if !(path.starts_with("native/control-")&&path.contains("/src/")&&path.ends_with(".rs")&&!path.ends_with("/independent_intelligence_suite.rs"))||path.split('/').any(|p|matches!(p,"test"|"tests"|"androidTest")){continue;}admitted.push(edit.clone());
 }
 if admitted.is_empty(){return Ok(None);}
 let tx=json!({"sourceEdits":admitted,"actualOriginalCompilerReceiptSha256":observation["actualWorkerReceiptSha256"],"actualPriorCandidateTransport":observation["priorCandidateTransport"],"independentAcceptanceSourcesModified":false});
 Ok(Some(json!({"schema":"asterion.control.actual-own-compiler-failure-source-candidate/1","state":"native-exact-prior-compiler-repair-source-candidate","isolatedSourceTransaction":tx,"actualCompilerSourceDiagnosis":normalized,"actualCompilerSourceRepairAlternatives":repaired["conflictingSourceRepairAlternatives"],"actualOwnedSourceConstructionRoute":"exact-actual-worker-compiler-diagnostic-source-repair","originalInstalledSourceIdentity":snapshot["revision"],"actualOriginalSourcePreimagesRevalidated":true,"actualCandidateCompilerExecutionEstablished":false,"independentOriginalBehaviorPreservationEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"complete":true,"objectiveComplete":false})))
}
fn actual_deficiency(q:&Value)->Result<Value,String>{let x=&q["actualUnifiedExperienceDeficiency"];if x.is_null(){return Ok(Value::Null);}let b=&x["body"];if q["hostOriginalUnifiedExperienceDeficiencyRevalidated"]!=true||x["digest"]!=asterion_store::persistence::hash(b.to_string().as_bytes())||b["schema"]!="asterion.control.actual-native-unfulfilled-competence-observation/1"||b["historicalValuesRetained"]!=false||b["stateWasHypotheticalSearchState"]!=true||b["actualWorldOutcomeEstablished"]!=false||b["externalEffectsAuthorized"]!=false||b["actualUnfulfilledTypedRoles"].as_array().is_none_or(|a|a.is_empty()){return Err("E_SCOPE: exact source-qualified unified native experience deficiency".into());}Ok(x.clone())}
fn bind_deficiency(child:&mut Value,q:&Value,deficiency:&Value){if !deficiency.is_null(){child["actualUnifiedExperienceDeficiency"]=deficiency.clone();child["hostOriginalUnifiedExperienceDeficiencyRevalidated"]=json!(true);}if let Some(w)=q.get("actualNativeFailureComponentWitnesses"){child["actualNativeFailureComponentWitnesses"]=w.clone();}}
pub(super) fn run(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let objective=nonempty(q,"probeObjective")?;let deficiency=actual_deficiency(q)?;
 let snapshot=&q["snapshot"];let revision=nonempty(snapshot,"revision")?;
 if snapshot["repositoryId"]!="Control/actual-built-intelligence"||revision.len()!=64||
    !revision.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))||
    snapshot["files"].as_array().is_none_or(|f|f.is_empty()){
    return Err("E_SCOPE: exact installed Control owned source snapshot required".into());
 }
 let history=&q["actualOwnedSourceConstructionHistory"];
 let mut prefer_alternative=false;let mut previous_route="";let mut unified_history=Vec::new();let mut persistent_typed_failure=false;let mut prior_typed_failure=false;
 if !history.is_null(){
    let rows=history["latestToEarliest"].as_array().filter(|v|!v.is_empty()).ok_or("E_SCOPE: actual reviewed source construction history")?;
    if history["schema"]!="asterion.control.actual-owned-source-construction-history/1"||history["allLinkedActualRecordsRevalidated"]!=true||history["actualOriginalBuiltSourceIdentity"]!=revision||rows[0]["candidateTransport"]!=snapshot["priorCandidateTransport"]{return Err("E_INTEGRITY: previous actual source construction history mismatch".into());}
    previous_route=rows[0]["actualOwnedSourceConstructionRoute"].as_str().unwrap_or("");
    for row in rows{let outcome=&row["actualUnifiedExperienceOutcome"];if outcome.is_null(){continue;}let b=&outcome["body"];if outcome["digest"]!=asterion_store::persistence::hash(b.to_string().as_bytes())||b["schema"]!="asterion.control.unified-native-experience-outcome/1"||b["mechanismKind"]!="native-source-architecture"||b["mechanismArtifactDigest"]!=row["candidateTransport"]||b["recoverablePredecessorArtifactDigest"]!=revision||b["actualEvaluationEstablished"]!=true||b["historicalValuesRetained"]!=false||b["activationAuthorized"]!=false||b["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: exact prior unified architecture qualification witness changed".into());}unified_history.push(outcome.clone());}
    prior_typed_failure=rows[0]["actualUnifiedExperienceOutcome"]["body"]["independentActualBehaviorFailed"]==true;
    persistent_typed_failure=rows.len()>=2&&history["actualPersistentComparableFailureObserved"]==true&&rows.iter().take(2).all(|r|r["actualUnifiedExperienceOutcome"]["body"]["independentActualBehaviorFailed"]==true);

    // Alternate construction paths only after recurrence of an exact comparable
    // independent failure, not merely after a failed compile or new test case.
    prefer_alternative=!previous_route.is_empty()&&(prior_typed_failure||history["actualPersistentComparableFailureObserved"]==true&&rows.iter().take(2).all(|r|r["actualOwnedSourceConstructionRoute"]==previous_route)&&rows.len()>=2);
 }
 let strategy_receipt=json!({"actualPreviousRoute":previous_route,"persistentComparableFailureLedToAlternativePreference":prefer_alternative,"actualLineageDigest":history["lineageDigest"],"priorIndependentOracleValuesProvided":false,"actualTypedArchitectureOutcomeLineageDigests":unified_history.iter().map(|r|&r["digest"]).collect::<Vec<_>>(),"actualRepeatedComparableIndependentTypedFailure":persistent_typed_failure,"actualPriorIndependentTypedFailure":prior_typed_failure,"actualUnifiedExperienceDeficiencyDigest":deficiency["digest"],"hypotheticalDeficiencyStateTreatedAsObservation":false});
 // Previous actual compiler failure can directly ground exact source edits
 // before a generic re-interpretation of the repair objective. Repeated
 // unchanged source transports remain rejected by the host evolutionary
 // lineage and independently observed builds.
 if q["checkpoint"].is_null()&&(!prefer_alternative||previous_route!="exact-actual-worker-compiler-diagnostic-source-repair"){
    match actual_compiler_revision(q,snapshot,c){Ok(Some(mut result))=>{result["actualEvolutionConstructionStrategy"]=strategy_receipt.clone();return Ok(result);},Ok(None)=>{},Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(e)=>return Err(e)}
 }
 let operator_cursor=q["checkpoint"]["body"]["schema"]=="asterion.control.self-source-operator-search-cursor/1";
 if operator_cursor||q["checkpoint"].is_null()&&q["actualOperatorSearchExhausted"]!=true{
    // Recurrence excludes the exact previously failing graph, not the
    // entire native synthesis route. A different graph can still be found.
    if let Some(mut result)=operator_synthesis::propose(q,c)?{result["actualEvolutionConstructionStrategy"]=strategy_receipt.clone();return Ok(result);}
    if operator_cursor{let mut fresh=q.clone();fresh.as_object_mut().unwrap().remove("checkpoint");fresh["actualOperatorSearchExhausted"]=json!(true);return run(&fresh,c);}
 }
 if q["checkpoint"].is_null()&&(!prefer_alternative||previous_route!="joint-historical-source-mechanism-transplantation"){
    if let Some(mut result)=differential::propose_mechanism_migration(q,c)?{result["actualEvolutionConstructionStrategy"]=strategy_receipt.clone();return Ok(result);}
 }
 if q["checkpoint"].is_null()&&(!prefer_alternative||previous_route!="exact-prior-single-source-differential-intervention"){
    if let Some(mut result)=differential::propose(q,c)?{result["actualEvolutionConstructionStrategy"]=strategy_receipt.clone();return Ok(result);}
 }
 let mut direct_issue=None;
 if q["checkpoint"].is_null()&&(!prefer_alternative||previous_route!="ordinary-original-source-declaration-and-module-extension")&&natural_source_project::admitted_original_declarations(&objective){
    let mut child=json!({"operation":"cognition.engineering.project.construct_ordinary_source",
      "objective":objective,"sourceRoot":format!("self-source:{revision}"),"snapshot":snapshot,"grant":q["grant"]});
    bind_deficiency(&mut child,q,&deficiency);if let Some(id)=q.get("requestId"){child["requestId"]=id.clone();}
    match natural_source_project::run(&child,c){
      Ok(mut candidate)=>{
        if matches!(candidate["targetLanguage"].as_str(),Some("rust"|"java"|"kotlin"))&&
           candidate["externalEffectsAuthorized"]==false&&candidate["publicationAuthorized"]==false&&
           candidate["isolatedSourceTransaction"]["sourceEdits"].as_array().is_some_and(|r|!r.is_empty()){
          let tx=candidate["isolatedSourceTransaction"].clone();
          // The host can reconstruct exact original/candidate source images
          // from this transaction and the immutable installed archive; don't
          // store a second complete copy of the owner's built source tree.
          if let Some(body)=candidate.as_object_mut(){body.remove("candidateSnapshot");body.remove("actualSourceTransaction");}
          candidate["isolatedSourceTransaction"]=tx;
          candidate["actualOwnedSourceConstructionRoute"]=json!("ordinary-original-source-declaration-and-module-extension");
          candidate["originalInstalledSourceIdentity"]=json!(revision);candidate["actualEvolutionConstructionStrategy"]=strategy_receipt.clone();
          return Ok(candidate);
        }
        direct_issue=Some("The original clauses did not establish a supported Rust/JVM owned-source edit.".to_owned());
      },
      Err(e) if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),
      Err(e)=>direct_issue=Some(e),
    }
 }
 let mut whole_development_issue=Value::Null;let mut completed_index=Value::Null;let whole_cursor=q["checkpoint"]["body"]["schema"]=="asterion.control.self-source-whole-development-cursor/1";
 if whole_cursor||q["checkpoint"].is_null()&&(!prefer_alternative||previous_route!="whole-original-source-development-and-coordinated-evolution"){
    let mut result=whole_development::run(q,&objective,&deficiency,c)?;result["actualEvolutionConstructionStrategy"]=strategy_receipt.clone();
    if result["state"]=="suspended"||result["actualSourceTransaction"]["sourceEdits"].as_array().is_some_and(|r|!r.is_empty())||result["state"]=="native-whole-owned-source-evolution-conflicting-candidates"{return Ok(result);}
    completed_index=result["actualCompletedOriginalIndexForFallback"].clone();if let Some(o)=result.as_object_mut(){o.remove("actualCompletedOriginalIndexForFallback");}whole_development_issue=result;
 }
 let mut architecture_issue=Value::Null;
 let architecture_cursor=q["checkpoint"]["body"]["schema"]=="asterion.control.self-source-architecture-cursor/1";
 if architecture_cursor||(q["checkpoint"].is_null()||whole_cursor)&&(!prefer_alternative||previous_route!="original-source-architecture-and-multi-module-repair")&&(repository_architecture_repair::applicable(&objective)||!deficiency.is_null()){
    let mut child=json!({"operation":"cognition.engineering.project.solve_original_goal","objective":objective,
        "sourceRoot":format!("self-source:{revision}"),"snapshot":snapshot,"grant":q["grant"]});
    bind_deficiency(&mut child,q,&deficiency);if completed_index.is_object(){child["index"]=completed_index.clone();}
    if architecture_cursor{
        let cp=&q["checkpoint"];let body=&cp["body"];
        if cp["digest"]!=digest("control.self-source-architecture.cursor",body)?||body["sourceIdentity"]!=revision||
           body["originalObjectiveSha256"]!=asterion_store::persistence::hash(objective.as_bytes())||body["actualUnifiedExperienceDeficiencyDigest"]!=deficiency["digest"]{
            return Err("E_INTEGRITY: exact original self architecture continuation changed".into());
        }
        child["architectureIndexCheckpoint"]=body["indexCheckpoint"].clone();
    }
    let mut budget=Budget::new(&child)?;budget.memory(&child)?;
    let memory=child["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
    use control_language_structure::{embedded,embedded_boundary,embedded_semantic,objective as language};
    let model=embedded::model(memory)?;let semantic=embedded_semantic::model(model,memory)?;let boundary=embedded_boundary::model(memory)?;
    let contract=language::source_contract(model,Some(semantic),Some(boundary),&objective,memory,c)?;
    match repository_architecture_repair::run(&child,&objective,&contract,&mut budget,c){
        Ok(Some(mut result))=>{
            if result["state"]=="native-original-architecture-index-incomplete"{
                let cp=result["architectureIndexCheckpoint"].clone();
                if cp.is_null(){return Err("E_RESOURCE: original architecture index did not retain a continuation".into());}
                let body=json!({"schema":"asterion.control.self-source-architecture-cursor/1","sourceIdentity":revision,
                    "originalObjectiveSha256":asterion_store::persistence::hash(objective.as_bytes()),"actualUnifiedExperienceDeficiencyDigest":deficiency["digest"],"indexCheckpoint":cp});
                let checkpoint=json!({"body":body,"digest":digest("control.self-source-architecture.cursor",&body)?});
                result["state"]=json!("suspended");result["checkpoint"]=checkpoint;result["progress"]=result["originalSourceIndexProgress"].clone();
                result.as_object_mut().unwrap().remove("architectureIndexCheckpoint");
                return Ok(result);
            }
            if result["actualSourceTransaction"]["sourceEdits"].as_array().is_some_and(|x|!x.is_empty()){
                result["actualOwnedSourceConstructionRoute"]=json!("original-source-architecture-and-multi-module-repair");
                result["originalInstalledSourceIdentity"]=json!(revision);result["actualEvolutionConstructionStrategy"]=strategy_receipt.clone();
                if let Some(body)=result.as_object_mut(){body.remove("candidateSnapshot");}
                return Ok(result);
            }
            architecture_issue=json!({"state":result["state"],"originalRequestedSourceRelations":result["originalRequestedSourceRelations"],
              "actualOriginalRepositoryImpact":result["actualOriginalRepositoryImpact"],"actualRuntimeBindingEstablished":false});
        },
        Ok(None)=>{},
        Err(e) if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),
        Err(e)=>architecture_issue=json!({"state":"architecture-source-evidence-unresolved","reason":e}),
    }
 }
 let mut child=q.clone();child["operation"]=json!("cognition.engineering.repository.objective_repair");if architecture_cursor||whole_cursor{child.as_object_mut().unwrap().remove("checkpoint");}if completed_index.is_object(){child["index"]=completed_index;}
 let mut result=super::execute_cancelable(&child,c)?;
 result["actualOwnedSourceConstructionRoute"]=json!("original-source-root-cause-diagnosis");result["actualEvolutionConstructionStrategy"]=strategy_receipt;
 if let Some(issue)=direct_issue{result["originalDirectSourceConstructionUnresolved"]=json!(issue);}
 if !architecture_issue.is_null(){result["originalArchitectureSourceDiagnosis"]=architecture_issue;}if !whole_development_issue.is_null(){result["actualWholeOwnedSourceDevelopmentUnresolved"]=whole_development_issue;}
 Ok(result)
}
