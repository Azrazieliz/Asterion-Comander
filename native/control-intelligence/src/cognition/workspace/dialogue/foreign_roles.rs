//! Shared semantic role representation for source-trained multilingual
//! structural packs. Lexical predicates are namespaced by learned language;
//! cross-language equivalence is acquired by the same validated role mapping
//! as monolingual wording, not a hardcoded translation dictionary.
use super::*;
#[path="foreign_roles/quantified.rs"] mod quantified;
#[path="foreign_roles/flat_surface_search.rs"] mod flat_surface_search;
#[path="foreign_roles/correction_occurrences.rs"] mod correction_occurrences;
pub(super) use flat_surface_search::{search_reply,ForeignSurfaceSearch};
pub(super) fn quantified_operator(n:&Value)->bool{quantified::operator(n).is_some()}
const SCHEMA:&str="asterion.control.native-multilingual-role-frame/1";
fn phrase(nodes:&[Value],root:u64,text:&str,excluded:&BTreeSet<u64>)->Option<(String,Value,BTreeSet<u64>)>{
 fn visit(nodes:&[Value],id:u64,excluded:&BTreeSet<u64>,seen:&mut BTreeSet<u64>)->Option<()>{
  if !seen.insert(id){return None;}for n in nodes.iter().filter(|n|n["head"].as_u64()==Some(id)){
   let child=n["id"].as_u64()?;if excluded.contains(&child){continue;}
   let role=n["relation"].as_str()?.split(':').next()?;if role=="nmod"{if !nodes.iter().any(|r|r["head"].as_u64()==Some(child)&&r["relation"]=="case"&&r["partOfSpeech"]=="ADP"){return None;}}else if !matches!(role,"det"|"amod"|"compound"|"flat"|"fixed"|"nummod"|"punct"|"case"){return None;}visit(nodes,child,excluded,seen)?;
  }Some(())
 }
 let mut seen=BTreeSet::new();visit(nodes,root,excluded,&mut seen)?;
 let mut selected=nodes.iter().filter(|n|n["id"].as_u64().is_some_and(|id|seen.contains(&id))&&n["partOfSpeech"]!="PUNCT").collect::<Vec<_>>();selected.sort_by_key(|n|n["byteSpan"][0].as_u64());for pair in selected.windows(2){let a=pair[0]["byteSpan"][1].as_u64()?as usize;let b=pair[1]["byteSpan"][0].as_u64()?as usize;if a>b||!text.get(a..b)?.chars().all(char::is_whitespace){return None;}}
 let first=selected.first()?;let last=selected.last()?;let a=first["byteSpan"][0].as_u64()?as usize;let mut b=last["byteSpan"][1].as_u64()?as usize;
 if text.get(b..)?.trim().is_empty(){let raw=text.get(a..b)?;b=a+raw.trim_end_matches(['.','?','!']).len();}
 if a>=b{return None;}Some((text.get(a..b)?.into(),json!([a,b]),seen))
}
fn typed_descriptor(nodes:&[Value],root:u64,text:&str,excluded:&BTreeSet<u64>,slot:usize,inventory:&Value)->Option<Value>{
 let head=nodes.iter().find(|n|n["id"].as_u64()==Some(root)&&n["partOfSpeech"]=="NOUN")?;let markers=nodes.iter().filter(|n|n["head"].as_u64()==Some(root)&&n["relation"]=="det"&&n["partOfSpeech"]=="DET"&&(n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int")||t.contains("PronType=Rel"))||n["surface"].as_str().is_some_and(|v|inventory["interrogativeForms"].get(&v.to_lowercase()).is_some()))).collect::<Vec<_>>();let [marker]=markers.as_slice()else{return None;};let (raw,span,ids)=phrase(nodes,root,text,excluded)?;let mut omit=excluded.clone();omit.insert(marker["id"].as_u64()?);let (class,class_span,_)=phrase(nodes,root,text,&omit)?;if class.is_empty()||ids.len()<2{return None;}Some(json!({"answerRolePosition":slot,"answerVariable":"answer","originalTypedNominalSpan":span,"originalTypedNominal":raw,"sourceInterrogativeMarker":marker["byteSpan"],"classDescriptor":class.to_lowercase(),"classDescriptorSourceSpan":class_span,"sourceNominalHead":head["surface"],"sourceClassNotDropped":true}))
}
/// Original nominal role witnesses from this very grammatical alternative.
fn current_role_anchors(s:&Interaction,nodes:&[Value],target:u64,text:&str,inventory:&Value,cancel:Option<&AtomicBool>)->Value{
 if text!=s.text&&!s.text.contains(text){return Value::Null;}
 let mut rows=vec![];
 for head in nodes.iter().filter(|n|n["id"].as_u64().is_some_and(|id|id!=target)&&matches!(n["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"))&&matches!(n["relation"].as_str().map(|r|r.split(':').next().unwrap_or("")),Some("nsubj"|"obj"|"iobj"|"obl"))){
  let Some(id)=head["id"].as_u64()else{continue;};let Some((raw,span,ids))=phrase(nodes,id,text,&BTreeSet::new())else{continue;};
  if nodes.iter().any(|n|n["id"].as_u64().is_some_and(|i|ids.contains(&i))&&(n["partOfSpeech"]=="PRON"||quantified_operator(n)||n["tag"].as_str().is_some_and(|tag|tag.contains("PronType=Int")||tag.contains("PronType=Rel")))){continue;}
  let slot=if head["relation"].as_str().is_some_and(|r|r.starts_with("nsubj")){0}else{1};let Ok(entity)=open_frame_term(s,&raw,slot,false)else{continue;};if !entity.is_string(){continue;}
  // A nominal's text is a context selector, not evidence that the old
  // predicate or referent is true. Actual antecedent proofs are checked by
  // the common reference resolver after this source-only projection.
  rows.push(json!({"entity":entity,"actualOriginalNominal":raw,"actualOriginalSpan":span,"actualOriginalRole":head["relation"],"actualOriginalHead":head,"actualSourceTokens":ids,"actualNotAnswerSelected":true}));
 }
 if let Some(language)=inventory["language"].as_str().filter(|v|control_language_structure::multilingual_pack::loaded(v)){
  if let Ok(Some(pack))=control_language_structure::multilingual_pack::get(language,s.meaning_memory_grant){if pack.surface["revision"]==inventory["revision"]{return super::referent_context::role_context::qualify(s,&pack.model,nodes,target,text,&json!(rows),s.meaning_memory_grant,cancel);}}
 }
 // An unlocalized cross-clause nominal is not a current role anchor.
 Value::Null
}
pub(super) fn term(s:&Interaction,nodes:&[Value],id:u64,text:&str,excluded:&BTreeSet<u64>,ask:bool,slot:usize,inventory:&Value)->Option<(Value,Value,BTreeSet<u64>,Value)>{term_mode(s,nodes,id,text,excluded,ask,slot,inventory,false,None)}
pub(super) fn term_cancelable(s:&Interaction,nodes:&[Value],id:u64,text:&str,excluded:&BTreeSet<u64>,ask:bool,slot:usize,inventory:&Value,c:&AtomicBool)->Option<(Value,Value,BTreeSet<u64>,Value)>{term_mode(s,nodes,id,text,excluded,ask,slot,inventory,false,Some(c))}
fn term_mode(s:&Interaction,nodes:&[Value],id:u64,text:&str,excluded:&BTreeSet<u64>,ask:bool,slot:usize,inventory:&Value,preserve:bool,cancel:Option<&AtomicBool>)->Option<(Value,Value,BTreeSet<u64>,Value)>{
 let node=nodes.iter().find(|r|r["id"].as_u64()==Some(id))?;let (raw,span,ids)=phrase(nodes,id,text,excluded)?;if nodes.iter().any(|n|n["id"].as_u64().is_some_and(|i|ids.contains(&i))&&quantified_operator(n)){return None;}
 if ask&&typed_descriptor(nodes,id,text,excluded,slot,inventory).is_some(){return Some((json!({"var":"answer"}),span,ids,Value::Null));}
 let tag=node["tag"].as_str().unwrap_or("");let word=raw.to_lowercase();
 let interrogative=ask&&raw.split_whitespace().count()==1&&matches!(node["partOfSpeech"].as_str(),Some("PRON"|"DET"|"ADV"))&&
  (tag.contains("PronType=Int")||tag.contains("PronType=Rel")||inventory["interrogativeForms"].get(&word).is_some());
 if !interrogative&&node["partOfSpeech"]!="PRON"&&inventory["pronounProfiles"].get(&word).is_some_and(|v|v.as_object().is_some_and(|m|m.keys().any(|k|k.starts_with("1:")||k.starts_with("2:")||k.starts_with("3:"))))&&!s.knowledge.bases.iter().any(|f|f.atom.arguments.iter().any(|v|v.as_str()==Some(word.as_str()))){return None;}
 let (value,reference)=if interrogative{(json!({"var":"answer"}),Value::Null)}else if let Some(resolved)=multilingual_references::resolve_in_source_scoped_cancelable(s,node,inventory,slot,text,&if node["partOfSpeech"]=="PRON"{current_role_anchors(s,nodes,id,text,inventory,cancel)}else{Value::Null},cancel).or_else(||multilingual_references::resolve_nominal(s,nodes,node,inventory,slot,text,&raw,&span,&ids,cancel,preserve)){match resolved{Ok((entity,row))if preserve&&row["participantDeixis"]!=true=>{let name=entity.as_str()?;let gap=json!({"kind":"foreign-reference-ambiguity","mention":row["actualSourceOccurrenceIdentity"],"slot":slot,"options":[name],"sourceWitnesses":{(name):row},"sourceMorphology":row["sourceMorphology"],"actualRequestedSourceNumbers":row["actualRequestedSourceNumbers"],"actualRequestedSourceGender":row["actualRequestedSourceGender"],"originalMentionSpan":span,"originalMention":raw,"actualUnresolvedForeignReference":true,"actualSourceLocalAntecedentSearchRequired":true,"actualSourceNominalDescription":row["actualSourceNominalDescription"],"actualAutomaticReferenceRequiresCompleteDescriptionProof":row["actualNativeClassDescriptionReference"]==true});(json!({"var":format!("unresolved_reference_{slot}")}),gap)},Ok(v)=>v,Err(mut gap)if preserve&&gap["kind"]=="foreign-reference-ambiguity"&&gap["sourceWitnesses"].is_object()=>{gap["originalMention"]=json!(raw);gap["actualUnresolvedForeignReference"]=json!(true);gap["actualSourceLocalAntecedentSearchRequired"]=json!(true);(json!({"var":format!("unresolved_reference_{slot}")}),gap)},Err(_)=>return None}}else{(open_frame_term(s,&raw,slot,ask).ok()?,Value::Null)};
 Some((value,span,ids,reference))
}
fn derive(s:&Interaction,text:&str,language:&str,pack:&control_language_structure::multilingual_pack::Pack,graph:&Value,rank:usize,cancel:&AtomicBool)->Vec<Value>{derive_force_mode(s,text,language,pack,graph,rank,text.trim_end().ends_with('?'),false,Some(cancel))}
pub(super) fn source_participant(s:&Interaction,text:&str,nodes:&[Value],head:u64,span:&Value,value:&Value,role:&str,inventory:&Value)->Value{let shift=super::exact_source_slice_offset(s,text);let span=span[0].as_u64().zip(span[1].as_u64()).zip(shift).map(|((a,b),i)|json!([a.saturating_add(i),b.saturating_add(i)])).unwrap_or_default();let token=nodes.iter().find(|r|r["id"].as_u64()==Some(head));json!({"entity":value,"role":role,"originalSourceSpan":span,"sourceHeadTag":token.map(|r|r["tag"].clone()),"sourceHeadSurface":token.map(|r|r["surface"].clone()),"actualSourceMorphologicalFeatures":token.and_then(|r|multilingual_references::original_token_morphology(s,r,inventory)),"sourcePossessiveMarkers":[],"originalCanonicalSemanticRole":true,"grammaticalRoleNotWorldFact":true})}
fn passive_projection(s:&Interaction,text:&str,language:&str,pack:&control_language_structure::multilingual_pack::Pack,graph:&Value,rank:usize,ask:bool,preserve:bool,cancel:Option<&AtomicBool>)->Option<Vec<Value>>{
 let shape=control_language_structure::role_normalization::present_passive(&pack.model,graph,text)?;let nodes=graph["tokens"].as_array()?;let root=nodes.iter().find(|n|n["id"].as_u64()==Some(shape.head))?;if nodes.iter().any(control_language_structure::role_normalization::explicitly_quantified){return Some(vec![]);}let excluded=BTreeSet::from([shape.case]);let (a,ap,aa,ar)=term_mode(s,nodes,shape.agent,text,&excluded,ask,0,&pack.surface,preserve,cancel)?;let (b,bp,bb,br)=term_mode(s,nodes,shape.patient,text,&excluded,ask,1,&pack.surface,preserve,cancel)?;if !preserve&&a.is_object()&&b.is_object(){return Some(vec![]);}let mut covered=shape.operators.clone();covered.extend(aa);covered.extend(bb);if nodes.iter().any(|n|n["id"].as_u64().is_none_or(|i|!covered.contains(&i))){return Some(vec![]);}
 let surface=root["surface"].as_str()?.to_lowercase();let space=pack.model.semantic.as_ref()?;let mut result=vec![];for lemma in space.lemmas(&surface){let transitive=pack.surface["rootTransitivePredicates"][&lemma].as_u64().unwrap_or(0);if transitive==0{continue;}let atom=Atom{predicate:format!("{language}:{lemma}"),arguments:vec![a.clone(),b.clone()],negative:shape.negative};if atom.validate(!ask&&!preserve).is_err(){continue;}
  let typed=if ask{[typed_descriptor(nodes,shape.agent,text,&excluded,0,&pack.surface),typed_descriptor(nodes,shape.patient,text,&excluded,1,&pack.surface)].into_iter().flatten().collect::<Vec<_>>()}else{vec![]};let evidence=json!({"language":language,"nativeModelRevision":pack.model.revision,"sourceFitSha256":pack.surface["fitSha256"],"surfaceInventoryRevision":pack.surface["revision"],"sourceObservedForm":surface,"sourceLemma":lemma,"sourceAttestedCount":transitive,"actualOriginalParticipleToLemma":space.forms.get(&surface),"actualIndependentTransitiveRoleObservations":transitive,"sourceRoleOrder":pack.surface["dominantRoleOrder"],"sourcePredicateSpan":root["byteSpan"],"sourceSubjectSpan":ap,"sourceObjectSpan":bp,"sourceTokensCovered":covered,"negativeMarkers":shape.evidence["actualNegativeScopeTokens"],"case":Value::Null,"structureRank":rank,"sourceCanonicalRoleAlternation":shape.evidence,"competingPredictedMorphology":true,"completeSourceCoverage":true,"generalLanguageQualified":false,"externalModel":false});
  let mut meaning=json!({"act":if ask{"query"}else{"assert"},"atoms":[atom],"composition":SCHEMA,"foreignRoleShape":evidence,"sourceCanonicalRoleAlternation":shape.evidence,"sourceRoleParticipants":[source_participant(s,text,nodes,shape.agent,&ap,&a,"subject",&pack.surface),source_participant(s,text,nodes,shape.patient,&bp,&b,"object",&pack.surface)],"multilingualDiscourseReferences":([ar.clone(),br.clone()].into_iter().filter(|v|!v.is_null()).collect::<Vec<_>>())});if !typed.is_empty(){meaning["sourceTypedAnswerConstraints"]=json!(typed);}result.push(joint_source_row(meaning,evidence,preserve));
 }Some(result)
}
pub(super) fn derive_force(s:&Interaction,text:&str,language:&str,pack:&control_language_structure::multilingual_pack::Pack,graph:&Value,rank:usize,ask:bool)->Vec<Value>{
 derive_force_mode(s,text,language,pack,graph,rank,ask,false,None)
}
fn derive_force_mode(s:&Interaction,text:&str,language:&str,pack:&control_language_structure::multilingual_pack::Pack,graph:&Value,rank:usize,ask:bool,preserve:bool,cancel:Option<&AtomicBool>)->Vec<Value>{
 if event_frame::explicit_nonpresent(pack,graph){return vec![];}
 if let Some(rows)=passive_projection(s,text,language,pack,graph,rank,ask,preserve,cancel){return rows;}
 let Some(nodes)=graph["tokens"].as_array()else{return vec![];};let Some(root)=nodes.iter().find(|n|n["head"]==0&&n["partOfSpeech"]=="VERB")else{return vec![];};
 let Some(rid)=root["id"].as_u64()else{return vec![];};
 let tag=root["tag"].as_str().unwrap_or("");let competing_morphology=tag.contains("Mood=Imp")||tag.contains("VerbForm=Ger")||tag.contains("VerbForm=Part");
 let mut covered=BTreeSet::from([rid]);let mut left=None;let mut right=None;let mut oblique=None;let mut neg_markers=vec![];
 for n in nodes.iter().filter(|n|n["head"].as_u64()==Some(rid)){
  let Some(id)=n["id"].as_u64()else{return vec![];};let word=n["surface"].as_str().unwrap_or("").to_lowercase();
  match n["relation"].as_str().unwrap_or(""){
   "nsubj" if left.is_none()=>left=Some(id),"obj" if right.is_none()=>right=Some(id),"obl"|"obl:arg" if oblique.is_none()=>oblique=Some(id),
   "advmod"|"neg" if n["tag"].as_str().is_some_and(|v|v.contains("Polarity=Neg"))||pack.surface["negativeForms"].get(&word).is_some()=>{neg_markers.push(word);covered.insert(id);},
   "punct"=>{covered.insert(id);},_=>return vec![],
  }
 }
 // The ordinary French negative construction has a pas marker, optionally
 // the corpus-attested preverbal ne/n'. Do not flatten negative restriction
 // ne ... que or an unknown negative construction into Boolean denial.
 let negative=if neg_markers.is_empty(){false}else if language=="fr"&&neg_markers.iter().any(|w|w=="pas")&&neg_markers.iter().all(|w|matches!(w.as_str(),"pas"|"ne"|"n'")){true}else if language=="de"&&neg_markers.len()==1&&nodes.iter().any(|n|n["head"].as_u64()==Some(rid)&&n["relation"]=="advmod"&&n["tag"].as_str().is_some_and(|t|t.contains("Polarity=Neg"))&&pack.surface["negativeForms"].get(&neg_markers[0]).is_some()){true}else{return vec![];};
 let Some(l)=left else{return vec![];};let mut excluded=BTreeSet::new();let (r,case)=match(right,oblique){
  (Some(r),None)=>(r,None),
  (None,Some(r))=>{
   let rows=nodes.iter().filter(|n|n["head"].as_u64()==Some(r)&&n["relation"]=="case"&&n["partOfSpeech"]=="ADP").collect::<Vec<_>>();
   let [case]=rows.as_slice()else{return vec![];};let Some(id)=case["id"].as_u64()else{return vec![];};excluded.insert(id);covered.insert(id);
   let word=case["surface"].as_str().unwrap_or("").to_lowercase();if pack.surface["caseForms"].get(&word).is_none(){return vec![];}(r,Some(word))
  },_=>return vec![],
 };
 let (Some((a,ap,aa,ar)),Some((b,bp,bb,br)))=(term_mode(s,nodes,l,text,&excluded,ask,0,&pack.surface,preserve,cancel),term_mode(s,nodes,r,text,&excluded,ask,1,&pack.surface,preserve,cancel))else{return vec![];};
 covered.extend(aa);covered.extend(bb);
 if nodes.iter().any(|n|n["id"].as_u64().is_none_or(|id|!covered.contains(&id)))||!preserve&&a.is_object()&&b.is_object(){return vec![];}
 let typed=if ask{[typed_descriptor(nodes,l,text,&excluded,0,&pack.surface),typed_descriptor(nodes,r,text,&excluded,1,&pack.surface)].into_iter().flatten().collect::<Vec<_>>()}else{vec![]};
 let surface=root["surface"].as_str().unwrap_or("").to_lowercase();let mut out=vec![];
 let finite=finite_profiles(pack,&surface);
 for (lemma,profiles) in finite{if profiles.is_empty(){continue;}
  let count=profiles.iter().map(|r|r["observations"].as_u64().unwrap_or(0)).sum::<u64>();
  let pred=if let Some(case)=&case{format!("{language}:preposition:{lemma}:{case}")}else{format!("{language}:{lemma}")};
  let atom=Atom{predicate:pred,arguments:vec![a.clone(),b.clone()],negative};if atom.validate(!ask&&!preserve).is_err(){continue;}
  let evidence=json!({"language":language,"nativeModelRevision":pack.model.revision,"sourceFitSha256":pack.surface["fitSha256"],"surfaceInventoryRevision":pack.surface["revision"],"sourceObservedForm":surface,"sourceLemma":lemma,"formProfiles":profiles,"sourceAttestedCount":count,"sourceFiniteMorphologyTransfer":profiles.iter().filter_map(|r|r.get("sourceMorphologicalTransfer")).cloned().collect::<Vec<_>>(),"competingPredictedMorphology":competing_morphology,"sourceRoleOrder":pack.surface["dominantRoleOrder"],"sourcePredicateSpan":root["byteSpan"],"actualOriginalPredicateDependencyContext":control_language_structure::parallel_role_acquisition::current_structural_context(nodes,rid),"case":case,"negativeMarkers":neg_markers,"sourceSubjectSpan":ap,"sourceObjectSpan":bp,"sourceTokensCovered":covered,"structureRank":rank,"completeSourceCoverage":true,"generalLanguageQualified":false,"externalModel":false});
  let mut meaning=json!({"act":if ask{"query"}else{"assert"},"atoms":[atom],"composition":SCHEMA,"foreignRoleShape":evidence,"sourceRoleParticipants":[source_participant(s,text,nodes,l,&ap,&a,"subject",&pack.surface),source_participant(s,text,nodes,r,&bp,&b,"object",&pack.surface)],"multilingualDiscourseReferences":([ar.clone(),br.clone()].into_iter().filter(|v|!v.is_null()).collect::<Vec<_>>())});if !typed.is_empty(){meaning["sourceTypedAnswerConstraints"]=json!(typed);}out.push(joint_source_row(meaning,evidence,preserve));
 }
 // The original owner can introduce a genuinely unfamiliar lexical
 // predicate. Reuse its exact native source sense only when the current
 // independent grammar establishes the complete finite two-role shape.
 if out.is_empty()&&case.is_none()&&tag.contains("VerbForm=Fin")&&!competing_morphology{if let Some(c)=cancel{
  let memory=s.meaning_memory_grant;let mut candidates=super::source_lexeme_context::verb_candidates(s,&pack.model,&surface,memory,c).unwrap_or_default();if candidates.is_empty()&&!ask&&text==s.text&&a.is_string()&&b.is_string(){if let Ok(Some(row))=super::source_lexeme_context::propose_opaque(s,&pack.model,&surface,root,2,memory,c){candidates.push(row);}}for candidate in candidates{
   let owner=&candidate["ownerLexicalSource"];let defined=owner["explicitDefinition"]==true&&owner["actualSourceDefinitionProgram"]["arity"]==2;let opaque=owner["opaqueSourceRelationOnly"]==true&&owner["actualSourceRoleArity"]==2&&(owner["actualAdmittedOriginalOwnerRelationUsage"]==true||!ask&&owner["originalSource"]==s.source);if !defined&&!opaque{continue;}
   let Some(lemma)=owner["lexicalLabel"].as_str()else{continue;};let Some(predicate)=candidate["lemma"].as_str()else{continue;};
   let atom=Atom{predicate:predicate.into(),arguments:vec![a.clone(),b.clone()],negative};if atom.validate(!ask&&!preserve).is_err(){continue;}
   let evidence=json!({"language":language,"nativeModelRevision":pack.model.revision,"sourceFitSha256":pack.surface["fitSha256"],"surfaceInventoryRevision":pack.surface["revision"],"sourceObservedForm":surface,"sourceLemma":lemma,"sourceAttestedCount":0,"actualOwnerLexicalRoleEvidence":candidate,"actualOriginalOwnerFiniteRoleDefinition":if defined{owner.clone()}else{Value::Null},"actualOriginalOwnerOpaqueRoleUsage":if opaque{owner.clone()}else{Value::Null},"actualCurrentFiniteGrammarTag":tag,"competingPredictedMorphology":false,"sourcePredicateSpan":root["byteSpan"],"actualOriginalPredicateDependencyContext":control_language_structure::parallel_role_acquisition::current_structural_context(nodes,rid),"case":case,"negativeMarkers":neg_markers,"sourceSubjectSpan":ap,"sourceObjectSpan":bp,"sourceTokensCovered":covered,"structureRank":rank,"completeSourceCoverage":true,"generalLanguageQualified":false,"externalModel":false});
   let mut meaning=json!({"act":if ask{"query"}else{"assert"},"atoms":[atom],"composition":SCHEMA,"foreignRoleShape":evidence,"sourceOwnerLexicalEvidence":owner,"sourceRoleParticipants":[source_participant(s,text,nodes,l,&ap,&a,"subject",&pack.surface),source_participant(s,text,nodes,r,&bp,&b,"object",&pack.surface)],"multilingualDiscourseReferences":([ar.clone(),br.clone()].into_iter().filter(|v|!v.is_null()).collect::<Vec<_>>())});if !typed.is_empty(){meaning["sourceTypedAnswerConstraints"]=json!(typed);}out.push(joint_source_row(meaning,evidence,preserve));
  }
 }}
 // The additional numerical branch remains a proposed original native
 // parse: retain its precise source/context provenance with every complete
 // meaning it actually generated, including multilingual factorized rows.
 if graph["actualQualifiedRoleSearchEvidence"].is_object(){for row in &mut out{row["meaning"]["actualNativeRoleConditionedGrammarProposal"]=graph["actualQualifiedRoleSearchEvidence"].clone();row["sourceEvidence"]["actualNativeRoleConditionedGrammarProposal"]=graph["actualQualifiedRoleSearchEvidence"].clone();}}
 out
}
fn joint_source_row(mut meaning:Value,evidence:Value,preserve:bool)->Value{
 if !preserve{return json!({"meaning":meaning,"sourceEvidence":evidence});}
 let mut gaps=vec![];let mut references=vec![];
 for r in meaning["multilingualDiscourseReferences"].as_array().into_iter().flatten(){if r["actualUnresolvedForeignReference"]==true{let mut gap=r.clone();gap["sourceWitnesses"]=json!(r["sourceWitnesses"].as_object().into_iter().flatten().map(|(k,v)|(k.clone(),v.clone())).collect::<BTreeMap<_,_>>());gaps.push(gap);}else{references.push(r.clone());}}
 meaning["multilingualDiscourseReferences"]=json!(references);
 json!({"meaning":meaning,"sourceEvidence":evidence,"completeSourceCoverage":evidence["completeSourceCoverage"],"sourceRoles":{"subjectSpan":evidence["sourceSubjectSpan"],"objectSpan":evidence["sourceObjectSpan"],"predicateSpan":evidence["sourcePredicateSpan"],"originalPredicate":evidence["sourceObservedForm"]},"sourceTokensCovered":evidence["sourceTokensCovered"],"lexicalEvidence":{"sourceAttestedVerb":evidence["sourceAttestedCount"].as_u64().unwrap_or(0)>0||evidence["actualOwnerLexicalRoleEvidence"].is_object(),"lemma":evidence["sourceLemma"],"actualOriginalMultilingualSourceWitness":evidence},"unresolvedReferences":gaps})
}
pub(super) fn factorized_source_rows(s:&Interaction,pack:&control_language_structure::multilingual_pack::Pack,graph:&Value,rank:usize,ask:bool,cancel:&AtomicBool)->Vec<Value>{
 let mut rows=derive_force_mode(s,&s.text,&pack.model.language,pack,graph,rank,ask,true,Some(cancel)).into_iter().filter(|r|!r["meaning"]["sourceTypedAnswerConstraints"].is_array()).collect::<Vec<_>>();
 // Copular class/property clauses are independent original proposition
 // factors too. Retain their true lexical category, so a later descriptive
 // reference can use the earlier exact source membership assertion.
 if graph["tokens"].as_array().is_some_and(|v|v.iter().any(|r|r["head"]==0&&matches!(r["partOfSpeech"].as_str(),Some("NOUN"|"ADJ")))){
  let mut bank=control_language_structure::interlingual_bank::Bank::new(s.meaning_memory_grant/2);
  if let Ok(classes)=interlingual_class::derive_text(s,&s.text,&pack.model.language,pack,graph,&mut bank,cancel){
   for row in classes{let mut meaning=row["meaning"].clone();meaning["act"]=json!(if ask{"query"}else{"assert"});if graph["actualQualifiedRoleSearchEvidence"].is_object(){meaning["actualNativeRoleConditionedGrammarProposal"]=graph["actualQualifiedRoleSearchEvidence"].clone();}let e=&meaning["originalForeignClassEvidence"];
    let lexical=json!({"sourceAttestedVerb":false,"actualSourceAttestedCopularClass":true,"lemma":e["classLemma"],"sourceLexicalPart":e["sourceLexicalPart"],"actualOriginalClassSemanticEvidence":e});
    let roles=json!({"subjectSpan":e["sourceSubjectSpan"],"predicateSpan":e["sourceCopulaSpan"],"objectSpan":e["sourceNominalSpan"],"originalPredicate":"be"});
    let covered=graph["tokens"].as_array().into_iter().flatten().filter_map(|n|n["id"].as_u64()).collect::<Vec<_>>();
    rows.push(json!({"meaning":meaning,"sourceEvidence":row["sourceDependencyWitness"],"completeSourceCoverage":true,"sourceRoles":roles,"sourceTokensCovered":covered,"lexicalEvidence":lexical,"unresolvedReferences":[]}));
   }
  }
 }
 rows
}
/// A second independently acquired construction resolves a raw interrogative
/// whose case/role is uniquely attested but whose dependency lattice mislabels
/// the remaining nominal. It is query-only, with exact finite lexical and
/// root transitivity evidence; no ambiguous source fact is asserted.
fn finite_profiles(pack:&control_language_structure::multilingual_pack::Pack,surface:&str)->BTreeMap<String,Vec<Value>>{let mut result=BTreeMap::<String,Vec<Value>>::new();for row in control_language_structure::multilingual_surface::finite_present_candidates(&pack.surface,surface,pack.finite_source_lemmas.get(surface)){if let Some(lemma)=row["lemma"].as_str(){result.entry(lemma.into()).or_default().push(row["profile"].clone());}}result}
pub(super) fn verified_finite_shape(shape:&Value,memory:u64)->Result<bool,String>{let (Some(language),Some(surface),Some(lemma))=(shape["language"].as_str(),shape["sourceObservedForm"].as_str(),shape["sourceLemma"].as_str())else{return Ok(false);};let pack=match control_language_structure::multilingual_pack::get(language,memory){Ok(Some(v))=>v,Ok(None)=>return Ok(false),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};if shape["surfaceInventoryRevision"]!=pack.surface["revision"]||shape["sourceFitSha256"]!=pack.surface["fitSha256"]{return Ok(false);}let candidates=finite_profiles(pack,surface);let Some(rows)=candidates.get(lemma)else{return Ok(false);};let stated=shape["formProfiles"].as_array().cloned().unwrap_or_default();Ok(!stated.is_empty()&&stated.iter().all(|row|rows.contains(row)))}
fn nominal_surface(nodes:&[&Value],text:&str,pack:&control_language_structure::multilingual_pack::Pack)->Option<(String,Value)>{let mut nodes=nodes.to_vec();nodes.sort_by_key(|n|n["byteSpan"][0].as_u64());let mut nominal=false;for n in &nodes{let pos=n["partOfSpeech"].as_str()?;let word=n["surface"].as_str()?.to_lowercase();if matches!(pos,"NOUN"|"PROPN"|"PRON"){nominal=true;}else if !matches!(pos,"DET"|"ADJ"|"NUM"|"ADP")&&!pack.surface["caseForms"].get(&word).is_some(){return None;}}if !nominal{return None;}for pair in nodes.windows(2){let a=pair[0]["byteSpan"][1].as_u64()?as usize;let b=pair[1]["byteSpan"][0].as_u64()?as usize;if a>b||!text.get(a..b)?.chars().all(char::is_whitespace){return None;}}let a=nodes.first()?["byteSpan"][0].as_u64()?as usize;let b=nodes.last()?["byteSpan"][1].as_u64()?as usize;Some((text.get(a..b)?.into(),json!([a,b])))}
fn interrogative_role_projection(s:&Interaction,text:&str,language:&str,pack:&control_language_structure::multilingual_pack::Pack,graphs:&[&Value])->Vec<Value>{
 if !text.trim_end().ends_with('?'){return vec![];}let mut out=vec![];
 for (rank,graph) in graphs.iter().enumerate(){let Some(nodes)=graph["tokens"].as_array()else{continue;};let semantic=nodes.iter().filter(|n|n["partOfSpeech"]!="PUNCT"&&!n["surface"].as_str().is_some_and(|x|x.chars().all(|c|matches!(c,'?'|'!'|'.'|','|'？')))).collect::<Vec<_>>();if semantic.len()<3||semantic.len()>16{continue;}
  let whs=semantic.iter().filter_map(|n|{let form=n["surface"].as_str()?.to_lowercase();let rows=pack.surface["interrogativeRoleProfiles"][&form].as_array()?.clone();(!rows.is_empty()).then_some((*n,rows))}).collect::<Vec<_>>();let [(wh,profiles)]=whs.as_slice()else{continue;};let Some(wh_id)=wh["id"].as_u64()else{continue;};let roles=profiles.iter().filter_map(|r|r["role"].as_str()).collect::<BTreeSet<_>>();if roles.len()!=1{continue;}let role=*roles.first().unwrap_or(&"");if !matches!(role,"nsubj"|"obj")||profiles.iter().map(|r|r["observations"].as_u64().unwrap_or(0)).sum::<u64>()<2{continue;}
  let finite=semantic.iter().filter(|n|n["id"].as_u64()!=Some(wh_id)).filter_map(|n|{let surface=n["surface"].as_str()?.to_lowercase();let rows=finite_profiles(pack,&surface);(!rows.is_empty()).then_some((*n,surface,rows))}).collect::<Vec<_>>();let [(verb,surface,finite)]=finite.as_slice()else{continue;};let Some(verb_id)=verb["id"].as_u64()else{continue;};let remaining=semantic.iter().filter(|n|!matches!(n["id"].as_u64(),Some(i)if i==wh_id||i==verb_id)).copied().collect::<Vec<_>>();let Some((raw,span))=nominal_surface(&remaining,text,pack)else{continue;};let slot=if role=="nsubj"{1}else{0};let (term,reference)=if remaining.len()==1{if let Some(r)=multilingual_references::resolve_in_source(s,remaining[0],&pack.surface,slot,text){let Ok((v,r))=r else{continue;};(v,r)}else{let Ok(v)=open_frame_term(s,&raw,slot,false)else{continue;};(v,Value::Null)}}else{let Ok(v)=open_frame_term(s,&raw,slot,false)else{continue;};(v,Value::Null)};if !term.is_string(){continue;}
  let mut order=[(wh["byteSpan"][0].as_u64().unwrap_or(0),if role=="nsubj"{"subject"}else{"object"}),(verb["byteSpan"][0].as_u64().unwrap_or(0),"predicate"),(span[0].as_u64().unwrap_or(0),if role=="nsubj"{"object"}else{"subject"})];order.sort_by_key(|x|x.0);let ordering=order.iter().map(|x|x.1).collect::<Vec<_>>().join(" ");let order_count=pack.surface["roleOrderCounts"][&ordering].as_u64().unwrap_or(0);if order_count<2{continue;}
  for (lemma,forms) in finite{let transitive=pack.surface["rootTransitivePredicates"][lemma].as_u64().unwrap_or(0);let variable=json!({"var":"answer"});let (a,b,ap,bp)=if role=="nsubj"{(variable,term.clone(),wh["byteSpan"].clone(),span.clone())}else{(term.clone(),variable,span.clone(),wh["byteSpan"].clone())};let atom=Atom{predicate:format!("{language}:{lemma}"),arguments:vec![a,b],negative:false};if atom.validate(false).is_err(){continue;}let count=forms.iter().map(|r|r["observations"].as_u64().unwrap_or(0)).sum::<u64>();let evidence=json!({"language":language,"nativeModelRevision":pack.model.revision,"sourceFitSha256":pack.surface["fitSha256"],"surfaceInventoryRevision":pack.surface["revision"],"sourceObservedForm":surface,"sourceLemma":lemma,"sourceAttestedCount":count,"sourceFiniteMorphologyTransfer":forms.iter().filter_map(|r|r.get("sourceMorphologicalTransfer")).cloned().collect::<Vec<_>>(),"sourceTransitiveRootObservations":transitive,"sourceInterrogativeRoleCaseProfiles":profiles,"formProfiles":forms,"sourceRoleOrder":pack.surface["dominantRoleOrder"],"actualSourceOrder":ordering,"sourceObservedOrderCount":order_count,"sourcePredicateSpan":verb["byteSpan"],"sourceSubjectSpan":ap,"sourceObjectSpan":bp,"structureRank":rank,"sourceCaseRoleProjection":true,"completeSourceCoverage":true,"queryOnly":true,"verbSpecificTransitiveShapeNotAssumed":transitive==0,"generalLanguageQualified":false,"externalModel":false});out.push(json!({"meaning":{"act":"query","atoms":[atom],"composition":SCHEMA,"foreignRoleShape":evidence,"multilingualDiscourseReferences":([reference.clone()].into_iter().filter(|v|!v.is_null()).collect::<Vec<_>>())},"sourceEvidence":evidence}));}
 }
 out
}

fn source_additive_readings(s:&Interaction,text:&str,language:&str,pack:&control_language_structure::multilingual_pack::Pack,graphs:&[&Value],memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(vec![]);}
 let mut lex=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let mut additive=BTreeSet::new();for lemma in ["also","too","as well"]{additive.extend(lex.original_candidates(lemma,"r",cancel)?.into_keys());}
 let mut out=vec![];
 for(rank,g)in graphs.iter().enumerate(){let Some(nodes)=g["tokens"].as_array()else{continue;};let Some(root)=nodes.iter().find(|n|n["head"]==0&&n["partOfSpeech"]=="VERB").and_then(|n|n["id"].as_u64())else{continue;};
  let mut skip=BTreeSet::new();let mut markers=vec![];
  for n in nodes.iter().filter(|n|n["head"]==root&&n["relation"]=="advmod"&&n["partOfSpeech"]=="ADV"){
   let Some(id)=n["id"].as_u64()else{continue;};if nodes.iter().any(|v|v["head"]==id){continue;}
   let marker=n["surface"].as_str().unwrap_or("").to_lowercase();let senses=inter.english_senses(language,&marker,Some("ADV"),cancel)?;let witnesses=senses.into_iter().filter(|r|r["englishSourceSynset"].as_str().is_some_and(|v|additive.contains(v))).collect::<Vec<_>>();
   if witnesses.is_empty(){continue;}skip.insert(id);markers.push(json!({"sourceMarkerSpan":n["byteSpan"],"originalText":marker,"originalAdditiveSynsetWitnesses":witnesses,"additiveAlternativePresuppositionNotAsserted":true}));
  }
  if skip.is_empty(){continue;}let mut projected=(*g).clone();projected["tokens"]=json!(nodes.iter().filter(|n|!n["id"].as_u64().is_some_and(|v|skip.contains(&v))).collect::<Vec<_>>());
  for mut r in derive(s,text,language,pack,&projected,rank,cancel){let mut source=r["sourceEvidence"].clone();let mut covered=source["sourceTokensCovered"].as_array().cloned().unwrap_or_default();covered.extend(skip.iter().map(|v|json!(v)));source["sourceTokensCovered"]=json!(covered);source["additiveScopeMarkers"]=json!(markers);source["sourceAdditiveFocusAmbiguous"]=json!(true);r["sourceEvidence"]=source.clone();r["meaning"]["foreignRoleShape"]=source;r["meaning"]["sourceAdditiveScope"]=json!({"actualSourceMarkers":markers,"assertedPropositionPreserved":true,"otherAlternativesNotInferred":true});out.push(r);}
 }
 Ok(out)
}
pub(super) fn read(s:&Interaction,text:&str,language:&str,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{read_mode(s,text,language,grant,cancel,false)}
fn relative_source_rows(s:&Interaction,text:&str,pack:&control_language_structure::multilingual_pack::Pack,graph:&Value,lattice:&Value,grant:&Value,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if text!=s.text||!text.trim_end().ends_with(['?','？']){return Ok(None);}
 let graphs=std::iter::once(graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).collect::<Vec<_>>();if !graphs.iter().any(|g|g["tokens"].as_array().is_some_and(|v|v.iter().any(|n|n["relation"]=="acl:relcl"))){return Ok(None);}let mut local=grant.clone();local["memoryBytes"]=json!(memory);
 let meanings=super::scoped_predication::relative_query::meanings(s,&pack.model,Some(pack),&graphs,&local,cancel)?;
 if meanings.is_empty(){return Ok(None);}let rows=meanings.into_iter().map(|meaning|{let proof=meaning["actualNativeRelativeClauseProgram"]["actualOriginalFiniteRoleProofs"].as_array().and_then(|v|v.last()).cloned().unwrap_or_default();json!({"meaning":meaning,"sourceEvidence":{"sourceLemma":proof["actualSourceLemma"],"sourcePredicateSpan":proof["actualOriginalFinitePredicate"]["byteSpan"],"completeSourceCoverage":true,"actualNativeRelativePredicateSource":proof}})}).collect::<Vec<_>>();let mut first=rows[0].clone();first["actualIndependentTypedForeignReadings"]=json!(rows);Ok(Some(first))
}
fn read_mode(s:&Interaction,text:&str,language:&str,grant:&Value,cancel:&AtomicBool,events:bool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let newly_loaded=!control_language_structure::multilingual_pack::loaded(language);let pack=match control_language_structure::multilingual_pack::get(language,memory){Ok(Some(p))=>p,Ok(None)=>return Ok(None),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let available=if newly_loaded{memory.saturating_sub(pack.manifest["residentBytes"].as_u64().unwrap_or(0))}else{memory};
 let graph=control_language_structure::analyze(&pack.model,text,available,cancel)?;
 if graph["tokens"].as_array().is_some_and(|v|v.iter().any(quantified_operator)){return Ok(None);}
 // Native restrictive clauses query an actual shared antecedent. Reuse
 // an already acquired original lattice across all ordinary routes.
 let mut relative_lattice=None;
 if text==s.text&&graph["tokens"].as_array().is_some_and(|v|v.iter().any(|n|n["relation"]=="acl:relcl"))&&text.trim_end().ends_with(['?','？']){
  let lattice=control_language_structure::joint_structure::analyze_hypotheses(&pack.model,text,6,8,available/4,cancel)?;
  if let Some(row)=relative_source_rows(s,text,pack,&graph,&lattice,grant,available,cancel)?{return Ok(Some(row));}relative_lattice=Some(lattice);
 }
 if events&&event_frame::probe(pack,&graph){
  let lattice=control_language_structure::joint_structure::analyze_hypotheses(&pack.model,text,6,8,available/4,cancel)?;let mut rows=event_frame::read_rows(s,text,pack,&graph,&lattice,grant,cancel)?;
  if !rows.is_empty(){let mut first=rows[0].clone();first["actualIndependentEventReadings"]=json!(rows);return Ok(Some(first));}
  if event_frame::explicit_nonpresent(pack,&graph){return Ok(None);}
 }
 let mut rows=derive(s,text,language,pack,&graph,0,cancel);
 // A complete directly attested ordinary affirmative statement with a
 // decisive source transition margin need not pay for all alternate trees.
 // Questions, corrections, inferred inflections and low-margin roles still
 // use the full ambiguity search.
 if rows.len()==1&&!text.trim_end().ends_with('?')&&!s.evidence.current_qualified_native_role_priors(&s.text)?.iter().any(|r|r["actualCurrentQualifiedNativeRoleProjection"]["sourceLanguage"]==language)&&rows[0]["sourceEvidence"]["sourceAttestedCount"].as_u64().unwrap_or(0)>0&&rows[0]["sourceEvidence"]["negativeMarkers"].as_array().is_some_and(Vec::is_empty)&&rows[0]["sourceEvidence"]["competingPredictedMorphology"]!=true&&graph["tokens"].as_array().is_some_and(|tokens|tokens.iter().filter(|n|matches!(n["relation"].as_str(),Some("root"|"nsubj"|"obj"|"obl"|"obl:arg"))).all(|n|n["decisionMargin"].as_i64().unwrap_or(0)>256)){
  let mut row=rows.pop().unwrap();row["sourceEvidence"]["decisiveDirectSourceStructureFastPath"]=json!(true);row["meaning"]["foreignRoleShape"]=row["sourceEvidence"].clone();return Ok(Some(row));
 }
 let lattice=match relative_lattice{Some(v)=>v,None=>control_language_structure::joint_structure::analyze_hypotheses(&pack.model,text,6,8,available/4,cancel)?};
 if let Some(row)=relative_source_rows(s,text,pack,&graph,&lattice,grant,available,cancel)?{return Ok(Some(row));}
 for (i,p) in lattice["hypotheses"].as_array().into_iter().flatten().enumerate(){rows.extend(derive(s,text,language,pack,&p["graph"],i+1,cancel));}
 if rows.is_empty(){let graphs=std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).collect::<Vec<_>>();rows=interrogative_role_projection(s,text,language,pack,&graphs);if rows.is_empty(){rows=source_additive_readings(s,text,language,pack,&graphs,available,cancel)?;}}
 // An explicitly delimited clause (e.g. a teaching pair's source span) may
 // omit terminal punctuation. The original structural corpora mostly mark
 // sentence boundaries, so an otherwise unparsed clause can be reconsidered
 // with a synthetic terminal context marker. Its token must be punctuation
 // only; every semantic role must remain wholly inside original bytes.
 if rows.is_empty()&&!text.trim_end().ends_with(['.','?','!','。','？','！'])&&text.len()<2048{
  let original_len=text.len();let contextual=format!("{text}.");let boundary_graph=control_language_structure::analyze(&pack.model,&contextual,available,cancel)?;let boundary_lattice=control_language_structure::joint_structure::analyze_hypotheses(&pack.model,&contextual,6,8,available/4,cancel)?;
  for(rank,g)in std::iter::once(&boundary_graph).chain(boundary_lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate(){
   let Some(tokens)=g["tokens"].as_array()else{continue;};let synthetic=tokens.iter().filter(|n|n["byteSpan"][1].as_u64().unwrap_or(u64::MAX)>original_len as u64).collect::<Vec<_>>();let [marker]=synthetic.as_slice()else{continue;};
   if marker["surface"]!="."||marker["partOfSpeech"]!="PUNCT"||marker["relation"]!="punct"||marker["byteSpan"]!=json!([original_len,original_len+1]){continue;}
   for mut row in derive(s,text,language,pack,g,rank,cancel){let mut source=row["sourceEvidence"].clone();if ["sourceSubjectSpan","sourceObjectSpan","sourcePredicateSpan"].iter().any(|key|source[*key][1].as_u64().is_none_or(|b|b>original_len as u64)){continue;}
    if let Some(covered)=source["sourceTokensCovered"].as_array_mut(){covered.retain(|v|v!=&marker["id"]);}
    source["terminalBoundaryContext"]=json!({"syntheticPunctuationOnly":true,"originalSourceByteCount":original_len,"syntheticBoundarySpan":[original_len,original_len+1],"semanticRoleContentFromOriginal":true,"originalTextModified":false});row["sourceEvidence"]=source.clone();row["meaning"]["foreignRoleShape"]=source;rows.push(row);
   }
  }
 }
 // An independently recovered interrogative role is not a literal
 // previously unknown proper name just because another lattice hypothesis
 // mislabels the same surface span. Preserve an actual known namesake as
 // ambiguity, but reject ungrounded literal WH alternatives.
 let mut interrogative_spans=BTreeSet::new();
 for row in &rows{for (slot,key) in ["sourceSubjectSpan","sourceObjectSpan"].iter().enumerate(){if row["meaning"]["atoms"][0]["arguments"][slot]["var"]=="answer"{interrogative_spans.insert(row["sourceEvidence"][*key].to_string());}}}
 rows.retain(|row|["sourceSubjectSpan","sourceObjectSpan"].iter().enumerate().all(|(slot,key)|{
  let arg=&row["meaning"]["atoms"][0]["arguments"][slot];
  if !interrogative_spans.contains(&row["sourceEvidence"][*key].to_string())||arg.is_object(){return true;}
  arg.as_str().is_some_and(|name|s.knowledge.bases.iter().any(|f|f.atom.arguments.iter().any(|v|v.as_str()==Some(name))&&f.valid.contains(s.time)))
 }));
 super::coalesce_original_semantic_readings(&mut rows);
 if rows.len()==1{Ok(rows.pop())}else if rows.len()>1&&rows.iter().all(|r|r["meaning"]["sourceTypedAnswerConstraints"].is_array()){let mut representative=rows[0].clone();representative["actualIndependentTypedForeignReadings"]=json!(rows);Ok(Some(representative))}else if events&&rows.len()>1{Ok(Some(json!({"actualIndependentCompetingForeignMeaningReadings":rows,"actualNoOriginalMeaningSelected":true,"externalEffectsAuthorized":false})))}else{Ok(None)}
}
/// A source-validated independent interrogative arm inherits its question
/// force from the original multilingual coordination, not from punctuation
/// added to a synthetic source. Every candidate still establishes its own
/// original grammatical roles and interrogative binding.
pub(super) fn independent_question_arm(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null(){return Ok(false);}
 let selection=automatic_language::candidates(s,grant)?;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut candidates=BTreeMap::<String,(String,Value)>::new();
 for language in selection.languages.iter().filter(|v|matches!(v.as_str(),"fr"|"de")){
  let pack=match control_language_structure::multilingual_pack::get(language,memory){Ok(Some(v))=>v,Ok(None)=>continue,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};
  let graph=control_language_structure::analyze(&pack.model,&s.text,memory,cancel)?;if graph["tokens"].as_array().is_some_and(|v|v.iter().any(quantified_operator)){continue;}
  let lattice=control_language_structure::joint_structure::analyze_hypotheses(&pack.model,&s.text,6,8,memory/4,cancel)?;
  let graphs=std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).collect::<Vec<_>>();let mut rows=Vec::new();
  for (rank,g) in graphs.iter().enumerate(){rows.extend(derive_force_mode(s,&s.text,language,pack,g,rank,true,false,Some(cancel)));}
  if rows.is_empty(){rows=interrogative_role_projection(s,&s.text,language,pack,&graphs);}
  for mut row in rows{
   let Some(atoms)=row["meaning"]["atoms"].as_array()else{continue;};if atoms.is_empty()||!atoms.iter().any(|a|a["arguments"].as_array().is_some_and(|args|args.iter().any(|v|v["var"]=="answer"))){continue;}
   let witness=role_language_witness(s,&row,&selection,language,grant,cancel)?;let Some(witness)=witness else{continue;};
   row["meaning"]["sourceLanguageIdentification"]=witness;row["meaning"]["independentCoordinatedQuestionArm"]=json!(true);row["meaning"]["actualOriginalQuestionForceInherited"]=json!(true);
   let key=json!([language,row["meaning"]["atoms"],row["meaning"]["sourceTypedAnswerConstraints"]]).to_string();candidates.entry(key).or_insert((language.clone(),row));
  }
 }
 if candidates.is_empty()||automatic_language::english_source_conflict(s,&selection,grant,cancel)?{return Ok(false);}
 let rows=candidates.into_values().collect::<Vec<_>>();let language=&rows[0].0;if rows.iter().any(|(l,_)|l!=language){return Ok(false);}
 if rows.iter().all(|(_,r)|r["meaning"]["sourceTypedAnswerConstraints"].is_array()){let meanings=rows.iter().map(|(_,r)|r["meaning"].clone()).collect::<Vec<_>>();return open_dialogue::typed_source_readings(s,&meanings,language,grant,cancel);}
 let [(_,row)]=rows.as_slice()else{return Ok(false);};s.meaning=row["meaning"].clone();s.interpretations=json!([{"meaning":s.meaning,"originalIndependentMultilingualQuestionArm":row,"actualOriginalQuestionForceInherited":true}]);s.language=language.clone();s.phase="interpret".into();s.blocker=Value::Null;s.pending=None;Ok(true)
}
/// Independent sentence boundaries carry no inferred coordination operator.
/// Each clause is acquired with the same original native structural model.
/// Questions keep separate answer-variable scopes; assertions retain their
/// own atoms and exact byte spans within a shared attributed utterance.
pub(super) fn independent_source_spans(text:&str,memory:u64,cancel:&AtomicBool)->Result<Option<Vec<(usize,usize)>>,String>{
 let model=match control_language_structure::embedded_boundary::model(memory/4){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let rows=control_language_structure::boundary::segments(model,text,cancel)?;
 let mut spans=vec![];let mut end=0;
 for row in rows{let Some((a,b))=row["byteSpan"][0].as_u64().zip(row["byteSpan"][1].as_u64())else{return Err("E_INTEGRITY: original native clause span".into());};let(a,b)=(a as usize,b as usize);
  let raw=text.get(a..b).ok_or("E_INTEGRITY: original native clause bytes")?;if a!=end||row["originalText"]!=raw{return Err("E_INTEGRITY: original native clause identity".into());}end=b;
  if row["kind"]=="sentence-hypothesis"{let trimmed=raw.trim();if !trimmed.is_empty(){let start=a+raw.find(trimmed).unwrap_or_default();spans.push((start,start+trimmed.len()));}}
  else if !raw.trim().is_empty(){return Ok(None);}
 }
 if end!=text.len()||spans.is_empty(){return Ok(None);}Ok(Some(spans))
}
/// Independent complete readings are preserved per actual original
/// occurrence, including repeated text and distinct participant bindings.
pub(super) fn repair_reading(s:&Interaction,text:&str,language:&str,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let Some(spans)=independent_source_spans(text,memory,cancel)?else{return Ok(None);};let mut readings=vec![];
 for(a,b)in spans{if cancel.load(std::sync::atomic::Ordering::Relaxed){return Err("E_CANCELLED: native correction clause reading".into());}let Some(raw)=text.get(a..b)else{return Ok(None);};
  let reading=read(s,raw,language,grant,cancel)?;let mut r=match reading{Some(r)=>r,None=>match super::interlingual_class::repair_reading(s,raw,language,grant,cancel)?{Some(r)=>r,None=>return Ok(None)}};
  if r["meaning"]["act"]!="assert"||r["sourceEvidence"]["completeSourceCoverage"]!=true{return Ok(None);}if r["sourceEvidence"]["language"].is_null(){r["sourceEvidence"]["language"]=json!(language);}readings.push((a,b,r));
 }
 let result=correction_occurrences::bundle(s,text,readings)?;if let Some(row)=&result{if crate::cognition::workspace::serialized_extent(row)?.saturating_mul(8)>memory{return Err("E_RESOURCE: original correction occurrence bundle requires larger memory grant".into());}}Ok(result)
}
pub(super) fn bundle_correction_occurrences(s:&Interaction,text:&str,readings:Vec<(usize,usize,Value)>)->Result<Option<Value>,String>{correction_occurrences::bundle(s,text,readings)}
pub(super) fn correction_antecedent_identity(s:&Interaction,reference:&Value)->Option<String>{correction_occurrences::antecedent_identity(s,reference)}
fn compound_first(s:&mut Interaction,selection:&automatic_language::Selection,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let Some(spans)=independent_source_spans(&s.text,memory,cancel)?else{return Ok(false);};if spans.len()<2{return Ok(false);}
 let mut candidates=vec![];
 for language in selection.languages.iter().filter(|v|matches!(v.as_str(),"fr"|"de")){
  let mut clauses=vec![];let mut acts=BTreeSet::new();
  for &(start,end) in &spans{
   let raw=s.text.get(start..end).unwrap_or_default();
   let Some(row)=read(s,raw,language,grant,cancel)?else{break;};if row["meaning"]["sourceTypedAnswerConstraints"].is_array(){break;}
   let Some(witness)=role_language_witness(s,&row,selection,language,grant,cancel)?else{break;};
   let mut meaning=row["meaning"].clone();meaning["sourceLanguageIdentification"]=witness;
   acts.insert(meaning["act"].as_str().unwrap_or_default().to_owned());
   clauses.push(json!({"startByte":start,"endByte":end,"text":raw,"state":"understood","verifiedSingleMeaning":true,"interpretations":[{"meaning":meaning,"originalForeignStructure":row,"originalUtteranceSource":s.source}]}));
  }
  if clauses.len()==spans.len()&&acts.len()==1{candidates.push((language.clone(),clauses,acts.into_iter().next().unwrap_or_default()));}
 }
 if candidates.len()!=1||automatic_language::english_source_conflict(s,selection,grant,cancel)?{return Ok(false);}
 let(language,clauses,act)=candidates.pop().unwrap();
 let boundaries=spans.windows(2).map(|p|json!({"startByte":p[0].1,"endByte":p[1].0,"text":s.text.get(p[0].1..p[1].0).unwrap_or_default()})).collect::<Vec<_>>();
 let receipt=json!({"schema":"asterion.control.compound-language/1","originalSurfacePreserved":true,"complete":true,"fullyUnderstood":true,"clauses":clauses,"boundaries":boundaries,"originalSourceLanguage":language,"independentClauseScopes":true,"crossClauseVariableBindingAssumed":false});
 s.language=language;
 if act=="query"{
  super::super::compound::begin(s,&json!({"compoundInterpretation":receipt}))?;
 }else if act=="assert"{
  let mut atoms=vec![];let mut participants=vec![];let mut references=vec![];let mut pragmatic=vec![];
  for clause in receipt["clauses"].as_array().into_iter().flatten(){
   let rows=decode::<Vec<Atom>>(&clause["interpretations"][0]["meaning"]["atoms"],"multilingual compound source assertion")?;
   if rows.iter().any(|a|a.validate(true).is_err()){return Ok(false);}atoms.extend(rows);let m=&clause["interpretations"][0]["meaning"];participants.extend(m["sourceRoleParticipants"].as_array().into_iter().flatten().cloned());references.extend(m["multilingualDiscourseReferences"].as_array().into_iter().flatten().cloned());pragmatic.extend(m["sourcePragmaticRoleReferences"].as_array().into_iter().flatten().cloned());
  }
  s.meaning=json!({"act":"assert","atoms":atoms,"composition":SCHEMA,"foreignCompoundStructure":receipt,"sourceRoleParticipants":participants,"multilingualDiscourseReferences":references,"sourcePragmaticRoleReferences":pragmatic,"completeSourceCoverage":true});
  s.interpretations=Value::Array(receipt["clauses"].as_array().into_iter().flatten().flat_map(|r|r["interpretations"].as_array().into_iter().flatten().cloned()).collect());
  s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;
 }else{return Ok(false);}
 experience(s,"language.native-multilingual-composition",1,Some(true),Value::Null);Ok(true)
}
const REFERENCE_PENDING:&str="pendingMultilingualReferenceChoice";
fn reference_pin(v:&Value)->Result<String,String>{let mut v=v.clone();v.as_object_mut().map(|o|o.remove("digest"));digest("control.source-multilingual-reference",&v)}
/// One source occurrence can yield several complete ordinary readings
/// under independently acquired language models. Preserve the alternatives
/// and re-open the selected original reading later rather than silently
/// discarding the other language or using answer availability as meaning.
fn ordinary_language_reading(row:&Value)->bool{
 let m=&row["meaning"];matches!(m["act"].as_str(),Some("assert"|"query"))&&m["atoms"].as_array().is_some_and(|v|!v.is_empty())&&
 ["sourceTypedAnswerConstraint","sourceTypedAnswerConstraints","openEventFrame","actualNativeRelativeClauseProgram","actualSourceCorrectionIntent","crossContextCorrection","supersedesFact","scenarioSource","excludedBinding","purposeExplanation"].iter().all(|k|m[*k].is_null())&&m["relativeConjunction"]!=true&&row["actualIndependentEventReadings"].is_null()&&row["actualIndependentTypedForeignReadings"].is_null()
}
fn reading_roots(meaning:&Value)->BTreeSet<String>{
 let mut roots=super::discourse_history::reference_sources(meaning);roots.extend(multilingual_references::roots(meaning));roots.extend(super::source_lexeme_context::meaning_roots(meaning));
 if let Some(source)=meaning["actualNativeRoleConditionedGrammarProposal"]["sourceRoot"].as_str(){roots.insert(source.into());}roots.extend(meaning["actualNativeRoleConditionedGrammarProposal"]["actualContributingRoleSources"].as_array().into_iter().flatten().filter_map(|r|r["sourceRoot"].as_str()).map(str::to_owned));roots.extend(meaning["actualNativeRoleConditionedGrammarProposal"]["actualOriginalContextSourcePins"].as_array().into_iter().flatten().filter_map(|r|r["sourceRoot"].as_str()).map(str::to_owned));roots
}
fn portfolio_label(language:&str,row:&Value)->Result<String,String>{
 let clauses=atoms(&row["meaning"])?;let mut labels=vec![];for a in clauses{let name=a.predicate.split_once(':').map(|(_,v)|v).unwrap_or(&a.predicate);let arguments=a.arguments.iter().map(|arg|arg.as_str().map(str::to_owned).unwrap_or_else(||arg.to_string())).collect::<Vec<_>>();labels.push(format!("{}{} ({})",if a.negative{"¬ "}else{""},name,arguments.join(", ")));}
 Ok(format!("{language} — {}",labels.join("; ")))
}
fn original_role_scope_label(s:&Interaction,meaning:&Value)->String{
 let mut details=vec![];
 for p in meaning["sourceRoleParticipants"].as_array().into_iter().flatten(){let Some((a,b))=p["originalSourceSpan"][0].as_u64().zip(p["originalSourceSpan"][1].as_u64())else{continue;};let Some(text)=s.text.get(a as usize..b as usize)else{continue;};details.push(format!("{}: {} ({}–{})",p["role"].as_str().unwrap_or("role"),text,a,b));}
 let mut antecedents=BTreeSet::<String>::new();
 for r in meaning["multilingualDiscourseReferences"].as_array().into_iter().flatten().map(|r|&r["evidence"]).chain(meaning["sourcePragmaticRoleReferences"].as_array().into_iter().flatten()){
  let candidates=r["actualOriginalSourceOccurrenceWitnesses"].as_array().into_iter().flatten().chain(r["actualSourceRoleContextSelection"]["actualIndependentOriginalSourceRoleContinuationProofs"].as_array().into_iter().flatten().map(|p|&p["actualOriginalAntecedentOccurrence"]));
  for original in candidates{let Ok(atom)=decode::<Atom>(&original["actualSourceMentionAtom"],"actual original antecedent label")else{continue;};let args=atom.arguments.iter().map(|v|v.as_str().map(str::to_owned).unwrap_or_else(||v.to_string())).collect::<Vec<_>>().join(", ");let position=original["actualSourceTurnPosition"].as_u64().map(|v|format!("; #{v}")).unwrap_or_default();antecedents.insert(format!("{}{} ({args}{position})",if atom.negative{"¬ "}else{""},atom.predicate));}
 }
 details.extend(antecedents);details.join("; ")
}
fn offer_language_portfolio(s:&mut Interaction,selection:&automatic_language::Selection,candidates:&[(String,Value,Value)],english_conflict:bool,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if candidates.iter().any(|(_,row,_)|!ordinary_language_reading(row)){return Ok(false);}
 let mut choices=vec![];let mut seen=BTreeSet::new();let mut dependencies=BTreeSet::from([s.source.clone()]);
 for (language,row,witness) in candidates{if row["sourceEvidence"]["completeSourceCoverage"]!=true{ return Ok(false); }let key=json!([language,super::original_semantic_signature(&row["meaning"])]).to_string();if !seen.insert(key){continue;}dependencies.extend(reading_roots(&row["meaning"]));choices.push(json!({"language":language,"label":portfolio_label(language,row)?,"reading":row,"sourceLanguageIdentification":witness,"actualIndependentSourceRoleReplay":true}));}
 if english_conflict&&!selection.explicit{
  let Some(row)=automatic_language::independently_read_english(s,grant,c)?else{return Ok(false);};if !ordinary_language_reading(&row){return Ok(false);}dependencies.extend(reading_roots(&row["meaning"]));choices.push(json!({"language":"en","label":portfolio_label("en",&row)?,"reading":row,"sourceLanguageIdentification":{"actualIndependentOriginalEnglishStructure":true},"actualIndependentSourceRoleReplay":true}));
 }
 if choices.len()<2{return Ok(false);}
 let mut label_counts=BTreeMap::<String,usize>::new();for row in &choices{*label_counts.entry(row["label"].as_str().unwrap_or("").into()).or_default()+=1;}
 for row in &mut choices{let original=row["label"].as_str().unwrap_or("").to_owned();if label_counts.get(&original).copied().unwrap_or(0)>1{let details=original_role_scope_label(s,&row["reading"]["meaning"]);if !details.is_empty(){row["label"]=json!(format!("{original} — {details}"));}}}
 let distinguishable=choices.iter().map(|r|r["label"].as_str().unwrap_or("")).collect::<BTreeSet<_>>().len()==choices.len();
 let mut record=json!({"kind":"complete-competing-source-language-meanings","source":s.source,"text":s.text,"originalSourceTextOriginOffset":s.source_text_origin_offset,"projectIdentity":super::super::meaning_context::project_identity(s),"actualOriginalSourceLanguageHypotheses":selection.evidence,"choices":choices,"actualSourceDependencies":dependencies,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 record["digest"]=json!(reference_pin(&record)?);if crate::cognition::workspace::serialized_extent(&record)?.saturating_mul(8)>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4{return Ok(false);}if distinguishable{s.discourse[REFERENCE_PENDING]=record;}
 let options=choices.iter().enumerate().map(|(i,r)|format!("{}. {}",i+1,r["label"].as_str().unwrap_or(""))).collect::<Vec<_>>().join("\n");
 let language=if matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){s.language.clone()}else{selection.evidence["bestCandidate"].as_str().unwrap_or("en").into()};let introduction=match language.as_str(){"fr"=>"J’ai trouvé plusieurs interprétations linguistiques complètes de votre message. Laquelle correspond à votre intention ?","de"=>"Ich habe mehrere vollständige sprachliche Lesarten deiner Nachricht gefunden. Welche meinst du?","ja"=>"元の発言について複数の完全な解釈があります。どれを意図しましたか？",_=>"I found several complete linguistic readings of your message. Which one did you mean?"};
 s.meaning=json!({"act":"source-conversation-clarification","originalUtteranceSource":s.source,"actualCompleteCompetingLanguageMeanings":choices,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 s.interpretations=json!(choices.iter().map(|r|json!({"meaning":r["reading"]["meaning"],"originalSourceLanguageHypothesis":r["language"],"actualIndependentSourceRoleReplay":true,"externalEffectsAuthorized":false})).collect::<Vec<_>>());
 let response=if distinguishable{format!("{introduction}\n{options}")}else{match language.as_str(){"fr"=>"Plusieurs portées du sens original restent possibles. Pouvez-vous préciser la relation ou la référence voulue ?","de"=>"Mehrere ursprüngliche Bedeutungszusammenhänge sind möglich. Kannst du die gemeinte Beziehung oder Referenz präzisieren?","ja"=>"元の意味に複数の可能性があります。意図した関係や参照先を明確にできますか？",_=>"Several original meaning scopes remain possible. Can you clarify the intended relationship or reference?"}.to_owned()};
 s.responses.push(json!({"text":response}));s.language=language;reject(s,"source-multilingual-meaning-ambiguity",json!({"choices":choices,"originalSourcePreserved":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false}));Ok(true)
}
fn choose_language_portfolio(s:&mut Interaction,pending:&Value,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let Some(original)=pending["source"].as_str().filter(|v|registered_utterance(v))else{return Ok(false);};let Some(text)=pending["text"].as_str()else{return Ok(false);};let Some(choices)=pending["choices"].as_array()else{return Ok(false);};
 let same_project=pending["projectIdentity"]==json!(super::super::meaning_context::project_identity(s));if !same_project||pending["externalEffectsAuthorized"]!=false{return Ok(false);}
 let recent=s.discourse["sourceConversationIntentGraph"].as_array().and_then(|v|v.first()).is_some_and(|r|r["originalSource"]==original);if !recent&&!s.text.trim().starts_with("option "){return Ok(false);}
 let labels=choices.iter().map(|r|r["label"].clone()).collect::<Vec<_>>();let Some(index)=select_option(&s.text,&labels)else{return Ok(false);};let chosen=&choices[index];let Some(language)=chosen["language"].as_str()else{return Ok(false);};
 let mut trial=s.clone();trial.text=text.into();trial.source=original.into();trial.source_text_origin_offset=pending["originalSourceTextOriginOffset"].as_u64().unwrap_or(0);trial.language=language.into();trial.meaning=Value::Null;
 let row=if language=="en"{automatic_language::independently_read_english(&trial,grant,c)?}else{read_mode(&trial,text,language,grant,c,true)?};
 let earlier=&chosen["reading"]["meaning"];let Some(row)=row else{return Ok(false);};let options=row["actualIndependentCompetingForeignMeaningReadings"].as_array().cloned().unwrap_or_else(||vec![row]);let matching=options.into_iter().filter(|r|ordinary_language_reading(r)&&super::original_semantic_signature(&r["meaning"])==super::original_semantic_signature(earlier)).collect::<Vec<_>>();let [row]=matching.as_slice()else{return Ok(false);};let mut meaning=row["meaning"].clone();
 let witness=if language=="en"{chosen["sourceLanguageIdentification"].clone()}else{
  let original_selection=automatic_language::Selection{languages:vec![language.into()],explicit:false,evidence:pending["actualOriginalSourceLanguageHypotheses"].clone()};
  let Some(w)=role_language_witness(&trial,&row,&original_selection,language,grant,c)?else{ s.discourse.as_object_mut().map(|o|o.remove(REFERENCE_PENDING));reject(s,"multilingual-original-language-evidence-revoked",json!({"originalSource":original,"worldFactsAsserted":false}));return Ok(true);};w
 };

 if super::original_semantic_signature(&meaning)!=super::original_semantic_signature(earlier)||reading_roots(&meaning)!=reading_roots(earlier){s.discourse.as_object_mut().map(|o|o.remove(REFERENCE_PENDING));reject(s,"multilingual-original-reading-revoked",json!({"originalSource":original,"actualOriginalInterpretationChanged":true,"worldFactsAsserted":false}));return Ok(true);}
 let mut roots=reading_roots(&meaning);roots.insert(original.into());roots.insert(s.source.clone());meaning["sourceLanguageIdentification"]=witness;meaning["clarifiedBy"]=json!({"source":original,"choiceSource":s.source,"referenceSources":roots,"exactOriginalText":text,"actualOriginalLanguageMeaningRevalidated":true,"actualOriginalLanguageChoiceDoesNotAuthorizeExternalEffects":true});
 s.meaning=meaning;s.interpretations=json!([{"meaning":s.meaning,"actualRevalidatedOriginalSourceReading":row,"originalUtteranceSource":original,"ownerSelected":true,"externalEffectsAuthorized":false}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language=language.into();s.discourse.as_object_mut().map(|o|o.remove(REFERENCE_PENDING));Ok(true)
}
fn offer_reference(s:&mut Interaction,selection:&automatic_language::Selection,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut readings=BTreeMap::new();
 for language in selection.languages.iter().filter(|l|matches!(l.as_str(),"fr"|"de")){
  let Some(pack)=control_language_structure::multilingual_pack::get(language,memory)?else{continue;};
  let graph=control_language_structure::analyze(&pack.model,&s.text,memory,cancel)?;
  let lattice=control_language_structure::joint_structure::analyze_hypotheses(&pack.model,&s.text,6,8,memory/4,cancel)?;
  for(rank,g)in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate(){
   let Some(nodes)=g["tokens"].as_array()else{continue;};let Some(root)=nodes.iter().find(|n|n["head"]==0&&n["partOfSpeech"]=="VERB")else{continue;};let rid=root["id"].as_u64();
   let gaps=nodes.iter().filter(|n|n["head"].as_u64()==rid&&n["partOfSpeech"]=="PRON").filter_map(|n|{let slot=match n["relation"].as_str()?{"nsubj"=>0,"obj"|"obl"|"obl:arg"=>1,_=>return None};let e=multilingual_references::resolve(s,n,&pack.surface,slot)?.err()?;(e["kind"]=="foreign-reference-ambiguity"&&e["options"].as_array().is_some_and(|v|(2..=8).contains(&v.len()))).then_some((slot,e))}).collect::<Vec<_>>();
   let [(slot,evidence)]=gaps.as_slice()else{continue;};
   for name in evidence["options"].as_array().into_iter().flatten().filter_map(Value::as_str){
    let mut trial=s.clone();let Some(mention)=evidence["mention"].as_str()else{continue;};trial.discourse["namedReferences"][mention]=json!({"value":name});
    for row in derive(&trial,&s.text,language,pack,g,rank,cancel){let Some(witness)=role_language_witness(&trial,&row,selection,language,grant,cancel)?else{continue;};
     let key=json!([language,row["meaning"]["atoms"]]).to_string();readings.entry(key).or_insert(json!({"language":language,"slot":slot,"entity":name,"sourceReferenceEvidence":evidence,"actualReferenceOccurrenceIdentity":evidence["mention"],"reading":row,"sourceLanguageIdentification":witness}));
    }
   }
  }
 }
 if readings.len()<2||readings.len()>12||automatic_language::english_source_conflict(s,selection,grant,cancel)?{return Ok(false);}
 let choices=readings.into_values().collect::<Vec<_>>();let language=choices[0]["language"].as_str().unwrap_or("en").to_owned();if choices.iter().any(|r|r["language"]!=language){return Ok(false);}
 let mut record=json!({"source":s.source,"text":s.text,"originalSourceTextOriginOffset":s.source_text_origin_offset,"choices":choices,"language":language});record["digest"]=json!(reference_pin(&record)?);s.discourse[REFERENCE_PENDING]=record;
 let options=choices.iter().enumerate().map(|(i,r)|format!("{}. {}",i+1,r["entity"].as_str().unwrap_or("?"))).collect::<Vec<_>>().join("\n");
 let introduction=if language=="de"{"Wen oder was meinen Sie in diesem Satz?"}else{"De qui ou de quoi parlez-vous dans cette phrase ?"};
 s.meaning=json!({"act":"source-conversation-clarification","originalUtteranceSource":s.source,"referenceChoices":choices,"worldFactsAsserted":false});
 s.responses.push(json!({"text":format!("{introduction}\n{options}")}));s.language=language;reject(s,"source-multilingual-reference",json!({"choices":choices,"originalSourcePreserved":true}));Ok(true)
}
pub(super) fn choose_reference(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let pending=s.discourse[REFERENCE_PENDING].clone();if pending["digest"].as_str()!=reference_pin(&pending).ok().as_deref(){return Ok(false);}if pending["kind"]=="complete-competing-source-language-meanings"{return choose_language_portfolio(s,&pending,grant,cancel);}
 let Some(original)=pending["source"].as_str().filter(|id|registered_utterance(id))else{return Ok(false);};let Some(text)=pending["text"].as_str()else{return Ok(false);};let Some(choices)=pending["choices"].as_array()else{return Ok(false);};
 let raw=s.text.trim();let recent=s.discourse["sourceConversationIntentGraph"].as_array().and_then(|v|v.first()).is_some_and(|r|r["originalSource"]==original);if !recent&&!raw.starts_with("option "){return Ok(false);}let n=raw.strip_prefix("option ").unwrap_or(raw).parse::<usize>().ok().and_then(|v|v.checked_sub(1));
 let name_choices=choices.iter().filter(|r|r["entity"].as_str().is_some_and(|v|v.eq_ignore_ascii_case(raw))).collect::<Vec<_>>();let chosen=n.and_then(|i|choices.get(i)).or_else(||if let [r]=name_choices.as_slice(){Some(*r)}else{None});let Some(chosen)=chosen else{return Ok(false);};
 let Some(language)=chosen["language"].as_str()else{return Ok(false);};let Some(slot)=chosen["slot"].as_u64()else{return Ok(false);};let Some(entity)=chosen["entity"].as_str()else{return Ok(false);};
 // Reparse exactly the original source against today's actual antecedent
 // witnesses; stale choices and changed facts do not quietly change meaning.
 let mut trial=s.clone();trial.text=text.into();trial.source=original.into();trial.source_text_origin_offset=pending["originalSourceTextOriginOffset"].as_u64().unwrap_or(0);let Some(mention)=chosen["actualReferenceOccurrenceIdentity"].as_str()else{return Ok(false);};trial.discourse["namedReferences"][mention]=json!({"value":entity});
 let Some(row)=read(&trial,text,language,grant,cancel)?else{return Ok(false);};if row["meaning"]["atoms"]!=chosen["reading"]["meaning"]["atoms"]{return Ok(false);}
 let mut meaning=row["meaning"].clone();meaning["sourceLanguageIdentification"]=chosen["sourceLanguageIdentification"].clone();let mut roots=multilingual_references::roots(&meaning);roots.insert(original.into());roots.insert(s.source.clone());
 meaning["clarifiedBy"]=json!({"source":original,"choiceSource":s.source,"referenceSources":roots,"exactOriginalText":text,"originalReferenceRevalidated":true});
 if meaning["sourceTypedAnswerConstraints"].is_array(){let candidates=row["actualIndependentTypedForeignReadings"].as_array().cloned().unwrap_or_else(||vec![row.clone()]);let meanings=candidates.into_iter().map(|r|{let mut m=r["meaning"].clone();m["clarifiedBy"]=meaning["clarifiedBy"].clone();m["sourceLanguageIdentification"]=meaning["sourceLanguageIdentification"].clone();m}).collect::<Vec<_>>();if open_dialogue::typed_source_readings(s,&meanings,language,grant,cancel)?{s.discourse.as_object_mut().map(|o|o.remove(REFERENCE_PENDING));return Ok(true);}s.meaning=meaning;s.meaning["act"]=json!("source-typed-role-query");s.language=language.into();reject(s,"typed-original-source-proof-incomplete",json!({"originalTypedRoleConstraintsPreserved":true,"absenceIsFalse":false}));return Ok(true);}
 s.meaning=meaning;s.interpretations=json!([{"meaning":s.meaning,"originalForeignStructure":row,"originalUtteranceSource":original}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language=language.into();s.discourse.as_object_mut().map(|o|o.remove(REFERENCE_PENDING));Ok(true)
}
pub(super) fn pending_reference_roots(s:&Interaction)->BTreeSet<String>{let pending=&s.discourse[REFERENCE_PENDING];let mut roots=pending["actualSourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if let Some(source)=pending["source"].as_str(){roots.insert(source.into());}for r in pending["choices"].as_array().into_iter().flatten(){roots.extend(multilingual_references::roots(&r["reading"]["meaning"]));}roots}
pub(super) fn surviving_reference(s:&Interaction,removed:&BTreeSet<String>)->Value{if pending_reference_roots(s).is_disjoint(removed){s.discourse[REFERENCE_PENDING].clone()}else{Value::Null}}
fn role_language_witness(s:&Interaction,row:&Value,selection:&automatic_language::Selection,language:&str,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{let evidence=&row["sourceEvidence"];if evidence["actualOwnerLexicalRoleEvidence"].is_object(){return Ok(super::source_lexeme_context::current_language_witness(s,&evidence["actualOwnerLexicalRoleEvidence"],language,selection));}automatic_language::lexical_witness(selection,language,evidence["sourceLemma"].as_str().unwrap_or(""),"VERB",grant,c)}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null(){return Ok(false);}let selection=automatic_language::candidates(s,grant)?;if quantified::begin(s,&selection,grant,cancel)?{return Ok(true);}if compound_first(s,&selection,grant,cancel)?{return Ok(true);}let mut candidates=vec![];for selected in selection.languages.iter().filter(|v|matches!(v.as_str(),"fr"|"de")){let Some(row)=read_mode(s,&s.text,selected,grant,cancel,true)?else{continue;};let readings=row["actualIndependentCompetingForeignMeaningReadings"].as_array().cloned().unwrap_or_else(||vec![row]);for row in readings{let witness=role_language_witness(s,&row,&selection,selected,grant,cancel)?;let Some(witness)=witness else{continue;};candidates.push((selected.clone(),row,witness));}}if candidates.is_empty(){if super::scoped_predication::foreign_fallback(s,&selection,grant,cancel)?{return Ok(true);}return offer_reference(s,&selection,grant,cancel);}let english_conflict=automatic_language::english_source_conflict(s,&selection,grant,cancel)?;if candidates.len()!=1||english_conflict{if offer_language_portfolio(s,&selection,&candidates,english_conflict,grant,cancel)?{return Ok(true);}return Ok(false);}let (selected,row,witness)=candidates.pop().unwrap();
 if let Some(readings)=row["actualIndependentEventReadings"].as_array(){let mut qualified=vec![];for r in readings{let lemma=r["sourceEvidence"]["sourceLemma"].as_str().unwrap_or("");let Some(w)=automatic_language::lexical_witness(&selection,&selected,lemma,"VERB",grant,cancel)?else{continue;};let mut r=r.clone();r["meaning"]["sourceLanguageIdentification"]=w;qualified.push(r);}if !qualified.is_empty(){return event_frame::admit(s,&selected,qualified,grant,cancel);}}
 if row["meaning"]["sourceTypedAnswerConstraints"].is_array(){let candidates=row["actualIndependentTypedForeignReadings"].as_array().cloned().unwrap_or_else(||vec![row.clone()]);let mut meanings=vec![];for candidate in candidates{let Some(source)=role_language_witness(s,&candidate,&selection,&selected,grant,cancel)?else{continue;};let mut meaning=candidate["meaning"].clone();meaning["sourceLanguageIdentification"]=source;meanings.push(meaning);}if meanings.len()==row["actualIndependentTypedForeignReadings"].as_array().map(Vec::len).unwrap_or(1)&&open_dialogue::typed_source_readings(s,&meanings,&selected,grant,cancel)?{return Ok(true);}s.meaning=json!({"act":"source-typed-role-query","actualOriginalTypedReadings":row,"originalTypedRoleConstraintsPreserved":true});s.language=selected;reject(s,"typed-original-source-proof-incomplete",json!({"originalTypedRoleConstraintsPreserved":true,"absenceIsFalse":false}));return Ok(true);}
 s.meaning=row["meaning"].clone();s.meaning["sourceLanguageIdentification"]=witness;s.interpretations=json!([{"meaning":s.meaning,"originalForeignStructure":row,"originalUtteranceSource":s.source,"externalEffectsAuthorized":false}]);
 s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language=selected;experience(s,"language.native-multilingual-role-composition",1,Some(true),Value::Null);Ok(true)
}
pub(super) fn lexical_context(atom:&Atom,text:&str,memory:u64,cancel:&AtomicBool)->Result<Value,String>{lexical_context_with_tokens(atom,text,None,memory,memory/2048,cancel)}
/// Obtain contextual evidence for the actual original native role, not
/// a guessed English translation. An already acquired exact factor scope
/// takes precedence over constructing a second source parse.
pub(super) fn lexical_context_with_tokens(atom:&Atom,text:&str,scope:Option<(&[Value],usize)>,memory:u64,work:u64,cancel:&AtomicBool)->Result<Value,String>{
 let Some((language,rest))=atom.predicate.split_once(':').filter(|(l,_)|matches!(*l,"fr"|"de"|"ja"))else{return Ok(Value::Null);};let lemma=if let Some(v)=rest.strip_prefix("preposition:"){v.split(':').next().unwrap_or(v)}else{rest};
 let pack=match control_language_structure::multilingual_pack::get(language,memory){Ok(Some(p))=>p,Ok(None)=>return Ok(Value::Null),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(Value::Null),Err(e)=>return Err(e)};
 let Some(space)=&pack.model.semantic else{return Ok(Value::Null);};let forms=pack.surface["finiteVerbForms"][lemma].clone();let rep=space.representation(lemma);
 let form=text.split(|c:char|!c.is_alphabetic()).find(|w|super::source_lexical_forms::surface_forms(&pack.model,w,memory).ok().is_some_and(|forms|forms.contains_key(lemma)));if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: multilingual lexical context".into());}
 let mut receipt=json!({"language":language,"lexicalLemma":lemma,"observedSourceForm":form,"originalFiniteFormProfiles":forms,"nativeModelRevision":pack.model.revision,"sourceFitSha256":pack.surface["fitSha256"],"sourceRepresentationRevision":space.revision,"distributionalRepresentation":rep,"sourceCorpusEvidenceNotBilingualTruth":true,"parallelOriginalSourceCorrespondences":control_language_structure::parallel_lexical_bank::lookup(language,"en",lemma,Some("VERB")).unwrap_or(Value::Null),"externalModel":false});
 let mut owned_graph=Value::Null;let target_scope=if let Some((nodes,target))=scope{Some((nodes,target))}else{
  owned_graph=control_language_structure::analyze(&pack.model,text,memory,cancel)?;let nodes=owned_graph["tokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);let matching=nodes.iter().enumerate().filter(|(_,n)|n["head"]==0&&n["partOfSpeech"]=="VERB"&&n["surface"].as_str().is_some_and(|surface|super::source_lexical_forms::surface_forms(&pack.model,surface,memory).ok().is_some_and(|v|v.contains_key(lemma)))).map(|(i,_)|i).collect::<Vec<_>>();
  if let [target]=matching.as_slice(){Some((nodes,*target))}else{None}
 };
 if let Some((nodes,target))=target_scope{if work>0&&nodes.get(target).is_some_and(|n|n["partOfSpeech"]=="VERB"){
  match control_language_structure::contextual_sense::rank_foreign(&pack.model,nodes,target,lemma,text,memory,work,cancel){
   Ok(r)if r.is_object()=>{receipt["actualOriginalForeignSenseInventory"]=r["actualOriginalTargetSenseInventory"].clone();receipt["actualContextRanking"]=r;receipt["actualExactContextualForeignPredicateSpan"]=nodes[target]["byteSpan"].clone();},
   Err(e)if e.starts_with("E_RESOURCE")=>{receipt["actualForeignContextTransportDeferred"]=json!({"actualSourceMeaningNotQualified":true,"detail":e});},
   Err(e)=>return Err(e),_=>{}
  }
 }}
 Ok(receipt)
}

/// Actual original participant and native role morphology domains shared by
/// the immediate and renewable multilingual realizers. The latter preserves
/// unknown grammatical number as a candidate domain, not an asserted fact.
/// A fixed participant in the actual independently interpreted requested
/// language question carries its own source expression and morphology.
/// Reuse those exact bytes as a generation candidate instead of silently
/// rendering a prior-language display alias. The generated full sentence
/// still has to reparse to the identical original canonical roles.
fn current_original_response_participant(s:&Interaction,canonical:&Atom,entity:&str,slot:usize,pack:&control_language_structure::multilingual_pack::Pack)->Vec<(String,Option<String>)>{
 let original=&s.meaning["actualOriginalRoleQueryMeaning"];let reading=if original.is_object(){original}else{&s.meaning};if reading["act"]!="query"{return vec![];}let proof=&reading["foreignRoleShape"];
 if proof["completeSourceCoverage"]!=true||proof["language"]!=pack.model.language||proof["nativeModelRevision"]!=pack.model.revision||proof["sourceFitSha256"]!=pack.surface["fitSha256"]||slot>1{return vec![];}
 let text=if let Some(source)=s.meaning["openOriginalText"].as_str(){let cert=&s.meaning["actualOwnerSelectedOriginalSenseContinuation"];if cert["schema"]!="asterion.control.owner-confirmed-exact-source-sense-replay/1"||cert["actualOriginalSourceSha256"]!=asterion_store::persistence::hash(source.as_bytes())||s.meaning["actualOriginalReadOnlyScopeReopened"]!=true{return vec![];}source}else{&s.text};
 let actual=|span:&Value|span[0].as_u64().zip(span[1].as_u64()).and_then(|(a,b)|text.get(a as usize..b as usize));if actual(&proof["sourcePredicateSpan"]).is_none_or(|raw|proof["sourceObservedForm"].as_str()!=Some(raw.to_lowercase().as_str())){return vec![];}
 let Ok(queries)=decode::<Vec<Atom>>(&reading["atoms"],"actual original source response participant query")else{return vec![];};let matched=queries.iter().any(|q|{if q.predicate!=canonical.predicate||q.arguments.len()!=canonical.arguments.len()||q.arguments.get(slot).and_then(Value::as_str)!=Some(entity){return false;}let pattern=if q.negative==canonical.negative{q.clone()}else{q.opposite()};semantic::unify_atom(&pattern,canonical,&mut Bindings::new()).unwrap_or(false)});if !matched{return vec![];}
 let role=if slot==0{"subject"}else{"object"};let expected=if slot==0{&proof["sourceSubjectSpan"]}else{&proof["sourceObjectSpan"]};let mut labels=BTreeSet::<(String,Option<String>)>::new();
 for witness in reading["sourceRoleParticipants"].as_array().into_iter().flatten(){if witness["entity"]!=entity||witness["role"]!=role||witness["originalSourceSpan"]!=*expected||witness["grammaticalRoleNotWorldFact"]!=true{continue;}let tag=witness["sourceHeadTag"].as_str().unwrap_or("");if tag.contains("PronType=")||witness["actualSourceMorphologicalFeatures"]["actualSourcePartOfSpeech"]=="PRON"{continue;}let Some(label)=actual(expected).filter(|v|!v.trim().is_empty())else{continue;};let Some(head)=witness["sourceHeadSurface"].as_str()else{continue;};if head.is_empty()||!label.to_lowercase().contains(&head.to_lowercase()){continue;}
  let morphology=&witness["actualSourceMorphologicalFeatures"];let number=if morphology["actualSourceProfileSetComplete"]==true&&morphology["actualExactSourceDependencyRelation"]==true{control_language_structure::source_morphosyntax::unique_feature(morphology,"Number")}else{None};labels.insert((label.to_owned(),number));
 }
 labels.into_iter().collect()
}
fn surface_domains(s:&Interaction,atom:&Atom,canonical:Option<&Atom>,pack:&control_language_structure::multilingual_pack::Pack,case:Option<&str>,memory:u64,broaden:bool)->Option<(Vec<(String,String,String)>,Vec<(String,String,String)>)>{
 let language=&pack.model.language;let (Some(a),Some(b))=(atom.arguments.first().and_then(Value::as_str),atom.arguments.get(1).and_then(Value::as_str))else{return None;};
 let roles=role_discourse::live_roles(s);
 let forms_for=|entity:&str,slot:usize|->Vec<(String,String,String)>{
  let original=canonical.and_then(|a|a.arguments.get(slot)).and_then(Value::as_str).unwrap_or(entity);
  let profile=match entity{"i"=>Some(("1","Sing")),"we"=>Some(("1","Plur")),"you"=>Some(("2","Sing")),_=>None};
  let Some((person,default_number))=profile else{
   let source_candidates=current_original_response_participant(s,canonical.unwrap_or(atom),original,slot,pack);
   let mut numbers=roles.iter().filter(|r|r["participant"]["entity"]==original&&r["originalSourceLanguage"]==language.as_str()).filter_map(|r|multilingual_references::retained_role_morphology(s,&r["participant"],language.as_str())).filter_map(|r|control_language_structure::source_morphosyntax::unique_feature(&r,"Number")).collect::<BTreeSet<_>>();
   let source_numbers=source_candidates.iter().filter_map(|(_,n)|n.clone()).collect::<BTreeSet<_>>();if !source_numbers.is_empty(){numbers=source_numbers;}
   let mut result=Vec::new();for(label,number)in source_candidates{let values=if let Some(number)=number{vec![number]}else if !numbers.is_empty(){numbers.iter().cloned().collect()}else if broaden{vec!["Sing".into(),"Plur".into()]}else{vec!["Sing".into()]};for number in values{let candidate=(label.clone(),"3".into(),number);if !result.contains(&candidate){result.push(candidate);}}}
   // Exact original requested-language source surface is tried before a
   // previously retained display name. Either can only survive the actual
   // independent complete native role/polarity replay later.
   let historic=scoped_subject_label(s,entity);if broaden{let values=if numbers.is_empty(){vec!["Sing".into(),"Plur".into()]}else{numbers.into_iter().collect::<Vec<_>>()};for number in values{let candidate=(historic.clone(),"3".into(),number);if !result.contains(&candidate){result.push(candidate);}}return result;}if numbers.len()>1{return result;}let number=numbers.into_iter().next().unwrap_or_else(||"Sing".into());let candidate=(historic,"3".into(),number);if !result.contains(&candidate){result.push(candidate);}return result;
  };
  // Morphology is drawn from the actual original participant before the
  // response perspective swap, never from another participant's form.
  let number=if canonical.is_some()&&entity=="i"{"Sing"}else{s.meaning["multilingualDiscourseReferences"].as_array().into_iter().flatten().find(|r|r["entity"]==original&&r["slot"].as_u64()==Some(slot as u64)).and_then(|r|r["sourceMorphology"]["number"].as_str()).unwrap_or(default_number)};
  let profile_key=format!("{person}:{number}");let relation=if slot==0{"nsubj"}else if case.is_some(){"obl"}else{"obj"};let mut rows=vec![];
  for(form,profiles)in pack.surface["pronounProfiles"].as_object().into_iter().flat_map(|m|m.iter()){
   let Some(count)=profiles[&profile_key].as_u64()else{continue;};let token=json!({"surface":form,"partOfSpeech":"PRON","tag":"PRON","relation":relation});
   let actual=control_language_structure::source_morphosyntax::token_profiles(pack,&token,memory/4).ok().flatten();
   let source_count=actual.as_ref().and_then(|r|r["actualOriginalRoleCompatibleProfiles"].as_array()).map(|r|r.iter().filter(|p|p["relation"].as_str().is_some_and(|v|v.split(':').next()==Some(relation))&&p["features"]["Person"].as_str().is_some_and(|v|v.split(',').any(|p|p==person))&&p["features"]["Number"].as_str().is_some_and(|v|v.split(',').any(|n|n==number))).map(|p|p["observations"].as_u64().unwrap_or(0)).sum::<u64>());
   if source_count==Some(0){continue;}rows.push((source_count.unwrap_or(count),form.clone()));
  }
  rows.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.cmp(&b.1)));rows.into_iter().map(|(_,f)|(f,person.into(),number.into())).collect()
 };
 let subjects=forms_for(a,0);let objects=forms_for(b,1);
 Some((subjects,objects))
}
fn render(s:&Interaction,atom:&Atom,canonical:Option<&Atom>,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if atom.arguments.len()!=2{return Ok(None);}let Some((language,rest))=atom.predicate.split_once(':').filter(|(l,_)|matches!(*l,"fr"|"de"))else{return Ok(None);};
 let (lemma,case)=if let Some(rest)=rest.strip_prefix("preposition:"){let Some((lemma,case))=rest.rsplit_once(':')else{return Ok(None);};(lemma,Some(case))}else if !rest.contains(':'){(rest,None)}else{return Ok(None);};
 let (Some(a),Some(b))=(atom.arguments[0].as_str(),atom.arguments[1].as_str())else{return Ok(None);};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let Some(pack)=control_language_structure::multilingual_pack::get(language,memory)?else{return Ok(None);};
 let Some((subjects,objects))=surface_domains(s,atom,canonical,pack,case,memory,false)else{return Ok(None);};
 let mut candidates=vec![];let mut attempts=0u64;let maximum=grant["work"].as_u64().unwrap_or(0)/64;
 'surfaces: for(subject,person,number)in subjects{for form in control_language_structure::multilingual_surface::present_forms(&pack.surface,lemma,&person,&number){for(object,_,_)in &objects{
  if case.is_some_and(|c|pack.surface["caseForms"].get(c).is_none()){continue;}
  for candidate in control_language_structure::multilingual_surface::clause_candidates(&pack.surface,&subject,&form,object,case,atom.negative){
   if attempts>=maximum||cancel.load(Ordering::Acquire){break 'surfaces;}attempts+=1;
   let text=candidate["text"].as_str().unwrap_or("").to_owned();let Some(row)=read(s,&text,language,grant,cancel)?else{continue;};
   if row["meaning"]["atoms"]!=json!([atom]){continue;}
   let count=row["sourceEvidence"]["sourceAttestedCount"].as_u64().unwrap_or(0);
   let mut replay=row["sourceEvidence"].clone();replay["candidateMorphology"]=candidate;replay["exactSemanticReplay"]=json!(true);candidates.push((count,text,replay));break 'surfaces;
  }
 }}}
 candidates.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
 Ok(candidates.into_iter().next().map(|(_,text,replay)|json!({"text":text,"realizer":"native-corpus-multilingual-role-replay/1","meaning":{"act":"assert","atoms":[atom]},"sourceSurfaceEvidence":replay,"exactSemanticReplay":true,"externalModel":false})))
}
pub(super) fn render_original_atom(s:&Interaction,atom:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{render(s,atom,None,grant,cancel)}
/// Realize a native owner-attributed proposition from the assistant's
/// actual response perspective. Verification still uses the original
/// source-language parser: its expected *surface* atom is the reversible
/// speaker/addressee projection, not a different underlying world claim.
pub(super) fn render_reply_atom(s:&Interaction,atom:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let mut surface=atom.clone();let mut mappings=vec![];for(i,term)in surface.arguments.iter_mut().enumerate(){let from=term.as_str();if matches!(from,Some("we"|"us")){return Ok(None);}let to=match from{Some("i")=>Some("you"),Some("you")=>Some("i"),_=>None};if let Some(to)=to{mappings.push(json!({"rolePosition":i,"originalCanonicalParticipant":term,"outputPerspectiveSurfaceParticipant":to,"originalSpeaker":"owner","outputSpeaker":"assistant","reversibleParticipantIdentityPreserved":true}));*term=json!(to);}}
 let Some(mut row)=render(s,&surface,Some(atom),grant,cancel)?else{return Ok(None);};if row["meaning"]["atoms"]!=json!([surface])||row["exactSemanticReplay"]!=true{return Ok(None);}
 row["actualReplayedSurfaceAtom"]=json!(surface);row["actualOriginalCanonicalReplyAtom"]=json!(atom);row["actualOutputPerspectiveRoleMapping"]=json!(mappings);row["meaning"]=json!({"act":"assert","atoms":[atom]});row["actualNativeOutputPerspectiveReplay"]=json!(true);Ok(Some(row))
}

pub(super) fn reply(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<String>,String>{
 if !matches!(s.language.as_str(),"fr"|"de")||s.meaning["composition"]!=SCHEMA||s.answers["closureComplete"]!=true{return Ok(None);}
 let status=s.answers["status"].as_str().unwrap_or("");let german=s.language=="de";
 if s.meaning["act"]=="assert"&&status=="supported"{
  let correction=s.meaning["crossContextCorrection"].is_object()||s.meaning["historicalOwnerCorrection"].is_object()||s.revision_receipt["replacementSource"]==s.source;
  let atoms=atoms(&s.meaning)?;let mut texts=vec![];let mut surfaces=vec![];for atom in &atoms{if let Some(r)=render_reply_atom(s,atom,grant,cancel)?{if let Some(t)=r["text"].as_str(){texts.push(t.to_owned());surfaces.push(r);}}}
  let intro=match(german,correction){(true,true)=>"Ich habe die Berichtigung übernommen.",(false,true)=>"J’ai retenu votre rectification.",(true,false)=>"Ich habe das festgehalten.",_=>"J’ai noté cette information."};
  if !surfaces.is_empty(){s.answers["foreignSurfaceRealization"]=json!(surfaces);}return Ok(Some(if texts.len()==atoms.len()&&!texts.is_empty(){format!("{intro} {}",texts.join(" "))}else{intro.into()}));
 }
 if s.meaning["act"]!="query"{return Ok(None);}
 if status=="unknown"{return Ok(Some(if german{"Mir fehlen ausreichende Belege für diese Beziehung."}else{"Je ne dispose pas d’éléments suffisants pour établir cette relation."}.into()));}
 if status=="refuted"{return Ok(Some(if german{"Die verfügbaren Belege widersprechen dieser Beziehung."}else{"Les éléments dont je dispose contredisent cette relation."}.into()));}
 if status=="inconsistent"{return Ok(Some(if german{"Die verfügbaren Informationen widersprechen sich."}else{"Les informations disponibles se contredisent."}.into()));}
 if status!="supported"{return Ok(None);}
 let original=if let Some(rows)=s.meaning["roleEquivalenceTransfer"].as_array(){rows.first().map(|r|r["originalAtom"].clone()).unwrap_or(Value::Null)}else{s.meaning["atoms"][0].clone()};
 let Ok(query)=decode::<Atom>(&original,"foreign response projection")else{return Ok(None);};
 let mut names=BTreeSet::new();let mut realized=vec![];
 for row in s.answers["solutions"].as_array().into_iter().flatten().take(6){
  if let Ok(bindings)=decode::<Bindings>(&row["bindings"],"foreign query bindings"){
   for name in bindings.values().filter_map(Value::as_str){names.insert(scoped_subject_label(s,name));}
   let atom=semantic::substitute_atom(&query,&bindings)?;
   if let Some(text)=render_reply_atom(s,&atom,grant,cancel)?{if !realized.contains(&text){realized.push(text);}}
  }
 }
 if s.meaning["conversationIntent"]["explanatoryPurpose"]==true&&status=="supported"{
  let mut pending=vec![];for row in s.answers["solutions"].as_array().into_iter().flatten().take(6){for ev in row["evidence"].as_array().into_iter().flatten(){if let Some(id)=ev["belief"].as_str(){if let Some(slot)=s.knowledge.beliefs.iter().position(|b|b.as_ref().is_some_and(|b|b.id==id)){pending.push(slot);}}}}
  let mut seen=BTreeSet::new();let mut witnesses=vec![];while let Some(slot)=pending.pop(){if seen.len()>=24||!seen.insert(slot){continue;}let Some(b)=s.knowledge.beliefs.get(slot).and_then(Option::as_ref)else{continue;};if b.epistemic.conditional()||!b.valid.contains(s.time){continue;}pending.extend(b.parents.iter().copied());if b.atom==query||b.atom==query.opposite(){continue;}if let Some(text)=render_reply_atom(s,&b.atom,grant,cancel)?{witnesses.push(json!({"text":text["text"],"atom":b.atom,"sources":b.sources,"exactNativeSurfaceReplay":text}));}if witnesses.len()>=6{break;}}
  if !witnesses.is_empty(){s.answers["foreignExplanatorySupport"]=json!(witnesses);let body=witnesses.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join(" ");let intro=if german{"Die verfügbaren Belege dafür:"}else{"Les éléments qui étayent cette relation :"};let lead=realized.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join(" ");return Ok(Some(format!("{lead} {intro} {body}").trim().to_owned()));}
 }
 if !realized.is_empty(){
  let text=realized.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join(" ");
  s.answers["foreignSurfaceRealization"]=json!(realized);return Ok(Some(text));
 }
 Ok(Some(if names.is_empty(){if german{"Ja, nach den vorliegenden Belegen.".into()}else{"Oui, d’après les informations établies.".into()}}else{format!("{}.",names.into_iter().collect::<Vec<_>>().join(", "))}))
}

/// Read the original matrix's projected embedded content with its acquired
/// interrogative speech force, not a rewritten source or synthetic assertion.
pub(super) fn embedded_query(s:&Interaction,language:&str,pack:&control_language_structure::multilingual_pack::Pack,graph:&Value,rank:usize)->Vec<Value>{
 derive_force(s,&s.text,language,pack,graph,rank,true)
}

pub(super) fn composed_quantifier_readings(s:&Interaction,pack:&control_language_structure::multilingual_pack::Pack,graph:&Value,rank:usize,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{quantified::composed_readings(s,pack,graph,rank,memory,cancel)}

#[path="foreign_roles/event_frame.rs"] mod event_frame;
pub(super) fn description_event_candidates(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,rank:usize,memory:u64,c:&AtomicBool)->Result<Vec<Value>,String>{let Some(pack)=control_language_structure::multilingual_pack::get(&model.language,memory)?else{return Ok(vec![]);};if pack.model.revision!=model.revision{return Ok(vec![]);}let grant=json!({"memoryBytes":memory,"work":memory/64});Ok(event_frame::description_candidates(s,&s.text,pack,graph,rank,&grant,c)?.into_iter().filter(|r|r["actualCompleteEventSourceCoverage"]==true&&r["unresolvedEventReferences"].as_array().is_none_or(Vec::is_empty)&&r["meaning"]["openEventFrame"]["negative"]!=true).collect())}

pub(super) fn choose_event(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{event_frame::choose(s,grant,c)}
pub(super) fn event_reply(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<Option<String>,String>{event_frame::reply(s,grant,c)}
pub(super) fn observe_event(s:&mut Interaction){event_frame::observe(s)}
pub(super) fn event_roots(s:&Interaction)->BTreeSet<String>{event_frame::roots(s)}
pub(super) fn event_surviving(s:&Interaction,r:&BTreeSet<String>)->Value{event_frame::surviving(s,r)}
pub(super) fn begin_event_response(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{event_frame::begin_response(s,grant,c)}
pub(super) fn advance_event_response(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{event_frame::advance_response(s,grant,c)}
pub(super) fn event_continuation_begin(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{event_frame::continuation_begin(s,grant,c)}
pub(super) fn event_continuation_choose(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{event_frame::continuation_choose(s,grant,c)}
pub(super) fn event_continuation_reply(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<Option<String>,String>{event_frame::continuation_reply(s,grant,c)}
pub(super) fn event_continuation_roots(s:&Interaction)->BTreeSet<String>{event_frame::continuation_roots(s)}
pub(super) fn event_continuation_surviving(s:&Interaction,r:&BTreeSet<String>)->Value{event_frame::continuation_surviving(s,r)}
pub(super) fn event_continuation_observe(s:&mut Interaction){event_frame::continuation_observe(s)}
