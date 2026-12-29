//! Reconstruct pragmatic continuity only from exact original owner reports
//! and explicitly durable communication preference scopes. Earlier reports
//! are attributed source history; comparing their explicit polarity does
//! not establish a psychological state or inferred preference at another
//! time. Cross-language identity requires original lexical concept proof.
use super::*;
fn normalized(v:&str)->String{v.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
fn source_pin(s:&Interaction,record:&Value,text_key:&str,hash_key:&str,offset_key:&str,source_key:&str)->Option<Value>{
 let source=record[source_key].as_str().filter(|v|registered_utterance(v)||super::pragmatic_dialogue::live_record_current(s,record))?;let text=record[text_key].as_str().filter(|v|!v.is_empty())?;let sha=record[hash_key].as_str()?;if sha!=asterion_store::persistence::hash(text.as_bytes()){return None;}let offset=record[offset_key].as_u64()?;
 Some(json!({"actualOriginalOwnerSource":source,"actualOriginalOwnerSourceSha256":sha,"actualOriginalOwnerSourceSpan":[offset,offset.checked_add(text.len()as u64)?],"actualOriginalOwnerSourceText":text,"actualOriginalProjectIdentity":record["projectIdentity"],"actualOriginalLanguage":record["originalLanguage"]}))
}
fn properties(p:&Value)->(BTreeSet<String>,BTreeSet<String>){
 let mut lemmas=BTreeSet::new();let mut concepts=BTreeSet::new();for row in p["descriptorLexicalEvidence"]["actualOriginalDescriptorConcepts"].as_array().into_iter().flatten(){if let Some(form)=row["actualOriginalSourceLemma"].as_str(){lemmas.insert(normalized(form));}concepts.extend(row["actualOriginalConceptIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}(lemmas,concepts)
}
fn qualifiers(rows:&Value)->Vec<Value>{
 rows.as_array().into_iter().flatten().map(|r|json!([r["actualQualifierAttachmentRole"],r["text"].as_str().map(normalized),r["actualSourceOperatorMeaningAlternatives"]])).collect()
}
fn same_property(current:&Value,prior:&Value,current_language:&str,prior_language:&str)->Option<Value>{
 let (current_lemmas,current_ids)=properties(current);let (prior_lemmas,prior_ids)=properties(prior);
 if current_ids.is_empty()||prior_ids.is_empty(){return None;}
 if current_language==prior_language {
  let shared=current_lemmas.intersection(&prior_lemmas).cloned().collect::<Vec<_>>();if shared.is_empty()||current_ids!=prior_ids{return None;}
  return Some(json!({"actualOriginalSameLanguageDescriptorLemmaForms":shared,"actualOriginalConceptAlternatives":current_ids,"actualSameExplicitSourcePropertyWording":true,"actualSenseAlternativesRetained":true,"globalLexicalIdentityNotAsserted":true}));
 }
 if current_ids.len()==1&&current_ids==prior_ids{return Some(json!({"actualUniqueSharedOriginalInterlingualConcept":current_ids,"actualSourceLanguages":[current_language,prior_language],"actualExactLocalSourcePropertyConceptIdentity":true,"globalLexicalIdentityNotAsserted":true}));}
 None
}
pub(super) fn report_transition(s:&Interaction,current:&Value,prior:&Value)->Option<Value>{
 if current["actualReportedStateConditional"]==true||current["actualOriginalReportedTemporalScope"]!="present-source-state"||prior["actualSourceConditionalReport"]==true||prior["actualOriginalSourceReportTemporalScope"]!="present-source-state"{return None;}
 let project=json!(super::super::meaning_context::project_identity(s));if prior.get("projectIdentity")!=Some(&project){return None;}
 let pin=source_pin(s,prior,"actualOriginalSourceText","actualOriginalSourceSha256","actualOriginalSourceOffset","source")?;let source=pin["actualOriginalOwnerSource"].as_str()?;
 if source==s.source&&pin["actualOriginalOwnerSourceSpan"][1].as_u64().is_none_or(|b|b>s.source_text_origin_offset){return None;}
 let current_language=current["actualNativePragmaticSourceLanguage"].as_str()?;let prior_language=prior["originalLanguage"].as_str()?;
 let cq=qualifiers(&current["qualifiers"]);let pq=qualifiers(&prior["qualifiers"]);
 // Different attributed causes, topics, temporal modifiers or condition
 // phrases are not one state simply because their adjective is shared.
 if cq!=pq||current_language!=prior_language&&!cq.is_empty(){return None;}
 let mut comparisons=vec![];for a in current["actualReportedStateProperties"].as_array()?{
  let candidates=prior["actualOriginalSourceReportProperties"].as_array()?.iter().filter_map(|b|same_property(a,b,current_language,prior_language).map(|p|(b,p))).collect::<Vec<_>>();let [(b,proof)]=candidates.as_slice()else{continue;};
  let (Some(new_negative),Some(old_negative))=(a["negativeReport"].as_bool(),b["negativeReport"].as_bool())else{continue;};
  comparisons.push(json!({"actualEarlierOwnerReportedProperty":b,"actualCurrentOwnerReportedProperty":a,"actualSourcePropertyCorrespondence":proof,"actualEarlierExplicitNegativeReport":old_negative,"actualCurrentExplicitNegativeReport":new_negative,"actualExplicitReportPolarityChanged":old_negative!=new_negative,"actualSameOriginalQualifierScope":true,"actualNoInferredStateBetweenReports":true}));
 }
 if comparisons.is_empty(){return None;}let changed=comparisons.iter().any(|r|r["actualExplicitReportPolarityChanged"]==true);
 Some(json!({"actualPriorOwnerSourcePin":pin,"actualCurrentOwnerSource":s.source,"actualCurrentOwnerSourceSpan":[s.source_text_origin_offset,s.source_text_origin_offset.saturating_add(s.text.len()as u64)],"actualCurrentOwnerSourceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalReportPropertyComparisons":comparisons,"actualExplicitOwnerReportChanged":changed,"actualHistoricalReportedStateNotCurrentFact":true,"actualNoInferredPrivateState":true,"sourceRoots":[source,s.source],"externalEffectsAuthorized":false}))
}
pub(super) fn preference_transitions(s:&Interaction,history:&[Value],current:&[Value])->Vec<Value>{
 let project=json!(super::super::meaning_context::project_identity(s));let mut out=vec![];
 for row in current{
  if row["actualPreferenceLifetime"]!="standing-source-preference"||row["projectIdentity"]!=project{continue;}
  let Some(previous)=history.iter().rev().find(|r|r["scope"]==row["scope"]&&r["dimension"]==row["dimension"]&&r["projectIdentity"]==project&&r["actualPreferenceLifetime"]=="standing-source-preference")else{continue;};
  let Some(pin)=source_pin(s,previous,"originalText","originalSourceTextSha256","originalSourceOffset","source")else{continue;};
  if previous["value"]==row["value"]&&previous["negativePreference"]==row["negativePreference"]&&previous["actualPreferenceForce"]==row["actualPreferenceForce"]{continue;}
  let Some(root)=pin["actualOriginalOwnerSource"].as_str()else{continue;};if root==s.source&&pin["actualOriginalOwnerSourceSpan"][1].as_u64().is_none_or(|b|b>s.source_text_origin_offset){continue;}
  out.push(json!({"actualPriorOwnerSourcePin":pin,"actualPreviousCommunicationPreference":previous,"actualCurrentCommunicationPreference":row,"actualSameOriginalPreferenceDimension":row["dimension"],"actualSameOriginalCommunicationScope":row["scope"],"actualCurrentOwnerPreferenceSource":s.source,"actualCurrentEffectivePreferenceRoleChanged":true,"originalEarlierPreferenceRetainedAsHistory":true,"actualNoOppositePreferenceInferredFromNegation":true,"otherIndependentPreferenceDimensionsUnchanged":true,"sourceRoots":[root,s.source],"externalEffectsAuthorized":false}));
 }
 out
}
pub(super) fn report_followup(language:&str,transition:&Value)->Option<&'static str>{if transition["actualExplicitOwnerReportChanged"]!=true{return None;}Some(match language{"fr"=>"Votre description actuelle est différente de celle que vous aviez donnée précédemment.","de"=>"Deine aktuelle Schilderung unterscheidet sich von der früheren.","ja"=>"以前お話しされた状態とは異なる内容ですね。",_=>"That's different from what you told me earlier."})}
pub(super) fn preference_followup(language:&str,transitions:&[Value])->Option<&'static str>{if transitions.is_empty(){return None;}Some(match language{"fr"=>"Cela remplace uniquement votre préférence précédente sur ce point.","de"=>"Das ersetzt nur deine frühere Präferenz in diesem Punkt.","ja"=>"この点についての以前の希望だけを更新しました。",_=>"That replaces your earlier preference on this point."})}
