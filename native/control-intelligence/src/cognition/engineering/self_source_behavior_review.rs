//! Exact predecessor/candidate behavior review after the source transaction
//! has been frozen. The ordinary source compiler and checked native execution
//! reopen original typed callables, including callers of changed modules.
//! Original authored assertions are never generated or rewritten here. This
//! is scoped source evidence, not the independently administered host gate.
use super::super::super::{digest,repository_autodiscovery,repository_authored_evidence as authored,source_port_inventory as ports,source_projection,transfer_learning::Budget};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
type R<T>=Result<T,String>;
fn paths(row:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();for v in row["candidateSourcePaths"].as_array().into_iter().flatten().filter_map(Value::as_str){out.insert(v.into());}for v in row["candidateSymbols"].as_array().into_iter().flatten().filter_map(|v|v["path"].as_str()){out.insert(v.into());}out}
fn entry_key(row:&Value)->R<String>{let e=&row["entry"];digest("control.self-source.behavior-port",&json!({"language":e["language"],"path":e["path"],"symbol":e["symbol"],"type":e["type"],"module":e["module"],"parameterTypes":e["parameterTypes"]}))}
/// Reverse dependency closure is deliberately conservative. Ambiguous static
/// links add candidate callers rather than pretending a runtime resolution.
pub(super) fn plan(index:&Value,transaction:&Value)->R<Value>{
 let mut impacted=transaction["sourceEdits"].as_array().into_iter().flatten().filter_map(|r|r["path"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();let directly=impacted.clone();
 let mut reverse=BTreeMap::<String,BTreeSet<String>>::new();for link in index["links"].as_array().into_iter().flatten(){if let Some(caller)=link["path"].as_str(){for target in paths(link){reverse.entry(target).or_default().insert(caller.into());}}}
 let mut queue=impacted.iter().cloned().collect::<Vec<_>>();while let Some(path)=queue.pop(){if let Some(cs)=reverse.get(&path){for p in cs{if impacted.insert(p.clone()){queue.push(p.clone());}}}}
 let mut rows=BTreeMap::<String,Value>::new();let mut ambiguous=BTreeSet::new();let mut unknown=vec![];for unit in index["units"].as_array().into_iter().flatten(){if !unit["path"].as_str().is_some_and(|p|impacted.contains(p)){continue;}let (found,n)=repository_autodiscovery::unit_candidates(unit);if unit["status"]!="indexed"||n>0{unknown.push(json!({"path":unit["path"],"sourceStatus":unit["status"],"unsupportedTypedDeclarations":n}));}
 for row in found{let key=entry_key(&row)?;if rows.insert(key.clone(),row).is_some(){ambiguous.insert(key);}}}
 for k in &ambiguous{rows.remove(k);}
 let body=json!({"originalIndexDigest":index["snapshotDigest"],"actualChangedSourcePaths":directly,"actualPotentiallyAffectedSourcePaths":impacted,"originalPortDeclarations":rows,"ambiguousOriginalPorts":ambiguous,"unsupportedOriginalUnits":unknown});
 Ok(json!({"body":body,"digest":digest("control.self-source.behavior-plan",&body)?}))
}
fn declaration(key:&str,row:&Value)->R<ports::Declaration>{Ok(ports::Declaration{name:key.into(),language:row["entry"]["language"].as_str().ok_or("E_INTEGRITY: original port language")?.into(),entry:row["entry"].clone(),indexed:row.clone()})}
fn observe(p:&ports::Port,input:&Value,b:&mut Budget,c:&AtomicBool)->R<Value>{if !source_projection::matches(&p.signature["inputProjection"],input)?{return Ok(json!({"state":"input-not-admitted"}));}match b.run(&p.program,input,c){Ok(actual)=>{if !source_projection::matches_value_shape(&p.signature["returnProjection"]["shape"],&actual["output"])?{return Ok(json!({"state":"output-not-admitted","receipt":actual["receipt"]}));}Ok(json!({"state":"observed-completion","output":actual["output"],"receipt":actual["receipt"]}))},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>Err(e),Err(e)=>Ok(json!({"state":"native-observation-unavailable","diagnostic":e}))}}
fn port_review(key:&str,row:&Value,next_row:Option<&Value>,original:&Value,candidate:&Value,grant:&Value,b:&mut Budget,c:&AtomicBool)->R<Value>{
 let mem=grant["memoryBytes"].as_u64().unwrap_or(192<<20);
 let d=declaration(key,row)?;let baseline=match ports::link(original,&d,grant,b,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>return Ok(json!({"originalEntry":d.entry,"state":"original-source-native-link-unresolved","diagnostic":e}))};
 let (cases,profile)=authored::discover(original,&d.entry,&baseline.actual_source_binding["originalEntryBinding"],mem/4,c)?;
 let next=if let Some(row)=next_row{let revised=declaration(key,row)?;match ports::link(candidate,&revised,grant,b,c){Ok(v)=>Some(v),Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>None}}else{None};
 let mut proofs=vec![];for case in cases{let evidence=&case["evidence"];let input=&evidence["input"];let before=observe(&baseline,input,b,c)?;let old=authored::assess(evidence,&before);let after=if let Some(next)=&next{observe(next,input,b,c)?}else{json!({"state":"candidate-source-native-link-unresolved"})};let new=authored::assess(evidence,&after);
 let status=match(old["matched"].as_bool(),new["matched"].as_bool()){(Some(true),Some(true))=>"preserved",(Some(true),Some(false))=>"regression",(Some(false),Some(true))=>"corrected",(Some(false),Some(false))=>"existing-failure",_=>"unresolved"};
 proofs.push(json!({"actualOriginalAuthoredEvidence":case,"actualPredecessorObservation":before,"actualCandidateObservation":after,"actualPredecessorAssertionAssessment":old,"actualCandidateAssertionAssessment":new,"outcome":status}));}
 let equivalent=next.as_ref().is_some_and(|n|n.program_digest==baseline.program_digest&&n.signature==baseline.signature);
 Ok(json!({"originalEntry":d.entry,"actualPredecessorProgramDigest":baseline.program_digest,"actualCandidateProgramDigest":next.as_ref().map(|n|&n.program_digest),"actualPredecessorSourceClosure":baseline.actual_source_binding,"actualCandidateSourceClosure":next.as_ref().map(|n|&n.actual_source_binding),"actualOriginalAuthoredEvidenceExtraction":profile,"actualOriginalAuthoredObservationComparisons":proofs,"actualReopenedTypedNativeProgramIdentical":equivalent,"state":if next.is_none(){"candidate-source-native-link-unresolved"}else if proofs.is_empty()&&!equivalent{"original-behavior-witnesses-unavailable"}else{"native-source-observation-comparison"}}))
}
/// Exact resumable port frontier, pinned to both snapshots and the already
/// frozen edit set. No source alternatives are selected using these results.
pub(super) fn advance(q:&Value,original:&Value,candidate:&Value,candidate_index:&Value,plan:&Value,transaction:&Value,prior:&Value,b:&mut Budget,c:&AtomicBool)->R<(Value,Option<Value>)>{
 let body=&plan["body"];if plan["digest"]!=digest("control.self-source.behavior-plan",body)?{return Err("E_INTEGRITY: original source preservation plan changed".into());}
 let identity=json!({"planDigest":plan["digest"],"candidateTransactionDigest":digest("control.self-source.behavior-frozen",transaction)?,"originalRevision":original["revision"],"candidateRevision":candidate["revision"]});
 let mut state=if prior.is_null(){json!({"identity":identity,"next":0,"reviews":[]})}else{if prior["digest"]!=digest("control.self-source.behavior-frontier",&prior["body"])?||prior["body"]["identity"]!=identity{return Err("E_INTEGRITY: frozen source behavior frontier changed".into());}prior["body"].clone()};
 let rows=body["originalPortDeclarations"].as_object().ok_or("E_INTEGRITY: original typed callable plan")?;
 let mut next=state["next"].as_u64().ok_or("E_INTEGRITY: original behavior port offset")?as usize;let start=next;
 if state["reviews"].as_array().is_none_or(|v|v.len()!=next)||next>rows.len(){return Err("E_INTEGRITY: original source behavior frontier extent".into());}
 let mut candidate_rows=BTreeMap::<String,Value>::new();let mut ambiguous=BTreeSet::new();for unit in candidate_index["units"].as_array().into_iter().flatten(){if !unit["path"].as_str().is_some_and(|p|body["actualPotentiallyAffectedSourcePaths"].as_array().into_iter().flatten().any(|r|r==p)){continue;}for row in repository_autodiscovery::unit_candidates(unit).0{let key=entry_key(&row)?;if candidate_rows.insert(key.clone(),row).is_some(){ambiguous.insert(key);}}}for key in ambiguous{candidate_rows.remove(&key);}
 let quantum=q["grant"]["maxSelfSourceBehaviorPortsPerGrant"].as_u64().unwrap_or(8).max(1);
 for(key,row)in rows.iter().skip(next){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source preservation review".into());}if (next-start)as u64>=quantum{break;}
 let report=match port_review(key,row,candidate_rows.get(key),original,candidate,&q["grant"],b,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>break,Err(e)=>return Err(e)};
 state["reviews"].as_array_mut().unwrap().push(report);next+=1;state["next"]=json!(next);b.memory(&state)?;}
 let reports=state["reviews"].as_array().unwrap();let mut outcomes=BTreeMap::<String,usize>::new();let mut unresolved=0usize;for report in reports{if report["state"]!="native-source-observation-comparison"{unresolved+=1;}for row in report["actualOriginalAuthoredObservationComparisons"].as_array().into_iter().flatten(){*outcomes.entry(row["outcome"].as_str().unwrap_or("unresolved").into()).or_default()+=1;}}
 let result=json!({"actualOriginalSourceBehaviorPlanDigest":plan["digest"],"actualPotentiallyAffectedSourcePaths":body["actualPotentiallyAffectedSourcePaths"],"actualOriginalPortCount":rows.len(),"actualReopenedPortCount":next,"actualOriginalPortReviewResults":reports,"actualOriginalAuthoredAssertionOutcomeCounts":outcomes,"actualNativeSourceBehaviorRegressions":outcomes.get("regression").copied().unwrap_or(0),"actualNativeSourceBehaviorCorrections":outcomes.get("corrected").copied().unwrap_or(0),"actualUnresolvedPortCount":unresolved,"actualUnresolvedAssertionCount":outcomes.get("unresolved").copied().unwrap_or(0),"actualUnknownOriginalSourceUnits":body["unsupportedOriginalUnits"],"actualAmbiguousPortIdentities":body["ambiguousOriginalPorts"],"actualAllPlannedNativePortsReviewed":next==rows.len(),"actualOriginalAuthoredEvidenceMayHaveInformedConstruction":true,"actualIndependentlyAdministeredHostAcceptanceEstablished":false,"actualProgramMechanismTransferQualified":false,"externalEffectsAuthorized":false});
 let pending=if next==rows.len(){None}else{Some(json!({"digest":digest("control.self-source.behavior-frontier",&state)?,"body":state}))};Ok((result,pending))
}
