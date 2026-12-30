//! Evolve a previously failed executable without discarding its useful
//! computation. A new typed correction sees the *computed* previous result
//! and original inputs; neither a historical incorrect answer nor an
//! independent oracle is a new training label. Correction candidates must
//! demonstrate dependence on the computed intermediate by intervention, and
//! the exact closed successor must replay every original construction case.
//! Whole independent and historical competitive qualification remain external.
use super::{engineering,native_skill,sha,esc,st,R,grammar_type};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native residual competence evolution".into())}else{Ok(())}}
fn input(p:&str)->Value{json!({"op":"input","path":p})}
fn collect_paths(s:&Value,p:&str,out:&mut BTreeMap<String,String>){
 let mut pending=vec![(p.to_owned(),s)];while let Some((path,shape))=pending.pop(){if shape["optional"]==true{continue;}if let Some(t)=grammar_type(shape){out.insert(path.clone(),t.into());}
  if shape["kind"]=="record"&&shape["nullable"]!=true{for(k,v)in shape["fields"].as_object().into_iter().flatten(){pending.push((format!("{path}/{}",esc(k)),v));}}
 }
}
fn role_set(mapping:&Value)->Option<BTreeSet<String>>{mapping["inputRoles"].as_array()?.iter().map(|r|{if r["shape"]["optional"]==true{return None;}Some(r["role"].as_str()?.to_owned())}).collect()}
/// Learn when the predecessor actually needs correction from the fresh
/// paired *execution* and original construction outcomes, not from held
/// evaluation labels. The resulting predicate is a real owned program
/// and preserves the predecessor as a callable branch of the successor.
fn guard_cases(rows:&[Value],field:&str,witnesses:&Value)->R<Vec<Value>>{
 let witnesses=witnesses.as_array().filter(|w|w.len()==rows.len()).ok_or("E_INTEGRITY: predecessor qualification witness extent")?;
 rows.iter().zip(witnesses).map(|(r,w)|{
  let actual=r["input"].get(field).ok_or("E_INTEGRITY: computed predecessor representation")?;let correct=actual==&r["output"];
  if r["partition"]!="fit"||w["originalFitCaseId"]!=r["id"]||w["originalSourceRoot"]!=r["sourceRoot"]||w["actualPriorResultPin"]!=sha(&actual.to_string())||w["actualOriginalOutcomePin"]!=sha(&r["output"].to_string())||w["actualPriorMatched"]!=correct{return Err("E_INTEGRITY: actual fresh predecessor guard observation changed".into());}
  let mut result=r.clone();result["output"]=json!(!correct);Ok(result)
 }).collect()
}
fn guard_grammar(grammar:&Value)->Value{let mut result=grammar.clone();result["start"]=json!("boolean");result}
fn correction_cases(rows:&[Value],guard:&Value,field:&str)->Vec<Value>{
 // Keep the whole former fit search when the gate is unavailable. If
 // the gate was actually learned, spend correction capacity on failures
 // only; the passing original branch is still replayed in the whole
 // successor before any separately admitted independent qualification.
 if guard.is_object(){let failure=rows.iter().filter(|r|r["input"][field]!=r["output"]).cloned().collect::<Vec<_>>();if failure.len()>=2{return failure;}}
 rows.to_vec()
}
fn matching_components(actual:&Value,expected:&Value,path:&str,out:&mut BTreeMap<String,BTreeSet<String>>){
 // The root is deliberately not a partial component. Arrays retain exact
 // index identity; object children retain exact escaped role identity.
 if !path.is_empty()&&actual==expected{out.entry(path.into()).or_default().insert(sha(&actual.to_string()));return;}
 if let (Some(a),Some(b))=(actual.as_object(),expected.as_object()){for(key,v) in a{if let Some(w)=b.get(key){matching_components(v,w,&format!("{path}/{}",esc(key)),out);}}}
 else if let (Some(a),Some(b))=(actual.as_array(),expected.as_array()){for (i,(v,w)) in a.iter().zip(b).enumerate(){matching_components(v,w,&format!("{path}/{i}"),out);}}
}
pub(super) fn prepare(prior:&Value,scope:&Value,prior_failure:&Value,mapping:&Value,grammar:&Value,fit:&Value,baseline:&Value)->R<Option<Value>>{
 let old_failure=&prior_failure["body"];let earlier=&old_failure["originalAssessment"];if earlier["programDigest"]!=prior["programDigest"]||earlier["state"]!="evaluated"||earlier["passed"]!=false||earlier["results"].as_array().is_none_or(|r|!r.iter().any(|r|r["passed"]==false)){return Ok(None);}
 let historical_sources=old_failure["previousEvaluationTables"].as_array().cloned().unwrap_or_else(||vec![old_failure["previousEvaluationTable"].clone()]);
 let historical_pins=historical_sources.iter().flat_map(super::witness_pins).collect::<BTreeSet<_>>();let historical_roots=historical_sources.iter().filter_map(|r|r["sourceId"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 let failures=earlier["results"].as_array().unwrap().iter().filter(|r|r["passed"]==false).count();
 prepare_from_observed_failure(prior,scope,mapping,grammar,fit,baseline,&json!({"kind":"previous-independent-work-failure","receiptDigest":prior_failure["digest"],"sourcePins":historical_pins,"sourceRoots":historical_roots,"independentFailures":failures}))
}
/// A source-checked ordinary terminal correction and a previously failed
/// whole independent assessment are distinct evidence kinds. Both can
/// motivate fresh fit-only computation. Only the latter establishes a prior
/// independent failure; neither supplies fresh held labels to construction.
pub(super) fn prepare_from_observed_failure(prior:&Value,scope:&Value,mapping:&Value,grammar:&Value,fit:&Value,baseline:&Value,failure:&Value)->R<Option<Value>>{
 let Some(roles)=role_set(mapping).filter(|r|!r.is_empty())else{return Ok(None);};let old=prior["actualInputContract"]["selectedActualInputRoles"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 let historical_pins=failure["sourcePins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 let historical_roots=failure["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 let ordinary=failure["kind"]=="source-revalidated-ordinary-failure";
 if roles!=old||scope["digest"].as_str().is_none()||failure["receiptDigest"].as_str().is_none()||baseline["sourceDigest"]!=prior["programDigest"]||baseline["allObservedCasesMatched"]!=false||historical_pins.is_empty()||historical_roots.is_empty()||(!ordinary&&failure["kind"]!="previous-independent-work-failure"){return Ok(None);}
 let rows=fit.as_array().ok_or("E_SCOPE: exact fresh original construction cases")?;let observed=baseline["outputs"].as_array().ok_or("E_SCOPE: exact actual predecessor execution outputs")?;
 if rows.len()!=observed.len()||rows.len()<2||rows.iter().any(|r|r["partition"]!="fit"){return Ok(None);}
 let known=observed.iter().filter_map(|r|Some((r["observation"].as_str()?,r))).collect::<BTreeMap<_,_>>();if known.len()!=rows.len(){return Err("E_INTEGRITY: previous native baseline fit receipt identities changed".into());}
 let mut field="__native_computed_prior_result".to_owned();while roles.contains(&field){field.push('_');}
 let mut augmented=vec![];let mut witnesses=vec![];let(mut passed,mut failed)=(0usize,0usize);
 for r in rows{
  let Some(w)=known.get(st(r,"id")?)else{return Err("E_INTEGRITY: actual fresh predecessor fit outcome missing".into());};
  let Some(actual)=w.get("actual")else{return Ok(None);};if !w["executionReceipt"].is_object(){return Ok(None);}
  let matches=actual==&r["output"];if w["matched"]!=json!(matches){return Ok(None);}
  if matches{passed+=1;}else{failed+=1;}
  let mut new=r.clone();let object=new["input"].as_object_mut().ok_or("E_SCOPE: typed predecessor original input contract")?;
  if !roles.iter().all(|role|object.contains_key(role))||object.keys().any(|key|!roles.contains(key)){return Ok(None);}
  object.insert(field.clone(),actual.clone());augmented.push(new);
  witnesses.push(json!({"originalFitCaseId":r["id"],"originalSourceRoot":r["sourceRoot"],"actualPriorResultPin":sha(&actual.to_string()),"actualOriginalOutcomePin":sha(&r["output"].to_string()),"actualPriorMatched":matches,"actualNativeExecutionReceiptDigest":sha(&w["executionReceipt"].to_string())}));
 }
 // The old whole result may be incorrect for every case while a
 // genuinely varying structured sub-result is correct. Preserve its
 // observed information rather than throwing away all prior machinery.
 // A varying predecessor with no whole or partial fit support is not
 // sufficient evidence for this residual route.
 let mut common=BTreeMap::<String,BTreeSet<String>>::new();
 if passed==0{for row in &augmented{matching_components(&row["input"][&field],&row["output"],"",&mut common);}}
 let partial=common.into_iter().filter(|(_,values)|values.len()>=2).map(|(path,values)|json!({"resultPath":path,"actualDistinctMatchedFitValues":values.len()})).collect::<Vec<_>>();
 if (passed==0&&partial.is_empty())||failed==0||augmented.iter().map(|r|r["input"][&field].to_string()).collect::<BTreeSet<_>>().len()<2{return Ok(None);}
 let v=augmented.iter().map(|r|&r["input"][&field]).collect::<Vec<_>>();let shape=native_skill::shape(&v)?;let mut paths=BTreeMap::new();let prefix=format!("/{}",esc(&field));collect_paths(&shape,&prefix,&mut paths);
 // Reuse an observed varying partial result even below array/record
 // boundaries if the exact computed role exists in every fit execution.
 // Paths absent in some cases remain the responsibility of guarded typed
 // operators rather than unchecked direct input access.
 for observed in &partial{if let Some(path)=observed["resultPath"].as_str(){if let Some(values)=v.iter().map(|r|r.pointer(path)).collect::<Option<Vec<_>>>(){if let Some(t)=grammar_type(&native_skill::shape(&values)?){paths.insert(format!("{prefix}{path}"),t.into());}}}}
 if paths.is_empty(){return Ok(None);}
 let mut effective=mapping.clone();effective["inputRoles"].as_array_mut().ok_or("E_TYPE: actual original mapping")?.push(json!({"role":field,"shape":shape,"type":grammar_type(&shape)}));
 let mut grammar=super::super::intrinsic_grammar::augment(grammar,&effective)?;
 let root=format!("actual-computed-predecessor-representation:{}",sha(&json!([prior["programDigest"],shape,field]).to_string()));
 grammar["sourceDigests"][root.as_str()]=json!(sha(&json!([prior["program"],shape]).to_string()));
 let source_roots=scope["body"]["originalConstructionSourceIds"].as_array().ok_or("E_SCOPE: predecessor exact original source lineage")?.iter().filter_map(Value::as_str).map(str::to_owned).chain(std::iter::once(root)).collect::<BTreeSet<_>>();
 let prods=grammar["productions"].as_array_mut().ok_or("E_INTEGRITY: exact native source grammar")?;
 for (path,t) in paths{let node=input(&path);let id=engineering::digest("control.engineering.production",&json!({"type":t,"template":node,"requires":{}}))?;if !prods.iter().any(|p|p["id"]==id){prods.push(json!({"id":id,"resultType":t,"template":node,"requires":{},"sourceRoots":source_roots}));}}
 // All source roots in the newly introduced production must have exact
 // digests; preserve original program lineage without inventing identities.
 for r in scope["body"]["actualConstructionSourceEvidence"].as_array().into_iter().flatten(){let source=st(r,"sourceId")?;if grammar["sourceDigests"].get(source).is_some_and(|p|p!=&r["sourceSha256"]){return Ok(None);}grammar["sourceDigests"][source]=r["sourceSha256"].clone();}
 let (phase,child)=if passed>0{let guard_fit=guard_cases(&augmented,&field,&json!(witnesses))?;("derive-selective-correction-guard",engineering::start_search(&json!({"grammar":guard_grammar(&grammar),"observations":guard_fit}),false)?)}else{("derive-correction",engineering::start_search(&json!({"grammar":grammar,"observations":augmented}),false)?)};
 Ok(Some(json!({"schema":"asterion.control.actual-native-residual-evolution-cursor/1","phase":phase,"previousProgramDigest":prior["programDigest"],"previousFailureReceiptDigest":failure["receiptDigest"],"priorIndependentFailureContentPins":historical_pins,"priorIndependentFailureSourceRoots":historical_roots,"actualPredecessorFailureEvidenceKind":failure["kind"],"actualPriorOrdinarySourceOutcomeWasNotHeldQualification":ordinary,"originalConstructionScopeDigest":scope["digest"],"originalFitDigest":sha(&fit.to_string()),"originalPredecessorSuccessCount":passed,"originalPredecessorCounterexampleCount":failed,"actualOriginalUsefulVaryingPartialResultPaths":partial,"actualFreshBaselineWitnesses":witnesses,"actualOldIndependentFailureCount":failure["independentFailures"],"computedPriorResultField":field,"computedPriorResultShape":shape,"roles":roles,"augmentedFit":augmented,"grammar":grammar,"child":child,"actualComparedCorrectionCount":0})))
}
fn wrapper(prior:&Value,corrector:&Value,roles:&BTreeSet<String>,field:&str,guard:&Value)->R<Value>{
 let identity=if guard.is_object(){sha(&json!([prior,corrector,roles,field,guard]).to_string())}else{sha(&json!([prior,corrector,roles,field]).to_string())};let (mut functions,old)=engineering::link_pure_mechanism(prior,&format!("residual-predecessor:{identity}"))?;
 let (extra,correction)=engineering::link_pure_mechanism(corrector,&format!("residual-successor:{identity}"))?;for(k,v)in extra{if functions.insert(k,v).is_some(){return Err("E_INTEGRITY: residual native source declaration collision".into());}}
 let mut args=roles.iter().map(|r|(r.clone(),input(&format!("/{}",esc(r))))).collect::<BTreeMap<_,_>>();args.insert(field.to_owned(),json!({"op":"var","name":"actual_residual_predecessor_value"}));
 let correction_call=json!({"op":"call","name":correction,"args":[{"op":"record","fields":args}]});
 let body=if guard.is_object(){
  let (extra,select)=engineering::link_pure_mechanism(guard,&format!("residual-selective-guard:{identity}"))?;
  for(k,v)in extra{if functions.insert(k,v).is_some(){return Err("E_INTEGRITY: residual native guard declaration collision".into());}}
  // Only the independently reviewed successor can ever be published.
  // An unchanged result calls the exact original pure program; a
  // correction is selected by the learned actual-fit failure detector.
  json!({"op":"if","condition":{"op":"call","name":select,"args":[{"op":"record","fields":args}]},"then":correction_call,"else":{"op":"var","name":"actual_residual_predecessor_value"}})
 }else{correction_call};
 let program=engineering::program(json!({"op":"let","bindings":[{"name":"actual_residual_predecessor_value","value":{"op":"call","name":old,"args":[input("") ]}}],"body":body}),&functions);
 engineering::validate_owned_execution(&program)?;Ok(program)
}
fn begin_correction(s:&mut Value,rows:&[Value],field:&str)->R<()>{
 let fit=correction_cases(rows,&s["selectiveGuardCandidate"],field);
 let child=engineering::start_search(&json!({"grammar":s["grammar"],"observations":fit}),false)?;
 s["child"]=child;s["phase"]=json!("derive-correction");super::reset_acquired_fit_priority(s);Ok(())
}
fn suspend(s:&Value,reason:Value)->Value{json!({"state":"suspended","checkpoint":s,"reason":reason})}
fn reject(s:&mut Value){s["phase"]=json!("derive-correction");s["candidate"]=Value::Null;s["probeAt"]=Value::Null;s["probeVm"]=Value::Null;s["intervention"]=Value::Null;s["wholeReplay"]=Value::Null;}
pub(super) fn resume(prior:&Value,scope:&Value,fit:&Value,checkpoint:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 stop(c)?;let mut s=checkpoint.clone();if s["schema"]!="asterion.control.actual-native-residual-evolution-cursor/1"||s["previousProgramDigest"]!=prior["programDigest"]||s["originalConstructionScopeDigest"]!=scope["digest"]||s["originalFitDigest"]!=sha(&fit.to_string()){return Err("E_INTEGRITY: prior native corrective evolution evidence changed".into());}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let occupied=engineering::resident_bytes(&s)?.saturating_mul(2);if occupied>=memory{return Ok(suspend(&s,json!({"kind":"memory","minimumMemoryBytes":occupied.saturating_add(65536)})));}
 let mut local_grant=grant.clone();local_grant["memoryBytes"]=json!(memory-occupied);let grant=&local_grant;
 let field=st(&s,"computedPriorResultField")?.to_owned();let roles=s["roles"].as_array().ok_or("E_INTEGRITY: source predecessor role contract")?.iter().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 let rows=s["augmentedFit"].as_array().ok_or("E_INTEGRITY: current computed predecessor observations")?.clone();let orig=fit.as_array().ok_or("E_SCOPE: exact current construction cases")?;
 if rows.len()!=orig.len()||rows.iter().zip(orig).any(|(a,b)|a["id"]!=b["id"]||a["output"]!=b["output"]||a["input"].as_object().is_none_or(|r|r.len()!=roles.len()+1||r.get(&field).is_none()||roles.iter().any(|role|r.get(role)!=b["input"].get(role)))){return Err("E_INTEGRITY: residual original construction rows changed".into());}
 match s["phase"].as_str(){
  Some("derive-selective-correction-guard")=>{
   let grammar=guard_grammar(&s["grammar"]);let fit=guard_cases(&rows,&field,&s["actualFreshBaselineWitnesses"])?;
   let result=super::resume_acquired_fit_search(&mut s,&grammar,&json!(fit),grant,c)?;s["child"]=result["checkpoint"].clone();
   if result["state"]=="suspended"{return Ok(suspend(&s,result["reason"].clone()));}
   if result["state"]!="candidate"{s["actualSelectiveGuardSearchDisposition"]=json!({"state":"no-separable-fit-region","actualNativeSearchReceipt":result["receipt"],"independentOutcomeLabelsRead":false});begin_correction(&mut s,&rows,&field)?;return Ok(suspend(&s,Value::Null));}
   let candidate=&result["candidate"];
   if candidate["programDigest"]!=engineering::digest("control.engineering.source",&candidate["program"])?||candidate["fit"]["allObservedCasesMatched"]!=true{return Err("E_INTEGRITY: actual selective predecessor guard candidate changed".into());}
   s["selectiveGuardCandidate"]=candidate.clone();s["selectiveGuardFitReplay"]=Value::Null;s["phase"]=json!("validate-selective-correction-guard");Ok(suspend(&s,Value::Null))
  }
  Some("validate-selective-correction-guard")=>{
   let fit=guard_cases(&rows,&field,&s["actualFreshBaselineWitnesses"])?;
   let program=s["selectiveGuardCandidate"]["program"].clone();if s["selectiveGuardCandidate"]["programDigest"]!=engineering::digest("control.engineering.source",&program)?{return Err("E_INTEGRITY: frozen selective predecessor guard changed".into());}
   let replay=super::resume_whole_fit_replay(&mut s["selectiveGuardFitReplay"],&program,&fit,grant,c,&BTreeSet::new())?;
   if replay["state"]=="suspended"{return Ok(suspend(&s,replay["blocker"].clone()));}
   if replay["state"]!="replayed"{s["selectiveGuardCandidate"]=Value::Null;s["selectiveGuardFitReplay"]=Value::Null;s["phase"]=json!("derive-selective-correction-guard");return Ok(suspend(&s,Value::Null));}
   s["actualSelectiveGuardSearchDisposition"]=json!({"state":"actual-predecessor-failure-region-derived","actualGuardProgramDigest":s["selectiveGuardCandidate"]["programDigest"],"actualWholePriorOutcomeDecisionReplay":replay,"actualProtectedSuccessfulConstructionCount":s["originalPredecessorSuccessCount"],"actualCorrectiveConstructionCount":s["originalPredecessorCounterexampleCount"],"independentOutcomeLabelsRead":false});
   begin_correction(&mut s,&rows,&field)?;Ok(suspend(&s,Value::Null))
  }
  Some("derive-correction")=>{
   let grammar=s["grammar"].clone();let augmented=correction_cases(&rows,&s["selectiveGuardCandidate"],&field);let result=super::resume_acquired_fit_search(&mut s,&grammar,&json!(augmented),grant,c)?;s["child"]=result["checkpoint"].clone();
   if result["state"]=="suspended"{return Ok(suspend(&s,result["reason"].clone()));}
   if result["state"]!="candidate"{
    // An unproductive specialized region must not permanently block
    // the previously available whole-case residual search. Retain the
    // actual failed regional search disposition, restore the original
    // correction frontier, and continue without touching held labels.
    if s["selectiveGuardCandidate"].is_object(){
     s["actualGuardedCorrectiveSearchUnresolved"]=json!({"actualGuardProgramDigest":s["selectiveGuardCandidate"]["programDigest"],"actualConstructionGuardDisposition":s["actualSelectiveGuardSearchDisposition"],"actualNativeCorrectionSearchReceipt":result["receipt"],"independentLabelsConsulted":false});
     s["selectiveGuardCandidate"]=Value::Null;s["actualSelectiveGuardSearchDisposition"]=json!({"state":"regional-correction-unresolved-reopen-whole-residual-search","independentLabelsConsulted":false});begin_correction(&mut s,&rows,&field)?;return Ok(suspend(&s,Value::Null));
    }
    return Ok(json!({"state":"exhausted","receipt":{"actualPriorCorrectFitCount":s["originalPredecessorSuccessCount"],"actualPriorFailedFitCount":s["originalPredecessorCounterexampleCount"],"actualCorrectionCandidatesCompared":s["actualComparedCorrectionCount"],"actualNativeSearchReceipt":result["receipt"],"actualGuardedCorrectiveSearchUnresolved":s["actualGuardedCorrectiveSearchUnresolved"],"independentLabelsConsulted":false}}));
   }
   s["actualComparedCorrectionCount"]=json!(s["actualComparedCorrectionCount"].as_u64().unwrap_or(0)+1);let candidate=&result["candidate"];
   if candidate["programDigest"]!=engineering::digest("control.engineering.source",&candidate["program"])?||candidate["fit"]["allObservedCasesMatched"]!=true{return Err("E_INTEGRITY: actual new corrective fit candidate changed".into());}
   let analysis=engineering::analyze_program(&candidate["program"],None)?;let prefix=format!("/{}",esc(&field));
   if analysis["inputPaths"].as_array().is_none_or(|r|!r.iter().filter_map(Value::as_str).any(|p|p.is_empty()||p==prefix||p.starts_with(&(prefix.clone()+"/")))){return Ok(suspend(&s,Value::Null));}
   s["candidate"]=candidate.clone();s["probeAt"]=json!(0);s["probeVm"]=Value::Null;s["phase"]=json!("intervene-on-computed-representation");Ok(suspend(&s,Value::Null))
  }
  Some("intervene-on-computed-representation")=>{
   // Intervention uses a different value actually produced by the same
   // predecessor on another fresh construction case. No invented oracle
   // or historical label is used; only actual causal dependence is measured.
   let program=s["candidate"]["program"].clone();let count=rows.len();let limit=count.checked_mul(count).ok_or("E_RESOURCE: corrective native intervention frontier")?;let mut at=s["probeAt"].as_u64().unwrap_or(0)as usize;let mut remaining=grant["steps"].as_u64().unwrap_or(4096);
   while at<limit&&remaining>0{stop(c)?;let i=at/count;let j=at%count;
    if i==j||rows[i]["input"][&field]==rows[j]["input"][&field]||s["actualFreshBaselineWitnesses"][i]["actualPriorMatched"]==true{at+=1;s["probeAt"]=json!(at);remaining-=1;continue;}
    let mut counterfactual=rows[i]["input"].clone();counterfactual[&field]=rows[j]["input"][&field].clone();
    if s["probeVm"].is_null(){s["probeVm"]=super::super::continuation::start(&program,&counterfactual)?;}
    let mut g=grant.clone();g["steps"]=json!(remaining.min(512));let actual=super::super::continuation::resume(&s["probeVm"],&g,c)?;let used=actual["receipt"]["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: corrective intervention work receipt")?;if used>remaining{return Err("E_RESOURCE: native corrective intervention exceeded work grant".into());}remaining-=used.max(1);
    if actual["state"]=="suspended"{s["probeVm"]=actual["checkpoint"].clone();return Ok(suspend(&s,actual["blocker"].clone()));}
    s["probeVm"]=Value::Null;at+=1;s["probeAt"]=json!(at);
    if actual["state"]=="completed"&&actual["result"]!=rows[i]["output"]{
     s["intervention"]=json!({"actualOriginallyCorrectedFitCaseId":rows[i]["id"],"actualAlternativeComputedResultCaseId":rows[j]["id"],"actualOriginalComputedRepresentationPin":sha(&rows[i]["input"][&field].to_string()),"actualCounterfactualComputedRepresentationPin":sha(&rows[j]["input"][&field].to_string()),"actualExpectedOriginalFitResultPin":sha(&rows[i]["output"].to_string()),"actualChangedCorrectionResultPin":sha(&actual["result"].to_string()),"actualInterventionExecutionReceiptDigest":sha(&actual["receipt"].to_string()),"actualDependencyOnPreviousComputationDemonstrated":true});
     let combined=wrapper(&prior["program"],&program,&roles,&field,&s["selectiveGuardCandidate"]["program"])?;s["combinedProgram"]=combined;s["phase"]=json!("replay-entire-successor");s["wholeReplay"]=Value::Null;return Ok(suspend(&s,Value::Null));
    }
   }
   if at>=limit{reject(&mut s);}Ok(suspend(&s,json!({"kind":"work-grant"})))
  }
  Some("replay-entire-successor")=>{
   let program=s["combinedProgram"].clone();let reconstructed=wrapper(&prior["program"],&s["candidate"]["program"],&roles,&field,&s["selectiveGuardCandidate"]["program"])?;if program!=reconstructed{return Err("E_INTEGRITY: actual frozen corrective native wrapper changed".into());}
   let replay=super::resume_whole_fit_replay(&mut s["wholeReplay"],&program,orig,grant,c,&BTreeSet::new())?;if replay["state"]=="suspended"{return Ok(suspend(&s,replay["blocker"].clone()));}if replay["state"]!="replayed"{reject(&mut s);return Ok(suspend(&s,Value::Null));}
   let mut roots=prior["trainingRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();roots.extend(s["candidate"]["trainingRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));roots.extend(s["selectiveGuardCandidate"]["trainingRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));roots.extend(scope["body"]["originalConstructionSourceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));roots.extend(orig.iter().filter_map(|r|r["sourceRoot"].as_str()).map(str::to_owned));roots.extend(s["priorIndependentFailureSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
   let proof=json!({"schema":"asterion.control.actual-native-residual-evolution-construction/1","actualPriorIndependentFailureReceiptDigest":if s["actualPriorOrdinarySourceOutcomeWasNotHeldQualification"]==true{Value::Null}else{s["previousFailureReceiptDigest"].clone()},"actualPriorObservedFailureReceiptDigest":s["previousFailureReceiptDigest"],"actualPredecessorFailureEvidenceKind":s["actualPredecessorFailureEvidenceKind"],"actualPriorOrdinarySourceOutcomeWasNotHeldQualification":s["actualPriorOrdinarySourceOutcomeWasNotHeldQualification"],"actualPriorIndependentFailureContentPinsExcludedFromFutureQualification":if s["actualPriorOrdinarySourceOutcomeWasNotHeldQualification"]==true{Value::Null}else{s["priorIndependentFailureContentPins"].clone()},"actualPriorObservedFailureContentPinsExcludedFromFutureQualification":s["priorIndependentFailureContentPins"],"actualIndependentEarlierCounterexampleCount":s["actualOldIndependentFailureCount"],"actualOriginalUsefulVaryingPartialResultPaths":s["actualOriginalUsefulVaryingPartialResultPaths"],"exactOriginalPredecessorConstructionScopeDigest":scope["digest"],"actualOriginalPredecessorProgramDigest":prior["programDigest"],"actualFreshBaselineSuccessCount":s["originalPredecessorSuccessCount"],"actualFreshBaselineCounterexampleCount":s["originalPredecessorCounterexampleCount"],"actualFreshBaselineOutcomeWitnesses":s["actualFreshBaselineWitnesses"],"actualDerivedComputedRepresentationType":s["computedPriorResultShape"],"actualLearnedCorrectorProgramDigest":s["candidate"]["programDigest"],"actualSelectiveCorrectiveRegionLearning":s["actualSelectiveGuardSearchDisposition"],"actualGuardedCorrectiveSearchUnresolved":s["actualGuardedCorrectiveSearchUnresolved"],"actualUnchangedPredecessorBranchExecutedForLearnedCorrectRegion":s["selectiveGuardCandidate"].is_object(),"actualCorrectorDependencyIntervention":s["intervention"],"actualExactWholeSuccessorFitReplay":replay,"allOriginalGoodFitBehaviorsPreserved":true,"actualPriorSourceRetainedAsClosedCallable":true,"actualOldIndependentOutcomeValuesUsedForConstruction":false,"historicalValuesRetained":false,"actualIndependentWholeOutcomeQualificationStillRequired":true,"externalEffectsAuthorized":false});
   let candidate=json!({"schema":"asterion.control.constructed-procedure/1","program":program,"programDigest":engineering::digest("control.engineering.source",&program)?,"constructedBy":"native-residual-corrective-evolution","trainingRoots":roots,"fit":{"allObservedCasesMatched":true,"actualWholeSuccessorFitReplay":replay},"actualFrozenResidualEvolution":proof,"actualNewCorrectiveProgram":s["candidate"]["program"],"independentOutcomeLabelsConsulted":false,"activationAuthorized":false});
   Ok(json!({"state":"candidate","candidate":candidate,"receipt":proof}))
  }
  _=>Err("E_INTEGRITY: unknown native residual evolution phase".into())
 }
}
