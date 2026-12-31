//! Native conversational knowledge-change history. Earlier statements,
//! owner corrections and present verified beliefs are different scopes.
//! Revisions preserve exact source lineage across topics and languages.
use super::*;
#[path="source_revision_discourse/topic_scope.rs"] mod topic_scope;
#[path="source_revision_discourse/revision_lineage.rs"] mod revision_lineage;
#[path="source_revision_discourse/revision_impact.rs"] mod revision_impact;
#[path="source_revision_discourse/scoped_alias_lineage.rs"] mod scoped_alias_lineage;
pub(super) fn advance_impact(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{revision_impact::advance(s,grant,c)}
const FIELD:&str="sourceKnowledgeRevisionDiscourse";
const SCHEMA:&str="asterion.control.source-knowledge-revision-discourse/1";
fn normal(v:&str)->String{v.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
fn atom(v:&Value)->Option<Atom>{decode::<Atom>(v,"original revised source proposition").ok().filter(|a|a.validate(true).is_ok())}
fn seal(mut v:Value)->Result<Value,String>{v.as_object_mut().map(|m|m.remove("digest"));v["digest"]=json!(digest("control.source-knowledge-revision-discourse",&v)?);Ok(v)}
fn valid(v:&Value)->bool{let source=v["revisionSource"].as_str().unwrap_or("");let historical=v["reviewedHistoricalCorrectionReplay"]["conditionalCorrectionOnly"]==true&&source.starts_with("reviewed-project:");if v["schema"]!=SCHEMA||!registered_utterance(source)&&!historical{return false;}seal(v.clone()).ok().is_some_and(|r|r["digest"]==v["digest"])}
fn rows(s:&Interaction)->Vec<Value>{let passages=s.evidence.historical_owner_passages().unwrap_or_default();s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(r)).filter(|r|r.get("projectIdentity").is_none_or(|p|p==&json!(super::super::meaning_context::project_identity(s)))).filter(|r|{let h=&r["reviewedHistoricalCorrectionReplay"];let scoped=&r["actualHistoricalScopedCorrectionAttribution"];let scoped_live=scoped.is_null()||super::scoped_predication::historical_scoped_witness_live_in(&passages,&scoped["actualReviewedHistoricalScopedTarget"]).unwrap_or(false);scoped_live&&(h.is_null()||h["conditionalCorrectionOnly"]==true&&passages.iter().any(|p|p==&h["priorSource"])&&passages.iter().any(|p|p==&h["correctionSource"]))}).cloned().collect()}
/// Exact current owner language evidence for the existing saved-conversation
/// acquisition route. No prior message text or assistant verdict is exported.
/// A retained explicit correction is still an owner utterance, not independent
/// communication competency or a synthetic corrected assistant target.
pub(super) fn current_owner_language_observation(s:&Interaction)->Result<Value,String>{
 if s.phase!="done"||!registered_utterance(&s.source){return Ok(Value::Null);}let original=asterion_store::persistence::hash(s.text.as_bytes());let mut observed=vec![];let mut languages=BTreeSet::new();for row in s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|r["revisionSource"]==s.source&&valid(r)){if row["externalEffectsAuthorized"]!=false||row["changes"].as_array().is_none_or(Vec::is_empty){continue;}let Some(text)=row["originalCorrectionText"].as_str().filter(|v|!v.is_empty())else{continue;};let Some(lang)=row["originalCorrectionLanguage"].as_str().filter(|v|!v.is_empty()&&*v!="auto"&&*v!="und")else{continue;};let sha=asterion_store::persistence::hash(text.as_bytes());if row["actualOriginalCorrectionSourceSha256"]!=sha{continue;}let exact=if text==s.text{[0,s.text.len()]}else{let span=decode::<[u64;2]>(&row["actualOriginalCorrectionSourceByteSpan"],"original current correction span").ok();let Some([a,b])=span else{continue;};let Some(a)=a.checked_sub(s.source_text_origin_offset).and_then(|v|usize::try_from(v).ok())else{continue;};let Some(b)=b.checked_sub(s.source_text_origin_offset).and_then(|v|usize::try_from(v).ok())else{continue;};if s.text.get(a..b)!=Some(text){continue;}[a,b]};
  let prior=row["originalPriorSourceTexts"].as_array().into_iter().flatten().filter_map(|p|{let source=p["source"].as_str()?;let text=p["originalText"].as_str()?;Some(json!({"originalOwnerSource":source,"originalOwnerSourceSha256":asterion_store::persistence::hash(text.as_bytes()),"originalOwnerSourceByteSpan":p["actualOriginalSourceSpan"]}))}).collect::<Vec<_>>();languages.insert(lang.to_owned());observed.push(json!({"actualOriginalCorrectionLocalByteSpan":exact,"actualCorrectionSourceSha256":sha,"actualOriginalCorrectionLanguage":lang,"actualRetainedCorrectionRevisionDigest":row["digest"],"actualPriorOriginalOwnerSourcePins":prior}));
 }
 if observed.is_empty(){return Ok(Value::Null);}Ok(json!({"schema":"asterion.control.native-original-owner-correction-language-observation/1","actualCurrentOriginalOwnerSource":s.source,"actualCurrentOriginalOwnerTextSha256":original,"actualOriginalCorrectionLanguages":languages,"actualOriginalOwnerCorrectionObservations":observed,"actualExplicitOwnerCorrectionMeaningRetained":true,"assistantResponseCorrectnessEstablished":false,"independentCommunicationCompetencyEstablished":false,"externalEffectsAuthorized":false}))
}
pub(super) fn observe_reviewed(s:&mut Interaction,records:&[Value])->Result<(),String>{if records.is_empty(){return Ok(());}let mut existing=rows(s);for h in records{if h["schema"]!="asterion.control.reviewed-historical-correction-replay/1"||h["conditionalCorrectionOnly"]!=true||h["allOriginalCorrectionClausesCovered"]!=true||h["externalEffectsAuthorized"]!=false{continue;}let root=&h["correctionSource"]["sourceRoot"];
 let record=seal(json!({"schema":SCHEMA,"projectIdentity":super::super::meaning_context::project_identity(s),"revisionSource":root,"originalCorrectionText":h["correctionSource"]["originalText"],"originalCorrectionLanguage":h["correctionLanguage"],"originalPriorSourceTexts":[{"source":h["priorSource"]["sourceRoot"],"originalText":h["priorSource"]["originalText"]}],"changes":h["changes"],"sourceRoots":h["sourceRoots"],"actualRevisionTime":s.time,"reviewedHistoricalCorrectionReplay":h,"historicalStatementsNotPresentFacts":true,"externalEffectsAuthorized":false}))?;existing.retain(|r|r["revisionSource"]!=*root);existing.insert(0,record);}if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FIELD]=json!(existing);Ok(())}
