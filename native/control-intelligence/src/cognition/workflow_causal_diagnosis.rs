//! Actual causal localization of a failed pure native workflow. Every
//! counterfactual changes a single exact current output role to another
//! value that the original workflow actually produced on selected fit
//! sources. The unchanged original downstream graph executes normally.
//! A corrected terminal outcome is sensitivity evidence, never authority
//! to invent an intermediate label or declare an historical defect proven.
use super::{sha,st,esc,lower,terminal_value,R};
use crate::cognition::{continuation,engineering,native_skill};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn hash(v:&Value)->String{sha(&v.to_string())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native causal workflow localization".into())}else{Ok(())}}
fn row_body(r:&Value)->&Value{&r["body"]}
fn reach(baseline:&Value,stage:&str)->BTreeSet<String>{
 let mut out=BTreeSet::from([stage.to_owned()]);loop{let before=out.len();for l in baseline["body"]["links"].as_array().into_iter().flatten(){if l["fromStage"].as_str().is_some_and(|s|out.contains(s)){if let Some(p)=l["toStage"].as_str(){out.insert(p.into());}}}if before==out.len(){break;}}out
}
fn has_stage(port:&str,stage:&str)->bool{let prefix=format!("/{}",esc(stage));port==prefix||port.strip_prefix(&prefix).is_some_and(|p|p.starts_with('/'))}
fn outputs_changed(before:&Value,after:&Value)->BTreeSet<String>{
 before.as_object().into_iter().flatten().map(|(p,_)|p.clone()).chain(after.as_object().into_iter().flatten().map(|(p,_)|p.clone())).collect::<BTreeSet<_>>().into_iter().filter(|p|before.get(p)!=after.get(p)).collect()
}
fn fit_lineage(support:&[Value],root:&str)->BTreeSet<String>{
 support.iter().filter(|r|r["sourceId"]==root).flat_map(|r|strings(&r["originalIndependentWitnessSha256s"]).into_iter().chain(r["sourceSha256"].as_str().map(str::to_owned))).filter(|s|hex(s)).collect()
}
fn shape_feature(baseline:&Value,stage:&str,path:&str)->Option<Value>{
 let stages=baseline["body"]["stages"].as_array()?;let s=stages.iter().find(|r|r["id"]==stage)?;let signature=crate::cognition::goal_workflow_discovery::procedural_context_learning::signature(&s["inputShape"],&s["outputShape"])?;
 let links=baseline["body"]["links"].as_array()?;let downstream=reach(baseline,stage);let consumed=links.iter().filter(|l|l["fromStage"]==stage&&l["fromPath"].as_str().is_some_and(|p|p==path||p.is_empty()||path.is_empty()||p.strip_prefix(path).is_some_and(|s|s.starts_with('/'))||path.strip_prefix(p).is_some_and(|s|s.starts_with('/')))).collect::<Vec<_>>();
 let mut consumers=Vec::new();for l in consumed{let to=l["toStage"].as_str()?;let target=stages.iter().find(|r|r["id"]==to)?;consumers.push(json!({"actualConsumerAnonymousInterface":crate::cognition::goal_workflow_discovery::procedural_context_learning::signature(&target["inputShape"],&target["outputShape"])?,"actualSourceRoleDepth":l["fromPath"].as_str()?.matches('/').count(),"actualConsumerRoleDepth":l["toPath"].as_str()?.matches('/').count()}));}consumers.sort_by_key(Value::to_string);
 Some(json!({"schema":"asterion.control.value-free-workflow-causal-role/1","actualAnonymousProducerInterface":signature,"actualIntervenedOutputRoleDepth":path.matches('/').count(),"actualWholeStageRole":path.is_empty(),"actualIncomingDependencyCount":links.iter().filter(|l|l["toStage"]==stage).count(),"actualDownstreamStageCount":downstream.len().saturating_sub(1),"actualDirectTypedDependents":consumers}))
}
fn modified_output(subject:&Value,peer:&Value,path:&str,shape:&Value)->Option<Value>{
 let replacement=peer.pointer(path)?.clone();let mut result=if path.is_empty(){replacement.clone()}else{let mut body=subject.clone();let field=body.pointer_mut(path)?;*field=replacement.clone();body};
 if !path.is_empty()&&subject.pointer(path)==Some(&replacement)||path.is_empty()&&subject==&result{return None;}
 if native_skill::validate_observed_value(&result,shape,"actual original output-role intervention").is_err(){return None;}Some(std::mem::take(&mut result))
}
/// Exact completed stage result traces come from the already performed
/// source-fit baseline computation. No new external action is authorized.
pub(super) fn baseline_trace(actual:&Value,row:&Value,terminal:&Value)->R<Value>{
 let complete=actual["state"]=="completed";let results=if complete{actual["results"].clone()}else{Value::Null};
 let observed=if complete{terminal_value(&results,terminal)?}else{Value::Null};
 let receipts=if complete{&actual["stageReceipts"]}else{&actual["completedStageReceipts"]};
 Ok(json!({"actualOriginalCaseId":row["id"],"actualOriginalSourceRoot":row["sourceRoot"],"actualCurrentInputDigest":hash(&row["input"]),"actualOriginalBaselineExecutionReceiptDigest":hash(actual),"actualCompletedStageReceiptIdentities":receipts.as_array().into_iter().flatten().map(|r|json!({"actualStageId":r["stageId"],"actualProgramDigest":r["programDigest"],"actualInputDigest":r["inputDigest"],"actualOutputDigest":r["outputDigest"],"actualNativeReceiptDigest":hash(r)})).collect::<Vec<_>>(),"actualOriginalBaselineResults":results,"actualOriginalBaselineTerminal":observed,"actualWholeBaselineCompleted":complete,"actualOriginalBlockedStage":actual["stageId"],"privateCurrentFitTraceNotHistoricalKnowledge":true}))
}
fn field_name(baseline:&Value)->String{let mut field="__asterion_current_source_causal_intervention".to_owned();while baseline["body"]["stages"].as_array().into_iter().flatten().any(|r|r["id"]==field){field.push('_');}field}
fn program(baseline:&Value,stage:&str,ports:&Value,field:&str)->R<Value>{
 let lower=lower(baseline,stage,ports)?;let mut result=lower["program"].clone();let stages=baseline["body"]["stages"].as_array().ok_or("E_INTEGRITY: exact native stage list")?;let at=stages.iter().position(|s|s["id"]==stage).ok_or("E_INTEGRITY: implicated original stage")?;
 let target=result["body"]["bindings"].as_array_mut().and_then(|a|a.get_mut(at)).ok_or("E_INTEGRITY: source causal intervention binding")?;
 if target["name"]!=format!("graph_{stage}"){return Err("E_INTEGRITY: native intervention binding changed".into());}
 target["value"]=json!({"op":"input","path":format!("/{}",esc(field))});
 engineering::validate_owned_execution(&result)?;Ok(result)
}
/// Build a deterministic, nonredundant intervention frontier from exact
/// original typed links and actual produced fit values. Peer output is
/// varied only when it conforms to the unchanged stage contract.
pub(super) fn start(baseline:&Value,cases:&[Value],traces:&Value,fit_support:&[Value],ports:&Value,targets:&[String],memory:u64,c:&AtomicBool)->R<Value>{
 let traces=traces.as_array().filter(|a|a.len()==cases.len()).ok_or("E_INTEGRITY: original native fit trace inventory")?;
 let stages=baseline["body"]["stages"].as_array().ok_or("E_INTEGRITY: original native stages")?;
 let links=baseline["body"]["links"].as_array().ok_or("E_INTEGRITY: original native dataflow links")?;
 let mut options=BTreeMap::<String,(usize,Value)>::new();let mut coalesced=0usize;
 for stage in targets{stop(c)?;let Some(s)=stages.iter().find(|r|r["id"]==stage.as_str())else{continue;};let downstream=reach(baseline,stage);let mut paths=BTreeSet::from([String::new()]);
  paths.extend(links.iter().filter(|l|l["fromStage"]==stage.as_str()).filter_map(|l|l["fromPath"].as_str().map(str::to_owned)));
  let prefix=format!("/{}",esc(stage));paths.extend(ports.as_array().into_iter().flatten().filter_map(|pair|pair[0].as_str().and_then(|p|p.strip_prefix(&prefix).filter(|tail|tail.is_empty()||tail.starts_with('/')).map(str::to_owned))));
  for(i,a)in traces.iter().enumerate(){stop(c)?;let row=&cases[i];let before=&a["actualOriginalBaselineTerminal"];if a["actualPrivateStageTraceResourceDeferred"]==true{continue;}
   let failed=if a["actualWholeBaselineCompleted"]==true{before!=&row["output"]}else{true};
   let affected=if a["actualWholeBaselineCompleted"]==true{row["output"].as_object().into_iter().flatten().any(|(p,expected)|downstream.iter().any(|id|has_stage(p,id))&&before.get(p)!=Some(expected))}else{a["actualOriginalBlockedStage"].as_str().is_some_and(|id|downstream.contains(id))};
   if failed&&!affected{continue;}
   let subject=a["actualOriginalBaselineResults"].get(stage);
   for(j,b)in traces.iter().enumerate(){stop(c)?;if i==j||b["actualWholeBaselineCompleted"]!=true||b["actualPrivateStageTraceResourceDeferred"]==true||row["input"]==cases[j]["input"]{continue;}let Some(peer)=b["actualOriginalBaselineResults"].get(stage)else{continue;};
    let peer_success=b["actualOriginalBaselineTerminal"]==cases[j]["output"];
    // Prefer a failed case challenged by a previously successful original
    // output and a successful case challenged by a failed original output.
    if !failed&&peer_success{continue;}
    let ap=fit_lineage(fit_support,a["actualOriginalSourceRoot"].as_str().unwrap_or(""));let bp=fit_lineage(fit_support,b["actualOriginalSourceRoot"].as_str().unwrap_or(""));
    let independent=a["actualOriginalSourceRoot"]!=b["actualOriginalSourceRoot"]&&!ap.is_empty()&&!bp.is_empty()&&ap.is_disjoint(&bp);
    for path in &paths{let modified=if let Some(subject)=subject{modified_output(subject,peer,path,&s["outputShape"])}else if path.is_empty()&&native_skill::validate_observed_value(peer,&s["outputShape"],"actual peer role").is_ok(){Some(peer.clone())}else{None};let Some(modified)=modified else{continue;};
     let Some(shape)=shape_feature(baseline,stage,path)else{continue;};let value_pin=hash(&modified);let wrong=row["output"].as_object().into_iter().flatten().filter(|(p,v)|before.get(*p)!=Some(*v)).map(|(p,_)|p).collect::<BTreeSet<_>>();let key=hash(&json!([stage,path,ap,bp,failed,peer_success,wrong]));
     let rank=usize::from(failed)*8+usize::from(peer_success)*4+usize::from(independent)*3+usize::from(!path.is_empty())*2;
     let item=json!({"actualOriginalIntervenedStage":stage,"actualIntervenedOutputPointer":path,"actualCurrentSubjectIndex":i,"actualOriginalPeerIndex":j,"actualOriginalSubjectCaseId":a["actualOriginalCaseId"],"actualOriginalPeerCaseId":b["actualOriginalCaseId"],"actualOriginalIndependentFitSourcePair":independent,"actualIntervenedOutputDigest":value_pin,"actualAnonymousCausalRoleShape":shape,"actualOriginalSubjectFailed":failed,"actualOriginalPeerMatched":peer_success,"actualSubjectSourcePins":ap,"actualPeerSourcePins":bp});
     if options.contains_key(&key){coalesced+=1;}if options.get(&key).is_none_or(|(old,_)|rank>*old){options.insert(key,(rank,item));}
    }
   }
  }
 }
 let mut items=options.into_values().collect::<Vec<_>>();items.sort_by(|a,b|b.0.cmp(&a.0).then_with(||hash(&a.1).cmp(&hash(&b.1))));
 let mut bytes=0u64;let mut frontier=Vec::new();let mut deferred=0usize;for(_,r)in items{let cost=(r.to_string().len()as u64).saturating_mul(4);if bytes.saturating_add(cost)>memory{deferred+=1;continue;}bytes+=cost;frontier.push(r);}
 Ok(json!({"schema":"asterion.control.current-native-workflow-causal-diagnosis/1","actualOriginalFitBaselineTraceDigest":hash(&json!(traces)),"frontier":frontier,"actualResourceDeferredOriginalCausalRoleQuestionCount":deferred,"actualEquivalentOriginalSourceRoleQuestionsCoalesced":coalesced,"next":0,"child":null,"actualInterventionComparisons":[],"actualCausalSensitivityRoleEvidence":{},"actualDiagnosticInterventionsAreNotRevisedSourcePrograms":true,"externalEffectsAuthorized":false}))
}
fn observe_intervention(b:&Value,subject:&Value,actual:&Value,expected:&Value,ports:&Value)->R<Value>{
 let before=&subject["actualOriginalBaselineTerminal"];let actual_terminal=if actual["state"]=="completed"{Some(actual["result"].clone())}else{None};
 let mut fixed=BTreeSet::new();let mut regressions=BTreeSet::new();let mut preserved=BTreeSet::new();let mut changed=BTreeSet::new();
 if let Some(after)=&actual_terminal{changed=outputs_changed(before,after);for (p,wanted)in expected.as_object().into_iter().flatten(){let before_good=before.get(p)==Some(wanted);let after_good=after.get(p)==Some(wanted);if !before_good&&after_good{fixed.insert(p.clone());}else if before_good&&!after_good{regressions.insert(p.clone());}else if before_good&&after_good{preserved.insert(p.clone());}}}
 let completed=actual_terminal.is_some();let downstream_blocked=actual["state"]=="blocked";let _=ports;
 Ok(json!({"actualOriginalCausalIntervention":b,"actualOriginalSubjectBaselineTraceDigest":subject["actualOriginalBaselineExecutionReceiptDigest"],"actualInterventionOwnedNativeExecutionReceiptDigest":hash(&actual["receipt"]),"actualUnchangedDownstreamGraphCompleted":completed,"actualInterventionDownstreamBlocked":downstream_blocked,"actualTerminalRolesChanged":changed,"actualPreviouslyIncorrectFitTerminalRolesCorrected":fixed,"actualPreviouslyCorrectFitTerminalRolesRegressed":regressions,"actualPreviouslyCorrectFitTerminalRolesPreserved":preserved,"actualTerminalOutcomeDigestAfterIntervention":actual_terminal.as_ref().map(hash),"actualOriginallyBlockedWholeGraphBypass":subject["actualWholeBaselineCompleted"]!=true&&completed,"actualCounterfactualPeerValueNotGroundTruth":true,"actualSourceCausalSensitivityNotDefectOrRepairQualification":true,"externalEffectsAuthorized":false}))
}
/// Renew a private actual native intervention one normal VM quantum at a
/// time. Preserve both corrective and contrary sensitivity measurements.
pub(super) fn advance(baseline:&Value,cases:&[Value],traces:&Value,ports:&Value,state:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 let mut state=state.clone();let traces=traces.as_array().ok_or("E_INTEGRITY: exact current baseline traces")?;
 if state["schema"]!="asterion.control.current-native-workflow-causal-diagnosis/1"||state["actualOriginalFitBaselineTraceDigest"]!=hash(&json!(traces)){return Err("E_INTEGRITY: original causal diagnosis fit trace changed".into());}
 let at=state["next"].as_u64().unwrap_or(0)as usize;let Some(b)=state["frontier"].as_array().and_then(|a|a.get(at)).cloned()else{return Ok(json!({"state":"completed","checkpoint":state}));};stop(c)?;
 let stage=st(&b,"actualOriginalIntervenedStage")?;let path=b["actualIntervenedOutputPointer"].as_str().ok_or("E_INTEGRITY: exact original intervention pointer absent")?;let i=b["actualCurrentSubjectIndex"].as_u64().ok_or("E_INTEGRITY: original intervention case")?as usize;let j=b["actualOriginalPeerIndex"].as_u64().ok_or("E_INTEGRITY: original peer case")?as usize;
 let subject=traces.get(i).ok_or("E_INTEGRITY: current causal source case missing")?;let peer=traces.get(j).ok_or("E_INTEGRITY: current causal peer case missing")?;let row=cases.get(i).ok_or("E_INTEGRITY: original current fit objective absent")?;
 if subject["actualOriginalCaseId"]!=b["actualOriginalSubjectCaseId"]||peer["actualOriginalCaseId"]!=b["actualOriginalPeerCaseId"]{return Err("E_INTEGRITY: original intervention identities changed".into());}
 let selected=baseline["body"]["stages"].as_array().into_iter().flatten().find(|r|r["id"]==stage).ok_or("E_INTEGRITY: original intervened stage absent")?;
 let actual_peer=peer["actualOriginalBaselineResults"].get(stage).ok_or("E_INTEGRITY: actual peer stage output not observed")?;
 let modified=if let Some(v)=subject["actualOriginalBaselineResults"].get(stage){modified_output(v,actual_peer,path,&selected["outputShape"]).ok_or("E_INTEGRITY: exact original output-role change no longer exists")?}else if path.is_empty(){actual_peer.clone()}else{return Err("E_INTEGRITY: blocked original stage has no component value".into());};
 if b["actualIntervenedOutputDigest"]!=hash(&modified)||native_skill::validate_observed_value(&modified,&selected["outputShape"],"exact counterfactual original role").is_err(){return Err("E_INTEGRITY: original causal value changed".into());}
 if state["child"].is_null(){let name=field_name(baseline);let mut inputs=row["input"].clone();if inputs.as_object_mut().ok_or("E_INTEGRITY: original source workflow input object")?.insert(name.clone(),modified).is_some(){return Err("E_INTEGRITY: causal source input role collision".into());}let p=program(baseline,stage,ports,&name)?;state["child"]=continuation::start(&p,&inputs)?;}
 let actual=continuation::resume(&state["child"],grant,c)?;
 if actual["state"]=="suspended"{state["child"]=actual["checkpoint"].clone();return Ok(json!({"state":"suspended","checkpoint":state,"blocker":actual["blocker"]}));}
 if !matches!(actual["state"].as_str(),Some("completed"|"blocked")){return Err("E_EVIDENCE: original causal intervention did not settle".into());}
 let report=observe_intervention(&b,subject,&actual,&row["output"],ports)?;state["actualInterventionComparisons"].as_array_mut().ok_or("E_INTEGRITY: original causal comparison ledger")?.push(report);
 state["child"]=Value::Null;state["next"]=json!(at+1);
 Ok(json!({"state":"suspended","checkpoint":state,"blocker":null}))
}
fn measure(r:&Value)->(usize,usize,usize){(strings(&r["actualPreviouslyIncorrectFitTerminalRolesCorrected"]).len(),strings(&r["actualPreviouslyCorrectFitTerminalRolesRegressed"]).len(),strings(&r["actualTerminalRolesChanged"]).len())}
/// Detect an actually lost distinction without assuming which internal
/// value should have been produced. Compare the exact unchanged downstream
/// external and incoming dataflow boundary, not a coincidentally similar
/// terminal value or unrelated expected outcome.
fn collisions(baseline:&Value,targets:&[String],cases:&[Value],traces:&Value,fit:&[Value])->Vec<Value>{
 let rows=traces.as_array().map(Vec::as_slice).unwrap_or(&[]);let links=baseline["body"]["links"].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut out=Vec::new();let mut seen=BTreeSet::new();
 for stage in targets{let affected=reach(baseline,stage);let boundary=|row:&Value,trace:&Value|->Option<String>{
  let mut parts=BTreeMap::<String,Value>::new();for id in affected.iter().filter(|id|*id!=stage){parts.insert(format!("external:{id}"),row["input"].get(id).map(|v|json!({"present":true,"digest":hash(v)})).unwrap_or_else(||json!({"present":false})));} 
  for l in links{let from=l["fromStage"].as_str()?;let to=l["toStage"].as_str()?;if affected.contains(to)&&to!=stage.as_str()&&!affected.contains(from){let value=trace["actualOriginalBaselineResults"].get(from)?.pointer(l["fromPath"].as_str()?)?;parts.insert(format!("link:{}",hash(l)),json!(hash(value)));}}
  Some(hash(&json!(parts)))
 };
 let mut grouped=BTreeMap::<(String,String),Vec<usize>>::new();for (i,r)in rows.iter().enumerate(){if r["actualWholeBaselineCompleted"]!=true||r["actualPrivateStageTraceResourceDeferred"]==true{continue;}let Some(output)=r["actualOriginalBaselineResults"].get(stage)else{continue;};let Some(scope)=cases.get(i).and_then(|row|boundary(row,r))else{continue;};grouped.entry((hash(output),scope)).or_default().push(i);}
 for((output,scope),indices)in grouped{for(i,&a)in indices.iter().enumerate(){for &b in &indices[i+1..]{let first=&rows[a];let second=&rows[b];let x=&cases[a];let y=&cases[b];let ap=fit_lineage(fit,first["actualOriginalSourceRoot"].as_str().unwrap_or(""));let bp=fit_lineage(fit,second["actualOriginalSourceRoot"].as_str().unwrap_or(""));if ap.is_empty()||bp.is_empty()||!ap.is_disjoint(&bp)||first["actualOriginalSourceRoot"]==second["actualOriginalSourceRoot"]{continue;}
  let different=outputs_changed(&x["output"],&y["output"]).into_iter().filter(|p|affected.iter().any(|id|has_stage(p,id))&&first["actualOriginalBaselineTerminal"].get(p)==second["actualOriginalBaselineTerminal"].get(p)).collect::<BTreeSet<_>>();if different.is_empty(){continue;}
  let get=|r:&Value|r["actualCompletedStageReceiptIdentities"].as_array().into_iter().flatten().find(|r|r["actualStageId"]==stage.as_str()).and_then(|r|r["actualInputDigest"].as_str()).map(str::to_owned);
  let(Some(ai),Some(bi))=(get(first),get(second))else{continue;};let lost=ai!=bi;if !seen.insert(hash(&json!([stage,ap,bp,different,lost]))){continue;}
  out.push(json!({"actualOriginalStage":stage,"actualDifferentIndependentFitSourceCases":[first["actualOriginalCaseId"],second["actualOriginalCaseId"]],"actualFirstOriginalSourceContentPins":ap,"actualSecondOriginalSourceContentPins":bp,"actualIdenticalComputedOutputDigest":output,"actualIdenticalUnchangedDownstreamBoundaryDigest":scope,"actualOriginalStageInputDigests":[ai,bi],"actualObservedDistinctOriginalTerminalObligationRoles":different,"actualDistinctOriginalInputCollapsedAtStageOutput":lost,"actualIndistinguishableOriginalStageContextRequiresEvidence":!lost,"actualAnonymousCausalRoleShape":shape_feature(baseline,stage,""),"actualOriginalDefectOrNeededIntermediateValueNotEstablished":true,"externalEffectsAuthorized":false}));
 }}}
 }
 out
}
pub(super) fn summarize(state:&Value,targets:&[String],baseline:&Value,cases:&[Value],traces:&Value,fit:&[Value],held:&BTreeSet<String>,priors:&Value)->(Vec<String>,Value){
 let comparisons=state["actualInterventionComparisons"].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut rank=BTreeMap::<String,(usize,usize,usize,usize)>::new();let mut profiles=BTreeMap::<String,Value>::new();
 for row in comparisons{let b=&row["actualOriginalCausalIntervention"];let Some(stage)=b["actualOriginalIntervenedStage"].as_str()else{continue;};let(fixed,regressed,changed)=measure(row);let r=rank.entry(stage.into()).or_default();r.0+=usize::from(fixed>0&&regressed==0&&b["actualOriginalIndependentFitSourcePair"]==true);r.1+=usize::from(fixed>0&&regressed==0);r.2+=usize::from(changed>0||row["actualOriginallyBlockedWholeGraphBypass"]==true);r.3+=usize::from(regressed>0);
  let shape=&b["actualAnonymousCausalRoleShape"];let id=hash(shape);let p=profiles.entry(id).or_insert_with(||json!({"actualAnonymousCausalRoleShape":shape,"actualOriginalCausalComparisonDigests":[],"actualCorrectiveInterventionCount":0,"actualRegressiveInterventionCount":0,"actualInfluentialInterventionCount":0,"actualIndependentSourceCorrectiveInterventionCount":0}));p["actualOriginalCausalComparisonDigests"].as_array_mut().unwrap().push(json!(hash(row)));
  for(k,plus)in [("actualCorrectiveInterventionCount",usize::from(fixed>0&&regressed==0)),("actualRegressiveInterventionCount",usize::from(regressed>0)),("actualInfluentialInterventionCount",usize::from(changed>0)),("actualIndependentSourceCorrectiveInterventionCount",usize::from(fixed>0&&regressed==0&&b["actualOriginalIndependentFitSourcePair"]==true))]{p[k]=json!(p[k].as_u64().unwrap_or(0).saturating_add(plus as u64));}
 }
 let collisions=collisions(baseline,targets,cases,traces,fit);let mut losses=BTreeMap::<String,usize>::new();for h in &collisions{if h["actualDistinctOriginalInputCollapsedAtStageOutput"]==true{if let Some(stage)=h["actualOriginalStage"].as_str(){*losses.entry(stage.into()).or_default()+=1;}let shape=&h["actualAnonymousCausalRoleShape"];let p=profiles.entry(hash(shape)).or_insert_with(||json!({"actualAnonymousCausalRoleShape":shape,"actualOriginalCausalComparisonDigests":[],"actualCorrectiveInterventionCount":0,"actualRegressiveInterventionCount":0,"actualInfluentialInterventionCount":0,"actualIndependentSourceCorrectiveInterventionCount":0}));p["actualOriginalCausalComparisonDigests"].as_array_mut().unwrap().push(json!(hash(h)));p["actualContextLossWitnessCount"]=json!(p["actualContextLossWitnessCount"].as_u64().unwrap_or(0)+1);}}
 let current=fit.iter().flat_map(|r|strings(&r["originalIndependentWitnessSha256s"]).into_iter().chain(r["sourceSha256"].as_str().map(str::to_owned))).collect::<BTreeSet<_>>();
 let mut excluded=current.clone();excluded.extend(held.iter().cloned());let mut historical=BTreeMap::<String,BTreeSet<String>>::new();for row in priors.as_array().into_iter().flatten(){let b=row_body(row);if row["digest"]!=hash(b)||b["schema"]!="asterion.control.value-free-native-workflow-causal-transfer/1"||b["externalEffectsAuthorized"]!=false||b["historicalValuesRetained"]!=false{continue;}let pins=strings(&b["actualConstructionSourceContentPins"]);if pins.is_empty()||!pins.is_disjoint(&excluded){continue;}for p in b["actualAnonymousCausalRoleProfiles"].as_array().into_iter().flatten(){if p["actualIndependentSourceCorrectiveInterventionCount"].as_u64().unwrap_or(0)>0||p["actualContextLossWitnessCount"].as_u64().unwrap_or(0)>0{historical.entry(hash(&p["actualAnonymousCausalRoleShape"])).or_default().extend(pins.iter().cloned());}}}
 let mut ids=targets.to_vec();ids.sort_by_key(|id|{let a=rank.get(id).copied().unwrap_or_default();let prior=baseline["body"]["links"].as_array().into_iter().flatten().filter(|l|l["fromStage"]==id.as_str()).filter_map(|l|shape_feature(baseline,id,l["fromPath"].as_str()?)).filter(|shape|historical.contains_key(&hash(shape))).count();(std::cmp::Reverse(a.0),std::cmp::Reverse(a.1),std::cmp::Reverse(losses.get(id).copied().unwrap_or(0)),std::cmp::Reverse(a.2),std::cmp::Reverse(prior),a.3,targets.iter().position(|p|p==id).unwrap_or(usize::MAX))});
 let body=json!({"schema":"asterion.control.value-free-native-workflow-causal-transfer/1","actualOriginalBaselineCapsuleDigest":baseline["digest"],"actualConstructionSourceContentPins":current,"actualAnonymousCausalRoleProfiles":profiles.into_values().collect::<Vec<_>>(),"actualNativeMeasuredInterventionCount":comparisons.len(),"actualCounterfactualPeerValuesRetained":false,"actualStageRankingHistoricalStructuralEvidenceOnly":true,"actualCurrentOriginalDiagnosisNotIndependentCandidateQualification":true,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
 (ids,json!({"actualCounterfactualOriginalFitComparisons":comparisons,"actualSourceGroundedIndistinguishableContextHypotheses":collisions,"actualValueFreeTransferableCausalProfile":{"digest":hash(&body),"body":body},"actualPriorStructuralCausalRoleEvidenceSourcePins":historical,"actualResourceDeferredOriginalCausalRoleQuestionCount":state["actualResourceDeferredOriginalCausalRoleQuestionCount"],"actualEquivalentOriginalSourceRoleQuestionsCoalesced":state["actualEquivalentOriginalSourceRoleQuestionsCoalesced"],"actualCurrentOriginalCausalStageRoleOrderDerived":true,"actualCausalSensitivityDoesNotProveDefectOrCorrectIntermediate":true}))
}
