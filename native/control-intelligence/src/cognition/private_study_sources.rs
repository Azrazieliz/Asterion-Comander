//! Local-only synthesis over existing recorded public captures and the exact
//! project documents chosen for this study. Nothing here opens a connection,
//! proposes a new URL, invents a credential, or claims authority to export.
//! The durable host separately checks live project/task/source leases.
use serde_json::{json,Value};use std::collections::BTreeSet;
type R<T>=Result<T,String>;
fn text<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.trim().is_empty()).ok_or_else(||format!("E_TYPE: private research source {k}"))}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|v|v.is_ascii_digit()||(b'a'..=b'f').contains(&v))}
fn pin(key:&str,v:&Value)->R<String>{asterion_store::operative::digest(key,v).map_err(|e|e.to_string())}
fn body(d:&Value)->R<Value>{let project=text(d,"project")?;let root=text(d,"retainedSourceRoot")?;let revision=text(d,"sourceRevision")?;let source=text(d,"sourceText")?;let sha=text(d,"sourceSha256")?;let name=text(d,"displayName")?;let exact=text(d,"documentScopeDigest")?;
 if d["visibility"]!="project-private"||project.len()>512||root.len()>2048||name.len()>1024||revision.len()>2048||!hex(exact)||sha!=asterion_store::persistence::hash(source.as_bytes()){return Err("E_INTEGRITY: exact locally retained study source".into());}
 Ok(json!({"project":project,"retainedSourceRoot":root,"sourceRevision":revision,"sourceSha256":sha,"displayName":name,"documentScopeDigest":exact,"scope":"local-only read of exact owner-selected project original; no outbound query, publication, or external effects"}))
}
fn project_row(d:&Value)->R<Value>{let metadata=body(d)?;let id=pin("control.private-study.project-original",&metadata)?;
 Ok(json!({"sourceKind":"reviewed-project-original","visibility":"project-private","project":metadata["project"],"displayName":metadata["displayName"],"documentScopeDigest":metadata["documentScopeDigest"],"retainedSourceRoot":metadata["retainedSourceRoot"],"sourceRoot":format!("private-study:{id}"),"sourceRevision":metadata["sourceRevision"],"sourceSha256":metadata["sourceSha256"],"sourceText":d["sourceText"],"receiptSha256":id,"receiptKind":"local-original-selection-not-a-worker-receipt","url":format!("Private project document: {}",metadata["displayName"].as_str().unwrap()),"citation":metadata["displayName"]}))
}
pub fn valid_source(r:&Value)->R<()> {if *r!=project_row(r)?{return Err("E_INTEGRITY: retained local study projection changed".into());}Ok(())}
/// v1 preserves the exact already-reviewed mixed-source contract. v2 allows
/// any nonempty composition of separately owner-selected retained studies and
/// documents without pretending a local document was captured from the web.
pub fn combine(q:&Value,public:&[Value],verified_receipts:&[Value])->R<(Vec<Value>,Vec<Value>,Value)>{
 let s=&q["localStudy"];let version=s["schema"].as_str().ok_or("E_SCOPE: local-only evidence study schema")?;
 let general=version=="asterion.control.project-local-evidence-study/2";
 if (!general&&version!="asterion.control.project-local-evidence-study/1")||s["additionalFetchAuthorized"]!=false||s["externalEffectsAuthorized"]!=false||s["publicationAuthorized"]!=false{return Err("E_SCOPE: local-only evidence study".into());}
 let project=text(s,"project")?;
 if s["originalPublicReceiptDigests"]!=json!(verified_receipts){return Err("E_EVIDENCE: exact retained public receipts required".into());}
 if general{
  let originals=s["publicStudies"].as_array().ok_or("E_SCOPE: selected retained public studies")?;
  let mut seen_tasks=BTreeSet::new();let mut seen_receipts=BTreeSet::new();let mut all=Vec::new();
  for original in originals{
   if !seen_tasks.insert(text(original,"originalPublicTaskId")?)||!hex(text(original,"originalPublicTaskResultSha256")?)||!hex(text(original,"originalPublicScopeSha256")?){return Err("E_EVIDENCE: distinct exact public result identities required".into());}
   for digest in original["originalPublicReceiptDigests"].as_array().filter(|v|!v.is_empty()).ok_or("E_EVIDENCE: original public receipt list")?{
    let pin=digest.as_str().filter(|v|hex(v)).ok_or("E_EVIDENCE: original public receipt digest")?;
    if !seen_receipts.insert(pin){return Err("E_EVIDENCE: repeated selected public receipt".into());}all.push(digest.clone());
   }
  }
  if all.as_slice()!=verified_receipts||public.is_empty()!=originals.is_empty(){return Err("E_EVIDENCE: exact selected public study receipt closure".into());}
 }else{
  text(s,"originalPublicTaskId")?;
  if !hex(text(s,"originalPublicTaskResultSha256")?)||!hex(text(s,"originalPublicScopeSha256")?)||verified_receipts.is_empty(){return Err("E_EVIDENCE: exact retained public result/receipts required".into());}
 }
 let selected=q["reviewedProjectOriginals"].as_array().filter(|v|(general||!v.is_empty())&&v.len()+public.len()>0&&v.len()+public.len()<=16).ok_or("E_RESOURCE: actual original source extent")?;
 let scopes=s["documentScopeDigests"].as_array().filter(|v|v.len()==selected.len()).ok_or("E_SCOPE: exact document scope set")?;
 let mut seen=BTreeSet::new();let mut complete=public.to_vec();let mut digests=verified_receipts.to_vec();
 for (n,doc) in selected.iter().enumerate(){if doc["project"]!=project||scopes[n]!=doc["documentScopeDigest"]||!seen.insert(text(doc,"retainedSourceRoot")?.to_owned()){return Err("E_SCOPE: selected project or original document changed".into());}let row=project_row(doc)?;digests.push(row["receiptSha256"].clone());complete.push(row);}
 let mut local=json!({"visibility":"project-private","originalPublicReceiptDigests":s["originalPublicReceiptDigests"],"project":project,"documentScopeDigests":scopes,"privateSourceTextNeverSentToWorkerByThisOperation":true,"additionalFetchAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 if general{local["localStudySchema"]=json!(version);local["publicStudies"]=s["publicStudies"].clone();}
 else{for field in ["originalPublicTaskId","originalPublicTaskResultSha256","originalPublicScopeSha256"]{local[field]=s[field].clone();}}
 Ok((complete,digests,local))
}

#[cfg(test)]
mod tests{
 use super::*;
 fn doc(root:&str)->Value{let source=format!("Original contents from {root}.");json!({"visibility":"project-private","project":"Demo","displayName":root,"retainedSourceRoot":root,"sourceRevision":"r1","sourceText":source,"sourceSha256":asterion_store::persistence::hash(source.as_bytes()),"documentScopeDigest":"a".repeat(64)})}
 fn review(studies:Vec<Value>,digests:Vec<Value>,docs:Vec<Value>)->Value{let scopes=docs.iter().map(|d|d["documentScopeDigest"].clone()).collect::<Vec<_>>();json!({"localStudy":{"schema":"asterion.control.project-local-evidence-study/2","project":"Demo","publicStudies":studies,"originalPublicReceiptDigests":digests,"documentScopeDigests":scopes,"additionalFetchAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false},"reviewedProjectOriginals":docs})}
 fn study(id:&str,digest:&str)->Value{json!({"originalPublicTaskId":id,"originalPublicTaskResultSha256":"b".repeat(64),"originalPublicScopeSha256":"c".repeat(64),"originalPublicReceiptDigests":[digest]})}
 #[test]fn local_composition_requires_no_dummy_public_capture(){let q=review(vec![],vec![],vec![doc("first"),doc("second")]);let(sources,receipts,scope)=combine(&q,&[],&[]).unwrap();assert_eq!(sources.len(),2);assert_eq!(receipts.len(),2);assert_eq!(scope["publicStudies"],json!([]));assert_ne!(sources[0]["sourceRoot"],sources[1]["sourceRoot"]);for source in &sources{valid_source(source).unwrap();}assert!(combine(&review(vec![],vec![],vec![]),&[],&[]).is_err());}
 #[test]fn captured_studies_retain_exact_separate_scope_without_private_document(){let a="d".repeat(64);let b="e".repeat(64);let receipts=vec![json!(a),json!(b)];let docs=vec![];let public=vec![json!({"sourceRoot":"public-a"}),json!({"sourceRoot":"public-b"})];let q=review(vec![study("a",&a),study("b",&b)],receipts.clone(),docs);let(sources,pins,scope)=combine(&q,&public,&receipts).unwrap();assert_eq!(sources,public);assert_eq!(pins,receipts);assert_eq!(scope["publicStudies"].as_array().unwrap().len(),2);assert!(combine(&q,&public,&[json!(a)]).is_err());let repeated=review(vec![study("a",&a),study("b",&a)],vec![json!(a),json!(a)],vec![]);assert!(combine(&repeated,&public,&[json!(a),json!(a)]).is_err());}
}
