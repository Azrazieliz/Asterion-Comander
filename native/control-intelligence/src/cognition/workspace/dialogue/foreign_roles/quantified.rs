//! Native multilingual quantifier scope from actual UD morphology and
//! original lexical source classes. Quantified roles are binders, never
//! entities whose literal name happens to contain a determiner.
use super::*;
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn tag(n:&Value)->&str{n["tag"].as_str().unwrap_or("")}
fn rel(n:&Value)->&str{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
pub(super) fn operator(n:&Value)->Option<&'static str>{
 if !matches!(n["partOfSpeech"].as_str(),Some("DET"|"PRON")){return None;}
 if tag(n).contains("PronType=Tot"){Some("all")}else if tag(n).contains("PronType=Neg"){Some("no")}else{None}
}
fn children(nodes:&[Value],root:u64)->impl Iterator<Item=&Value>{nodes.iter().filter(move|n|n["head"].as_u64()==Some(root))}
fn lexical_classes(pack:&control_language_structure::multilingual_pack::Pack,word:&str,bank:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<Vec<(String,Value)>,String>{
 let surface=word.to_lowercase();let mut forms:BTreeSet<String>=pack.model.semantic.as_ref().map(|m|m.lemmas(&surface).into_iter().collect()).unwrap_or_default();if forms.is_empty(){forms.insert(surface.clone());}
 let mut result=vec![];for form in forms{let senses=match bank.english_senses(&pack.model.language,&form,Some("NOUN"),cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_SOURCE")=>vec![],Err(e)=>return Err(e)};if !senses.is_empty(){result.push((format!("{}:class:{form}",pack.model.language),json!({"actualOriginalClassLemma":form,"originalNominalSurface":surface,"actualOriginalInterlingualConcepts":senses,"sourceClassNotTranslation":true})));}}
 Ok(result)
}
fn reading(s:&Interaction,pack:&control_language_structure::multilingual_pack::Pack,g:&Value,rank:usize,bank:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(vec![]);};let Some(root)=nodes.iter().find(|n|n["head"]==0&&matches!(n["partOfSpeech"].as_str(),Some("VERB"|"ADJ"|"NOUN")))else{return Ok(vec![]);};let Some(rid)=id(root)else{return Ok(vec![]);};
 let quantifiers=nodes.iter().filter_map(|n|operator(n).map(|op|(n,op))).collect::<Vec<_>>();let [(marker,op)]=quantifiers.as_slice()else{return Ok(vec![]);};
 let Some(qid)=id(marker)else{return Ok(vec![]);};if rel(marker)!="det"||children(nodes,qid).next().is_some(){return Ok(vec![]);}
 let Some(noun)=nodes.iter().find(|n|n["id"]==marker["head"]&&n["partOfSpeech"]=="NOUN")else{return Ok(vec![]);};let Some(nid)=id(noun)else{return Ok(vec![]);};
 let passive=control_language_structure::role_normalization::present_passive(&pack.model,g,&s.text);let slot=if let Some(shape)=&passive{if nid==shape.agent{0}else if nid==shape.patient{1}else{return Ok(vec![]);}}else if noun["head"]==rid&&rel(noun)=="nsubj"{0}else if noun["head"]==rid&&rel(noun)=="obj"{1}else{return Ok(vec![]);};
 // Non-intersective modifiers and embedded relatives must not be erased.
 // The explicit agent marker remains part of the original passive frame.
 if children(nodes,nid).any(|n|id(n)!=Some(qid)&&passive.as_ref().is_none_or(|shape|id(n)!=Some(shape.case))){return Ok(vec![]);}
 let Some(word)=noun["surface"].as_str()else{return Ok(vec![]);};let classes=lexical_classes(pack,word,bank,cancel)?;if classes.is_empty(){return Ok(vec![]);}
 let mut projected=g.clone();projected["tokens"]=json!(nodes.iter().filter(|n|id(n)!=Some(qid)).collect::<Vec<_>>());
 let ask=s.text.trim_end().ends_with(['?','？']);let copular=root["partOfSpeech"]!="VERB";if copular&&slot!=0{return Ok(vec![]);}
 let rows=if copular{interlingual_class::derive(s,&pack.model.language,pack,&projected,bank,cancel)?}else{derive_force(s,&s.text,&pack.model.language,pack,&projected,rank,ask)};
 let past=tag(root).contains("Tense=Past")||children(nodes,rid).any(|n|rel(n)=="cop"&&tag(n).contains("Tense=Past"));let binder=json!({"var":format!("source_quantified_{nid}")});let mut result=vec![];
 for row in rows{let Some(v)=row["meaning"]["atoms"].as_array().and_then(|v|v.first())else{continue;};let Ok(mut head)=decode::<Atom>(v,"original multilingual quantified relation")else{continue;};let mut source=if copular{let mut evidence=row["meaning"]["originalForeignClassEvidence"].clone();evidence["sourceLemma"]=evidence["classLemma"].clone();evidence}else{row["sourceEvidence"].clone()};
 if !copular{source["sourceLexicalPart"]=json!("VERB");}
 if head.arguments.len()!=2||head.arguments.iter().any(|a|!a.is_string())||source[if slot==0{"sourceSubjectSpan"}else{"sourceObjectSpan"}]!=noun["byteSpan"]{continue;}
  // Negative concord is not assumed to be parity.
  if *op=="no"&&head.negative{continue;}head.arguments[slot]=binder.clone();if *op=="no"{head.negative=true;}
  for (label,evidence) in &classes{let premise=Atom{predicate:"be".into(),arguments:vec![binder.clone(),json!(label)],negative:false};if premise.validate(false).is_err()||head.validate(false).is_err(){continue;}
   result.push(json!({"quantifier":op,"premises":[premise],"conclusion":head,"quantifierScope":{"boundVariable":binder,"quantifierOperatorNegated":false,"quantifierNegatesConclusion":*op=="no","restrictiveNegationPreserved":true,"originalQuantifierSpan":marker["byteSpan"],"originalQuantifierMorphology":tag(marker),"originalClassSpan":noun["byteSpan"],"sourceRoleSlot":slot,"originalVoiceRoleAlternation":passive.as_ref().map(|shape|&shape.evidence)},"sourceClassAndRelativeEvidence":evidence,"actualForeignRoleEvidence":source,"sourceStructureRevision":pack.model.revision,"sourceDependencyWitness":g,"completeSourceCoverage":true,"rangeRestricted":true,"converseInferred":false,"existentialWitnessInvented":false,"temporalScope":{"past":past,"evaluationTime":s.time,"timeEstablished":!past||s.time.is_some()}}));
  }
 }Ok(result)
}
pub(super) fn begin(s:&mut Interaction,selection:&automatic_language::Selection,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}
 let mut interpretations=BTreeMap::new();for lang in selection.languages.iter().filter(|l|matches!(l.as_str(),"fr"|"de")){
  let pack=match control_language_structure::multilingual_pack::get(lang,memory){Ok(Some(v))=>v,Ok(None)=>continue,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};
  let direct=control_language_structure::analyze(&pack.model,&s.text,memory,cancel)?;
  // Cheap exact morphology gate avoids a lattice on unrelated utterances.
  if !direct["tokens"].as_array().is_some_and(|v|v.iter().any(|n|operator(n).is_some())){continue;}
  let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/2);
  let alternatives=control_language_structure::joint_structure::analyze_hypotheses(&pack.model,&s.text,6,8,memory/4,cancel)?;
  for(rank,g)in std::iter::once(&direct).chain(alternatives["hypotheses"].as_array().into_iter().flatten().map(|v|&v["graph"])).enumerate(){for row in reading(s,pack,g,rank,&mut bank,cancel)?{
   let lemma=row["actualForeignRoleEvidence"]["sourceLemma"].as_str().unwrap_or("");
   let Some(witness)=automatic_language::lexical_witness(selection,lang,lemma,row["actualForeignRoleEvidence"]["sourceLexicalPart"].as_str().unwrap_or("VERB"),grant,cancel)?else{continue;};
   let key=json!([lang,row["quantifier"],row["premises"],row["conclusion"],row["temporalScope"]]).to_string();interpretations.entry(key).or_insert((lang.clone(),row,witness));
  }}
 }
 if interpretations.is_empty()||automatic_language::english_source_conflict(s,selection,grant,cancel)?{return Ok(false);}
 let languages=interpretations.values().map(|(lang,_,_)|lang.as_str()).collect::<BTreeSet<_>>();if languages.len()!=1||interpretations.len()>4{return Ok(false);}
 let language=languages.first().unwrap().to_string();let readings=interpretations.into_values().map(|(_,mut row,witness)|{row["sourceLanguageIdentification"]=witness;row}).collect::<Vec<_>>();
 let ask=s.text.trim_end().ends_with(['?','？']);if !ask&&readings.len()!=1{return Ok(false);}
 if ask{s.meaning=json!({"act":"scoped-quantified-query","composition":"asterion.control.scoped-quantified-query/1","readings":readings,"originalUtteranceSource":s.source,"allOriginalScopeReadingsRetained":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});}
 else{let row=&readings[0];if row["temporalScope"]["past"]==true{return Ok(false);}s.meaning=json!({"act":"rule","composition":"asterion.control.native-multilingual-quantified-rule/1","premises":row["premises"],"conclusion":row["conclusion"],"quantifier":row["quantifier"],"sourceQuantifiedEvidence":row,"rangeRestricted":true,"converseInferred":false,"externalEffectsAuthorized":false});}
 s.interpretations=json!(readings.iter().map(|r|json!({"sourceQuantifiedEvidence":r,"originalUtteranceSource":s.source,"quantifierScopePreserved":true})).collect::<Vec<_>>());s.language=language;s.phase="interpret".into();s.pending=None;s.blocker=Value::Null;
 experience(s,"language.native-multilingual-quantified-source-scope",1,Some(true),Value::Null);Ok(true)
}

pub(super) fn composed_readings(s:&Interaction,pack:&control_language_structure::multilingual_pack::Pack,graph:&Value,rank:usize,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/2);reading(s,pack,graph,rank,&mut bank,cancel)
}
