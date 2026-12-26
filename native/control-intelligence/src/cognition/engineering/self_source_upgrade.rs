//! One owned built-source improvement route. General diagnosis remains the
//! default; independently established original source declarations may also
//! introduce genuinely new attached owned modules. No production source
//! changes, build or install are performed by native computation.
use super::{natural_source_project,nonempty,digest,repository_architecture_repair,transfer_learning::Budget};
use serde_json::{json,Value};
use std::sync::atomic::AtomicBool;

pub(super) fn run(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let objective=nonempty(q,"probeObjective")?;
 let snapshot=&q["snapshot"];let revision=nonempty(snapshot,"revision")?;
 if snapshot["repositoryId"]!="Control/actual-built-intelligence"||revision.len()!=64||
    !revision.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))||
    snapshot["files"].as_array().is_none_or(|f|f.is_empty()){
    return Err("E_SCOPE: exact installed Control owned source snapshot required".into());
 }
 let history=&q["actualOwnedSourceConstructionHistory"];
 let mut prefer_alternative=false;let mut previous_route="";
 if !history.is_null(){
    let rows=history["latestToEarliest"].as_array().filter(|v|!v.is_empty()&&v.len()<=64).ok_or("E_SCOPE: actual reviewed source construction history")?;
    if history["schema"]!="asterion.control.actual-owned-source-construction-history/1"||history["allLinkedActualRecordsRevalidated"]!=true||history["actualOriginalBuiltSourceIdentity"]!=revision||rows[0]["candidateTransport"]!=snapshot["priorCandidateTransport"]{return Err("E_INTEGRITY: previous actual source construction history mismatch".into());}
    previous_route=rows[0]["actualOwnedSourceConstructionRoute"].as_str().unwrap_or("");
    // Alternate construction paths only after recurrence of an exact comparable
    // independent failure, not merely after a failed compile or new test case.
    prefer_alternative=history["actualPersistentComparableFailureObserved"]==true&&!previous_route.is_empty()&&rows.iter().take(2).all(|r|r["actualOwnedSourceConstructionRoute"]==previous_route)&&rows.len()>=2;
 }
 let strategy_receipt=json!({"actualPreviousRoute":previous_route,"persistentComparableFailureLedToAlternativePreference":prefer_alternative,"actualLineageDigest":history["lineageDigest"],"priorIndependentOracleValuesProvided":false});
 let mut direct_issue=None;
 if q["checkpoint"].is_null()&&(!prefer_alternative||previous_route!="ordinary-original-source-declaration-and-module-extension")&&natural_source_project::admitted_original_declarations(&objective){
    let mut child=json!({"operation":"cognition.engineering.project.construct_ordinary_source",
      "objective":objective,"sourceRoot":format!("self-source:{revision}"),"snapshot":snapshot,"grant":q["grant"]});
    if let Some(id)=q.get("requestId"){child["requestId"]=id.clone();}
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
 let mut architecture_issue=Value::Null;
 let architecture_cursor=q["checkpoint"]["body"]["schema"]=="asterion.control.self-source-architecture-cursor/1";
 if architecture_cursor||q["checkpoint"].is_null()&&(!prefer_alternative||previous_route!="original-source-architecture-and-multi-module-repair")&&repository_architecture_repair::applicable(&objective){
    let mut child=json!({"operation":"cognition.engineering.project.solve_original_goal","objective":objective,
        "sourceRoot":format!("self-source:{revision}"),"snapshot":snapshot,"grant":q["grant"]});
    if architecture_cursor{
        let cp=&q["checkpoint"];let body=&cp["body"];
        if cp["digest"]!=digest("control.self-source-architecture.cursor",body)?||body["sourceIdentity"]!=revision||
           body["originalObjectiveSha256"]!=asterion_store::persistence::hash(objective.as_bytes()){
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
                    "originalObjectiveSha256":asterion_store::persistence::hash(objective.as_bytes()),"indexCheckpoint":cp});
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
 let mut child=q.clone();child["operation"]=json!("cognition.engineering.repository.objective_repair");if architecture_cursor{child.as_object_mut().unwrap().remove("checkpoint");}
 let mut result=super::execute_cancelable(&child,c)?;
 result["actualOwnedSourceConstructionRoute"]=json!("original-source-root-cause-diagnosis");result["actualEvolutionConstructionStrategy"]=strategy_receipt;
 if let Some(issue)=direct_issue{result["originalDirectSourceConstructionUnresolved"]=json!(issue);}
 if !architecture_issue.is_null(){result["originalArchitectureSourceDiagnosis"]=architecture_issue;}
 Ok(result)
}
