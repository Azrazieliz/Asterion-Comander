//! Shared discourse-level source operators over ordinary acquired language.
//! Matrix speech acts are separate from their embedded content: an indirect
//! query must not assert the proposition, and a topic request must not be
//! mistaken for an action. Source spans, actual prior meaning, and ambiguity
//! survive the transition to the common semantic query/synthesis engines.
use super::*;
const FIELD:&str="sourceConversationIntentGraph";
const SCHEMA:&str="asterion.control.source-conversation-intent-graph/1";
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn rel(n:&Value)->&str{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
fn word(n:&Value)->&str{n["surface"].as_str().unwrap_or("")}
fn children(nodes:&[Value],root:u64)->impl Iterator<Item=&Value>{nodes.iter().filter(move|n|n["head"].as_u64()==Some(root))}
fn subtree(nodes:&[Value],root:u64)->BTreeSet<u64>{
 let mut ids=BTreeSet::from([root]);for _ in 0..32{let old=ids.clone();ids.extend(nodes.iter().filter(|n|n["head"].as_u64().is_some_and(|h|old.contains(&h))).filter_map(id));if old==ids{break;}}ids
}
fn span(nodes:&[Value],ids:&BTreeSet<u64>,text:&str)->Option<(usize,usize)>{
 let mut positions=nodes.iter().filter(|n|id(n).is_some_and(|i|ids.contains(&i))).map(|n|Some((n["byteSpan"][0].as_u64()?as usize,n["byteSpan"][1].as_u64()?as usize))).collect::<Option<Vec<_>>>()?;
 positions.sort();let a=positions.first()?.0;let b=positions.last()?.1;text.get(a..b)?;
 if positions.windows(2).any(|p|text.get(p[0].1..p[1].0).is_none_or(|t|!t.chars().all(char::is_whitespace))){return None;}Some((a,b))
}
fn normalized(s:&str)->String{s.split_whitespace().map(|w|w.trim_matches(|c:char|!c.is_alphanumeric()).to_lowercase()).filter(|w|!w.is_empty()).collect::<Vec<_>>().join(" ")}
const ROLE_ANCHORS:[(&str,&[&str]);5]=[("inquiry",&["ask","wonder","inquire","query"]),("communication",&["tell","inform","explain","clarify","describe"]),("cognition",&["know","understand","think","consider"]),("creative",&["imagine","invent","conceive","suggest","propose"]),("desire",&["want","wish","desire","hope","like"])];
fn foreign_lexical(language:&str,pack:&control_language_structure::multilingual_pack::Pack,node:&Value,english:&mut control_language_structure::lexical_knowledge::Bank,dictionary:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<BTreeMap<String,Value>,String>{
 let surface=word(node);let mut forms=BTreeSet::new();if let Some(space)=&pack.model.semantic{forms.extend(space.lemmas(surface));}
 forms.extend(pack.finite_source_lemmas.get(&surface.to_lowercase()).into_iter().flatten().cloned());forms.insert(surface.to_lowercase());
 let mut result=BTreeMap::new();for form in forms{
  let senses=dictionary.english_senses(language,&form,Some("VERB"),cancel)?;if senses.is_empty(){continue;}
  let exact=senses.iter().filter_map(|r|r["englishSourceSynset"].as_str()).collect::<BTreeSet<_>>();
  for(kind,verbs) in ROLE_ANCHORS{let mut evidence=vec![];for v in verbs{let ids=english.original_candidates(v,"v",cancel)?.into_keys().collect::<BTreeSet<_>>();let common=ids.iter().filter(|x|exact.contains(x.as_str())).cloned().collect::<Vec<_>>();if !common.is_empty(){evidence.push(json!({"anchor":v,"sharedSourceSynsets":common}));}}
   if !evidence.is_empty(){result.insert(kind.into(),json!({"sourceLemma":form,"sourceSpan":node["byteSpan"],"sourceLanguage":language,"originalInterlingualSourceSenses":senses,"senseEvidence":evidence,"lexicalCorrespondenceNotGeneralRoleEquivalence":true}));}
  }
 }Ok(result)
}
fn lexical(model:&control_language_structure::StructureModel,n:&Value,bank:&mut control_language_structure::lexical_knowledge::Bank,cancel:&AtomicBool)->Result<BTreeMap<String,Value>,String>{
 // Lexical roles are grammatical discourse operators, never a topic vocabulary.
 let anchors=ROLE_ANCHORS;
 let mut forms=BTreeSet::from([word(n).to_lowercase()]);if let Some(m)=&model.semantic{forms.extend(m.lemmas(word(n)));}
 let mut result=BTreeMap::new();for form in forms{let senses=bank.original_candidates(&form,"v",cancel)?.into_keys().collect::<BTreeSet<_>>();if senses.is_empty(){continue;}
  for(kind,verbs) in anchors{let mut evidence=vec![];for v in verbs{let a=bank.original_candidates(v,"v",cancel)?.into_keys().collect::<BTreeSet<_>>();let common=senses.intersection(&a).cloned().collect::<Vec<_>>();if !common.is_empty(){evidence.push(json!({"anchor":v,"sharedSourceSynsets":common}));}}
   if !evidence.is_empty(){result.insert(kind.into(),json!({"sourceLemma":form,"sourceSpan":n["byteSpan"],"originalLexicalSourceRoot":control_language_structure::lexical_knowledge::SOURCE_ROOT,"senseEvidence":evidence}));}
  }
 }Ok(result)
}
fn negated(nodes:&[Value],root:u64)->bool{children(nodes,root).any(|n|n["tag"].as_str().is_some_and(|t|t.contains("Polarity=Neg"))||matches!(word(n).to_lowercase().as_str(),"not"|"never"|"n't"))}
fn person(n:&Value)->Option<&'static str>{match word(n).to_ascii_lowercase().as_str(){"i"|"me"|"we"|"us"=>Some("owner"),"you"=>Some("assistant"),_=>None}}
fn discourse_matrix(nodes:&[Value],root:u64,embedded:u64,roles:&BTreeMap<String,Value>,question:bool,inherited_request:bool,language:&str,inventory:&Value)->Option<Value>{
 let n=nodes.iter().find(|n|id(n)==Some(root))?;if negated(nodes,root)||children(nodes,root).any(|n|inventory["negativeForms"].get(&word(n).to_lowercase()).is_some()){return None;}
 let participant=|n:&Value|if language=="en"{person(n)}else{multilingual_references::participant(n,inventory)};
 let interrogative_role=|n:&Value|n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int"))||inventory["interrogativeForms"].get(&word(n).to_lowercase()).is_some();
 let mut covered=BTreeSet::from([root]);let mut owner=false;let mut assistant=false;let mut modal=false;let mut interrogative=false;let mut receivers=vec![];
 for c in children(nodes,root){let i=id(c)?;if i==embedded{continue;}match rel(c){
  "nsubj"=>{match participant(c)?{"owner"=>owner=true,"assistant"=>assistant=true,_=>return None};covered.insert(i);},
  "obj"|"iobj" if interrogative_role(c)&&question=>{covered.insert(i);interrogative=true;},
  "obj"|"iobj"=>{let who=participant(c)?;receivers.push(json!({"participant":who,"sourceSpan":c["byteSpan"]}));covered.insert(i);},
  "aux"|"mark"=>{let w=word(c).to_ascii_lowercase();if language=="en"{if !matches!(w.as_str(),"do"|"does"|"did"|"can"|"could"|"would"|"will"|"may"|"might"|"should"|"to"){return None;}modal|=matches!(w.as_str(),"can"|"could"|"would"|"will"|"may"|"might"|"should");}else if pos(c)=="AUX"&&c["tag"].as_str().is_some_and(|t|t.contains("Mood=")||t.contains("VerbForm=")){modal|=c["tag"].as_str().is_some_and(|t|t.contains("Mood=Cnd")||t.contains("Mood=Sub"));}else if rel(c)=="mark"&&n["tag"].as_str().is_some_and(|t|t.contains("VerbForm=Inf"))&&matches!(pos(c),"PART"|"SCONJ"|"ADP"){}else{return None;}covered.insert(i);},
  "advmod"|"discourse" if matches!(word(c).to_ascii_lowercase().as_str(),"please"|"just"|"really"|"perhaps"|"actually")=>{covered.insert(i);},
  "advmod" if interrogative_role(c)=>{covered.insert(i);interrogative=true;},
  "punct"=>{covered.insert(i);},_=>return None,
 }for q in children(nodes,i){if language!="en"&&rel(q)=="case"&&inventory["caseForms"].get(&word(q).to_lowercase()).is_some()&&children(nodes,id(q)?).next().is_none(){covered.insert(id(q)?);}else{return None;}}}
 let imperative=n["tag"].as_str().is_some_and(|v|v.contains("Mood=Imp"))||(!owner&&!assistant&&pos(n)=="VERB");
 let incoming=roles.contains_key("inquiry")&&owner||roles.contains_key("communication")&&(imperative||assistant&&(question||modal))||
  roles.contains_key("cognition")&&(assistant&&question||inherited_request)||roles.contains_key("communication")&&inherited_request||roles.contains_key("desire")&&owner;
 let topical=roles.contains_key("creative")&&(imperative||assistant&&(question||modal)||owner&&question||inherited_request);
 if !incoming&&!topical{return None;}
 Some(json!({"matrixRoot":root,"speechActLexicalRoles":roles,"ownerSubject":owner,"assistantSubject":assistant,"modal":modal,"imperative":imperative,"matrixInterrogative":interrogative,"receivers":receivers,"matrixTokenIds":covered,"contentIsAssertion":false,"creativeIntent":topical,"volitionalMatrix":roles.contains_key("desire")&&owner,"inheritedExplicitRequest":inherited_request}))
}
fn projected_graph(graph:&Value,root:u64,ids:&BTreeSet<u64>,removed:&BTreeSet<u64>)->Value{
 let mut g=graph.clone();let mut ns=graph["tokens"].as_array().into_iter().flatten().filter(|n|id(n).is_some_and(|i|ids.contains(&i)&&!removed.contains(&i))).cloned().collect::<Vec<_>>();
 for n in &mut ns{if id(n)==Some(root){n["head"]=json!(0);n["relation"]=json!("root");}}
 g["root"]=json!(root);g["tokens"]=json!(ns);g
}
fn read_embedded(s:&Interaction,model:&control_language_structure::StructureModel,g:&Value,rank:usize,bank:&mut control_language_structure::lexical_knowledge::Bank,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(vec![]);};let Some(root)=nodes.iter().find(|n|n["head"]==0&&pos(n)=="VERB")else{return Ok(vec![]);};let Some(rid)=id(root)else{return Ok(vec![]);};
 let roles=lexical(model,root,bank,cancel)?;if roles.is_empty(){return Ok(vec![]);}
 let mut result=vec![];
 for first in children(nodes,rid).filter(|n|matches!(rel(n),"ccomp"|"xcomp")&&pos(n)=="VERB"){
  let Some(first_id)=id(first)else{continue;};
  let Some(outer)=discourse_matrix(nodes,rid,first_id,&roles,s.text.trim_end().ends_with('?'),false,"en",&Value::Null)else{continue;};
  if outer["creativeIntent"]==true{continue;}
  let mut paths=vec![];
  if outer["volitionalMatrix"]==true{
   // A volitional request embeds an actual information-seeking verb. The
   // owner's desire for some unrelated event is not a question.
   let inner_roles=lexical(model,first,bank,cancel)?;
   if !inner_roles.contains_key("cognition")&&!inner_roles.contains_key("communication")&&!inner_roles.contains_key("inquiry"){continue;}
   for h in children(nodes,first_id).filter(|n|matches!(rel(n),"ccomp"|"xcomp")&&pos(n)=="VERB"){
    let Some(hid)=id(h)else{continue;};if let Some(inner)=discourse_matrix(nodes,first_id,hid,&inner_roles,true,true,"en",&Value::Null){
     let matrix_ids=outer["matrixTokenIds"].as_array().into_iter().flatten().chain(inner["matrixTokenIds"].as_array().into_iter().flatten()).cloned().collect::<Vec<_>>();
     let matrix=json!({"matrixRoot":rid,"matrixChain":[outer,inner],"matrixTokenIds":matrix_ids,"volitionalInformationRequest":true,"contentIsAssertion":false});
     paths.push((hid,matrix));
    }
   }
  }else{paths.push((first_id,outer));}
  for(hid,mut matrix)in paths{
   let ids=subtree(nodes,hid);let Some((a,b))=span(nodes,&ids,&s.text)else{continue;};
   let mut excluded=BTreeSet::new();let mut question_marker=false;let mut explanatory=false;
   for n in children(nodes,hid){let w=word(n).to_ascii_lowercase();if rel(n)=="mark"&&matches!(w.as_str(),"if"|"whether"){if let Some(i)=id(n){excluded.insert(i);question_marker=true;}}
    if rel(n)=="advmod"&&w=="why"&&n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int")){if let Some(i)=id(n){excluded.insert(i);question_marker=true;explanatory=true;}}
   }
   let interrogative=nodes.iter().filter(|n|id(n).is_some_and(|i|ids.contains(&i))).any(|n|n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int"))||n["tag"].as_str().is_some_and(|t|t.contains("PronType=Rel"))&&matches!(pos(n),"PRON"|"ADV")&&matches!(word(n).to_ascii_lowercase().as_str(),"who"|"whom"|"what"|"which"|"where"|"when"|"whose"));
   if !question_marker&&!interrogative&&!(roles.contains_key("inquiry")&&s.text.trim_end().ends_with('?')){continue;}
   if nodes.iter().any(|n|id(n).is_none_or(|i|!ids.contains(&i)&&!matrix["matrixTokenIds"].as_array().into_iter().flatten().any(|v|v.as_u64()==Some(i)))){continue;}
   let projected=projected_graph(g,hid,&ids,&excluded);let candidates=open_dialogue::embedded_question_candidates(s,model,&projected,rank,memory/2,cancel)?;
   for row in candidates{
    matrix["contentSourceSpan"]=json!([a,b]);matrix["contentSourceText"]=json!(s.text.get(a..b));matrix["originalQuestionMarkerTokens"]=json!(excluded);matrix["originalSourceTokenCoverage"]=json!(true);matrix["explanatoryPurpose"]=json!(explanatory);
    let mut meaning=row["meaning"].clone();if explanatory{meaning["explain"]=json!(true);}meaning["conversationIntent"]=matrix.clone();meaning["originalUtteranceSource"]=json!(s.source);meaning["sourceObligationContract"]=control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null).unwrap_or(Value::Null);
    result.push(json!({"meaning":meaning,"sourceContentWitness":row,"originalStructureRank":rank,"originalMatrixGraph":g,"projectedContentGraph":projected}));
   }
  }
 }
 Ok(result)
}
fn topical(s:&Interaction,model:&control_language_structure::StructureModel,g:&Value,rank:usize,bank:&mut control_language_structure::lexical_knowledge::Bank,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(None);};let Some(root)=nodes.iter().find(|n|n["head"]==0&&pos(n)=="VERB")else{return Ok(None);};let Some(rid)=id(root)else{return Ok(None);};let roles=lexical(model,root,bank,cancel)?;
 let mut topics=vec![];let mut covered=BTreeSet::new();let mut topic_root=None;
 let known=s.knowledge.bases.iter().flat_map(|f|f.atom.arguments.iter().filter_map(Value::as_str)).chain(s.knowledge.beliefs.iter().flatten().filter(|b|!b.epistemic.conditional()&&b.valid.contains(s.time)).flat_map(|b|b.atom.arguments.iter().filter_map(Value::as_str))).map(normalized).collect::<BTreeSet<_>>();
 if known.is_empty(){return Ok(None);}
 for n in children(nodes,rid).filter(|n|matches!(rel(n),"obl"|"obj")&&matches!(pos(n),"NOUN"|"PROPN"|"PRON")){
  let Some(i)=id(n)else{continue;};if person(n).is_some(){continue;}
  let ids=subtree(nodes,i);let cases=children(nodes,i).filter(|c|rel(c)=="case").filter_map(id).collect::<BTreeSet<_>>();let rest=ids.difference(&cases).copied().collect::<BTreeSet<_>>();
  let Some((a,b))=span(nodes,&rest,&s.text)else{continue;};let Some(raw)=s.text.get(a..b)else{continue;};let key=normalized(raw);
  if !known.contains(&key){continue;}if topic_root.is_some(){return Ok(None);}topic_root=Some(i);covered.extend(ids);topics.push(json!({"entity":key,"sourceSpan":[a,b],"originalSourceText":raw,"existingSourceEntity":true}));
 }
 let Some(tid)=topic_root else{return Ok(None);};
 let Some(matrix)=discourse_matrix(nodes,rid,tid,&roles,s.text.trim_end().ends_with('?'),false,"en",&Value::Null)else{return Ok(None);};
 if nodes.iter().any(|n|id(n).is_none_or(|i|!covered.contains(&i)&&!matrix["matrixTokenIds"].as_array().into_iter().flatten().any(|v|v.as_u64()==Some(i)))){return Ok(None);}
 if matrix["volitionalMatrix"]==true||!(roles.contains_key("cognition")||roles.contains_key("communication")||roles.contains_key("creative")){return Ok(None);}
 let intent=if matrix["creativeIntent"]==true{"creative-source-concepts"}else{"argument-analysis"};
 Ok(Some(json!({"intent":intent,"topics":topics,"explicitTargets":[],"sourceIntentWitnesses":matrix,"sourceStructureRank":rank,"originalStructureRevision":model.revision,"sourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null).unwrap_or(Value::Null),"originalObjectivePreserved":true,"ordinaryConversationalIntent":true})))
}
fn foreign_marker(node:&Value,language:&str,pack:&control_language_structure::multilingual_pack::Pack,dictionary:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<bool,String>{
 let w=word(node).to_lowercase();if node["tag"].as_str().is_some_and(|t|t.contains("PronType=Int"))||pack.surface["interrogativeForms"].get(&w).is_some(){return Ok(true);}
 if language=="ja"&&control_language_structure::jmdict_interrogative_runtime::has_candidate(&w){return Ok(true);}
 if rel(node)!="mark"{return Ok(false);}
 let source=dictionary.english_senses(language,&w,None,cancel)?;Ok(source.iter().any(|r|r["englishOriginalConcept"]["originalSynset"]["definition"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|d|{let words=normalized(d);words.contains("whether")||words.contains("interrogative")})))
}
fn foreign_read(s:&Interaction,language:&str,pack:&control_language_structure::multilingual_pack::Pack,g:&Value,rank:usize,english:&mut control_language_structure::lexical_knowledge::Bank,dictionary:&mut control_language_structure::interlingual_bank::Bank,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(vec![]);};let Some(root)=nodes.iter().find(|n|n["head"]==0&&pos(n)=="VERB")else{return Ok(vec![]);};let Some(rid)=id(root)else{return Ok(vec![]);};
 let roles=foreign_lexical(language,pack,root,english,dictionary,cancel)?;if roles.is_empty(){return Ok(vec![]);}let question=s.text.trim_end().ends_with(['?','？']);let mut result=vec![];
 for first in children(nodes,rid).filter(|n|matches!(rel(n),"ccomp"|"xcomp")&&pos(n)=="VERB"){
  let Some(fid)=id(first)else{continue;};let Some(outer)=discourse_matrix(nodes,rid,fid,&roles,question,false,language,&pack.surface)else{continue;};if outer["creativeIntent"]==true{continue;}
  let mut paths=vec![];
  if outer["volitionalMatrix"]==true{
   let inner=foreign_lexical(language,pack,first,english,dictionary,cancel)?;if !inner.contains_key("cognition")&&!inner.contains_key("communication")&&!inner.contains_key("inquiry"){continue;}
   for h in children(nodes,fid).filter(|n|matches!(rel(n),"ccomp"|"xcomp")&&pos(n)=="VERB"){let Some(hid)=id(h)else{continue;};if let Some(inner)=discourse_matrix(nodes,fid,hid,&inner,true,true,language,&pack.surface){
    let ids=outer["matrixTokenIds"].as_array().into_iter().flatten().chain(inner["matrixTokenIds"].as_array().into_iter().flatten()).cloned().collect::<Vec<_>>();
    paths.push((hid,json!({"matrixRoot":rid,"matrixChain":[outer,inner],"matrixTokenIds":ids,"volitionalInformationRequest":true,"contentIsAssertion":false})));
   }}
  }else{paths.push((fid,outer));}
  for(hid,mut matrix)in paths{
   let ids=subtree(nodes,hid);let Some((a,b))=span(nodes,&ids,&s.text)else{continue;};let mut excluded=BTreeSet::new();let mut explicit=false;let mut explanatory=false;
   for n in nodes.iter().filter(|n|id(n).is_some_and(|i|ids.contains(&i))){if foreign_marker(n,language,pack,dictionary,cancel)?{explicit=true;if n["head"].as_u64()==Some(hid)&&rel(n)=="mark"{excluded.insert(id(n).unwrap_or(0));}
    if n["head"].as_u64()==Some(hid)&&rel(n)=="advmod"&&pos(n)=="ADV"{
     let senses=dictionary.english_senses(language,&word(n).to_lowercase(),None,cancel)?;
     if senses.iter().any(|r|r["englishOriginalConcept"]["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|w|matches!(w,"why"|"wherefore"))){explanatory=true;excluded.insert(id(n).unwrap_or(0));}
    }
   }}
   if !explicit&&!(question&&roles.contains_key("inquiry")){continue;}
   if nodes.iter().any(|n|id(n).is_none_or(|i|!ids.contains(&i)&&!matrix["matrixTokenIds"].as_array().into_iter().flatten().any(|v|v.as_u64()==Some(i)))){continue;}
   let projected=projected_graph(g,hid,&ids,&excluded);let candidates=if language=="ja"{japanese_roles::embedded_query(s,&projected,rank,memory)?}else{foreign_roles::embedded_query(s,language,pack,&projected,rank)};
   for row in candidates{matrix["sourceLanguage"]=json!(language);matrix["explanatoryPurpose"]=json!(explanatory);matrix["contentSourceSpan"]=json!([a,b]);matrix["contentSourceText"]=json!(s.text.get(a..b));matrix["originalQuestionMarkerTokens"]=json!(excluded);matrix["originalSourceTokenCoverage"]=json!(true);
    let mut meaning=row["meaning"].clone();if explanatory{meaning["explain"]=json!(true);}meaning["conversationIntent"]=matrix.clone();meaning["originalUtteranceSource"]=json!(s.source);meaning["sourceObligationContract"]=control_language_structure::objective::source_contract_from_graph(&pack.model,&s.text,g,&Value::Null).unwrap_or(Value::Null);
    result.push(json!({"meaning":meaning,"sourceContentWitness":row,"originalStructureRank":rank,"originalMatrixGraph":g,"projectedContentGraph":projected,"sourceLanguage":language}));
   }
  }
 }Ok(result)
}
pub(super) fn begin_foreign(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||s.text.len()>4096{return Ok(false);}
 let selection=automatic_language::candidates(s,grant)?;if selection.languages.is_empty(){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}
 let mut readings=BTreeMap::new();
 for language in &selection.languages{
  let newly_loaded=!control_language_structure::multilingual_pack::loaded(language);let pack=match control_language_structure::multilingual_pack::get(language,memory){Ok(Some(v))=>v,Ok(None)=>continue,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};
  let available=if newly_loaded{memory.saturating_sub(pack.manifest["residentBytes"].as_u64().unwrap_or(0))}else{memory};
  let graph=control_language_structure::analyze(&pack.model,&s.text,available,cancel)?;
  if !graph["tokens"].as_array().into_iter().flatten().any(|n|matches!(rel(n),"ccomp"|"xcomp")&&pos(n)=="VERB"){continue;}
  let lattice=control_language_structure::joint_structure::analyze_hypotheses(&pack.model,&s.text,6,8,available/4,cancel)?;
  let mut english=control_language_structure::lexical_knowledge::Bank::new(available/4);let mut dict=control_language_structure::interlingual_bank::Bank::new(available/2);
  for(rank,g)in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate(){
   for mut row in foreign_read(s,language,pack,g,rank,&mut english,&mut dict,available,cancel)?{
    let lemma=row["meaning"]["foreignRoleShape"]["sourceLemma"].as_str().unwrap_or_default();let Some(witness)=automatic_language::lexical_witness(&selection,language,lemma,"VERB",grant,cancel)?else{continue;};row["meaning"]["sourceLanguageIdentification"]=witness;
    let key=json!([language,row["meaning"]["atoms"]]).to_string();readings.entry(key).or_insert(row);
   }
  }
 }
 if readings.len()!=1||automatic_language::english_source_conflict(s,&selection,grant,cancel)?{return Ok(false);}
 let row=readings.into_values().next().unwrap();let language=row["sourceLanguage"].as_str().unwrap_or("en").to_owned();
 s.meaning=row["meaning"].clone();s.interpretations=json!([{"meaning":s.meaning,"sourceConversationWitness":row,"originalUtteranceSource":s.source}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language=language;experience(s,"language.native-multilingual-matrix-content",1,Some(true),Value::Null);Ok(true)
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto")||s.text.len()>4096{return Ok(false);}
 // Existing bare queries and ordinary assertions do not need a second
 // structure decode. Multi-clause/indirect speech has at least four tokens.
 if s.text.split_whitespace().count()<4{return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/2<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}
 let model=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;
 let possible_embedded=graph["tokens"].as_array().into_iter().flatten().any(|r|matches!(rel(r),"ccomp"|"xcomp")&&pos(r)=="VERB");
 let possible_topic=graph["tokens"].as_array().into_iter().flatten().any(|r|matches!(rel(r),"obl"|"obj")&&matches!(pos(r),"NOUN"|"PROPN"));
 let overt_scope=s.text.split(|c:char|!c.is_alphabetic()).any(|w|matches!(w.to_ascii_lowercase().as_str(),"whether"|"if"|"who"|"whom"|"what"|"which"|"why"));
 if !possible_embedded&&!possible_topic&&!overt_scope{return Ok(false);}
 let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;
 let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/2);let mut queries=BTreeMap::new();let mut topics=BTreeMap::new();
 for(rank,g)in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate(){
  for row in read_embedded(s,model,g,rank,&mut bank,memory,cancel)?{let key=json!([row["meaning"]["atoms"],row["meaning"]["excludedBinding"],row["meaning"]["explain"]]).to_string();queries.entry(key).or_insert(row);}
  if let Some(row)=topical(s,model,g,rank,&mut bank,cancel)?{let key=json!([row["intent"],row["topics"]]).to_string();topics.entry(key).or_insert(row);}
 }
 if queries.len()==1&&topics.is_empty(){let row=queries.into_values().next().unwrap();s.meaning=row["meaning"].clone();s.interpretations=json!([{"meaning":s.meaning,"sourceConversationWitness":row,"originalUtteranceSource":s.source}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language="en".into();experience(s,"language.source-matrix-content-composition",1,Some(true),Value::Null);return Ok(true);}
 if queries.is_empty()&&topics.len()==1{
  let intent=topics.into_values().next().unwrap();return long_form_synthesis::begin_acquired_intent(s,intent);
 }
 // Distinct complete semantic queries are genuine ambiguity, not a
 // license to choose the highest-ranked dependency tree arbitrarily.
 if queries.len()>1{
  let rows=queries.into_values().collect::<Vec<_>>();s.discourse["pendingConversationIntent"]=seal(json!({"source":s.source,"originalText":s.text,"alternatives":rows}))?;
  let options=rows.iter().enumerate().map(|(i,r)|format!("{}. {}",i+1,r["meaning"]["atoms"])).collect::<Vec<_>>().join("\n");
  s.meaning=json!({"act":"source-conversation-clarification","originalUtteranceSource":s.source,"originalScopePreserved":true});
  s.responses.push(json!({"text":format!("I can read the subject of your question in more than one way. Which relationship did you mean?\n{options}")}));
  reject(s,"source-conversation-intent-ambiguity",json!({"alternatives":rows,"originalScopePreserved":true}));return Ok(true);
 }
 Ok(false)
}
/// Ordinary embedded explanation uses the same verified query witnesses and
/// dependency nodes as other source reasoning, not a canned response.
pub(super) fn reply(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<String>,String>{
 if !s.meaning["conversationIntent"].is_object()||s.meaning["explain"]!=true||s.answers["closureComplete"]!=true{return Ok(None);}
 let Some(base)=open_dialogue::reply(s)else{return Ok(None);};
 if s.answers["status"]!="supported"&&s.answers["status"]!="refuted"{return Ok(Some(base));}
 let targets=atoms(&s.meaning).unwrap_or_default();let mut seen=BTreeSet::new();let mut pending=vec![];
 for row in s.answers["solutions"].as_array().into_iter().flatten().take(6){for ev in row["evidence"].as_array().into_iter().flatten(){if let Some(id)=ev["belief"].as_str(){if let Some(slot)=s.knowledge.beliefs.iter().position(|b|b.as_ref().is_some_and(|b|b.id==id)){pending.push(slot);}}}}
 let mut support=vec![];while let Some(slot)=pending.pop(){if support.len()>=8||seen.len()>=32||cancel.load(Ordering::Acquire){break;}if !seen.insert(slot){continue;}let Some(b)=s.knowledge.beliefs.get(slot).and_then(Option::as_ref)else{continue;};if b.epistemic.conditional()||!b.valid.contains(s.time){continue;}
  pending.extend(b.parents.iter().copied());if targets.contains(&b.atom)||targets.iter().any(|a|a.opposite()==b.atom){continue;}
  if let Some(text)=realize_scoped_leaf(s,&json!(b.atom),grant,cancel)?{support.push(json!({"text":text,"atom":b.atom,"sources":b.sources,"epistemic":b.epistemic}));}
 }
 if support.is_empty(){return Ok(Some(format!("{base} The current evidence supplies the relationship itself, but does not establish a separate underlying cause.")));}
 let combined=compositional_response::realize(s,&support,grant,cancel)?.map(|(text,_)|text).unwrap_or_else(||support.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join(" "));
 Ok(Some(format!("{base} Here is the supporting information: {combined} This establishes the source reasoning, not necessarily a causal mechanism.")))
}
fn root_set(v:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();fn walk(v:&Value,o:&mut BTreeSet<String>,depth:usize){if depth>12||o.len()>128{return;}match v{Value::Object(m)=>for(k,v)in m{if matches!(k.as_str(),"source"|"originalSource"|"utteranceSource"|"originalUtteranceSource"|"goalSource"|"priorQuerySource"|"originalLexicalSourceRoot"){if let Some(id)=v.as_str().filter(|x|!x.is_empty()){o.insert(id.into());}}else if matches!(k.as_str(),"sources"|"sourceRoots"|"referenceSources"){o.extend(v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}else{walk(v,o,depth+1);}},Value::Array(a)=>for v in a.iter().take(64){walk(v,o,depth+1)},_=>{}}}walk(v,&mut out,0);out}
fn pin(v:&Value)->Result<String,String>{let mut v=v.clone();if let Some(m)=v.as_object_mut(){m.remove("digest");}digest("control.source-conversation-intent",&v)}
fn seal(mut v:Value)->Result<Value,String>{v["digest"]=json!(pin(&v)?);Ok(v)}
fn entries(s:&Interaction)->Vec<Value>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|v|v["schema"]==SCHEMA&&v["digest"].as_str()==pin(v).ok().as_deref()).take(24).cloned().collect()}
/// Actual conversation insertion order, not event chronology or source-id sort.
/// A source may have multiple independently retained clauses; keep its single
/// conversational position, never derive temporal order from a hash.
pub(super) fn retained_source_order(s:&Interaction)->Vec<String>{let mut seen=BTreeSet::new();entries(s).into_iter().filter_map(|r|r["originalSource"].as_str().map(str::to_owned)).filter(|source|seen.insert(source.clone())).collect()}
pub(super) fn choose(s:&mut Interaction)->Result<bool,String>{
 let pending=s.discourse["pendingConversationIntent"].clone();if pending["digest"].as_str()!=pin(&pending).ok().as_deref(){return Ok(false);}let Some(source)=pending["source"].as_str().filter(|v|registered_utterance(v))else{return Ok(false);};let Some(rows)=pending["alternatives"].as_array()else{return Ok(false);};
 let raw=normalized(&s.text);if !raw.starts_with("option ")&&entries(s).first().is_none_or(|r|r["originalSource"]!=source){return Ok(false);}let n=raw.strip_prefix("option ").unwrap_or(&raw).parse::<usize>().ok().and_then(|n|n.checked_sub(1));let Some(row)=n.and_then(|n|rows.get(n))else{return Ok(false);};
 let mut meaning=row["meaning"].clone();let atoms=decode::<Vec<Atom>>(&meaning["atoms"],"selected conversational semantic content")?;for a in atoms{a.validate(false)?;}
 if meaning["act"]!="query"||meaning["originalUtteranceSource"]!=source{return Ok(false);}
 meaning["clarifiedBy"]=json!({"source":source,"choiceSource":s.source,"referenceSources":[source,s.source],"originalSourceText":pending["originalText"],"selectedAlternative":n});
 s.meaning=meaning;s.interpretations=json!([{"meaning":s.meaning,"sourceConversationWitness":row,"originalUtteranceSource":source}]);s.discourse.as_object_mut().map(|o|o.remove("pendingConversationIntent"));s.phase="interpret".into();s.pending=None;s.blocker=Value::Null;s.language="en".into();Ok(true)
}
/// A single, source-indexed conversation graph records actual admitted acts
/// from every native route. Prior question, topic, goal, correction and
/// response receipts are links, not copied world knowledge.
pub(super) fn observe(s:&mut Interaction)->Result<(),String>{
 if !matches!(s.phase.as_str(),"done"|"blocked")||!registered_utterance(&s.source)||s.meaning["act"].is_null()||s.text.len()>8192{return Ok(());}
 let mut rows=entries(s);let mut roots=root_set(&s.meaning);roots.insert(s.source.clone());let proof_roots=root_set(&s.answers);roots.extend(proof_roots.iter().cloned());
 let mut links=vec![];let atoms=atoms(&s.meaning).unwrap_or_default();let source_span=json!([s.source_text_origin_offset,s.source_text_origin_offset.saturating_add(s.text.len()as u64)]);
 let clauses=s.answers["clauses"].as_array().into_iter().flatten().filter(|r|r["meaning"]["act"].is_string()).map(|r|json!({"sourceSpan":r.get("sourceSpan").cloned().unwrap_or_else(||json!([r["clause"]["startByte"],r["clause"]["endByte"]])),"originalText":r.get("originalText").cloned().unwrap_or_else(||r["clause"]["text"].clone()),"admittedAct":r["meaning"]["act"],"atoms":r["meaning"]["atoms"],"intent":r["meaning"]["conversationIntent"],"answered":r["answered"],"sourceScopedOnly":true})).collect::<Vec<_>>();
 let keys=atoms.iter().map(Atom::key).collect::<BTreeSet<_>>();
 for old in &rows{let Some(src)=old["originalSource"].as_str()else{continue;};if src==s.source{if old["originalUtteranceByteSpan"]!=source_span&&old["originalUtteranceByteSpan"][1].as_u64().is_some_and(|end|end<=s.source_text_origin_offset){links.push(json!({"source":src,"sourceSpan":old["originalUtteranceByteSpan"],"relation":"preceding-independent-clause-in-same-utterance","actualAdmittedAct":old["actualAdmittedAct"],"sequenceNotNewProof":true}));}continue;}
  if roots.contains(src){links.push(json!({"source":src,"relation":"explicit-source-dependency"}));continue;}
  let old_atoms=decode::<Vec<Atom>>(&old["semanticAtoms"],"prior admitted discourse atoms").unwrap_or_default();
  let common=old_atoms.iter().map(Atom::key).filter(|k|keys.contains(k)).collect::<Vec<_>>();if !common.is_empty(){links.push(json!({"source":src,"relation":"shared-exact-semantic-content","atomKeys":common,"sharedContentIsNotNewProof":true}));}
 }
 let row=seal(json!({"schema":SCHEMA,"originalSource":s.source,"originalText":s.text,"originalUtteranceByteSpan":source_span,"actualAdmittedAct":s.meaning["act"],"semanticAtoms":atoms,"independentClauseActs":clauses,"crossClauseConjunctionAssumed":false,"sourceSpeechIntent":s.meaning["conversationIntent"],"sourceSynthesisIntent":s.meaning["acquiredIntent"],"originalSourceObligationContract":s.meaning["sourceObligationContract"],"sourceRoots":roots,"priorTurnLinks":links,"verifiedAnswerStatus":s.answers["status"],"correctionReceipt":s.revision_receipt,"responseDigest":digest("control.conversation-response",&json!(s.responses))?,"effectAuthorityChanged":false}))?;
 if serde_json::to_vec(&row).is_ok_and(|v|v.len()<=128<<10){rows.retain(|r|r["originalSource"]!=s.source||r["originalUtteranceByteSpan"]!=source_span);rows.insert(0,row.clone());rows.truncate(24);s.discourse[FIELD]=json!(rows);if s.answers.is_object(){s.answers["sourceConversationIntent"]=json!({"source":s.source,"admittedAct":row["actualAdmittedAct"],"priorTurnLinks":links,"matrixIntent":row["sourceSpeechIntent"],"originalContentPreserved":true});}}
 Ok(())
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut r=entries(s).iter().flat_map(|v|root_set(v)).collect::<BTreeSet<_>>();r.extend(root_set(&s.discourse["pendingConversationIntent"]));r}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{let rows=entries(s).into_iter().filter(|v|root_set(v).is_disjoint(removed)).collect::<Vec<_>>();let pending=&s.discourse["pendingConversationIntent"];json!({(FIELD):rows,"pendingConversationIntent":if root_set(pending).is_disjoint(removed){pending.clone()}else{Value::Null}})}
