//! One source-bound portfolio of independently admitted original readings.
//! Later corrections re-evaluate these exact query scopes at their original
//! requested time; the new statement is not substituted as their source.
//! A changed knowledge revision invalidates proof cursors, not the original
//! meanings. A partial search never makes an interpretation false.
use super::*;
const FIELD:&str="actualCurrentQualifiedMeaningPortfolios";
const SCHEMA:&str="asterion.control.original-qualified-meaning-portfolio/1";
fn hash(text:&str)->String{asterion_store::persistence::hash(text.as_bytes())}
fn seal(domain:&str,body:&Value)->Result<Value,String>{Ok(json!({"body":body,"digest":digest(domain,body)?}))}
fn verified<'a>(domain:&str,v:&'a Value)->Option<&'a Value>{let body=&v["body"];(v["digest"].as_str()==digest(domain,body).ok().as_deref()).then_some(body)}
fn witness_digest(row:&Value)->Result<String,String>{digest("control.original-complete-meaning-reading-witness",&json!([row["meaning"],row["interpretation"],row["equivalentOriginalMeaningReadings"]]))}
pub(super) fn canonical_scope(s:&Interaction,row:&Value,atoms:&[Atom],excluded:Option<&Value>)->Result<Value,String>{
 let body=json!({"actualOriginalSource":s.source,"actualOriginalSourceTextSha256":hash(&s.text),"actualOriginalSourceOriginOffset":s.source_text_origin_offset,"actualOriginalSourceTime":s.time,"actualOriginalProjectIdentity":super::super::meaning_context::project_identity(s),"actualOriginalCompleteMeaningDigest":digest("control.acquired-choice-meaning",&row["meaning"])?,"actualOriginalIndependentReadingWitnessDigest":witness_digest(row)?,"act":row["meaning"]["act"],"atoms":atoms,"excludedBinding":excluded,"actualNativeCanonicalSourceQueryVerified":true,"externalEffectsAuthorized":false});
 seal("control.original-qualified-canonical-query-scope",&body)
}
pub(super) fn remember_current(s:&mut Interaction,readings:&[Value],common:&Value,all_complete:bool,language:&str,memory:u64,c:&AtomicBool)->Result<(),String>{
 // Durable historical discourse only. Live Elysium uses its same-lease
 // original meaning graph with no new durable portfolio or learning.
 if !registered_utterance(&s.source)||readings.is_empty(){return Ok(());}
 let mut source_roots=BTreeSet::from([s.source.clone()]);let mut original=vec![];let mut proof=vec![];let mut proof_roots=BTreeSet::new();
 for row in readings{
  answer_invariance::original_roots(&row["interpretation"],&mut source_roots,memory/4,c)?;
  answer_invariance::original_roots(&row["equivalentOriginalMeaningReadings"],&mut source_roots,memory/4,c)?;
  source_roots.extend(row["interpretation"]["evidence"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
  for original in row["equivalentOriginalMeaningReadings"].as_array().into_iter().flatten(){source_roots.extend(original["originalReading"]["evidence"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
  answer_invariance::original_roots(&row["actualIndependentProof"],&mut proof_roots,memory/4,c)?;
  let source=json!({"meaning":row["meaning"],"meaningDigest":row["meaningDigest"],"interpretation":row["interpretation"],"equivalentOriginalMeaningReadings":row["equivalentOriginalMeaningReadings"],"actualCanonicalOriginalQuery":row["actualCanonicalOriginalQuery"]});original.push(source);
  proof.push(json!({"actualIndependentProof":row["actualIndependentProof"],"actualOriginalProofContinuation":row["actualOriginalProofContinuation"],"actualOriginalProofBlocker":row["actualOriginalProofBlocker"],"proofIncomplete":row["proofIncomplete"],"actualProofRoute":"native-reasonstate"}));
 }
 let body=json!({"schema":SCHEMA,"actualOriginalSource":s.source,"actualOriginalSourceText":s.text,"actualOriginalSourceTextSha256":hash(&s.text),"actualOriginalSourceOriginOffset":s.source_text_origin_offset,"actualOriginalSourceTime":s.time,"actualOriginalSourceLanguage":language,"actualOriginalProjectIdentity":super::super::meaning_context::project_identity(s),"actualOriginalReadings":original,"sourceRoots":source_roots,"actualAllOriginallyIndependentlyAdmittedReadingsPreserved":true,"intendedMeaningEstablished":false,"externalEffectsAuthorized":false});
 let portfolio=seal("control.original-qualified-meaning-portfolio",&body)?;let evaluation=seal("control.original-qualified-meaning-proof-state",&json!({"actualPortfolioDigest":portfolio["digest"],"actualKnowledgeRevision":s.knowledge.revision,"actualOriginalTime":s.time,"actualProofContextPin":dialogue::retained_original_query_proof_context_pin(s)?,"branches":proof,"commonVerifiedResult":common,"allNativeQueriesCompleted":all_complete,"sourceRoots":proof_roots,"actualWorldFactsNotAsserted":true}))?;
 let record=json!({"portfolio":portfolio,"evaluation":evaluation});let extent=crate::cognition::workspace::serialized_extent(&record)?.saturating_mul(8);if extent>memory/4{return Ok(());}
 let current=s.discourse[FIELD].as_array().into_iter().flatten().filter(|v|same_owner_source(s,&v["portfolio"])).cloned().collect::<Vec<_>>();let mut current=current;
 current.retain(|v|v["portfolio"]["digest"]!=record["portfolio"]["digest"]);current.push(record);
 if crate::cognition::workspace::serialized_extent(&current)?.saturating_mul(8)<=memory/4{s.discourse[FIELD]=json!(current);}Ok(())
}
fn same_owner_source(s:&Interaction,portfolio:&Value)->bool{
 let Some(body)=verified("control.original-qualified-meaning-portfolio",portfolio)else{return false;};
 body["schema"]==SCHEMA&&body["actualOriginalSource"]==s.source&&body["actualOriginalProjectIdentity"]==json!(super::super::meaning_context::project_identity(s))
}
fn current_source(s:&Interaction,portfolio:&Value)->bool{
 if !same_owner_source(s,portfolio){return false;}let body=&portfolio["body"];
 let Some(original)=body["actualOriginalSourceText"].as_str()else{return false;};let Some(a)=body["actualOriginalSourceOriginOffset"].as_u64().and_then(|v|v.checked_sub(s.source_text_origin_offset)).and_then(|v|usize::try_from(v).ok())else{return false;};
 // A compound child has its own exact original source-local interval and
 // requested time. The later full-turn observer may consume it only if
 // that exact original text is present at the pinned absolute interval.
 a.checked_add(original.len()).and_then(|b|s.text.get(a..b))==Some(original)&&body["actualOriginalSourceTextSha256"]==hash(original)
}
pub(super) fn take_current(s:&mut Interaction)->Vec<Value>{
 let (rows,pending):(Vec<_>,Vec<_>)=s.discourse[FIELD].as_array().into_iter().flatten().filter(|v|same_owner_source(s,&v["portfolio"])).cloned().partition(|v|current_source(s,&v["portfolio"]));
 if let Some(record)=s.discourse.as_object_mut(){if pending.is_empty(){record.remove(FIELD);}else{record.insert(FIELD.into(),json!(pending));}}rows
}
fn portfolio_scope(s:&Interaction,portfolio:&Value)->Result<Option<(Vec<Value>,BTreeSet<String>,query::Projection,Option<i64>)>,String>{
 let Some(body)=verified("control.original-qualified-meaning-portfolio",portfolio)else{return Ok(None);};
 let Some(source)=body["actualOriginalSource"].as_str().filter(|v|registered_utterance(v))else{return Ok(None);};let Some(text)=body["actualOriginalSourceText"].as_str()else{return Ok(None);};
 if body["schema"]!=SCHEMA||body["actualOriginalProjectIdentity"]!=json!(super::super::meaning_context::project_identity(s))||body["actualOriginalSourceTextSha256"]!=hash(text)||body["actualAllOriginallyIndependentlyAdmittedReadingsPreserved"]!=true||body["externalEffectsAuthorized"]!=false{return Ok(None);}
 let time=decode::<Option<i64>>(&body["actualOriginalSourceTime"],"exact retained original query time")?;let Some(rows)=body["actualOriginalReadings"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};
 let Some((_,vars,projection))=answer_invariance::candidate(&rows[0]["meaning"])else{return Ok(None);};
 for row in rows{
  let Some((atoms,actual_vars,p))=answer_invariance::candidate(&row["meaning"])else{return Ok(None);};let Some(scope)=verified("control.original-qualified-canonical-query-scope",&row["actualCanonicalOriginalQuery"])else{return Ok(None);};
  if actual_vars!=vars||p!=projection||scope["actualOriginalSource"]!=source||scope["actualOriginalSourceTextSha256"]!=body["actualOriginalSourceTextSha256"]||scope["actualOriginalSourceOriginOffset"]!=body["actualOriginalSourceOriginOffset"]||scope["actualOriginalSourceTime"]!=json!(time)||scope["actualOriginalProjectIdentity"]!=body["actualOriginalProjectIdentity"]||scope["actualOriginalCompleteMeaningDigest"]!=digest("control.acquired-choice-meaning",&row["meaning"])?||scope["actualOriginalIndependentReadingWitnessDigest"]!=witness_digest(row)?||scope["act"]!=row["meaning"]["act"]||scope["atoms"]!=json!(atoms)||scope["excludedBinding"]!=row["meaning"]["excludedBinding"]||scope["actualNativeCanonicalSourceQueryVerified"]!=true||scope["externalEffectsAuthorized"]!=false{return Ok(None);}
 }
 let source_roots=body["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();if !source_roots.contains(source)||source_roots.iter().any(|root|root.starts_with("transient:")){return Ok(None);}
 Ok(Some((rows.clone(),vars,projection,time)))
}
/// Only independently replayed canonical original query targets are
/// allowed to request relevant mutable reasoning closure. Original
/// portfolio interpretations and historical requested time stay intact.
pub(super) fn required_demand(s:&Interaction,portfolio:&Value)->Result<(Vec<Atom>,bool),String>{
 let Some((rows,_,_,_))=portfolio_scope(s,portfolio)?else{return Ok((vec![],false));};let mut out=BTreeMap::<String,Atom>::new();let mut contextual=false;
 for row in rows{let queries=decode::<Vec<Atom>>(&row["actualCanonicalOriginalQuery"]["body"]["atoms"],"retained original qualified query demand")?;if dialogue::retained_original_query_context_relevant(s,&queries){contextual=true;continue;}for a in queries{out.entry(a.key()).or_insert(a);}}
 Ok((out.into_values().collect(),contextual))
}
/// Reopen an exact historical source in the existing read-only isolated
/// query evaluator without cloning all native working memory. Restore
/// every ordinary current source field even on cancellation/resource error.
fn historical_context_query(s:&mut Interaction,body:&Value,meaning:&Value,queries:&[Atom],act:&str,excluded:Option<&Value>,time:Option<i64>,checkpoint:Option<&Value>,grant:&Value,expected_rule_scope:&str,c:&AtomicBool)->Result<Option<Value>,String>{
 let source=body["actualOriginalSource"].as_str().ok_or("E_INTEGRITY: retained original query source")?.to_owned();
 let text=body["actualOriginalSourceText"].as_str().ok_or("E_INTEGRITY: retained original query text")?.to_owned();
 let offset=body["actualOriginalSourceOriginOffset"].as_u64().ok_or("E_INTEGRITY: retained original query offset")?;
 let locale=body["actualOriginalSourceLanguage"].as_str().unwrap_or("en").to_owned();
 let old_source=std::mem::replace(&mut s.source,source);let old_text=std::mem::replace(&mut s.text,text);let old_offset=std::mem::replace(&mut s.source_text_origin_offset,offset);let old_time=std::mem::replace(&mut s.time,time);let old_locale=std::mem::replace(&mut s.language,locale);let old_meaning=std::mem::replace(&mut s.meaning,meaning.clone());let old_interpretations=std::mem::take(&mut s.interpretations);let old_pending=s.pending.take();
 let result=(||{if dialogue::retained_original_query_rule_scope_pin(s)?!=expected_rule_scope{return Ok(None);}dialogue::advance_retained_original_query_context(s,queries,act,excluded,checkpoint,grant,c)})();
 s.source=old_source;s.text=old_text;s.source_text_origin_offset=old_offset;s.time=old_time;s.language=old_locale;s.meaning=old_meaning;s.interpretations=old_interpretations;s.pending=old_pending;result
}
pub(super) fn advance(s:&mut Interaction,portfolio:&Value,previous:&Value,grant:&Value,work:u64,c:&AtomicBool)->Result<Option<(Value,u64)>,String>{
 if work==0{return Ok(None);}let Some((mut rows,vars,projection,time))=portfolio_scope(s,portfolio)?else{return Ok(None);};let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let context=dialogue::retained_original_query_proof_context_pin(s)?;let rule_scope=dialogue::retained_original_query_rule_scope_pin(s)?;
 for row in &mut rows{let queries=decode::<Vec<Atom>>(&row["actualCanonicalOriginalQuery"]["body"]["atoms"],"retained exact original source query")?;row["actualProofRoute"]=json!(if dialogue::retained_original_query_context_relevant(s,&queries){"isolated-original-source-role-and-rule-closure"}else{"native-reasonstate"});}
 let old=verified("control.original-qualified-meaning-proof-state",previous).filter(|v|v["actualPortfolioDigest"]==portfolio["digest"]&&v["actualKnowledgeRevision"]==s.knowledge.revision&&v["actualOriginalTime"]==json!(time)&&v["actualProofContextPin"]==context&&v["branches"].as_array().is_some_and(|p|p.len()==rows.len()));
 if let Some(old)=old{for (row,saved)in rows.iter_mut().zip(old["branches"].as_array().unwrap()){if row["actualProofRoute"]!=saved["actualProofRoute"]{continue;}for field in ["actualIndependentProof","actualOriginalProofContinuation","actualOriginalProofBlocker","proofIncomplete"]{row[field]=saved[field].clone();}}}
 let mut bytes=crate::cognition::workspace::serialized_extent(&rows)?.saturating_mul(8);if bytes>memory/4{return Ok(None);}let mut used=0u64;let mut pending=rows.iter().enumerate().filter(|(_,r)|r["actualIndependentProof"]["closureComplete"]!=true).map(|(i,_)|i).collect::<Vec<_>>();
 if pending.is_empty()&&old.is_some_and(|p|p["allNativeQueriesCompleted"]==true){return Ok(Some((previous.clone(),0)));}
 while !pending.is_empty()&&used<work&&!c.load(Ordering::Acquire){
  let before=used;let mut next=vec![];let count=pending.len();
  for (position,index) in pending.into_iter().enumerate(){
   if used>=work||c.load(Ordering::Acquire){next.push(index);continue;}let row=&mut rows[index];let scope=&row["actualCanonicalOriginalQuery"]["body"];
   let queries=decode::<Vec<Atom>>(&scope["atoms"],"retained exact original source query")?;let excluded=scope.get("excludedBinding").filter(|v|!v.is_null());let mut local=grant.clone();local["work"]=json!(((work-used)/(count-position)as u64).max(1));local["memoryBytes"]=json!(memory.saturating_sub(bytes));
   let contextual=row["actualProofRoute"]=="isolated-original-source-role-and-rule-closure";
   // Do not scan a partially derived global candidate index and later
   // treat its cursor as complete. Exact relevant demand closure, not
   // unrelated unfinished knowledge, is the ordinary branch barrier.
   if !contextual&&!s.knowledge.query_complete(&queries){row["actualOriginalProofBlocker"]=json!({"actualRelevantNativeDemandClosurePending":true});next.push(index);continue;}
   let checkpoint=row.get("actualOriginalProofContinuation").filter(|v|v.is_object());let prior=checkpoint.map(crate::cognition::workspace::serialized_extent).transpose()?.unwrap_or(0).saturating_mul(8);
   let reply=if contextual{historical_context_query(s,&portfolio["body"],&row["meaning"],&queries,scope["act"].as_str().ok_or("E_SCOPE: retained original query act")?,excluded,time,checkpoint,&local,&rule_scope,c)}else{query::execute(&s.knowledge,&queries,time,checkpoint,&local,projection,excluded,c).map(Some)};
   let reply=match reply{Ok(Some(v))=>v,Ok(None)=>{row["actualOriginalProofBlocker"]=json!({"actualOriginalContextualSourceClosureUnavailable":true});next.push(index);continue;},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{row["actualOriginalProofBlocker"]=json!({"detail":e,"actualOriginalProofDeferred":true});next.push(index);continue;},Err(e)=>return Err(e)};
   used=used.saturating_add(reply["progress"]["workThisGrant"].as_u64().unwrap_or(0));let complete=reply["complete"]==true&&reply["answer"]["closureComplete"]==true;
   if complete&&contextual{let source=&reply["answer"]["actualReadOnlyLocalSourceQueryProof"];let input=&source["actualOriginalNativeQueryScope"];if input["atoms"]!=json!(queries)||input["act"]!=scope["act"]||input["excludedBinding"]!=scope["excludedBinding"]||source["actualHypotheticalOnly"]!=false||source["actualFactualSourceProjectionOnly"]!=true||source["actualOriginalAssumptions"].as_array().is_none_or(|v|!v.is_empty())||reply["actualOriginalNativeQueryScopePreserved"]!=true||reply["actualOriginalFactualKnowledgeRevisionUnchanged"]!=s.knowledge.revision||reply["worldFactsAsserted"]!=false{return Err("E_INTEGRITY: original retained independent contextual query closure".into());}}
   let payload=if complete{&reply["answer"]}else{&reply["checkpoint"]};let extent=crate::cognition::workspace::serialized_extent(payload)?.saturating_mul(8);if bytes.saturating_sub(prior).saturating_add(extent)>memory/4{next.push(index);continue;}bytes=bytes.saturating_sub(prior).saturating_add(extent);
   row["actualIndependentProof"]=if complete{payload.clone()}else{Value::Null};row["actualOriginalProofContinuation"]=if complete{Value::Null}else{payload.clone()};row["actualOriginalProofBlocker"]=reply["blocker"].clone();row["proofIncomplete"]=json!(!complete);if !complete{next.push(index);}
  }
  pending=next;if used==before{break;}
 }
 for i in pending{rows[i]["proofIncomplete"]=json!(true);}
 let (common,complete)=answer_invariance::common_result(&rows,&vars,projection);let mut roots=BTreeSet::new();for row in &rows{answer_invariance::original_roots(&row["actualIndependentProof"],&mut roots,memory/4,c)?;}
 let branches=rows.iter().map(|r|json!({"actualIndependentProof":r["actualIndependentProof"],"actualOriginalProofContinuation":r["actualOriginalProofContinuation"],"actualOriginalProofBlocker":r["actualOriginalProofBlocker"],"proofIncomplete":r["proofIncomplete"],"actualProofRoute":r["actualProofRoute"]})).collect::<Vec<_>>();
 let state=seal("control.original-qualified-meaning-proof-state",&json!({"actualPortfolioDigest":portfolio["digest"],"actualKnowledgeRevision":s.knowledge.revision,"actualOriginalTime":time,"actualProofContextPin":context,"branches":branches,"commonVerifiedResult":common,"allNativeQueriesCompleted":complete,"sourceRoots":roots,"actualWorldFactsNotAsserted":true}))?;
 if crate::cognition::workspace::serialized_extent(&state)?.saturating_mul(8)>memory/4{return Ok(None);}Ok(Some((state,used)))
}
