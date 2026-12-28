//! Reuse a mechanistically informative historical source intervention rather
//! than repeatedly changing the same failing mechanism. The actual prior
//! independent comparisons are outcomes, not oracle values or commands.
//! A one-file intervention is evidence of association, not proof of cause.
//! Restore only its exact previous image into a materially different current
//! candidate; the ordinary isolated worker must evaluate the whole result.
#[path="self_upgrade_mechanism_transplant.rs"] mod mechanism_transplant;
pub(super) fn propose_mechanism_migration(q:&Value,c:&AtomicBool)->R<Option<Value>>{mechanism_transplant::propose(q,c)}
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))}
fn pin(v:&Value)->R<String>{v.as_str().filter(|s|hex(s)).map(str::to_owned).ok_or("E_INTEGRITY: exact historical source image pin".into())}
fn states(row:&Value)->R<BTreeMap<String,bool>>{
 let mut out=BTreeMap::new();
 let mut insert=|key:Value,pass:bool|->R<()>{if out.insert(key.to_string(),pass).is_some(){return Err("E_INTEGRITY: duplicate comparable independent historical outcome".into());}Ok(())};
 for r in row["profiles"].as_array().into_iter().flatten(){let p=pin(&r["exactIndependentProfileIdentity"])?;let code=r["candidateExitCode"].as_i64().ok_or("E_EVIDENCE: exact observed candidate profile exit code")?;
  insert(json!(["profile",p,r["baselineExitCode"]]),code==0)?;}
 for r in row["cases"].as_array().into_iter().flatten(){if !r["originalInputWitness"].is_object()||!r["independentOriginalOracleWitness"].is_object(){return Err("E_INTEGRITY: historical independent case witness unavailable".into());}
  insert(json!(["case",r["caseId"],r["domain"],r["originalInputWitness"],r["independentOriginalOracleWitness"]]),r["candidateMatchedOriginalOracle"].as_bool().ok_or("E_EVIDENCE: actual historic independent outcome")?)?;}
 for r in row["continuity"].as_array().into_iter().flatten(){insert(json!(["continuity",r["caseId"],pin(&r["actualOriginalPrefixContextSha256"])?,pin(&r["exactOriginalFinalTurnSha256"])?]),r["candidateContinuedOriginalContext"].as_bool().ok_or("E_EVIDENCE: actual historic continuity outcome")?)?;}
 Ok(out)
}
type SourcePins=BTreeMap<String,(Option<String>,String)>;
fn images(row:&Value)->R<SourcePins>{
 let rows=row["actualCandidateChangedSourcePins"].as_object().ok_or("E_SCOPE: actual historical candidate source pins")?;let mut out=BTreeMap::new();
 for(path,v)in rows{let before=if v["beforeSha256"].is_null(){None}else{Some(pin(&v["beforeSha256"])?)};out.insert(path.clone(),(before,pin(&v["afterSha256"])?));}Ok(out)
}
fn delta(a:&SourcePins,b:&SourcePins)->R<Vec<String>>{
 let paths=a.keys().chain(b.keys()).collect::<BTreeSet<_>>();let mut result=vec![];
 for path in paths{let av=a.get(path);let bv=b.get(path);if av.zip(bv).is_some_and(|(x,y)|x.0!=y.0){return Err("E_INTEGRITY: historical source baseline changed".into());}
 let before=av.or(bv).and_then(|x|x.0.as_ref());let a=av.map(|x|&x.1).or(before);let b=bv.map(|x|&x.1).or(before);if a!=b{result.push(path.clone());}}
 Ok(result)
}
pub(super) fn propose(q:&Value,c:&AtomicBool)->R<Option<Value>>{
 let h=&q["actualOwnedSourceConstructionHistory"];let Some(rows)=h["latestToEarliest"].as_array()else{return Ok(None)};let Some(witnesses)=h["actualDifferentialSourceImages"].as_array()else{return Ok(None)};
 if rows.len()<3||witnesses.is_empty(){return Ok(None);}
 let snapshot=&q["snapshot"];let current=images(&rows[0])?;let current_outcomes=states(&rows[0])?;
 let historical=rows.iter().map(images).collect::<R<Vec<_>>>()?;
 let mut alternatives=vec![];
 for w in witnesses{if c.load(Ordering::Acquire){return Err("E_CANCELLED: historical source intervention inference".into());}
  let Some(i)=w["edgeIndex"].as_u64().map(|n|n as usize).filter(|i|*i+1<rows.len())else{return Err("E_INTEGRITY: historical differential edge changed".into());};
  let path=w["path"].as_str().ok_or("E_SCOPE: exact source intervention path")?;
  if !path.starts_with("native/control-")||!path.contains("/src/")||!path.ends_with(".rs")||path.ends_with("/independent_intelligence_suite.rs")||path.split('/').any(|p|matches!(p,""|"."|".."|"tests"|"test")){continue;}
  let new=&historical[i];let old=&historical[i+1];let Some(now)=new.get(path)else{continue};let Some(active)=current.get(path)else{continue};let prior=old.get(path).map(|p|&p.1).or(now.0.as_ref());
  if delta(new,old)?!=vec![path.to_owned()]||w["newerSha256"]!=now.1||prior.is_none_or(|p|w["olderSha256"]!=*p){return Err("E_INTEGRITY: exact single historical source change differs".into());}
  if active!=now{continue;}
  let older_source=w["olderSource"].as_str().ok_or("E_SCOPE: exact earlier source bytes")?;let older_pin=pin(&w["olderSha256"])?;if hash(older_source)!=older_pin{return Err("E_INTEGRITY: earlier source bytes changed".into());}
  let before=states(&rows[i+1])?;let after=states(&rows[i])?;if before.keys().ne(after.keys())||before.is_empty(){continue;}
  // Exclude mixed tradeoffs and unknown/dropped outcome coverage. Demand
  // independently measured, still-present defects plus passing controls.
  let mut defects=vec![];let mut stable=0usize;let mut eligible=true;
  for (key,pass) in &before{let later=after[key];let Some(&live)=current_outcomes.get(key)else{eligible=false;break;};
    if !*pass&&later{eligible=false;break;}if *pass&&!later{if live{eligible=false;break;}defects.push(hash(key));}if *pass&&later&&live{stable+=1;}}
  if !eligible||defects.is_empty()||stable==0{continue;}
  if rows[i+1]["addedSourceCoverageFailures"]!=rows[i]["addedSourceCoverageFailures"]{continue;}
  let mut candidate=current.clone();if active.0.as_ref()==Some(&older_pin){candidate.remove(path);}else{candidate.insert(path.to_owned(),(active.0.clone(),older_pin.clone()));}
  // Do not propose an already observed failed source tree; preserve current
  // independently evolved changes elsewhere. This is not a full rollback.
  if historical.iter().any(|old|delta(&candidate,old).is_ok_and(|d|d.is_empty())){continue;}
  let mut fs=snapshot["files"].as_array().into_iter().flatten().filter(|f|f["path"]==path);let Some(f)=fs.next()else{continue};let source=f["source"].as_str().ok_or("E_SCOPE: exact current isolated source bytes")?;
  if fs.next().is_some()||hash(source)!=active.1||f["sha256"]!=active.1{return Err("E_INTEGRITY: current isolated source preimage mismatch".into());}
  alternatives.push((defects.len(),stable,path.to_owned(),json!({"state":"native-exact-prior-source-intervention-candidate","schema":"asterion.control.actual-differential-source-intervention/1",
   "isolatedSourceTransaction":{"sourceEdits":[{"path":path,"beforeSource":source,"beforeSha256":active.1,"afterSource":older_source,"afterSha256":older_pin,"replacementSource":older_source}],"independentAcceptanceSourcesModified":false},
   "actualOwnedSourceConstructionRoute":"exact-prior-single-source-differential-intervention",
   "originalInstalledSourceIdentity":snapshot["revision"],"actualPriorCandidateTransport":snapshot["priorCandidateTransport"],"actualHistoricalRegressionEdge":{"earlierCandidateTransport":rows[i+1]["candidateTransport"],"laterCandidateTransport":rows[i]["candidateTransport"],"earlierWorkerReceiptSha256":rows[i+1]["workerReceiptSha256"],"laterWorkerReceiptSha256":rows[i]["workerReceiptSha256"],"exactComparedObservationIdentityPins":defects,"actualStablePassingControls":stable,"singleChangedSourcePath":path},
   "actualIndependentPriorOutcomeEvidenceUsed":true,"independentCausalDefectEstablished":false,"actualCandidateCompilerExecutionEstablished":false,"independentOriginalBehaviorPreservationEstablished":false,"freshWholeCandidateRequalificationRequired":true,
   "productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"complete":true,"objectiveComplete":false})));
 }
 alternatives.sort_by(|a,b|b.0.cmp(&a.0).then(b.1.cmp(&a.1)).then(a.2.cmp(&b.2)));
 // Equally supported distinct source interventions are not an independent
 // outcome choice; leave the normal diagnosis path to resolve the ambiguity.
 if alternatives.len()>1&&alternatives[0].0==alternatives[1].0&&alternatives[0].1==alternatives[1].1&&alternatives[0].3["isolatedSourceTransaction"]!=alternatives[1].3["isolatedSourceTransaction"]{return Ok(None);}
 Ok(alternatives.into_iter().next().map(|x|x.3))
}
