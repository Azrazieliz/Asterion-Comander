//! Reconstruct an interface candidate from actual render evidence and exact
//! source pins. Generic layout corrections are compiled from observed
//! usability/geometry violations, not from domain-specific application names.
use super::{digest,required,resident_bytes};use serde_json::{json,Value};use std::sync::atomic::{AtomicBool,Ordering};
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
pub(super) fn revise(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let prior=required(q,"interface")?;let evidence=required(q,"renderEvidence")?;
 if prior["schema"]=="asterion.control.replica-algebra-invention/1"{return super::replica_invention::revise(q,cancel);}
 if prior["schema"]=="asterion.control.index-mechanism-invention/1"{return super::index_invention::revise(q,cancel);}
 if prior["schema"]!="asterion.control.interface-invention/1"||!matches!(prior["state"].as_str(),Some("native-interactive-source-proposed"|"native-interface-revision-proposed"))||
    prior["originalMechanismDigest"]!=evidence["mechanismDigest"]||evidence["actualChromiumRendered"]!=true{return Err("E_REVISION: exact rendered original mechanism interface required".into());}
 let mut files=prior["generatedFiles"].as_array().ok_or("E_UI: original source files")?.clone();
 let pins=evidence["sourcePins"].as_object().ok_or("E_REVISION: exact rendered source pins")?;
 if pins.len()!=files.len(){return Err("E_REVISION: rendered source extent changed".into());}
 for f in &files{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: interface source revision".into());}
  let path=f["path"].as_str().ok_or("E_UI: file path")?;let data=f["source"].as_str().ok_or("E_UI: file source")?;
  if f["sha256"]!=sha(data)||pins.get(path)!=Some(&f["sha256"]){return Err("E_REVISION: rendered source file changed".into());}
 }
 let mut reasons=vec![];let mut declarations=String::new();
 let mobile=&evidence["mobile"];let desktop=&evidence["desktop"];
 let minimum=prior["interfacePlan"]["deviceLayout"]["minimumTouchTargetPx"].as_u64().unwrap_or(44);
 let primary_hidden=mobile["primaryVisibleInitial"]==false;
 if primary_hidden{
  reasons.push(json!({"observedProblem":"primary action outside initial compact viewport","observation":mobile["primaryVisibleInitial"],"derivedCorrection":"persistent accessible compact primary action while editing","sourceMetric":"mobile.primaryVisibleInitial"}));
  declarations.push_str(r#"
@media(max-width:780px){
  #result-panel .surface-heading .button-row{position:fixed;z-index:20;left:15px;right:15px;bottom:max(12px,env(safe-area-inset-bottom));display:flex;flex-wrap:nowrap;gap:8px;background:var(--paper);border:1px solid var(--line);border-radius:15px;padding:9px;box-shadow:0 6px 24px #17255425}
  #result-panel .surface-heading .button-row #solve{flex:1;width:auto}
  #result-panel .surface-heading .button-row #cancel-solve{width:auto;flex-shrink:0}
  .app{padding-bottom:110px}
}
"#);
 }
 if [mobile,desktop].iter().any(|r|r["overflowPx"].as_u64().unwrap_or(0)>0){
  reasons.push(json!({"observedProblem":"horizontal overflow beyond measured viewport","derivedCorrection":"responsive minimum-width and wrapping reconciliation","sourceMetric":"overflowPx"}));
  declarations.push_str(r#"
@media(max-width:780px){.workspace,.staged-canvas,.form-grid,.domain-grid{min-width:0;grid-template-columns:minmax(0,1fr)}.panel,.row,.step-text{min-width:0;overflow-wrap:anywhere}}
"#);
 }
 if [mobile,desktop].iter().any(|r|r["smallControls"].as_array().is_some_and(|v|!v.is_empty())){
  reasons.push(json!({"observedProblem":"interactive target below original plan minimum","minimumPx":minimum,"derivedCorrection":"enforce touch target height in all responsive compositions","sourceMetric":"smallControls"}));
  declarations.push_str(&format!("\nbutton,input,select{{min-height:{minimum}px!important}}\n"));
 }
 if let Some(ratio)=[mobile,desktop].iter().filter_map(|r|r["contrastRatio"].as_f64()).min_by(f64::total_cmp).filter(|r|*r<4.5){
  let hue=prior["interfacePlan"]["visualIdentity"]["hue"].as_u64().ok_or("E_UI: source accent hue")?;
  reasons.push(json!({"observedProblem":"primary action contrast below original target","observedContrast":ratio,"derivedCorrection":"stronger accent foreground/background luminance separation","sourceMetric":"contrastRatio"}));
  declarations.push_str(&format!("\n:root{{--accent:hsl({hue} 55% 25%)}}\n"));
 }
 let digest_evidence=digest("control.interface.actual-render-evidence",evidence)?;let mut changes=vec![];
 if !declarations.is_empty(){
  let file=files.iter_mut().find(|f|f["path"]=="interface.css").ok_or("E_UI: generated stylesheet is absent")?;
  let before=file["sha256"].clone();let original=file["source"].as_str().ok_or("E_UI: actual stylesheet source")?;
  let source=format!("{original}\n/* Native revision derived from measured render evidence. */\n{declarations}");
  let after=sha(&source);file["source"]=json!(source);file["sha256"]=json!(after);
  changes.push(json!({"path":"interface.css","beforeSha256":before,"afterSha256":after,"evidenceDigest":digest_evidence}));
 }
 let result=json!({"schema":"asterion.control.interface-invention/1","state":if changes.is_empty(){"native-interface-render-assessed"}else{"native-interface-revision-proposed"},
  "complete":true,"objectiveComplete":false,"originalObjective":prior["originalObjective"],"originalMechanismDigest":prior["originalMechanismDigest"],
  "interfacePlan":prior["interfacePlan"],"mechanismContract":prior["mechanismContract"],"program":prior["program"],"generatedFiles":files,
  "actualRenderEvidenceDigest":digest_evidence,"renderDerivedRevisionReasons":reasons,"sourceChanges":changes,"sourceMechanismChanged":false,
  "provenance":{"genericLayoutCorrectionRulesManuallyImplemented":true,"nativeSelectionAndCompositionFromMeasuredEvidence":true,"sourceOnly":true,"actualPriorRenderObserved":true,"revisedRenderObserved":false,"userFacingQualityEstablished":false},
  "publicationAuthorized":false,"originalSnapshotModified":false,"externalEffectsAuthorized":false,"androidDeviceExecuted":false,"generalEngineeringQualified":false});
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let need=resident_bytes(&result)?.saturating_mul(2);if need>memory{return Ok(json!({"state":"suspended","complete":false,"blocker":{"kind":"memory","minimumMemoryBytes":need}}));}Ok(result)
}
