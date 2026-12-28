//! Whole-message source-grounded discourse organization, then independently
//! acquired structural realization. Preserve actual proofs, distinctions
//! between direct and related context, all contradiction qualifiers, negative
//! propositions, and every individual fallback when grammar fails to merge.
use super::*;
fn surfaced(atom:&Value,s:&Interaction)->Value{let mut a=atom.clone();if let Some(name)=atom["arguments"][0].as_str(){a["displaySubject"]=json!(addressed(s,name));}if let Some(name)=atom["arguments"][1].as_str(){a["displayObject"]=json!(addressed(s,name));}a}
pub(super) fn paragraphs(s:&Interaction,claims:&[Value],topic:Option<&str>,grant:&Value,cancel:&AtomicBool)->Result<Option<(Vec<(bool,String)>,Value)>,String>{
 if claims.is_empty(){return Ok(None);}let budget=grant["work"].as_u64().unwrap_or(0);let Some(plan)=control_language_structure::proof_discourse::plan_with_work(claims,topic,budget/8)else{return Ok(None);};
 let mut available=budget.saturating_sub(plan["actualAdjacencyComparisons"].as_u64().unwrap_or(0));let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let model=if s.language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>Some(m),Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)}}else{None};
 let mut paragraphs=vec![];let mut segments=vec![];let mut emitted=BTreeSet::new();let(mut attempts,mut covered,mut groups_attempted)=(0u64,0usize,0usize);let mut profile=Value::Null;
 for group in plan["groups"].as_array().into_iter().flatten(){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native coherent response".into());}let ids=group["sourceClauseIndices"].as_array().into_iter().flatten().map(|x|x.as_u64().and_then(|i|usize::try_from(i).ok()).filter(|&i|i<claims.len())).collect::<Option<Vec<_>>>().ok_or("E_STATE: source discourse clause identity")?;
  let mut sentences=vec![];
  // Every original claim remains in this paragraph; optional native
  // composition spends the remaining work, never changes evidence scope.
  let mut offset=0usize;
  while offset<ids.len(){
   let width=(ids.len()-offset).min((available/128).max(1)as usize);
   let mut exact_group=None;
   if width>1&&group["canAttemptVerifiedSurfaceComposition"]==true{
    let mut n=width;
    while n>1&&available>=256{
     let candidates=&ids[offset..offset+n];
     let rows=candidates.iter().map(|&i|{
      let r=&claims[i];let receipt=r.get("actualNativeScopeSurface").or_else(||r.get("surface"))?;
      if receipt["meaning"]["atoms"][0]!=r["atom"]||receipt["text"].as_str()!=r["text"].as_str()||receipt["actualSourceLanguageFallback"]==true{return None;}Some(receipt)
     }).collect::<Option<Vec<_>>>();
     if let Some(rows)=rows{
      let mut local_grant=grant.clone();local_grant["work"]=json!(available);
      let witness=json!({"kind":"coordinated-original-proved-claims","direct":group["direct"],"originalClaimIndices":candidates,"actualNoNewCausalRelation":true});
      let result=super::multilingual_discourse::compose_group(s,&rows,super::multilingual_discourse::Relation::All,&witness,&local_grant,cancel)?;
      available=available.saturating_sub(result.work);
      if let Some(surface)=result.surface{exact_group=Some((n,surface));break;}
     }
     n/=2;
    }
   }
   if let Some((n,mut surface))=exact_group{
    let indices=&ids[offset..offset+n];let text=surface["text"].as_str().ok_or("E_STATE: source-composed paragraph text")?.to_owned();
    for &i in indices{if !emitted.insert(i){return Err("E_STATE: duplicate source claim in rhetoric".into());}covered+=1;}
    surface["edgeIndices"]=json!(indices);surface["originalVerifiedSourceClaims"]=json!(indices.iter().map(|&i|claims[i].clone()).collect::<Vec<_>>());attempts+=surface["actualSurfaceCandidatesAttempted"].as_u64().unwrap_or(0);segments.push(surface);sentences.push(text);offset+=n;continue;
   }
   // The existing independently qualified English relational synthesis
   // remains available. Its own legacy search has a bounded component
   // size, not a limit on overall response coverage.
   let chunk=&ids[offset..offset+width.min(12)];offset+=chunk.len();
   let mut local=BTreeSet::new();let mut outputs=vec![];
   if let Some(model)=model.filter(|_|chunk.len()>1&&group["canAttemptVerifiedSurfaceComposition"]==true&&available>=512){
    groups_attempted+=1;available=available.saturating_sub(512);let relations=chunk.iter().map(|&i|surfaced(&claims[i]["atom"],s)).collect::<Vec<_>>();
    let result=match control_language_structure::relational_surface_synthesis::synthesize(model,&relations,memory/2,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>Value::Null};
    if result.is_object(){attempts+=result["surfaceCandidatesAttempted"].as_u64().unwrap_or(0);if profile.is_null(){profile=result.clone();}}
    let mut tentative=vec![];let mut valid=true;
    for seg in result["segments"].as_array().into_iter().flatten(){
     let raw=seg["edgeIndices"].as_array().into_iter().flatten().filter_map(Value::as_u64).map(|i|i as usize).collect::<Vec<_>>();
     if !(2..=6).contains(&raw.len())||raw.iter().any(|i|*i>=chunk.len()||!local.insert(*i)){valid=false;break;}let Some(text)=seg["text"].as_str()else{valid=false;break;};if seg["exactOriginalRelationalCoverage"]!=true{valid=false;break;}
     let indices=raw.iter().map(|&i|chunk[i]).collect::<Vec<_>>();let mut record=seg.clone();record["edgeIndices"]=json!(indices);record["originalVerifiedSourceClaims"]=json!(indices.iter().map(|&i|claims[i].clone()).collect::<Vec<_>>());
     tentative.push((*raw.iter().min().unwrap(),text.to_owned(),record));
    }
    if valid{for(at,text,seg)in tentative{outputs.push((at,text));segments.push(seg);}for &i in &local{if !emitted.insert(chunk[i]){return Err("E_STATE: duplicate source claim in rhetoric".into());}covered+=1;}}else{local.clear();}
   }
   for (at,&i)in chunk.iter().enumerate(){if !local.contains(&at){let Some(text)=claims[i]["text"].as_str()else{return Ok(None);};outputs.push((at,text.to_owned()));}}
   outputs.sort_by_key(|r|r.0);sentences.extend(outputs.into_iter().map(|(_,text)|text));
  }
  if !sentences.is_empty(){paragraphs.push((group["direct"]==true,sentences.join(if s.language=="ja"{""}else{" "})));}
 }
 let uncovered=(0..claims.len()).filter(|i|!emitted.contains(i)).collect::<Vec<_>>();let result=json!({"schema":"asterion.control.native-relational-discourse-synthesis/1","segments":segments,"uncoveredEdgeIndices":uncovered,"originalRelations":claims.len(),"verifiedCoveredRelations":covered,"surfaceCandidatesAttempted":attempts,"sourceDocumentFit":profile["sourceDocumentFit"],"sourceDisjointHeldout":profile["sourceDisjointHeldout"],"sourceDisjointPatternCoverage":profile["sourceDisjointPatternCoverage"],"acquiredDiscourseSourceRevision":profile["acquiredDiscourseSourceRevision"],"acquiredDiscourseProfileSha256":profile["acquiredDiscourseProfileSha256"],"individualFallbackClaims":uncovered.iter().map(|&i|claims[i].clone()).collect::<Vec<_>>(),"wholeMessageProofDiscoursePlan":plan,"actualOptionalDiscourseWorkUsed":budget.saturating_sub(available),"allOriginalVerifiedSourceClaimsRetained":true,"semanticAnswerUnchanged":true,"generalLanguageGenerationQualified":false,"externalEffectsAuthorized":false});
 Ok(Some((paragraphs,result)))
}
pub(super) fn realize(s:&Interaction,claims:&[Value],grant:&Value,cancel:&AtomicBool)->Result<Option<(String,Value)>,String>{
 let topic=s.meaning["topic"].as_str().or_else(||s.meaning["atoms"][0]["arguments"][0].as_str());Ok(paragraphs(s,claims,topic,grant,cancel)?.map(|(p,r)|(p.into_iter().map(|(_,text)|text).collect::<Vec<_>>().join("\n\n"),r)))
}
