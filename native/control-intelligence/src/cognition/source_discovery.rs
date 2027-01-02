//! Evidence-directed bounded public-document link discovery. This native
//! planner never fetches URLs or grants its own authority. It rederives every
//! candidate from exact actual scoped worker observations and the owner's
//! reviewed objective/origin/seed/page-depth scope.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};use std::sync::atomic::{AtomicBool,Ordering};
fn fail(s:&str)->String{format!("E_EVIDENCE: {s}")}
fn required<'a>(v:&'a Value,k:&str)->Result<&'a str,String>{v[k].as_str().filter(|s|!s.trim().is_empty()).ok_or_else(||fail(k))}
fn pin(v:&Value)->Result<String,String>{asterion_store::operative::digest("control.owner-reviewed-public-discovery-scope",v).map_err(|e|e.to_string())}
fn url(s:&str)->Option<(String,String)>{
 if s.len()>2048||s.chars().any(|c|c.is_control()||c.is_whitespace())||s.contains('\\'){return None;}let body=s.strip_prefix("https://")?;let end=body.find(['/', '?','#']).unwrap_or(body.len());let authority=&body[..end];if authority.is_empty()||authority.contains('@')||authority.contains('%'){return None;}
 let host=authority.strip_suffix(":443").unwrap_or(authority);if host.is_empty()||!host.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'.'||c==b'-')||host.split('.').any(|p|p.is_empty()||p.starts_with('-')||p.ends_with('-')){return None;}
 let origin=format!("https://{}",host.to_ascii_lowercase());let tail=body[end..].split('#').next()?;let normalized=if tail.is_empty(){format!("{origin}/")}else if tail.starts_with('?'){format!("{origin}/{tail}")}else{format!("{origin}{tail}")};Some((origin,normalized))
}
fn terms(s:&str)->BTreeSet<String>{s.split(|c:char|!c.is_alphanumeric()).filter(|w|w.chars().count()>2).map(str::to_lowercase).filter(|w|!matches!(w.as_str(),"the"|"and"|"for"|"from"|"with"|"this"|"that"|"into"|"what"|"which"|"how"|"are"|"was"|"were"|"about"|"research"|"find"|"compare"|"using"|"source"|"sources"|"pages")).collect()}
fn overlap(q:&BTreeSet<String>,s:&str)->Vec<String>{q.intersection(&terms(s)).cloned().collect()}
fn receipt<'a>(r:&'a Value,origin:&str)->Result<&'a Value,String>{
 if r["schema"]!="asterion.control.integration-observation/1"||r["capability"]!="crawler.scoped_capture"||r["access"]!="public-source-read"||r["observedOnly"]!=true||r["generalTruthEstablished"]!=false||r["externalEffectsAuthorized"]!=false{return Err(fail("exact actual scoped crawler observation"));}
 let raw=required(r,"payloadJson")?;if r["payloadSha256"]!=asterion_store::persistence::hash(raw.as_bytes())||serde_json::from_str::<Value>(raw).map_err(|e|e.to_string())?!=r["payload"]{return Err(fail("original scoped crawler payload changed"));}
 let p=&r["payload"];if !p["ok"].is_boolean()||p["scopedOrigin"]!=origin||p["crossOriginRedirectsFollowed"]!=false{return Err(fail("scoped crawler origin observation changed"));}Ok(p)
}
fn target(s:&str)->Result<(String,String),String>{url(s).ok_or_else(||fail("exact supported public HTTPS link identity"))}
fn slice(chars:&[char],a:usize,b:usize)->String{chars[a..b].iter().collect()}
fn body_terms(p:&Value,query:&BTreeSet<String>)->Result<Vec<String>,String>{
 let mut chars=required(p,"text")?.chars().collect::<Vec<_>>();if chars.len()>50_000{return Err("E_RESOURCE: actual captured source projection extent".into());}
 // Do not mistake navigation anchor labels for observed research body
 // coverage. Exact observed link spans remain independently available for
 // frontier relevance, but are masked only in this coverage projection.
 let links=p["links"].as_array().filter(|a|a.len()<=60).ok_or_else(||fail("actual source link extent"))?;let mut spans=Vec::new();for link in links{if link["anchorText"].is_null(){continue;}let a=link["anchorStart"].as_u64().ok_or_else(||fail("actual anchor start"))?as usize;let b=link["anchorEnd"].as_u64().ok_or_else(||fail("actual anchor end"))?as usize;if a>=b||b>chars.len()||link["anchorBasis"]!="normalized-captured-text-unicode-positions"||slice(&chars,a,b)!=required(link,"anchorText")?{return Err(fail("exact captured anchor text changed"));}spans.push((a,b));}
 for(a,b)in spans{chars[a..b].fill(' ');}Ok(overlap(query,&chars.into_iter().collect::<String>()))
}
fn step_candidates(p:&Value,receipt_sha:&str,depth:usize,query:&BTreeSet<String>)->Result<Vec<Value>,String>{
 let source=required(p,"source_url")?;let content=required(p,"content_sha256")?;if content.len()!=64||!content.bytes().all(|b|b.is_ascii_hexdigit()){return Err(fail("original captured content hash"));}let text=required(p,"text")?;let chars=text.chars().collect::<Vec<_>>();if chars.len()>50_000||p["links"].as_array().is_none_or(|a|a.len()>60){return Err("E_RESOURCE: actual captured source projection extent".into());}let mut result=vec![];
 for link in p["links"].as_array().into_iter().flatten(){let Some(raw)=link["url"].as_str()else{continue;};let Some((origin,destination))=url(raw)else{continue;};let mut anchor=String::new();let mut context=String::new();let mut anchor_span=Value::Null;
  if !link["anchorText"].is_null(){let (a,b)=(link["anchorStart"].as_u64().ok_or_else(||fail("anchor start"))?as usize,link["anchorEnd"].as_u64().ok_or_else(||fail("anchor end"))?as usize);if a>=b||b>chars.len()||link["anchorBasis"]!="normalized-captured-text-unicode-positions"||slice(&chars,a,b)!=required(link,"anchorText")?{return Err(fail("exact captured anchor witness changed"));}anchor=slice(&chars,a,b);context=slice(&chars,a.saturating_sub(96),(b+96).min(chars.len()));anchor_span=json!([a,b]);}
  let label=link["label"].as_str().unwrap_or("");let anchor_terms=overlap(query,&anchor);let title_terms=overlap(query,label);let path_terms=overlap(query,destination.strip_prefix(&origin).unwrap_or(""));let context_terms=overlap(query,&context);let direct=anchor_terms.len()*5+path_terms.len()*3+title_terms.len()*2;let score=direct+context_terms.len();
  // Mere navigation context is not direct evidence that every nearby link
  // is relevant. Retain the candidate but do not prioritize without signal.
  result.push(json!({"url":destination,"originalLinkUrl":raw,"origin":origin,"depth":depth+1,"relevanceScore":score,"directSignal":direct,"anchorTerms":anchor_terms,"urlTerms":path_terms,"titleTerms":title_terms,"originalLinkTitle":label,"contextTerms":context_terms,"originalAnchor":anchor,"originalAnchorTextSpan":anchor_span,"originalNearbyText":context,"sourceUrl":source,"sourceContentSha256":content,"sourceReceiptSha256":receipt_sha,"textSha256":asterion_store::persistence::hash(text.as_bytes()),"exactObservedAnchorAdmission":anchor_span.is_array(),"externalPageContentVerified":false}));
 }
 Ok(result)
}
pub fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{execute_ranked(q,cancel,|_|Ok(Value::Null))}
/// Only trusted native evidence evaluation may reorder the already
/// scope-checked candidate set. Raw caller-provided priorities are ignored.
pub fn execute_ranked(q:&Value,cancel:&AtomicBool,rank:impl FnOnce(&mut[Value])->Result<Value,String>)->Result<Value,String>{
 let objective=required(q,"objective")?;let scope=&q["reviewedScope"];if q["reviewedScopeSha256"]!=pin(scope)?{return Err(fail("exact reviewed discovery scope commitment changed"));}
 if scope["schema"]!="asterion.control.reviewed-public-discovery-scope/1"||scope["originalObjective"]!=objective||scope["sameOriginOnly"]!=true||scope["externalEffectsAuthorized"]!=false{return Err(fail("exact owner discovery scope"));}
 let origin=required(scope,"origin")?;if target(origin)?.0!=origin{return Err(fail("canonical reviewed origin"));}let max_pages=scope["maxPages"].as_u64().filter(|n|(1..=16).contains(n)).ok_or_else(||fail("reviewed page limit"))?as usize;let max_depth=scope["maxDepth"].as_u64().filter(|n|*n<=4).ok_or_else(||fail("reviewed depth limit"))?as usize;
 let mut candidates=BTreeMap::<String,Value>::new();let mut visited=BTreeMap::<String,usize>::new();let mut final_seen=BTreeSet::<String>::new();let mut completed=vec![];let mut cross=BTreeMap::<String,Value>::new();let mut beyond_depth=BTreeMap::<String,Value>::new();let mut textual_coverage=BTreeMap::<String,usize>::new();let mut seen_content=BTreeSet::<String>::new();let query=terms(objective);if query.is_empty(){return Err(fail("original research objective lacks discriminating terms"));}
 for seed in scope["seedUrls"].as_array().filter(|a|!a.is_empty()&&a.len()<=max_pages).ok_or_else(||fail("exact owner seed set"))?{let (host,key)=target(seed.as_str().ok_or_else(||fail("original seed URL"))?)?;if host!=origin||candidates.contains_key(&key){return Err(fail("reviewed seed URL scope or uniqueness"));}candidates.insert(key.clone(),json!({"url":key,"origin":host,"depth":0,"relevanceScore":0,"directSignal":0,"explicitOwnerSeed":true}));}
 let receipts=q["observations"].as_array().ok_or_else(||fail("actual scoped observation ledger"))?;if receipts.len()>max_pages{return Err(fail("reviewed page limit exceeded"));}
 for r in receipts{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native source discovery".into());}let p=receipt(r,origin)?;let(_,requested)=target(required(p,"original_url")?)?;if visited.contains_key(&requested){return Err(fail("duplicate or out-of-scope captured original"));}let candidate=candidates.remove(&requested).ok_or_else(||fail("receipt is not an owner seed or previously observed relevant link"))?;let depth=candidate["depth"].as_u64().ok_or_else(||fail("native discovered depth"))?as usize;if depth>max_depth||depth>0&&candidate["directSignal"].as_u64().unwrap_or(0)==0&&candidate["exactObservedAnchorAdmission"]!=true{return Err(fail("captured frontier not admitted by direct objective evidence or exact original scoped anchor"));}
  let digest=required(r,"payloadSha256")?;visited.insert(requested.clone(),depth);if p["ok"]==false{if p["sourceContentObserved"]!=false{return Err(fail("failed scoped read must not claim source body"));}completed.push(json!({"requestedUrl":requested,"actualReceiptSha256":digest,"depth":depth,"actualFailure":p["reason"],"actualErrorCode":p["errorCode"],"derivation":candidate}));continue;}let(host,final_url)=target(required(p,"source_url")?)?;if host!=origin{return Err(fail("captured final URL escaped reviewed origin"));}let duplicate_final=!final_seen.insert(final_url.clone());completed.push(json!({"requestedUrl":requested,"finalUrl":final_url,"actualReceiptSha256":digest,"depth":depth,"actualContentSha256":p["content_sha256"],"duplicateFinalDocument":duplicate_final,"derivation":candidate}));
  if duplicate_final{continue;}
  let current_text=asterion_store::persistence::hash(required(p,"text")?.as_bytes());if seen_content.insert(current_text){for term in body_terms(p,&query)?{*textual_coverage.entry(term).or_default()+=1;}}
  for row in step_candidates(p,digest,depth,&query)?{let key=required(&row,"url")?.to_owned();if row["origin"]!=origin{if row["directSignal"].as_u64().unwrap_or(0)>0{cross.entry(key).or_insert(row);}continue;}if visited.contains_key(&key)||final_seen.contains(&key)||row["directSignal"].as_u64().unwrap_or(0)==0&&row["exactObservedAnchorAdmission"]!=true{continue;}
   if depth>=max_depth{beyond_depth.entry(key).or_insert(row);continue;}
   if candidates.get(&key).is_none_or(|old|old["explicitOwnerSeed"]!=true&&(row["depth"].as_u64().unwrap_or(u64::MAX)<old["depth"].as_u64().unwrap_or(u64::MAX)||row["depth"]==old["depth"]&&row["relevanceScore"].as_u64()>old["relevanceScore"].as_u64())){candidates.insert(key,row);}
  }
 }
 let mut frontier=candidates.into_values().filter(|r|!final_seen.contains(r["url"].as_str().unwrap_or(""))).collect::<Vec<_>>();
 // Re-rank from actual current capture coverage, rather than a fixed URL
 // ordering. A link witnessing a sparsely represented objective term is
 // given a larger exploration weight. Text occurrence is not claim support.
 for candidate in &mut frontier{let mut evidence=BTreeSet::<String>::new();for field in ["anchorTerms","urlTerms","titleTerms"]{for term in candidate[field].as_array().into_iter().flatten().filter_map(Value::as_str){evidence.insert(term.into());}}
  let witnesses=evidence.into_iter().map(|term|{let seen=textual_coverage.get(&term).copied().unwrap_or(0);json!({"term":term,"previousDistinctCapturedPagesWithText":seen,"coveragePriority":12/(1+seen)})}).collect::<Vec<_>>();let novelty=witnesses.iter().map(|r|r["coveragePriority"].as_u64().unwrap_or(0)).sum::<u64>();candidate["adaptiveTextCoverageEvidence"]=json!(witnesses);candidate["adaptivePriority"]=json!(candidate["relevanceScore"].as_u64().unwrap_or(0)*4+novelty);
 }
 frontier.sort_by(|a,b|b["explicitOwnerSeed"].as_bool().cmp(&a["explicitOwnerSeed"].as_bool()).then_with(||b["adaptivePriority"].as_u64().cmp(&a["adaptivePriority"].as_u64())).then_with(||a["depth"].as_u64().cmp(&b["depth"].as_u64())).then_with(||a["url"].as_str().cmp(&b["url"].as_str())));
 let ranking=rank(&mut frontier)?;
 let left=max_pages-receipts.len();
 // A reviewed finite grant is not a permanent loss of observed source
 // links. Waiting links stay proposals only, never nextCandidates. Preserve
 // the exact witnesses; a later owner review can renew a new finite scope.
 let mut renewal=BTreeMap::<String,Value>::new();
 if left==0{
  for candidate in &frontier{if candidate["explicitOwnerSeed"]==true{continue;}let mut proposal=candidate.clone();proposal["continuationReason"]=json!("reviewed-page-limit");renewal.insert(required(candidate,"url")?.to_owned(),proposal);}
 }
 frontier.truncate(left);let status=if frontier.is_empty(){"frontier-exhausted"}else{"reviewed-frontier-ready"};
 if frontier.is_empty(){
  for (key,mut proposal) in beyond_depth{if visited.contains_key(&key)||final_seen.contains(&key)||renewal.contains_key(&key){continue;}proposal["continuationReason"]=json!("reviewed-depth-limit");renewal.insert(key,proposal);}
 }
 let mut outside=cross.into_values().collect::<Vec<_>>();outside.sort_by(|a,b|b["relevanceScore"].as_u64().cmp(&a["relevanceScore"].as_u64()));let outside_count=outside.len();outside.truncate(40);
 let mut result=json!({"schema":"asterion.control.native-evidence-directed-public-discovery/1","state":status,"reviewedScopeSha256":q["reviewedScopeSha256"],"originalObjective":objective,"objectiveTerms":query,"actualTextOccurrenceCoverage":textual_coverage,"actualDistinctCapturedTextContents":seen_content,"coverageExcludesObservedLinkAnchors":true,"textOccurrenceEstablishesSourceClaim":false,"actualOwnerOrigin":origin,"actualCompletedObservations":completed,"nextCandidates":frontier,"crossOriginProposals":outside,"crossOriginRelevantCount":outside_count,"remainingReviewedPages":left,"sourceTruthIndependentlyEstablished":false,"nativePlannerFetchedNothing":true,"newAuthorityGranted":false,"externalEffectsAuthorized":false});if !ranking.is_null(){result["groundedMissingPremiseRanking"]=ranking;}
 if !renewal.is_empty(){let mut proposals=renewal.into_values().collect::<Vec<_>>();proposals.sort_by(|a,b|b["relevanceScore"].as_u64().cmp(&a["relevanceScore"].as_u64()).then_with(||a["depth"].as_u64().cmp(&b["depth"].as_u64())).then_with(||a["url"].as_str().cmp(&b["url"].as_str())));result["sameOriginContinuationProposals"]=json!(proposals);}
 Ok(result)
}
pub fn scope(q:&Value)->Result<Value,String>{
 let scope=&q["reviewedScope"];let digest=pin(scope)?;let validated=execute(&json!({"objective":scope["originalObjective"],"reviewedScope":scope,"reviewedScopeSha256":digest,"observations":[]}),&AtomicBool::new(false))?;
 Ok(json!({"state":"review-required","scope":scope,"scopeSha256":digest,"nativeInitialPlan":validated,"incrementalOriginalResearchProtocol":1,"authorityGranted":false,"externalEffectsAuthorized":false}))
}

