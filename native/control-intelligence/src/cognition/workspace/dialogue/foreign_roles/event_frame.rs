//! Native multilingual finite and compound-morphology event frames.
//! Source-attested lexical forms and original dependency roles establish
//! local event identity, grammatical time/aspect, case roles and explicit
//! polarity. Negated occurrences are source descriptions, not observed
//! positive events. Every original role remains in the same event scope.
use super::*;
const SCHEMA:&str="asterion.control.native-multilingual-event-frame/1";
const PENDING:&str="pendingMultilingualSourceEvent";
fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn rel(n:&Value)->&str{n["relation"].as_str().unwrap_or("")}
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn word(n:&Value)->&str{n["surface"].as_str().unwrap_or("")}
fn feature<'a>(tag:&'a str,name:&str)->Option<&'a str>{tag.split('|').find_map(|p|p.split_once('=').filter(|(k,_)|*k==name).map(|(_,v)|v))}
fn tag(n:&Value)->&str{n["tag"].as_str().unwrap_or("")}
fn exact_span(n:&Value,text:&str)->Option<(u64,u64)>{let(a,b)=n["byteSpan"][0].as_u64().zip(n["byteSpan"][1].as_u64())?;if a>=b||text.get(a as usize..b as usize)!=Some(word(n)){return None;}Some((a,b))}
fn temporal_feature(tense:&str)->Option<&'static str>{match tense{"Pres"=>Some("present"),"Past"|"Imp"|"Pqp"=>Some("past"),"Fut"=>Some("future"),_=>None}}
fn root(g:&Value)->Option<&Value>{g["tokens"].as_array()?.iter().find(|n|n["head"]==0&&pos(n)=="VERB")}
/// Not a request keyword route. A different original grammatical shape,
/// finite tense, argument structure, or acquired interrogative role
/// requires the event representation instead of a timeless binary atom.
fn original_finite_tenses(pack:&control_language_structure::multilingual_pack::Pack,root:&Value)->BTreeSet<String>{
 if feature(tag(root),"VerbForm").is_some_and(|v|matches!(v,"Part"|"Inf"|"Ger")){return BTreeSet::new();}let surface=word(root).to_lowercase();pack.finite_source_lemmas.get(&surface).into_iter().flatten().flat_map(|lemma|pack.surface["finiteVerbForms"][lemma].as_array().into_iter().flatten()).filter(|row|row["surface"]==surface&&row["mood"]=="Ind"&&row["observations"].as_u64().unwrap_or(0)>0).filter_map(|row|row["tense"].as_str().filter(|v|temporal_feature(v).is_some()).map(str::to_owned)).collect()
}
pub(super) fn probe(pack:&control_language_structure::multilingual_pack::Pack,graph:&Value)->bool{let Some(r)=root(graph)else{return false;};let Some(i)=id(r)else{return false;};let Some(nodes)=graph["tokens"].as_array()else{return false;};let args=nodes.iter().filter(|n|n["head"].as_u64()==Some(i)&&matches!(rel(n).split(':').next().unwrap_or(""),"nsubj"|"obj"|"iobj"|"obl")).collect::<Vec<_>>();
 let compound=feature(tag(r),"VerbForm")==Some("Part")&&nodes.iter().any(|n|n["head"].as_u64()==Some(i)&&rel(n)=="aux"&&pos(n)=="AUX");
 let temporal=feature(tag(r),"Tense").is_some_and(|x|temporal_feature(x).is_some_and(|t|t!="present"))||original_finite_tenses(pack,r).iter().any(|t|temporal_feature(t).is_some_and(|v|v!="present"));
 compound||temporal||args.len()!=2||args.iter().any(|n|matches!(rel(n),"obl:tmod"|"obl:loc"|"iobj"))||nodes.iter().any(|n|n["head"].as_u64()==Some(i)&&rel(n)=="advmod"&&feature(tag(n),"PronType")==Some("Int"))
}
pub(super) fn explicit_nonpresent(pack:&control_language_structure::multilingual_pack::Pack,graph:&Value)->bool{root(graph).is_some_and(|r|feature(tag(r),"Tense").is_some_and(|t|temporal_feature(t).is_some_and(|v|v!="present"))||original_finite_tenses(pack,r).iter().any(|t|temporal_feature(t).is_some_and(|v|v!="present"))||feature(tag(r),"VerbForm")==Some("Part")&&graph["tokens"].as_array().is_some_and(|n|n.iter().any(|x|x["head"]==r["id"]&&rel(x)=="aux")))}
#[derive(Clone)]
struct Form{lemma:String,tense:Option<String>,signature:Value,evidence:Value}
fn attested_forms(s:&Interaction,pack:&control_language_structure::multilingual_pack::Pack,root:&Value,aux:Option<&Value>,subject:&Value,memory:u64,c:&AtomicBool)->Vec<Form>{
 let surface=word(root).to_lowercase();let t=tag(root);let mut out=vec![];
 let root_source=multilingual_references::original_token_morphology(s,root,&pack.surface);
 let subject_source=&subject["sourceParticipantWitness"]["actualSourceMorphologicalFeatures"];
 let subject_person=control_language_structure::source_morphosyntax::unique_feature(subject_source,"Person").or_else(||if subject["sourceParticipantWitness"]["sourceHeadTag"].as_str().is_some_and(|t|t.starts_with("NOUN")||t.starts_with("PROPN")){Some("3".into())}else{None});
 let subject_number=control_language_structure::source_morphosyntax::unique_feature(subject_source,"Number");
 let agreement=|p:&str,n:&str|subject_person.as_ref().is_none_or(|v|p=="_"||p.split(',').any(|p|p==v.as_str()))&&subject_number.as_ref().is_none_or(|v|n=="_"||n.split(',').any(|n|n==v.as_str()));
 if let Some(aux)=aux{
  if feature(t,"VerbForm")!=Some("Part")||rel(aux)!="aux"||pos(aux)!="AUX"||feature(tag(aux),"VerbForm")!=Some("Fin")||feature(tag(aux),"Mood")!=Some("Ind")||feature(tag(aux),"VerbType")==Some("Mod"){return out;}
  let aux_source=multilingual_references::original_token_morphology(s,aux,&pack.surface);
  // Independently acquired full source AUX/participle features recover
  // actual grammatical anterior/past/future signatures omitted by compact
  // predictive tags. Competing source forms remain distinct.
  if let(Some(r),Some(a))=(root_source.as_ref().filter(|r|r["actualExactSourceDependencyRelation"]==true),aux_source.as_ref().filter(|r|r["actualExactSourceDependencyRelation"]==true)){
   let mut seen=BTreeSet::new();for rp in r["actualOriginalRoleCompatibleProfiles"].as_array().into_iter().flatten().filter(|p|p["features"]["VerbForm"]=="Part"&&p["features"]["Voice"]!="Pass"){let Some(lemma)=rp["lemma"].as_str()else{continue;};
    for ap in a["actualOriginalRoleCompatibleProfiles"].as_array().into_iter().flatten().filter(|p|p["features"]["VerbForm"]=="Fin"&&p["features"]["Mood"]=="Ind"&&p["features"]["Voice"]!="Pass"&&agreement(p["features"]["Person"].as_str().unwrap_or("_"),p["features"]["Number"].as_str().unwrap_or("_"))){let Some(auxiliary)=ap["lemma"].as_str()else{continue;};let aux_tense=ap["features"]["Tense"].as_str();let part_tense=rp["features"]["Tense"].as_str();let tense=if part_tense==Some("Past")&&aux_tense==Some("Pres"){Some("anterior".into())}else{aux_tense.and_then(temporal_feature).map(str::to_owned)};let signature=json!({"kind":"active-finite-auxiliary-participle","auxiliaryLemma":auxiliary,"auxiliaryTense":aux_tense,"auxiliaryMood":ap["features"]["Mood"],"participleTense":part_tense,"participleAspect":rp["features"]["Aspect"],"sourceVoice":"active"});let key=json!([lemma,signature]).to_string();if !seen.insert(key){continue;}
     out.push(Form{lemma:lemma.into(),tense,signature:signature.clone(),evidence:json!({"actualOriginalPredicateToken":root,"actualOriginalAuxiliaryToken":aux,"actualOriginalFullParticipleProfile":rp,"actualOriginalFullAuxiliaryProfile":ap,"actualOriginalParticipleSourceReceipt":r["qualification"],"actualOriginalAuxiliarySourceReceipt":a["qualification"],"actualSourceSubjectAgreement":subject_source,"actualSourceMorphologicalSignature":signature,"sourceStructureRevision":pack.model.revision,"sourceSurfaceInventoryRevision":pack.surface["revision"],"absoluteEventTimeInferred":false})});
    }
   }return out;
  }
  let Some(space)=pack.model.semantic.as_ref()else{return out;};let aform=word(aux).to_lowercase();let auxiliaries=space.lemmas(&aform).into_iter().filter(|l|space.forms.get(&aform).is_some_and(|rows|rows.iter().any(|(x,n)|x==l&&*n>0))).collect::<BTreeSet<_>>();
  let roots=space.lemmas(&surface).into_iter().filter(|l|space.forms.get(&surface).is_some_and(|rows|rows.iter().any(|(x,n)|x==l&&*n>0))).collect::<BTreeSet<_>>();
  // The actual intermediate auxiliary lemma is retained, not collapsed
  // into a guessed English tense word. Active compound morphology is
  // distinct from modal force and passive voice.
  for lemma in roots{for auxiliary in &auxiliaries{let signature=json!({"kind":"active-finite-auxiliary-participle","auxiliaryLemma":auxiliary,"auxiliaryTense":feature(tag(aux),"Tense"),"auxiliaryMood":feature(tag(aux),"Mood"),"participleTense":feature(t,"Tense"),"participleAspect":feature(t,"Aspect"),"sourceVoice":"active"});let tense=if feature(t,"Tense")==Some("Past")&&feature(tag(aux),"Tense")==Some("Pres"){Some("anterior".into())}else{None};out.push(Form{lemma:lemma.clone(),tense,signature:signature.clone(),evidence:json!({"actualOriginalPredicateToken":root,"actualOriginalAuxiliaryToken":aux,"actualOriginalParticipleLemmaCounts":space.forms.get(&surface),"actualOriginalAuxiliaryLemmaCounts":space.forms.get(&aform),"actualSourceMorphologicalSignature":signature,"sourceStructureRevision":pack.model.revision,"sourceSurfaceInventoryRevision":pack.surface["revision"],"absoluteEventTimeInferred":false})});}}
  return out;
 }
 let competing=feature(t,"VerbForm").is_some_and(|v|v!="Fin")||feature(t,"Mood").is_some_and(|v|v!="Ind"&&v!="Int");if competing{return out;}
 let exact=pack.finite_source_lemmas.get(&surface);let mut rows=vec![];for lemma in exact.into_iter().flatten(){for r in pack.surface["finiteVerbForms"][lemma].as_array().into_iter().flatten().filter(|r|r["surface"]==surface&&r["mood"]=="Ind"&&r["observations"].as_u64().unwrap_or(0)>0){rows.push((lemma.clone(),r.clone()));}}
 if rows.is_empty()&&!competing{if let Ok(source)=control_language_structure::multilingual_surface::finite_role_candidates(&pack.surface,&surface,exact,feature(t,"Person").or(subject_person.as_deref()),feature(t,"Number").or(subject_number.as_deref()),feature(t,"Tense"),Some("Ind"),memory/2,c){for r in source{if let Some(lemma)=r["lemma"].as_str(){rows.push((lemma.into(),r["profile"].clone()));}}}}
 let actual_morphologies=rows.iter().map(|(l,r)|json!([l,r["tense"],r["mood"]]).to_string()).collect::<BTreeSet<_>>();if competing&&actual_morphologies.len()!=1{return out;}let mut seen=BTreeSet::new();for(lemma,row)in rows{let morph_tense=row["tense"].as_str().unwrap_or("_");if actual_morphologies.len()!=1&&feature(t,"Tense").is_some_and(|v|v!=morph_tense)||feature(t,"Person").is_some_and(|v|row["person"]!="_"&&row["person"]!=v)||feature(t,"Number").is_some_and(|v|row["number"]!="_"&&row["number"]!=v)||!agreement(row["person"].as_str().unwrap_or("_"),row["number"].as_str().unwrap_or("_")){continue;}
  let signature=json!({"kind":"simple-finite-indicative","tense":morph_tense,"mood":row["mood"]});let key=json!([lemma,signature]).to_string();if !seen.insert(key){continue;}out.push(Form{lemma,tense:temporal_feature(morph_tense).map(str::to_owned),signature:signature.clone(),evidence:json!({"actualOriginalPredicateToken":root,"actualOriginalFiniteMorphology":row,"actualOriginalFullSourceMorphology":root_source,"actualSourceSubjectAgreement":subject_source,"actualCompetingPredictedMorphology":competing,"actualSourceMorphologicalSignature":signature,"sourceStructureRevision":pack.model.revision,"sourceSurfaceInventoryRevision":pack.surface["revision"],"absoluteEventTimeInferred":false})});}
 out
}
fn operator_family(members:&BTreeSet<String>)->Option<&'static str>{if members.iter().any(|w|matches!(w.as_str(),"where"|"whereabouts")){Some("location")}else if members.iter().any(|w|matches!(w.as_str(),"when"|"yesterday"|"today"|"tomorrow"|"now"|"then"|"previously"|"later")){Some("temporal")}else if members.iter().any(|w|matches!(w.as_str(),"why"|"what for")){Some("reason")}else if members.iter().any(|w|matches!(w.as_str(),"how"|"in what way")){Some("manner")}else{None}}
fn lexical_operator(language:&str,surface:&str,grant:&Value,c:&AtomicBool)->Result<Option<(String,Value)>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/4);let senses=match bank.english_senses(language,&surface.to_lowercase(),None,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>vec![],Err(e)=>return Err(e)};
 let mut families=BTreeMap::<String,Vec<Value>>::new();let total=senses.len();for sense in senses{let members=sense["englishOriginalConcept"]["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|w|w.to_lowercase().replace('_'," ")).collect::<BTreeSet<_>>();if let Some(kind)=operator_family(&members){families.entry(kind.into()).or_default().push(sense);}}
 if families.len()==1&&families.values().map(Vec::len).sum::<usize>()==total{let(kind,witnesses)=families.into_iter().next().unwrap();return Ok(Some((kind,json!({"actualOriginalOperatorLexicalSenses":witnesses,"sourceRoleClassificationNotEventTimeIdentification":true}))));}
 if total!=0{return Ok(None);}let parallel=control_language_structure::parallel_lexical_bank::lookup(language,"en",surface,None).unwrap_or_default();let rows=parallel["candidates"].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut kinds=BTreeSet::new();for row in rows{let Some(label)=row["targetLemma"].as_str()else{return Ok(None);};let Some(kind)=operator_family(&BTreeSet::from([label.to_lowercase()]))else{return Ok(None);};if !row["sourceAlignmentPath"].as_array().is_some_and(|p|p.len()==1&&p[0]["originalDocumentDisjoint"]==true&&p[0]["heldoutSupport"].as_u64().unwrap_or(0)>0){return Ok(None);}kinds.insert(kind);}
 if kinds.len()==1{let kind=kinds.into_iter().next().unwrap();return Ok(Some((kind.into(),json!({"actualSourceDisjointParallelOperatorEvidence":parallel,"actualIndependentSourceGrammarRoleRequired":true,"sourceRoleClassificationNotEventTimeIdentification":true}))));}Ok(None)
}

fn event_vars(row:&Value)->BTreeSet<String>{row["roles"].as_array().into_iter().flatten().flat_map(|r|semantic::variables(&r["value"])).collect()}
fn negative_scope(language:&str,pack:&control_language_structure::multilingual_pack::Pack,markers:&[Value])->Option<bool>{
 if markers.is_empty(){return Some(false);}let words=markers.iter().map(|n|word(n).to_lowercase()).collect::<Vec<_>>();
 // Actual native negative marker forms and source grammatical attachment
 // are both required. Restriction/ne...que is not flattened into denial.
 if language=="fr"&&words.iter().any(|v|v=="pas")&&words.iter().all(|w|matches!(w.as_str(),"pas"|"ne"|"n'")){return Some(true);}
 if language=="de"&&markers.len()==1&&pack.surface["negativeForms"].get(&words[0]).is_some()&&feature(tag(&markers[0]),"Polarity")==Some("Neg"){return Some(true);}None
}
fn atom(predicate:&str,args:Vec<Value>,negative:bool)->Atom{Atom{predicate:predicate.into(),arguments:args,negative}}
fn build_atoms(frame:&Value,ask:bool,text:&str)->Result<Vec<Atom>,String>{
 let e=frame["event"].clone();let predicate=frame["predicate"].clone();let negative=frame["negative"]==true;let mut atoms=vec![atom("event_relation",vec![e.clone(),predicate],negative)];
 if let Some(t)=frame["grammaticalTense"].as_str(){atoms.push(atom("event_grammatical_tense",vec![e.clone(),json!(t)],false));}
 if frame["grammaticalForm"].is_object(){atoms.push(atom("event_grammatical_form",vec![e.clone(),frame["grammaticalForm"].clone()],false));}
 for row in frame["roles"].as_array().into_iter().flatten(){atoms.push(atom("event_argument",vec![e.clone(),row["role"].clone(),row["value"].clone()],false));if !ask&&row["actualSourceLocativeRole"]==true&&row["role"]!="location"{atoms.push(atom("event_argument",vec![e.clone(),json!("location"),row["value"].clone()],false));}}
 if !ask{atoms.push(atom("event_source_statement",vec![e,json!(text)],false));}
 for a in &atoms{a.validate(!ask&&event_vars(frame).is_empty())?;}Ok(atoms)
}
/// Read actual complete source-grammatical event candidates. A finite
/// present two-role ordinary atom is left to the existing faster parser.
pub(super) fn candidates(s:&Interaction,text:&str,pack:&control_language_structure::multilingual_pack::Pack,graph:&Value,rank:usize,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{candidates_mode(s,text,pack,graph,rank,grant,c,false,text.trim_end().ends_with(['?','？']))}
/// The independently acquired outer event relation requests the exact
/// occurrence description, even if its own finite predicate is present
/// tense and the outer source is a question. No occurrence is asserted by
/// this local semantic extraction.
pub(super) fn description_candidates(s:&Interaction,text:&str,pack:&control_language_structure::multilingual_pack::Pack,graph:&Value,rank:usize,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{candidates_mode(s,text,pack,graph,rank,grant,c,true,false)}
fn candidates_mode(s:&Interaction,text:&str,pack:&control_language_structure::multilingual_pack::Pack,graph:&Value,rank:usize,grant:&Value,c:&AtomicBool,force_description:bool,ask:bool)->Result<Vec<Value>,String>{
 if !force_description&&!probe(pack,graph){return Ok(vec![]);}let language=pack.model.language.as_str();let Some(nodes)=graph["tokens"].as_array()else{return Ok(vec![]);};let Some(root)=root(graph)else{return Ok(vec![]);};let Some(rid)=id(root)else{return Ok(vec![]);};if exact_span(root,text).is_none()||nodes.iter().any(quantified_operator){return Ok(vec![]);}
 let mut covered=BTreeSet::from([rid]);let mut negative_tokens=vec![];let mut roles=Vec::<Value>::new();let mut unique=BTreeSet::new();let mut gaps=vec![];let mut aux=None;
 for n in nodes.iter().filter(|n|n["head"].as_u64()==Some(rid)){let Some(i)=id(n)else{return Ok(vec![]);};if exact_span(n,text).is_none(){return Ok(vec![]);}let relation=rel(n);let primary=relation.split(':').next().unwrap_or("");
  if primary=="punct"{covered.insert(i);continue;}
  if relation=="aux"&&pos(n)=="AUX"&&aux.is_none(){aux=Some(n);covered.insert(i);for child in nodes.iter().filter(|v|v["head"].as_u64()==Some(i)){let Some(k)=id(child)else{return Ok(vec![]);};let w=word(child).to_lowercase();if matches!(rel(child),"advmod"|"neg")&&(feature(tag(child),"Polarity")==Some("Neg")||pack.surface["negativeForms"].get(&w).is_some()){negative_tokens.push(child.clone());covered.insert(k);}else{return Ok(vec![]);}}continue;}
  let w=word(n).to_lowercase();if matches!(primary,"advmod"|"neg")&&(feature(tag(n),"Polarity")==Some("Neg")||pack.surface["negativeForms"].get(&w).is_some()){negative_tokens.push(n.clone());covered.insert(i);continue;}
  if relation=="nsubj:pass"||relation=="aux:pass"{return Ok(vec![]);}
  let mut excluded=BTreeSet::new();let mut operator=Value::Null;let mut locative=false;
  let role=match primary{
   "nsubj"=>"subject".to_owned(),"obj"=>"object".to_owned(),"iobj"=>"indirect-object".to_owned(),
   "obl"=>{let cases=nodes.iter().filter(|x|x["head"].as_u64()==Some(i)&&rel(x)=="case"&&pos(x)=="ADP").collect::<Vec<_>>();if let [case]=cases.as_slice(){let Some(cid)=id(case)else{return Ok(vec![]);};let form=word(case).to_lowercase();if pack.surface["caseForms"].get(&form).is_none()||nodes.iter().any(|x|x["head"].as_u64()==Some(cid)){return Ok(vec![]);}excluded.insert(cid);covered.insert(cid);operator=json!({"actualOriginalCaseMarker":case,"actualSourceCaseObservations":pack.surface["caseForms"][&form]});if relation=="obl:tmod"{"temporal".into()}else{locative=relation=="obl:loc";format!("oblique:{language}:{form}")}}else if cases.is_empty()&&relation=="obl:tmod"{"temporal".into()}else if cases.is_empty()&&relation=="obl:loc"{"location".into()}else{return Ok(vec![]);}},
   "advmod"=>{let lex=lexical_operator(language,word(n),grant,c)?;if let Some((kind,evidence))=lex{if kind=="reason"{return Ok(vec![]);}operator=evidence;kind}else if feature(tag(n),"PronType")==Some("Int"){return Ok(vec![]);}else{format!("adverbial:{language}:{w}")}},
   _=>return Ok(vec![])
  };
  if !unique.insert(role.clone()){return Ok(vec![]);}let slot=roles.len();let source_phrase=phrase(nodes,i,text,&excluded);let Some((raw,span,ids))=source_phrase else{return Ok(vec![]);};covered.extend(ids);
  let (value,reference)=if ask&&feature(tag(n),"PronType")==Some("Int")&&primary=="advmod"&&operator.is_object(){(json!({"var":format!("answer_{}",span[0].as_u64().unwrap_or(0))}),Value::Null)}
   else{if typed_descriptor(nodes,i,text,&excluded,slot,&pack.surface).is_some()&&ask{return Ok(vec![]);}let Some((mut value,_,_,reference))=term_mode(s,nodes,i,text,&excluded,ask,slot,&pack.surface,true,Some(c))else{return Ok(vec![]);};if value["var"]=="answer"{value=json!({"var":format!("answer_{}",span[0].as_u64().unwrap_or(0))});}(value,reference)};
  let mut part=source_participant(s,text,nodes,i,&span,&value,&role,&pack.surface);part["actualOriginalSemanticRolePosition"]=json!(slot);part["actualOriginalRoleHead"]=n.clone();
  if reference["actualUnresolvedForeignReference"]==true{let mut gap=reference.clone();gap["eventRoleIndex"]=json!(slot);gap["actualSourceRoleName"]=json!(role);gap["actualRoleVariable"]=value["var"].clone();gaps.push(gap.clone());}
  roles.push(json!({"role":role,"value":value,"originalSourceText":raw,"sourceSpan":span,"grammaticalRelation":relation,"sourceCaseTokens":excluded,"actualSourceLocativeRole":locative,"actualLexicalRoleOperator":operator,"sourceParticipantWitness":part,"actualOriginalReference":reference}));
 }
 if !roles.iter().any(|r|r["role"]=="subject")||nodes.iter().any(|n|id(n).is_none_or(|i|!covered.contains(&i))){return Ok(vec![]);}
 let Some(negative)=negative_scope(language,pack,&negative_tokens)else{return Ok(vec![]);};let mut out=vec![];
 let Some(subject)=roles.iter().find(|r|r["role"]=="subject")else{return Ok(vec![]);};
 for form in attested_forms(s,pack,root,aux,subject,grant["memoryBytes"].as_u64().unwrap_or(64<<20),c){let predicate=format!("{language}:{}",form.lemma);
  let event=if ask{json!({"var":"event"})}else{json!(format!("event:{}",digest("control.source-described-multilingual-event",&json!([s.source,s.source_text_origin_offset,root["byteSpan"],predicate,form.signature]))?))};
  let frame=json!({"predicate":predicate,"sourceLanguage":language,"sourceLemma":form.lemma,"roles":roles,"event":event,"grammaticalTense":form.tense,"grammaticalForm":form.signature,"negative":negative,"actualSourceNegationTokens":negative_tokens,"actualOriginalMorphologicalEvidence":form.evidence,"actualOriginalRoleOrder":roles.iter().map(|r|json!([r["sourceSpan"],r["role"]])).collect::<Vec<_>>(),"actualOriginalPredicateSpan":root["byteSpan"],"actualOriginalTextSha256":asterion_store::persistence::hash(text.as_bytes()),"actualSourceEventNotObserved":true,"negativeEventNotPositiveOccurrence":negative,"retrieveAttributedEvent":false});
  let atoms=build_atoms(&frame,ask,text)?;let evidence=json!({"language":language,"nativeModelRevision":pack.model.revision,"surfaceInventoryRevision":pack.surface["revision"],"sourceFitSha256":pack.surface["fitSha256"],"sourceLemma":form.lemma,"sourceObservedForm":word(root),"sourcePredicateSpan":root["byteSpan"],"actualOriginalPredicateDependencyContext":control_language_structure::parallel_role_acquisition::current_structural_context(nodes,rid),"sourceTokensCovered":covered,"completeSourceCoverage":true,"actualOriginalEventMorphology":form.evidence,"actualOriginalEventRoleWitnesses":roles,"structureRank":rank,"generalLanguageQualified":false,"externalModel":false});
  let meaning=json!({"act":if ask{"query"}else{"assert"},"atoms":atoms,"composition":SCHEMA,"foreignRoleShape":evidence,"openEventFrame":frame,"sourceRoleParticipants":roles.iter().map(|r|&r["sourceParticipantWitness"]).collect::<Vec<_>>(),"multilingualDiscourseReferences":roles.iter().filter(|r|r["actualOriginalReference"].is_object()&&r["actualOriginalReference"]["actualUnresolvedForeignReference"]!=true).map(|r|&r["actualOriginalReference"]).collect::<Vec<_>>()});
  out.push(json!({"meaning":meaning,"sourceEvidence":evidence,"unresolvedEventReferences":gaps,"actualCompleteEventSourceCoverage":true}));
 }Ok(out)
}
pub(super) fn read_rows(s:&Interaction,text:&str,pack:&control_language_structure::multilingual_pack::Pack,base:&Value,lattice:&Value,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 let marker=if !text.trim_end().ends_with(['?','？'])&&text==s.text{super::super::cross_context_correction::factorized_marker(s,&pack.model.language,grant,c)?.unwrap_or_default()}else{Value::Null};
 let mut unique=BTreeMap::<String,Value>::new();for(rank,g)in std::iter::once(base).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native multilingual event acquisition".into());}
  let mut projected=g.clone();if marker.is_object(){let cutoff=marker["originalDelimitedScopeStart"].as_u64().unwrap_or(0);let Some(nodes)=projected["tokens"].as_array_mut()else{continue;};let removed=nodes.iter().filter(|n|n["byteSpan"][1].as_u64().is_some_and(|b|b<=cutoff)).filter_map(id).collect::<BTreeSet<_>>();if nodes.iter().filter(|n|id(n).is_some_and(|i|removed.contains(&i))).any(|n|n["head"]==0)||nodes.iter().any(|n|id(n).is_some_and(|i|!removed.contains(&i))&&n["head"].as_u64().is_some_and(|i|removed.contains(&i))){continue;}nodes.retain(|n|id(n).is_none_or(|i|!removed.contains(&i)));}
  for mut r in candidates(s,text,pack,&projected,rank,grant,c)?{if marker.is_object(){r["meaning"]["actualOriginalEventCorrectionMarker"]=marker.clone();r["actualOriginalCompleteEventGraph"]=g.clone();}let key=json!([r["meaning"]["atoms"],r["unresolvedEventReferences"]]).to_string();unique.entry(key).or_insert(r);}}
 Ok(unique.into_values().collect())
}
fn describe(row:&Value)->String{let f=&row["meaning"]["openEventFrame"];format!("{}{} : {}",if f["negative"]==true{"¬"}else{""},f["predicate"].as_str().unwrap_or(""),f["roles"].as_array().into_iter().flatten().map(|r|format!("{} = {}",r["role"].as_str().unwrap_or(""),r["value"].as_str().unwrap_or("?"))).collect::<Vec<_>>().join("; "))}
fn seal(body:&Value)->Result<Value,String>{Ok(json!({"body":body,"digest":digest("control.source-multilingual-event-choice",body)?}))}
fn offer(s:&mut Interaction,body:&mut Value,kind:&str,key:usize,options:Vec<Value>,prompt:&str)->Result<bool,String>{
 if options.is_empty(){s.responses.push(json!({"text":if s.language=="de"{"Ich kann diese ursprüngliche Ereignisbeziehung noch nicht eindeutig bestimmen."}else{"Je ne peux pas encore déterminer cette relation événementielle."}}));reject(s,"source-multilingual-event-meaning-unresolved",json!({"actualOriginalEventScopePreserved":true}));return Ok(true);}
 body["actualPendingChoice"]=json!({"kind":kind,"key":key,"options":options});s.discourse[PENDING]=seal(body)?;s.language=body["language"].as_str().unwrap_or("fr").into();let text=format!("{prompt}\n{}",options.iter().enumerate().map(|(i,r)|format!("{}. {}",i+1,r["label"].as_str().unwrap_or(""))).collect::<Vec<_>>().join("\n"));s.responses=vec![json!({"text":text,"state":"clarification"})];s.answers=json!({"status":"source-multilingual-event-clarification","actualSourceChoice":body["actualPendingChoice"],"meaningEstablished":false});reject(s,"source-multilingual-event-clarification",json!({"actualOriginalEventScopePreserved":true,"externalEffectsAuthorized":false}));Ok(true)
}
fn reference_live(s:&Interaction,w:&Value)->bool{if w["participantDeixis"]==true{return w["sourceMorphology"]["sourceObservations"].as_u64().unwrap_or(0)>0;}super::super::referent_context::receipt_live(s,w.get("evidence").unwrap_or(w))}
/// A query may reuse one independently qualified role mapping already
/// established in the user's source vocabulary. It never picks a mapping
/// because it gives a positive answer. Original tense and polarity scope
/// must survive; language-specific case/auxiliary forms are not guessed.
fn qualified_event_query_transfer(s:&Interaction,frame:&Value,c:&AtomicBool)->Result<Option<(Value,Value,BTreeSet<String>)>,String>{
 let original_predicate=frame["predicate"].as_str().ok_or("E_STATE: source event query predicate")?;
 let event_signature=|p:&str|s.knowledge.bases.iter().any(|f|!f.epistemic.conditional()&&f.atom.predicate=="event_relation"&&f.atom.arguments.get(1).and_then(Value::as_str)==Some(p));
 if event_signature(original_predicate){return Ok(None);}if frame["grammaticalForm"]["kind"]!="simple-finite-indicative"||!frame["grammaticalTense"].is_string(){return Ok(None);}
 let roles=frame["roles"].as_array().ok_or("E_STATE: event transfer roles")?;let Some(subject)=roles.iter().find(|r|r["role"]=="subject")else{return Ok(None);};let Some(object)=roles.iter().find(|r|r["role"]=="object")else{return Ok(None);};
 if roles.iter().any(|r|!matches!(r["role"].as_str(),Some("subject"|"object"|"temporal"|"location"|"manner"))){return Ok(None);}let original=atom(original_predicate,vec![subject["value"].clone(),object["value"].clone()],frame["negative"]==true);
 let candidates=role_equivalence_learning::correction_candidates(s,&original,c);let direct=candidates.iter().filter(|r|r["actualPathLength"]==1).collect::<Vec<_>>();if direct.len()!=1{return Ok(None);}
 let mut eligible=candidates.iter().filter_map(|row|decode::<Atom>(&row["atom"],"source event qualified role projection").ok().filter(|a|event_signature(&a.predicate)).map(|a|(a,row))).collect::<Vec<_>>();let depth=eligible.iter().filter_map(|(_,r)|r["actualPathLength"].as_u64()).min();let Some(depth)=depth else{return Ok(None);};eligible.retain(|(_,r)|r["actualPathLength"].as_u64()==Some(depth));let [(target,row)]=eligible.as_slice()else{return Ok(None);};
 if target.arguments.len()!=2{return Ok(None);}let mut projected=frame.clone();projected["predicate"]=json!(target.predicate);projected["negative"]=json!(target.negative);for r in projected["roles"].as_array_mut().unwrap(){if r["role"]=="subject"{r["value"]=target.arguments[0].clone();}else if r["role"]=="object"{r["value"]=target.arguments[1].clone();}}
 // The target occurrence has its own original grammatical-form witness.
 // Transport only the common original simple-indicative tense feature;
 // source-specific auxiliary/participle and unrepresented case roles never
 // cross languages merely because a lexical predicate matches.
 projected["grammaticalForm"]=Value::Null;projected["actualOriginalLexicalEventFrame"]=frame.clone();
 let proof=json!({"originalAtom":original,"transformedAtom":target,"actualQualifiedRoleMappingPath":row["mappingPath"],"actualOriginalEventFrame":frame,"actualMappedEventFrame":projected,"actualSameGenericGrammaticalTenseConstraint":frame["grammaticalTense"],"sourceSpecificFormNotEquated":true,"sourceDisjointValidated":true,"actualNoAnswerBasedMeaningSelection":true,"worldFactsAsserted":false});
 let mut roots=BTreeSet::new();for edge in row["mappingPath"].as_array().into_iter().flatten(){for k in ["fitSources","heldoutSources"]{roots.extend(edge[k].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}}Ok(Some((projected,proof,roots)))
}
fn complete(s:&mut Interaction,body:&mut Value,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let rows=body["readings"].as_array().cloned().ok_or("E_STATE: source event readings")?;let index=if rows.len()==1{0}else if let Some(i)=body["readingIndex"].as_u64().map(|i|i as usize).filter(|i|*i<rows.len()){i}else{let options=rows.iter().enumerate().map(|(i,r)|json!({"value":i,"label":describe(r)})).collect();let prompt=if body["language"]=="de"{"Welches Ereignis meinst du?"}else{"Quel événement voulez-vous dire ?"};return offer(s,body,"reading",0,options,prompt);};body["readingIndex"]=json!(index);
 let row=&rows[index];let mut meaning=row["meaning"].clone();let mut frame=meaning["openEventFrame"].clone();let mut bindings=Bindings::new();let mut references=vec![];let mut roots=BTreeSet::<String>::new();
 for gap in row["unresolvedEventReferences"].as_array().into_iter().flatten(){let slot=gap["eventRoleIndex"].as_u64().ok_or("E_STATE: original event role position")?as usize;let var=gap["actualRoleVariable"].as_str().ok_or("E_STATE: original event reference variable")?;let mut live=BTreeMap::new();for name in gap["options"].as_array().into_iter().flatten().filter_map(Value::as_str){let w=&gap["sourceWitnesses"][name];if reference_live(s,w){live.insert(name.to_owned(),w.clone());}}
  let selected=body["referenceSelections"][slot.to_string()].as_str().filter(|v|live.contains_key(*v)).map(str::to_owned).or_else(||if live.len()==1{live.keys().next().cloned()}else{None});let Some(chosen)=selected else{let options=live.keys().map(|n|json!({"value":n,"label":n})).collect();let prompt=if body["language"]=="de"{format!("Wen oder was meinst du mit „{}“?",gap["originalMention"].as_str().unwrap_or(""))}else{format!("À qui ou à quoi renvoie « {} » ?",gap["originalMention"].as_str().unwrap_or(""))};return offer(s,body,"reference",slot,options,&prompt);};
  body["referenceSelections"][slot.to_string()]=json!(chosen);bindings.insert(var.into(),json!(chosen));let witness=live[&chosen].clone();roots.extend(witness.get("evidence").unwrap_or(&witness)["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));references.push(witness);
 }
 for role in frame["roles"].as_array_mut().ok_or("E_STATE: event roles")?{if let Some(v)=role["value"]["var"].as_str().and_then(|v|bindings.get(v)){role["value"]=v.clone();role["sourceParticipantWitness"]["entity"]=v.clone();}}
 let ask=meaning["act"]=="query";let mut event_transfer_roots=BTreeSet::new();if ask{if let Some((projected,receipt,mapping_roots))=qualified_event_query_transfer(s,&frame,c)?{frame=projected;meaning["actualEventRoleEquivalence"]=receipt;event_transfer_roots=mapping_roots;}}let original=body["originalText"].as_str().ok_or("E_STATE: event original source text")?;let mut atoms=build_atoms(&frame,ask,original)?;if !ask&&atoms.iter().any(|a|a.validate(true).is_err()){return Err("E_INTEGRITY: ungrounded original event statement".into());}
 for r in meaning["multilingualDiscourseReferences"].as_array().into_iter().flatten(){if !reference_live(s,r){return Err("E_EVIDENCE: original event source reference changed".into());}roots.extend(r.get("evidence").unwrap_or(r)["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));references.push(r.clone());}
 roots.extend(event_transfer_roots);roots.extend(body["choiceSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));roots.extend(body["source"].as_str().map(str::to_owned));roots.insert(s.source.clone());
 // The source formula is grounded in the actual event occurrence; a
 // correction target is selected only from exact original source event
 // receipts and only under explicit owner revision intent.
 if body["actualSourceCorrectionMarker"].is_object(){
  if ask{return Err("E_STATE: source event correction cannot be a question".into());}let current=correction_targets(s,&frame,grant,c)?;
  let picked=body["correctionSelection"].as_str().and_then(|id|current.iter().find(|r|r["event"]==id)).or_else(||if current.len()==1&&current[0]["actualExactPredicateAndRoleContinuity"]==true{Some(&current[0])}else{None});
  let Some(target)=picked else{let options=current.iter().map(|r|json!({"value":r["event"],"label":r["actualOriginalEventLabel"]})).collect();let prompt=if body["language"]=="de"{"Welche ursprüngliche Begebenheit möchtest du berichtigen?"}else{"Quel événement précédent voulez-vous corriger ?"};return offer(s,body,"correction",0,options,prompt);};
  let mut target=target.clone();target["actualOwnerConfirmedEventTarget"]=json!(body["correctionSelection"].as_str().is_some());target["actualOriginalEventCorrectionSource"]=body["source"].clone();frame["actualOriginalRevisedEventIdentity"]=target["event"].clone();frame["event"]=target["event"].clone();atoms=build_atoms(&frame,false,original)?;meaning["eventCorrection"]=target.clone();roots.extend(target["originalSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));meaning["actualOriginalEventCorrectionMarker"]=body["actualSourceCorrectionMarker"].clone();
 }
 meaning["atoms"]=json!(atoms);meaning["openEventFrame"]=frame.clone();meaning["sourceRoleParticipants"]=json!(frame["roles"].as_array().into_iter().flatten().map(|r|&r["sourceParticipantWitness"]).collect::<Vec<_>>());meaning["multilingualDiscourseReferences"]=json!(references);meaning["actualOriginalMultilingualEventSource"]=json!({"source":body["source"],"textSha256":body["textSha256"],"originalText":body["originalText"],"actualOriginalEventFrame":frame,"actualOriginalStructureRevision":body["modelRevision"]});meaning["clarifiedBy"]=json!({"source":body["source"],"originalTextSha256":body["textSha256"],"referenceSources":roots,"schema":SCHEMA});
 s.language=body["language"].as_str().unwrap_or("fr").into();s.meaning=meaning;s.interpretations=json!([{"meaning":s.meaning,"actualOriginalEventReading":row,"externalEffectsAuthorized":false}]);s.pending=None;s.answers=Value::Null;s.phase="interpret".into();s.blocker=Value::Null;s.discourse.as_object_mut().map(|d|d.remove(PENDING));Ok(true)
}
pub(super) fn admit(s:&mut Interaction,language:&str,rows:Vec<Value>,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let revision=rows.first().and_then(|r|r["sourceEvidence"]["nativeModelRevision"].as_str()).ok_or("E_STATE: source event structural model")?;let marker=rows.first().map(|r|r["meaning"]["actualOriginalEventCorrectionMarker"].clone()).unwrap_or_default();
 let mut body=json!({"schema":SCHEMA,"source":s.source,"originalText":s.text,"textSha256":asterion_store::persistence::hash(s.text.as_bytes()),"language":language,"modelRevision":revision,"projectIdentity":super::super::super::meaning_context::project_identity(s),"readings":rows,"readingIndex":null,"referenceSelections":{},"correctionSelection":null,"actualSourceCorrectionMarker":marker,"choiceSources":[]});
 complete(s,&mut body,grant,c)
}
pub(super) fn choose(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let Some(row)=s.discourse.get(PENDING).cloned()else{return Ok(false);};let mut b=row["body"].clone();if row["digest"]!=digest("control.source-multilingual-event-choice",&b)?||b["schema"]!=SCHEMA||b["textSha256"]!=asterion_store::persistence::hash(b["originalText"].as_str().unwrap_or("").as_bytes())||!b["source"].as_str().is_some_and(registered_utterance){return Err("E_INTEGRITY: source multilingual event choice changed".into());}
 let choice=b["actualPendingChoice"].clone();let options=choice["options"].as_array().ok_or("E_STATE: source event choices")?;let labels=options.iter().map(|r|r["label"].clone()).collect::<Vec<_>>();let Some(i)=select_option(&s.text,&labels)else{s.discourse.as_object_mut().map(|d|d.remove(PENDING));return Ok(false);};
 let language=b["language"].as_str().unwrap_or("fr");let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let Some(pack)=control_language_structure::multilingual_pack::get(language,memory)?else{return Ok(false);};if b["modelRevision"]!=pack.model.revision||b["projectIdentity"]!=json!(super::super::super::meaning_context::project_identity(s)){s.discourse.as_object_mut().map(|d|d.remove(PENDING));return Ok(false);}
 let value=options[i]["value"].clone();match choice["kind"].as_str(){Some("reading")=>b["readingIndex"]=value,Some("reference")=>b["referenceSelections"][choice["key"].as_u64().unwrap_or(0).to_string()]=value,Some("correction")=>b["correctionSelection"]=value,_=>return Err("E_STATE: source event choice kind".into())};b["choiceSources"].as_array_mut().ok_or("E_STATE: original event source selectors")?.push(json!(s.source));complete(s,&mut b,grant,c)
}
const RECORDS:&str="nativeMultilingualSourceEventFrames";
const RECORD_SCHEMA:&str="asterion.control.original-multilingual-event-receipt/1";
fn record_digest(row:&Value)->Result<String,String>{let mut r=row.clone();r.as_object_mut().map(|m|m.remove("digest"));digest("control.original-multilingual-event-receipt",&r)}
fn owner_fact(f:&Fact)->bool{!f.epistemic.conditional()&&f.sources.first().is_some_and(|id|registered_utterance(id)&&owner_statement_id(id,&f.atom).is_ok_and(|hash|hash==f.id))}
fn exact_event_facts(s:&Interaction,event:&str)->Vec<Value>{
 s.knowledge.bases.iter().filter(|f|owner_fact(f)&&f.valid.contains(s.time)&&f.atom.arguments.first().and_then(Value::as_str)==Some(event)&&matches!(f.atom.predicate.as_str(),"event_relation"|"event_argument"|"event_grammatical_tense"|"event_grammatical_form"|"event_source_statement")).map(|f|json!({"id":f.id,"atom":f.atom,"sources":f.sources})).collect()
}
fn record_live(s:&Interaction,row:&Value)->bool{
 if row["schema"]!=RECORD_SCHEMA||row["digest"].as_str()!=record_digest(row).ok().as_deref()||row["projectIdentity"]!=json!(super::super::super::meaning_context::project_identity(s))||row["originalTextSha256"]!=asterion_store::persistence::hash(row["originalText"].as_str().unwrap_or("").as_bytes()){return false;}
 let Some(id)=row["event"].as_str()else{return false;};let current=exact_event_facts(s,id);row["actualOriginalEventFacts"].as_array().is_some_and(|rs|!rs.is_empty()&&rs.iter().all(|r|current.contains(r)))
}
fn records(s:&Interaction)->Vec<Value>{s.discourse[RECORDS].as_array().into_iter().flatten().filter(|r|record_live(s,r)).cloned().collect()}
pub(super) fn observe(s:&mut Interaction){
 if s.phase!="done"||(s.meaning["composition"]!=SCHEMA&&s.meaning["actualMultilingualEventContinuation"]["actualSourceScopedSlotCorrection"]!="temporal")||s.meaning["act"]!="assert"||s.answers["closureComplete"]!=true||s.answers["status"]!="supported"{return;}let frame=s.meaning["openEventFrame"].clone();let Some(event)=frame["event"].as_str()else{return;};let source=&s.meaning["actualOriginalMultilingualEventSource"];let Some(text)=source["originalText"].as_str()else{return;};if source["textSha256"]!=asterion_store::persistence::hash(text.as_bytes()){return;}
 let facts=exact_event_facts(s,event);let Ok(actual)=build_atoms(&frame,false,text)else{return;};if actual.iter().any(|a|!facts.iter().any(|r|r["atom"]==json!(a)&&r["sources"].as_array().is_some_and(|xs|xs.contains(&json!(s.source))))){return;}
 let roots=facts.iter().flat_map(|r|r["sources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect::<BTreeSet<_>>();
 let mut row=json!({"schema":RECORD_SCHEMA,"event":event,"ownerSource":s.source,"actualOriginalSource":source["source"],"originalText":text,"originalTextSha256":source["textSha256"],"projectIdentity":super::super::super::meaning_context::project_identity(s),"actualOriginalEventFrame":frame,"actualOriginalEventFacts":facts,"sourceRoots":roots,"actualSourceAttributedEventOnly":true,"negativeOccurrenceNotPromoted":frame["negative"]==true});let Ok(d)=record_digest(&row)else{return;};row["digest"]=json!(d);
 let mut prior=records(s);prior.retain(|r|r["event"]!=event);prior.insert(0,row.clone());s.discourse[RECORDS]=json!(prior);s.answers["actualRetainedMultilingualEventReceipt"]=row;
}
fn correction_targets(s:&Interaction,frame:&Value,_grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 let mut ids=BTreeSet::<String>::new();let focus=s.discourse["sourceEventConversationFocus"]["currentEventScope"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 let focus=focus.into_iter().chain(s.discourse["focus"].as_array().into_iter().flatten().filter(|r|r["predicate"]=="event_relation").filter_map(|r|r["arguments"][0].as_str().map(str::to_owned))).collect::<BTreeSet<_>>();
 for f in s.knowledge.bases.iter().filter(|f|f.atom.predicate=="event_relation"&&owner_fact(f)&&f.valid.contains(s.time)){if let Some(id)=f.atom.arguments.first().and_then(Value::as_str){ids.insert(id.into());}}
 let roles=frame["roles"].as_array().into_iter().flatten().filter_map(|r|r["role"].as_str().map(|k|(k.to_owned(),r["value"].clone()))).collect::<BTreeMap<_,_>>();let source_predicate=frame["predicate"].as_str().unwrap_or("");let mut result=vec![];
 for event in ids{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original event correction target search".into());}let facts=exact_event_facts(s,&event);let relations=facts.iter().filter(|f|f["atom"]["predicate"]=="event_relation").collect::<Vec<_>>();let [relation]=relations.as_slice()else{continue;};let prior_predicate=relation["atom"]["arguments"][1].as_str().unwrap_or("");let mut old=BTreeMap::new();let mut conflict=false;for r in facts.iter().filter(|r|r["atom"]["predicate"]=="event_argument"){let Some(k)=r["atom"]["arguments"][1].as_str()else{continue;};let value=r["atom"]["arguments"][2].clone();if old.insert(k.to_owned(),value.clone()).is_some_and(|v|v!=value){conflict=true;}}if conflict{continue;}
  let mut shared=roles.iter().filter(|(k,v)|old.get(*k)==Some(*v)).map(|(k,_)|k.clone()).collect::<BTreeSet<_>>();let mut exact_predicate=source_predicate==prior_predicate;let mut mapping=Value::Null;
  if !exact_predicate{if let(Some(a),Some(b))=(roles.get("subject"),roles.get("object")){let original=atom(source_predicate,vec![a.clone(),b.clone()],frame["negative"]==true);for candidate in role_equivalence_learning::correction_candidates(s,&original,c){let Ok(target)=decode::<Atom>(&candidate["atom"],"source event role transfer")else{continue;};if target.predicate!=prior_predicate||target.arguments.len()!=2{continue;}if old.get("subject")==target.arguments.first(){shared.insert("subject".into());}if old.get("object")==target.arguments.get(1){shared.insert("object".into());}if shared.contains("subject"){exact_predicate=true;mapping=candidate;break;}}}}
  let exact_subject=shared.contains("subject");if !exact_subject&&!(focus.contains(&event)&&!shared.is_empty()){continue;}if !exact_predicate&&!focus.contains(&event){continue;}
  // Explicit correction must change a role, polarity, predicate, or actual
  // grammatical scope; an identical re-statement does not retract evidence.
  let old_tense=facts.iter().find(|r|r["atom"]["predicate"]=="event_grammatical_tense").map(|r|r["atom"]["arguments"][1].clone()).unwrap_or(Value::Null);let same_polarity=relation["atom"]["negative"]==frame["negative"];if source_predicate==prior_predicate&&same_polarity&&roles==old&&old_tense==frame["grammaticalTense"]{continue;}
  let roots=facts.iter().flat_map(|r|r["sources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect::<BTreeSet<_>>();
  let label=facts.iter().find(|r|r["atom"]["predicate"]=="event_source_statement").and_then(|r|r["atom"]["arguments"][1].as_str()).map(str::to_owned).unwrap_or_else(||format!("{prior_predicate} {}",old.values().map(Value::to_string).collect::<Vec<_>>().join(", ")));
  result.push(json!({"event":event,"originalSources":roots,"priorFacts":facts,"actualOriginalEventLabel":label,"actualOriginalEventPredicate":prior_predicate,"actualSharedSourceRoles":shared,"actualExactPredicateAndRoleContinuity":exact_predicate&&exact_subject,"actualCurrentEventFocusRevalidated":focus.contains(&event),"actualSourceMultilingualEventTarget":true,"actualIndependentSourceRoleMapping":mapping,"actualNoTargetSelectedByAnswer":true}));
 }Ok(result)
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut out=records(s).iter().flat_map(|r|r["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect::<BTreeSet<_>>();let p=&s.discourse[PENDING]["body"];out.extend(p["source"].as_str().map(str::to_owned));out.extend(p["choiceSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));for row in p["readings"].as_array().into_iter().flatten(){for gap in row["unresolvedEventReferences"].as_array().into_iter().flatten(){for(_,w)in gap["sourceWitnesses"].as_object().into_iter().flatten(){out.extend(w.get("evidence").unwrap_or(w)["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}}}out}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{let rows=records(s).into_iter().filter(|r|r["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).all(|root|!removed.contains(root))).collect::<Vec<_>>();let pending=if roots(s).is_disjoint(removed){s.discourse[PENDING].clone()}else{Value::Null};json!({"records":rows,"pending":pending})}
#[path="event_frame/response.rs"] mod response;
pub(super) fn begin_response(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{response::begin(s,grant,c)}
pub(super) fn advance_response(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{response::advance(s,grant,c)}
/// Exact native fallback only if the physical source grammar has no ready
/// continuation. An unestablished occurrence is not false.
pub(super) fn reply(s:&mut Interaction,_grant:&Value,_c:&AtomicBool)->Result<Option<String>,String>{
 if s.meaning["composition"]!=SCHEMA||s.answers["closureComplete"]!=true{return Ok(None);}let de=s.language=="de";let status=s.answers["status"].as_str().unwrap_or("");
 let text=match status{"unknown"=>if de{"Ich kann kein übereinstimmendes Ereignis aus den vorliegenden Angaben belegen."}else{"Je ne peux pas établir un événement correspondant à partir des informations disponibles."},"refuted"=>if de{"Die vorliegenden Angaben widersprechen der beschriebenen Beziehung."}else{"Les informations disponibles contredisent la relation décrite."},"inconsistent"=>if de{"Die vorliegenden Ereignisbeschreibungen widersprechen sich."}else{"Les descriptions d’événements disponibles se contredisent."},"supported"=>if s.meaning["act"]=="assert"{if de{"Ich habe diese Ereignisbeschreibung festgehalten."}else{"J’ai noté cette description d’événement."}}else if de{"Die Angaben stützen das beschriebene Ereignis."}else{"Les éléments disponibles étayent l’événement décrit."},_=>return Ok(None)};Ok(Some(text.into()))
}
#[path="event_frame/continuation.rs"] mod continuation;
pub(super) fn continuation_begin(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{continuation::begin(s,grant,c)}
pub(super) fn continuation_choose(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{continuation::choose(s,grant,c)}
pub(super) fn continuation_reply(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<Option<String>,String>{continuation::reply(s,grant,c)}
pub(super) fn continuation_roots(s:&Interaction)->BTreeSet<String>{continuation::roots(s)}
pub(super) fn continuation_surviving(s:&Interaction,r:&BTreeSet<String>)->Value{continuation::surviving(s,r)}
pub(super) fn continuation_observe(s:&mut Interaction){continuation::observe(s)}
