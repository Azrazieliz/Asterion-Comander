//! Source-qualified acquisition of contextual operation meaning from actual
//! owner-selected operation/target ambiguities. Learn lexical-semantic
//! sense plus independently parsed matrix role shape; never infer authority,
//! truth or a permanent global meaning from an individual owner choice.
use super::*;

const SCHEMA:&str="asterion.control.owner-qualified-context-operation-observation/1";
fn sha(text:&str)->String{asterion_store::persistence::hash(text.as_bytes())}
fn operation_senses(w:&Value,op:&str)->Option<(Value,BTreeSet<String>)>{
 let mut witnesses=vec![];if let Some(row)=w["acquiredOperationWitnesses"].get(op){witnesses.push(row);}if op=="reconsider"{if let Some(row)=w["acquiredOperationWitnesses"].get("assess-feasibility"){witnesses.push(row);}}
 let first=witnesses.first()?;let span=&first["sourceSpan"];if witnesses.iter().any(|row|row["sourceSpan"]!=*span){return None;}
 let senses=witnesses.iter().flat_map(|source|source["originalSenseOverlap"].as_array().into_iter().flatten()).flat_map(|r|r["originalSynsetIds"].as_array().into_iter().flatten()).filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 if senses.is_empty(){return None;}Some((json!({"sourceSpan":span,"actualOriginalCandidateOperationWitnesses":witnesses}),senses))
}
fn candidate_ops(w:&Value)->Option<BTreeSet<String>>{
 let ops=w["actualCompetingMatrixOperationAlternatives"].as_array()?.iter().map(Value::as_str).collect::<Option<Vec<_>>>()?.into_iter().map(str::to_owned).collect::<BTreeSet<_>>();
 if ops.len()<2||ops.iter().any(|op|!matches!(op.as_str(),"explain"|"reconsider"|"continue"|"compare")){return None;}Some(ops)
}
fn shape(w:&Value,op:&str,original:&str)->Option<Value>{
 if w["actualMatrixTokenScopeComplete"]!=true||w["actualMatrixNegated"]==true||!w["conditional"].is_null(){return None;}
 let alternatives=candidate_ops(w)?;if !alternatives.contains(op){return None;}
 let unknown=&w["actualOriginalUnknownMatrixOperation"];let unrecognized=unknown.is_object();
 let (operation,senses,all_senses,forms)=if unrecognized{
  if unknown["actualUnknownOperationMeaningUnresolved"]!=true||w["actualOperationCandidatesAreOwnerReviewProposals"]!=true{return None;}
  let senses=strings(&unknown["actualCompleteOriginalLexicalSenseInventory"]);let forms=unknown["actualOriginalAcquiredStructuralLexicalForms"].as_object()?.keys().cloned().collect::<BTreeSet<_>>();
  (json!({"sourceSpan":unknown["actualOriginalUnknownOperatorByteSpan"],"actualOriginalUnfamiliarLexicalMeaning":unknown}),senses.clone(),senses,forms)
 }else{
  let(operation,senses)=operation_senses(w,op)?;let mut all=BTreeSet::new();
  for candidate in &alternatives{let(other,ids)=operation_senses(w,candidate)?;if other["sourceSpan"]!=operation["sourceSpan"]{return None;}all.extend(ids);}
  (operation,senses,all,BTreeSet::new())
 };
 let span=&operation["sourceSpan"];let(a,b)=span[0].as_u64().zip(span[1].as_u64()).and_then(|(a,b)|usize::try_from(a).ok().zip(usize::try_from(b).ok()))?;
 let raw=original.get(a..b)?;let graph=&w["originalStructure"];
 if graph["originalSha256"]!=sha(original){return None;}
 let nodes=graph["tokens"].as_array()?;let source=nodes.iter().find(|r|r["byteSpan"]==*span&&r["surface"]==raw)?;let root=nodes.iter().find(|r|r["head"]==0&&r["relation"]=="root")?;let source_id=source["id"].as_u64()?;
 if !w["actualOriginalMatrixTokenIds"].as_array()?.iter().any(|id|id.as_u64()==Some(source_id)){return None;}
 if unrecognized&&(source!=&unknown["actualOriginalUnknownMatrixToken"]||unknown["actualOriginalUnknownOperatorSurface"]!=raw||forms.is_empty()){return None;}
 let syntax=json!({"actualOperatorPos":source["partOfSpeech"],"actualOperatorDependency":source["relation"],"actualMatrixRootPos":root["partOfSpeech"],"actualOperatorOwnsRoot":source["id"]==root["id"],"actualOperatorDirectlyAttachedToMatrix":source["head"]==root["id"],"actualOriginalQuestionForce":w["actualOriginalContextQuestionForce"],"actualOriginalImperativeForce":w["actualOriginalContextImperativeForce"],"actualSourceDeicticReference":w["sourceDeicticReference"],"actualExplicitTemporalReferenceScope":w["temporalReferenceScope"]});
 Some(json!({"actualOriginalSourceOperatorSpan":span,"actualOriginalSourceOperatorText":raw,"actualOriginalSourceOperatorWitness":operation,"actualOriginalSelectedOperationSenses":senses,"actualAllOriginalOperatorSenseAlternatives":all_senses,"actualOriginalAcquiredStructuralLexicalForms":forms,"actualSourceOperatorPreviouslyUnfamiliar":unrecognized,"actualCompetingSourceOperations":alternatives,"actualIndependentlyParsedMatrixRoleShape":syntax,"actualOriginalSourceGrammarRevision":graph["modelRevision"],"actualSourceLanguage":w["sourceLanguage"],"actualUnfamiliarLexemeMeaningNotAssumedGlobal":unrecognized}))
}
fn pin(v:&Value)->Result<String,String>{let mut body=v.clone();if let Some(row)=body.as_object_mut(){row.remove("digest");}digest("control.source-qualified-context-operation-observation",&body)}
pub(super) fn observe(s:&Interaction)->Result<Value,String>{
 let w=&s.meaning["contextualResumeWitness"];let rejected=w["actualOwnerRejectedProposedUnknownContextOperations"]==true;
 if (!rejected&&w["actualOwnerExplicitlySelectedContextOperation"]!=true)||w["ownerSelectionSource"]!=s.source||!registered_utterance(&s.source)||w["actualOwnerSelectionSourceTextSha256"]!=sha(&s.text)||w["sourceIntentRevalidated"]!=true{return Ok(Value::Null);}
 let Some(original_source)=w["originalContinuationSource"].as_str().filter(|v|registered_utterance(v)&&*v!=s.source)else{return Ok(Value::Null);};let Some(original)=w["originalContinuationText"].as_str()else{return Ok(Value::Null);};
 if w["actualOriginalContinuationSourceSha256"]!=sha(original){return Ok(Value::Null);}
 if rejected{
  let Some(candidate)=candidate_ops(w).and_then(|v|v.into_iter().next())else{return Ok(Value::Null);};let Some(profile)=shape(w,&candidate,original).filter(|r|r["actualSourceOperatorPreviouslyUnfamiliar"]==true)else{return Ok(Value::Null);};
  let mut row=json!({"schema":SCHEMA,"actualOriginalContextOperationSource":original_source,"actualOriginalContextOperationTextSha256":sha(original),"actualOriginalOwnerSelectionSource":s.source,"actualOriginalOwnerSelectionTextSha256":sha(&s.text),"actualOwnerSelectedOperation":"source-context-operation-other","actualOwnerRejectedProposedUnknownContextOperations":true,"actualIndependentlyReopenedSourceOperationProfile":profile,"actualOriginalProjectIdentity":super::super::super::super::meaning_context::project_identity(s),"actualOwnerSelectedOperationAndTarget":false,"sourceRoots":[original_source,s.source],"actualNoWorldTruthOrEffectAuthorityInferred":true,"externalEffectsAuthorized":false});
  row["digest"]=json!(pin(&row)?);return Ok(row);
 }
 let Some(op)=w["operation"].as_str()else{return Ok(Value::Null);};let Some(profile)=shape(w,op,original)else{return Ok(Value::Null);};
 let Some(target)=w["actualSelectedContextOperationTarget"].as_object()else{return Ok(Value::Null);};let selected=&w["actualSelectedContextOperationTarget"];
 let Some(target_source)=selected["originalSource"].as_str().filter(|v|registered_utterance(v)&&*v!=original_source&&*v!=s.source)else{return Ok(Value::Null);};
 let Some(kind)=selected["kind"].as_str()else{return Ok(Value::Null);};if profile["actualSourceOperatorPreviouslyUnfamiliar"]==true&&!matches!(kind,"question"|"document-question"){return Ok(Value::Null);}
 // One exact target scope is the owner-reviewed context of this operation
 // sample. Multi-objective comparison is retained by its ordinary route,
 // not reduced to a one-target learned meaning.
 let mut roots=BTreeSet::from([original_source.to_owned(),s.source.clone(),target_source.to_owned()]);
 let prior_operation_selection=if let Some(operation_source)=w["actualOwnerOperationSelectionSource"].as_str(){
  if !registered_utterance(operation_source)||!roots.insert(operation_source.into())||w["actualLaterOwnerTargetSelectionSource"]!=s.source||w["actualLaterOwnerTargetSelectionTextSha256"]!=sha(&s.text)||!w["actualOwnerOperationSelectionTextSha256"].is_string(){return Ok(Value::Null);}
  json!({"actualSeparateOwnerOperationSelectionSource":operation_source,"actualSeparateOwnerOperationSelectionTextSha256":w["actualOwnerOperationSelectionTextSha256"],"actualSubsequentOwnerTargetSelectionSource":s.source,"actualSubsequentOwnerTargetSelectionTextSha256":sha(&s.text)})
 }else{Value::Null};
 let mut row=json!({"schema":SCHEMA,"actualSeparatedOwnerOperationTargetSelection":prior_operation_selection,"actualOriginalContextOperationSource":original_source,"actualOriginalContextOperationTextSha256":sha(original),"actualOriginalOwnerSelectionSource":s.source,"actualOriginalOwnerSelectionTextSha256":sha(&s.text),"actualOwnerSelectedOperation":op,"actualOwnerSelectedTargetKind":kind,"actualOwnerSelectedTargetSource":target_source,"actualOwnerSelectedTargetIdentity":selected["identity"],"actualOwnerSelectedTargetOriginalTextSha256":selected["originalTextSha256"],"actualIndependentlyReopenedSourceOperationProfile":profile,"actualOriginalProjectIdentity":super::super::super::super::meaning_context::project_identity(s),"actualOwnerSelectedOperationAndTarget":true,"sourceRoots":roots,"actualNoWorldTruthOrEffectAuthorityInferred":true,"externalEffectsAuthorized":false});
 let _=target;row["digest"]=json!(pin(&row)?);Ok(row)
}
fn reopened<'a>(s:&Interaction,row:&'a Value,turns:&BTreeMap<&str,Vec<&Value>>)->Option<&'a Value>{
 let sample=&row["actualContextualOperationSelectionObservation"];if sample["schema"]!=SCHEMA||sample["digest"].as_str()!=pin(sample).ok().as_deref()||(sample["actualOwnerSelectedOperationAndTarget"]!=true&&sample["actualOwnerRejectedProposedUnknownContextOperations"]!=true)||sample["externalEffectsAuthorized"]!=false||sample["actualOriginalProjectIdentity"]!=json!(super::super::super::super::meaning_context::project_identity(s)){return None;}
 if sample["actualOriginalOwnerSelectionSource"]!=row["originalSource"]||sample["actualOriginalOwnerSelectionTextSha256"]!=row["actualOriginalTextSha256"]||row["originalText"].as_str().is_none_or(|t|row["actualOriginalTextSha256"]!=sha(t)){return None;}
 let chain=&sample["actualSeparatedOwnerOperationTargetSelection"];
 if chain.is_object(){let earlier=chain["actualSeparateOwnerOperationSelectionSource"].as_str()?;if chain["actualSubsequentOwnerTargetSelectionSource"]!=sample["actualOriginalOwnerSelectionSource"]||chain["actualSubsequentOwnerTargetSelectionTextSha256"]!=sample["actualOriginalOwnerSelectionTextSha256"]||!turns.get(earlier)?.iter().any(|r|r["actualOriginalTextSha256"]==chain["actualSeparateOwnerOperationSelectionTextSha256"]&&r["originalText"].as_str().is_some_and(|text|r["actualOriginalTextSha256"]==sha(text))){return None;}}
 let source=sample["actualOriginalContextOperationSource"].as_str()?;let original=turns.get(source)?.iter().copied().find(|v|v["actualOriginalTextSha256"]==sample["actualOriginalContextOperationTextSha256"]&&v["originalText"].as_str().is_some_and(|t|v["actualOriginalTextSha256"]==sha(t)))?;
 let profile=&sample["actualIndependentlyReopenedSourceOperationProfile"];let Some((a,b))=profile["actualOriginalSourceOperatorSpan"][0].as_u64().zip(profile["actualOriginalSourceOperatorSpan"][1].as_u64())else{return None;};if original["originalText"].as_str()?.get(a as usize..b as usize)!=profile["actualOriginalSourceOperatorText"].as_str(){return None;}
 if sample["actualOwnerRejectedProposedUnknownContextOperations"]!=true{
  let target=sample["actualOwnerSelectedTargetSource"].as_str()?;
  if !turns.get(target)?.iter().any(|row|row["actualOriginalTextSha256"]==sample["actualOwnerSelectedTargetOriginalTextSha256"]&&row["originalText"].as_str().is_some_and(|t|row["actualOriginalTextSha256"]==sha(t))){return None;}
 }
 if sample["sourceRoots"].as_array()?.iter().any(|root|root.as_str().is_none_or(|root|!turns.contains_key(root))){return None;}Some(sample)
}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
pub(super) struct CandidateEvidence{pub receipt:Option<Value>,pub complete:bool}
pub(super) struct OperationIndex{samples:Vec<Value>,complete:bool}
pub(super) fn acquire(s:&Interaction,turns:&[Value],budget:&mut u64,c:&AtomicBool)->OperationIndex{
 let mut index=BTreeMap::<&str,Vec<&Value>>::new();for row in turns{if c.load(Ordering::Acquire)||*budget==0{return OperationIndex{samples:vec![],complete:false};}*budget-=1;if let Some(source)=row["originalSource"].as_str(){index.entry(source).or_default().push(row);}}
 let mut samples=vec![];for row in turns{if c.load(Ordering::Acquire)||*budget==0{return OperationIndex{samples,complete:false};}*budget-=1;if let Some(sample)=reopened(s,row,&index){samples.push(sample.clone());}}
 OperationIndex{samples,complete:true}
}
pub(super) fn candidate(s:&Interaction,w:&Value,target:&Value,index:&OperationIndex,budget:&mut u64,c:&AtomicBool)->Result<CandidateEvidence,String>{
 if !index.complete{return Ok(CandidateEvidence{receipt:None,complete:false});}
 let Some(op)=w["operation"].as_str()else{return Ok(CandidateEvidence{receipt:None,complete:true});};
 let original=w["originalContinuationText"].as_str().unwrap_or(&s.text);let Some(profile)=shape(w,op,original)else{return Ok(CandidateEvidence{receipt:None,complete:true});};
 let mut support=vec![];let mut incompatible=vec![];
 let keys=|profile:&Value,all:bool|{let senses=if all{&profile["actualAllOriginalOperatorSenseAlternatives"]}else{&profile["actualOriginalSelectedOperationSenses"]};let mut keys=strings(senses).into_iter().map(|sense|format!("sense:{sense}")).collect::<BTreeSet<_>>();
  // A genuinely new lexical form need not already exist in a semantic
  // dictionary. Source-disjoint explicit owner choices can acquire an
  // exact same-language morphological root under its independently
  // reopened matrix role profile. No cross-language form guess.
  if profile["actualSourceOperatorPreviouslyUnfamiliar"]==true{if let Some(language)=profile["actualSourceLanguage"].as_str(){keys.extend(strings(&profile["actualOriginalAcquiredStructuralLexicalForms"]).into_iter().map(|form|format!("form:{language}:{form}")));}}keys};
 let selected_senses=keys(&profile,false);let all_senses=keys(&profile,true);
 for sample in &index.samples{
  if c.load(Ordering::Acquire)||*budget==0{return Ok(CandidateEvidence{receipt:None,complete:false});}*budget-=1;
  let prior=&sample["actualIndependentlyReopenedSourceOperationProfile"];
  let rejected=sample["actualOwnerRejectedProposedUnknownContextOperations"]==true;
  if prior["actualIndependentlyParsedMatrixRoleShape"]!=profile["actualIndependentlyParsedMatrixRoleShape"]||prior["actualCompetingSourceOperations"]!=profile["actualCompetingSourceOperations"]||prior["actualSourceOperatorPreviouslyUnfamiliar"]!=profile["actualSourceOperatorPreviouslyUnfamiliar"]||!rejected&&sample["actualOwnerSelectedTargetKind"]!=target["kind"]||
     sample["actualOriginalContextOperationTextSha256"]==sha(original)||!rejected&&sample["actualOwnerSelectedTargetSource"]==target["originalSource"]{continue;}
  let prior_all=keys(prior,true);if prior_all.is_disjoint(&all_senses){continue;}
  if rejected||sample["actualOwnerSelectedOperation"]!=op{incompatible.push(sample.clone());continue;}
  let prior_selected=keys(prior,false);let shared=selected_senses.intersection(&prior_selected).cloned().collect::<BTreeSet<_>>();if !shared.is_empty(){support.push((sample,shared));}
 }
 // Different owner selections on an admissible source topology are
 // genuine context alternatives, not errors to discard. Do not select
 // an operation if an independently observed competing choice remains.
 if !incompatible.is_empty(){return Ok(CandidateEvidence{receipt:Some(json!({"actualCompetingOwnerOperationObservations":incompatible,"actualCurrentSourceOperationProfile":profile,"actualLearnedOperationSelectionQualified":false,"actualNoImplicitPriorOperationAuthorized":true})),complete:true});}
 for(i,(first,a))in support.iter().enumerate(){for(second,b)in support.iter().skip(i+1){
  if c.load(Ordering::Acquire)||*budget==0{return Ok(CandidateEvidence{receipt:None,complete:false});}*budget-=1;
  let shared=a.intersection(b).cloned().collect::<Vec<_>>();if shared.is_empty()||!strings(&first["sourceRoots"]).is_disjoint(&strings(&second["sourceRoots"]))||first["actualOriginalContextOperationTextSha256"]==second["actualOriginalContextOperationTextSha256"]||first["actualOwnerSelectedTargetSource"]==second["actualOwnerSelectedTargetSource"]{continue;}
  let receipt=json!({"actualCurrentSourceOperationProfile":profile,"actualIndependentOwnerOperationSelectionExamples":[first,second],"actualSharedOriginalOperationSenseIdentities":shared.iter().filter_map(|v|v.strip_prefix("sense:")).collect::<Vec<_>>(),"actualSharedOriginalLearnedLexicalFormIdentities":shared.iter().filter_map(|v|v.strip_prefix("form:")).collect::<Vec<_>>(),"actualOriginalTargetScopeKind":target["kind"],"actualSourceDisjointOperationRoleTopology":true,"actualDifferentOriginalUtteranceAndPriorTargetThanExamples":true,"actualLearnedOperationSelectionQualified":true,"actualCurrentSourceGrammarStillRequired":true,"actualNoNewEffectAuthority":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});return Ok(CandidateEvidence{receipt:Some(receipt),complete:true});
 }}Ok(CandidateEvidence{receipt:None,complete:true})
}
pub(super) fn operation_label(language:&str,op:&str)->&'static str{match(language,op){
 ("fr","suspend-intent")=>"mettre en pause",("fr","cancel-intent")=>"annuler",("fr","reactivate-intent")=>"réactiver",
 ("de","suspend-intent")=>"pausieren",("de","cancel-intent")=>"abbrechen",("de","reactivate-intent")=>"reaktivieren",
 ("ja","suspend-intent")=>"一時停止する",("ja","cancel-intent")=>"取り消す",("ja","reactivate-intent")=>"再有効化する",
 (_,"suspend-intent")=>"pause",(_,"cancel-intent")=>"cancel",(_,"reactivate-intent")=>"reopen",
 ("fr","explain")=>"expliquer",("fr","reconsider")=>"réexaminer",("fr","continue")=>"reprendre",("fr","compare")=>"comparer",
 ("de","explain")=>"erklären",("de","reconsider")=>"erneut prüfen",("de","continue")=>"fortsetzen",("de","compare")=>"vergleichen",
 ("ja","explain")=>"説明する",("ja","reconsider")=>"再検討する",("ja","continue")=>"続ける",("ja","compare")=>"比較する",
 (_,"explain")=>"explain",(_,"reconsider")=>"reconsider",(_,"continue")=>"continue",(_,"compare")=>"compare",_=>""
}}
