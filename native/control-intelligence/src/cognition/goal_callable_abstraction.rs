//! Open executable abstraction from each independently qualified native
//! carrier. Unlike whole-graph adapters, the arguments are productive typed
//! expressions: a later objective may compute them, feed prior intermediates,
//! or invoke the operator repeatedly in new control flow. The original
//! routine and interface are not rewritten; qualification of its new use
//! requires observed actual argument identities and the new whole outcome.
use super::{engineering,native_skill,inverse_lift,grammar_type,sha,esc,stop,seal,R};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::AtomicBool;

fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn template(stage:&Value,role:&str,identity:&str)->R<Option<(Value,BTreeMap<String,Value>,String,String)>>{
 let Some(fields)=stage["inputShape"]["fields"].as_object().filter(|m|!m.is_empty()&&m.values().all(|v|v["optional"]!=true))else{return Ok(None);};
 let mut args=BTreeMap::new();for(i,(key,shape))in fields.iter().enumerate(){let Some(kind)=grammar_type(shape)else{return Ok(None);};
  args.insert(key.clone(),json!({"$hole":format!("acquired_operand_{i}"),"type":kind,"bind":{}}));
 }
 let Some(kind)=grammar_type(&stage["outputShape"]["fields"][role])else{return Ok(None);};
 let (functions,entry)=engineering::link_pure_mechanism(&stage["program"],&format!("open-qualified-callable:{identity}"))?;
 let guarded=engineering::guard_original_native_stage_call(stage,&entry,json!({"op":"record","fields":args}))?;
 Ok(Some((json!({"op":"get","value":guarded,"path":format!("/{}",esc(role))}),functions,entry,kind.into())))
}
/// Freeze one productive callable proposal from each applicable original
/// typed result role, independent of a particular new objective vocabulary.
/// The grammar already supports composing a result with further operations.
pub(super) fn proposals(q:&Value,corpus:&Value,mapping:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 let protected=super::mapping_tables(mapping,true).into_iter().flat_map(super::witness_pins).collect::<BTreeSet<_>>();
 let mut out=vec![];let mut bytes=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;
 for(name,cap)in q["skills"].as_object().into_iter().flatten(){stop(c)?;if !inverse_lift::complete_forward_qualified(cap){continue;}
  let Some([stage])=cap["body"]["stages"].as_array().map(Vec::as_slice)else{continue;};
  let source=format!("acquired-skill:{name}:{}:{}",cap["digest"],stage["id"]);let Some(original)=corpus.as_array().into_iter().flatten().find(|r|r["sourceRoot"]==source&&r["program"]==stage["program"])else{continue;};
  let lineage=strings(&original["sourceContentLineage"]);if lineage.is_empty()||!lineage.is_disjoint(&protected)||strings(&original["sourceLineage"]).is_empty(){continue;}
  if !stage["actualIndependentObservedInterfaceExpansion"].is_object(){continue;}
  native_skill::validate_capsule(cap)?;
  for(role,_)in stage["outputShape"]["fields"].as_object().into_iter().flatten(){stop(c)?;
   let b=json!({"schema":"asterion.control.open-source-qualified-native-callable/1","actualOriginalCapabilityId":name,"actualOriginalCapsuleDigest":cap["digest"],"actualOriginalStageProgramDigest":stage["programDigest"],"actualOriginalIndependentInterfaceDigest":stage["actualIndependentObservedInterfaceExpansion"]["digest"],"actualOriginalSourceRoot":source,"actualOriginalSourceDependencies":original["sourceLineage"],"actualOriginalSourceContentPins":lineage,"actualOriginalRequiredInputRoleShapes":stage["inputShape"],"actualOriginalResultRole":role,"actualOriginalResultShape":stage["outputShape"]["fields"][role],"actualOriginalProgramUsesNoExternalEffects":true,"actualNewInputExpressionsNotSelectedByHistoricalOutcomeValues":true,"actualNewWholeCarrierQualificationEstablished":false,"actualOriginalOwnerScopeUnchanged":true,"externalEffectsAuthorized":false});
   let id=sha(&b.to_string());let Some((body,functions,entry,kind))=(match template(stage,role,&id){Ok(x)=>x,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>continue})else{continue;};
   let production=json!({"id":format!("open-qualified-callable-{}",&id[..32]),"resultType":kind,"template":body,"requires":{},"sourceRoots":original["sourceLineage"].as_array().into_iter().flatten().cloned().chain(std::iter::once(json!(source))).collect::<Vec<_>>()});
   let row=json!({"body":b,"digest":id,"production":production,"actualExactOwnedCallableFunctions":functions,"actualExactOwnedEntryFunction":entry,"actualProductionDigest":sha(&production.to_string()),"historicalArgumentValuesRetained":false,"externalEffectsAuthorized":false});
   let extent=engineering::resident_bytes(&row)?.saturating_mul(3);if extent<=bytes{bytes-=extent;out.push(row);}
  }
 }
 Ok(json!(out))
}
pub(super) fn augment(grammar:&Value,rows:&Value)->R<Value>{
 let mut out=grammar.clone();let mut new=vec![];
 for row in rows.as_array().into_iter().flatten(){
  if row["digest"]!=sha(&row["body"].to_string())||row["actualProductionDigest"]!=sha(&row["production"].to_string()){return Err("E_INTEGRITY: open source callable original grammar changed".into());}
  for(k,v)in row["actualExactOwnedCallableFunctions"].as_object().into_iter().flatten(){if out["functions"].get(k).is_some_and(|x|x!=v){return Err("E_INTEGRITY: open source callable function identity collision".into());}out["functions"][k]=v.clone();}
  new.push(row["production"].clone());
 }
 if !new.is_empty(){let p=out["productions"].as_array_mut().ok_or("E_TYPE: open source executable grammar")?;new.append(p);*p=new;}Ok(out)
}
fn used(candidate:&Value)->BTreeSet<&str>{candidate["productionDerivation"].as_array().into_iter().flatten().filter_map(Value::as_str)
 .chain(candidate["actualFieldFitConstructionReceipts"].as_array().into_iter().flatten().filter(|r|r["actualOriginalFieldFitMatched"]==true).flat_map(|r|r["actualSourceProductionDerivation"].as_array().into_iter().flatten().filter_map(Value::as_str)))
 .chain(candidate["actualTransitionSourceCandidate"]["productionDerivation"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect()}
fn calls(program:&Value,c:&AtomicBool)->R<BTreeSet<String>>{
 // Only calls reachable from the actual source body count. Do not treat
 // unreferenced retained functions or constant JSON as acquired execution.
 fn scan(v:&Value,pending:&mut Vec<String>){if v["op"]=="const"{return;}if v["op"]=="call"{if let Some(n)=v["name"].as_str(){pending.push(n.into());}}
  match v{Value::Array(a)=>for x in a{scan(x,pending)},Value::Object(o)=>for(k,x)in o{if v["op"]!="match"||k!="pattern"{scan(x,pending)}},_=>{}}
 }
 let mut pending=vec![];scan(&program["body"],&mut pending);let mut reachable=BTreeSet::new();
 while let Some(n)=pending.pop(){stop(c)?;if reachable.insert(n.clone()){scan(&program["functions"][&n]["body"],&mut pending);}}Ok(reachable)
}
/// Freeze the selected exact source closures before any independent label.
/// Dynamic runtime observation is required, even if a lexical inspection
/// reports that the original entry is reachable.
pub(super) fn selected(q:&Value,rows:&Value,candidate:&Value,c:&AtomicBool)->R<Option<Value>>{
 let reachable=if rows.as_array().is_some_and(|a|!a.is_empty()){calls(&candidate["program"],c)?}else{BTreeSet::new()};let ids=used(candidate);let mut selected=vec![];let mut names=BTreeSet::new();
 for row in rows.as_array().into_iter().flatten(){stop(c)?;
  let name=row["actualExactOwnedEntryFunction"].as_str().ok_or("E_INTEGRITY: original native callable entry missing")?;
  let derived=row["production"]["id"].as_str().is_some_and(|i|ids.contains(i));let actual=reachable.contains(name);
  if !derived&&!actual{continue;}
  if !actual{return Ok(None);} // renamed/missing actual body not silently credited
  let b=&row["body"];let id=sha(&b.to_string());let cap=&q["skills"][b["actualOriginalCapabilityId"].as_str().ok_or("E_INTEGRITY: original native callable identity")?];
  native_skill::validate_capsule(cap)?;let [stage]=cap["body"]["stages"].as_array().ok_or("E_SCOPE: original callable unavailable")?.as_slice()else{return Ok(None);};
  let role=b["actualOriginalResultRole"].as_str().ok_or("E_INTEGRITY: original callable result role")?;
  let Some((template,func,entry,_))=template(stage,role,&id)?else{return Ok(None);};
  if row["digest"]!=id||cap["digest"]!=b["actualOriginalCapsuleDigest"]||stage["programDigest"]!=b["actualOriginalStageProgramDigest"]||stage["actualIndependentObservedInterfaceExpansion"]["digest"]!=b["actualOriginalIndependentInterfaceDigest"]||row["production"]["template"]!=template||row["actualExactOwnedCallableFunctions"]!=json!(func)||entry!=name||func.iter().any(|(n,f)|candidate["program"]["functions"].get(n)!=Some(f)){return Ok(None);}
  names.insert(name.to_owned());selected.push(json!({"actualOriginalOpenCallableIdentity":id,"actualOriginalCapabilityId":b["actualOriginalCapabilityId"],"actualOriginalCapsuleDigest":cap["digest"],"actualOriginalStageProgramDigest":stage["programDigest"],"actualOriginalHistoricalInputWitnessPins":native_skill::stage_observed_input_pins(stage)?,"actualOriginalSelectedFunction":name,"actualOriginalProductionId":row["production"]["id"],"actualOriginalSourceContentPins":b["actualOriginalSourceContentPins"],"actualOriginalSourceDependencies":b["actualOriginalSourceDependencies"],"actualOriginalResultRole":role}));
 }
 Ok(Some(seal(&json!({"actualFrozenCandidateProgramDigest":candidate["programDigest"],"actualSelectedOriginalCallables":selected,"actualObservedOwnedEntryFunctions":names,"actualIndependentOutcomeLabelsRead":false,"externalEffectsAuthorized":false}))))
}
pub(super) fn names(policy:&Value)->BTreeSet<String>{strings(&policy["body"]["actualObservedOwnedEntryFunctions"])}
/// Extract actual per-case digest counts directly from native continuation
/// receipts. Multiple invocations in one example do not become independent
/// sources. A no-op branch or repeatedly observed historical input cannot
/// masquerade as qualification of a new reusable call.
pub(super) fn observe(policy:&Value,fit_receipt:&Value,assessment:&Value,candidate:&Value)->R<Value>{
 let b=&policy["body"];let names=names(policy);if names.is_empty(){return Ok(Value::Null);}
 if policy["digest"]!=sha(&b.to_string())||b["actualFrozenCandidateProgramDigest"]!=candidate["programDigest"]||assessment["programDigest"]!=candidate["programDigest"]{return Err("E_INTEGRITY: exact native call observation candidate changed".into());}
 fn aggregate<'a>(rows:impl Iterator<Item=&'a Value>,names:&BTreeSet<String>)->Option<(BTreeMap<String,BTreeSet<String>>,BTreeMap<String,BTreeSet<String>>)>{
  let mut pins=BTreeMap::<String,BTreeSet<String>>::new();let mut sources=BTreeMap::<String,BTreeSet<String>>::new();
  for row in rows{
   let o=&row["actualOwnedCallArgumentObservation"];if o["actualCanonicalInputDigestDomain"]!="control.native-skill.stage-input"||o["actualCompleteExecutionObservation"]!=true||o["actualRawArgumentValuesRetained"]!=false{return None;}
   let observed=o["actualSelectedOwnedFunctionArgumentPins"].as_object()?;
   if observed.keys().cloned().collect::<BTreeSet<_>>()!=*names{return None;}
   let root=row["sourceRoot"].as_str()?;let case=row["observation"].as_str()?;
   for (name,values)in observed{let counts=values.as_object()?;if counts.iter().any(|(p,n)|p.len()!=64||!p.bytes().all(|b|b.is_ascii_hexdigit())||n.as_u64().is_none_or(|n|n==0)){return None;}
    if !counts.is_empty(){pins.entry(name.clone()).or_default().extend(counts.keys().cloned());sources.entry(name.clone()).or_default().insert(sha(&json!([root,case]).to_string()));}
   }
  }Some((pins,sources))
 }
 let fit_rows=fit_receipt["actualOwnedCallObservationRows"].as_array().filter(|a|fit_receipt["completeOriginalFitCount"].as_u64()==Some(a.len()as u64));
 let fit=if fit_receipt["state"]=="replayed"&&fit_receipt["wholeProgramContentSha256"]==sha(&candidate["program"].to_string()){fit_rows.and_then(|rows|aggregate(rows.iter(),&names))}else{None};
 let held_rows=assessment["results"].as_array().into_iter().flatten().map(|r|json!({"sourceRoot":r["sourceRoot"],"observation":r["observation"],"actualOwnedCallArgumentObservation":r["receipt"]["actualOwnedCallArgumentObservation"]})).collect::<Vec<_>>();
 let vm_program=asterion_store::operative::digest("control.continuation.program",&candidate["program"]).map_err(|e|e.to_string())?;
 let held=if assessment["state"]=="evaluated"&&assessment["receipt"]["casesCompleted"].as_u64()==Some(held_rows.len()as u64)&&assessment["results"].as_array().is_some_and(|r|r.iter().all(|r|r["receipt"]["sourceProgramDigest"]==vm_program)){aggregate(held_rows.iter(),&names)}else{None};let mut rows=vec![];
 for p in b["actualSelectedOriginalCallables"].as_array().into_iter().flatten(){let name=p["actualOriginalSelectedFunction"].as_str().unwrap_or("");let old=strings(&p["actualOriginalHistoricalInputWitnessPins"]);
  let f=fit.as_ref().and_then(|(p,_)|p.get(name));let h=held.as_ref().and_then(|(p,_)|p.get(name));let independent_case_count=held.as_ref().and_then(|(_,p)|p.get(name)).map_or(0,BTreeSet::len);
  let fit_case_count=fit.as_ref().and_then(|(_,p)|p.get(name)).map_or(0,BTreeSet::len);
  let fresh=f.zip(h).is_some_and(|(f,h)|f.len()>=2&&h.len()>=2&&h.is_disjoint(f)&&h.is_disjoint(&old))&&independent_case_count>=2&&fit_case_count>=2;
  rows.push(json!({"actualOriginalCallable":p,"actualObservedFitArgumentPins":f,"actualObservedFreshIndependentArgumentPins":h,"actualDistinctIndependentOriginalCasesWithCall":independent_case_count,"actualDistinctOriginalFitCasesWithCall":fit_case_count,"actualIndependentMappedInputsNovel":fresh,"actualStandaloneOperatorUniversalQualificationEstablished":false}));
 }
 let complete=!rows.is_empty()&&rows.iter().all(|r|r["actualIndependentMappedInputsNovel"]==true);
 Ok(seal(&json!({"actualFrozenCallablePolicyDigest":policy["digest"],"actualFrozenCandidateProgramDigest":candidate["programDigest"],"actualObservedCandidateIndependentOutcomeDigest":assessment["resultDigest"],"actualObservedOriginalCallInputs":rows,"actualAllSelectedCallablesHaveNovelIndependentMappedInputs":complete,"actualIndependentWholeProgramOutcomePassed":assessment["passed"],"actualNewComposedCarrierTransferEstablished":complete&&assessment["passed"]==true,"actualPriorReplacementAuthorized":false,"activationAuthorized":false,"externalEffectsAuthorized":false})))
}
