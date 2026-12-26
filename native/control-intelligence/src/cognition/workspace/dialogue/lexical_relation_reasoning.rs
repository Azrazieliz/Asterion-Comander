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
 if language=="en"{return english.original_verb_role_witness(lemma,id,arity,cancel);}
 if arity!=2{return Ok(None);}let pack=match control_language_structure::multilingual_pack::get(language,memory){Ok(Some(v))=>v,Ok(None)=>return Ok(None),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let count=pack.surface["rootTransitivePredicates"][lemma].as_u64().unwrap_or(0);if count==0{return Ok(None);}
 Ok(Some(json!({"sourceLanguage":language,"sourceLexicalLemma":lemma,"actualIndependentTransitiveRoleObservations":count,"sourceFitSha256":pack.surface["fitSha256"]})))
}
fn direct(s:&Interaction,q:&Atom)->bool{s.knowledge.has_live_query_witness(q,s.time).unwrap_or(false)}
fn original_synset(v:&Value)->&Value{v.get("originalSynset").or_else(||v["englishOriginalConcept"].get("originalSynset")).unwrap_or(&Value::Null)}
/// Original lexical entailment is directional. A more specific observed
/// positive predicate may support a broader query under a qualified possible
/// role reading; its negation cannot refute the broader proposition, nor can
/// it establish the exhaustive count of all broader members.
fn directional_lexical_witness(source:&BTreeMap<String,Value>,target_id:&str,target:&Value,english:&mut control_language_structure::lexical_knowledge::Bank,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let mut agenda=std::collections::VecDeque::from([(target_id.to_owned(),target.clone(),Vec::<Value>::new(),BTreeSet::from([target_id.to_owned()]))]);let mut seen=BTreeSet::<String>::new();let mut out=vec![];let mut work=0;
 while let Some((id,current,path,visited))=agenda.pop_front(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: directional lexical source paths".into());}if work>=48||path.len()>=4{break;}work+=1;let concept=original_synset(&current);if concept["partOfSpeech"]!="v"{continue;}
  for relation in ["hypernym","entails"]{for next in concept[relation].as_array().into_iter().flatten().filter_map(Value::as_str){if visited.contains(next){continue;}let mut trace=path.clone();trace.push(json!({"fromOriginalSynset":id,"toOriginalSynset":next,"originalDirectedLexicalRelation":relation,"exactSourceConcept":current}));
   if let Some(original)=source.get(next){let key=json!([target_id,next]).to_string();if seen.insert(key){out.push(json!({"originalNarrowerSourceSynset":target_id,"originalBroaderQuerySynset":next,"actualDirectedLexicalRelation":relation,"actualDirectedLexicalPath":trace,"originalObservedPredicateConcept":target,"originalQueryConcept":original,"positiveImplicationOnly":true,"negativeOrExhaustiveInferenceNotLicensed":true,"causalIdentificationEstablished":false}));}continue;}
   if trace.len()<4&&agenda.len()<48{if let Some(row)=english.original_concept(next,cancel)?{let mut next_visited=visited.clone();next_visited.insert(next.into());agenda.push_back((next.into(),row,trace,next_visited));}}
  }}
 }Ok(out)
}
fn alternatives(s:&Interaction,q:&Atom,grant:&Value,cancel:&AtomicBool,english:&mut control_language_structure::lexical_knowledge::Bank,foreign:&mut control_language_structure::interlingual_bank::Bank,allow_directional:bool)->Result<Vec<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 if direct(s,q){return Ok(vec![json!({"atom":q,"sourceOriginalAtom":q,"exactOriginalPredicate":true,"directSourceEvidenceTookPriority":true})]);}
 let Some((language,lemma))=parse_predicate(&q.predicate)else{return Ok(vec![]);};let arity=q.arguments.len();if !(1..=2).contains(&arity){return Ok(vec![]);}
 // An actual earlier source-bound correction is stronger than an unreviewed
 // lexical proposal at the exact same fixed participant roles. Preserve all
 // competing local correspondences rather than selecting by answer outcome.
 if matches!(language,"fr"|"de"){let local=super::interlingual_dialogue::local_repair_candidates(s,q,cancel);if !local.is_empty(){return Ok(local.into_values().map(|(atom,witnesses)|json!({"atom":atom,"sourceOriginalAtom":q,"actualApplicableLocalOwnerCorrectionWitnesses":witnesses,"localCorrectionInterpretation":true,"lexicalInterpretationCandidateOnly":true,"globalRoleEquivalenceNotEstablished":true})).collect());}}
 let source=source_senses(language,lemma,english,foreign,cancel)?;if source.is_empty(){return Ok(vec![]);}
 let known=s.knowledge.beliefs.iter().flatten().filter(|b|!b.epistemic.conditional()&&b.valid.contains(s.time)&&b.atom.arguments.len()==arity&&b.atom.predicate!=q.predicate).map(|b|b.atom.predicate.as_str()).collect::<BTreeSet<_>>();
 let mut out=BTreeMap::new();let mut memo=BTreeMap::<(String,String),Option<Value>>::new();let mut examined=0usize;for predicate in known{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: compositional lexical meaning".into());}let Some((target_language,target_lemma))=parse_predicate(predicate)else{continue;};
  let transformed=Atom{predicate:predicate.into(),arguments:q.arguments.clone(),negative:q.negative};let exact=direct(s,&transformed);let project_foreign=language!="en"&&target_language=="en"&&arity==2;if !exact&&!project_foreign{continue;}if examined>=128{break;}examined+=1;
  let target=source_senses(target_language,target_lemma,english,foreign,cancel)?;let mut equivalent=vec![];let mut directional=vec![];
  for(id,original)in &source{let Some(other)=target.get(id)else{continue;};let Some(a)=role_evidence(language,lemma,arity,id,english,memory/3,cancel)?else{continue;};let Some(b)=role_evidence(target_language,target_lemma,arity,id,english,memory/3,cancel)?else{continue;};equivalent.push(json!({"sharedOriginalSynset":id,"originalQueryLexicalSense":original,"actualKnowledgePredicateSense":other,"originalRoleWitness":a,"targetRoleWitness":b,"sameArgumentOrderProposal":true,"actualRoleEquivalenceNotEstablished":true}));}
  if equivalent.is_empty()&&allow_directional&&!q.negative{for (target_id,original)in &target{for mut w in directional_lexical_witness(&source,target_id,original,english,cancel)?{let Some(source_id)=w["originalBroaderQuerySynset"].as_str()else{continue;};let Some(a)=role_evidence(language,lemma,arity,source_id,english,memory/3,cancel)?else{continue;};let Some(b)=role_evidence(target_language,target_lemma,arity,target_id,english,memory/3,cancel)?else{continue;};w["queryNativeRoleWitness"]=a;w["observedNativeRoleWitness"]=b;w["sameArgumentOrderProposal"]=json!(true);w["actualRoleEntailmentNotEstablished"]=json!(true);directional.push(w);}}}
  if equivalent.is_empty()&&directional.is_empty(){continue;}
  let projected=if exact{vec![(transformed,json!({"exactOriginalArgumentIdentity":true}))]}else{super::interlingual_dialogue::target_role_queries(s,q,predicate,target_language,language,foreign,english,&mut memo,cancel)?};
  for (atom,reference) in projected{let only_directional=equivalent.is_empty();if only_directional&&s.knowledge.query(&atom,s.time)?["positive"].as_array().is_none_or(Vec::is_empty){continue;}out.insert(atom.key(),json!({"atom":atom,"sourceOriginalAtom":q,"originalSenseCount":source.len(),"sharedSenseAndRoleWitnesses":equivalent,"actualDirectionalLexicalWitnesses":directional,"directionalPositiveOnly":only_directional,"sourceBoundReferenceProjection":reference,"lexicalInterpretationCandidateOnly":true}));}
 }
 Ok(out.into_values().take(8).collect())
}
/// A fixed original participant repeated across independent constraints must
/// retain the same proposed canonical identity throughout one reading.
fn compatible_participants(rows:&[Value])->bool{
 let mut fixed=BTreeMap::<String,Value>::new();let mut reverse=BTreeMap::<String,Value>::new();
 for row in rows{let Ok(original)=decode::<Atom>(&row["sourceOriginalAtom"],"source compositional participant")else{return false;};let Ok(mapped)=decode::<Atom>(&row["atom"],"target compositional participant")else{return false;};
  let language=parse_predicate(&original.predicate).map(|(lang,_)|lang).unwrap_or("");if original.arguments.len()!=mapped.arguments.len(){return false;}
  for(a,b)in original.arguments.iter().zip(&mapped.arguments){if !semantic::variables(a).is_empty(){if a!=b{return false;}continue;}
   let key=json!([language,a]).to_string();let target=json!([language,b]).to_string();
   if fixed.get(&key).is_some_and(|prior|prior!=b)||reverse.get(&target).is_some_and(|prior|prior!=a){return false;}
   fixed.insert(key,b.clone());reverse.insert(target,a.clone());
  }
 }true
}
pub(super) fn explain(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if s.answers["status"]!="unknown"||s.answers["closureComplete"]!=true||!matches!(s.meaning["act"].as_str(),Some("query"|"count-query"|"alternative-query"))||s.meaning["roleEquivalenceTransfer"].is_array(){return Ok(false);}
 if grant["work"].as_u64().unwrap_or(0)<64{return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}
 let original=atoms(&s.meaning)?;if original.is_empty()||original.len()>5||original.iter().any(|a|parse_predicate(&a.predicate).is_none()){return Ok(false);}
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut foreign=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let mut combinations=vec![vec![]];let mut changed=false;
 for q in &original{let alts=alternatives(s,q,grant,cancel,&mut english,&mut foreign,s.meaning["act"]=="query")?;if alts.is_empty(){return Ok(false);}changed|=alts.iter().any(|a|a["lexicalInterpretationCandidateOnly"]==true);
  let mut next=vec![];for existing in &combinations{for a in &alts{let mut extended=existing.clone();extended.push(a.clone());if !compatible_participants(&extended){continue;}next.push(extended);if next.len()>12{return Ok(false);}}}combinations=next;if combinations.is_empty(){return Ok(false);}
 }
 if !changed{return Ok(false);}
 let projection=match s.meaning["act"].as_str(){Some("count-query")=>query::Projection::DistinctCount,Some("alternative-query")=>query::Projection::GroundedAlternatives,_=>query::Projection::Bindings};
 let total=grant["work"].as_u64().unwrap_or(10000);let per=(total/combinations.len()as u64).min(8192);if per<16{return Ok(false);}
 let mut readings=vec![];let mut unresolved=vec![];let mut replies=vec![];let mut used=0u64;
 for rows in combinations{if cancel.load(Ordering::Acquire){break;}let candidate=rows.iter().map(|r|decode::<Atom>(&r["atom"],"source lexical query candidate")).collect::<Result<Vec<_>,_>>()?;
  let mut local=grant.clone();local["work"]=json!(per);let result=query::execute(&s.knowledge,&candidate,s.time,None,&local,projection,s.meaning.get("excludedBinding"),cancel)?;
  used=used.saturating_add(result["progress"]["workThisGrant"].as_u64().unwrap_or(0));
  if result["complete"]!=true||result["answer"]["closureComplete"]!=true{unresolved.push(json!({"originalRelationReadings":rows,"candidateQueryAtoms":candidate,"status":"bounded-proof-incomplete","unknownIsNotFalse":true}));continue;}let proof=&result["answer"];
  if !matches!(proof["status"].as_str(),Some("supported"|"refuted"|"counted"|"alternatives"|"inconsistent")){unresolved.push(json!({"originalRelationReadings":rows,"candidateQueryAtoms":candidate,"actualIndependentlySolvedProof":proof,"status":"no-established-conclusion","unknownIsNotFalse":true}));continue;}let directed=rows.iter().any(|r|r["directionalPositiveOnly"]==true);if directed&&proof["status"]!="supported"{unresolved.push(json!({"originalRelationReadings":rows,"candidateQueryAtoms":candidate,"actualIndependentlySolvedProof":proof,"status":"directional-reading-not-affirmatively-established","unknownIsNotFalse":true}));continue;}
  let lexical=rows.iter().filter(|r|r["lexicalInterpretationCandidateOnly"]==true).map(|r|format!("{} → {}",r["sourceOriginalAtom"]["predicate"].as_str().unwrap_or(""),r["atom"]["predicate"].as_str().unwrap_or(""))).collect::<Vec<_>>().join(", ");
  let vars=original.iter().flat_map(|a|a.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>();let mut tuples=BTreeMap::<String,Value>::new();let mut labels=BTreeSet::new();for solution in proof["solutions"].as_array().into_iter().flatten(){let Some(bind)=solution["bindings"].as_object()else{continue;};if vars.iter().any(|v|!bind.contains_key(v)){continue;}let projected=vars.iter().map(|v|(v.clone(),bind.get(v).cloned().unwrap_or(Value::Null))).collect::<BTreeMap<_,_>>();if projected.is_empty(){continue;}let value=json!(projected);let text=projected.iter().map(|(k,v)|{let label=v.as_str().map(|name|scoped_subject_label(s,name)).unwrap_or_else(||v.to_string());if vars.len()==1{label}else{format!("{k}: {label}")}}).collect::<Vec<_>>().join("; ");tuples.entry(value.to_string()).or_insert(value);labels.insert(text);}
  let content=if let Some(n)=proof["aggregate"]["count"].as_u64(){n.to_string()}else if !labels.is_empty(){labels.into_iter().collect::<Vec<_>>().join(if vars.len()==1{", "}else{" | "})}else{match (s.language.as_str(),proof["status"].as_str().unwrap_or("unknown")){("fr","supported")=>"la relation est étayée par les éléments disponibles",("fr","refuted")=>"les éléments disponibles la contredisent",("fr","inconsistent")=>"les éléments disponibles se contredisent",("de","supported")=>"die verfügbaren Belege stützen diese Beziehung",("de","refuted")=>"die verfügbaren Belege widersprechen dieser Beziehung",("de","inconsistent")=>"die verfügbaren Belege widersprechen sich",("ja","supported")=>"利用できる根拠がこの関係を支持します",("ja","refuted")=>"利用できる根拠はこの関係に反します",("ja","inconsistent")=>"利用できる根拠が矛盾しています",(_,"supported")=>"the available evidence supports that relation",(_,"refuted")=>"the available evidence contradicts that relation",(_,"inconsistent")=>"the available evidence is conflicting",_=>"an answer remains unestablished"}.to_owned()};
  let text=match s.language.as_str(){"fr"=>format!("Si ces mots désignent les relations {lexical} : {content}."),"de"=>format!("Unter der Lesart {lexical}: {content}."),"ja"=>format!("{lexical} という解釈なら：{content}。"),_=>format!("If you mean {lexical}, the current evidence gives: {content}.")};
  let directional_note=if directed{match s.language.as_str(){"fr"=>" Les observations sont plus spécifiques ; elles ne rendent pas la réponse générale exhaustive.","de"=>" Die Beobachtungen sind spezifischer; sie ergeben keine vollständige allgemeine Antwort.","ja"=>" これらはより具体的な観測であり、一般的な回答の網羅性は確認できません。",_=>" These are more specific observations, not an exhaustive answer to the broader reading."}}else{""};replies.push(format!("{text}{directional_note}"));readings.push(json!({"originalRelationReadings":rows,"candidateQueryAtoms":candidate,"actualIndependentlySolvedProof":proof,"originalWholeConjunctionAndBindingsPreserved":true,"actualDistinctProjectedBindingTuples":tuples.into_values().collect::<Vec<_>>(),"independentFixedParticipantAlignmentConsistent":true,"directionalPositiveEvidenceOnly":directed,"originalExclusions":s.meaning["excludedBinding"],"conditionalMeaningReadingOnly":true}));
 }
 if readings.is_empty(){if used>0{experience(s,"language.source-compositional-lexical-query",used,Some(false),Value::Null);}return Ok(false);}
 let suffix=match s.language.as_str(){"fr"=>"Le sens lexical est possible, mais la correspondance précise n’est pas encore établie.","de"=>"Diese lexikalische Lesart ist möglich, aber die genaue Zuordnung ist noch nicht bestätigt.","ja"=>"この語義は可能ですが、対応関係は未確定です。",_=>"This is a source-backed possible reading, not an established equivalence of the original wording."};
 if !unresolved.is_empty(){let n=unresolved.len();replies.push(match s.language.as_str(){"fr"=>format!("{n} autre(s) interprétation(s) restent indéterminées."),"de"=>format!("{n} weitere Lesart(en) bleiben unbestimmt."),"ja"=>format!("他の{n}件の解釈は未確定です。"),_=>format!("{n} other possible interpretation(s) remain unresolved.")});}
 let original_proof=s.answers.clone();s.answers["sourceCompositionalLexicalReadings"]=json!({"originalQuery":original,"originalUnresolvedProof":original_proof,"candidateReadings":readings,"unresolvedCandidateReadings":unresolved,"originalMeaningNotReplaced":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":format!("{}\n{suffix}",replies.join("\n")),"basis":"source-compositional-lexical-reading"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;experience(s,"language.source-compositional-lexical-query",used.max(1),Some(true),Value::Null);Ok(true)
}