fn source_texts(s:&Interaction,roots:&BTreeSet<String>)->Vec<Value>{
 let mut out=vec![];let mut unique=BTreeSet::new();
 for row in conversation_graph::entries(s){let Some(root)=row["originalSource"].as_str().filter(|v|roots.contains(*v)&&*v!=s.source.as_str())else{continue;};let Some(text)=row["originalText"].as_str()else{continue;};
  let key=json!([root,row["originalUtteranceByteSpan"],asterion_store::persistence::hash(text.as_bytes())]).to_string();if !unique.insert(key){continue;}
  let mut atoms=row["semanticAtoms"].as_array().cloned().unwrap_or_default();for a in row["actualPropositionFocus"].as_array().into_iter().flatten().flat_map(|g|g["actualGroundedPropositions"].as_array().into_iter().flatten()).map(|r|&r["atom"]){if !atoms.contains(a){atoms.push(a.clone());}}
  out.push(json!({"source":root,"originalText":text,"actualOriginalSourceSpan":row["originalUtteranceByteSpan"],"actualOriginalTextSha256":asterion_store::persistence::hash(text.as_bytes()),"actualOriginalSourceTurnReceiptDigest":row["digest"],"actualOriginalSemanticAtoms":atoms,"originalLanguage":row["originalLanguage"]}));
 }out
}
fn current(s:&Interaction,a:&Atom)->Result<Value,String>{if !s.knowledge.query_complete(std::slice::from_ref(a)){return Ok(json!({"query":a,"status":"unknown","closureComplete":false,"actualOriginalQueryProofDemandNotComplete":true}));}s.knowledge.query(a,s.time)}
pub(super) fn observe(s:&mut Interaction)->Result<(),String>{
 if s.phase!="done"||s.meaning["act"]!="assert"||s.answers["closureComplete"]!=true||!registered_utterance(&s.source){return Ok(());}
 let mut changes=vec![];let mut roots=BTreeSet::from([s.source.clone()]);
 if let Some(prior)=atom(&s.revision_receipt["priorAtom"]){let replacement=s.revision_receipt["replacementAtoms"].as_array().into_iter().flatten().filter_map(atom).collect::<Vec<_>>();
  let sources=s.revision_receipt["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();roots.extend(sources.iter().cloned());
  changes.push(json!({"priorFactId":s.revision_receipt.get("supersededFact").unwrap_or(&s.revision_receipt["historicalFactId"]),"historicalConditionalStatementPreserved":s.revision_receipt["historicalOwnerCorrection"]==true,"actualHistoricalScopedMeaningId":s.revision_receipt["actualHistoricalScopedMeaningId"],"priorAtom":prior,"priorSources":sources,"replacementAtoms":replacement,"actualSourceRevisionReceipt":s.revision_receipt}));
 }else if let Some(batch)=s.revision_receipt["atomicCorrectionTargets"].as_array(){
  for row in batch{let(Some(prior),Some(replacement))=(atom(&row["priorAtom"]),atom(&row["replacementAtom"]))else{continue;};let sources=row["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();roots.extend(sources.iter().cloned());changes.push(json!({"priorFactId":row["factId"],"priorAtom":prior,"priorSources":sources,"replacementAtoms":[replacement],"actualAtomicSourceRevision":true}));}
 }else if s.revision_receipt["supersededEvent"].is_string(){
  for row in s.meaning["eventCorrection"]["priorFacts"].as_array().into_iter().flatten(){let Some(prior)=atom(&row["atom"])else{continue;};let sources=row["sources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();roots.extend(sources.iter().cloned());let replacement=atoms(&s.meaning).unwrap_or_default().into_iter().filter(|a|a.predicate==prior.predicate&&a.arguments.len()==prior.arguments.len()).collect::<Vec<_>>();changes.push(json!({"priorAtom":prior,"priorFactId":row["id"],"priorSources":sources,"replacementAtoms":replacement,"eventRoleRevision":true}));}
 }
 let local=s.meaning["actualOriginalUtteranceCorrections"].as_array().cloned().unwrap_or_default();let mut local_targets=vec![];
 for row in &local{let(Some(prior),Some(replacement))=(atom(&row["priorAtom"]),atom(&row["replacementAtom"]))else{continue;};if row["actualSourceLocalCorrection"]!=true||!s.knowledge.bases.iter().any(|f|f.atom==replacement&&f.sources.contains(&s.source)&&!f.epistemic.conditional()&&f.valid.contains(s.time)){continue;}let sources=row["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();roots.extend(sources.iter().cloned());changes.push(json!({"priorAtom":prior,"priorSources":sources,"replacementAtoms":[replacement],"actualOriginalUtteranceCorrection":true,"actualPriorSourceClauseNeverAsserted":true,"actualExactSourceLocalRevisionWitness":row}));local_targets.push(row.clone());}
 if changes.is_empty(){return Ok(());}
 roots.extend(s.meaning["clarifiedBy"]["referenceSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 roots.extend(s.meaning["crossContextCorrection"]["referenceSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 roots.extend(s.meaning["historicalOwnerCorrection"]["historicalSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 let mut prior_text=source_texts(s,&roots);let historical=&s.meaning["actualHistoricalSourceScopedCorrection"];
 if historical.is_object(){let w=&historical["actualReviewedHistoricalScopedTarget"];if super::scoped_predication::historical_scoped_witness_live(s,w)?{prior_text.push(json!({"source":w["sourceRoot"],"originalText":w["actualOriginalClauseText"],"actualOriginalSourceSpan":w["actualExactOriginalClauseByteSpan"],"actualOriginalTextSha256":w["actualExactOriginalClauseSha256"],"actualOriginalSemanticAtoms":[w["actualOriginalHistoricalScopedAtom"]],"originalLanguage":w["actualHistoricalSourceLanguage"],"actualExactCurrentlyReviewedHistoricalOwnerSource":true,"actualOriginalHistoricalSourceNotPresentFact":true}));}}

 let owner_role=if s.meaning["crossContextCorrection"].is_object(){let mut v=s.meaning["crossContextCorrection"].clone();if !local_targets.is_empty(){let mut targets=v["target"]["batchTargets"].as_array().cloned().unwrap_or_default();targets.extend(local_targets);v["target"]["batchTargets"]=json!(targets);}v}else if !local_targets.is_empty(){json!({"actualOriginalUtteranceRevisionOnly":true,"targetRevalidated":true,"priorWorldFactReplacedOnly":false,"target":{"batchTargets":local_targets},"ownerConfirmedReading":false,"actualOriginalSource":s.source})}else{Value::Null};
 let owner_choice=&s.meaning["actualOwnerConfirmedScopedCorrectionChoice"];let correction_text=owner_choice["originalCorrectionText"].as_str().or_else(||s.meaning["crossContextCorrection"]["originalText"].as_str()).or_else(||s.meaning["historicalOwnerCorrection"]["originalCurrentCorrectionText"].as_str()).unwrap_or(&s.text);
 let correction_span=if correction_text==s.text{json!([s.source_text_origin_offset,s.source_text_origin_offset.saturating_add(s.text.len()as u64)])}else{Value::Null};
 let scoped_correction=if historical.is_object(){historical}else{&s.meaning["actualSourceScopedPredicationRevision"]};let scoped_source=&s.meaning["actualSourceScopedPredication"];let scoped_source_pin=if scoped_correction.is_object()&&scoped_source["actualCompleteOriginalSourceTokenCoverage"]==true{json!({"actualOriginalSource":scoped_source["actualOriginalSource"],"actualOriginalSourceTextSha256":scoped_source["actualOriginalSourceTextSha256"],"actualOriginalSourceOffset":scoped_source["actualOriginalSourceOffset"],"actualOriginalNativeModelRevision":scoped_source["actualOriginalNativeModelRevision"],"actualCompleteOriginalSourceTokenCoverage":true,"actualOriginalScopedMeaningDigest":digest("control.native-scoped-revision-source-meaning",scoped_source)?})}else{Value::Null};
 let record=seal(json!({"schema":SCHEMA,"projectIdentity":super::super::meaning_context::project_identity(s),"revisionSource":s.source,"originalCorrectionText":correction_text,"originalCorrectionLanguage":s.language,"actualOriginalCorrectionSourceByteSpan":correction_span,"actualOriginalCorrectionStatementSource":owner_choice["originalCorrectionSource"],"actualCurrentOwnerScopedCorrectionSelection":owner_choice,"actualOriginalCorrectionSourceSha256":asterion_store::persistence::hash(correction_text.as_bytes()),"originalPriorSourceTexts":prior_text,"changes":changes,"sourceRoots":roots,"actualRevisionTime":s.time,"historicalOwnerAttribution":s.meaning["historicalOwnerCorrection"],"actualHistoricalScopedCorrectionAttribution":historical,"actualScopedMeaningCorrection":scoped_correction,"actualScopedCurrentOriginalSourceMeaning":scoped_source_pin,"actualOwnerRoleCorrection":owner_role,"historicalStatementsNotPresentFacts":true,"externalEffectsAuthorized":false}))?;
 let mut prior=rows(s);prior.retain(|v|v["revisionSource"]!=s.source||v["changes"]!=record["changes"]);prior.insert(0,record.clone());
 if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FIELD]=json!(prior);
 s.answers["sourceRevisionConversationRecord"]=record;Ok(())
}
/// Retain the actual owner-selected local language-role correspondence.
/// Historical reviewed passages are only read-only lexical evidence; their
/// correction never becomes a current world fact through this lookup.
pub(super) fn applicable_role_corrections(s:&Interaction)->Vec<Value>{collect_applicable_role_corrections(&rows(s))}
/// Exact ordinary owner corrections for pragmatic relevance acquisition.
/// Reopen existing same-project sealed source records; do not make a new
/// factual assertion, lexical equivalence or durable learning permission.
pub(super) fn pragmatic_revision_records(s:&Interaction)->Vec<Value>{rows(s).into_iter().filter(|r|r["reviewedHistoricalCorrectionReplay"].is_null()&&r["actualHistoricalScopedCorrectionAttribution"].is_null()&&r["externalEffectsAuthorized"]==false&&r["revisionSource"].as_str().is_some_and(registered_utterance)).collect()}
/// A confirmed original local role correction is evidence about that
/// exact source meaning, not universal lexical equivalence. Expose only
/// active complete same-project owner-confirmed correspondence, retaining
/// exact original correction source and source record identity.
pub(super) fn retained_owner_role_concept_witnesses(s:&Interaction,a:&Atom)->Vec<Value>{retained_owner_role_concept_observations(s).into_iter().filter(|row|atom(&row["foreignAtom"]).is_some_and(|foreign|foreign.predicate==a.predicate&&foreign.arguments==a.arguments)).collect()}
pub(super) fn retained_owner_role_concept_observations(s:&Interaction)->Vec<Value>{let records=rows(s);owner_role_concept_observations_in(s,&records)}
fn owner_role_concept_observations_in(s:&Interaction,records:&[Value])->Vec<Value>{
 let active=collect_applicable_role_corrections(records);let mut out=vec![];
 for row in active{if row["historicalConditionalOnly"]==true||row["ownerConfirmedReading"]!=true{continue;}let Some(record)=records.iter().find(|r|r["digest"]==row["actualRevisionRecordDigest"])else{continue;};let Some(foreign)=atom(&row["foreignAtom"])else{continue;};
  let Some(root)=row["revisionSource"].as_str().filter(|v|registered_utterance(v))else{continue;};let Some(text)=record["originalCorrectionText"].as_str()else{continue;};if record["actualOriginalCorrectionSourceSha256"]!=asterion_store::persistence::hash(text.as_bytes())||record["projectIdentity"]!=json!(super::super::meaning_context::project_identity(s))||!row["sourceRoots"].as_array().into_iter().flatten().any(|r|r.as_str()==Some(root)){continue;}
  let meaning=&record["actualOwnerRoleCorrection"]["originalMeaning"];if meaning["atoms"].as_array().is_none_or(|v|!v.contains(&json!(foreign))){continue;}if meaning["foreignRoleShape"]["completeSourceCoverage"]!=true{continue;}
  let mut witness=row.clone();witness["actualOriginalCorrectionStatementSha256"]=record["actualOriginalCorrectionSourceSha256"].clone();witness["actualOriginalCorrectionStatementSource"]=record["actualOwnerRoleCorrection"]["originalSource"].clone();witness["actualOriginalOwnerCompleteRoleMeaning"]=meaning.clone();witness["actualOriginalCorrectionRevisionTime"]=record["actualRevisionTime"].clone();witness["actualOriginalPriorOwnerSourcePins"]=json!(record["originalPriorSourceTexts"].as_array().into_iter().flatten().map(|p|json!({"source":p["source"],"actualOriginalTextSha256":p["actualOriginalTextSha256"],"actualOriginalSourceSpan":p["actualOriginalSourceSpan"]})).collect::<Vec<_>>());witness["actualNoUniversalRoleEquivalenceInferred"]=json!(true);out.push(witness);
 }out
}

/// Reopen original correction bytes only for the native contextual sense
/// learner. Existing exact local-role witnesses retain their original format.
pub(super) fn contextual_owner_role_observations(s:&Interaction,predicate:&str,arity:usize)->Vec<Value>{
 let records=rows(s);owner_role_concept_observations_in(s,&records).into_iter().filter(|row|atom(&row["foreignAtom"]).is_some_and(|a|a.predicate==predicate&&a.arguments.len()==arity)).filter_map(|mut row|{let record=records.iter().find(|r|r["digest"]==row["actualRevisionRecordDigest"])?;let text=record["originalCorrectionText"].as_str()?;if row["actualOriginalCorrectionStatementSha256"]!=asterion_store::persistence::hash(text.as_bytes()){return None;}row["actualExactOriginalCorrectionStatementText"]=json!(text);Some(row)}).collect()
}
fn collect_applicable_role_corrections(records:&[Value])->Vec<Value>{
 let mut result=vec![];for record in records{let correction=&record["actualOwnerRoleCorrection"];let historical=&record["reviewedHistoricalCorrectionReplay"];
  if correction["targetRevalidated"]==true&&(correction["priorWorldFactReplacedOnly"]==true||correction["actualOriginalUtteranceRevisionOnly"]==true){let target=&correction["target"];let targets=target["batchTargets"].as_array().cloned().unwrap_or_else(||vec![target.clone()]);for t in targets{let mapping=&t["sourceLexicalMapping"];if mapping["originalForeignAtom"].is_object()&&(correction["ownerConfirmedReading"]==true||t["actualOwnerConfirmedCorrectionChoice"]==true||t["contextualExactRepair"].is_object()||t["sourceDisjointValidated"]==true){result.push(json!({"foreignAtom":mapping["originalForeignAtom"],"targetAtom":t["replacementAtom"],"originalRoleEvidence":t,"sourceRoots":record["sourceRoots"],"revisionSource":record["revisionSource"],"ownerConfirmedReading":correction["ownerConfirmedReading"]==true||t["actualOwnerConfirmedCorrectionChoice"]==true,"historicalConditionalOnly":false,"actualRevisionRecordDigest":record["digest"],"actualRevisionChanges":record["changes"]}));}}}
  if historical["actualAdjacentOriginalMessageIndexesRevalidated"]==true&&historical["conditionalCorrectionOnly"]==true{for change in historical["changes"].as_array().into_iter().flatten(){let t=&change["exactSourceRoleWitness"];if t["originalCurrentAtom"].is_object()&&t["replacementAtom"].is_object()&&t["onlyLocalMeaningAlignment"]==true&&t["uniqueRetainedReferentTuple"]==true{result.push(json!({"foreignAtom":t["originalCurrentAtom"],"targetAtom":t["replacementAtom"],"originalRoleEvidence":t,"sourceRoots":record["sourceRoots"],"revisionSource":record["revisionSource"],"historicalConditionalOnly":true,"actualRevisionRecordDigest":record["digest"],"actualRevisionChanges":record["changes"]}));}}}
 }revision_lineage::active_local_mappings(result)
}
/// Both current lexical-role correction carriers share one retained source
/// revision read. Scoped aliases are demand-directed from live owner facts.
pub(super) fn working_context_role_corrections(s:&Interaction)->(Vec<Value>,Vec<Value>,bool,Value){let records=rows(s);let simple=collect_applicable_role_corrections(&records);match scoped_alias_lineage::project(s,&records){Ok(p)=>(simple,p.rows,p.complete,json!({"actualScopedRoleRevisionEdges":p.actual_role_edges,"actualLiveScopedAliasLineagePaths":p.actual_live_alias_paths,"actualAllScopedAliasAlternativesAdmitted":p.complete})),Err(e)=>(simple,vec![],false,json!({"actualScopedAliasLineageResourceGap":e,"actualAllScopedAliasAlternativesAdmitted":false}))}}
/// Request-local lexical evidence cache shared by every competing source
/// dependency graph. Exact original concept candidates are unchanged.
struct RevisionLexicalIndex{forms:BTreeMap<String,BTreeSet<String>>,senses:BTreeMap<(String,String),BTreeSet<String>>,memory:u64}
impl RevisionLexicalIndex{
 fn new(_model:&control_language_structure::StructureModel,memory:u64,_cancel:&AtomicBool)->Result<Self,String>{Ok(Self{forms:BTreeMap::new(),senses:BTreeMap::new(),memory})}
 fn forms(&mut self,model:&control_language_structure::StructureModel,raw:&str,_cancel:&AtomicBool)->Result<BTreeSet<String>,String>{let key=raw.to_lowercase();if let Some(v)=self.forms.get(&key){return Ok(v.clone());}
  let forms=super::source_lexical_forms::surface_forms(model,raw,self.memory)?.into_keys().collect::<BTreeSet<_>>();self.forms.insert(key,forms.clone());Ok(forms)
 }
 fn senses(&mut self,language:&str,model:&control_language_structure::StructureModel,raw:&str,part:&str,english:&mut control_language_structure::lexical_knowledge::Bank,foreign:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<BTreeSet<String>,String>{
  let key=(raw.to_lowercase(),part.to_owned());if let Some(v)=self.senses.get(&key){return Ok(v.clone());}
  let forms=self.forms(model,raw,cancel)?;let mut result=BTreeSet::new();for f in &forms{if language=="en"{for p in [part,"v","n"]{result.extend(english.original_candidates(f,p,cancel)?.into_keys());}}else{result.extend(foreign.english_senses(language,f,Some(part),cancel)?.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)));}}
  self.senses.insert(key,result.clone());Ok(result)
 }
}
fn operation_graph(s:&Interaction,language:&str,model:&control_language_structure::StructureModel,graph:&Value,memory:u64,english:&mut control_language_structure::lexical_knowledge::Bank,foreign:&mut control_language_structure::interlingual_bank::Bank,anchors:&BTreeSet<String>,lexical:&mut RevisionLexicalIndex,cancel:&AtomicBool,forced_question:bool)->Result<Option<Value>,String>{
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(None);};let Some(root)=nodes.iter().find(|n|n["head"]==0).and_then(|n|n["id"].as_u64())else{return Ok(None);};
 let question=forced_question||s.text.trim_end().ends_with(['?','？'])||nodes.iter().any(|n|n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int")));
 if !question{return Ok(None);}
 let mut witnesses=vec![];let mut references=vec![];let mut deictic=false;
 for n in nodes{
  let pos=n["partOfSpeech"].as_str().unwrap_or("");let tag=n["tag"].as_str().unwrap_or("");let raw=n["surface"].as_str().unwrap_or("");
  deictic|=tag.contains("PronType=Dem")||pos=="PRON"&&tag.contains("Person=3")||tag.contains("Poss=Yes")||matches!(raw.to_lowercase().as_str(),"our"|"my"|"now"|"it"|"this"|"that");
  let part=match pos{"VERB"=>"v","NOUN"=>"n","ADJ"=>"a","ADV"=>"r","PROPN"=>{references.push(json!({"surface":raw,"forms":[raw.to_lowercase()],"sourceSpan":n["byteSpan"],"originalPartOfSpeech":pos,"originalDependencyRole":n["relation"],"synsets":[]}));continue;},_=>continue};
  let forms=lexical.forms(model,raw,cancel)?;let senses=lexical.senses(language,model,raw,part,english,foreign,cancel)?;
  let overlap=senses.intersection(anchors).cloned().collect::<Vec<_>>();let operator=!overlap.is_empty()&&(n["id"]==root||n["head"]==root&&matches!(n["relation"].as_str(),Some("obj"|"nsubj"|"advmod"|"amod")));
  if operator{witnesses.push(json!({"sourceSpan":n["byteSpan"],"originalSourceText":raw,"sourceChangeSynsets":overlap}));}
  else if matches!(pos,"NOUN"|"PROPN"|"VERB"|"ADJ"){references.push(json!({"surface":raw,"forms":forms,"sourceSpan":n["byteSpan"],"originalPartOfSpeech":pos,"originalDependencyRole":n["relation"],"synsets":senses}));}
 }
 if witnesses.is_empty(){return Ok(None);}Ok(Some(json!({"language":language,"sourceChangeInquiryWitnesses":witnesses,"sourceReferences":references,"deictic":deictic,"originalSourceGraph":graph,"originalSourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,graph,&Value::Null).unwrap_or(Value::Null)})))
}
fn operation(s:&Interaction,grant:&Value,cancel:&AtomicBool,forced_question:bool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(None);}
 let language=if matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){s.language.clone()}else{automatic_language::candidates(s,grant)?.languages.first().cloned().unwrap_or_else(||"en".into())};
 let model=if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}}else{let Some(p)=control_language_structure::multilingual_pack::get(&language,memory)?else{return Ok(None);}; &p.model};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut foreign=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let mut lexical=RevisionLexicalIndex::new(model,memory,cancel)?;let mut anchors=BTreeSet::new();for(w,p)in [("change","v"),("change","n"),("revise","v"),("revision","n"),("correction","n"),("correct","v"),("difference","n"),("different","a"),("modify","v"),("update","v")]{anchors.extend(english.original_candidates(w,p,cancel)?.into_keys());}
 if let Some(first)=operation_graph(s,&language,model,&graph,memory,&mut english,&mut foreign,&anchors,&mut lexical,cancel,forced_question)?{return Ok(Some(first));}
 // The lattice can change role/attachment, not the original exact source
 // lexical evidence. Look across all original content POS candidates
 // before paying for it; no positive candidate is narrowed here.
 let mut possible=false;for n in graph["tokens"].as_array().into_iter().flatten(){let Some(raw)=n["surface"].as_str().filter(|v|v.chars().any(char::is_alphabetic))else{continue;};for part in ["v","n","a","r"]{if !lexical.senses(&language,model,raw,part,&mut english,&mut foreign,cancel)?.is_disjoint(&anchors){possible=true;break;}}if possible{break;}}
 if !possible{return Ok(None);}
 let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;let mut candidates=BTreeMap::new();
 for row in lattice["hypotheses"].as_array().into_iter().flatten(){if let Some(r)=operation_graph(s,&language,model,&row["graph"],memory,&mut english,&mut foreign,&anchors,&mut lexical,cancel,forced_question)?{
  let key=json!([r["sourceChangeInquiryWitnesses"].as_array().into_iter().flatten().map(|x|&x["sourceSpan"]).collect::<Vec<_>>(),r["sourceReferences"].as_array().into_iter().flatten().map(|x|&x["sourceSpan"]).collect::<Vec<_>>()]).to_string();candidates.entry(key).or_insert(r);
 }}
 if candidates.len()==1{Ok(candidates.into_values().next())}else{Ok(None)}
}
fn targets(s:&Interaction,w:&Value,grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let prior=rows(s);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/3);let mut scope_index=topic_scope::TopicIndex::default();let mut exact=vec![];let mut lexical=vec![];let mut generic=vec![];
 for r in &prior{
  let row=topic_scope::qualify(s,r,w,&mut bank,&mut inter,&mut scope_index,cancel)?;
  if row["unmatchedSpecificReferences"].as_array().is_some_and(|v|!v.is_empty()){continue;}
  if row["exactOriginalRelationOrParticipantMentions"].as_array().is_some_and(|v|!v.is_empty()){exact.push(row);}
  else if row["lexicalTopicProposals"].as_array().is_some_and(|v|!v.is_empty()){lexical.push(row);}
  else{generic.push(row);}
 }
 if !exact.is_empty(){return Ok(exact);}if lexical.len()==1{return Ok(lexical);}
 if lexical.len()>1{return Ok(lexical);}
 if (w["deictic"]==true||w["sourceReferences"].as_array().is_none_or(Vec::is_empty)&&prior.first().is_some_and(|r|r["revisionSource"]==s.discourse["source"]))&&prior.len()==1&&generic.len()==1{let mut row=generic.pop().unwrap();row["uniqueRetainedRevisionContext"]=json!(true);return Ok(vec![row]);}
 Ok(vec![])
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool,forced_question:bool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||rows(s).is_empty(){return Ok(false);}
 let Some(w)=operation(s,grant,cancel,forced_question)?else{return Ok(false);};let found=targets(s,&w,grant,cancel)?;if found.is_empty(){return Ok(false);}
 let language=w["language"].as_str().unwrap_or("en").to_owned();s.language=language.clone();
 // Lexical-only affinity can identify competing historical topics. Do not
 // collapse separate participants or operations into one revision history.
 let semantic_scopes=found.iter().flat_map(|r|r["record"]["changes"].as_array().into_iter().flatten()).filter_map(|v|atom(&v["priorAtom"])).map(|a|json!([a.predicate,a.arguments.first()]).to_string()).collect::<BTreeSet<_>>();
 if found.len()>1&&semantic_scopes.len()>1&&found.iter().all(|r|r["exactOriginalRelationOrParticipantMentions"].as_array().is_none_or(Vec::is_empty)){
  let choices=found.iter().map(|r|json!({"actualRevisionSource":r["record"]["revisionSource"],"originalCorrectionText":r["record"]["originalCorrectionText"],"sourceTopicQualification":r})).collect::<Vec<_>>();
  s.meaning=json!({"act":"source-conversation-clarification","originalSource":s.source,"revisionTopicAmbiguous":true,"readOnly":true});
  s.answers=json!({"status":"source-revision-topic-ambiguous","actualHistoricalRevisionCandidates":choices,"currentWorldFactsUnchanged":true,"externalEffectsAuthorized":false});
  s.responses.push(json!({"text":format!("{}\n{}",match language.as_str(){"fr"=>"Plusieurs corrections antérieures peuvent correspondre à votre question. Laquelle voulez-vous revoir ?","de"=>"Mehrere frühere Korrekturen passen möglicherweise zu deiner Frage. Welche meinst du?","ja"=>"該当する以前の訂正が複数あります。どの訂正についてですか？",_=>"More than one earlier revised topic could match your question. Which prior correction do you mean?"},choices.iter().filter_map(|r|r["originalCorrectionText"].as_str()).collect::<Vec<_>>().join("\n"))}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;return Ok(true);
 }
 // Multiple independent source revisions to the same explicitly named
 // relation are useful history, not ambiguity about changing a fact now.
 let found=revision_lineage::extend_topic(found,&rows(s));let (text,reports,roots,lineage)=revision_lineage::communicate(s,&found,grant,cancel)?;
 if reports.is_empty(){return Ok(false);}
 s.meaning=json!({"act":"source-knowledge-change-review","originalSource":s.source,"sourceObligationContract":w["originalSourceObligationContract"],"selectedRevisionSources":found.iter().map(|r|r["record"]["revisionSource"].clone()).collect::<Vec<_>>(),"sourceRoots":roots,"readOnly":true});
 s.answers=json!({"status":"source-knowledge-change-reviewed","originalInquiryWitness":w,"actualRevisionHistory":reports,"actualSourceRevisionLineage":lineage,"currentKnowledgeRevision":s.knowledge.revision,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text}));if !revision_impact::begin(s,grant)?{s.phase="done".into();s.pending=None;s.blocker=Value::Null;}Ok(true)
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{rows(s).iter().flat_map(|r|r["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect()}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{json!(rows(s).into_iter().filter(|r|r["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).all(|s|!removed.contains(s))).collect::<Vec<_>>())}
