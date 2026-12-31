//! Reopen the actual frozen source bytes through native language parsers,
//! not through the original synthesized IR or an embedded metadata recipe.
//! Construction-source observations select a candidate entry; separately
//! authored outcomes are opened only after the actual source link is frozen.
use super::*;
use super::super::{repository,repository_autodiscovery};
fn lang(p:&str)->Option<&'static str>{Some(match p.rsplit('.').next()?{"py"=>"python","rs"=>"rust","go"=>"go","java"=>"java","kt"=>"kotlin","js"|"mjs"|"cjs"=>"javascript","ts"|"tsx"|"mts"|"cts"=>"typescript","c"|"h"=>"c","cpp"|"cc"|"cxx"|"hpp"=>"cpp",_=>return None})}
fn development_source(path:&str)->bool{!path.split('/').any(|p|matches!(p,"tests"|"test"|"fixtures"|"benchmarks"|"node_modules"|"target"))&&!path.rsplit('/').next().is_some_and(|p|p.starts_with("test_")||p.ends_with("_test.go")||p.contains(".test.")||p.contains(".spec.")||p.starts_with("acceptance")||p.starts_with("independent_")||p.ends_with("_laws.py"))}
fn bind(shape:&Value,input_shape:&Value)->Option<Option<String>>{let f=shape["fields"].as_object()?;if input_shape["kind"]=="record"&&input_shape["fields"].as_object().is_some_and(|a|a.keys().eq(f.keys())){return Some(None);}if f.len()==1{let(k,v)=f.iter().next()?;if v["kind"]==input_shape["kind"]{return Some(Some(k.clone()));}}None}
fn projected(input:&Value,key:&Option<String>)->Value{if let Some(k)=key{let mut o=serde_json::Map::new();o.insert(k.clone(),input.clone());Value::Object(o)}else{input.clone()}}
fn shape_match(a:&Value,b:&Value,_depth:usize)->bool{
 let mut stack=vec![(a,b)];
 while let Some((a,b))=stack.pop(){
  if a["kind"]!=b["kind"]{return false;}
  match a["kind"].as_str(){
   Some("record")=>{let(Some(left),Some(right))=(a["fields"].as_object(),b["fields"].as_object())else{return false;};if left.len()!=right.len(){return false;}for(k,v)in left{let Some(peer)=right.get(k)else{return false;};stack.push((v,peer));}},
   Some("array")=>stack.push((&a["items"],&b["items"])),
   Some("any")|None=>return false,_=>{}
  }
 }true
}
pub(super) fn assess(files:&[Value],target:&Value,input_shape:&Value,output_shape:&Value,fit:&[Example],held:&[Value],q:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20).min(b.memory_limit());
 let mut source=vec![];let mut extent=0u64;let mut source_units=0usize;let mut hashes=BTreeSet::new();let mut paths=BTreeSet::new();
 for row in files{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source reopening".into());}let path=row["path"].as_str().ok_or("E_INTEGRITY: generated package path absent")?;let text=row["source"].as_str().ok_or("E_INTEGRITY: generated source bytes absent")?;let hash=asterion_store::persistence::hash(text.as_bytes());if row["sha256"]!=hash||!paths.insert(path.to_owned()){return Err("E_INTEGRITY: generated source candidate changed before native reopening".into());}
  // A generated test, specification or non-code artifact cannot become
  // independent acceptance evidence merely because it was not reopened.
  hashes.insert(hash.clone());let Some(language)=lang(path)else{continue;};if !development_source(path){continue;}
  extent=extent.saturating_add(text.len()as u64);source_units+=1;
  let needed=extent.saturating_add((source_units as u64).saturating_mul(2048)).saturating_mul(6);
  if needed>memory/2{return Ok(json!({"state":"native-source-reopen-needs-renewed-resource-grant","actualSourceUnitCountInspected":source_units,"actualSourceBytesInspected":extent,"actualMinimumNativeMemoryBytes":needed.saturating_mul(2),"actualWholeSourceInventoryAdmitted":false,"actualOriginalIndependentBehaviorEstablished":false}));}
  source.push(json!({"path":path,"language":language,"source":text,"sha256":hash}));
 }
 if source.is_empty()||fit.len()<2{return Ok(json!({"state":"native-source-reopen-unresolved","actualReason":"exact source input and at least two original development observations required","actualOriginalIndependentBehaviorEstablished":false}));}
 let manifest=source.iter().map(|r|json!({"path":r["path"],"sha256":r["sha256"],"language":r["language"]})).collect::<Vec<_>>();let pin=digest("control.generated-source.semantic-reopen.manifest",&json!(manifest))?;
 let snapshot=json!({"repositoryId":format!("generated-semantic-reopen:{pin}"),"revision":pin,"files":source});let work=q["grant"]["maxSourceReopenWork"].as_u64().unwrap_or_else(||b.remaining_primitive()/4).min(b.remaining_primitive());
 if work==0||b.remaining_steps()==0{return Ok(json!({"state":"native-source-reopen-needs-renewed-source-index","actualWholeSourceInventoryAdmitted":true,"actualFrozenExecutableSourceManifest":manifest,"actualSourceManifestDigest":pin,"actualOriginalIndependentBehaviorEstablished":false}));}
 let mut index_request=json!({"snapshot":snapshot,"grant":{"memoryBytes":memory,"work":work}});
 if let Some(checkpoint)=q.get("nativeGeneratedSourceReopenIndexCheckpoint").filter(|v|!v.is_null()){index_request["checkpoint"]=checkpoint.clone();}
 let index=repository::index(&index_request,c)?;
 b.spend(1,index["progress"]["workThisGrant"].as_u64().unwrap_or(work).min(work).max(1))?;
 let mut report=json!({"schema":"asterion.control.actual-generated-source-language-semantic-assessment/1","state":"native-source-reopen-unresolved","actualTargetLanguage":target,"actualFrozenExecutableSourceManifest":manifest,"actualSourceManifestDigest":pin,"actualSourceIndexProgress":index["progress"],"actualSourceUnitBlockers":index["units"].as_array().into_iter().flatten().filter(|u|u["status"]!="indexed").map(|u|json!({"path":u["path"],"language":u["language"],"detail":u["detail"]})).collect::<Vec<_>>(),"actualOriginalIndependentBehaviorEstablished":false,"actualTargetHostCompilationEstablished":false,"actualExternalExecutionEstablished":false,"originalSynthesizedIRUsedAsReopenedProgram":false,"externalEffectsAuthorized":false});
 if index["state"]!="indexed"{report["state"]=json!("native-source-reopen-needs-renewed-source-index");
  if let Some(cursor)=index.get("checkpoint").filter(|v|!v.is_null()){if super::super::resident_bytes(cursor)?.saturating_mul(2)<=memory/8{report["actualSourceIndexContinuation"]=cursor.clone();}}
  return Ok(report);}
 repository::validate_completed_index(&snapshot,&index,c)?;let mut candidates=vec![];let mut inventory_extent=0u64;let mut blockers=vec![];let mut blocker_extent=0u64;let mut blocker_count=0usize;
 let mut note_blocker=|row:Value|->Result<(),String>{blocker_count=blocker_count.saturating_add(1);let charge=super::super::resident_bytes(&row)?.saturating_mul(2);if blocker_extent.saturating_add(charge)<=memory/16{blocker_extent+=charge;blockers.push(row);}Ok(())};
 for unit in index["units"].as_array().into_iter().flatten(){let(rows,_)=repository_autodiscovery::unit_candidates(unit);for symbol in unit["file"]["symbols"].as_array().into_iter().flatten().filter(|v|v["kind"]=="function"&&v["has_body"]==true){if !rows.iter().any(|r|r["sourceDeclaration"]==symbol["id"]){note_blocker(json!({"path":unit["path"],"language":unit["language"],"actualOriginalCallable":symbol["name"],"originalSourceSpan":[symbol["byte_start"],symbol["byte_end"]],"missingSemanticConstruct":"native typed callable declaration not currently admitted","actualLanguageSpecificBlocker":symbol["actualGoSemanticBlocker"]}))?;}}
  for row in rows{let entry=&row["entry"];let declared=&row["declaredValueSignature"];let Some(binding)=bind(&declared["inputProjection"]["shape"],input_shape)else{continue;};if !shape_match(&declared["returnProjection"]["shape"],output_shape,0){continue;}let priority=usize::from(!matches!(entry["symbol"].as_str(),Some("solve"|"run"|"Solve"|"Run"|"source_program")));inventory_extent=inventory_extent.saturating_add(super::super::resident_bytes(&row)?.saturating_mul(2));if inventory_extent>memory/4{report["state"]=json!("native-source-reopen-needs-renewed-source-qualification");report["actualSourceEntryDeferredReason"]=json!("native callable inventory requires renewed physical memory");return Ok(report);}candidates.push((priority,row,binding));}
 }
 candidates.sort_by_key(|(priority,r,_)|(*priority,r["entry"]["path"].to_string(),r["entry"]["symbol"].to_string()));
 let candidate_count=candidates.len();let mut examined=0usize;let mut assessed=vec![];let mut viable=BTreeMap::<(String,Option<String>),(source_port_inventory::Port,Option<String>)>::new();let mut evaluated=BTreeMap::<(String,Option<String>),(bool,String)>::new();let mut deferred=None::<String>;let mut evidence_extent=0u64;
 for (_,row,binding)in candidates{if c.load(Ordering::Acquire){return Err("E_CANCELLED: generated source entry reopening".into());}
  if b.remaining_steps()==0||b.remaining_primitive()==0{deferred=Some("original source entry alternatives require renewed work".into());break;}
  let e=&row["entry"];let d=source_port_inventory::Declaration{name:format!("{}::{}",e["path"],e["symbol"]),language:e["language"].as_str().unwrap_or("").into(),entry:e.clone(),indexed:row.clone()};
  let port=match source_port_inventory::link(&snapshot,&d,&q["grant"],b,c){Ok(p)=>p,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)if e.starts_with("E_RESOURCE")=>{deferred=Some(e);break;},Err(e)=>{note_blocker(json!({"entry":d.entry,"sourceSpan":row["sourceSpan"],"actualNativeSourceLoweringBlocker":e}))?;examined+=1;continue;}};
  let key=(port.program_digest.clone(),binding.clone());
  if let Some((agrees,replay_pin))=evaluated.get(&key){
   let actual=json!({"entry":d.entry,"actualSourceProgramDigest":port.program_digest,"actualSourceClosure":port.actual_source_binding,"actualEquivalentOriginalDevelopmentReplayDigest":replay_pin,"matchedOriginalDevelopment":agrees,"actualSameComputationalProgramAndPublicBinding":true});
   let cost=super::super::resident_bytes(&actual)?.saturating_mul(2);if evidence_extent.saturating_add(cost)>memory/8{deferred=Some("native source entry evidence exceeds available memory".into());break;}evidence_extent+=cost;assessed.push(actual);examined+=1;continue;
  }
  let projection=&port.signature["inputProjection"];let mut replays=vec![];let mut agrees=true;let mut complete=true;
  for row in fit{let actual_input=projected(&row.input,&binding);if !source_projection::matches(projection,&actual_input)?{agrees=false;break;}let actual=match b.run(&port.program,&actual_input,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)if e.starts_with("E_RESOURCE")=>{deferred=Some(e);complete=false;break;},Err(e)=>{agrees=false;replays.push(json!({"sourceInput":actual_input,"actualSourceExecutionBlocker":e}));break;}};let matched=actual["output"]==row.output;agrees&=matched;replays.push(json!({"originalInput":row.input,"actualSourceInput":actual_input,"actualNativeSourceOutput":actual["output"],"matchedOriginalDevelopment":matched,"actualNativeReceipt":actual["receipt"]}));if !matched{break;}if super::super::serialized_resident_bytes(&replays)?.saturating_mul(2).saturating_add(evidence_extent)>memory/8{deferred=Some("native source development replay evidence exceeds current memory".into());complete=false;break;}}
  let replay_pin=digest("control.native-source-reopen.development",&json!(replays))?;let qualified=complete&&agrees&&replays.len()==fit.len();
  let actual=json!({"entry":d.entry,"actualSourceProgramDigest":port.program_digest,"actualSourceClosure":port.actual_source_binding,"developmentReplays":replays,"actualDevelopmentReplayDigest":replay_pin,"matchedOriginalDevelopment":qualified,"actualEveryDevelopmentObservationReopened":qualified});
  let cost=super::super::resident_bytes(&actual)?.saturating_mul(2).saturating_add(if qualified{super::super::resident_bytes(&port.program)?.saturating_mul(2)}else{0});if evidence_extent.saturating_add(cost)>memory/8{deferred=Some("native source entry evidence exceeds available memory".into());break;}evidence_extent+=cost;assessed.push(actual);
  if !complete{break;}
  examined+=1;evaluated.insert(key.clone(),(qualified,replay_pin));if qualified{viable.insert(key,(port,binding));}
 }
 drop(note_blocker);
 report["actualUnsupportedSourceConstructs"]=json!(blockers);report["actualUnsupportedSourceConstructCount"]=json!(blocker_count);report["actualSourceEntryDevelopmentAssessment"]=json!(assessed);report["actualSourceEntryAlternatives"]=json!(viable.len());report["actualSourceEntryCandidates"]=json!(candidate_count);report["actualAllSourceEntryCandidatesExamined"]=json!(examined==candidate_count&&deferred.is_none());report["actualUnexaminedSourceEntryCandidateCount"]=json!(candidate_count.saturating_sub(examined));
 if let Some(reason)=deferred{report["state"]=json!("native-source-reopen-needs-renewed-source-qualification");report["actualSourceEntryDeferredReason"]=json!(reason);return Ok(report);}
 if viable.len()!=1{report["actualSourceEntryUnresolved"]=json!(if viable.is_empty(){"No source-language-native callable closure with the original interface and behavior could be reopened."}else{"Multiple computationally distinct source callable closures satisfy original development behavior; no semantic entry chosen."});return Ok(report);}
 let(_, (port,binding))=viable.into_iter().next().unwrap();let frozen=digest("control.native-source-reopen.frozen",&json!({"sourceManifestDigest":pin,"entry":port.declaration.entry,"programDigest":port.program_digest,"sourceScope":port.actual_source_binding,"actualPublicArgumentBinding":binding}))?;report["actualFrozenReopenedSourceProgramDigest"]=json!(port.program_digest);report["actualFrozenReopenedSourceProgram"]=port.program.clone();report["actualFrozenReopenedSourceEvidenceDigest"]=json!(frozen);report["actualFrozenSourceEntry"]=port.declaration.entry.clone();
 // The selected source closure is now frozen; only now open the separately
 // authored expected outcomes. Repeated inputs are executed once and
 // conflicting independent expectations are never silently dropped.
 let fit_keys=fit.iter().map(|r|r.input.to_string()).collect::<BTreeSet<_>>();let mut actuals=BTreeMap::<String,(Value,Value)>::new();let mut expected_by_input=BTreeMap::<String,&Value>::new();let mut all=true;let mut rows=vec![];let mut invalid=0usize;let mut conflicting=0usize;let mut deferred=0usize;let mut independent_extent=0u64;
 for(i,r)in held.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original independent source reopening".into());}let input=&r["input"];let key=input.to_string();let Some(expected)=r.get("expected")else{invalid+=1;continue;};if fit_keys.contains(&key)||!r["sourceSha256"].as_str().is_some_and(|p|p.len()==64&&p.bytes().all(|v|v.is_ascii_hexdigit())&&!hashes.contains(p)){invalid+=1;continue;}
  if let Some(old)=expected_by_input.get(&key){if *old!=expected{conflicting+=1;continue;}}else{expected_by_input.insert(key.clone(),expected);}
  if !actuals.contains_key(&key){let source_input=projected(input,&binding);let actual=match b.run(&port.program,&source_input,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)if e.starts_with("E_RESOURCE")=>{deferred=held.len()-i;report["actualIndependentReopenDeferredReason"]=json!(e);break;},Err(e)=>{all=false;let row=json!({"actualIndependentInput":input,"independentOriginalSourceSha256":r["sourceSha256"],"actualNativeSourceExecutionFailure":e,"matched":false});rows.push(row);continue;}};
   let charge=super::super::resident_bytes(&actual)?.saturating_mul(4);if independent_extent.saturating_add(charge)>memory/8{deferred=held.len()-i;report["actualIndependentReopenDeferredReason"]=json!("original independent source evidence requires renewed physical memory");break;}independent_extent+=charge;actuals.insert(key.clone(),(actual["output"].clone(),actual["receipt"].clone()));
  }
  let(output,receipt)=&actuals[&key];let matched=output==expected;all&=matched;
  let row=json!({"actualIndependentInput":input,"actualIndependentlyAuthoredExpectedOutput":expected,"actualReopenedSourceOutput":output,"matched":matched,"actualSourceNativeReceipt":receipt,"independentOriginalSourceSha256":r["sourceSha256"]});
  let charge=super::super::resident_bytes(&row)?.saturating_mul(2);if independent_extent.saturating_add(charge)>memory/8{deferred=held.len()-i;report["actualIndependentReopenDeferredReason"]=json!("original independent source evidence requires renewed physical memory");break;}independent_extent+=charge;rows.push(row);
 }
 let fully_evaluated=deferred==0&&invalid==0&&conflicting==0&&rows.len()==held.len();
 report["actualIndependentReopenedSourceAssessment"]=json!(rows);report["actualOriginalIndependentBehaviorEstablished"]=json!(all&&fully_evaluated&&actuals.len()>=2);report["actualAllSuppliedIndependentObservationsReopened"]=json!(fully_evaluated);report["actualIndependentDistinctExecutedInputs"]=json!(actuals.len());report["actualInvalidOrOverlappingIndependentObservations"]=json!(invalid);report["actualConflictingIndependentObservations"]=json!(conflicting);report["actualDeferredIndependentObservations"]=json!(deferred);
 report["state"]=json!(if !all{"native-frozen-reopened-source-contradicted"}else if fully_evaluated&&actuals.len()>=2{"native-source-language-semantics-independently-observed"}else if deferred>0{"native-source-reopen-needs-renewed-source-qualification"}else{"native-source-language-development-execution-established"});Ok(report)
}
