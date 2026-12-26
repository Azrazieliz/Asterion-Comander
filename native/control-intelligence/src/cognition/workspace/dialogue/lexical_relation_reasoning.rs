//! Lexical-semantic interpretation as a graph of competing native query
//! readings. Ordinary paraphrases can use actual original source synsets
//! and role evidence even before an owner has taught a reusable equivalence.
//! Every reading is solved independently against native current knowledge;
//! no proposed interpretation changes factual knowledge.
use super::*;
fn parse_predicate(p:&str)->Option<(&str,&str)>{
 if p.starts_with("event_")||p.starts_with("preposition:"){return None;}
 if let Some((language,lemma))=p.split_once(':').filter(|(l,w)|matches!(*l,"fr"|"de")&&!w.contains(':')){Some((language,lemma))}
 else if !p.contains(':')&&p.chars().all(|c|c.is_alphabetic()||c=='-'||c==' '){Some(("en",p))}else{None}
}
fn source_senses(language:&str,lemma:&str,english:&mut control_language_structure::lexical_knowledge::Bank,foreign:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<BTreeMap<String,Value>,String>{
 if language=="en"{let mut out=BTreeMap::new();for id in english.original_candidates(lemma,"v",cancel)?.into_keys(){if let Some(row)=english.original_concept(&id,cancel)?{out.insert(id,row);}}Ok(out)}
 else{Ok(foreign.english_senses(language,lemma,Some("VERB"),cancel)?.into_iter().filter_map(|r|Some((r["englishSourceSynset"].as_str()?.to_owned(),r))).collect())}
}
fn role_evidence(language:&str,lemma:&str,arity:usize,id:&str,english:&mut control_language_structure::lexical_knowledge::Bank,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if language=="en"{
  let r=english.lookup(lemma,Some("VERB"),"",cancel)?;
  return Ok(r["senses"].as_array().into_iter().flatten().find(|r|r["lexicalSense"]["synset"]==id&&r["lexicalSense"]["subcat"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|v|if arity==2{v.starts_with("vt")}else{v.starts_with("vi")})).cloned());
 }
 if arity!=2{return Ok(None);}let pack=match control_language_structure::multilingual_pack::get(language,memory){Ok(Some(v))=>v,Ok(None)=>return Ok(None),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let count=pack.surface["rootTransitivePredicates"][lemma].as_u64().unwrap_or(0);if count==0{return Ok(None);}
 Ok(Some(json!({"sourceLanguage":language,"sourceLexicalLemma":lemma,"actualIndependentTransitiveRoleObservations":count,"sourceFitSha256":pack.surface["fitSha256"]})))
}
fn direct(s:&Interaction,q:&Atom)->bool{s.knowledge.beliefs.iter().flatten().filter(|b|!b.epistemic.conditional()&&b.valid.contains(s.time)&&b.atom.predicate==q.predicate).any(|b|{let mut atom=q.clone();atom.negative=b.atom.negative;semantic::unify_atom(&atom,&b.atom,&mut Bindings::new()).unwrap_or(false)})}
fn alternatives(s:&Interaction,q:&Atom,grant:&Value,cancel:&AtomicBool,english:&mut control_language_structure::lexical_knowledge::Bank,foreign:&mut control_language_structure::interlingual_bank::Bank)->Result<Vec<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 if direct(s,q){return Ok(vec![json!({"atom":q,"exactOriginalPredicate":true,"directSourceEvidenceTookPriority":true})]);}
 let Some((language,lemma))=parse_predicate(&q.predicate)else{return Ok(vec![]);};let arity=q.arguments.len();if !(1..=2).contains(&arity){return Ok(vec![]);}
 let source=source_senses(language,lemma,english,foreign,cancel)?;if source.is_empty(){return Ok(vec![]);}
 let known=s.knowledge.beliefs.iter().flatten().filter(|b|!b.epistemic.conditional()&&b.valid.contains(s.time)&&b.atom.arguments.len()==arity&&b.atom.predicate!=q.predicate).map(|b|b.atom.predicate.as_str()).collect::<BTreeSet<_>>();
 let mut out=BTreeMap::new();for predicate in known.into_iter().take(128){if cancel.load(Ordering::Acquire){break;}let Some((target_language,target_lemma))=parse_predicate(predicate)else{continue;};
  let transformed=Atom{predicate:predicate.into(),arguments:q.arguments.clone(),negative:q.negative};if !direct(s,&transformed){continue;}
  let target=source_senses(target_language,target_lemma,english,foreign,cancel)?;let mut evidence=vec![];
  for(id,original)in &source{let Some(other)=target.get(id)else{continue;};let Some(a)=role_evidence(language,lemma,arity,id,english,memory/3,cancel)?else{continue;};let Some(b)=role_evidence(target_language,target_lemma,arity,id,english,memory/3,cancel)?else{continue;};
   evidence.push(json!({"sharedOriginalSynset":id,"originalQueryLexicalSense":original,"actualKnowledgePredicateSense":other,"originalRoleWitness":a,"targetRoleWitness":b,"sameArgumentOrderProposal":true,"actualRoleEquivalenceNotEstablished":true}));
  }
  if !evidence.is_empty(){out.insert(transformed.key(),json!({"atom":transformed,"sourceOriginalAtom":q,"originalSenseCount":source.len(),"sharedSenseAndRoleWitnesses":evidence,"lexicalInterpretationCandidateOnly":true}));}
 }
 Ok(out.into_values().take(8).collect())
}
pub(super) fn explain(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if s.answers["status"]!="unknown"||s.answers["closureComplete"]!=true||!matches!(s.meaning["act"].as_str(),Some("query"|"count-query"|"alternative-query"))||s.meaning["roleEquivalenceTransfer"].is_array(){return Ok(false);}
 if grant["work"].as_u64().unwrap_or(0)<64{return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}
 let original=atoms(&s.meaning)?;if original.is_empty()||original.len()>5||original.iter().any(|a|parse_predicate(&a.predicate).is_none()){return Ok(false);}
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut foreign=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let mut combinations=vec![vec![]];let mut changed=false;
 for q in &original{let alts=alternatives(s,q,grant,cancel,&mut english,&mut foreign)?;if alts.is_empty(){return Ok(false);}changed|=alts.iter().any(|a|a["lexicalInterpretationCandidateOnly"]==true);
  let mut next=vec![];for existing in &combinations{for a in &alts{let mut extended=existing.clone();extended.push(a.clone());next.push(extended);if next.len()>12{return Ok(false);}}}combinations=next;
 }
 if !changed{return Ok(false);}
 let projection=match s.meaning["act"].as_str(){Some("count-query")=>query::Projection::DistinctCount,Some("alternative-query")=>query::Projection::GroundedAlternatives,_=>query::Projection::Bindings};
 let total=grant["work"].as_u64().unwrap_or(10000);let per=(total/combinations.len()as u64).min(8192);if per<16{return Ok(false);}
 let mut readings=vec![];let mut replies=vec![];let mut used=0u64;
 for rows in combinations{if cancel.load(Ordering::Acquire){break;}let candidate=rows.iter().map(|r|decode::<Atom>(&r["atom"],"source lexical query candidate")).collect::<Result<Vec<_>,_>>()?;
  let mut local=grant.clone();local["work"]=json!(per);let result=query::execute(&s.knowledge,&candidate,s.time,None,&local,projection,s.meaning.get("excludedBinding"),cancel)?;
  used=used.saturating_add(result["progress"]["workThisGrant"].as_u64().unwrap_or(0));
  if result["complete"]!=true||result["answer"]["closureComplete"]!=true{continue;}let proof=&result["answer"];
  if !matches!(proof["status"].as_str(),Some("supported"|"refuted"|"counted"|"alternatives"|"inconsistent")){continue;}
  let lexical=rows.iter().filter(|r|r["lexicalInterpretationCandidateOnly"]==true).map(|r|format!("{} → {}",r["sourceOriginalAtom"]["predicate"].as_str().unwrap_or(""),r["atom"]["predicate"].as_str().unwrap_or(""))).collect::<Vec<_>>().join(", ");
  let mut names=BTreeSet::new();for solution in proof["solutions"].as_array().into_iter().flatten(){for v in solution["bindings"].as_object().into_iter().flatten().map(|(_,v)|v){if let Some(name)=v.as_str(){names.insert(scoped_subject_label(s,name));}}}
  let content=if let Some(n)=proof["aggregate"]["count"].as_u64(){n.to_string()}else if !names.is_empty(){names.into_iter().collect::<Vec<_>>().join(", ")}else{proof["status"].as_str().unwrap_or("unknown").to_owned()};
  let text=match s.language.as_str(){"fr"=>format!("Si ces mots désignent les relations {lexical} : {content}."),"de"=>format!("Unter der Lesart {lexical}: {content}."),"ja"=>format!("{lexical} という解釈なら：{content}。"),_=>format!("If you mean {lexical}, the current evidence gives: {content}.")};
  replies.push(text);readings.push(json!({"originalRelationReadings":rows,"candidateQueryAtoms":candidate,"actualIndependentlySolvedProof":proof,"originalWholeConjunctionAndBindingsPreserved":true,"originalExclusions":s.meaning["excludedBinding"],"conditionalMeaningReadingOnly":true}));
 }
 if readings.is_empty(){if used>0{experience(s,"language.source-compositional-lexical-query",used,Some(false),Value::Null);}return Ok(false);}
 let suffix=match s.language.as_str(){"fr"=>"Le sens lexical est possible, mais la correspondance précise n’est pas encore établie.","de"=>"Diese lexikalische Lesart ist möglich, aber die genaue Zuordnung ist noch nicht bestätigt.","ja"=>"この語義は可能ですが、対応関係は未確定です。",_=>"This is a source-backed possible reading, not an established equivalence of the original wording."};
 let original_proof=s.answers.clone();s.answers["sourceCompositionalLexicalReadings"]=json!({"originalQuery":original,"originalUnresolvedProof":original_proof,"candidateReadings":readings,"originalMeaningNotReplaced":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":format!("{}\n{suffix}",replies.join("\n")),"basis":"source-compositional-lexical-reading"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;experience(s,"language.source-compositional-lexical-query",used.max(1),Some(true),Value::Null);Ok(true)
}
