//! Bounded recovery of a previously unread original question. Use the actual
//! native dependency tree and previously acquired lexical relations/entities.
//! No target/expected answer or supported tuple is supplied to the reader.
//! Only simple active, present, English questions with full token coverage
//! and one exact two-place source relation qualify; all other roles abstain.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
fn norm(s:&str)->String{s.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")}
fn spans(original:&str,nodes:&[Value])->Option<()>{
 let mut pos=0;for n in nodes{let s=n["byteSpan"][0].as_u64()? as usize;let e=n["byteSpan"][1].as_u64()? as usize;if s<pos||s>=e||!original.get(pos..s)?.trim().is_empty()||Some(original.get(s..e)?)!=n["surface"].as_str(){return None;}pos=e;}original.get(pos..)?.trim().is_empty().then_some(())
}
pub(super) fn read(original:&str,graph:&Value,k:&Value)->Option<Value>{
 let ns=graph["tokens"].as_array()?;if ns.len()>64||!original.trim_end().ends_with('?')||graph["originalSha256"]!=asterion_store::persistence::hash(original.as_bytes()){return None;}spans(original,ns)?;
 let root=ns.iter().find(|t|t["head"]==0&&t["partOfSpeech"]=="VERB"&&t["relation"]=="root")?;let id=root["id"].as_u64()?;let predicate=norm(root["surface"].as_str()?);
 let mut ents:BTreeMap<String,BTreeSet<String>>=BTreeMap::new();let mut arities=BTreeSet::new();
 for a in k["bases"].as_array()?.iter().map(|f|&f["atom"]).chain(k["rules"].as_array()?.iter().flat_map(|r|r["premises"].as_array().into_iter().flatten().chain(std::iter::once(&r["conclusion"])))){
  let args=a["arguments"].as_array()?;if a["predicate"].as_str()==Some(&predicate){arities.insert(args.len());}
  for term in args.iter().filter_map(Value::as_str){ents.entry(norm(term)).or_default().insert(term.into());}
 }
 if arities!=BTreeSet::from([2usize]){return None;}
 let (mut subj,mut obj,mut aux,mut neg,mut punct)=(None,None,None,None,None);let mut attached=Vec::new();
 for n in ns{if n["id"]==id{continue;}let tag=n["partOfSpeech"].as_str()?;let rel=n["relation"].as_str()?;let surface=norm(n["surface"].as_str()?);
  if n["head"]!=id{if matches!(rel,"flat"|"flat:name"|"compound")&&matches!(tag,"PROPN"|"NOUN"){attached.push(n);continue;}return None;}
  match (rel,tag){("nsubj","PROPN"|"NOUN"|"PRON") if subj.is_none()=>subj=Some(n),("obj"|"iobj","PROPN"|"NOUN"|"PRON") if obj.is_none()=>obj=Some(n),("aux","AUX") if aux.is_none()&&matches!(surface.as_str(),"do"|"does")=>aux=Some(n),("advmod"|"neg","PART"|"ADV") if neg.is_none()&&surface=="not"=>neg=Some(n),("punct","PUNCT") if punct.is_none()&&surface=="?"=>punct=Some(n),_=>return None}
 }
 let (subject,object,aux,punct)=(subj?,obj?,aux?,punct?);
 let role=|node:&Value|->Option<(String,Value)>{let mut parts=vec![node];parts.extend(attached.iter().copied().filter(|n|n["head"]==node["id"]));parts.sort_by_key(|n|n["id"].as_u64());if !parts.windows(2).all(|p|p[0]["id"].as_u64().zip(p[1]["id"].as_u64()).is_some_and(|(a,b)|a+1==b)){return None;}let a=parts.first()?["byteSpan"][0].as_u64()? as usize;let b=parts.last()?["byteSpan"][1].as_u64()? as usize;let labels=ents.get(&norm(original.get(a..b)?))?;if labels.len()!=1{return None;}Some((labels.first()?.clone(),json!([a,b])))};
 if attached.iter().any(|n|n["head"]!=subject["id"]&&n["head"]!=object["id"]){return None;}
 let (a,ss)=role(subject)?;let(b,os)=role(object)?;if !(aux["byteSpan"][1].as_u64()?<=ss[0].as_u64()?&&ss[1].as_u64()?<=root["byteSpan"][0].as_u64()?&&root["byteSpan"][1].as_u64()?<=os[0].as_u64()?&&os[1].as_u64()?<=punct["byteSpan"][0].as_u64()?){return None;}
 if neg.is_some_and(|n|n["byteSpan"][0].as_u64()<ss[1].as_u64()||n["byteSpan"][1].as_u64()>root["byteSpan"][0].as_u64()){return None;}
 Some(json!({"meaning":{"act":"query","atoms":[{"predicate":predicate,"arguments":[a,b],"negative":neg.is_some()}]},"scope":"unique native dependency subject/complement plus exactly owned corpus relation arity and entity names, all original words consumed; independent semantic equivalence not established","nativeStructureRevision":graph["modelRevision"],"originalSha256":graph["originalSha256"],"subjectSpan":ss,"predicateSpan":root["byteSpan"],"complementSpan":os,"grammaticalAuxiliarySpan":aux["byteSpan"],"negativeMarkerSpan":neg.map(|n|&n["byteSpan"]),"exactQuestionMarkSpan":punct["byteSpan"],"complementRelation":object["relation"],"completeTokenCoverage":true,"externalEffectsAuthorized":false}))
}
