//! Resumable source-claim acquisition for mixed research goals. Reuses
//! Control's native document-language interpreter and the same exact
//! attributed claim identities as ordinary conversation research comparison.
//! All source bytes come from existing actual crawler observations; no fetch,
//! external model, mutation or independent source-truth claim.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
use super::{field,pin};
use super::super::{engineering,language,semantic::{Fact,Epistemic}};
#[path="private_study_sources.rs"]mod private_study_sources;
#[path="original_scope_question.rs"]pub mod original_scope_question;
#[path="research_goal_evaluation.rs"]mod research_goal_evaluation;
#[path="research_source_proof.rs"]mod research_source_proof;
#[path="document_concept_induction.rs"]pub mod document_concept_induction;
#[path="research_source_synthesis.rs"]mod research_source_synthesis;
#[path="research_missing_evidence.rs"]mod research_missing_evidence;
#[path="incremental_public_research.rs"]pub mod incremental;
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native research source acquisition".into())}else{Ok(())}}
fn seal(v:Value)->Result<Value,String>{Ok(json!({"body":v,"digest":pin("control.hybrid-research.cursor",&v)?}))}
#[path="research_revision.rs"]pub mod revision;
fn source_rows(receipts:&[Value])->Result<(Vec<Value>,Vec<Value>),String>{source_rows_mode(receipts,false)}
fn source_rows_mode(receipts:&[Value],explicit_versions:bool)->Result<(Vec<Value>,Vec<Value>),String>{
 let mut sources=BTreeMap::<String,Value>::new();let mut failures=Vec::new();
 for wrapper in receipts{let r=wrapper.get("observation").unwrap_or(wrapper);let raw=field(r,"payloadJson")?;
  if r["schema"]!="asterion.control.integration-observation/1"||r["observedOnly"]!=true||r["externalEffectsAuthorized"]!=false||r["generalTruthEstablished"]!=false||!matches!(r["capability"].as_str(),Some("crawler.research"|"crawler.capture"|"crawler.scoped_capture"))||r["payloadSha256"]!=asterion_store::persistence::hash(raw.as_bytes()){
   return Err("E_EVIDENCE: exact actual crawler observation required".into());
  }
  let payload:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: captured source payload")?;if payload!=r["payload"]{return Err("E_INTEGRITY: original crawler payload changed".into());}
  let captures=if matches!(r["capability"].as_str(),Some("crawler.capture"|"crawler.scoped_capture")){vec![payload]}else{payload["sources"].as_array().cloned().ok_or("E_TYPE: actual crawler source list")?};
  for c in captures{if c["ok"]!=true{failures.push(json!({"url":c["original_url"],"sourceReceipt":r["payloadSha256"],"reason":c["reason"]}));continue;}
   let url=c["source_url"].as_str().or_else(||c["original_url"].as_str()).ok_or("E_EVIDENCE: original captured URL")?;
   let content=field(&c,"content_sha256")?;let text=field(&c,"text")?;
   if !url.starts_with("https://")||content.len()!=64||!content.bytes().all(|v|v.is_ascii_hexdigit())||text.trim().is_empty(){return Err("E_EVIDENCE: invalid original captured source identity".into());}
   let sha=asterion_store::persistence::hash(text.as_bytes());let source=format!("crawler-source:{}",pin("control.original-captured-source",&json!({"url":url,"content":content,"text":sha}))?);
   let row=json!({"url":url,"sourceRoot":source,"sourceRevision":content,"sourceSha256":sha,"sourceText":text,"receiptSha256":r["payloadSha256"],"citation":c["citation_id"]});
   if explicit_versions{
    // Distinct revisions of the same URL are independently addressed only
    // when the owner explicitly selected their settled source studies. An
    // identical captured original contributes once, not as false agreement;
    // its original receipt remains part of the complete selected ledger.
    let key=field(&row,"sourceRoot")?.to_owned();sources.entry(key).or_insert(row);
   }else if let Some(old)=sources.get(url){
    // Distinct reviewed requests can redirect within the approved origin
    // to the very same captured original. Keep its first receipt/citation
    // stable: the complete receipt ledger still retains every actual read.
    // Replacing that row would invalidate incremental proof leaves and
    // imply a second interpretation of identical original bytes.
    if old["sourceRoot"]!=row["sourceRoot"]||old["sourceRevision"]!=row["sourceRevision"]||old["sourceText"]!=row["sourceText"]{
        return Err("E_EVIDENCE: multiple different captures of one URL require explicit selection".into());
    }
   }else{sources.insert(url.to_owned(),row);}
  }
 }
 if sources.is_empty()||sources.len()>16{return Err("E_SCOPE: native research source extent".into());}
 Ok((sources.into_values().collect(),failures))
}
/// Only an owner-reviewed local v2 study can have no public observations.
/// Public standalone research keeps its original nonempty source requirement.
fn private_public_rows(q:&Value,receipts:&[Value])->Result<(Vec<Value>,Vec<Value>),String>{
 if q["localStudy"]["schema"]=="asterion.control.project-local-evidence-study/2"{
  if receipts.is_empty(){return Ok((Vec::new(),Vec::new()));}
  return source_rows_mode(receipts,true);
 }
 source_rows(receipts)
}
fn valid_source(row:&Value)->Result<(),String>{if row["sourceKind"]=="reviewed-project-original"{return private_study_sources::valid_source(row);}let text=field(row,"sourceText")?;let url=field(row,"url")?;let content=field(row,"sourceRevision")?;let sha=asterion_store::persistence::hash(text.as_bytes());if row["sourceSha256"]!=sha||row["sourceRoot"]!=format!("crawler-source:{}",pin("control.original-captured-source",&json!({"url":url,"content":content,"text":sha}))?){return Err("E_INTEGRITY: retained original research source changed".into());}Ok(())}
#[path="research_source_language.rs"] mod source_language;
fn finish(v:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let claims=v["claims"].as_array().ok_or("E_TYPE: actual source claims")?;let mut pairs=BTreeMap::<String,Vec<Value>>::new();
 for claim in claims{stop(cancel)?;let atom=&claim["atom"];let key=pin("control.research.claim-identity",&json!({"predicate":atom["predicate"],"arguments":atom["arguments"]}))?;pairs.entry(key).or_default().push(claim.clone());}
 let mut agreements=Vec::new();let mut conflicts=Vec::new();let mut evidence_cohorts=Vec::new();let original_contents=v["sources"].as_array().into_iter().flatten().filter_map(|row|Some((row["sourceRoot"].as_str()?,row["sourceSha256"].as_str()?))).collect::<BTreeMap<_,_>>();for rows in pairs.into_values(){
  let positive=rows.iter().filter(|r|r["atom"]["negative"]==false).cloned().collect::<Vec<_>>();let negative=rows.iter().filter(|r|r["atom"]["negative"]==true).cloned().collect::<Vec<_>>();
  for group in [&positive,&negative]{if group.iter().filter_map(|r|r["sourceRoot"].as_str()).collect::<BTreeSet<_>>().len()>=2{agreements.push(json!({"atom":group[0]["atom"],"witnesses":group}));}}
  // Distinct capture roots and URLs are transport identities, not
  // independent original documents. Organize exact source bytes once for
  // the actual proposition, retaining both polarities and source contexts.
  let mut by_content=BTreeMap::<String,(BTreeSet<String>,Vec<Value>,Vec<Value>)>::new();for row in &rows{let root=field(row,"sourceRoot")?;let sha=original_contents.get(root).ok_or("E_SCOPE: original research content source missing")?;let body=by_content.entry((*sha).to_owned()).or_default();body.0.insert(root.to_owned());let w=json!({"sourceRoot":root,"factId":row["factId"],"sourceSpan":row["sourceSpan"],"sourceReceiptSha256":row["sourceReceiptSha256"]});if row["atom"]["negative"]==true{body.2.push(w);}else{body.1.push(w);}}
  let positives=by_content.iter().filter(|(_,r)|!r.1.is_empty()).map(|(sha,_)|sha).collect::<BTreeSet<_>>();let negatives=by_content.iter().filter(|(_,r)|!r.2.is_empty()).map(|(sha,_)|sha).collect::<BTreeSet<_>>();let aliases=by_content.values().any(|(roots,_,_)|roots.len()>1);if aliases||positives.len()>1||negatives.len()>1||!positives.is_empty()&&!negatives.is_empty(){evidence_cohorts.push(json!({"signature":{"predicate":rows[0]["atom"]["predicate"],"arguments":rows[0]["atom"]["arguments"]},"actualDistinctOriginalAffirmingContentCount":positives.len(),"actualDistinctOriginalOpposingContentCount":negatives.len(),"actualSameContentAlternatingPolarity":!positives.is_disjoint(&negatives),"actualContentDistinctOppositionPresent":positives.iter().any(|a|negatives.iter().any(|b|a!=b)),"actualRepeatedContentAliasesNotIndependent":aliases,"actualOriginalContentEvidenceCohorts":by_content.into_iter().map(|(pin,(roots,pos,neg))|json!({"sourceSha256":pin,"sourceRoots":roots,"affirmingWitnesses":pos,"opposingWitnesses":neg})).collect::<Vec<_>>(),"documentAuthorshipOrRealWorldContextIndependenceEstablished":false}));}
  if positive.iter().any(|a|negative.iter().any(|b|a["sourceRoot"]!=b["sourceRoot"])){conflicts.push(json!({"atom":positive[0]["atom"],"affirmedBy":positive,"deniedBy":negative}));}
 }
 let mut sources=v["sources"].as_array().unwrap().clone();for source in &mut sources{source.as_object_mut().unwrap().remove("sourceText");}
 let mut result=json!({"schema":"asterion.control.hybrid-research-comparison/1","state":"completed","sourceRows":sources,"sourceReceiptDigests":v["receiptDigests"],"claims":claims,"coverage":v["coverage"],"failures":v["failures"],"agreements":agreements,"oppositions":conflicts,"actualDirectOriginalContentEvidenceCohorts":evidence_cohorts,"actualSourceWork":v["totalWork"],"sameNativeDocumentInterpreter":true,"sourceTruthIndependentlyEstablished":false,"additionalFetchAuthorized":false,"externalEffectsAuthorized":false});
 if let Some(objective)=v["originalObjective"].as_str().filter(|v|!v.trim().is_empty()){result["originalObjective"]=json!(objective);result["objectiveEvaluation"]=research_goal_evaluation::evaluate(objective,claims,v["coverage"].as_array().ok_or("E_TYPE: actual coverage")?,v["failures"].as_array().ok_or("E_TYPE: actual failed sources")?)?;}
 if !v["privateStudy"].is_null(){result["privateStudy"]=v["privateStudy"].clone();if v["proofLeaves"].is_array(){result["originalQuestionLeaves"]=v["proofLeaves"].clone();result["originalQuestionModelRevision"]=v["originalQuestionModelRevision"].clone();result["originalQuestionLanguage"]=v["language"].clone();}result["visibility"]=json!("project-private");result["publicationAuthorized"]=json!(false);}
 if !v["documentExplanationStudy"].is_null(){result["actualGeneralizedDocumentExplanationStudy"]=v["documentExplanationStudy"].clone();}
 if !v["crossSourceProof"].is_null(){result["crossSourceProof"]=v["crossSourceProof"].clone();if v["originalObjective"].is_string(){result["crossSourceSynthesis"]=research_source_synthesis::reconcile(v["originalObjective"].as_str().unwrap(),&v["crossSourceProof"],claims,v["sources"].as_array().ok_or("E_TYPE: original proof source labels")?)?;}}
 Ok(result)
}
fn start_with_sources(q:&Value,sources:Vec<Value>,failures:Vec<Value>,receipt_digests:Vec<Value>)->Result<Value,String>{
 if q["objective"].as_str().is_some_and(|s|s.len()>16_384){return Err("E_RESOURCE: original research objective extent".into());}
 let cursor=json!({"originalObjective":q["objective"],"sources":sources,"failures":failures,"receiptDigests":receipt_digests,"nextSource":0,"proofLeaves":[],"jointProofCursor":null,"claims":[],"coverage":[],"child":null,"totalWork":0,"language":q.get("language").cloned().unwrap_or(json!("en")),"model":q["model"]});
 Ok(json!({"state":"suspended","checkpoint":seal(cursor)?,"externalEffectsAuthorized":false}))
}
pub fn start(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 stop(cancel)?;let receipts=q["observations"].as_array().ok_or("E_TYPE: original crawler observation list")?;let (sources,failures)=source_rows(receipts)?;
 let receipt_digests=receipts.iter().map(|r|r.get("observation").unwrap_or(r)["payloadSha256"].clone()).collect::<Vec<_>>();start_with_sources(q,sources,failures,receipt_digests)
}
/// No additional public reads: join receipts already contained in the
/// reviewed public Work result with exact local private project originals.
pub fn start_private(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 stop(cancel)?;let receipts=q["observations"].as_array().ok_or("E_TYPE: retained public receipts")?;let (public,failures)=private_public_rows(q,receipts)?;
 let receipt_digests=receipts.iter().map(|r|r.get("observation").unwrap_or(r)["payloadSha256"].clone()).collect::<Vec<_>>();
 let (sources,digests,study)=private_study_sources::combine(q,&public,&receipt_digests)?;
 let mut opened=start_with_sources(q,sources,failures,digests)?;let mut v=opened["checkpoint"]["body"].take();v["privateStudy"]=study;opened["checkpoint"]=seal(v)?;Ok(opened)
}
pub fn advance(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 stop(cancel)?;let cp=&q["checkpoint"];if cp["digest"]!=pin("control.hybrid-research.cursor",&cp["body"])?{return Err("E_INTEGRITY: native research cursor changed".into());}let mut v=cp["body"].clone();
 let index=v["nextSource"].as_u64().ok_or("E_TYPE: source acquisition position")?as usize;let sources=v["sources"].as_array().cloned().ok_or("E_TYPE: original sources")?;
 if index>sources.len()||v["coverage"].as_array().is_none_or(|a|a.len()!=index){return Err("E_INTEGRITY: source acquisition cursor mismatch".into());}for row in &sources{valid_source(row)?;}
 for claim in v["claims"].as_array().into_iter().flatten(){let source=sources[..index].iter().find(|r|r["sourceRoot"]==claim["sourceRoot"]).ok_or("E_EVIDENCE: claim not from previously acquired source")?;
  let span=claim["sourceSpan"].as_array().filter(|v|v.len()==2).ok_or("E_TYPE: original claim span")?;let (a,b)=(span[0].as_u64().ok_or("E_TYPE: claim span start")?as usize,span[1].as_u64().ok_or("E_TYPE: claim span end")?as usize);
  if source["sourceText"].as_str().and_then(|t|t.get(a..b))!=claim["originalSpan"].as_str()||claim["sourceReceiptSha256"]!=source["receiptSha256"]{return Err("E_INTEGRITY: retained original claim witness changed".into());}}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let held=engineering::resident_bytes(&v)?.saturating_mul(2);let Some(available)=memory.checked_sub(held).filter(|v|*v>0)else{return Ok(json!({"state":"suspended","checkpoint":seal(v)?,"blocker":{"kind":"memory","minimumMemoryBytes":held.saturating_add(1)},"workThisGrant":0,"externalEffectsAuthorized":false}));};
 let work=q["grant"]["work"].as_u64().or_else(||q["grant"]["steps"].as_u64()).unwrap_or(10000);
 if index==sources.len(){
   let Some(rows)=v["proofLeaves"].as_array()else{return finish(&v,cancel);}; // legacy trusted cursor without native rule witnesses
   if !v["crossSourceProof"].is_null(){let r=document_concept_induction::study(&sources,rows,&v["documentConceptCursor"],&json!({"work":work,"memoryBytes":available}),cancel)?;let used=r["used"].as_u64().ok_or("E_EVIDENCE: document concept work grant")?;v["totalWork"]=json!(v["totalWork"].as_u64().unwrap_or(0).saturating_add(used));if r["done"]==true{v["documentExplanationStudy"]=r["result"].clone();let mut result=finish(&v,cancel)?;result["workThisGrant"]=json!(used);return Ok(result);}v["documentConceptCursor"]=r["checkpoint"].clone();return Ok(json!({"state":"suspended","checkpoint":seal(v)?,"workThisGrant":used,"blocker":r["blocker"],"externalEffectsAuthorized":false}));}
   let r=research_source_proof::advance(&sources,rows,&v["jointProofCursor"],&json!({"work":work,"memoryBytes":available}),|q|super::super::semantic::execute_cancelable(q,cancel))?;
   let used=r["used"].as_u64().ok_or("E_EVIDENCE: consumed conditional proof grant")?;v["totalWork"]=json!(v["totalWork"].as_u64().unwrap_or(0).saturating_add(used));
   if r["done"]==true{v["crossSourceProof"]=r["result"].clone();v["jointProofCursor"]=Value::Null;return Ok(json!({"state":"suspended","checkpoint":seal(v)?,"workThisGrant":used,"externalEffectsAuthorized":false}));}
   v["jointProofCursor"]=r["checkpoint"].clone();let mut blocker=r["blocker"].clone();for k in ["minimumMemoryBytes","requestedMemoryBytes"]{if let Some(n)=blocker[k].as_u64(){blocker[k]=json!(n.saturating_add(held));}}return Ok(json!({"state":"suspended","checkpoint":seal(v)?,"blocker":blocker,"workThisGrant":used,"externalEffectsAuthorized":false}));
 }
 let source=&sources[index];
 let mut routing_work=0u64;if v["child"].is_null()&&v["activeSourceLanguageRouting"].is_null(){let (route,used)=source_language::route(source,v["language"].as_str().unwrap_or("en"),work,available,cancel)?;routing_work=used;v["activeSourceLanguageRouting"]=route;}
 let routed=&v["activeSourceLanguageRouting"];if routed.is_object()&&(routed["actualSourceRoot"]!=source["sourceRoot"]||routed["actualOriginalSourceSha256"]!=source["sourceSha256"]){return Err("E_INTEGRITY: original document language routing scope changed".into());}
 let source_language=routed["actualSelectedSourceInterpreterLanguage"].as_str().or_else(||v["language"].as_str()).unwrap_or("en");let remaining=work.saturating_sub(routing_work);
 let mut request=if v["child"].is_null(){json!({"operation":"cognition.language.document.acquire","sourceRoot":source["sourceRoot"],"sourceRevision":source["sourceRevision"],"sourceSha256":source["sourceSha256"],"sourceText":source["sourceText"],"language":source_language,"grant":{"memoryBytes":available,"work":remaining}})}
 else{json!({"operation":"cognition.language.document.acquire","checkpoint":v["child"],"grant":{"memoryBytes":available,"work":work}})};
 if v["child"].is_null()&&!v["model"].is_null(){request["model"]=v["model"].clone();}
 let result=language::execute_cancelable(&request,cancel)?;let used=result["progress"]["workThisGrant"].as_u64().ok_or("E_EVIDENCE: native document acquisition work receipt")?.saturating_add(routing_work);if used>work{return Err("E_RESOURCE: native research acquisition exceeded grant".into());}v["totalWork"]=json!(v["totalWork"].as_u64().unwrap_or(0).saturating_add(used));
 if result["complete"]!=true{v["child"]=result["checkpoint"].clone();let mut b=result["blocker"].clone();for k in ["minimumMemoryBytes","requestedMemoryBytes"]{if let Some(n)=b[k].as_u64(){b[k]=json!(n.saturating_add(held));}}return Ok(json!({"state":"suspended","checkpoint":seal(v)?,"blocker":b,"workThisGrant":used,"externalEffectsAuthorized":false}));}
 if v["privateStudy"].is_object(){if !v["originalQuestionModelRevision"].is_null()&&v["originalQuestionModelRevision"]!=result["modelRevision"]{return Err("E_REVISION: acquired sources used different language revisions".into());}v["originalQuestionModelRevision"]=result["modelRevision"].clone();}
 if v["proofLeaves"].is_array(){let rows=research_source_proof::acquire(source,&result)?;v["proofLeaves"].as_array_mut().unwrap().extend(rows);}
 let original=field(source,"sourceText")?;let mut claims=Vec::new();
 for fact in result["facts"].as_array().into_iter().flatten(){let Ok(f)=serde_json::from_value::<Fact>(fact.clone())else{continue;};if f.epistemic!=Epistemic::Hypothesis||!f.sources.iter().any(|p|source["sourceRoot"]==p.as_str()){continue;}
 let Some(record)=result["records"].as_array().into_iter().flatten().find(|r|r["factIds"].as_array().is_some_and(|ids|ids.iter().any(|id|id==f.id.as_str())))else{continue;};
 let(Some(a),Some(b))=(record["byteStart"].as_u64(),record["byteEnd"].as_u64())else{continue;};let Some(span)=original.get(a as usize..b as usize)else{continue;};
 claims.push(json!({"atom":f.atom,"factId":f.id,"sourceRoot":source["sourceRoot"],"url":source["url"],"citation":source["citation"],"sourceTextSha256":source["sourceSha256"],"sourceSpan":[a,b],"originalSpan":span,"sourceReceiptSha256":source["receiptSha256"]}));
 }
 let mut coverage=json!({"sourceRoot":source["sourceRoot"],"url":source["url"],"segments":result["progress"]["segmentsTotal"],"unresolved":result["progress"]["unresolvedSegments"],"admittedClaims":claims.len()});if v["activeSourceLanguageRouting"].is_object(){coverage["actualOriginalSourceLanguageRouting"]=v["activeSourceLanguageRouting"].take();}
 v["claims"].as_array_mut().ok_or("E_TYPE: native research claims")?.extend(claims);v["coverage"].as_array_mut().ok_or("E_TYPE: native research coverage")?.push(coverage);v["nextSource"]=json!(index+1);v["child"]=Value::Null;
 if index+1==sources.len()&&!v["proofLeaves"].is_array(){let mut completed=finish(&v,cancel)?;completed["workThisGrant"]=json!(used);return Ok(completed);}
 Ok(json!({"state":"suspended","checkpoint":seal(v)?,"workThisGrant":used,"externalEffectsAuthorized":false}))
}
pub fn validate_result(result:&Value,receipts:&[Value])->Result<(),String>{
 let(sources,failures)=source_rows(receipts)?;let digests=receipts.iter().map(|r|r.get("observation").unwrap_or(r)["payloadSha256"].clone()).collect::<Vec<_>>();
 if !result["privateStudy"].is_null()||!result["visibility"].is_null(){return Err("E_SCOPE: private study cannot be consumed as an ordinary public research result".into());}validate_against(result,sources,failures,digests,Value::Null)
}
pub fn validate_private(q:&Value,result:&Value)->Result<(),String>{
 let receipts=q["observations"].as_array().ok_or("E_TYPE: actual retained public receipts")?;let (public,failures)=private_public_rows(q,receipts)?;let public_digests=receipts.iter().map(|r|r.get("observation").unwrap_or(r)["payloadSha256"].clone()).collect::<Vec<_>>();let (all,digests,study)=private_study_sources::combine(q,&public,&public_digests)?;
 if result["visibility"]!="project-private"||result["publicationAuthorized"]!=false||result["privateStudy"]!=study{return Err("E_SCOPE: private original study lineage required".into());}validate_against(result,all,failures,digests,study)
}
fn validate_against(result:&Value,sources:Vec<Value>,failures:Vec<Value>,digests:Vec<Value>,study:Value)->Result<(),String>{
 if result["schema"]!="asterion.control.hybrid-research-comparison/1"||result["state"]!="completed"||result["sourceReceiptDigests"]!=json!(digests)||result["failures"]!=json!(failures)||result["sourceTruthIndependentlyEstablished"]!=false||result["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: actual research result source lineage".into());}
 for claim in result["claims"].as_array().ok_or("E_TYPE: source claims")?{let source=sources.iter().find(|r|r["sourceRoot"]==claim["sourceRoot"]).ok_or("E_EVIDENCE: research claim source unavailable")?;let span=claim["sourceSpan"].as_array().filter(|r|r.len()==2).ok_or("E_TYPE: claim span")?;let a=span[0].as_u64().ok_or("E_TYPE: claim start")?as usize;let b=span[1].as_u64().ok_or("E_TYPE: claim end")?as usize;
 if source["sourceText"].as_str().and_then(|v|v.get(a..b))!=claim["originalSpan"].as_str()||claim["sourceReceiptSha256"]!=source["receiptSha256"]||claim["sourceTextSha256"]!=source["sourceSha256"]{return Err("E_INTEGRITY: original research witness changed".into());}}
 for coverage in result["coverage"].as_array().into_iter().flatten(){if let Some(route)=coverage.get("actualOriginalSourceLanguageRouting"){let source=sources.iter().find(|r|r["sourceRoot"]==coverage["sourceRoot"]).ok_or("E_SCOPE: original language coverage source unavailable")?;source_language::validate(source,route)?;}}
 if !result["crossSourceProof"].is_null(){let stop=AtomicBool::new(false);research_source_proof::validate(&result["crossSourceProof"],&sources,|q|super::super::semantic::execute_cancelable(q,&stop))?;}
 if !result["actualGeneralizedDocumentExplanationStudy"].is_null(){document_concept_induction::validate(&result["actualGeneralizedDocumentExplanationStudy"],&sources,&AtomicBool::new(false))?;}
 let expected=finish(&json!({"privateStudy":study,"crossSourceProof":result["crossSourceProof"],"originalObjective":result["originalObjective"],"sources":sources,"failures":failures,"receiptDigests":digests,"claims":result["claims"],"coverage":result["coverage"],"totalWork":result["actualSourceWork"]}),&AtomicBool::new(false))?;
 if !result["crossSourceSynthesis"].is_null()&&!research_source_synthesis::same_reopened_synthesis(&result["crossSourceSynthesis"],&expected["crossSourceSynthesis"]){return Err("E_INTEGRITY: cross-source agreement/opposition synthesis changed".into());}
 if result.get("actualDirectOriginalContentEvidenceCohorts").is_some()&&result["actualDirectOriginalContentEvidenceCohorts"]!=expected["actualDirectOriginalContentEvidenceCohorts"]{return Err("E_INTEGRITY: original direct content evidence cohorts changed".into());}
 for field in ["agreements","oppositions","sourceRows","objectiveEvaluation"]{if expected[field]!=result[field]{return Err("E_INTEGRITY: research findings changed".into());}}Ok(())
}
/// The same exact document interpreter and concept acquisition frontier is
/// available to an existing owner-reviewed local source synthesis Work.
/// Originals are rehydrated by that host each quantum; no crawler is used.
fn selected_document_concept_sources(q:&Value)->Result<Vec<Value>,String>{let mut sources=Vec::new();let mut seen=BTreeSet::new();
 for r in q["originalExplanatoryDocuments"].as_array().into_iter().flatten(){let root=field(r,"sourceId")?;let sha=field(r,"sourceSha256")?;let text=field(r,"originalText")?;let scope=field(r,"sourceScopeDigest")?;
  if !seen.insert(root)||sha!=asterion_store::persistence::hash(text.as_bytes())||r["originalSourceSelected"]!=true||r["externalEffectsAuthorized"]!=false||!q["sourceScopes"].as_array().into_iter().flatten().any(|s|s["sourceId"]==root&&s["scopeDigest"]==scope&&s["ownerSelected"]==true&&s["externalEffectsAuthorized"]==false){return Err("E_SCOPE: exact owner-reviewed local document concept source".into());}
  sources.push(json!({"sourceRoot":root,"sourceRevision":r["sourceRevision"].as_str().unwrap_or(sha),"sourceSha256":sha,"sourceText":text,"receiptSha256":scope,"sourceKind":"reviewed-project-original","originalIndependentWitnessSha256s":r["originalIndependentWitnessSha256s"]}));}
 Ok(sources)
}
pub fn validate_selected_document_concept(q:&Value,study:&Value,c:&AtomicBool)->Result<(),String>{document_concept_induction::validate(study,&selected_document_concept_sources(q)?,c)}
pub fn selected_document_concept_step(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 selected_document_concept_step_with_checkpoint(q,&q["checkpoint"],q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20),q["grant"]["work"].as_u64().unwrap_or(10000),cancel)
}
pub fn selected_document_concept_step_with_checkpoint(q:&Value,cp:&Value,memory:u64,work:u64,cancel:&AtomicBool)->Result<Value,String>{
 stop(cancel)?;let sources=selected_document_concept_sources(q)?;
 let basis=pin("control.selected-document-concept-original-basis",&json!(sources.iter().map(|r|json!([r["sourceRoot"],r["sourceRevision"],r["sourceSha256"],r["receiptSha256"],r["originalIndependentWitnessSha256s"]])).collect::<Vec<_>>()))?;
 let mut state=if cp.is_null(){json!({"schema":"asterion.control.selected-document-concept-cursor/1","originalSourceBasis":basis,"sourceIndex":0,"child":null,"proofLeaves":[],"passageRecords":[],"conceptCursor":null,"actualWorkUsed":0})}else{
  if cp["digest"]!=pin("control.selected-document-concept-cursor",&cp["body"])?||cp["body"]["schema"]!="asterion.control.selected-document-concept-cursor/1"||cp["body"]["originalSourceBasis"]!=basis{return Err("E_INTEGRITY: exact selected document concept continuation changed".into());}cp["body"].clone()};
 let resident=engineering::resident_bytes(&state)?.saturating_mul(2);let suspend=|state:Value,used:u64,blocker:Value|->Result<Value,String>{Ok(json!({"state":"suspended","complete":false,"checkpoint":{"digest":pin("control.selected-document-concept-cursor",&state)?,"body":state},"workThisGrant":used,"blocker":blocker,"sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false}))};
 let Some(available)=memory.checked_sub(resident).filter(|x|*x>0)else{return suspend(state,0,json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(1)}));};
 let index=state["sourceIndex"].as_u64().ok_or("E_INTEGRITY: local document source position")? as usize;if index>sources.len(){return Err("E_INTEGRITY: local document source position exceeds exact original inventory".into());}
 let rows=state["proofLeaves"].as_array().ok_or("E_INTEGRITY: local document proof leaves")?;research_source_proof::checked_leaves(&sources[..index],rows)?;
 if let Some(source)=sources.get(index){
  let request=if state["child"].is_null(){json!({"operation":"cognition.language.document.acquire","sourceRoot":source["sourceRoot"],"sourceRevision":source["sourceRevision"],"sourceSha256":source["sourceSha256"],"sourceText":source["sourceText"],"language":"auto","grant":{"memoryBytes":available,"work":work}})}else{json!({"operation":"cognition.language.document.acquire","checkpoint":state["child"],"grant":{"memoryBytes":available,"work":work}})};
  let result=language::execute_cancelable(&request,cancel)?;let used=result["progress"]["workThisGrant"].as_u64().filter(|n|*n<=work).ok_or("E_EVIDENCE: exact document acquisition work receipt")?;state["actualWorkUsed"]=json!(state["actualWorkUsed"].as_u64().unwrap_or(0).saturating_add(used));
  if result["complete"]==true{let acquired=research_source_proof::acquire(source,&result)?;state["proofLeaves"].as_array_mut().ok_or("E_INTEGRITY: local document proof leaves")?.extend(acquired);let records=result["records"].as_array().ok_or("E_EVIDENCE: original document acquisition records")?;let projected=records.iter().map(|r|json!({"sourceRoot":r["sourceRoot"],"sourceSha256":r["sourceSha256"],"byteStart":r["byteStart"],"byteEnd":r["byteEnd"]})).collect::<Vec<_>>();state["passageRecords"].as_array_mut().ok_or("E_INTEGRITY: exact document passage frontier")?.extend(projected);state["sourceIndex"]=json!(index+1);state["child"]=Value::Null;}else{state["child"]=result["checkpoint"].clone();}
  return suspend(state,used,result["blocker"].clone());
 }
 let study=document_concept_induction::study(&sources,rows,&state["conceptCursor"],&json!({"work":work,"memoryBytes":available}),cancel)?;let used=study["used"].as_u64().ok_or("E_EVIDENCE: selected document concept work receipt")?;
 if study["done"]==true{let passages=state["passageRecords"].as_array().into_iter().flatten().filter_map(|r|{let source=sources.iter().find(|s|s["sourceRoot"]==r["sourceRoot"]&&s["sourceSha256"]==r["sourceSha256"])?;let a=r["byteStart"].as_u64()? as usize;let b=r["byteEnd"].as_u64()? as usize;let text=source["sourceText"].as_str()?.get(a..b)?;Some(json!({"sourceRoot":r["sourceRoot"],"sourceSha256":r["sourceSha256"],"sourceSpan":[a,b],"originalSpan":text}))}).collect::<Vec<_>>();return Ok(json!({"state":"completed-local-document-concept-acquisition","actualOriginalDocumentPassages":passages,"complete":true,"actualOriginalDocumentSemanticLeaves":rows,"actualGeneralizedDocumentExplanationStudy":study["result"],"actualOriginalDocumentScopeDescriptors":sources.iter().map(|r|json!({"sourceId":r["sourceRoot"],"sourceSha256":r["sourceSha256"],"sourceScopeDigest":r["receiptSha256"],"originalIndependentWitnessSha256s":r["originalIndependentWitnessSha256s"]})).collect::<Vec<_>>(),"sourceTruthIndependentlyEstablished":false,"workThisGrant":used,"externalEffectsAuthorized":false}));}
 state["conceptCursor"]=study["checkpoint"].clone();suspend(state,used,study["blocker"].clone())
}

#[cfg(test)]
mod exact_public_redirect_original_tests {
    use super::*;
    fn captured(requested:&str,digest:&str,text:&str,citation:&str)->Value{
        let payload=json!({"ok":true,"original_url":requested,"source_url":"https://research.example/original",
            "content_sha256":digest,"text":text,"citation_id":citation});
        let raw=payload.to_string();let receipt_hash=asterion_store::persistence::hash(raw.as_bytes());
        json!({"schema":"asterion.control.integration-observation/1","capability":"crawler.scoped_capture",
            "observedOnly":true,"generalTruthEstablished":false,"externalEffectsAuthorized":false,
            "payloadJson":raw,"payloadSha256":receipt_hash,"payload":payload})
    }
    #[test]
    fn exact_same_final_source_retains_first_receipt_and_distinct_capture_ledger(){
        let first=captured("https://research.example/a",&"a".repeat(64),"A measured original.","first");
        let alias=captured("https://research.example/b",&"a".repeat(64),"A measured original.","alias");
        assert_ne!(first["payloadSha256"],alias["payloadSha256"]);
        let (original,_)=source_rows(&[first.clone()]).unwrap();
        let (after,failures)=source_rows(&[first.clone(),alias]).unwrap();
        assert_eq!(original,after);assert!(failures.is_empty());
        assert_eq!(after[0]["receiptSha256"],first["payloadSha256"]);
        assert_eq!(after[0]["citation"],"first");
        let changed=captured("https://research.example/c",&"b".repeat(64),"A changed original.","changed");
        assert!(source_rows(&[first.clone(),changed.clone()]).is_err());
        let(sources,_)=source_rows_mode(&[first,changed],true).unwrap();
        assert_eq!(sources.len(),2);
    }
}
