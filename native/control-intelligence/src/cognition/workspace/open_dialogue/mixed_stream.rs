//! Independently acquired sentence boundaries and per-clause speech force.
//! All original clause factors are acquired before any owner assertion or
//! correction is committed. A language shift is resolved at original
//! source spans, not by inheriting the last clause's surface vocabulary.
use super::*;
const FIELD:&str="nativeMixedSourceAcquisition";
const EXHAUSTED:&str="nativeMixedSourceAcquisitionExhausted";
const SCHEMA:&str="asterion.control.mixed-original-source-acquisition/1";
fn pin(body:&Value)->Result<Value,String>{Ok(json!({"body":body,"digest":digest("control.mixed-original-source-acquisition",body)?}))}
fn original_identity(s:&Interaction)->Result<String,String>{digest("control.mixed-original-source-context",&json!([s.source,asterion_store::persistence::hash(s.text.as_bytes()),s.source_text_origin_offset,s.knowledge.revision,super::super::meaning_context::project_identity(s)]))}
fn fallback(s:&mut Interaction){s.discourse.as_object_mut().map(|d|d.remove(FIELD));s.discourse[EXHAUSTED]=json!([s.source,asterion_store::persistence::hash(s.text.as_bytes())]);s.phase="parse-native".into();s.blocker=Value::Null;}
/// Learned source segmentation is only a hypothesis. Require explicit
/// complete statement/question boundaries with both speech forces before
/// activating mixed semantic acquisition. Ordinary source documents,
/// commands, code and unsupported clauses retain their incumbent route.
pub(super) fn begin(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||!s.objective_analysis_authorized||!s.text.contains(['?','？','.','。'])||s.discourse[EXHAUSTED]==json!([s.source,asterion_store::persistence::hash(s.text.as_bytes())]){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let boundary=match control_language_structure::embedded_boundary::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};let segments=control_language_structure::boundary::segments(boundary,&s.text,c)?;
 if segments.iter().any(|r|!matches!(r["kind"].as_str(),Some("sentence-hypothesis"|"whitespace"))){return Ok(false);}let mut clauses=vec![];let mut acts=BTreeSet::new();
 for row in segments.iter().filter(|r|r["kind"]=="sentence-hypothesis"){let (Some(a),Some(b))=(row["byteSpan"][0].as_u64(),row["byteSpan"][1].as_u64())else{return Ok(false);};let Some(raw)=s.text.get(a as usize..b as usize)else{return Ok(false);};if raw!=row["originalText"].as_str().unwrap_or(""){return Ok(false);}let trim=raw.trim();let lo=a+(raw.len()-raw.trim_start().len())as u64;let hi=lo+trim.len()as u64;
  let force=if trim.ends_with(['?','？']){"query"}else if trim.ends_with(['.','!','。','！']){"assert"}else{return Ok(false);};acts.insert(force);clauses.push(json!({"actualOriginalClauseSpan":[lo,hi],"originalSourceText":trim,"originalSourceTextSha256":asterion_store::persistence::hash(trim.as_bytes()),"actualAcquiredBoundaryHypothesis":row,"actualTerminalSpeechForce":force}));}
 if clauses.len()<2{return Ok(false);}
 // Independent questions always retain separate original variable
 // scopes; declarative-only streams activate only with real source
 // reference morphology or an independently attested correction intent.
 if acts.len()==1&&acts.contains("assert"){
  let mut eligible=false;let original_language=s.language.clone();let original_text=s.text.clone();
  for row in &clauses{let raw=row["originalSourceText"].as_str().unwrap_or("");let text=std::mem::replace(&mut s.text,raw.into());let result=(||->Result<bool,String>{let (langs,_,_)=dialogue::mixed_source_language_candidates(s,grant)?;for lang in langs{if dialogue::mixed_source_reference_candidate(s,&lang,grant)?{return Ok(true);}if raw.contains([',',':','、','：'])&&dialogue::joint_revision_marker(s,&lang,grant,c)?.is_some(){return Ok(true);}}Ok(false)})();s.text=text;s.language=original_language.clone();match result{Ok(true)=>{eligible=true;break;},Ok(false)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{},Err(e)=>return Err(e)}}
  if s.text!=original_text{return Err("E_INTEGRITY: original mixed source preflight changed".into());}if !eligible{return Ok(false);}
 }
 let body=json!({"schema":SCHEMA,"identity":original_identity(s)?,"source":s.source,"textSha256":asterion_store::persistence::hash(s.text.as_bytes()),"originalLanguage":s.language,"originalBoundaryRevision":boundary.revision,"clauseSegments":clauses,"clauseIndex":0,"actualAcquiredClauseFactors":[],"actualClauseModelRevisions":[],"actualClauseStructuralScopes":[]});
 if crate::cognition::workspace::serialized_extent(&body)?.saturating_mul(8).saturating_add(crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8))>memory{return Ok(false);}s.discourse[FIELD]=pin(&body)?;s.phase="mixed-source-acquire".into();s.blocker=Value::Null;Ok(true)
}
fn shift_span(v:&mut Value,offset:u64){if let Some((a,b))=v[0].as_u64().zip(v[1].as_u64()){*v=json!([a.saturating_add(offset),b.saturating_add(offset)]);}}
fn shift_candidate(mut row:Value,offset:u64,language:&str,segment:&Value)->Value{
 for k in ["subjectSpan","predicateSpan","objectSpan"]{shift_span(&mut row["sourceRoles"][k],offset);}
 if let Some(parts)=row["meaning"]["sourceRoleParticipants"].as_array_mut(){for p in parts{shift_span(&mut p["originalSourceSpan"],offset);p["actualOriginalSegmentOffset"]=json!(offset);for mark in p["sourcePossessiveMarkers"].as_array_mut().into_iter().flatten(){shift_span(&mut mark["sourceSpan"],offset);}}}
 if let Some(gaps)=row["unresolvedReferences"].as_array_mut(){for g in gaps{shift_span(&mut g["originalMentionSpan"],offset);g["actualOriginalSegmentOffset"]=json!(offset);}}
 if let Some(marker)=row["meaning"]["actualSourceCorrectionIntent"].as_object_mut(){for k in ["originalMarkerSpan","originalSourcePredicateSpan"]{if let Some(v)=marker.get_mut(k){shift_span(v,offset);}}if let Some(v)=marker.get_mut("originalDelimitedScopeStart"){if let Some(n)=v.as_u64(){*v=json!(offset.saturating_add(n));}}}
 row["actualOriginalClauseLanguage"]=json!(language);row["actualOriginalSentenceSpan"]=segment["actualOriginalClauseSpan"].clone();row["actualOriginalSentenceSha256"]=segment["originalSourceTextSha256"].clone();row
}
/// Acquire an original clause under every structurally plausible qualified
/// source language. Relative model token coordinates are converted back to
/// exact original utterance spans before creating occurrence variables.
fn source_factors(s:&mut Interaction,segment:&Value,grant:&Value,c:&AtomicBool)->Result<(Vec<Value>,Vec<Value>,Vec<Value>,u64),String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let ask=segment["actualTerminalSpeechForce"]=="query";let offset=segment["actualOriginalClauseSpan"][0].as_u64().ok_or("E_STATE: mixed original clause offset")?;
 let raw=segment["originalSourceText"].as_str().ok_or("E_STATE: mixed original clause text")?.to_owned();if segment["originalSourceTextSha256"]!=asterion_store::persistence::hash(raw.as_bytes()){return Err("E_INTEGRITY: original mixed clause changed".into());}
 let text=std::mem::replace(&mut s.text,raw);let original_language=s.language.clone();let orig_offset=s.source_text_origin_offset;s.source_text_origin_offset=orig_offset.saturating_add(offset);
 let attempted=(||->Result<(Vec<Value>,Vec<Value>,Vec<Value>,u64),String>{
  let (langs,explicit,language_evidence)=dialogue::mixed_source_language_candidates(s,grant)?;let mut candidates=vec![];let mut scopes=vec![];let mut revisions=vec![];let mut work=0u64;
  for language in langs.iter().filter(|v|matches!(v.as_str(),"en"|"fr"|"de"|"ja")){if c.load(Ordering::Acquire){return Err("E_CANCELLED: mixed original clause acquisition".into());}s.language=language.clone();
   let foreign=if language=="en"{None}else{control_language_structure::multilingual_pack::get(language,memory)?};let model=if let Some(pack)=foreign{&pack.model}else if language=="en"{control_language_structure::embedded::model(memory)?}else{continue;};
   let marker=if !ask{dialogue::joint_revision_marker(s,language,grant,c)?.unwrap_or_default()}else{Value::Null};
   // The independently acquired graph preserves every source token. A
   // delimited explicit revision marker is omitted only in the semantic
   // clause projection, while its original bytes remain in the receipt.
   let base=control_language_structure::analyze(model,&s.text,memory/2,c)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,c)?;
   let mut lex=LexicalRecovery::new(memory/2);let mut accepted=false;
   for(rank,g)in std::iter::once(&base).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate(){let mut projected=g.clone();let original=control_language_structure::conceptual_roles::structural_scope(model,g,&s.text,0)?;
    if marker.is_object(){let cutoff=marker["originalDelimitedScopeStart"].as_u64().unwrap_or(0);let Some(nodes)=projected["tokens"].as_array_mut()else{continue;};let removed=nodes.iter().filter(|n|n["byteSpan"][1].as_u64().is_some_and(|b|b<=cutoff)).filter_map(|n|n["id"].as_u64()).collect::<BTreeSet<_>>();if nodes.iter().filter(|n|n["id"].as_u64().is_some_and(|i|removed.contains(&i))).any(|n|n["head"]==0){continue;}if nodes.iter().any(|n|n["id"].as_u64().is_some_and(|i|!removed.contains(&i))&&n["head"].as_u64().is_some_and(|i|removed.contains(&i))){continue;}nodes.retain(|n|n["id"].as_u64().is_none_or(|i|!removed.contains(&i)));}
    let rows=if language=="ja"{dialogue::joint_japanese_source_rows(s,&projected,rank,ask,memory)?}else if let Some(pack)=foreign{dialogue::joint_foreign_source_rows(s,pack,&projected,rank,ask,c)}else{derive_scoped(s,model,&projected,rank,memory/2,ask,true,c,&mut lex)?};
    for mut row in rows{if marker.is_object(){row["meaning"]["actualSourceCorrectionIntent"]=marker.clone();}if let Some(_)=foreign{let lemma=row["lexicalEvidence"]["lemma"].as_str().unwrap_or("");let Some(w)=dialogue::joint_foreign_lexical_witness(language,lemma,row["lexicalEvidence"]["sourceLexicalPart"].as_str().unwrap_or("VERB"),explicit,&language_evidence,grant,c)?else{continue;};row["meaning"]["sourceLanguageIdentification"]=w;}row["actualOriginalIndependentClauseScope"]=original.clone();candidates.push(shift_candidate(row,offset,language,segment));accepted=true;}
    work=work.saturating_add((g["tokens"].as_array().map_or(1,Vec::len)as u64).saturating_mul(32));
   }
   work=work.saturating_add(lex.source_searches);if accepted{revisions.push(json!({"language":language,"revision":model.revision,"actualCaseRoleProfileRevision":if language=="ja"{control_language_structure::case_role_runtime::get(memory/4)?["revision"].clone()}else{Value::Null}}));scopes.push(json!({"actualOriginalSentenceSpan":segment["actualOriginalClauseSpan"],"language":language,"structureRevision":model.revision,"actualOriginalBoundaryHypothesis":segment["actualAcquiredBoundaryHypothesis"]}));}
  }Ok((candidates,revisions,scopes,work))
 })();s.text=text;s.language=original_language;s.source_text_origin_offset=orig_offset;attempted
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let saved=s.discourse[FIELD].clone();if saved["digest"]!=digest("control.mixed-original-source-acquisition",&saved["body"])?||saved["body"]["schema"]!=SCHEMA{return Err("E_INTEGRITY: mixed source acquisition cursor".into());}let mut b=saved["body"].clone();if b["identity"]!=original_identity(s)?||b["originalBoundaryRevision"]!=control_language_structure::embedded_boundary::MODEL_REVISION{fallback(s);return Ok(());}
 let mut work=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let count=b["clauseSegments"].as_array().map_or(0,Vec::len);
 loop{if c.load(Ordering::Acquire){s.discourse[FIELD]=pin(&b)?;s.blocker=json!({"kind":"interrupted","actualMixedClauseWorkRetained":true});return Ok(());}let i=b["clauseIndex"].as_u64().unwrap_or(0)as usize;if i>=count{let state=json!({"originalTextSha256":b["textSha256"],"originalStructureRevision":b["originalBoundaryRevision"],"originalLanguage":b["originalLanguage"],"actualClauseModelRevisions":b["actualClauseModelRevisions"],"partitions":[{"actualAcquiredClauseFactors":b["actualAcquiredClauseFactors"],"actualProjectedClauses":b["clauseSegments"],"actualOriginalScopedStructure":{"actualMixedNativeBoundaryRevision":b["originalBoundaryRevision"],"originalSourceSha256":b["textSha256"],"actualIndependentClauseScopes":b["actualClauseStructuralScopes"],"actualIndependentSpeechActScopes":true},"rejected":false}]});s.discourse.as_object_mut().map(|d|d.remove(FIELD));return joint_reference::finish_acquisition(s,&state,grant,c);}
  let segment=b["clauseSegments"][i].clone();let needed=(segment["originalSourceText"].as_str().map_or(1,|v|v.split_whitespace().count().max(1))as u64).saturating_mul(32);if work<needed{s.discourse[FIELD]=pin(&b)?;s.blocker=json!({"kind":"primitive-grant","detail":"mixed original clause acquisition work","minimumWork":needed,"actualMixedClauseWorkRetained":true});return Ok(());}
  let (rows,revisions,scopes,cost)=match source_factors(s,&segment,grant,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{s.discourse[FIELD]=pin(&b)?;s.blocker=json!({"kind":if e.starts_with("E_CANCELLED"){"interrupted"}else{"primitive-grant"},"detail":e,"actualMixedClauseWorkRetained":true});return Ok(());},Err(e)=>return Err(e)};
  let mut unique=BTreeMap::new();for row in rows{if let Some(r)=joint_reference::normalized_candidate(s,row)?{unique.entry(joint_reference::candidate_key(&r)).or_insert(r);}}
  if unique.is_empty(){fallback(s);return Ok(());}b["actualAcquiredClauseFactors"].as_array_mut().ok_or("E_STATE: mixed clause factors")?.push(json!(unique.into_values().collect::<Vec<_>>()));
  for r in revisions{let rows=b["actualClauseModelRevisions"].as_array_mut().ok_or("E_STATE: mixed models")?;if !rows.contains(&r){rows.push(r);}}
  b["actualClauseStructuralScopes"].as_array_mut().ok_or("E_STATE: mixed source scopes")?.extend(scopes);b["clauseIndex"]=json!(i+1);
  let cost=cost.max(needed).min(work);s.total_work=s.total_work.saturating_add(cost);work=work.saturating_sub(cost);let extent=crate::cognition::workspace::serialized_extent(&b)?.saturating_mul(8).saturating_add(crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8));s.discourse[FIELD]=pin(&b)?;if extent>memory{s.blocker=json!({"kind":"memory","minimumMemoryBytes":extent,"actualMixedClauseWorkRetained":true});return Ok(());}if work==0{s.blocker=Value::Null;return Ok(());}
 }
}
pub(super) fn clear(s:&mut Interaction){if let Some(m)=s.discourse.as_object_mut(){m.remove(FIELD);m.remove(EXHAUSTED);}}
