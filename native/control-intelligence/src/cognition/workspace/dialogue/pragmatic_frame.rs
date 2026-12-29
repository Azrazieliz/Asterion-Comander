//! Shared source-scoped pragmatic admission. The native grammar first
//! establishes who reports or prefers what, with complete original token
//! coverage. Lexical concepts then qualify role meanings across languages.
//! Negation, conditionality and communication preference lifetime remain
//! explicit rather than becoming assertions or durable permission.
use super::*;
use super::pragmatic_dialogue::{STYLE,AFFECT};
fn id(n:&Value)->Option<u64>{n["tokenId"].as_u64().or_else(||n["id"].as_u64())}
fn head(n:&Value)->Option<u64>{n["predictedParent"].as_u64().or_else(||n["head"].as_u64())}
fn role(n:&Value)->&str{n["dependentRole"].as_str().or_else(||n["relation"].as_str()).unwrap_or("").split(':').next().unwrap_or("")}
fn tag(n:&Value)->&str{n["observedStructuralTag"].as_str().or_else(||n["tag"].as_str()).unwrap_or("")}
fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn text(n:&Value)->&str{n["originalText"].as_str().or_else(||n["surface"].as_str()).unwrap_or("")}
fn span(n:&Value)->Option<(usize,usize)>{let p=n.get("originalSpan").or_else(||n.get("byteSpan"))?;Some((p[0].as_u64()?as usize,p[1].as_u64()?as usize))}
fn get(nodes:&[Value],root:u64)->Option<&Value>{nodes.iter().find(|r|id(r)==Some(root))}
fn children(nodes:&[Value],root:u64)->impl Iterator<Item=&Value>{nodes.iter().filter(move|r|head(r)==Some(root))}
fn graph_token(n:&Value)->Value{json!({"id":id(n),"head":head(n),"surface":text(n),"byteSpan":span(n),"tag":tag(n),"partOfSpeech":pos(n),"relation":role(n)})}
fn neg(n:&Value)->bool{role(n)=="neg"||tag(n).contains("Polarity=Neg")}
/// A surface negative candidate is not an ordinary qualifier. Original
/// foreign source-attested negative forms remain unresolved unless actual
/// native morphology/attachment jointly establishes their polarity.
fn negative_scope(model:&control_language_structure::StructureModel,nodes:&[Value],root:u64,memory:u64)->Result<Option<(bool,Vec<Value>)>,String>{
 let pack=if model.language=="en"{None}else{control_language_structure::multilingual_pack::get(&model.language,memory)?};let root_neg=get(nodes,root).is_some_and(neg);let mut candidates=vec![];let mut marked=0usize;
 for n in children(nodes,root).filter(|n|matches!(role(n),"advmod"|"neg"|"aux"|"cop")){
  let source_form=pack.is_some_and(|p|p.surface["negativeForms"].get(&text(n).to_lowercase()).is_some());
  if neg(n)||source_form{if neg(n){marked+=1;}candidates.push(n.clone());}
 }
 if candidates.is_empty(){return Ok(Some((root_neg,vec![])));}
 if marked==0&&!root_neg{return Ok(None);}if model.language!="fr"&&candidates.len()>1{return Ok(None);}
 // French concord requires an actually source-attested construction; a
 // competing standalone negative lexical form is not interpreted.
 if model.language=="fr"&&candidates.len()>1{
  let Some(p)=pack else{return Ok(None);};let all=candidates.iter().all(|n|p.surface["negativeForms"].get(&text(n).to_lowercase()).is_some()||neg(n));let distinct=candidates.iter().map(|n|text(n).to_lowercase()).collect::<BTreeSet<_>>();
  if !all||distinct.len()!=candidates.len()||marked==0{return Ok(None);}
 }
 Ok(Some((true,candidates)))
}
fn owner_subject(model:&control_language_structure::StructureModel,nodes:&[Value],r:u64,memory:u64)->Result<Option<Value>,String>{
 let subjects=children(nodes,r).filter(|n|role(n)=="nsubj"&&pos(n)=="PRON").collect::<Vec<_>>();let [n]=subjects.as_slice()else{return Ok(None);};
 if tag(n).contains("Person=1")&&!tag(n).contains("Number=Plur"){return Ok(Some(json!({"actualOriginalOwnerSubject":n,"actualFirstPersonSourceMorphology":tag(n)})));}
 if model.language!="en"{if let Some(pack)=control_language_structure::multilingual_pack::get(&model.language,memory)?{if let Some(profile)=control_language_structure::source_morphosyntax::token_profiles(pack,&graph_token(n),memory/8)?{
  if control_language_structure::source_morphosyntax::unique_feature(&profile,"Person").as_deref()==Some("1")&&control_language_structure::source_morphosyntax::unique_feature(&profile,"Number").as_deref()!=Some("Plur"){return Ok(Some(json!({"actualOriginalOwnerSubject":n,"actualIndependentSourceMorphology":profile})));}}}}
 Ok(None)
}
struct Lexicon{english:control_language_structure::lexical_knowledge::Bank,inter:control_language_structure::interlingual_bank::Bank,anchors:BTreeMap<(String,String),BTreeSet<String>>,forms:BTreeMap<(String,String,String),BTreeSet<String>>}
impl Lexicon{
 fn new(memory:u64)->Self{Self{english:control_language_structure::lexical_knowledge::Bank::new(memory/3),inter:control_language_structure::interlingual_bank::Bank::new(memory/3),anchors:BTreeMap::new(),forms:BTreeMap::new()}}
 fn senses(&mut self,language:&str,form:&str,part:&str,c:&AtomicBool)->Result<BTreeSet<String>,String>{let key=(language.into(),form.into(),part.into());if let Some(r)=self.forms.get(&key){return Ok(r.clone());}
  let ids:BTreeSet<String>=if language=="en"{self.english.original_candidates(form,part,c)?.into_keys().collect()}else{let pos=match part{"v"=>"VERB","a"=>"ADJ","r"=>"ADV",_=>"NOUN"};self.inter.english_senses(language,form,Some(pos),c)?.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect()};self.forms.insert(key,ids.clone());Ok(ids)}
 // The original source sense inventory is not only the cross-lingual
 // mapping subset. Especially in foreign reports, omitted/unmapped
 // senses are a genuine residual meaning, not proof of unambiguous affect.
 fn inventory(&mut self,language:&str,form:&str,part:&str,c:&AtomicBool)->Result<Value,String>{
  let ids=self.senses(language,form,part,c)?;
  if language=="en"{return Ok(json!({"actualOriginalConceptIds":ids,"actualOriginalSourceSenseInventoryComplete":true,"actualOriginalSourceLexicalInventory":Value::Null}));}
  let pos=match part{"v"=>"VERB","a"=>"ADJ","r"=>"ADV",_=>"NOUN"};
  let source=self.inter.source_lemma_evidence(language,form,Some(pos),c)?;let complete=source["originalSourceLemmaAttested"]==true&&source["originalUnmappedSourceSenseRows"].as_array().is_some_and(Vec::is_empty);
  Ok(json!({"actualOriginalConceptIds":ids,"actualOriginalSourceSenseInventoryComplete":complete,"actualOriginalSourceLexicalInventory":source}))
 }
 fn category(&mut self,model:&control_language_structure::StructureModel,node:&Value,part:&str,classes:&[(&str,&[&str])],memory:u64,c:&AtomicBool)->Result<BTreeMap<String,Value>,String>{
  let forms=super::source_lexical_forms::token_forms(model,node,memory)?;let mut inventories=BTreeMap::<String,Value>::new();for(lemma,witness)in &forms{let ids=self.senses(&model.language,lemma,part,c)?;if !ids.is_empty(){inventories.insert(lemma.clone(),json!({"actualOriginalSenseIds":ids,"actualSourceFormWitness":witness}));}}
  let mut result=BTreeMap::new();
  for(class,words)in classes{let k=((*class).to_owned(),part.into());let anchors=if let Some(v)=self.anchors.get(&k){v.clone()}else{let mut all=BTreeSet::new();for w in *words{all.extend(self.senses("en",w,part,c)?);}self.anchors.insert(k,all.clone());all};
   let mut evidence=vec![];for (lemma,row) in &inventories{let ids=row["actualOriginalSenseIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let exact=ids.intersection(&anchors).cloned().collect::<Vec<_>>();if !exact.is_empty(){evidence.push(json!({"actualOriginalSourceLemma":lemma,"actualSharedOriginalConceptIds":exact,"actualOriginalSourceFormEvidence":row}));}}
   if !evidence.is_empty(){result.insert((*class).into(),json!({"actualPragmaticRoleConcept":class,"actualSourceLanguage":model.language,"actualOriginalLexicalScope":span(node),"actualOriginalConceptEvidence":evidence,"actualOriginalSourceSenseAlternatives":inventories,"semanticSenseFullyDisambiguated":false,"roleMeaningNotEstablishedWithoutGrammar":true}));}
  }Ok(result)
 }
}
fn subtree(nodes:&[Value],root:u64)->Option<BTreeSet<u64>>{let mut out=BTreeSet::new();let mut queue=vec![root];while let Some(i)=queue.pop(){if !out.insert(i){return None;}for n in children(nodes,i){queue.push(id(n)?);}}Some(out)}
fn operand(n:&Value,kind:&str,concept:Value)->Option<Value>{let(a,b)=span(n)?;Some(json!({"role":kind,"originalText":text(n),"originalSpan":[a,b],"actualOriginalSourceRoleConcept":concept,"actualOriginalSourceToken":n}))}
fn phrase(nodes:&[Value],ids:&BTreeSet<u64>,original:&str)->Option<Value>{
 let mut tokens=nodes.iter().filter(|n|id(n).is_some_and(|i|ids.contains(&i))).collect::<Vec<_>>();tokens.sort_by_key(|n|span(n).map(|p|p.0));let a=span(tokens.first()?)?.0;let b=span(tokens.last()?)?.1;
 for p in tokens.windows(2){if !original.get(span(p[0])?.1..span(p[1])?.0)?.chars().all(char::is_whitespace){return None;}}
 let raw=original.get(a..b)?;Some(json!({"text":raw,"originalSpan":[a,b],"sourceSpans":tokens.iter().filter_map(|r|span(r)).map(|(a,b)|json!([a,b])).collect::<Vec<_>>(),"actualOriginalSourceTokens":tokens}))
}
fn complete(nodes:&[Value],covered:&BTreeSet<u64>)->bool{nodes.iter().all(|n|pos(n)=="PUNCT"&&!matches!(text(n),"?"|"？")||id(n).is_some_and(|i|covered.contains(&i)))}
fn adjectives(model:&control_language_structure::StructureModel,nodes:&[Value],initial:Vec<u64>,covered:&mut BTreeSet<u64>)->Option<Vec<u64>>{
 let mut agenda=initial;let mut seen=BTreeSet::new();let mut out=vec![];
 while let Some(i)=agenda.pop(){if !seen.insert(i){return None;}let n=get(nodes,i)?;if pos(n)!="ADJ"{return None;}out.push(i);covered.insert(i);
  for x in children(nodes,i){if role(x)=="conj"&&pos(x)=="ADJ"{let j=id(x)?;let markers=children(nodes,j).filter(|n|role(n)=="cc").collect::<Vec<_>>();let [marker]=markers.as_slice()else{return None;};if super::composed_scope::original_operator(&model.language,&graph_token(marker))!=Some("all"){return None;}covered.insert(id(marker)?);agenda.push(j);}
   else if neg(x){covered.insert(id(x)?);}
  }
 }out.sort_by_key(|i|get(nodes,*i).and_then(span).map(|p|p.0));Some(out)
}
fn temporal_scope(nodes:&[Value],root:u64)->&'static str{
 let mut tags=children(nodes,root).filter(|n|matches!(role(n),"aux"|"cop")).map(tag).collect::<Vec<_>>();if let Some(n)=get(nodes,root){tags.push(tag(n));}
 if tags.iter().any(|t|t.contains("Mood=Cnd")||t.contains("Mood=Sub")){"conditional-or-unsettled"}
 else if tags.iter().any(|t|t.contains("Tense=Past")){"past-source-state"}
 else if tags.iter().any(|t|t.contains("Tense=Fut")){"future-source-state"}
 else if tags.iter().any(|t|t.contains("Tense=Pres")){"present-source-state"}
 else{"original-time-unresolved"}
}
fn preference(model:&control_language_structure::StructureModel,nodes:&[Value],root:&Value,owner:&Value,original:&str,lex:&mut Lexicon,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 if pos(root)!="VERB"{return Ok(None);}let Some(rid)=id(root)else{return Ok(None);};
 let operator=lex.category(model,root,"v",&[("explicit-preference",&["prefer"]),("explicit-desire",&["want","wish","desire","like"])],memory,c)?;if operator.is_empty(){return Ok(None);}
 let objects=children(nodes,rid).filter(|n|role(n)=="obj"&&matches!(pos(n),"NOUN"|"PROPN")).collect::<Vec<_>>();let [object]=objects.as_slice()else{return Ok(None);};let Some(oid)=id(object)else{return Ok(None);};
 let scope=lex.category(model,object,"n",&[("answer",&["answer","reply","response"]),("explanation",&["explanation","justification","reasoning"]),("speech-delivery",&["speech","speaking","voice"])],memory,c)?;
 let Some((scope_name,scope_evidence))=scope.iter().next().filter(|_|scope.len()==1)else{return Ok(None);};
 let Some(owner_token)=owner.get("actualOriginalOwnerSubject")else{return Ok(None);};let Some(owner_id)=id(owner_token)else{return Ok(None);};
 let mut covered=BTreeSet::from([rid,oid,owner_id]);let Some((root_negative,negative))=negative_scope(model,nodes,rid,memory)?else{return Ok(None);};covered.extend(negative.iter().filter_map(id));let mut qualifiers=vec![];let mut standing_temporal=false;let mut scope_specific=false;
 for n in children(nodes,rid){if id(n).is_some_and(|i|covered.contains(&i)){continue;}
  else if role(n)=="advmod"&&pos(n)=="ADV"{let Some(ids)=id(n).and_then(|i|subtree(nodes,i))else{return Ok(None);};let Some(mut q)=phrase(nodes,&ids,original)else{return Ok(None);};let recurrent=lex.category(model,n,"r",&[("recurrence",&["always","generally","usually","habitually"])],memory,c)?;standing_temporal|=recurrent.contains_key("recurrence");q["actualTemporalScopeEvidence"]=json!(recurrent);qualifiers.push(q);covered.extend(ids);}
  else if role(n)=="aux"&&pos(n)=="AUX"&&!tag(n).contains("Mood=Cnd"){covered.insert(id(n).unwrap_or(0));}
 }
 for n in children(nodes,oid){if role(n)=="det"&&pos(n)=="DET"{covered.insert(id(n).unwrap_or(0));scope_specific|=tag(n).contains("PronType=Dem")||tag(n).contains("Poss=Yes");}}
 let initial=children(nodes,oid).filter(|n|role(n)=="amod"&&pos(n)=="ADJ").filter_map(id).collect::<Vec<_>>();
 let Some(descriptors)=adjectives(model,nodes,initial,&mut covered)else{return Ok(None);};if descriptors.is_empty(){return Ok(None);}
 let classes=STYLE.iter().filter(|(d,_,_)|d.starts_with("speech-")==(*scope_name=="speech-delivery")).map(|(d,v,a)|(format!("{d}:{v}"),*a)).collect::<Vec<_>>();let refs=classes.iter().map(|(a,b)|(a.as_str(),*b)).collect::<Vec<_>>();
 let mut dim=BTreeMap::<String,Value>::new();let mut operands=vec![];
 for id in descriptors{let Some(n)=get(nodes,id)else{return Ok(None);};let found=lex.category(model,n,"a",&refs,memory,c)?;let Some((key,evidence))=found.iter().next().filter(|_|found.len()==1)else{return Ok(None);};let Some((dimension,value))=key.split_once(':')else{return Ok(None);};
  let Some((descriptor_negative,markers))=negative_scope(model,nodes,id,memory)?else{return Ok(None);};covered.extend(markers.iter().filter_map(id_node));if root_negative&&descriptor_negative{return Ok(None);}let negative_scope=root_negative||descriptor_negative;let force=if descriptor_negative{"desired-property-absence"}else if root_negative&&operator.contains_key("explicit-preference"){"negated-preference-no-positive-selection"}else if root_negative{"negative-desire"}else{"positive-preference"};let row=json!({"dimension":dimension,"value":value,"negativePreference":negative_scope,"actualPreferenceForce":force,"actualOriginalDescriptor":text(n),"actualOriginalDescriptorSpan":span(n),"descriptorLexicalEvidence":evidence});
  if dim.get(dimension).is_some_and(|r|r["value"]!=value||r["negativePreference"]!=negative_scope){return Ok(None);}dim.insert(dimension.into(),row);if let Some(role)=operand(n,"communication-style-property",evidence.clone()){operands.push(role);}
  for adj in children(nodes,id).filter(|r|role(r)=="advmod"&&!neg(r)&&pos(r)=="ADV"){if id_node(adj).is_some_and(|i|covered.contains(&i)){continue;}let Some(ids)=id_of_subtree(nodes,adj)else{return Ok(None);};let Some(q)=phrase(nodes,&ids,original)else{return Ok(None);};covered.extend(ids);qualifiers.push(q);}
 }
 if !complete(nodes,&covered){return Ok(None);}
 let tense=temporal_scope(nodes,rid);let historical=matches!(tense,"past-source-state"|"future-source-state"|"conditional-or-unsettled");
 // A bare generic speech-delivery object is comparable to plural generic
 // answers. A demonstrative/possessive/specific utterance remains local,
 // and a desire is not silently promoted to a standing preference.
 let generic_speech=scope_name=="speech-delivery"&&!children(nodes,oid).any(|n|role(n)=="det"||role(n)=="nmod:poss");
 let standing=!historical&&operator.contains_key("explicit-preference")&&!operator.contains_key("explicit-desire")&&!scope_specific&&(tag(object).contains("Number=Plur")||standing_temporal||generic_speech);
 let dimensions=dim.into_values().collect::<Vec<_>>();let first=&dimensions[0];if let Some(v)=operand(owner_token,"explicit-owner-speaker",owner.clone()){operands.insert(0,v);}if let Some(v)=operand(object,"communication-scope",scope_evidence.clone()){operands.push(v);}
 Ok(Some(json!({"act":"communication-preference","scope":scope_name,"dimension":first["dimension"],"value":first["value"],"negativePreference":first["negativePreference"],"actualPreferenceDimensions":dimensions,"actualPreferenceLifetime":if historical{"historical-or-prospective-source-preference"}else if standing{"standing-source-preference"}else{"current-turn-only"},"actualOriginalPreferenceTemporalScope":tense,"actualStandingPreferenceSourceEstablished":standing,"actualOriginalPreferenceOperator":operator,"sourcePreferencePredicate":text(root),"sourceDescriptorSpan":first["actualOriginalDescriptorSpan"],"descriptorLexicalEvidence":first["descriptorLexicalEvidence"],"actualOriginalPreferenceQualifiers":qualifiers,"actualOriginalNegativeScopeTokens":negative,"actualPragmaticRoleOperands":operands,"actualAllOriginalSourceTokensCovered":true,"explicitFirstPersonPreference":true,"newExternalPermission":false})))
}
fn id_of_subtree(nodes:&[Value],n:&Value)->Option<BTreeSet<u64>>{subtree(nodes,id(n)?)}
fn report(model:&control_language_structure::StructureModel,nodes:&[Value],root:&Value,owner:&Value,original:&str,contract:&Value,lex:&mut Lexicon,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let Some(rid)=id(root)else{return Ok(None);};let Some(owner_token)=owner.get("actualOriginalOwnerSubject")else{return Ok(None);};let Some(owner_id)=id(owner_token)else{return Ok(None);};
 let mut covered=BTreeSet::from([rid,owner_id]);let mut report_operator=Value::Null;
 let initial=if pos(root)=="ADJ"&&children(nodes,rid).any(|n|role(n)=="cop"){vec![rid]}else if pos(root)=="VERB"{
  let experience=lex.category(model,root,"v",&[("reported-sensation",&["feel","experience","sense"])],memory,c)?;if experience.is_empty(){return Ok(None);}report_operator=json!(experience);
  children(nodes,rid).filter(|n|matches!(role(n),"xcomp"|"ccomp")&&pos(n)=="ADJ").filter_map(id).collect::<Vec<_>>()
 }else{return Ok(None);};
 let Some(descriptors)=adjectives(model,nodes,initial,&mut covered)else{return Ok(None);};if descriptors.is_empty(){return Ok(None);}
 let classes=AFFECT.iter().map(|(v,a)|(*v,*a)).collect::<Vec<_>>();let mut properties=vec![];let mut qualifiers=vec![];let mut operands=vec![];let Some((root_negative,root_markers))=negative_scope(model,nodes,rid,memory)?else{return Ok(None);};covered.extend(root_markers.iter().filter_map(id));let mut conditional=false;
 if let Some(v)=operand(owner_token,"explicit-owner-speaker",owner.clone()){operands.push(v);}
 for n in children(nodes,rid){if matches!(role(n),"cop"|"aux")&&pos(n)=="AUX"{covered.insert(id(n).unwrap_or(0));}}
 for did in descriptors.iter().copied(){let Some(n)=get(nodes,did)else{return Ok(None);};let categories=lex.category(model,n,"a",&classes,memory,c)?;
  let raw_forms=super::source_lexical_forms::token_forms(model,n,memory)?;let mut original=vec![];for(form,form_evidence)in &raw_forms{
   let mut inventory=lex.inventory(&model.language,form,"a",c)?;let attested=inventory["actualOriginalSourceLexicalInventory"]["originalSourceLemmaAttested"]==true;
   if inventory["actualOriginalConceptIds"].as_array().is_some_and(|v|!v.is_empty())||attested{inventory["actualOriginalSourceLemma"]=json!(form);inventory["actualOriginalFormEvidence"]=form_evidence.clone();original.push(inventory);}
  }
  // An explicit first-person sensation/report can retain any actual source
  // property inventory, including meanings outside a predefined affect
  // category. Ordinary unqualified copular facts still use common
  // cognition, not an emotion-specific interception.
  if original.is_empty()||categories.is_empty()&&report_operator.is_null(){return Ok(None);}
  let Some((descriptor_negative,markers))=negative_scope(model,nodes,did,memory)?else{return Ok(None);};covered.extend(markers.iter().filter_map(id_node));if did!=rid&&root_negative&&descriptor_negative{return Ok(None);}let negative=root_negative||descriptor_negative;
  let all=original.iter().flat_map(|v|v["actualOriginalConceptIds"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect::<BTreeSet<_>>();let source_complete=original.iter().all(|v|v["actualOriginalSourceSenseInventoryComplete"]==true);
  let chosen=if source_complete&&!all.is_empty()&&categories.len()==1{let (name,category)=categories.iter().next().unwrap();let mapped=category["actualOriginalConceptEvidence"].as_array().into_iter().flatten().flat_map(|v|v["actualSharedOriginalConceptIds"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect::<BTreeSet<_>>();all.is_subset(&mapped).then(||name.clone())}else{None};
  let evidence=json!({"actualOriginalDescriptorConcepts":original,"actualOriginalCompleteDescriptorInventory":source_complete,"actualCompetingAffectCategories":categories,"actualSelectedAffectCategory":chosen,"actualCategoryNeverSubstitutesForOriginalSourceProperty":true,"actualNoInferredPrivateState":true});
  let row=json!({"sourceDescriptor":text(n),"sourceDescriptorSpan":span(n),"negativeReport":negative,"affectCategory":chosen,"descriptorLexicalEvidence":evidence});properties.push(row);if let Some(v)=operand(n,"owner-reported-state-property",evidence){operands.push(v);}
 }
 let mut scope_heads=BTreeSet::from([rid]);scope_heads.extend(descriptors.iter().copied());
 for id in scope_heads{for n in children(nodes,id){let Some(i)=id_node(n)else{continue;};if covered.contains(&i){continue;}if matches!(role(n),"cop"|"aux")&&pos(n)=="AUX"{covered.insert(i);continue;}
  if !matches!(role(n),"obl"|"advmod"|"advcl"){continue;}let Some(ids)=subtree(nodes,i)else{return Ok(None);};let Some(mut q)=phrase(nodes,&ids,original)else{return Ok(None);};q["actualQualifierAttachmentRole"]=json!(role(n));
  // Preserve the actual matrix/descriptor attachment; identical qualifier
  // wording on another coordinated property is not the same scope.
  q["actualQualifierAttachmentScope"]=json!(if id==rid&&descriptors.contains(&rid)&&descriptors.len()>1{"matrix-or-root-property-unresolved"}else if descriptors.contains(&id){"exact-source-property"}else{"matrix-report"});
  q["actualQualifierPropertySpan"]=if descriptors.contains(&id){json!(get(nodes,id).and_then(span))}else{Value::Null};
  if role(n)=="advcl"{let Some(edge)=contract["originalStructuralScopeGraph"]["scopeEdges"].as_array().into_iter().flatten().find(|r|r["childClauseTokenId"].as_u64()==Some(i))else{return Ok(None);};let operators=edge["originalOperatorMarkers"].as_array().into_iter().flatten().flat_map(|r|r["candidateOperatorMeanings"].as_array().into_iter().flatten()).filter_map(Value::as_str).collect::<BTreeSet<_>>();if operators.is_empty()||operators.iter().any(|v|v.contains("unclassified")||v.contains("unresolved")){return Ok(None);}conditional|=operators.iter().any(|v|v.contains("condition")||v.contains("hypothetical"));q["actualSourceQualifierScopeRelation"]=edge.clone();q["actualSourceOperatorMeaningAlternatives"]=json!(operators);}
  if q["actualOriginalSourceTokens"].as_array().into_iter().flatten().any(|t|matches!(text(t),"?"|"？")||tag(t).contains("Mood=Imp")||tag(t).contains("PronType=Int")){return Ok(None);}
  operands.push(json!({"role":"explicit-owner-source-qualifier","originalText":q["text"],"originalSpan":q["originalSpan"],"actualOriginalSourceRoleConcept":q}));qualifiers.push(q);covered.extend(ids);
 }}
 if !complete(nodes,&covered){return Ok(None);}let first=&properties[0];
 Ok(Some(json!({"act":"owner-reported-state","sourceDescriptor":first["sourceDescriptor"],"sourceDescriptorSpan":first["sourceDescriptorSpan"],"affectCategory":first["affectCategory"],"descriptorLexicalEvidence":first["descriptorLexicalEvidence"],"actualReportedStateProperties":properties,"actualSourceReportOperator":report_operator,"qualifiers":qualifiers,"actualReportedStateConditional":conditional,"actualOriginalReportedTemporalScope":temporal_scope(nodes,rid),"actualOriginalOwnerSpeechSubject":owner,"actualPragmaticRoleOperands":operands,"actualAllOriginalSourceTokensCovered":true,"explicitFirstPersonReport":true,"inferredPrivateMentalState":false,"medicalAssessment":false})))
}
fn id_node(n:&Value)->Option<u64>{id(n)}
fn matrix_in_quotation(original:&str,root:&Value)->bool{
 let Some((at,_))=span(root)else{return true;};let mut open=None::<char>;
 for(i,ch)in original.char_indices(){if i>=at{break;}if let Some(close)=open{if ch==close{open=None;}continue;}open=match ch{'"'=>Some('"'),'“'=>Some('”'),'«'=>Some('»'),'„'=>Some('“'),'「'=>Some('」'),'『'=>Some('』'),_=>None};}
 open.is_some()
}
fn read_contract(model:&control_language_structure::StructureModel,contract:&Value,original:&str,lex:&mut Lexicon,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let Some(nodes)=contract["sourceTokens"].as_array()else{return Ok(None);};let mut ordered=nodes.iter().collect::<Vec<_>>();ordered.sort_by_key(|n|span(n).map(|p|p.0));let mut end=0;
 for n in &ordered{let Some((a,b))=span(n)else{return Ok(None);};if a<end||original.get(a..b)!=Some(text(n))||!original.get(end..a).is_some_and(|v|v.chars().all(char::is_whitespace)){return Ok(None);}end=b;}
 if !original.get(end..).is_some_and(|v|v.chars().all(char::is_whitespace)){return Ok(None);}
 let roots=nodes.iter().filter(|r|head(r)==Some(0)).collect::<Vec<_>>();let [root]=roots.as_slice()else{return Ok(None);};let Some(rid)=id(root)else{return Ok(None);};if matrix_in_quotation(original,root){return Ok(None);}
 if nodes.iter().any(|n|matches!(text(n),"?"|"？")||tag(n).contains("Mood=Int")||head(n)==Some(rid)&&tag(n).contains("PronType=Int"))||tag(root).contains("Mood=Imp"){return Ok(None);}
 let Some(owner)=owner_subject(model,nodes,rid,memory)?else{return Ok(None);};
 let Some(mut found)=(if let Some(v)=preference(model,nodes,root,&owner,original,lex,memory,c)?{Some(v)}else{report(model,nodes,root,&owner,original,contract,lex,memory,c)?})else{return Ok(None);};
 found["sourceOwnerSpan"]=json!(span(&owner["actualOriginalOwnerSubject"]));found["actualOriginalOwnerSubjectEvidence"]=owner;found["nativeStructureModelRevision"]=json!(model.revision);found["actualNativePragmaticSourceLanguage"]=json!(model.language);found["originalStructuralRoleEvidence"]=json!(nodes);found["sourceObligationContract"]=contract.clone();Ok(Some(found))
}
pub(super) fn acquire(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if !super::turn_synthesis::live_expression_source(s,&s.source)||!s.meaning.is_null(){return Ok(None);}let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/3<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(None);}
 let selection=super::automatic_language::candidates(s,grant)?;let source_language=super::super::source_requested_operation::language_for_structure(s,grant)?;
 let mut languages=selection.languages.clone();if !languages.contains(&source_language){languages.push(source_language);}if selection.explicit{languages.retain(|l|l.as_str()==s.language.split(['-','_']).next().unwrap_or(""));}
 let mut readings=BTreeMap::<String,Vec<Value>>::new();let mut lex=Lexicon::new(memory);
 for language in languages{if !matches!(language.as_str(),"en"|"fr"|"de"|"ja"){continue;}
  let model=if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)}}else{match control_language_structure::multilingual_pack::get(&language,memory){Ok(Some(p))=>&p.model,Ok(None)=>continue,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)}};
  let already=super::super::source_requested_operation::cached_current_contract(s).filter(|r|r["sourceStructureRevision"]==model.revision).cloned();
  let contract=if let Some(v)=already{v}else{
   let tags=control_language_structure::source_token_tag_evidence(model,&s.text,memory/4,c)?;
   let mut possible=tags["actualSourceTokenTagEvidence"].as_array().into_iter().flatten().any(|n|{let row=&n["actualFirstPersonSingularCandidate"];row["actualCandidateSharesPrimaryPartOfSpeech"]==true&&row["actualNativeScore"].as_i64().unwrap_or(0)>0||row["actualCandidateTiedPrimary"]==true});if !possible&&language=="fr"{if let Some(pack)=control_language_structure::multilingual_pack::get("fr",memory)?{for n in tags["actualSourceTokenTagEvidence"].as_array().into_iter().flatten(){let t=n["actualPrimarySourceTag"].as_str().unwrap_or("");if !t.starts_with("PRON"){continue;}let token=json!({"surface":n["surface"],"tag":t,"partOfSpeech":"PRON","byteSpan":n["byteSpan"],"relation":""});if let Ok(Some(profile))=control_language_structure::source_morphosyntax::token_profiles(pack,&token,memory/8){if control_language_structure::source_morphosyntax::unique_feature(&profile,"Person").as_deref()==Some("1")&&control_language_structure::source_morphosyntax::unique_feature(&profile,"Number").as_deref()!=Some("Plur"){possible=true;break;}}}}}
   if !possible{continue;}
   super::super::source_requested_operation::request_contract(s,model,memory,c)?
  };
  let first=read_contract(model,&contract,&s.text,&mut lex,memory,c)?;
  // Competing structural readings are examined only for an actual source
  // pragmatic candidate, rather than rerunning the full dependency lattice
  // for every unrelated ordinary request.
  let Some(candidate)=first else{continue;};let mut local=vec![candidate];
  let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,c)?;
  for row in lattice["hypotheses"].as_array().into_iter().flatten(){let Ok(v)=control_language_structure::objective::source_contract_from_graph(model,&s.text,&row["graph"],&Value::Null)else{continue;};if let Some(x)=read_contract(model,&v,&s.text,&mut lex,memory,c)?{local.push(x);}}
  for row in local{let dimensions=row["actualPreferenceDimensions"].as_array().into_iter().flatten().map(|r|json!([r["dimension"],r["value"],r["negativePreference"],r["actualPreferenceForce"],r["actualOriginalDescriptorSpan"]])).collect::<Vec<_>>();let properties=row["actualReportedStateProperties"].as_array().into_iter().flatten().map(|r|json!([r["sourceDescriptor"],r["sourceDescriptorSpan"],r["negativeReport"],r["affectCategory"]])).collect::<Vec<_>>();let qualifier_identity=row["qualifiers"].as_array().into_iter().flatten().chain(row["actualOriginalPreferenceQualifiers"].as_array().into_iter().flatten()).map(|r|json!([r["originalSpan"],r["actualQualifierAttachmentRole"],r["actualSourceOperatorMeaningAlternatives"]])).collect::<Vec<_>>();let key=json!([row["act"],row["scope"],dimensions,row["actualPreferenceLifetime"],row["actualOriginalPreferenceTemporalScope"],properties,row["actualReportedStateConditional"],row["actualOriginalReportedTemporalScope"],qualifier_identity,language]).to_string();readings.entry(key).or_default().push(row);}
 }
 if readings.len()!=1{return Ok(None);}let rows=readings.into_values().next().unwrap();let mut meaning=rows[0].clone();meaning["actualOriginalPragmaticStructuralAlternatives"]=json!(rows.iter().map(|r|json!({"actualSourceLanguage":r["actualNativePragmaticSourceLanguage"],"actualSourceStructureRevision":r["nativeStructureModelRevision"],"actualOriginalScopeDigest":digest("control.source-pragmatic-role-alternative",&r["actualPragmaticRoleOperands"]).ok()})).collect::<Vec<_>>());meaning["actualSourceLanguageSelectionEvidence"]=selection.evidence;Ok(Some(meaning))
}