#[cfg(test)]
mod finite_grant_continuation_tests{
 use super::*;
 fn result(pages:usize,depth:usize)->Value{
  let origin="https://research.example";
  let scope=json!({"schema":"asterion.control.reviewed-public-discovery-scope/1","originalObjective":"Research yeast yield",
      "origin":origin,"seedUrls":["https://research.example/seed"],"maxPages":pages,"maxDepth":depth,"sameOriginOnly":true,"externalEffectsAuthorized":false});
  let payload=json!({"ok":true,"original_url":"https://research.example/seed","source_url":"https://research.example/seed",
      "scopedOrigin":origin,"crossOriginRedirectsFollowed":false,"content_sha256":"a".repeat(64),"text":"An actual yeast yield source.", "links":[{"url":"https://research.example/yeast-next","label":"Yeast measurement","anchorText":null}]});
  let raw=payload.to_string();let receipt_hash=asterion_store::persistence::hash(raw.as_bytes());
  let receipt=json!({"schema":"asterion.control.integration-observation/1","capability":"crawler.scoped_capture","access":"public-source-read","observedOnly":true,"generalTruthEstablished":false,"externalEffectsAuthorized":false,
       "payloadJson":raw,"payloadSha256":receipt_hash,"payload":payload});
  let scope_pin=pin(&scope).unwrap();
  execute(&json!({"objective":scope["originalObjective"],"reviewedScope":scope,"reviewedScopeSha256":scope_pin,"observations":[receipt]}),&AtomicBool::new(false)).unwrap()
 }
 #[test]
 fn finite_scope_keeps_exact_link_proposal_without_granting_a_read(){
   for (pages,depth,reason) in [(1,2,"reviewed-page-limit"),(3,0,"reviewed-depth-limit")]{
    let observed=result(pages,depth);assert_eq!(observed["state"],"frontier-exhausted");assert_eq!(observed["nextCandidates"],json!([]));
    let proposal=&observed["sameOriginContinuationProposals"][0];assert_eq!(proposal["url"],"https://research.example/yeast-next");assert_eq!(proposal["continuationReason"],reason);
    assert_eq!(proposal["sourceReceiptSha256"],observed["actualCompletedObservations"][0]["actualReceiptSha256"]);
    assert_eq!(proposal["externalPageContentVerified"],false);assert_eq!(observed["newAuthorityGranted"],false);
   }
   let active=result(3,2);assert_eq!(active["nextCandidates"][0]["url"],"https://research.example/yeast-next");assert!(active["sameOriginContinuationProposals"].is_null());
 }
}
