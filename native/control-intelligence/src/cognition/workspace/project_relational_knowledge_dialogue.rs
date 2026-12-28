//! Previously acquired conditional relational mechanisms can derive new
//! current source-role implications. Mapping is frozen using fresh source
//! construction episodes only; assessment sources cannot choose a mapping.
//! Repeated successful transfers retain a source-bound, value-free method.
use super::*;
type R<T>=Result<T,String>;
const MEMORY:&str="sourceQualifiedRelationalTransferMemory";
const SCHEMA:&str="asterion.control.source-qualified-relational-transfer-memory/1";
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn words(s:&str)->BTreeSet<String>{s.split(|c:char|!c.is_alphanumeric()).filter(|w|w.len()>2).map(str::to_lowercase).collect()}
fn pins(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn lineage(row:&Value)->BTreeSet<String>{let mut p=pins(&row["originalIndependentWitnessSha256s"]);if let Some(d)=row["sourceSha256"].as_str(){p.insert(d.into());}p}
fn sealed(v:&Value)->bool{v["digest"]==sha(&v["body"].to_string())}
fn seal(body:Value)->Value{json!({"body":body,"digest":sha(&body.to_string())})}
fn scoped_records(s:&Interaction)->Vec<Value>{
 let project=super::meaning_context::project_identity(s);
 s.discourse[MEMORY].as_array().into_iter().flatten().filter(|v|sealed(v)&&v["body"]["schema"]==SCHEMA&&v["body"]["projectIdentity"]==json!(project)&&v["body"]["historicalValuesRetained"]==false&&v["body"]["externalEffectsAuthorized"]==false&&sealed(&v["body"]["method"])).cloned().collect()
}
fn local_pin(r:&Value)->Value{
 let b=&r["body"];let proofs=&b["qualificationProofs"];let roots=proofs.as_array().into_iter().flatten().flat_map(|p|pins(&p["sourceDependencies"])).collect::<BTreeSet<_>>();
 let content=proofs.as_array().into_iter().flatten().flat_map(|p|pins(&p["originalContentPins"])).collect::<BTreeSet<_>>();
 json!({"artifactDigest":b["method"]["digest"],"sourceDependencies":roots,"originalSourceContentPins":content,"actualLocallySourceQualifiedConditionalMethod":true,"actualOriginalScopeMemoryDigest":r["digest"],"externalEffectsAuthorized":false})
}
/// Original source partition by immutable source identity/lineage, never
/// by observed target labels or a method's eventual outcome.
fn partition(observed:&[Value],historic_roots:&BTreeSet<String>,historic_pins:&BTreeSet<String>)->(BTreeSet<String>,BTreeSet<String>){
 let mut rows=observed.iter().filter(|r|r["originalSourceSelected"]==true&&r["sourceId"].as_str().is_some_and(|id|!historic_roots.contains(id))&&!lineage(r).is_empty()&&lineage(r).is_disjoint(historic_pins)).collect::<Vec<_>>();
 rows.sort_by_key(|r|(r["sourceSha256"].as_str().unwrap_or("").to_owned(),r["sourceId"].as_str().unwrap_or("").to_owned()));
 let mut used=BTreeSet::new();let mut fit=BTreeSet::new();let mut eval=BTreeSet::new();
 for r in rows{let Some(id)=r["sourceId"].as_str()else{continue;};let content=lineage(r);if !used.is_disjoint(&content){continue;}used.extend(content);
  if fit.is_empty(){fit.insert(id.to_owned());}else{eval.insert(id.to_owned());}
 }
 if eval.is_empty(){eval=std::mem::take(&mut fit);}
 (fit,eval)
}
fn retain(s:&mut Interaction,results:&[Value],memory:u64)->R<()>{
 let project=super::meaning_context::project_identity(s);let mut old=scoped_records(s);let old_extent=old.iter().map(|r|serialized_extent(r).unwrap_or(u64::MAX).saturating_mul(8)).fold(0u64,u64::saturating_add);let mut extent=old_extent;
 for row in results{
  let study=&row["actualCurrentFreshSourceRoleAnalysis"];if !sealed(study){continue;}let transfer=&study["body"]["freshRelationRoleTransfer"];
  let method=&transfer["actualCurrentSourceQualifiedTransferredAbstraction"];
  if transfer["freshIndependentSupportEstablished"]!=true||transfer["actualIndependentAssessmentOutcomesUsedToSelectMapping"]!=false||!sealed(method)||method["body"]["historicalValuesRetained"]!=false{continue;}
  let fit=pins(&transfer["actualConstructionSourceContentPins"]);let held=pins(&transfer["actualIndependentAssessmentSourceContentPins"]);if fit.is_empty()||held.is_empty()||!fit.is_disjoint(&held){continue;}
  let mut roots=pins(&row["retainedMethodPin"]["sourceDependencies"]);roots.extend(pins(&study["body"]["sourceDisjointFitSources"]));roots.extend(pins(&study["body"]["sourceDisjointAssessmentSources"]));
  let mut contents=pins(&row["retainedMethodPin"]["originalSourceContentPins"]);contents.extend(fit.iter().cloned());contents.extend(held.iter().cloned());
  let proof=json!({"actualOriginalTransferAssessmentDigest":study["digest"],"actualOriginalFrozenMappingScopeDigest":transfer["actualFrozenConstructionMappingScopeDigest"],
   "actualPriorQualifiedMethodDigest":row["retainedMethodDigest"],"actualConstructionSourceContentPins":fit,"actualIndependentAssessmentSourceContentPins":held,
   "actualIndependentObservedSupportCount":transfer["freshSourceComparison"]["supportingOriginalEpisodeCount"],
   "actualIndependentObservedCompetingRelationCount":transfer["freshSourceComparison"]["observedAlternativeDirectRelationEpisodeCount"],
   "actualIndependentOriginalSupportingEpisodes":transfer["freshSourceComparison"]["supportingOriginalEpisodes"].as_array().into_iter().flatten().map(|r|json!({"sourceId":r["sourceId"],"sourceSha256":r["sourceSha256"],"episodeDigest":r["episodeDigest"]})).collect::<Vec<_>>(),
   "actualIndependentOriginalCompetingEpisodes":transfer["freshSourceComparison"]["alternativeOriginalEpisodes"].as_array().into_iter().flatten().map(|r|json!({"sourceId":r["sourceId"],"sourceSha256":r["sourceSha256"],"episodeDigest":r["episodeDigest"]})).collect::<Vec<_>>(),
   "sourceDependencies":roots,"originalContentPins":contents,"historicalValuesRetained":false,"causalTruthEstablished":false,"externalEffectsAuthorized":false});
  if let Some(record)=old.iter_mut().find(|r|r["body"]["method"]["digest"]==method["digest"]){
   let mut b=record["body"].clone();let proofs=b["qualificationProofs"].as_array_mut().ok_or("E_INTEGRITY: local relational transfer qualification receipts")?;
   if !proofs.iter().any(|r|r["actualOriginalTransferAssessmentDigest"]==proof["actualOriginalTransferAssessmentDigest"]){proofs.push(proof);}
   let candidate=seal(b);let prior=serialized_extent(record)?.saturating_mul(8);let next=serialized_extent(&candidate)?.saturating_mul(8);if extent.saturating_sub(prior).saturating_add(next)<=memory/8{extent=extent.saturating_sub(prior).saturating_add(next);*record=candidate;}
  }else{let record=seal(json!({"schema":SCHEMA,"projectIdentity":project,"method":method,"qualificationProofs":[proof],"historicalValuesRetained":false,"externalEffectsAuthorized":false}));let size=serialized_extent(&record)?.saturating_mul(8);if extent.saturating_add(size)<=memory/8{extent=extent.saturating_add(size);old.push(record);}}
 }
 // Preserve prior validated records; never replace by a similar-looking
 // role graph. Bounded transport only, not a count of retained competencies.
 if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[MEMORY]=json!(old);Ok(())
}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{
 let mut rows=vec![];for record in scoped_records(s){let mut b=record["body"].clone();if let Some(proofs)=b["qualificationProofs"].as_array_mut(){proofs.retain(|p|pins(&p["sourceDependencies"]).is_disjoint(removed));if !proofs.is_empty(){rows.push(seal(b));}}}json!(rows)
}
/// Evaluate on actual current fresh source relations. Independently
/// qualified local methods and exact host-retained methods compete as
/// hypotheses; old values do not become current observations.
pub(super) fn evaluate(s:&mut Interaction,objective:&str,observations:&Value,scopes:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 let observed=observations.as_array().cloned().unwrap_or_default();if observed.is_empty(){return Ok(json!([]));}
 let intent=words(objective);let mut inventory=Vec::<(String,Value,Value)>::new();
 for(name,method)in s.project_competence_catalog["methods"].as_object().into_iter().flatten(){
  if let Some(pin)=s.project_competence_catalog["methodPins"].as_array().into_iter().flatten().find(|p|p["artifactDigest"]==method["digest"]){
   inventory.push((name.clone(),method.clone(),pin.clone()));
  }
 }
 for row in scoped_records(s){let method=row["body"]["method"].clone();let name=format!("local-qualified-relation:{}",method["digest"].as_str().unwrap_or(""));inventory.push((name,method,local_pin(&row)));}
 let mut methods=Vec::new();for(name,method,pin)in inventory{
  let b=&method["body"];if b["schema"]!="asterion.control.relational-discriminative-abstraction/1"||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||!sealed(&method){continue;}
  let historic=pins(&pin["originalSourceContentPins"]);let roots=pins(&pin["sourceDependencies"]);if historic.is_empty()||roots.is_empty(){continue;}
  let (fit,eval)=partition(&observed,&roots,&historic);if eval.is_empty(){continue;}
  let roles=["leftRole","rightRole","predictedObservedDirectRole"].iter().filter_map(|k|b[*k].as_str()).flat_map(words).collect::<BTreeSet<_>>();
  let rank=roles.intersection(&intent).count();methods.push((rank,name,method,pin,fit,eval));
 }
 methods.sort_by(|a,b|b.0.cmp(&a.0));let mut results=Vec::new();if methods.is_empty(){return Ok(json!(results));}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant.get("work").or_else(||grant.get("steps")).and_then(Value::as_u64).unwrap_or(10000);
 let graph=match crate::cognition::research_evidence_graph::study(&json!({"objective":objective,"sourceObservations":observations,"sourceScopes":scopes,"externalEffectsAuthorized":false,"grant":grant}),c){
   Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_SCOPE")||e.starts_with("E_TYPE")=>return Ok(json!(results)),Err(e)=>return Err(e)};
 let mut consumed=0u64;let mut extent=0u64;let mut deferred=0usize;
 for(_,name,method,pin,fit,eval)in methods{
  if c.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: current fresh project knowledge relation".into());}
  // Fair actual source graph workload, no fixed number of prior methods.
  let quantum=(graph["body"]["attributedDirectedRelations"].as_array().map_or(0,Vec::len)as u64).saturating_mul(4).max(64);
  if consumed.saturating_add(quantum)>work/2{deferred+=1;continue;}consumed=consumed.saturating_add(quantum);
  let mut local_grant=grant.clone();local_grant["work"]=json!(quantum);local_grant["memoryBytes"]=json!(memory/2);
  let q=json!({"objective":objective,"sourceObservations":observations,"sourceScopes":scopes,"fitSourceIds":fit,
     "evaluationSourceIds":eval,"transferAbstraction":method,"actualAutoSelectUniquelyGroundedTransfer":true,
     "actualApplyPreviouslyQualifiedExactRoleWithoutFreshQualification":true,"skills":{},"grant":local_grant,"externalEffectsAuthorized":false});
  let qualification=match crate::cognition::knowledge_revision::revise_from_current_graph(&q,&graph,c){
    Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_SCOPE")||e.starts_with("E_TYPE")=>{deferred+=1;continue;},Err(e)=>return Err(e)};
  // Transport compact verification body rather than a second entire current
  // source graph in every method receipt.
  let compact=json!({"body":qualification["body"],"digest":qualification["digest"],"externalEffectsAuthorized":false});
  let row=json!({"retainedProjectRelationMethod":name,"retainedMethodDigest":method["digest"],"retainedMethodPin":pin,
    "actualCurrentFreshSourceRoleAnalysis":compact,"distinctFreshSourceContentFromHistoricalMethod":true,"historicalValuesOrAuthorityReused":false,
    "causalTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false});
  let size=serialized_extent(&row)?.saturating_mul(8);if extent.saturating_add(size)>memory/4{deferred+=1;continue;}extent=extent.saturating_add(size);results.push(row);
 }
 retain(s,&results,memory)?;
 if deferred>0{results.push(json!({"actualRetainedRelationTransferDeferredCandidateCount":deferred,"actualCurrentResourceBoundedAssessmentIncomplete":true,"externalEffectsAuthorized":false}));}
 Ok(json!(results))
}
pub(super) fn dependencies(rows:&Value)->Vec<String>{
 rows.as_array().into_iter().flatten().flat_map(|r|r["retainedMethodPin"]["sourceDependencies"].as_array().into_iter().flatten())
  .filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>().into_iter().collect()
}
fn literal(v:&Value)->String{v.as_str().map(str::to_owned).unwrap_or_else(||v.to_string())}
pub(super) fn summary(rows:&Value)->String{
 let mut text=String::new();
 for r in rows.as_array().into_iter().flatten(){
  if let Some(n)=r["actualRetainedRelationTransferDeferredCandidateCount"].as_u64(){text.push_str(&format!(" {n} retained relation methods remain deferred under this source allocation."));continue;}
  let name=r["retainedProjectRelationMethod"].as_str().unwrap_or("retained relation method");
  let transfer=&r["actualCurrentFreshSourceRoleAnalysis"]["body"]["freshRelationRoleTransfer"];
  if transfer["freshIndependentSupportEstablished"]==true{
   let comparison=&transfer["freshSourceComparison"];
   text.push_str(&format!(" Fresh original observations also support the retained relation method {name} in {} observed episodes; {} competing direct-relation episodes were observed. This does not establish causality.",
     comparison["supportingOriginalEpisodeCount"],comparison["observedAlternativeDirectRelationEpisodeCount"]));
  }else if transfer["mappingChoices"].as_array().is_some_and(|a|!a.is_empty()){
   text.push_str(&format!(" The retained method {name} has candidate fresh role correspondences, but their meaning needs review."));
  }else if transfer["state"]!="previously-qualified-exact-role-source-conditional-reapplication"&&transfer.is_object(){text.push_str(&format!(" The retained method {name} has not gained independent support from these fresh observations."));}
  if transfer["freshIndependentSupportEstablished"]==true||transfer["state"]=="previously-qualified-exact-role-source-conditional-reapplication"{
   let predictions=&transfer["freshSourceComparison"]["actualConditionalSourceRelationPredictions"];
   for p in predictions.as_array().into_iter().flatten().take(3){text.push_str(&format!(" From the observed path through {}, the retained procedure proposes that {} may have the relation {} to {}. The direct relation has not been measured.",
      literal(&p["actualCurrentIntermediateEntity"]),literal(&p["actualCurrentSourceEntity"]),literal(&p["actualConditionalPredictedDirectRelation"]),literal(&p["actualCurrentTargetEntity"])));}
  }
 }
 text
}
