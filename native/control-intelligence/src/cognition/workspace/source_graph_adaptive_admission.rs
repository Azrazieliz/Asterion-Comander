//! Resource-aware original source graph admission. Large reviewed scenes
//! must not be replaced entirely by an empty graph just because the legacy
//! extraction cannot fit all original facts into this quantum. Source
//! groups are prioritized but never interpreted as complete when deferred.
use super::*;
fn exact(f:&Fact,root:&str,time:Option<i64>)->bool{!f.atom.negative&&f.valid.contains(time)&&f.sources.len()==1&&f.sources[0]==root&&matches!(f.epistemic,Epistemic::Observed|Epistemic::Hypothesis)}
fn graph_support(f:&Fact)->bool{let p=f.atom.predicate.as_str();meaningful(p)||((p.starts_with("image_")||p.starts_with("local_ocr_")||p.starts_with("local_visual_")||p.starts_with("recording_")||p.starts_with("preview_"))&&["source_extent","source_sha","source_calibration","source_coordinate","source_clock","source_revision"].iter().any(|k|p.contains(k)))}
fn rank(f:&Fact,query:&BTreeSet<String>)->(usize,bool,bool){let overlap=f.atom.arguments.iter().filter_map(Value::as_str).flat_map(token).filter(|x|query.contains(x)).count();let measured=f.epistemic==Epistemic::Observed;let p=f.atom.predicate.as_str();let anchor=p.contains("box")||p.contains("bounds")||p.contains("clock")||p.contains("interval")||p.contains("presentation")||p.contains("original_source");(overlap,anchor,measured)}
fn row_pin(root:&str,f:&Fact)->String{asterion_store::persistence::hash(serde_json::to_string(&(root,f)).unwrap_or_default().as_bytes())}
/// A complete graph independently constructed under the same exact source,
/// objective and physical grant can be reused as the adaptive admission only
/// after its entire original eligible inventory passes the adaptive budget.
/// No partial selection, rank or source fact is manufactured by this receipt.
pub(super) fn completed_inventory_receipt(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["work"].as_u64().unwrap_or(10000);let count_limit=(work/2).min(memory/2048)as usize;let(mut raw_count,mut total,mut raw_bytes)=(0usize,0usize,0u64);
 for(root,rows)in s.evidence.original_visual_facts(){for f in rows{stop(c)?;if !exact(f,root,s.time){continue;}raw_count=raw_count.saturating_add(1);raw_bytes=raw_bytes.saturating_add(crate::cognition::workspace::serialized_extent(f)?.saturating_mul(8).saturating_add(256));if raw_count>count_limit||raw_bytes>memory/3{return Ok(None);}if graph_support(f){total=total.saturating_add(1);}}}
 Ok(Some(complete_receipt(raw_count,total,raw_bytes)))
}
fn complete_receipt(raw_count:usize,total:usize,raw_bytes:u64)->Value{json!({"actualOriginalEligibleSourceFactCount":raw_count,"actualSourceGraphCandidateFactCount":total,"actualDeferredMeaningfulSourceFactCount":0,"actualCompleteOriginalFactInventoryWithinGrant":true,"actualFullOriginalFactInventoryMaterialized":true,"actualOriginalSourceSerializedExtentEstimate":raw_bytes,"originalSourceEvidenceUnchanged":true})}
/// The exact source fact remains the provenance; selecting a subset does not
/// synthesize or revise facts. Round-robin source scope admission avoids
/// consuming the whole grant on the first attachment. Increasing resources
/// admits more evidence; deferred source inventories remain explicit.
pub(super) fn acquire(s:&Interaction,objective:&str,grant:&Value,c:&AtomicBool)->Result<(Option<Graph>,Value),String>{
 let input=s.evidence.original_visual_facts().collect::<Vec<_>>();
 let (mut graph,receipt)=acquire_rows(&input,s.time,objective,grant,c)?;
 if let Some(g)=graph.as_mut(){source_document_spatial_claims::append_original_text_spans(g,s,c)?;}
 Ok((graph,receipt))
}
/// Exact original candidate projections and authenticated dialogue use the
/// same grant-aware admission. An oversized scope cannot block all other
/// sources, and the explicit deferred inventory prevents false completeness.
pub(super) fn acquire_rows(input:&[(&str,&[Fact])],time:Option<i64>,objective:&str,grant:&Value,c:&AtomicBool)->Result<(Option<Graph>,Value),String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["work"].as_u64().unwrap_or(10000);let count_limit=(work/2).min(memory/2048)as usize;
 let q=terms(objective);let mut total=0usize;let mut inventories=Vec::new();let mut raw_count=0usize;let mut raw_bytes=0u64;
 for(root,rows)in input{
  let mut valid_rows=Vec::new();
  for f in *rows{
   stop(c)?;if !exact(f,root,time){continue;}raw_count=raw_count.saturating_add(1);
   let size=crate::cognition::workspace::serialized_extent(f)?.saturating_mul(8).saturating_add(256);raw_bytes=raw_bytes.saturating_add(size);
   if graph_support(f){valid_rows.push((f,size));}
  }
  total=total.saturating_add(valid_rows.len());inventories.push((*root,valid_rows));
 }
 if raw_count<=count_limit&&raw_bytes<=memory/3{
  if let Some(g)=build_facts(input.iter().map(|(r,f)|(*r,*f)),time,objective,grant,c)?{
   return Ok((Some(g),complete_receipt(raw_count,total,raw_bytes)));
  }
 }
 for(_,valid_rows)in &mut inventories{valid_rows.sort_by_key(|(f,_)|std::cmp::Reverse(rank(f,&q)));}
 let mut picked=vec![Vec::<Fact>::new();inventories.len()];let mut at=vec![0usize;inventories.len()];let mut deferred_first=vec![None::<String>;inventories.len()];let mut remaining=count_limit;let mut bytes=0u64;
 loop{
  let mut progress=false;
  for(i,(_,rows))in inventories.iter().enumerate(){
   stop(c)?;let Some((f,size))=rows.get(at[i])else{continue;};
   if remaining==0{break;}
   at[i]+=1;progress=true;
   // Continue scanning other complete original evidence, not just the first
   // over-large record. Retain the actual omitted fact identity explicitly.
   if bytes.saturating_add(*size)>memory/4{if deferred_first[i].is_none(){deferred_first[i]=Some(f.id.clone());}continue;}
   remaining-=1;bytes+=*size;picked[i].push((*f).clone());
  }
  if remaining==0||!progress{break;}
 }
 let mut scopes=Vec::new();let mut deferred=0usize;
 for(i,(root,rows))in inventories.iter().enumerate(){
  let n=rows.len().saturating_sub(picked[i].len());deferred=deferred.saturating_add(n);
  let admitted=picked[i].iter().map(|f|json!({"actualOriginalSourceFactId":f.id,"actualExactSourceFactDigest":row_pin(root,f)})).collect::<Vec<_>>();
  let first=deferred_first[i].as_deref().and_then(|id|rows.iter().find(|(f,_)|f.id==id)).or_else(||rows.get(at[i]));
  let frontier=first.map(|(f,_)|json!({"actualNextDeferredOriginalSourceFactId":f.id,"actualNextDeferredOriginalSourceFactDigest":row_pin(root,f),"actualRemainingOriginalSourceCandidates":n}));
  scopes.push(json!({"actualOriginalSourceRoot":root,"actualOriginalMeaningfulFactCount":rows.len(),"actualAdmittedOriginalSourceFactCount":picked[i].len(),"actualAdmittedExactOriginalSourceFactPins":admitted,"actualOriginalSourceFrontier":frontier,"actualSourceScopeComplete":n==0}));
 }
 let rows=inventories.iter().enumerate().map(|(i,(root,_))|(*root,picked[i].as_slice()));
 let graph=build_facts(rows,time,objective,grant,c)?;
 let report=json!({"schema":"asterion.control.adaptive-original-perceptual-graph-admission/1","actualOriginalEligibleSourceFactCount":raw_count,"actualSourceGraphCandidateFactCount":total,"actualAdmittedMeaningfulSourceFactCount":picked.iter().map(Vec::len).sum::<usize>(),"actualDeferredMeaningfulSourceFactCount":deferred,"actualCompleteOriginalFactInventoryWithinGrant":deferred==0,"actualFullOriginalFactInventoryMaterialized":false,"actualResourceFairOriginalSourceScopes":scopes,"actualOriginalSourceSelectionMemoryBytes":bytes,"actualOriginalSourceCandidateAdmissionWorkRemaining":remaining,"sourceProjectionRelevanceNotSourceTruth":true,"unadmittedOriginalFactsDoNotDisproveSceneRelation":true,"rawMediaOrSourcePayloadRetainedByReceipt":false,"newCaptureOrExecutionAuthorized":false});
 Ok((graph,report))
}
