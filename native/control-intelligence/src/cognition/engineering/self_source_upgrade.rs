//! One owned built-source improvement route. General diagnosis remains the
//! default; independently established original source declarations may also
//! introduce genuinely new attached owned modules. No production source
//! changes, build or install are performed by native computation.
use super::{natural_source_project,nonempty};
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
 let mut direct_issue=None;
 if q["checkpoint"].is_null()&&natural_source_project::admitted_original_declarations(&objective){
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
          candidate["originalInstalledSourceIdentity"]=json!(revision);
          return Ok(candidate);
        }
        direct_issue=Some("The original clauses did not establish a supported Rust/JVM owned-source edit.".to_owned());
      },
      Err(e) if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),
      Err(e)=>direct_issue=Some(e),
    }
 }
 let mut child=q.clone();child["operation"]=json!("cognition.engineering.repository.objective_repair");
 let mut result=super::execute_cancelable(&child,c)?;
 result["actualOwnedSourceConstructionRoute"]=json!("original-source-root-cause-diagnosis");
 if let Some(issue)=direct_issue{result["originalDirectSourceConstructionUnresolved"]=json!(issue);}
 Ok(result)
}
