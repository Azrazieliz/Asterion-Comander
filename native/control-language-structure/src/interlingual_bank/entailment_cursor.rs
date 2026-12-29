//! Renewable exact concept entailment over the original native lexical
//! graph. Source and target inventories are independently complete;
//! intermediate ancestry frontiers survive grants without replay. A
//! positive conclusion always reopens every exact source path, even if a
//! caller can supply a serialized search checkpoint.
use super::*;
use serde::{Deserialize,Serialize};

#[derive(Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Cursor{
 schema:String,request:Value,sources:Vec<Value>,source_unmapped:Option<Vec<Value>>,targets:Vec<Value>,target_unmapped:Option<Vec<Value>>,
 source_ids:Vec<String>,target_ids:BTreeSet<String>,next_source:usize,
 parents:BTreeMap<String,Option<String>>,frontier:VecDeque<String>,found:BTreeSet<String>,proofs:Vec<Value>,work:u64,
}
fn wire(v:&impl Serialize)->Result<u64>{Ok((serde_json::to_vec(v).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8))}
fn signature(v:&impl Serialize)->Result<String>{Ok(hash(&serde_json::to_vec(v).map_err(|e|e.to_string())?))}
fn save(cursor:&Cursor)->Result<Value>{let body=serde_json::to_value(cursor).map_err(|e|e.to_string())?;Ok(json!({"body":body,"digest":signature(&body)?}))}
fn inventory(bank:&mut Bank,lang:&str,word:&str,c:&AtomicBool)->Result<(Vec<Value>,Option<Vec<Value>>)>{
 // English source ancestry does not require the English source sense
 // itself to possess a shared ILI. Only a foreign source word requires
 // independently mapped ILI membership. Preserve every English sense.
 if lang=="en"{let mut out=Vec::new();for(id,ordinal)in bank.english.original_candidates(word,"n",c)?{let source=bank.english.original_concept(&id,c)?.ok_or("E_INTEGRITY: original English concept identity")?;out.push(json!({"englishSourceSynset":id,"originalOrdinal":ordinal,"englishOriginalConcept":source,"sourceLanguage":"en","actualOriginalEnglishNounInventory":true}));}Ok((out,Some(vec![])))}else{bank.noun_inventory(lang,word,c)}
}
// A grammatical normalization of one and the same original English class
// expression preserves its lexical identity without choosing any sense. It
// is not evidence that two distinct lexical terms share a concept.
fn same_class_term(cursor:&Cursor)->bool{
 cursor.request["sourceLanguage"]=="en"&&cursor.request["targetLanguage"]=="en"&&cursor.request["sourceLemma"]==cursor.request["targetLemma"]&&!cursor.source_ids.is_empty()&&cursor.source_ids.iter().cloned().collect::<BTreeSet<_>>()==cursor.target_ids&&cursor.sources==cursor.targets&&cursor.source_unmapped.as_ref().is_some_and(Vec::is_empty)&&cursor.target_unmapped.as_ref().is_some_and(Vec::is_empty)
}
fn ids(rows:&[Value])->Vec<String>{rows.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>().into_iter().collect()}
fn path(parent:&BTreeMap<String,Option<String>>,target:&str)->Result<Vec<String>>{let mut p=Vec::new();let mut seen=BTreeSet::new();let mut current=target.to_owned();loop{if !seen.insert(current.clone()){return Err("E_INTEGRITY: original concept path cycle".into());}p.push(current.clone());match parent.get(&current){Some(Some(prior))=>current=prior.clone(),Some(None)=>break,None=>return Err("E_INTEGRITY: original concept path ancestry missing".into())}}p.reverse();Ok(p)}
fn source_done(cursor:&mut Cursor,memory:u64)->Result<Option<u64>>{
 let source=cursor.source_ids.get(cursor.next_source).ok_or("E_INTEGRITY: original concept completed source index")?;let mut proof=Vec::new();for target in &cursor.found{proof.push(json!({"targetEnglishSourceSynset":target,"exactOriginalHypernymPath":path(&cursor.parents,target)?,"sameConceptIdentity":source==target}));}
 let row=json!({"sourceOriginalEnglishSynset":source,"originalPathsToTargetConcepts":proof});let released=wire(&cursor.parents)?.saturating_add(wire(&cursor.frontier)?).saturating_add(wire(&cursor.found)?);let required=wire(cursor)?.saturating_sub(released).saturating_add(wire(&row)?);if required>memory{return Ok(Some(required));}
 cursor.proofs.push(row);cursor.next_source+=1;cursor.parents.clear();cursor.frontier.clear();cursor.found.clear();Ok(None)
}
fn positive_proof(bank:&mut Bank,cursor:&Cursor,c:&AtomicBool)->Result<Value>{
 let (sl,sw,tl,tw)=(cursor.request["sourceLanguage"].as_str().unwrap_or(""),cursor.request["sourceLemma"].as_str().unwrap_or(""),cursor.request["targetLanguage"].as_str().unwrap_or(""),cursor.request["targetLemma"].as_str().unwrap_or(""));
 let (sources,su)=inventory(bank,sl,sw,c)?;let (targets,tu)=inventory(bank,tl,tw,c)?;if sources!=cursor.sources||targets!=cursor.targets||su!=cursor.source_unmapped||tu!=cursor.target_unmapped{return Err("E_INTEGRITY: renewable original concept inventory changed".into());}
 let mut intersection:Option<BTreeSet<String>>=None;let mut seen=BTreeSet::new();for source in &cursor.proofs{cancelled(c)?;let Some(id)=source["sourceOriginalEnglishSynset"].as_str()else{return Err("E_SCOPE: original lexical source proof identity".into());};if !cursor.source_ids.iter().any(|s|s==id)||!seen.insert(id.to_owned()){return Err("E_INTEGRITY: original concept source coverage duplicated".into());}
  let mut found=BTreeSet::new();for proof in source["originalPathsToTargetConcepts"].as_array().into_iter().flatten(){let Some(target)=proof["targetEnglishSourceSynset"].as_str()else{return Err("E_SCOPE: original target concept identity".into());};if !cursor.target_ids.contains(target){return Err("E_INTEGRITY: original target concept not in target inventory".into());}let route=proof["exactOriginalHypernymPath"].as_array().ok_or("E_SCOPE: exact source ancestry path")?.iter().map(|r|r.as_str().ok_or_else(||"E_SCOPE: exact ancestry concept identifier".to_owned())).collect::<Result<Vec<_>>>()?;
   if route.first().copied()!=Some(id)||route.last().copied()!=Some(target)||route.iter().copied().collect::<BTreeSet<_>>().len()!=route.len(){return Err("E_INTEGRITY: original source ancestry endpoints/cycle".into());}
   for step in route.windows(2){cancelled(c)?;let concept=bank.english.original_concept(step[0],c)?.ok_or("E_INTEGRITY: original ancestry source node")?;let valid=["hypernym","instance_hypernym"].iter().any(|field|concept["originalSynset"][*field].as_array().is_some_and(|r|r.iter().any(|v|v.as_str()==Some(step[1]))));if !valid{return Err("E_INTEGRITY: original ancestry edge no longer verified".into());}}
   if !found.insert(target.to_owned()){return Err("E_INTEGRITY: duplicate original target ancestry proof".into());}
  }intersection=Some(match intersection.take(){Some(prior)=>prior.intersection(&found).cloned().collect(),None=>found});
 }
 if seen!=cursor.source_ids.iter().cloned().collect(){return Err("E_INTEGRITY: original source sense coverage incomplete".into());}let common=intersection.unwrap_or_default();let source_complete=!cursor.source_ids.is_empty()&&su.as_ref().is_some_and(Vec::is_empty);let target_complete=!cursor.target_ids.is_empty()&&tu.as_ref().is_some_and(Vec::is_empty);
 let identity=same_class_term(cursor)&&cursor.proofs.iter().all(|r|r["originalPathsToTargetConcepts"].as_array().is_some_and(|p|p.iter().any(|v|v["targetEnglishSourceSynset"]==r["sourceOriginalEnglishSynset"]&&v["exactOriginalHypernymPath"].as_array().is_some_and(|path|path.len()==1&&path[0]==r["sourceOriginalEnglishSynset"]))));
 let targets=targets.into_iter().filter(|r|r["englishSourceSynset"].as_str().is_some_and(|v|common.contains(v))).collect::<Vec<_>>();let mapped=!common.is_empty()&&!cursor.source_ids.is_empty();
 Ok(json!({"schema":"asterion.control.native-interlingual-concept-entailment/1","sourceLanguage":sl,"sourceLemma":sw,"targetLanguage":tl,"targetLemma":tw,"sourceMappedNounSenses":cursor.sources,"targetMappedNounSenses":cursor.targets,"sourceUnmappedOriginalNounRows":cursor.source_unmapped,"targetUnmappedOriginalNounRows":cursor.target_unmapped,"sourceOriginalSenseMappingComplete":source_complete,"targetOriginalSenseMappingComplete":target_complete,"sourceMappedNounSenseCount":cursor.source_ids.len(),"targetMappedNounSenseCount":cursor.target_ids.len(),"exactCommonTargetOriginalConcepts":targets,"mappedSourceSensesShareTargetAncestor":mapped,"allOriginalSourceSensesCovered":(mapped||identity)&&source_complete,"actualExactSameOriginalClassTermIdentity":identity,"actualOriginalTermIdentityDoesNotSelectSense":identity,"actualTargetSenseUnambiguous":target_complete&&cursor.target_ids.len()==1,"sourceSenseAmbiguityPreserved":cursor.source_ids.len()>1||!source_complete,"targetSenseAmbiguityPreserved":cursor.target_ids.len()>1||!target_complete,"originalAncestryPaths":cursor.proofs,"actualAllPositiveSourcePathsIndependentlyReopened":true,"sourceNodesTraversed":cursor.work,"ancestrySearchComplete":true,"actualCompleteTargetScopeSearchNotExhaustiveWholeAncestorGraph":!identity,"actualOriginalTermIdentityProvedWithoutAncestorExpansion":identity,"originalEnglishArchiveSha256":lexical_knowledge::ORIGINAL_SHA256,"interlingualSourcePackRevision":cursor.request["actualOriginalInterlingualRevision"],"nativeOriginalSourceConceptEvidenceOnly":true,"contextMeaningEstablished":false,"worldFactsAsserted":false,"externalModel":false}))
}
fn suspended(cursor:&Cursor,used:u64,blocker:Value)->Result<Value>{Ok(json!({"complete":false,"checkpoint":save(cursor)?,"proof":Value::Null,"workConsumed":used,"blocker":blocker,"actualOriginalSourceFrontierRetained":true,"actualNoNegativeConclusionFromIncompleteSearch":true}))}
impl Bank{
 pub fn noun_entailment_advance(&mut self,sl:&str,sw:&str,tl:&str,tw:&str,checkpoint:Option<&Value>,work:u64,memory:u64,c:&AtomicBool)->Result<Value>{
  let revision=if sl=="en"&&tl=="en"{Value::Null}else{index()?["revision"].clone()};let request=json!({"sourceLanguage":sl,"sourceLemma":sw,"targetLanguage":tl,"targetLemma":tw,"actualOriginalEnglishArchive":lexical_knowledge::ORIGINAL_SHA256,"actualOriginalInterlingualRevision":revision});
  let mut cursor=if let Some(value)=checkpoint{let body=&value["body"];if value["digest"]!=signature(body)?{return Err("E_INTEGRITY: renewable original lexical cursor changed".into());}let decoded:Cursor=serde_json::from_value(body.clone()).map_err(|e|e.to_string())?;if decoded.schema!="asterion.control.original-concept-entailment-cursor/1"||decoded.request!=request||decoded.next_source>decoded.source_ids.len()||decoded.proofs.len()!=decoded.next_source||decoded.source_ids!=ids(&decoded.sources)||decoded.target_ids!=ids(&decoded.targets).into_iter().collect::<BTreeSet<_>>()||decoded.frontier.iter().any(|v|!decoded.parents.contains_key(v)){return Err("E_INTEGRITY: renewable original concept cursor scope".into());}decoded
  }else{let(sources,source_unmapped)=inventory(self,sl,sw,c)?;let(targets,target_unmapped)=inventory(self,tl,tw,c)?;let source_ids=ids(&sources);let target_ids=ids(&targets).into_iter().collect();Cursor{schema:"asterion.control.original-concept-entailment-cursor/1".into(),request,sources,source_unmapped,targets,target_unmapped,source_ids,target_ids,next_source:0,parents:BTreeMap::new(),frontier:VecDeque::new(),found:BTreeSet::new(),proofs:vec![],work:0}};
  let start=cursor.work;let mut extent=wire(&cursor)?;if extent>memory{if checkpoint.is_none(){return Err(format!("E_RESOURCE: complete original concept inventories require {extent} bytes"));}return suspended(&cursor,0,json!({"kind":"memory","minimumMemoryBytes":extent,"actualOriginalLexicalInventoryRetained":true}));}
  while cursor.next_source<cursor.source_ids.len(){
   cancelled(c)?;if cursor.parents.is_empty(){if cursor.work.saturating_sub(start)>=work{return suspended(&cursor,cursor.work.saturating_sub(start),json!({"kind":"renewable-work-grant"}));}cursor.work=cursor.work.saturating_add(1);let source=cursor.source_ids[cursor.next_source].clone();cursor.parents.insert(source.clone(),None);if same_class_term(&cursor){cursor.found.insert(source);}else{cursor.frontier.push_back(source);}extent=extent.saturating_add(128);}
   if cursor.target_ids.is_empty()||cursor.frontier.is_empty()||cursor.found==cursor.target_ids{if let Some(required)=source_done(&mut cursor,memory)?{return suspended(&cursor,cursor.work.saturating_sub(start),json!({"kind":"memory","minimumMemoryBytes":required,"actualCompletedSourcePathReceiptDeferred":true}));}extent=wire(&cursor)?;continue;}
   if cursor.work.saturating_sub(start)>=work{return suspended(&cursor,cursor.work.saturating_sub(start),json!({"kind":"renewable-work-grant"}));}
   // Do not advance the exact queued original node until its source
   // concept and every lexical edge have been admitted in memory.
   let current=cursor.frontier.front().cloned().unwrap();let concept=match self.english.original_concept(&current,c){Ok(Some(v))=>v,Ok(None)=>return Err("E_INTEGRITY: original ancestry concept absent".into()),Err(e)if e.starts_with("E_RESOURCE")=>return suspended(&cursor,cursor.work.saturating_sub(start),json!({"kind":"memory","detail":e,"actualOriginalNodePending":current})),Err(e)=>return Err(e)};
   let original=&concept["originalSynset"];let mut added=BTreeSet::new();for kind in ["hypernym","instance_hypernym"]{for next in original[kind].as_array().into_iter().flatten().filter_map(Value::as_str){if !cursor.parents.contains_key(next){added.insert(next.to_owned());}}}
   let growth=added.iter().map(|v|v.len()as u64+current.len()as u64+192).sum::<u64>();if extent.saturating_add(growth)>memory{return suspended(&cursor,cursor.work.saturating_sub(start),json!({"kind":"memory","minimumMemoryBytes":extent.saturating_add(growth),"actualOriginalNodePending":current}));}
   cursor.frontier.pop_front();cursor.work=cursor.work.saturating_add(1);if cursor.target_ids.contains(&current){cursor.found.insert(current.clone());}
   for next in added{cursor.parents.insert(next.clone(),Some(current.clone()));cursor.frontier.push_back(next);}extent=extent.saturating_add(growth);
  }
  let verification=cursor.source_ids.len()as u64+cursor.target_ids.len()as u64+cursor.proofs.iter().flat_map(|r|r["originalPathsToTargetConcepts"].as_array().into_iter().flatten()).map(|r|r["exactOriginalHypernymPath"].as_array().map_or(0,Vec::len)as u64).sum::<u64>();
  if work.saturating_sub(cursor.work.saturating_sub(start))<verification{return suspended(&cursor,cursor.work.saturating_sub(start),json!({"kind":"renewable-work-grant","actualMinimumWork":verification,"minimumWork":verification,"requestedWork":verification,"actualCompletedSourceAncestryAwaitingIndependentVerification":true}));}
  let proof=positive_proof(self,&cursor,c)?;let output=wire(&proof)?;if output>memory{return suspended(&cursor,cursor.work.saturating_sub(start),json!({"kind":"memory","minimumMemoryBytes":output,"actualVerifiedOriginalProofOutputDeferred":true}));}Ok(json!({"complete":true,"checkpoint":Value::Null,"proof":proof,"actualCompletedProofReopenCheckpoint":save(&cursor)?,"workConsumed":cursor.work.saturating_sub(start).saturating_add(verification),"actualAllOriginalSourceInventoriesRevalidated":true}))
 }
}
