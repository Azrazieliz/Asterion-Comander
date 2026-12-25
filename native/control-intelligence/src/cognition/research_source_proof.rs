//! Pool only original, source-attributed facts and rules. Each derived
//! statement requires a separate native replay of its exact parents, not a
//! vote across pages or a fabricated bridge between similarly named entities.
//! This module cannot request tools, access the network, or promote a belief.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

type R<T>=Result<T,String>;
fn array<'a>(v:&'a Value,k:&str)->R<&'a Vec<Value>>{v[k].as_array().ok_or_else(||format!("E_TYPE: original research proof {k}"))}
fn string<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_EVIDENCE: original research proof {k}"))}
fn digest(d:&str,v:&Value)->R<String>{asterion_store::operative::digest(d,v).map_err(|e|e.to_string())}
fn checked<'a>(source:&Value,row:&'a Value)->R<(&'a str,&'a Value)>{
 let obj=&row["hypothesis"];let id=string(obj,"id")?;let root=string(source,"sourceRoot")?;
 if row["sourceRoot"]!=root||row["sourceRevision"]!=source["sourceRevision"]||row["sourceSha256"]!=source["sourceSha256"]||row["receiptSha256"]!=source["receiptSha256"]||obj["epistemic"]!="hypothesis"||!array(obj,"sources")?.iter().any(|r|r==root){return Err("E_EVIDENCE: original research conditional source attribution changed".into());}
 let span=array(row,"sourceSpan")?;if span.len()!=2{return Err("E_TYPE: exact original research proof span".into());}
 let a=span[0].as_u64().ok_or("E_TYPE: source proof start")? as usize;let b=span[1].as_u64().ok_or("E_TYPE: source proof end")? as usize;
 if a>=b||string(source,"sourceText")?.get(a..b)!=row["originalSpan"].as_str(){return Err("E_INTEGRITY: original research proof text changed".into());}
 let sid=digest("control-document-span",&json!({"sourceRoot":root,"revision":source["sourceRevision"],"sha256":source["sourceSha256"],"start":a,"end":b}))?;
 let ok=match row["kind"].as_str(){Some("fact")=>id.strip_prefix(&(sid.clone()+":fact:")).and_then(|v|v.parse::<usize>().ok()).is_some_and(|n|id==format!("{sid}:fact:{n}"))&&obj["atom"].is_object(),Some("rule")=>id==format!("{sid}:rule")&&obj["premises"].is_array()&&obj["conclusion"].is_object(),_=>false};
 if !ok{return Err("E_EVIDENCE: native document proof leaf identity absent".into());}Ok((id,obj))
}
pub(super) fn acquire(source:&Value,acquired:&Value)->R<Vec<Value>>{
 if acquired["complete"]!=true||acquired["sourceRoot"]!=source["sourceRoot"]||acquired["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: completed conditional document acquisition required".into());}
 let mut rows=Vec::new();for (k,ids,kind) in [("facts","factIds","fact"),("rules","ruleIds","rule")]{
  for h in array(acquired,k)?{let id=string(h,"id")?;let hits=array(acquired,"records")?.iter().filter(|r|r[ids].as_array().is_some_and(|a|a.iter().any(|i|i==id))).collect::<Vec<_>>();let [rec]=hits.as_slice()else{return Err("E_EVIDENCE: missing or ambiguous original proof record".into());};
   if rec["sourceRoot"]!=source["sourceRoot"]||rec["sourceRevision"]!=source["sourceRevision"]||rec["sourceSha256"]!=source["sourceSha256"]{return Err("E_INTEGRITY: acquired proof record coordinates changed".into());}
   let a=rec["byteStart"].as_u64().ok_or("E_TYPE: record start")? as usize;let b=rec["byteEnd"].as_u64().ok_or("E_TYPE: record end")? as usize;
   let text=string(source,"sourceText")?.get(a..b).ok_or("E_INTEGRITY: original proof record bounds")?;
   let v=json!({"kind":kind,"hypothesis":h,"sourceRoot":source["sourceRoot"],"sourceRevision":source["sourceRevision"],"sourceSha256":source["sourceSha256"],"receiptSha256":source["receiptSha256"],"sourceSpan":[a,b],"originalSpan":text});
   checked(source,&v)?;rows.push(v);
  }
 }Ok(rows)
}
fn leaf_index<'a>(sources:&[Value],rows:&'a [Value])->R<BTreeMap<&'a str,&'a Value>>{
 let mut original=BTreeMap::new();for s in sources{let root=string(s,"sourceRoot")?;if s["sourceSha256"]!=asterion_store::persistence::hash(string(s,"sourceText")?.as_bytes())||original.insert(root,s).is_some(){return Err("E_INTEGRITY: duplicate or altered original research proof document".into());}}
 let mut out=BTreeMap::new();for r in rows{let s=*original.get(string(r,"sourceRoot")?).ok_or("E_SCOPE: proof source no longer present")?;let (id,_)=checked(s,r)?;if out.insert(id,r).is_some(){return Err("E_EVIDENCE: repeated original proof leaf".into());}}Ok(out)
}
pub(super) fn checked_leaves(sources:&[Value],rows:&[Value])->R<()> {leaf_index(sources,rows).map(|_|())}
pub(super) fn empty(reason:&str)->Value{json!({"schema":"asterion.control.cross-source-conditional-proof/1","state":reason,"independentlyReplayed":false,"verificationScope":"native derivation over host-acquired conditional source readings; source wording, truth, and independence are not established by logical proof","independentSemanticInterpretationEstablished":false,"crossSourceDerivations":[],"sourceTruthIndependentlyEstablished":false,"sourceIndependenceEstablished":false,"externalEffectsAuthorized":false})}
fn compact(rows:&[Value],beliefs:&[Value])->R<Value>{
 let index=rows.iter().map(|r|Ok((string(&r["hypothesis"],"id")?,r))).collect::<R<BTreeMap<_,_>>>()?;
 let mut keep=BTreeSet::<usize>::new();let mut roots=Vec::new();let mut omitted=0;
 for (i,b) in beliefs.iter().enumerate(){if b.is_null()||b["rule"].as_str().is_none(){continue;}let mut sources=BTreeSet::new();
  for src in array(b,"bases")?.iter().chain(array(b,"rules_used")?){let r=index.get(src.as_str().ok_or("E_TYPE: native support id")?).ok_or("E_EVIDENCE: native derivation references missing original source")?;sources.insert(string(r,"sourceRoot")?);}
  if sources.len()<2{continue;}
  if roots.len()>=64{omitted+=1;continue;}
  let mut new=BTreeSet::new();let mut queue=vec![i];while let Some(n)=queue.pop(){if keep.contains(&n)||!new.insert(n){continue;}for p in array(&beliefs[n],"parents")?{let p=p.as_u64().ok_or("E_TYPE: proof parent")? as usize;if p>=n{return Err("E_INTEGRITY: non-topological native support".into());}queue.push(p);}}
  if new.len()+keep.len()>512{omitted+=1;continue;}keep.extend(new);roots.push(i);
 }
 let pos=keep.iter().enumerate().map(|(new,old)|(*old,new)).collect::<BTreeMap<_,_>>();let mut compact=Vec::new();let mut leaves=BTreeSet::new();
 for i in &keep{let mut b=beliefs[*i].clone();let parents=array(&b,"parents")?.iter().map(|v|pos.get(&(v.as_u64().unwrap() as usize)).copied().ok_or("E_INTEGRITY: missing proof parent")).collect::<Result<Vec<_>,_>>()?;b["parents"]=json!(parents);for v in array(&b,"bases")?.iter().chain(array(&b,"rules_used")?){leaves.insert(v.as_str().ok_or("E_TYPE: original support")?.to_owned());}compact.push(b);}
 let witnesses=leaves.iter().map(|id|index[id.as_str()]).collect::<Vec<_>>();
 Ok(json!({"witnesses":witnesses,"beliefs":compact,"rootIndices":roots.iter().map(|i|pos[i]).collect::<Vec<_>>(),"additionalCrossSourceProofsOutsidePreview":omitted}))
}
fn summarize(cert:&Value)->R<Vec<Value>>{
 let mut results=Vec::new();let nodes=array(cert,"beliefs")?;for ix in array(cert,"rootIndices")?{let ix=ix.as_u64().ok_or("E_TYPE: certified root")? as usize;let b=nodes.get(ix).ok_or("E_EVIDENCE: missing native research proof")?;
  if b["epistemic"]!="hypothesis"||b["rule"].as_str().is_none(){return Err("E_INTEGRITY: derived research answer is not conditional".into());}
  let ids=array(b,"bases")?.iter().chain(array(b,"rules_used")?).collect::<Vec<_>>();let evidence=array(cert,"witnesses")?.iter().filter(|w|ids.iter().any(|id|**id==w["hypothesis"]["id"])).map(|r|json!({"sourceRoot":r["sourceRoot"],"sourceSpan":r["sourceSpan"],"originalSpan":r["originalSpan"],"receiptSha256":r["receiptSha256"],"kind":r["kind"],"leaf":r["hypothesis"]["id"]})).collect::<Vec<_>>();
  if evidence.iter().filter_map(|r|r["sourceRoot"].as_str()).collect::<BTreeSet<_>>().len()<2{return Err("E_EVIDENCE: derived claim has fewer than two actual source documents".into());}
  results.push(json!({"conditionalConclusion":b["atom"],"belief":b["id"],"originalSupports":evidence,"sourceTruthEstablished":false}));}Ok(results)
}
fn verify_request(cert:&Value)->R<Value>{let rows=array(cert,"witnesses")?;Ok(json!({"operation":"cognition.semantic.verify","facts":rows.iter().filter(|r|r["kind"]=="fact").map(|r|&r["hypothesis"]).collect::<Vec<_>>(),"rules":rows.iter().filter(|r|r["kind"]=="rule").map(|r|&r["hypothesis"]).collect::<Vec<_>>(),"beliefs":cert["beliefs"]}))}
/// One metered native inference or independent verification call per quantum.
/// The parent-scope cursor already seals inputs; no acquisition is repeated.
pub(super) fn advance(sources:&[Value],rows:&[Value],cp:&Value,grant:&Value,mut call:impl FnMut(&Value)->R<Value>)->R<Value>{
 let size=rows.len();if sources.len()<2||!rows.iter().any(|r|r["kind"]=="rule"){return Ok(json!({"done":true,"result":empty("no-cross-source-rule-and-premise-scope"),"used":0}));}
 if size>4096{return Ok(json!({"done":true,"result":empty("original-proof-input-extent-exceeded"),"used":0}));}
 let _=leaf_index(sources,rows)?;let verifying=cp["phase"]=="verify";let mut q=if !cp["child"].is_null(){json!({"operation":if verifying{"cognition.semantic.verify"}else{"cognition.semantic.reason"},"checkpoint":cp["child"]})}else if verifying{verify_request(&cp["certificate"])?}else{json!({"operation":"cognition.semantic.reason","facts":rows.iter().filter(|r|r["kind"]=="fact").map(|r|&r["hypothesis"]).collect::<Vec<_>>(),"rules":rows.iter().filter(|r|r["kind"]=="rule").map(|r|&r["hypothesis"]).collect::<Vec<_>>()})};
 let work=grant["work"].as_u64().or_else(||grant["steps"].as_u64()).unwrap_or(10000);q["workGrant"]=json!(work);q["memoryBytes"]=json!(grant["memoryBytes"].as_u64().unwrap_or(64<<20));let result=call(&q)?;
 let used=result["progress"]["workThisGrant"].as_u64().filter(|n|*n<=work).ok_or("E_RESOURCE: native research proof work receipt")?;
 if result["state"]=="blocked"{return Ok(json!({"done":true,"result":empty("source-proof-not-established"),"blocker":result["blocker"],"used":used}));}
 if result["complete"]!=true{return Ok(json!({"done":false,"checkpoint":{"phase":if verifying{"verify"}else{"reason"},"child":result["checkpoint"],"certificate":cp["certificate"]},"blocker":result["blocker"],"used":used}));}
 if !verifying{let cert=compact(rows,array(&result["checkpoint"],"beliefs")?)?;if array(&cert,"rootIndices")?.is_empty(){let mut empty=empty("no-cross-source-conclusion-within-bounds");empty["additionalCrossSourceProofsOutsidePreview"]=cert["additionalCrossSourceProofsOutsidePreview"].clone();return Ok(json!({"done":true,"result":empty,"used":used}));}return Ok(json!({"done":false,"checkpoint":{"phase":"verify","certificate":cert},"used":used}));}
 if result["verified"]!=true||result["sourceTruthIndependentlyEstablished"]!=false{return Err("E_EVIDENCE: independent conditional research proof replay missing".into());}
 let cert=&cp["certificate"];let mut out=empty("cross-source-conditional-derivations");out["independentlyReplayed"]=json!(true);out["crossSourceDerivations"]=json!(summarize(cert)?);out["certificate"]=cert.clone();out["additionalCrossSourceProofsOutsidePreview"]=cert["additionalCrossSourceProofsOutsidePreview"].clone();Ok(json!({"done":true,"result":out,"used":used}))
}
/// Recheck compact evidence and native proof, not untrusted status flags.
pub(super) fn validate(v:&Value,sources:&[Value],mut call:impl FnMut(&Value)->R<Value>)->R<()>{
 if v["schema"]!="asterion.control.cross-source-conditional-proof/1"||v["externalEffectsAuthorized"]!=false||v["sourceTruthIndependentlyEstablished"]!=false||v["sourceIndependenceEstablished"]!=false{return Err("E_SCOPE: native cross-source proof scope".into());}
 if v["independentlyReplayed"]==false&&v["crossSourceDerivations"]==json!([])&&v["certificate"].is_null(){return Ok(());}
 let cert=&v["certificate"];let w=array(cert,"witnesses")?;if w.len()>4096||array(cert,"beliefs")?.len()>512||array(cert,"rootIndices")?.len()>64||v["state"]!="cross-source-conditional-derivations"||v["independentlyReplayed"]!=true{return Err("E_RESOURCE: invalid retained native research certificate".into());}
 let _=leaf_index(sources,w)?;if json!(summarize(cert)?)!=v["crossSourceDerivations"]{return Err("E_INTEGRITY: retained cross-source conclusion changed".into());}let mut q=verify_request(cert)?;q["workGrant"]=json!(512);q["memoryBytes"]=json!(128u64<<20);if call(&q)?["verified"]!=true{return Err("E_EVIDENCE: retained independent research proof did not replay".into());}Ok(())
}
