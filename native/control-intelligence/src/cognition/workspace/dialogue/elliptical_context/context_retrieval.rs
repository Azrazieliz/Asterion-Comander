//! Renewable retrieval of original semantic context, independent of the
//! answer. The current source fragment is first independently interpreted;
//! only then can its exact entity/concept or reviewed reference anchors
//! retrieve older original graph cohorts. The nearest cohort is never
//! silently removed and every competing reading of a matched cohort remains.
use super::*;
use crate::cognition::semantic::meaning_graph::TermKind;
#[derive(Clone,Serialize,Deserialize)]
struct Anchor{fragment:String,source_roots:BTreeSet<String>,entity:Option<Value>,literal:Option<Value>,lexical:Value,part:String}
#[derive(Clone,Serialize,Deserialize,Default)]
pub(super) struct Scan{
 initialized:bool,roots:Vec<OriginalRoot>,root_at:usize,anchors:Vec<Anchor>,expressions:Vec<String>,terms:Vec<String>,seen_expressions:BTreeSet<String>,seen_terms:BTreeSet<String>,matched:BTreeMap<String,Vec<Value>>,lexical:BTreeMap<String,Value>,complete:bool,#[serde(default)] growth:u64,
}
fn cohort(root:&OriginalRoot)->String{json!([root.source,root.position,root.span]).to_string()}
pub(super) fn original_roots(s:&Interaction,g:&MeaningGraph)->Vec<OriginalRoot>{
 let project=super::super::super::meaning_context::project_identity(s);let mut roots=BTreeMap::<(String,String),OriginalRoot>::new();
 for a in &g.alternatives{let Some(pin)=g.sources.get(&a.original_source_pin)else{continue;};let Some(node)=g.expressions.get(&a.expression)else{continue;};
  if !eligible_source(s,pin)||node.scope.project_identity!=project||!matches!(a.admission,Admission::IndependentlyAdmitted|Admission::CompetingCompleteReading){continue;}
  roots.insert((a.expression.clone(),a.original_source_pin.clone()),OriginalRoot{expression:a.expression.clone(),source_pin:a.original_source_pin.clone(),source:pin.root.clone(),span:a.original_span.or(pin.original_byte_span),position:a.turn_position,language:node.scope.language.clone().unwrap_or_else(||s.language.clone()),admission:a.admission,retrieval:Value::Null});
 }
 let mut out=roots.into_values().collect::<Vec<_>>();out.sort_by_key(|r|(std::cmp::Reverse(r.position),std::cmp::Reverse(r.span.map(|v|v[1]).unwrap_or(0)),r.expression.clone()));out
}
fn anchors(s:&Interaction,fragments:&BTreeMap<String,Value>)->Vec<Anchor>{
 fragments.iter().filter_map(|(id,f)|{if f["actualCompleteOriginalFragmentCoverage"]!=true{return None;}let op=&f["actualOriginalFragmentOperand"];let mode=op["mode"].as_str()?;let roots=f["actualOriginalReferencedSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|r|super::super::super::meaning_context::contextual_owner_source(s,r)||s.acoustic_context_preview_roots.contains(*r)).map(str::to_owned).collect::<BTreeSet<_>>();
  let entity=matches!(mode,"named-entity"|"source-resolved-entity"|"exact-entity").then(||op["term"].clone()).filter(|v|v.as_str().is_some_and(|x|!x.is_empty()&&!matches!(x,"i"|"me"|"you"|"we"|"us")));
  let literal=(mode=="source-literal").then(||op["term"].clone()).filter(|v|!v.is_null());
  let lexical=if matches!(mode,"definite-description"|"source-bare-description"|"existential-description"|"source-description"){f["actualOriginalHeadLexicalIdentity"].clone()}else{Value::Null};let part=op["actualNominalHeadPartOfSpeech"].as_str().unwrap_or("").to_owned();
  (!roots.is_empty()||entity.is_some()||literal.is_some()||lexical.is_object()).then_some(Anchor{fragment:id.clone(),source_roots:roots,entity,literal,lexical,part})
 }).collect()
}
fn lexical_key(identity:&Value,part:&str)->String{json!([identity,part]).to_string()}
fn lexical_concept(identity:&Value,part:&str,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let Some(language)=identity["language"].as_str()else{return Ok(None);};let Some(forms)=identity["alternatives"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};let category=match part{"NOUN"=>"n","ADJ"=>"a","ADV"=>"r",_=>return Ok(None)};
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/3);let mut foreign=control_language_structure::interlingual_bank::Bank::new(memory/2);let mut concepts=BTreeSet::<String>::new();let mut receipts=vec![];
 for form in forms{let Some(lemma)=form.as_str()else{return Ok(None);};let (ids,receipt)=if language=="en"{let ids=english.original_candidates(lemma,category,c)?;let ids=ids.into_keys().collect::<BTreeSet<_>>();(ids.clone(),json!({"actualOriginalEnglishSenseInventory":ids,"originalLemma":lemma}))}else if matches!(language,"fr"|"de"|"ja"){
  let inv=foreign.source_lemma_evidence(language,lemma,Some(part),c)?;if inv["originalUnmappedSourceSenseRows"].as_array().is_none_or(|v|!v.is_empty()){return Ok(None);}let rows=foreign.english_senses(language,lemma,Some(part),c)?;let ids=rows.iter().filter_map(|r|r["englishSourceSynset"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();let source=inv["mappedOriginalSourceSenseRows"].as_array().into_iter().flatten().flat_map(|r|r["englishSourceSynsets"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect::<BTreeSet<_>>();if source!=ids{return Ok(None);}(ids,json!({"actualOriginalForeignSenseInventory":inv,"actualOriginalInterlingualConceptReceipts":rows}))
 }else{return Ok(None);};if ids.is_empty(){return Ok(None);}concepts.extend(ids);receipts.push(receipt);
 }
 if concepts.is_empty(){return Ok(None);}let unique=concepts.first().filter(|_|concepts.len()==1).cloned();
 // Polysemy is uncertainty, not absence of semantic information. All
 // actual original senses remain candidates for retrieving prior source
 // cohorts; no one sense or entity follows from overlap.
 Ok(Some(json!({"actualUniqueCompleteOriginalLexicalConcept":unique,"actualCompleteOriginalLexicalConceptAlternatives":concepts,"actualOriginalLexicalEvidence":receipts,"actualConceptNotWorldEntityIdentity":true,"actualOriginalConceptAmbiguityPreserved":true})))
}
impl Scan{
 pub(super) fn initialize(&mut self,s:&Interaction,g:&MeaningGraph,fragments:&BTreeMap<String,Value>,nearest:&[OriginalRoot]){if self.initialized{return;}self.initialized=true;self.anchors=anchors(s,fragments);if self.anchors.is_empty(){self.complete=true;return;}let _=nearest;self.roots=original_roots(s,g);}
 fn lexical(&mut self,identity:&Value,part:&str,memory:u64,c:&AtomicBool)->Result<Value,String>{let key=lexical_key(identity,part);if let Some(row)=self.lexical.get(&key){return Ok(row.clone());}let result=match lexical_concept(identity,part,memory,c){Ok(v)=>v.unwrap_or(Value::Null),Err(e)if e.starts_with("E_SOURCE")||e.starts_with("E_LANGUAGE")=>Value::Null,Err(e)=>return Err(e)};self.growth=self.growth.saturating_add(crate::cognition::workspace::serialized_extent(&result)?.saturating_mul(8)).saturating_add(key.len()as u64*8+128);self.lexical.insert(key,result.clone());Ok(result)}
 fn term_match(&mut self,g:&MeaningGraph,id:&str,memory:u64,c:&AtomicBool)->Result<Vec<Value>,String>{
  let Some(term)=g.terms.get(id)else{return Ok(vec![]);};let mut matches=vec![];for anchor in self.anchors.clone(){
   let proof=match &term.term{
    TermKind::Entity{canonical} if anchor.entity.as_ref()==Some(canonical)=>Some(json!({"actualExactCurrentCanonicalEntity":canonical,"actualEntityAnchorNotUniqueProposition":true})),
    TermKind::Literal{value} if anchor.literal.as_ref()==Some(value)=>Some(json!({"actualExactCurrentLiteral":value,"actualLiteralAnchorNotUniqueProposition":true})),
    TermKind::Structure{value,..} if anchor.lexical.is_object()&&matches!(value["mode"].as_str(),Some("definite-description"|"source-bare-description"|"existential-description"|"source-description"))&&value["actualNominalHeadPartOfSpeech"].as_str()==Some(anchor.part.as_str())&&value["head"].is_object()=>{
     if anchor.lexical==value["head"]&&anchor.lexical["alternatives"].as_array().is_some_and(|v|!v.is_empty()){Some(json!({"actualExactOriginalLexicalHeadIdentity":anchor.lexical,"actualSharedLexicalHeadNotUniqueSenseOrEntity":true}))}else{let current=self.lexical(&anchor.lexical,&anchor.part,memory,c)?;let prior=self.lexical(&value["head"],&anchor.part,memory,c)?;
      // Reuse old serialized unique-concept witnesses as a singleton
      // intersection; new source witnesses preserve the entire sense set.
      let candidates=|v:&Value|{let mut result=v["actualCompleteOriginalLexicalConceptAlternatives"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if let Some(unique)=v["actualUniqueCompleteOriginalLexicalConcept"].as_str(){result.insert(unique.into());}result};
      let current_ids=candidates(&current);let prior_ids=candidates(&prior);let shared=current_ids.intersection(&prior_ids).cloned().collect::<BTreeSet<_>>();
      if shared.is_empty(){None}else{let exact=shared.first().filter(|_|current_ids.len()==1&&prior_ids.len()==1).cloned();Some(json!({"actualExactSharedSourceLexicalConcept":exact,"actualCompetingSharedOriginalLexicalConcepts":shared,"actualOriginalCurrentConceptAlternatives":current_ids,"actualOriginalPriorConceptAlternatives":prior_ids,"actualCurrentOriginalConceptWitness":current,"actualPriorOriginalConceptWitness":prior,"actualSharedConceptNotEntityIdentity":true,"actualConceptOverlapOnlyRetrievesContext":true,"actualOwnerMeaningNotSelectedByLexicalOverlap":true}))}}},
    _=>None
   };if let Some(proof)=proof{matches.push(json!({"actualCurrentFragmentIdentity":anchor.fragment,"actualOriginalMatchedTermId":id,"actualOriginalMatchedTerm":term,"actualSemanticAnchor":proof,"actualExactCurrentSourceReference":false}));}
  }Ok(matches)
 }
 fn advance_root(&mut self){self.root_at+=1;self.expressions.clear();self.terms.clear();self.seen_expressions.clear();self.seen_terms.clear();}
 pub(super) fn complete(&self)->bool{self.complete}
 pub(super) fn take_growth(&mut self)->u64{std::mem::take(&mut self.growth)}
 pub(super) fn step(&mut self,g:&MeaningGraph,memory:u64,c:&AtomicBool)->Result<(),String>{
  if self.complete{return Ok(());}if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source context retrieval".into());}let Some(root)=self.roots.get(self.root_at).cloned()else{self.complete=true;return Ok(());};let key=cohort(&root);
  if self.expressions.is_empty()&&self.terms.is_empty()&&self.seen_expressions.is_empty(){
   for anchor in self.anchors.iter().filter(|a|a.source_roots.contains(&root.source)){let proof=json!({"actualCurrentFragmentIdentity":anchor.fragment,"actualExactCurrentSourceReference":true,"actualOriginalReferencedSourceRoot":root.source,"actualMatchedOriginalSourcePin":root.source_pin});let rows=self.matched.entry(key.clone()).or_default();if !rows.contains(&proof){self.growth=self.growth.saturating_add(crate::cognition::workspace::serialized_extent(&proof)?.saturating_mul(8));rows.push(proof);}}
   self.expressions.push(root.expression.clone());
  }
  if let Some(id)=self.terms.pop(){if !self.seen_terms.insert(id.clone()){return Ok(());}let matched=match self.term_match(g,&id,memory,c){Ok(v)=>v,Err(e)=>{self.seen_terms.remove(&id);self.terms.push(id);return Err(e);}};for mut found in matched{found["actualMatchedOriginalExpression"]=json!(root.expression);found["actualMatchedOriginalSourcePin"]=json!(root.source_pin);let rows=self.matched.entry(key.clone()).or_default();if !rows.contains(&found){self.growth=self.growth.saturating_add(crate::cognition::workspace::serialized_extent(&found)?.saturating_mul(8));rows.push(found);}}if let Some(term)=g.terms.get(&id){match &term.term{TermKind::Structure{components,..}=>{self.growth=self.growth.saturating_add(crate::cognition::workspace::serialized_extent(components)?.saturating_mul(8));self.terms.extend(components.values().cloned());},TermKind::Proposition{expression}=>{self.growth=self.growth.saturating_add(expression.len()as u64*8+128);self.expressions.push(expression.clone());},_=>{}}}return Ok(());}
  if let Some(id)=self.expressions.pop(){if !self.seen_expressions.insert(id.clone()){return Ok(());}if let Some(node)=g.expressions.get(&id){self.growth=self.growth.saturating_add(crate::cognition::workspace::serialized_extent(&node.expression)?.saturating_mul(8));self.expressions.extend(node.expression.children().into_iter().map(str::to_owned));self.terms.extend(node.expression.terms().into_iter().map(str::to_owned));}return Ok(());}
  self.advance_root();Ok(())
 }
 pub(super) fn selected(&self,g:&MeaningGraph,nearest:&[OriginalRoot])->Vec<OriginalRoot>{
  let mut out=nearest.to_vec();let latest=nearest.iter().map(cohort).collect::<BTreeSet<_>>();let mut seen=out.iter().map(|r|(r.expression.clone(),r.source_pin.clone())).collect::<BTreeSet<_>>();
  // The nearest original source is not discarded if its fragment has no
  // lexical anchor, but when a real typed anchor exists preserve it just
  // as we do for older source cohorts.
  for root in &mut out{if let Some(proof)=self.matched.get(&cohort(root)){root.retrieval=json!({"actualOlderSourceContext":false,"actualPersistentOriginalGraphContextRetrieval":true,"actualSourceCohortAnchors":proof,"actualExactCurrentSourceReference":proof.iter().any(|r|r["actualExactCurrentSourceReference"]==true),"actualOriginalCompetingCohortPreserved":true});}}
  for root in &self.roots{if let Some(proof)=self.matched.get(&cohort(root)){if seen.insert((root.expression.clone(),root.source_pin.clone())){let mut root=root.clone();root.retrieval=json!({"actualOlderSourceContext":!latest.contains(&cohort(&root)),"actualPersistentOriginalGraphContextRetrieval":true,"actualSourceCohortAnchors":proof,"actualExactCurrentSourceReference":proof.iter().any(|r|r["actualExactCurrentSourceReference"]==true),"actualOriginalCompetingCohortPreserved":true});out.push(root);}}}
  // Reviewed evidence is attached to the exact selected owner expression,
  // not fetched from a different conversation or source scope.
  let owners=out.iter().filter(|r|r.retrieval.is_object()).map(|r|(r.expression.clone(),r.clone())).collect::<BTreeMap<_,_>>();
  for link in &g.context_links{let Some(owner)=owners.get(&link.from)else{continue;};if !matches!(link.kind,ContextLinkKind::SupportingEvidence|ContextLinkKind::SourceDependency){continue;}let Some(node)=g.expressions.get(&link.to)else{continue;};if g.expressions.get(&owner.expression).is_none_or(|o|o.scope.project_identity!=node.scope.project_identity){continue;}
   for (id,pin) in node.source_pins.iter().filter_map(|id|g.sources.get(id).map(|p|(id,p))){if !matches!(pin.modality,Modality::OriginalDocument|Modality::Image|Modality::Video|Modality::Audio|Modality::Screen|Modality::StructuredWork)||pin.sha256.is_none()||!seen.insert((link.to.clone(),id.clone())){continue;}
    let mut retrieval=owner.retrieval.clone();retrieval["actualLinkedOriginalOwnerExpression"]=json!(owner.expression);retrieval["actualLinkedOriginalOwnerSourceRoot"]=json!(owner.source);retrieval["actualLinkedSourceEvidenceExpression"]=json!(link.to);retrieval["actualLinkedSourceEvidencePin"]=json!(id);retrieval["actualOriginalSourceEvidenceLink"]=json!(link);
    out.push(OriginalRoot{expression:link.to.clone(),source_pin:id.clone(),source:pin.root.clone(),span:pin.original_byte_span,position:owner.position,language:node.scope.language.clone().unwrap_or_else(||owner.language.clone()),admission:Admission::IndependentlyAdmitted,retrieval});
   }
  }out
 }
}
/// Recheck retained graph identities after an explicit delayed selection.
pub(super) fn fragment_root(root:&OriginalRoot,fragment:&Value)->Option<OriginalRoot>{
 if !root.retrieval.is_object(){return Some(root.clone());}let key=json!([fragment["actualOriginalLanguage"],fragment["actualOriginalFragmentOperand"],fragment["actualOriginalCaseRoleMarkers"],fragment["actualOriginalQuestionForce"],fragment["actualOriginalContinuationFraming"]]).to_string();
 let rows=root.retrieval["actualSourceCohortAnchors"].as_array()?.iter().filter(|v|v["actualCurrentFragmentIdentity"].as_str()==Some(key.as_str())).cloned().collect::<Vec<_>>();if rows.is_empty(){if root.retrieval["actualOlderSourceContext"]==true{return None;}let mut unanchored=root.clone();unanchored.retrieval=Value::Null;return Some(unanchored);}let mut root=root.clone();root.retrieval["actualExactCurrentSourceReference"]=json!(rows.iter().any(|r|r["actualExactCurrentSourceReference"]==true));root.retrieval["actualSourceCohortAnchors"]=json!(rows);Some(root)
}
pub(super) fn anchor_pins(root:&OriginalRoot)->BTreeSet<String>{root.retrieval["actualSourceCohortAnchors"].as_array().into_iter().flatten().filter_map(|r|r["actualMatchedOriginalSourcePin"].as_str().map(str::to_owned)).collect()}
pub(super) fn valid(g:&MeaningGraph,root:&OriginalRoot)->bool{
 if !root.retrieval.is_object(){return true;}let source=if let Some(owner)=root.retrieval["actualLinkedOriginalOwnerSourceRoot"].as_str(){
  if root.retrieval["actualLinkedSourceEvidenceExpression"]!=root.expression||root.retrieval["actualLinkedSourceEvidencePin"]!=root.source_pin||!g.context_links.iter().any(|link|json!(link)==root.retrieval["actualOriginalSourceEvidenceLink"]&&link.to==root.expression&&root.retrieval["actualLinkedOriginalOwnerExpression"].as_str()==Some(link.from.as_str())){return false;}owner
 }else{root.source.as_str()};root.retrieval["actualSourceCohortAnchors"].as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|proof|{let Some(pin)=proof["actualMatchedOriginalSourcePin"].as_str().and_then(|id|g.sources.get(id))else{return false;};if pin.root!=source{return false;}
 if proof["actualExactCurrentSourceReference"]==true{return proof["actualOriginalReferencedSourceRoot"]==source;}
 let Some(id)=proof["actualOriginalMatchedTermId"].as_str()else{return false;};g.terms.get(id).is_some_and(|v|json!(v)==proof["actualOriginalMatchedTerm"])&&proof["actualMatchedOriginalExpression"].as_str().is_some_and(|id|g.expressions.contains_key(id)&&g.alternatives.iter().any(|a|a.expression==id&&a.original_source_pin==proof["actualMatchedOriginalSourcePin"].as_str().unwrap_or("")&&a.turn_position==root.position&&(root.retrieval["actualLinkedOriginalOwnerSourceRoot"].is_string()||a.original_span.or(pin.original_byte_span)==root.span)))}))
}
