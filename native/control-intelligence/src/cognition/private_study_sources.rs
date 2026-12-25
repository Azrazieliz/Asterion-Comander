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
pub(super) fn valid_source(r:&Value)->R<()> {if *r!=project_row(r)?{return Err("E_INTEGRITY: retained local study projection changed".into());}Ok(())}
pub(super) fn combine(q:&Value,public:&[Value],verified_receipts:&[Value])->R<(Vec<Value>,Vec<Value>,Value)>{
 let s=&q["localStudy"];if s["schema"]!="asterion.control.project-local-evidence-study/1"||s["additionalFetchAuthorized"]!=false||s["externalEffectsAuthorized"]!=false||s["publicationAuthorized"]!=false{return Err("E_SCOPE: local-only evidence study".into());}let project=text(s,"project")?;let retained=text(s,"originalPublicTaskId")?;if !hex(text(s,"originalPublicTaskResultSha256")?)||!hex(text(s,"originalPublicScopeSha256")?)||s["originalPublicReceiptDigests"]!=json!(verified_receipts)||verified_receipts.is_empty(){return Err("E_EVIDENCE: exact retained public result/receipts required".into());}
 let selected=q["reviewedProjectOriginals"].as_array().filter(|v|!v.is_empty()&&v.len()+public.len()<=16).ok_or("E_RESOURCE: actual original source extent")?;let scopes=s["documentScopeDigests"].as_array().filter(|v|v.len()==selected.len()).ok_or("E_SCOPE: exact document scope set")?;
 let mut seen=BTreeSet::new();let mut complete=public.to_vec();let mut digests=verified_receipts.to_vec();for (n,doc) in selected.iter().enumerate(){if doc["project"]!=project||scopes[n]!=doc["documentScopeDigest"]||!seen.insert(text(doc,"retainedSourceRoot")?.to_owned()){return Err("E_SCOPE: selected project or original document changed".into());}let row=project_row(doc)?;digests.push(row["receiptSha256"].clone());complete.push(row);}
 let local=json!({"visibility":"project-private","originalPublicTaskId":retained,"originalPublicTaskResultSha256":s["originalPublicTaskResultSha256"],"originalPublicScopeSha256":s["originalPublicScopeSha256"],"originalPublicReceiptDigests":s["originalPublicReceiptDigests"],"project":project,"documentScopeDigests":scopes,"privateSourceTextNeverSentToWorkerByThisOperation":true,"additionalFetchAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 Ok((complete,digests,local))
}
