// Read-only, lazy original-source hypothesis frontier. This is intentionally
// included within the original TS/C-family compiler binding so source spans,
// exact byte digests, declaration reachability and public re-link semantics
// are identical to the existing eager IR frontier. Materialize one actual
// source candidate per renewable request, not the entire combinatorial set.
pub(super) fn portable_source_plans(snapshot:&Value,original:&Value,memory:u64,c:&AtomicBool)->R<Vec<Value>>{
 let lang=original["entry"]["language"].as_str().unwrap_or("");if !foreign_language(lang){return Ok(vec![]);}
 let sites=sites(snapshot,original)?;let mut plans=vec![];let mut held=0u64;for site in sites.iter().take(32){for after in &site.alternatives{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source hypothesis design".into());}
  let row=json!({"lazyOriginalSourceTokens":[token(site,after)],"originalProgramDigest":original["programDigest"],"sourceEditDepth":1});
  held=held.saturating_add(resident_bytes(&row)?.saturating_mul(4));if held>memory/3{return Err("E_RESOURCE: native source hypothesis descriptors".into());}plans.push(row);
 }} Ok(plans)
}
pub(super) fn portable_source_materialize(snapshot:&Value,original:&Value,plan:&Value,memory:u64,c:&AtomicBool)->R<(Value,Value,Value)>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source hypothesis materialization".into());}
 let lang=original["entry"]["language"].as_str().ok_or("E_SCOPE: original language unavailable")?;if !foreign_language(lang)||original["programDigest"]!=plan["originalProgramDigest"]{return Err("E_REVISION: original source hypothesis input changed".into());}
 let tokens=plan["lazyOriginalSourceTokens"].as_array().filter(|x|x.len()==1).ok_or("E_CHECKPOINT: single-depth source hypothesis")?;
 let t=&tokens[0];if !sites(snapshot,original)?.iter().any(|s|s.alternatives.iter().any(|a|token(s,a)==*t)){return Err("E_SCOPE: original reached token and admitted alternative required".into());}
 let(revised,edits)=apply_tokens(snapshot,tokens,lang)?;let linked=repository::import(&json!({"snapshot":revised,"entry":original["entry"],"grant":{"memoryBytes":memory}}),c)?;
 if linked["programDigest"]==original["programDigest"]||!linked["program"].is_object()||linked["entry"]!=original["entry"]{return Err("E_EVIDENCE: isolated source hypothesis did not change the actual original public program".into());}
 let edit=&edits[0];let proposal=json!({"schema":"asterion.control.lazy-original-source-proposal/1","state":"source-proposed","sourcePath":edit["path"],"beforeSha256":edit["beforeSha256"],"afterSha256":edit["afterSha256"],"replacementSource":edit["replacementSource"],"sourceEdits":edits,"originalPublicEntry":original["entry"],"language":lang,"minimalSourceTokenEdits":true,"nativeAuthoredSource":true,"sourceClosureDerivedCandidate":true,"actualCallerRelinkExactProgramDigest":false,"independentFrozenProgramDigestComparison":false,"actualCallerRelinkedProgramDigest":linked["programDigest"],"actualIsolatedSourceRelinked":true,"originalSnapshotModified":false,"publicationAuthorized":false,"hostCompilerQualificationPending":true});Ok((revised,proposal,linked))
}
