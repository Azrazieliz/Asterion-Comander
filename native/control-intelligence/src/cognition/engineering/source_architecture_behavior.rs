//! Translate a genuinely qualified source-algorithm invention into the same
//! reversible native architecture portfolio, preserving its narrower scope.
use serde_json::{json,Value};use std::sync::atomic::AtomicBool;
pub(super) fn run(mode:&str,q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let record=mode=="native-record-transduction";
 let raw=if record{super::super::self_source_root_abstraction::decision::transducer::learn(q,cancel)?}else{super::super::self_source_root_abstraction::decision::learn(q,cancel)?};
 let w=&raw[if record{"qualifiedSourceTransducer"}else{"qualifiedSourceAlgorithm"}];if !w.is_object(){return Ok(json!({"state":"native-original-behavior-architecture-strategy-unqualified","actualSourceInvestigations":raw["actualSourceInvestigations"],"receipt":raw["receipt"],"publicationAuthorized":false,"activationAuthorized":false}));}
 let proof=if record{&w["completeSymbolicOutputVerification"]}else{w};
 let cap=proof[if record{"completeSourceGuardCells"}else{"actualComparedTypedCellCount"}].as_u64().ok_or("E_EVIDENCE: native inferred architecture lacks complete original domain")?;
 if cap==0||record&&proof["dynamicOutputProvenancePreservedEverywhereWithinEachGuardCell"]!=true||!record&&w["inferredFromObservedOriginalBehaviorNotTransplantedImplementation"]!=true{return Err("E_EVIDENCE: native inferred behavior architecture scope changed".into());}
 let before=proof["actualNativePrimitiveWorkBefore"].as_u64().ok_or("E_EVIDENCE: original measured source work absent")?;let after=proof["actualNativePrimitiveWorkAfter"].as_u64().ok_or("E_EVIDENCE: inferred measured source work absent")?;
 let bs=proof["actualNativeStepsBefore"].as_u64().ok_or("E_EVIDENCE: source steps absent")?;let ns=proof["actualNativeStepsAfter"].as_u64().ok_or("E_EVIDENCE: inferred source steps absent")?;
 if before<after||bs<ns||bs==ns&&before==after{return Err("E_EVIDENCE: source-algorithm plan requires actual measured improvement with no native metric regression".into());}
 let ppm=|b:u64,a:u64|if b==0{0}else{((b.saturating_sub(a)as u128*1_000_000)/b as u128)as u64};
 Ok(json!({"schema":"asterion.control.independently-derived-source-architecture-strategy/1","state":"native-independently-derived-original-source-strategy-qualified",
 "candidate":w["candidate"],"actualSelectedSourceConstructionKind":mode,"actualIndependentSourceAlgorithmReceipt":w,
 "actualOriginalSourcePrimitiveWork":before,"actualNativePrimitiveReduction":before-after,"actualNativePrimitiveReductionPpm":ppm(before,after),"actualNativeStepReductionPpm":ppm(bs,ns),
 "actualIndependentOriginalRootQualifications":[{"entry":w["sourceEntry"],"originalDeclaredInterfacePreserved":true,"actualCompleteSourceGuardOrBooleanCells":cap,
 "qualifiedScope":if record{"branch-selected symbolic records preserving original unbounded input origins"}else{"complete admitted scalar predicate source domain"},"actualIndependentRustCompilerNotEstablishedByThisNativeReceipt":true}],
 "actualCompleteSourceCoverage":true,"actualRuntimeDistributionSpeedupNotEstablished":true,"sourcePublicationAuthorized":false,"publicationAuthorized":false,"activationAuthorized":false,"receipt":raw["receipt"]}))
}
pub(super) fn is_algorithm(result:&Value)->bool{result["schema"]=="asterion.control.independently-derived-source-architecture-strategy/1"&&result["state"]=="native-independently-derived-original-source-strategy-qualified"&&result["actualCompleteSourceCoverage"]==true&&result["activationAuthorized"]==false}
pub(super) fn meaningful_single(result:&Value)->bool{is_algorithm(result)&&result["actualNativePrimitiveReductionPpm"].as_u64().unwrap_or(0).max(result["actualNativeStepReductionPpm"].as_u64().unwrap_or(0))>=200000}
