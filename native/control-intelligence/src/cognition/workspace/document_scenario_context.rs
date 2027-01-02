//! Source-scoped hypothetical state changes and subsequent corrections.
//! A requested scenario is not a report of current device state. Original
//! language roles and independently sourced lexical concepts identify a
//! changed state dimension; all other source obligations remain independent.
use super::*;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: source scenario state".into())}else{Ok(())}}
const FIELD:&str="sourceDocumentScenarioContext";
const SCHEMA:&str="asterion.control.source-document-scenario-context/1";
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn role(n:&Value)->&str{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
fn word(n:&Value)->&str{n["surface"].as_str().unwrap_or("")}
fn tag(n:&Value)->&str{n["tag"].as_str().unwrap_or("")}
fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn local_span(n:&Value)->Option<(usize,usize)>{Some((n["byteSpan"][0].as_u64()?as usize,n["byteSpan"][1].as_u64()?as usize))}
fn children(nodes:&[Value],root:u64)->impl Iterator<Item=&Value>{nodes.iter().filter(move|n|n["head"].as_u64()==Some(root))}
fn spans(text:&str)->Vec<(usize,usize)>{
 let mut out=vec![];let mut start=0;let mut quoted=false;let mut depth=0usize;
 for(i,ch)in text.char_indices(){match ch{'"'=>quoted=!quoted,'('| '['|'{' if !quoted=>depth=depth.saturating_add(1),')'|']'|'}' if !quoted=>depth=depth.saturating_sub(1),_=>{}}
  if quoted||depth>0||!matches!(ch,'.'|'?'|'!'|';'|'。'|'？'|'！'){continue;}let b=i+ch.len_utf8();if matches!(ch,'.'|'?'|'!')&&text.get(b..).and_then(|v|v.chars().next()).is_some_and(|c|!c.is_whitespace()){continue;}
  let raw=text.get(start..b).unwrap_or("");let t=raw.trim();let a=start+raw.len()-raw.trim_start().len();if !t.is_empty(){out.push((a,a+t.len()));}start=b;
 }
 let raw=text.get(start..).unwrap_or("");let t=raw.trim();let a=start+raw.len()-raw.trim_start().len();if !t.is_empty(){out.push((a,a+t.len()));}
 out
}
#[derive(Clone,Default)]
struct Concept{forms:BTreeSet<String>,senses:BTreeSet<String>}
struct Lexicon{english:control_language_structure::lexical_knowledge::Bank,foreign:control_language_structure::interlingual_bank::Bank,cache:BTreeMap<(String,String,String),Concept>,anchors:BTreeMap<String,BTreeSet<String>>,memory:u64}
impl Lexicon{
 fn new(memory:u64)->Self{Self{english:control_language_structure::lexical_knowledge::Bank::new(memory/2),foreign:control_language_structure::interlingual_bank::Bank::new(memory/2),cache:BTreeMap::new(),anchors:BTreeMap::new(),memory}}
 fn concept(&mut self,model:&control_language_structure::StructureModel,raw:&str,pos:&str,c:&AtomicBool)->Result<Concept,String>{
  let raw=raw.to_lowercase();let key=(model.language.clone(),raw.clone(),pos.to_owned());if let Some(row)=self.cache.get(&key){return Ok(row.clone());}if self.cache.len()>=160{return Ok(Concept::default());}
  let part=match pos{"VERB"=>"v","NOUN"=>"n","ADJ"=>"a","ADV"=>"r",_=>return Ok(Concept::default())};let mut forms=BTreeSet::from([raw.clone()]);
  if let Some(space)=&model.semantic{forms.extend(space.lemmas(&raw));}
  // The token retains its exact original surface. A source grammatical
  // article clitic can expose the lexical nominal without inventing a word.
  if model.language=="fr"&&pos=="NOUN"{if let Some(rest)=raw.strip_prefix("l’").or_else(||raw.strip_prefix("l'")){if !rest.is_empty(){forms.insert(rest.into());if let Some(space)=&model.semantic{forms.extend(space.lemmas(rest));}}}}
  let mut senses=BTreeSet::new();for form in forms.iter().take(6){stop(c)?;
   let r=if model.language=="en"{self.english.original_candidates(form,part,c).map(|v|v.into_keys().collect::<BTreeSet<_>>())}else{self.foreign.english_senses(&model.language,form,Some(pos),c).map(|v|v.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect())};
   match r{Ok(v)=>senses.extend(v),Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_SOURCE")=>{},Err(e)=>return Err(e)}
  }
  let value=Concept{forms,senses};self.cache.insert(key,value.clone());Ok(value)
 }
 fn operator(&mut self,model:&control_language_structure::StructureModel,node:&Value,category:&str,c:&AtomicBool)->Result<Option<Value>,String>{
  // These are reusable semantic state/action families. An original lexical
  // sense and the complete grammatical role must both be established.
  let (p,anchors):(&str,&[&str])=match category{
   "withdraw-access"=>("VERB",&["revoke","withdraw","rescind","cancel","remove"]),
   "grant-access"=>("VERB",&["grant","authorize","permit","allow","restore"]),
   "access-dimension"=>("NOUN",&["access","permission","authorization","entitlement"]),
   "continuity"=>("VERB",&["maintain","continue","preserve","retain","persist"]),
   "qualification"=>("NOUN",&["demonstration","test","verification","evidence","assessment","validation"]),
   _=>return Ok(None)
  };
  if pos(node)!=p{return Ok(None);}if self.memory/2<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(None);}
  if !self.anchors.contains_key(category){let mut ids=BTreeSet::new();let part=if p=="VERB"{"v"}else{"n"};for a in anchors{match self.english.original_candidates(a,part,c){Ok(v)=>ids.extend(v.into_keys()),Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_SOURCE")=>{},Err(e)=>return Err(e)}}self.anchors.insert(category.into(),ids);}
  let observed=self.concept(model,word(node),p,c)?;let common=observed.senses.intersection(&self.anchors[category]).cloned().collect::<Vec<_>>();if common.is_empty(){return Ok(None);}
  Ok(Some(json!({"semanticRole":category,"actualOriginalToken":node,"actualOriginalMorphologicalCandidates":observed.forms,"actualOriginalSourceConcepts":observed.senses,"actualSharedOperatorConcepts":common,"senseNotSelectedWithoutRole":true})))
 }
}
fn pack_model(language:&str,memory:u64)->Result<Option<&'static control_language_structure::StructureModel>,String>{
 if language=="en"{Ok(Some(control_language_structure::embedded::model(memory)?))}else{Ok(control_language_structure::multilingual_pack::get(language,memory)?.map(|p|&p.model))}
}
fn nominal_tree(nodes:&[Value],root:u64)->Option<BTreeSet<u64>>{
 let mut ids=BTreeSet::from([root]);for _ in 0..8{let old=ids.clone();for n in nodes.iter().filter(|n|n["head"].as_u64().is_some_and(|v|old.contains(&v))){let i=id(n)?;if ids.contains(&i){continue;}if !matches!(role(n),"det"|"case"|"compound"|"flat"|"amod"|"nmod"|"fixed"){return None;}ids.insert(i);}
 if old==ids{return Some(ids);}if ids.len()>12{return None;}}
 None
}
fn owner_role(nodes:&[Value],root:u64)->Option<Value>{
 let mut at=root;let mut seen=BTreeSet::new();for _ in 0..5{if !seen.insert(at){return None;}let subjects=children(nodes,at).filter(|n|role(n)=="nsubj").collect::<Vec<_>>();if let [n]=subjects.as_slice(){if pos(n)=="PRON"&&(tag(n).contains("Person=1")||matches!(word(n).to_lowercase().as_str(),"i"|"je"|"ich")){return Some(json!({"participant":"owner","actualSourceSubject":n,"inheritedCoordinationSubject":at!=root}));}return None;}if !subjects.is_empty(){return None;}
 let nominal=children(nodes,at).filter(|n|pos(n)=="PRON"&&matches!(word(n).to_lowercase().as_str(),"i"|"je"|"ich")&&tag(n).contains("Person=1")&&matches!(role(n),"obj"|"dep")).collect::<Vec<_>>();
 if let [n]=nominal.as_slice(){return Some(json!({"participant":"owner","actualSourceSubject":n,"actualNominativeFirstPersonFormRepairsAttachment":true,"inheritedCoordinationSubject":at!=root}));}
 for n in children(nodes,at).filter(|n|role(n)=="aux"&&tag(n).contains("Person=1")&&(word(n).to_lowercase().starts_with("j’")||word(n).to_lowercase().starts_with("j'"))){return Some(json!({"participant":"owner","actualSourceSubjectClitic":n,"inheritedCoordinationSubject":at!=root}));}let n=nodes.iter().find(|n|id(n)==Some(at))?;if role(n)!="conj"{return None;}at=n["head"].as_u64()?;}
 None
}
fn negated(nodes:&[Value],root:u64,language:&str)->Option<Value>{
 let mut scope=BTreeSet::from([root]);scope.extend(children(nodes,root).filter(|n|role(n)=="aux").filter_map(id));let mut negatives=vec![];
 for n in nodes.iter().filter(|n|id(n).is_some_and(|v|scope.contains(&v))||n["head"].as_u64().is_some_and(|v|scope.contains(&v))){
  let raw=word(n).to_lowercase();let marker=tag(n).contains("Polarity=Neg")||matches!((language,raw.as_str()),("en","not"|"n't")|("fr","pas"|"ne"|"n’"|"n'")|("de","nicht"));
  if marker{if !scope.contains(&id(n)?)&&!matches!(role(n),"advmod"|"neg"){return None;}negatives.push(n.clone());}
 }
 if language=="fr"&&negatives.iter().all(|n|matches!(word(n).to_lowercase().as_str(),"ne"|"n’"|"n'"))&&!negatives.is_empty(){return None;}
 Some(json!({"negative":!negatives.is_empty(),"actualLocalNegationTokens":negatives,"negativeConcordNotParity":true}))
}
fn resource_role(nodes:&[Value],verb:u64,access:u64)->Option<(u64,BTreeSet<u64>)>{
 let mut candidates=children(nodes,access).filter(|n|matches!(pos(n),"NOUN"|"PROPN")&&(matches!(role(n),"compound"|"nmod"|"flat")||role(n)=="conj"&&id(n).is_some_and(|i|children(nodes,i).any(|q|role(q)=="case"&&pos(q)=="ADP")&&!children(nodes,i).any(|q|role(q)=="cc")))).filter_map(id).collect::<Vec<_>>();
 // Case-marked nominal complement can be attached directly to the predicate
 // in native dependency alternatives; the actual access noun remains the
 // independently witnessed direct object.
 if candidates.is_empty(){for n in children(nodes,verb).filter(|n|role(n)=="obl"&&matches!(pos(n),"NOUN"|"PROPN")){let i=id(n)?;if i!=access&&children(nodes,i).any(|q|role(q)=="case"&&pos(q)=="ADP"){candidates.push(i);}}}
 let [root]=candidates.as_slice()else{return None;};let ids=nominal_tree(nodes,*root)?;Some((*root,ids))
}
fn text_for_ids(nodes:&[Value],text:&str,ids:&BTreeSet<u64>)->Option<String>{
 let mut spans=nodes.iter().filter(|n|id(n).is_some_and(|i|ids.contains(&i))&& !matches!(role(n),"case"|"det")).map(local_span).collect::<Option<Vec<_>>>()?;spans.sort_unstable();if spans.is_empty(){return None;}
 Some(spans.into_iter().map(|(a,b)|text.get(a..b)).collect::<Option<Vec<_>>>()?.join(" "))
}
fn role_signature(nodes:&[Value],ids:&BTreeSet<u64>,root:u64)->Value{
 let mut modifiers=nodes.iter().filter(|n|id(n).is_some_and(|i|ids.contains(&i)&&i!=root)&&!matches!(role(n),"case"|"det")).map(|n|json!([role(n),word(n).to_lowercase(),pos(n)])).collect::<Vec<_>>();modifiers.sort_by_key(Value::to_string);json!(modifiers)
}
fn transitions(s:&Interaction,text:&str,offset:usize,model:&control_language_structure::StructureModel,graph:&Value,lex:&mut Lexicon,c:&AtomicBool)->Result<Vec<Value>,String>{
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(vec![]);};if nodes.len()>48||nodes.iter().any(|n|local_span(n).and_then(|(a,b)|text.get(a..b))!=Some(word(n))){return Ok(vec![]);}
 let mut out=vec![];
 for verb in nodes.iter().filter(|n|pos(n)=="VERB"){
  let Some(v)=id(verb)else{continue;};let Some(actor)=owner_role(nodes,v)else{continue;};
  let mut operators=vec![];for category in ["withdraw-access","grant-access"]{if let Some(row)=lex.operator(model,verb,category,c)?{operators.push(row);}}
  let [operator]=operators.as_slice()else{continue;};
  let Some(polarity)=negated(nodes,v,&model.language)else{continue;};
  // A finite owner transition plus an independently grounded nominal
  // access role is necessary, rather than a nearby resource word.
  let mut objects=vec![];for n in children(nodes,v).filter(|n|matches!(role(n),"obj"|"iobj"|"obl")&&pos(n)=="NOUN"){
   if let Some(access)=lex.operator(model,n,"access-dimension",c)?{objects.push((n,access));}
  }
  let mut recovered_role=Value::Null;
  if objects.is_empty()&&!children(nodes,v).any(|n|matches!(role(n),"obj"|"iobj")&&pos(n)=="NOUN"){
   let mut valency=vec![];
   if model.language=="en"{for lemma in operator["actualOriginalMorphologicalCandidates"].as_array().into_iter().flatten().filter_map(Value::as_str){for sense in operator["actualSharedOperatorConcepts"].as_array().into_iter().flatten().filter_map(Value::as_str){if let Some(row)=lex.english.original_verb_role_witness(lemma,sense,2,c)?{valency.push(row);}}}}
   else if let Some(pack)=control_language_structure::multilingual_pack::get(&model.language,lex.memory)?{for lemma in operator["actualOriginalMorphologicalCandidates"].as_array().into_iter().flatten().filter_map(Value::as_str){let count=pack.surface["rootTransitivePredicates"][lemma].as_u64().unwrap_or(0);if count>0{valency.push(json!({"actualOriginalFiniteLemma":lemma,"actualIndependentSourceTransitiveRoleObservations":count,"sourceSurfaceInventoryRevision":pack.surface["revision"]}));}}}
   if !valency.is_empty(){for n in children(nodes,v).filter(|n|matches!(role(n),"advmod"|"dep")&&pos(n)=="NOUN"&&local_span(n).zip(local_span(verb)).is_some_and(|((a,_),(_,b))|a>=b)){if let Some(access)=lex.operator(model,n,"access-dimension",c)?{objects.push((n,access));}}
    if objects.len()==1{recovered_role=json!({"actualSourceNominalAttachment":objects[0].0,"actualTransitiveLexicalFrameWitnesses":valency,"uniqueOriginalPostPredicateAccessNominal":true,"structuralAttachmentRecoveryNotNewWord":true});}
   }
  }
  let [(access,dimension)]=objects.as_slice()else{continue;};let Some(access_id)=id(access)else{continue;};
  let Some((resource,resource_ids))=resource_role(nodes,v,access_id)else{continue;};
  let Some(resource_node)=nodes.iter().find(|n|id(n)==Some(resource))else{continue;};let Some(surface)=text_for_ids(nodes,text,&resource_ids)else{continue;};
  let concepts=lex.concept(model,word(resource_node),pos(resource_node),c)?;
  let raw=s.text.get(offset..offset+text.len());if raw!=Some(text){continue;}
  let span=|n:&Value|local_span(n).map(|(a,b)|json!([s.source_text_origin_offset.saturating_add((offset+a)as u64),s.source_text_origin_offset.saturating_add((offset+b)as u64)]));
  let predicate_span=span(verb);let access_span=span(access);let resource_span=span(resource_node);
  // Keep exact predicate-level attachments that the access-state
  // representation does not model. A distant correction is not allowed
  // to erase a different time, condition, embedded event or adjunct.
  let actor_ids=[&actor["actualSourceSubject"],&actor["actualSourceSubjectClitic"]].into_iter().filter_map(id).collect::<BTreeSet<_>>();
  let negatives=polarity["actualLocalNegationTokens"].as_array().into_iter().flatten().filter_map(id).collect::<BTreeSet<_>>();
  let extras=children(nodes,v).filter(|n|id(n).is_some_and(|i|!actor_ids.contains(&i)&&!negatives.contains(&i)&&i!=access_id&&!resource_ids.contains(&i))&&!matches!(role(n),"aux"|"punct"|"cc"|"discourse"))
    .filter_map(|n|span(n).map(|p|json!({"actualOriginalScopeSpan":p,"actualSourceAttachment":n}))).collect::<Vec<_>>();
  let matrix=verb["head"]==0||role(verb)=="root";
  // Compare only the actual shared morphological time/mood evidence;
  // unresolved cross-language tense and aspect are not event identity.
  let time_scope=std::iter::once(verb).chain(children(nodes,v).filter(|n|role(n)=="aux"))
   .flat_map(|n|tag(n).split('|')).filter(|f|f.starts_with("Tense=")||f.starts_with("Mood=")||f.starts_with("Aspect=")).map(str::to_owned).collect::<BTreeSet<_>>();
  out.push(json!({"actualOriginalScenarioTimeFeatures":time_scope,"actualOriginalScenarioUnmodeledPredicateAttachments":extras,"actualOriginalScenarioMatrixPredicate":matrix,"originalOwnerSource":s.source,"sourceLanguage":model.language,"originalClauseSpan":[s.source_text_origin_offset.saturating_add(offset as u64),s.source_text_origin_offset.saturating_add((offset+text.len())as u64)],"originalClauseText":text,"originalClauseSha256":sha(text),"actualOriginalPredicateSpan":predicate_span,"actualAccessRoleSpan":access_span,"actualResourceHeadSpan":resource_span,"actualStateDimension":"access-authorization","actualTransitionKind":operator["semanticRole"],"actualTransitionNegated":polarity["negative"],"originalPredicateConceptEvidence":operator,"originalAccessDimensionEvidence":dimension,"actualAccessRoleRecovery":recovered_role,"actualOriginalOwnerRole":actor,"originalLocalPolarityEvidence":polarity,"resourceSurface":surface,"actualResourceHead":word(resource_node),"actualResourceLemmas":concepts.forms,"actualResourceConcepts":concepts.senses,"actualResourceModifiers":role_signature(nodes,&resource_ids,resource),"sourceRoleIdentityNotWorldOccurrence":true,"externalEffectsAuthorized":false}));
 }
 Ok(out)
}
fn transition_key(r:&Value)->String{json!([r["actualOriginalPredicateSpan"],r["actualAccessRoleSpan"],r["actualResourceHeadSpan"],r["actualTransitionKind"],r["actualTransitionNegated"],r["actualResourceModifiers"]]).to_string()}
/// Competing structural readings with the same already modeled transition
/// may disagree about independent scope. Keep every observed attachment and
/// do not qualify a distant correction when any reading loses matrix scope.
fn merge_transition_scope(rows:&mut BTreeMap<String,Value>,row:Value){
 let key=transition_key(&row);
 if let Some(old)=rows.get_mut(&key){
  let all_matrix=old["actualOriginalScenarioMatrixPredicate"]==true&&row["actualOriginalScenarioMatrixPredicate"]==true;
  old["actualOriginalScenarioMatrixPredicate"]=json!(all_matrix);
  if old["actualOriginalScenarioTimeFeatures"]!=row["actualOriginalScenarioTimeFeatures"]{old["actualOriginalScenarioTimeFeatures"]=Value::Null;}
  if let Some(extras)=old["actualOriginalScenarioUnmodeledPredicateAttachments"].as_array_mut(){
   for x in row["actualOriginalScenarioUnmodeledPredicateAttachments"].as_array().into_iter().flatten(){if !extras.contains(x){extras.push(x.clone());}}
  }
 }else{rows.insert(key,row);}
}

fn original_transition_possible(s:&Interaction,plan:&Value,grant:&Value,c:&AtomicBool,lex:&mut Lexicon)->Result<bool,String>{
 let contract=&plan["actualOriginalRequestContract"];let rows=contract["candidateObligations"].as_array().map(Vec::as_slice).unwrap_or(&[]);if rows.is_empty(){return Ok(true);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);for lang in dialogue::scenario_language_candidates(s,grant)?{let Some(model)=pack_model(&lang,memory)?else{continue;};
  for row in rows.iter().take(24){let Some(surface)=row["originalPredicate"].as_str()else{continue;};let Some((a,b))=row["predicateSpan"][0].as_u64().zip(row["predicateSpan"][1].as_u64())else{continue;};if contract["originalObjective"].as_str().and_then(|v|v.get(a as usize..b as usize)).is_some_and(|t|t!=surface){continue;}
   // This is a lexical activation proposal, not a new predicate reading.
   let candidate=json!({"surface":surface,"partOfSpeech":"VERB"});for category in ["withdraw-access","grant-access"]{if lex.operator(model,&candidate,category,c)?.is_some(){return Ok(true);}}
  }
 }
 Ok(false)
}
fn acquire(s:&Interaction,grant:&Value,c:&AtomicBool,lex:&mut Lexicon)->Result<Vec<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let selection=dialogue::scenario_language_candidates(s,grant)?;let mut by_language=BTreeMap::<String,Vec<Value>>::new();
 let original=spans(&s.text);if original.len()>8{return Ok(vec![]);}
 for language in selection.iter().filter(|l|matches!(l.as_str(),"en"|"fr"|"de")){
  let Some(model)=pack_model(language,memory)?else{continue;};let mut rows=vec![];
  for (a,b) in &original{stop(c)?;let Some(text)=s.text.get(*a..*b)else{continue;};if text.len()>320||text.trim_end().ends_with(['?','？']){continue;}
   let direct=control_language_structure::analyze(model,text,memory,c)?;
   // Avoid expensive joint competition unless the original source has at
   // least one learned access/permission nominal candidate.
   let mut has_dimension=false;for n in direct["tokens"].as_array().into_iter().flatten().filter(|n|word(n).chars().filter(|v|v.is_alphabetic()).count()>=3){let mut projected=n.clone();projected["partOfSpeech"]=json!("NOUN");if lex.operator(model,&projected,"access-dimension",c)?.is_some(){has_dimension=true;break;}}
   if !has_dimension{continue;}
   let mut variants=BTreeMap::<String,Value>::new();let first=transitions(s,text,*a,model,&direct,lex,c)?;
   for row in first{merge_transition_scope(&mut variants,row);}
   let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,text,4,6,memory/4,c)?;
   for g in lattice["hypotheses"].as_array().into_iter().flatten(){for row in transitions(s,text,*a,model,&g["graph"],lex,c)?{merge_transition_scope(&mut variants,row);}}
   // Distinct resource, predicate or polarity readings at the same
   // original occurrence cannot become a state update.
   let mut groups=BTreeMap::<String,Vec<Value>>::new();for row in variants.into_values(){groups.entry(row["actualOriginalPredicateSpan"].to_string()).or_default().push(row);}
   for values in groups.into_values(){if let [row]=values.as_slice(){rows.push(row.clone());}else{return Ok(vec![]);}}
  }
  if !rows.is_empty(){by_language.insert(language.clone(),rows);}
 }
 if by_language.len()!=1{return Ok(vec![]);}Ok(by_language.into_values().next().unwrap_or_default())
}
fn concepts_match(a:&Value,b:&Value)->bool{
 if a["actualResourceModifiers"]!=b["actualResourceModifiers"]{return false;}
 let aset=a["actualResourceConcepts"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let bset=b["actualResourceConcepts"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 if a["sourceLanguage"]==b["sourceLanguage"]&&a["actualResourceHead"].as_str().zip(b["actualResourceHead"].as_str()).is_some_and(|(x,y)|x.eq_ignore_ascii_case(y)){return true;}
 // One independently common source concept identifies the resource slot
 // in the already selected scenario, not a universal world identity.
 aset.intersection(&bset).count()==1&&(!aset.is_empty()&&!bset.is_empty())
}
fn pins(s:&Interaction)->Result<Vec<Value>,String>{
 Ok(s.evidence.explanatory_prose_documents()?.as_array().into_iter().flatten().map(|d|json!({"sourceRoot":d["sourceId"],"sourceSha256":d["sourceSha256"],"sourceScopeDigest":d["sourceScopeDigest"]})).collect())
}
fn digest_record(row:&Value)->Result<String,String>{let mut body=row.clone();if let Some(o)=body.as_object_mut(){o.remove("digest");}digest("control.source-document-hypothetical-state",&body)}
fn live_records(s:&Interaction,pins:&[Value])->Vec<Value>{
 let immediate=dialogue::scenario_latest_source(s);
 let retained=dialogue::scenario_retained_sources(s);
 s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|r["schema"]==SCHEMA&&r["digest"].as_str()==digest_record(r).ok().as_deref()&&r["sourcePins"].as_array().is_some_and(|old|old.len()==pins.len()&&old.iter().all(|v|pins.contains(v)))&&
 r["latestOwnerSource"].as_str().is_some_and(|v|immediate.as_deref()==Some(v)||retained.contains(v))).cloned().collect()
}
fn seal(mut row:Value)->Result<Value,String>{row["digest"]=json!(digest_record(&row)?);Ok(row)}
fn current_state(transitions:&[Value])->Vec<Value>{
 transitions.iter().filter(|r|r["actualTransitionNegated"]==false).cloned().collect()
}
/// A negative correction removes a uniquely matched prior transition. It
/// does NOT grant access or establish a real-world state for that resource.
fn apply_revision(previous:&[Value],current:&[Value])->Option<(Vec<Value>,Vec<Value>,Vec<Value>)>{
 let mut removed=BTreeSet::<usize>::new();let mut revisions=vec![];
 for r in current.iter().filter(|r|r["actualTransitionNegated"]==true){
  let matches=previous.iter().enumerate().filter(|(_,old)|old["actualStateDimension"]==r["actualStateDimension"]&&old["actualTransitionKind"]==r["actualTransitionKind"]&&concepts_match(old,r)).map(|(i,_)|i).collect::<Vec<_>>();
  let [index]=matches.as_slice()else{return None;};if !removed.insert(*index){return None;}
  revisions.push(json!({"actualPriorScenarioTransition":previous[*index],"actualOwnerNegationCorrection":r,"priorTransitionWithdrawnFromScenario":true,"oppositeStateNotEstablished":true,"worldStateUnmodified":true}));
 }
 if removed.is_empty(){return None;}
 let unchanged=previous.iter().enumerate().filter(|(i,_)|!removed.contains(i)).map(|(_,r)|r.clone()).collect::<Vec<_>>();
 let mut next=unchanged.clone();
 for r in current.iter().filter(|r|r["actualTransitionNegated"]==false){if next.iter().any(|old|concepts_match(old,r)){return None;}next.push(r.clone());}
 Some((next,revisions,unchanged))
}
type Revised=(Vec<Value>,Vec<Value>,Vec<Value>);
fn independently_unscoped(row:&Value,marker:Option<&Value>,offset:u64)->bool{
 if row["actualOriginalScenarioMatrixPredicate"]!=true{return false;}
 row["actualOriginalScenarioUnmodeledPredicateAttachments"].as_array().is_some_and(|rows|rows.iter().all(|r|{
  let Some(marker)=marker else{return false;};
  let Some(a)=marker["originalMarkerSpan"][0].as_u64().and_then(|a|offset.checked_add(a))else{return false;};
  let Some(b)=marker["originalMarkerSpan"][1].as_u64().and_then(|b|offset.checked_add(b))else{return false;};
  r["actualOriginalScopeSpan"][0].as_u64().zip(r["actualOriginalScopeSpan"][1].as_u64()).is_some_and(|(x,y)|a<=x&&y<=b)
 }))
}
/// Admit one source-qualified original scenario, not the most convenient
/// stored interpretation. Distant targets require an independently
/// understood explicit repair operator and no abandoned temporal/adjunct
/// scope. Older receipts lacking the latter proof retain immediate behavior.
fn select_revision(records:&[Value],immediate:Option<&str>,changes:&[Value],marker:Option<&Value>,offset:u64)->Option<(Value,Revised,Value)>{
 if let Some(prior)=records.iter().find(|r|r["latestOwnerSource"].as_str()==immediate){
  if let Some(revised)=prior["activeScenarioTransitions"].as_array().and_then(|old|apply_revision(old,changes)){
   return Some((prior.clone(),revised,json!({"actualImmediateOriginalSource":true})));
  }
 }
 let marker=marker?;
 if marker["actualExplicitCorrectionConcept"]!=true{return None;}
 let mut matches=Vec::new();
 for prior in records{
  if prior["latestOwnerSource"].as_str()==immediate{continue;}
  let Some(revised)=prior["activeScenarioTransitions"].as_array().and_then(|old|apply_revision(old,changes))else{continue;};
  matches.push((prior,revised));
 }
 // Even a scope-unqualified candidate competes with the others. Never
 // select one by simply discarding the historical uncertainty.
 if matches.len()!=1{return None;}
 let (prior,revised)=matches.pop()?;
 if revised.1.iter().any(|r|{
  let old=&r["actualPriorScenarioTransition"];let new=&r["actualOwnerNegationCorrection"];
  !independently_unscoped(old,None,offset)||!independently_unscoped(new,Some(marker),offset)||
  old["actualOriginalScenarioTimeFeatures"].as_array().is_none_or(Vec::is_empty)||old["actualOriginalScenarioTimeFeatures"]!=new["actualOriginalScenarioTimeFeatures"]
 }){return None;}
 Some((prior.clone(),revised,json!({"actualImmediateOriginalSource":false,"actualOriginalRevisionMarker":marker,"actualExactSameDocumentPinsRevalidated":true,"actualOriginalRetainedConversationSourceSelected":prior["latestOwnerSource"],"actualDistantScenarioUniquelyMatched":true,"actualOriginalTimeFeaturesCompared":true})))
}
/// A specialist's successful state correction cannot silently satisfy
/// independent requests it never interpreted. Reuse the common original
/// structural obligation contract and exact original predicate positions.
fn correction_only_covers_original(s:&mut Interaction,changes:&[Value],language:&str,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if spans(&s.text).iter().any(|(a,b)|s.text.get(*a..*b).is_some_and(|v|v.ends_with(['?','？']))){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let Some(model)=pack_model(language,memory)?else{return Ok(false);};
 let contract=super::source_requested_operation::request_contract(s,model,memory,c)?;
 Ok(terminal_source_scope_covered(&contract,&s.text,s.source_text_origin_offset,changes))
}
fn terminal_source_scope_covered(contract:&Value,text:&str,offset:u64,changes:&[Value])->bool{
 let sha=asterion_store::persistence::hash(text.as_bytes());
 if contract["originalSha256"]!=sha||contract["originalStructuralScopeGraph"]["originalSourceSha256"]!=sha||
 contract["originalStructuralScopeGraph"]["exactTokenWitnessesPreserved"]!=true||contract["actualFullLinguisticScopeNotClaimedByPrefix"]==true||
 contract["originalStructuralScopeGraph"]["actualStructuralDemandSkeleton"].as_array().is_some_and(|v|!v.is_empty())||
 contract["actualOriginalRequestSentenceSegments"].as_array().into_iter().flatten().any(|r|r["questionPunctuation"]==true){return false;}
 let Some(rows)=contract["candidateObligations"].as_array()else{return false;};
 let primary=rows.iter().filter(|r|super::source_requested_operation::primary_scope(r,rows)).collect::<Vec<_>>();
 if primary.is_empty()||primary.iter().any(|r|r["directiveMorphology"]==true){return false;}
 primary.iter().all(|r|r["predicateSpan"][0].as_u64().zip(r["predicateSpan"][1].as_u64()).and_then(|(a,b)|offset.checked_add(a).zip(offset.checked_add(b))).is_some_and(|(a,b)|changes.iter().any(|change|change["actualOriginalPredicateSpan"]==json!([a,b]))))
 &&spans(text).iter().all(|(a,b)|changes.iter().any(|r|r["originalClauseSpan"]==json!([offset.saturating_add(*a as u64),offset.saturating_add(*b as u64)])))
}
fn receipt_valid(r:&Value,docs:&Value)->bool{
 let Some((a,b))=r["exactSourceByteSpan"][0].as_u64().zip(r["exactSourceByteSpan"][1].as_u64())else{return false;};
 let Some(text)=r["exactSourceText"].as_str()else{return false;};
 r["exactSourceSha256"]==sha(text)&&docs.as_array().into_iter().flatten().any(|d|d["sourceId"]==r["sourceRoot"]&&d["sourceSha256"]==r["sourceSha256"]&&d["sourceScopeDigest"]==r["sourceScopeDigest"]&&d["originalText"].as_str().and_then(|v|v.get(a as usize..b as usize))==Some(text))
}
fn original_requirement_rows(s:&Interaction,plan:&Value,states:&[Value],docs:&Value,grant:&Value,c:&AtomicBool,lex:&mut Lexicon)->Result<Vec<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut all=vec![];let mut seen=BTreeSet::new();let mut passages=BTreeMap::<String,Value>::new();
 for row in plan["actualRequestFacets"].as_array().into_iter().flatten().flat_map(|f|f["actualRelevantOriginalSources"].as_array().into_iter().flatten()){
  let w=&row["actualOriginalSourceWitness"];let Some(text)=w["exactOriginalText"].as_str()else{continue;};let Some((a,b))=w["exactOriginalByteSpan"][0].as_u64().zip(w["exactOriginalByteSpan"][1].as_u64())else{continue;};
  let receipt=json!({"sourceRoot":row["sourceRoot"],"sourceSha256":w["actualSelectedSourceSha256"],"sourceScopeDigest":w["actualSourceScopeDigest"],"exactSourceByteSpan":[a,b],"exactSourceText":text,"exactSourceSha256":sha(text)});
  if !receipt_valid(&receipt,docs){continue;}let k=json!([row["sourceRoot"],a,b]).to_string();passages.entry(k).or_insert(receipt);
 }
 let mut examined=0usize;
 for receipt in passages.into_values().take(4){
  let raw=receipt["exactSourceText"].as_str().unwrap_or("");let base=receipt["exactSourceByteSpan"][0].as_u64().unwrap_or(0);
  let identification=control_language_structure::language_id_runtime::identify(raw,memory/4).unwrap_or_default();let language=identification["bestCandidate"].as_str().filter(|v|matches!(*v,"fr"|"de")&&identification["relativeSourceEvidenceQualified"]==true).unwrap_or("en");
  let Some(model)=pack_model(language,memory)?else{continue;};
  for(a,b)in spans(raw){if examined>=8{break;}stop(c)?;let text=raw.get(a..b).unwrap_or("");if text.len()>820||text.len()<12{continue;}
   let mut activation=false;for form in text.split(|ch:char|!ch.is_alphabetic()).filter(|w|w.len()>2).take(6){for(category,p)in [("continuity","VERB"),("access-dimension","NOUN"),("qualification","NOUN")]{let proposal=json!({"surface":form,"partOfSpeech":p});if lex.operator(model,&proposal,category,c)?.is_some(){activation=true;break;}}if activation{break;}}
   if !activation{continue;}
   // Cheap original lexical phrase constraints select the actual source
   // clauses where a currently changed property might matter. The same
   // structural parser independently verifies original predicate/roles.
   examined+=1;let graph=control_language_structure::analyze(model,text,memory,c)?;let Some(nodes)=graph["tokens"].as_array()else{continue;};if nodes.len()>100||nodes.iter().any(|n|local_span(n).and_then(|(a,b)|text.get(a..b))!=Some(word(n))){continue;}
   let mut operators=vec![];let mut resources=vec![];
   for n in nodes.iter().filter(|n|matches!(pos(n),"VERB"|"NOUN")){
    let categories=if pos(n)=="VERB"{&["continuity"][..]}else{&["access-dimension","qualification"][..]};
    for category in categories{if let Some(row)=lex.operator(model,n,category,c)?{operators.push(row);}}
    if pos(n)=="NOUN"{for state in states{if state["actualResourceModifiers"].as_array().is_some_and(|v|!v.is_empty()){continue;}
     let exact=state["actualResourceHead"].as_str().is_some_and(|v|v.eq_ignore_ascii_case(word(n)));
     let concept=lex.concept(model,word(n),"NOUN",c)?;let other=state["actualResourceConcepts"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
     let match_count=concept.senses.iter().filter(|v|other.contains(v.as_str())).count();
     if exact&&state["sourceLanguage"]==language||match_count==1{resources.push(json!({"actualSourceResourceToken":n,"scenarioResourceIdentity":state["resourceSurface"],"sourceResourceConcepts":concept.senses,"actualSharedConceptCount":match_count,"exactSourceRoleIdentityNotWorldIdentity":true}));}
    }}
   }
   if operators.is_empty(){continue;}
   let mut scope=control_language_structure::conceptual_roles::structural_scope(model,&graph,text,0).unwrap_or_default();
   for op in &operators{
    let Some(token)=op["actualOriginalToken"]["id"].as_u64()else{continue;};let category=op["semanticRole"].as_str().unwrap_or("");
    let owner=scope["clauses"].as_array().into_iter().flatten().find(|r|r["ownedSourceTokenIds"].as_array().is_some_and(|v|v.iter().any(|i|i.as_u64()==Some(token))));
    let related=resources.iter().filter(|r|owner.is_some_and(|o|o["ownedSourceTokenIds"].as_array().is_some_and(|v|v.contains(&r["actualSourceResourceToken"]["id"])))).cloned().collect::<Vec<_>>();
    // Exact related source scope is evidence of a requirement, not proof
    // every adjacent capability inherits the same permission condition.
    let mut row=json!({"sourceRoot":receipt["sourceRoot"],"sourceSha256":receipt["sourceSha256"],"sourceScopeDigest":receipt["sourceScopeDigest"],"exactSourceByteSpan":[base+a as u64,base+b as u64],"exactSourceText":text,"exactSourceSha256":sha(text),"actualOriginalRequirementOperator":op,"semanticRequirementFamily":category,"actualOriginalSourceLanguage":language,"actualSourceClauseOwner":owner,"actualSameClauseResourceWitnesses":related,"actualOtherResourceMentions":resources,"completeDependencyScopeEstablished":false,"actualImplementationOrOutcomeEstablished":false});
    if category=="continuity"{let Some(nid)=id(&op["actualOriginalToken"])else{continue;};let args=children(nodes,nid).filter(|n|matches!(role(n),"obj"|"obl"|"nsubj")).cloned().collect::<Vec<_>>();if args.is_empty(){continue;}row["actualContinuityRoleArguments"]=json!(args);}
    if category=="access-dimension"&&related.is_empty(){continue;}
    let key=json!([row["sourceRoot"],row["exactSourceByteSpan"],category]).to_string();if seen.insert(key){all.push(row);}
    if all.len()>=16{return Ok(all);}
   }
   // Explicitly discard the local graph once all source paths have been
   // attached. The durable ledger retains original span and role witness.
   scope=Value::Null;let _=scope;
  }
 }
 Ok(all)
}
fn state_label(lang:&str,resource:&str,kind:&str)->String{match(lang,kind){
 ("fr","withdraw-access")=>format!("Dans ce scénario, l'accès à la ressource « {resource} » est retiré. Toute nouvelle utilisation ou acquisition nécessitant cet accès doit cesser ou attendre une nouvelle autorisation."),
 ("de","withdraw-access")=>format!("Der Zugriff auf {resource} ist in diesem Szenario entzogen. Neue Nutzung oder Erfassung, die genau diesen Zugriff benötigt, muss enden oder auf eine neue Autorisierung warten."),
 (_,"withdraw-access")=>format!("Access to {resource} is withdrawn in this scenario. Any new use or acquisition requiring that specific access must stop or wait for renewed authorization."),
 ("fr",_)=>format!("Dans ce scénario, l'accès à la ressource « {resource} » est supposé accordé ; sa disponibilité effective reste à vérifier."),
 ("de",_)=>format!("Der Zugriff auf {resource} gilt in diesem Szenario als gewährt; seine tatsächliche Verfügbarkeit bleibt zu überprüfen."),
 _=>format!("Access to {resource} is assumed granted in this scenario; its actual availability still needs verification.")
}}
fn correction_label(lang:&str,resource:&str)->String{match lang{
 "fr"=>format!("La révocation de l'accès à la ressource « {resource} » ne fait plus partie du scénario. Cela ne prouve pas que cet accès est actuellement accordé."),
 "de"=>format!("Der Entzug des Zugriffs auf {resource} gehört nicht mehr zum Szenario. Daraus folgt nicht, dass dieser Zugriff tatsächlich gewährt ist."),
 _=>format!("Withdrawal of access to {resource} is no longer an assumption. That does not establish that the access is currently granted.")
}}
fn render(lang:&str,states:&[Value],revisions:&[Value],unchanged:&[Value],requirements:&[Value])->Vec<String>{
 let mut out=vec![];
 for row in revisions{let r=&row["actualOwnerNegationCorrection"];if let Some(resource)=r["resourceSurface"].as_str(){out.push(correction_label(lang,resource));}}
 for r in states{if let (Some(resource),Some(kind))=(r["resourceSurface"].as_str(),r["actualTransitionKind"].as_str()){out.push(state_label(lang,resource,kind));}}
 if !revisions.is_empty(){out.push(match lang{"fr"=>"Les autres hypothèses et exigences des sources restent distinctes ; les autres opérations dépendent toujours de leurs propres autorisations. Cette correction ne modifie que l’accès concerné.","de"=>"Die übrigen Annahmen und Quellanforderungen bleiben getrennt; andere Vorgänge hängen weiterhin von ihren eigenen Berechtigungen ab. Die Korrektur betrifft nur den genannten Zugriff.",_=>"The other assumptions and source requirements remain separate. Other operations still depend on their own permissions; this correction changes only the specified access."}.to_owned());}
 let mut seen=BTreeSet::new();for r in requirements.iter().filter(|r|r["semanticRequirementFamily"]=="continuity").take(2){
  let Some(text)=r["exactSourceText"].as_str()else{continue;};if seen.insert(text){out.push(match lang{"fr"=>format!("La continuité reste une exigence de la source, pas un résultat déjà vérifié : {text}"),"de"=>format!("Kontinuität bleibt eine Quellanforderung, kein bereits nachgewiesenes Ergebnis: {text}"),_=>format!("Continuity remains a source requirement, not an already demonstrated outcome: {text}")});}
 }
 if let Some(r)=requirements.iter().find(|r|r["semanticRequirementFamily"]=="qualification"){if let Some(t)=r["exactSourceText"].as_str(){if seen.insert(t){out.push(match lang{"fr"=>format!("La preuve doit être un résultat observé de la vérification décrite par la source : {t}"),"de"=>format!("Der Nachweis muss aus einer tatsächlich beobachteten Prüfung gemäß der Quelle stammen: {t}"),_=>format!("Qualification requires an observed result from the source-described verification: {t}")});}}}
 if !unchanged.is_empty()&&!revisions.is_empty(){out.push(match lang{"fr"=>"Aucun autre état d'accès n'a été remplacé par cette correction.","de"=>"Kein anderer Zugriffszustand wurde durch diese Korrektur ersetzt.",_=>"No other access state was replaced by this correction."}.to_owned());}
 out
}
fn assess_core(s:&mut Interaction,plan:&Value,grant:&Value,c:&AtomicBool,correction_only:bool)->Result<Value,String>{
 let empty=||json!({"actualScenarioInterpretationEstablished":false,"worldStateModified":false,"externalEffectsAuthorized":false});
 if s.text.len()>1024||(!correction_only&&!s.text.trim_end().ends_with(['?','？']))||grant["work"].as_u64().unwrap_or(0)<128{return Ok(empty());}
 // Explicit scenario descriptions and corrections have independent source
 // declarative material before the question. A simple attributed source
 // question remains on the usual document path.
 if !spans(&s.text).iter().any(|(a,b)|s.text.get(*a..*b).is_some_and(|v|!v.ends_with(['?','？']))){return Ok(empty());}
 let source_pins=pins(s)?;if source_pins.is_empty(){return Ok(empty());}
 let docs=s.evidence.explanatory_prose_documents()?;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(empty());}
 let records=live_records(s,&source_pins);if correction_only&&records.is_empty(){return Ok(empty());}let mut lex=Lexicon::new(memory/2);if !correction_only&&!original_transition_possible(s,plan,grant,c,&mut lex)?{return Ok(empty());}let changes=acquire(s,grant,c,&mut lex)?;if changes.is_empty(){return Ok(empty());}
 let language=changes[0]["sourceLanguage"].as_str().unwrap_or("en").to_owned();
 let correction=changes.iter().any(|r|r["actualTransitionNegated"]==true);if correction_only&&!correction{return Ok(empty());}
 // Interrogative or independently ordered content continues through
 // finish_scoped/common objective handling, rather than a terminal correction.
 if correction_only&&!correction_only_covers_original(s,&changes,&language,grant,c)?{return Ok(empty());}
 let immediate=dialogue::scenario_latest_source(s);
 let marker=if correction&&records.iter().any(|r|r["latestOwnerSource"].as_str()!=immediate.as_deref()){dialogue::scenario_explicit_revision_marker(s,&language,grant,c)?}else{None};
 let mut previous=None;let mut target_receipt=Value::Null;
 let(states,revisions,unchanged,original_source,original_text)=if correction{
  let Some((prior,(next,revisions,unchanged),receipt))=select_revision(&records,immediate.as_deref(),&changes,marker.as_ref(),s.source_text_origin_offset)else{return Ok(empty());};
  let original_source=prior["originalOwnerSource"].clone();let original_text=prior["originalScenarioText"].clone();
  previous=Some(prior);target_receipt=receipt;
  (next,revisions,unchanged,original_source,original_text)
 }else{let states=current_state(&changes);if states.is_empty(){return Ok(empty());}let mut conflicting=false;for (i,a) in states.iter().enumerate(){if states.iter().skip(i+1).any(|b|concepts_match(a,b)&&a["actualTransitionKind"]!=b["actualTransitionKind"]){conflicting=true;break;}}if conflicting{return Ok(empty());}(states,vec![],vec![],json!(s.source),json!(s.text))};
 let mut relevant_states=states.clone();if let Some(prior)=previous.as_ref().filter(|_|correction){relevant_states.extend(prior["activeScenarioTransitions"].as_array().into_iter().flatten().cloned());}
 let mut requirements=previous.as_ref().filter(|_|correction).and_then(|r|r["retainedSourceRequirements"].as_array()).into_iter().flatten().filter(|r|receipt_valid(r,&docs)).cloned().collect::<Vec<_>>();
 let acquired=if plan.is_object(){original_requirement_rows(s,plan,&relevant_states,&docs,grant,c,&mut lex)?}else{vec![]};
 for r in acquired{if !requirements.iter().any(|old|old["sourceRoot"]==r["sourceRoot"]&&old["exactSourceByteSpan"]==r["exactSourceByteSpan"]&&old["semanticRequirementFamily"]==r["semanticRequirementFamily"]){requirements.push(r);}if requirements.len()>=16{break;}}
 let narrative=render(&language,&states,&revisions,&unchanged,&requirements);
 if narrative.is_empty(){return Ok(empty());}
 let mut source_roots=source_pins.iter().filter_map(|r|r["sourceRoot"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();source_roots.insert(s.source.clone());if let Some(v)=original_source.as_str(){source_roots.insert(v.into());}
 if let Some(prior)=previous.as_ref().filter(|_|correction){source_roots.extend(prior["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
 let row=seal(json!({"schema":SCHEMA,"originalOwnerSource":original_source,"originalScenarioText":original_text,"latestOwnerSource":s.source,"latestOwnerCorrectionText":if correction{json!(s.text)}else{Value::Null},"sourcePins":source_pins,"sourceRoots":source_roots,"activeScenarioTransitions":states,"actualScenarioRevisions":revisions,"actualScenarioCorrectionSourceSelection":target_receipt,"actualUnchangedScenarioTransitions":unchanged,"retainedSourceRequirements":requirements,"hypotheticalStateNotDeviceState":true,"sourcePermissionRevalidated":true,"worldStateModified":false,"externalEffectsAuthorized":false}))?;
 let mut ledger=s.discourse[FIELD].as_array().cloned().unwrap_or_default();ledger.retain(|v|v["originalOwnerSource"]!=row["originalOwnerSource"]);ledger.insert(0,row.clone());ledger.truncate(4);
 if !crate::cognition::workspace::serialized_extent(&ledger).is_ok_and(|n|n<=128<<10){return Ok(empty());}s.discourse[FIELD]=json!(ledger);
 Ok(json!({"actualScenarioInterpretationEstablished":true,"actualSourceScenarioState":row,"actualOwnerScenarioCorrectionApplied":correction,"actualCurrentScenarioLanguage":language,"actualScenarioConsequences":narrative,"originalSourceEvidenceOnly":true,"sourceCoverageComplete":false,"worldStateModified":false,"externalEffectsAuthorized":false}))
}

pub(super) fn assess(s:&mut Interaction,plan:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{assess_core(s,plan,grant,c,false)}
/// Early correction is restricted to an actual previous scenario and a
/// grammatical negation candidate. This avoids re-reading unrelated source
/// paragraphs, and leaves ordinary owner assertions to the usual runtime.
pub(super) fn correct_first(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if !s.meaning.is_null()||!s.discourse[FIELD].is_array()||
 spans(&s.text).iter().any(|(a,b)|s.text.get(*a..*b).is_some_and(|v|v.ends_with(['?','？'])))||
 !s.text.split(|ch:char|!ch.is_alphabetic()).any(|v|matches!(v.to_lowercase().as_str(),"not"|"no"|"n"|"pas"|"ne"|"jamais"|"nicht"|"kein"|"keine")){return Ok(false);}
 let assessment=assess_core(s,&Value::Null,grant,c,true)?;
 if assessment["actualOwnerScenarioCorrectionApplied"]!=true{return Ok(false);}
 let row=&assessment["actualSourceScenarioState"];let text=assessment["actualScenarioConsequences"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join("\n\n");
 if text.is_empty(){return Ok(false);}
 s.language=assessment["actualCurrentScenarioLanguage"].as_str().unwrap_or(&s.language).to_owned();
 s.meaning=json!({"act":"source-grounded-document-explanation","composition":"source-hypothetical-scenario-correction/1","utteranceSource":s.source,"originalScenarioSource":row["originalOwnerSource"],"operandSources":row["sourceRoots"],"actualScenarioContextDigest":row["digest"],"sourceCoverageComplete":false,"externalEffectsAuthorized":false});
 s.answers=json!({"status":"source-grounded-hypothetical-scenario-corrected","actualSourceScenarioAssessment":assessment,"sourceTruthIndependentlyEstablished":false,"sourceCoverageComplete":false,"worldStateModified":false,"externalEffectsAuthorized":false});
 if s.discourse[super::DOCUMENT_FOCUS]["originalOwnerSource"]==row["originalOwnerSource"]{s.discourse[super::DOCUMENT_FOCUS]["latestSourceContinuation"]=json!(s.source);}
 s.responses.push(json!({"text":text,"basis":"exact-source-hypothetical-state-correction"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(true)
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|r["digest"].as_str()==digest_record(r).ok().as_deref()).flat_map(|r|r["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect()}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{json!(s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|r["digest"].as_str()==digest_record(r).ok().as_deref()&&r["sourceRoots"].as_array().is_some_and(|v|v.iter().filter_map(Value::as_str).all(|root|!removed.contains(root)))).cloned().collect::<Vec<_>>())}
