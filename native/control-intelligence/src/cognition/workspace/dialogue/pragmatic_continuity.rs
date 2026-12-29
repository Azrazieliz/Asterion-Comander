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
fn descriptor_exact(p:&Value,text:&str)->bool{
 p["sourceDescriptorSpan"][0].as_u64().zip(p["sourceDescriptorSpan"][1].as_u64()).and_then(|(a,b)|text.get(a as usize..b as usize)).is_some_and(|v|!v.is_empty()&&p["sourceDescriptor"]==v)
}
fn same_property(current:&Value,prior:&Value,current_language:&str,prior_language:&str)->Option<Value>{
 let (current_lemmas,current_ids)=properties(current);let (prior_lemmas,prior_ids)=properties(prior);
 if current_ids.is_empty()||prior_ids.is_empty(){return None;}
 if current_language==prior_language {
  let shared=current_lemmas.intersection(&prior_lemmas).cloned().collect::<Vec<_>>();if !shared.is_empty()&&current_ids==prior_ids{return Some(json!({"actualOriginalSameLanguageDescriptorLemmaForms":shared,"actualOriginalConceptAlternatives":current_ids,"actualSameExplicitSourcePropertyWording":true,"actualSenseAlternativesRetained":true,"globalLexicalIdentityNotAsserted":true}));}
  // Independently complete shared concept identity also supports a real
  // same-language paraphrase, rather than only literal repeated wording.
 }
 // A shared foreign lexical membership alone does not disambiguate a
 // descriptor. Independently complete original source inventories must
 // agree on the sole concept, including any unmapped foreign senses.
 if current["descriptorLexicalEvidence"]["actualOriginalCompleteDescriptorInventory"]==true&&prior["descriptorLexicalEvidence"]["actualOriginalCompleteDescriptorInventory"]==true&&current_ids.len()==1&&current_ids==prior_ids{return Some(json!({"actualUniqueSharedOriginalInterlingualConcept":current_ids,"actualSourceLanguages":[current_language,prior_language],"actualExactLocalSourcePropertyConceptIdentity":true,"globalLexicalIdentityNotAsserted":true}));}
 None
}
fn scoped_qualifiers<'a>(report:&'a Value,p:&Value,properties:usize,text:&str)->Option<Vec<&'a Value>>{
 let mut out=vec![];for q in report["qualifiers"].as_array().into_iter().flatten(){
  let (a,b)=q["originalSpan"][0].as_u64().zip(q["originalSpan"][1].as_u64())?;if text.get(a as usize..b as usize)!=q["text"].as_str(){return None;}
  match q["actualQualifierAttachmentScope"].as_str(){
   Some("matrix-report")=>out.push(q),
   Some("exact-source-property")=>if q["actualQualifierPropertySpan"]==p["sourceDescriptorSpan"]{out.push(q);},
   Some("matrix-or-root-property-unresolved")=>return None,
   // A previous single-property source report's complete qualifier scope
   // remains valid; older multi-property reports lack attachment evidence.
   None if properties==1=>out.push(q),_=>return None,
  }
 }Some(out)
}
struct QualifierMatcher{
 english:control_language_structure::lexical_knowledge::Bank,
 inter:control_language_structure::interlingual_bank::Bank,
 cached:BTreeMap<(String,String,String,String),Option<Value>>,
 memory:u64,work:u64,bytes:u64,
 incomplete:bool,
}
impl QualifierMatcher{
 fn new(memory:u64,work:u64)->Self{Self{english:control_language_structure::lexical_knowledge::Bank::new(memory/4),inter:control_language_structure::interlingual_bank::Bank::new(memory/3),cached:BTreeMap::new(),memory,work,bytes:0,incomplete:false}}
 fn property_inventory(&mut self,lang:&str,p:&Value,c:&AtomicBool)->Result<Option<BTreeSet<String>>,String>{
  let mut concepts=BTreeSet::new();let rows=p["descriptorLexicalEvidence"]["actualOriginalDescriptorConcepts"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  if rows.is_empty(){return Ok(None);}
  for row in rows{if self.work==0||c.load(Ordering::Acquire){self.incomplete=true;return Ok(None);}self.work-=1;let Some(form)=row["actualOriginalSourceLemma"].as_str()else{return Ok(None);};
   let ids=if lang=="en"{self.english.original_candidates(form,"a",c)?.into_keys().collect::<BTreeSet<_>>()}else{let source=self.inter.source_lemma_evidence(lang,form,Some("ADJ"),c)?;if source!=row["actualOriginalSourceLexicalInventory"]||source["originalUnmappedSourceSenseRows"].as_array().is_none_or(|v|!v.is_empty()){return Ok(None);}self.inter.english_senses(lang,form,Some("ADJ"),c)?.iter().filter_map(|v|v["englishSourceSynset"].as_str().map(str::to_owned)).collect()};
   let stored=row["actualOriginalConceptIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if ids!=stored||row["actualOriginalSourceSenseInventoryComplete"]!=true{return Ok(None);}concepts.extend(ids);
  }Ok((concepts.len()==1).then_some(concepts))
 }
 fn concept(&mut self,lang:&str,node:&Value,c:&AtomicBool)->Result<Option<BTreeSet<String>>,String>{
  let part=match node["pos"].as_str(){Some("NOUN")=>"n",Some("ADJ")=>"a",Some("ADV")=>"r",_=>return Ok(None)};
  if node["operatorScope"].as_array().is_none_or(|v|!v.is_empty()){return Ok(None);}
  let mut concepts=BTreeSet::new();for form in node["forms"].as_array().into_iter().flatten().filter_map(Value::as_str){
   if self.work==0||c.load(Ordering::Acquire){self.incomplete=true;return Ok(None);}self.work-=1;
   if lang=="en"{concepts.extend(self.english.original_candidates(form,part,c)?.into_keys());}
   else{let pos=match part{"n"=>"NOUN","a"=>"ADJ",_=>"ADV"};let inventory=self.inter.source_lemma_evidence(lang,form,Some(pos),c)?;if inventory["originalSourceLemmaAttested"]!=true{continue;}if inventory["originalUnmappedSourceSenseRows"].as_array().is_none_or(|r|!r.is_empty()){return Ok(None);}concepts.extend(self.inter.english_senses(lang,form,Some(pos),c)?.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned))); }
  }Ok((concepts.len()==1).then_some(concepts))
 }
 fn matching(&mut self,lang:&str,a:&Value,prior_lang:&str,b:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
  if a["actualQualifierAttachmentRole"]!=b["actualQualifierAttachmentRole"]||a["actualSourceOperatorMeaningAlternatives"]!=b["actualSourceOperatorMeaningAlternatives"]{return Ok(None);}
  let Some((x,y))=a["text"].as_str().zip(b["text"].as_str())else{return Ok(None);};
  if lang==prior_lang{return Ok((normalized(x)==normalized(y)).then(||json!({"actualExactOriginalQualifierWording":x,"actualPriorOriginalQualifierWording":y,"actualSourceRoleAndOperatorScopePreserved":true})));}
  // Full original nominal/adverbial attachment alignment and every actual
  // source component's complete singleton concept are independently
  // required. A preposition or clause with unqualified cross-language
  // operator meaning is never silently erased.
  if !matches!(a["actualQualifierAttachmentRole"].as_str(),Some("advmod"|"obl"))||a["actualSourceOperatorMeaningAlternatives"].as_array().is_some_and(|v|!v.is_empty()){return Ok(None);}
  let key=(lang.to_owned(),x.to_owned(),prior_lang.to_owned(),y.to_owned());if let Some(row)=self.cached.get(&key){return Ok(row.clone());}
  let evidence=match cross_context_correction::nominal_equivalence_between_measured(lang,prior_lang,x,y,&mut self.inter,&mut self.english,&mut self.work,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{self.incomplete=true;return Ok(None);},Err(e)=>return Err(e)};
  let mut qualified=None;if let Some(e)=evidence.filter(|r|r["fullLexicalComponentCoverage"]==true&&r["uniqueComponentRoleAlignment"]==true&&r["actualSemanticFunctionScopePreserved"]==true&&cross_context_correction::exact_nominal_alignment_receipt_live(r,x,y,lang,prior_lang)){
   let input=&e["actualNominalAttachmentProofInput"];let Some(source)=input["sourceComponents"].as_array()else{return Ok(None);};let Some(target)=input["targetComponents"].as_array()else{return Ok(None);};let Some(assignment)=e["actualOriginalRoleAssignment"].as_object()else{return Ok(None);};let mut receipts=vec![];
   for (left,right) in assignment{let Some(index)=left.parse::<u64>().ok()else{return Ok(None);};let Some(right)=right.as_u64()else{return Ok(None);};let Some(l)=source.iter().find(|r|r["index"].as_u64()==Some(index))else{return Ok(None);};let Some(r)=target.iter().find(|r|r["index"].as_u64()==Some(right))else{return Ok(None);};let a=self.concept(lang,l,c)?;let b=self.concept(prior_lang,r,c)?;let Some(a)=a.filter(|v|Some(v)==b.as_ref())else{return Ok(None);};receipts.push(json!({"actualOriginalSourceComponent":l,"actualPriorSourceComponent":r,"actualCompleteSharedSingletonConcept":a}));}
   if !receipts.is_empty()&&receipts.len()==source.len()&&receipts.len()==target.len(){qualified=Some(json!({"actualSourcePhraseAlignment":e,"actualCompleteSourceComponentConceptCorrespondences":receipts,"actualSourceQualifierScopeOnly":true,"globalReferentIdentityNotInferred":true}));}
  }
  let extent=crate::cognition::workspace::serialized_extent(&json!([key,qualified]))?.saturating_mul(8);if self.bytes.saturating_add(extent)<=self.memory/8{self.bytes=self.bytes.saturating_add(extent);self.cached.insert(key,qualified.clone());}
  Ok(qualified)
 }
 fn scope(&mut self,current:&Value,prior:&Value,p:&Value,q:&Value,current_text:&str,prior_text:&str,current_lang:&str,prior_lang:&str,c:&AtomicBool)->Result<Option<Value>,String>{
  let count=current["actualReportedStateProperties"].as_array().map(Vec::len).unwrap_or(0);let old_count=prior["actualOriginalSourceReportProperties"].as_array().map(Vec::len).unwrap_or(0);
  let Some(a)=scoped_qualifiers(current,p,count,current_text)else{return Ok(None);};let Some(b)=scoped_qualifiers(prior,q,old_count,prior_text)else{return Ok(None);};if a.len()!=b.len(){return Ok(None);}if a.is_empty(){return Ok(Some(json!({"actualOriginalQualifierScopeEmptyOnBoth":true})));}let mut edges=vec![vec![];a.len()];let mut candidates=BTreeMap::new();
  for(i,x)in a.iter().enumerate(){for(j,y)in b.iter().enumerate(){if self.work==0||c.load(Ordering::Acquire){self.incomplete=true;return Ok(None);}self.work-=1;if let Some(proof)=self.matching(current_lang,x,prior_lang,y,c)?{edges[i].push(j);candidates.insert((i,j),proof);}}}
  let Some(assignment)=cross_context_correction::qualify_original_role_occurrence_bijection(&edges,self.memory/8,c)?else{return Ok(None);};let receipts=assignment.into_iter().enumerate().map(|(i,j)|json!({"actualOriginalCurrentQualifier":a[i],"actualOriginalPriorQualifier":b[j],"actualQualifierCorrespondence":candidates.get(&(i,j))})).collect::<Vec<_>>();
  Ok(Some(json!({"actualIndependentCompleteQualifierScopeAssignment":receipts,"actualNoInferredQualifierOrCausalDependency":true})))
 }
}
/// Compare each current reported property with its own latest exact earlier
/// report, not only the most recent overall emotional/state utterance. This
/// is historical conversational continuity, not an inferred psychological
/// state or an assessment of how the owner changed between reports.
pub(super) fn report_transitions(s:&Interaction,current:&Value,history:&[Value],grant:&Value,c:&AtomicBool)->Result<(Value,u64),String>{
 if current["actualReportedStateConditional"]==true||current["actualOriginalReportedTemporalScope"]!="present-source-state"{return Ok((Value::Null,0));}
 let Some(current_language)=current["actualNativePragmaticSourceLanguage"].as_str()else{return Ok((Value::Null,0));};let Some(properties)=current["actualReportedStateProperties"].as_array()else{return Ok((Value::Null,0));};
 let initial=grant["work"].as_u64().unwrap_or(0)/4;let mut matcher=QualifierMatcher::new(grant["memoryBytes"].as_u64().unwrap_or(64<<20),initial);let project=json!(super::super::meaning_context::project_identity(s));let mut comparisons=vec![];let mut roots=BTreeSet::from([s.source.clone()]);
 for (i,p) in properties.iter().enumerate(){
  if !descriptor_exact(p,&s.text){continue;}
  let available=(matcher.work/(properties.len()-i).max(1)as u64).max(1).min(matcher.work);let reserved=matcher.work.saturating_sub(available);matcher.work=available;
  for prior in history{
   if matcher.work==0||c.load(Ordering::Acquire){matcher.incomplete=true;break;}matcher.work-=1;
   if prior["actualSourceConditionalReport"]==true||prior["actualOriginalSourceReportTemporalScope"]!="present-source-state"||prior.get("projectIdentity")!=Some(&project){continue;}
   // A copular report and a felt/experienced report are separate source
   // pragmatic operators. Their explicit property wording can contrast,
   // but this does not establish a shared report force or actual state.
   // Legacy report force may not have been retained.
   let prior_operator=prior.get("actualOriginalSourceReportOperator");let same_force=prior_operator.is_some_and(|v|v.is_null()==current["actualSourceReportOperator"].is_null());
   let Some(pin)=source_pin(s,prior,"actualOriginalSourceText","actualOriginalSourceSha256","actualOriginalSourceOffset","source")else{continue;};let Some(source)=pin["actualOriginalOwnerSource"].as_str()else{continue;};if source==s.source&&pin["actualOriginalOwnerSourceSpan"][1].as_u64().is_none_or(|b|b>s.source_text_origin_offset){continue;}
   let Some(prior_language)=prior["originalLanguage"].as_str()else{continue;};let Some(prior_text)=prior["actualOriginalSourceText"].as_str()else{continue;};let Some(old_properties)=prior["actualOriginalSourceReportProperties"].as_array()else{continue;};
   let mut candidates=vec![];for q in old_properties{if matcher.work==0||c.load(Ordering::Acquire){matcher.incomplete=true;break;}matcher.work-=1;if !descriptor_exact(q,prior_text){continue;}let Some(mut property)=same_property(p,q,current_language,prior_language)else{continue;};
    if property["actualExactLocalSourcePropertyConceptIdentity"]==true{let a=match matcher.property_inventory(current_language,p,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{matcher.incomplete=true;None},Err(e)=>return Err(e)};let b=match matcher.property_inventory(prior_language,q,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{matcher.incomplete=true;None},Err(e)=>return Err(e)};if a.is_none()||a!=b{continue;}property["actualBothOriginalLexicalInventoriesIndependentlyReopened"]=json!(true);}
    let scope=match matcher.scope(current,prior,p,q,&s.text,prior_text,current_language,prior_language,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{matcher.incomplete=true;None},Err(e)=>return Err(e)};let Some(scope)=scope else{continue;};candidates.push((q,property,scope));}
   if matcher.work==0||c.load(Ordering::Acquire){matcher.incomplete=true;break;}if candidates.is_empty(){continue;}let [(q,property,scope)]=candidates.as_slice()else{break;};
   let Some((new,old))=p["negativeReport"].as_bool().zip(q["negativeReport"].as_bool())else{break;};roots.insert(source.into());comparisons.push(json!({"actualCurrentOriginalPropertyIndex":i,"actualEarlierOwnerReportedProperty":q,"actualCurrentOwnerReportedProperty":p,"actualSourcePropertyCorrespondence":property,"actualQualifierScopeCorrespondence":scope,"actualPriorOwnerSourcePin":pin,"actualEarlierExplicitNegativeReport":old,"actualCurrentExplicitNegativeReport":new,"actualExplicitReportPolarityChanged":old!=new,"actualSameOriginalQualifierScope":true,"actualEarlierReportForceUnrecorded":prior_operator.is_none(),"actualSameOriginalReportForce":same_force,"actualReportedWordingContrastOnly":!same_force,"actualNoInferredStateBetweenReports":true}));break;
  }
  matcher.work=matcher.work.saturating_add(reserved);
 }
 let used=initial.saturating_sub(matcher.work);if comparisons.is_empty(){return Ok((if matcher.incomplete{json!({"actualPriorReportSearchDeferred":true,"actualNoPriorStateInferred":true})}else{Value::Null},used));}let changed=comparisons.iter().any(|r|r["actualExplicitReportPolarityChanged"]==true);
 Ok((json!({"actualCurrentOwnerSource":s.source,"actualCurrentOwnerSourceSpan":[s.source_text_origin_offset,s.source_text_origin_offset.saturating_add(s.text.len()as u64)],"actualCurrentOwnerSourceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalReportPropertyComparisons":comparisons,"actualExplicitOwnerReportChanged":changed,"actualHistoricalReportedStateNotCurrentFact":true,"actualNoInferredPrivateState":true,"actualPriorReportSearchDeferred":matcher.incomplete,"sourceRoots":roots,"externalEffectsAuthorized":false}),used))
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
pub(super) fn report_followup(language:&str,transition:&Value)->Option<String>{
 if transition["actualExplicitOwnerReportChanged"]!=true{return None;}
 let changed=transition["actualOriginalReportPropertyComparisons"].as_array().into_iter().flatten().filter(|v|v["actualExplicitReportPolarityChanged"]==true).filter_map(|v|v["actualCurrentOwnerReportedProperty"]["sourceDescriptor"].as_str()).collect::<BTreeSet<_>>();
 let names=changed.into_iter().map(|t|match language{"fr"=>format!("« {t} »"),"de"=>format!("„{t}“"),"ja"=>format!("「{t}」"),_=>format!("“{t}”")}).collect::<Vec<_>>().join(if language=="ja"{"、"}else{", "});
 if names.is_empty(){return None;}
 Some(match language{"fr"=>format!("C’est différent de ce que vous m’aviez dit auparavant au sujet de {names}."),"de"=>format!("Das ist anders als deine frühere Schilderung zu {names}."),"ja"=>format!("{names}について、以前お話しされた内容とは異なりますね。"),_=>format!("That's different from what you told me earlier about {names}.")})
}
pub(super) fn preference_followup(language:&str,transitions:&[Value])->Option<&'static str>{if transitions.is_empty(){return None;}Some(match language{"fr"=>"Cela remplace uniquement votre préférence précédente sur ce point.","de"=>"Das ersetzt nur deine frühere Präferenz in diesem Punkt.","ja"=>"この点についての以前の希望だけを更新しました。",_=>"That replaces your earlier preference on this point."})}
