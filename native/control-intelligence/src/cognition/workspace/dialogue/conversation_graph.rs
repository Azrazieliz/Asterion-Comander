//! Shared discourse-level source operators over ordinary acquired language.
//! Matrix speech acts are separate from their embedded content: an indirect
//! query must not assert the proposition, and a topic request must not be
//! mistaken for an action. Source spans, actual prior meaning, and ambiguity
//! survive the transition to the common semantic query/synthesis engines.
use super::*;
const FIELD:&str="sourceConversationIntentGraph";
#[path="conversation_graph/own_process.rs"] mod own_process;
#[path="conversation_graph/own_capability_boundary.rs"] mod own_capability_boundary;
pub(super) fn own_capability_boundary(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<(Value,u64),String>{own_capability_boundary::report(s,grant,c)}
pub(super) fn own_capability_boundary_with_current(s:&Interaction,report:&Value,grant:&Value,c:&AtomicBool)->Result<(Value,u64),String>{own_capability_boundary::report_with_current(s,report,grant,c)}
pub(super) fn observe_own_process(s:&mut Interaction,outcome:&Value)->Result<Option<Value>,String>{own_process::attach(s,outcome)}
pub(super) fn own_process_records(s:&Interaction)->Vec<Value>{own_process::records(s)}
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
 let incoming=roles.contains_key("inquiry")&&(owner||inherited_request)||roles.contains_key("communication")&&(imperative||assistant&&(question||modal))||
  roles.contains_key("cognition")&&(assistant&&question||inherited_request)||roles.contains_key("communication")&&inherited_request||roles.contains_key("desire")&&owner;
 let topical=roles.contains_key("creative")&&(imperative||assistant&&(question||modal)||owner&&question||inherited_request);
 if !incoming&&!topical{return None;}
 Some(json!({"matrixRoot":root,"speechActLexicalRoles":roles,"ownerSubject":owner,"assistantSubject":assistant,"modal":modal,"imperative":imperative,"matrixInterrogative":interrogative,"receivers":receivers,"matrixTokenIds":covered,"contentIsAssertion":false,"creativeIntent":topical,"volitionalMatrix":roles.contains_key("desire")&&owner,"inheritedExplicitRequest":inherited_request}))
}
/// An original finite source matrix chain is formed from actual nested information-seeking
/// roles, not an enumerated list of request prefixes. Each layer has its own
/// independently covered speaker/recipient, modal and speech-act evidence.
fn matrix_paths<F>(nodes:&[Value],root:u64,roles:&BTreeMap<String,Value>,question:bool,language:&str,inventory:&Value,lookup:&mut F)->Result<Vec<(u64,Value)>,String>
where F:FnMut(&Value)->Result<BTreeMap<String,Value>,String>{
 fn walk<F>(nodes:&[Value],root:u64,roles:&BTreeMap<String,Value>,question:bool,language:&str,inventory:&Value,lookup:&mut F,chain:&[Value],seen:&BTreeSet<u64>,out:&mut Vec<(u64,Value)>)->Result<(),String>
 where F:FnMut(&Value)->Result<BTreeMap<String,Value>,String>{
  if seen.contains(&root){return Ok(());}let mut seen=seen.clone();seen.insert(root);
  for child in children(nodes,root).filter(|n|matches!(rel(n),"ccomp"|"xcomp")&&pos(n)=="VERB"){
   let Some(cid)=id(child)else{continue;};if seen.contains(&cid){continue;}
   let Some(matrix)=discourse_matrix(nodes,root,cid,roles,question||!chain.is_empty(),!chain.is_empty(),language,inventory)else{continue;};if matrix["creativeIntent"]==true{continue;}
   let mut path=chain.to_vec();path.push(matrix);let volitional=path.iter().any(|m|m["volitionalMatrix"]==true);
   // A bare desired event is not an information request. Continue through
   // independently acquired cognition/communication/inquiry matrices only.
   if path.last().is_some_and(|m|m["volitionalMatrix"]!=true){
    let ids=path.iter().flat_map(|m|m["matrixTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64)).collect::<Vec<_>>();
    let unique=ids.iter().copied().collect::<BTreeSet<_>>();if ids.len()==unique.len(){
     let scope=if path.len()==1{path[0].clone()}else{json!({"matrixRoot":path[0]["matrixRoot"],"matrixChain":path,"matrixTokenIds":ids,"volitionalInformationRequest":volitional,"contentIsAssertion":false,"independentMatrixScopesPreserved":true})};
     out.push((cid,scope));
    }
   }
   if children(nodes,cid).any(|n|matches!(rel(n),"ccomp"|"xcomp")&&pos(n)=="VERB"){
    let inner=lookup(child)?;if inner.contains_key("cognition")||inner.contains_key("communication")||inner.contains_key("inquiry")||inner.contains_key("desire"){walk(nodes,cid,&inner,true,language,inventory,lookup,&path,&seen,out)?;}
   }
  }Ok(())
 }
 let mut result=vec![];walk(nodes,root,roles,question,language,inventory,lookup,&[],&BTreeSet::new(),&mut result)?;Ok(result)
}
fn projected_graph(graph:&Value,root:u64,ids:&BTreeSet<u64>,removed:&BTreeSet<u64>)->Value{
 let mut g=graph.clone();let mut ns=graph["tokens"].as_array().into_iter().flatten().filter(|n|id(n).is_some_and(|i|ids.contains(&i)&&!removed.contains(&i))).cloned().collect::<Vec<_>>();
 for n in &mut ns{if id(n)==Some(root){n["head"]=json!(0);n["relation"]=json!("root");}}
 g["root"]=json!(root);g["tokens"]=json!(ns);g
}
fn read_embedded(s:&Interaction,model:&control_language_structure::StructureModel,g:&Value,rank:usize,bank:&mut control_language_structure::lexical_knowledge::Bank,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(vec![]);};let Some(root)=nodes.iter().find(|n|n["head"]==0&&pos(n)=="VERB")else{return Ok(vec![]);};let Some(rid)=id(root)else{return Ok(vec![]);};
 if !children(nodes,rid).any(|n|matches!(rel(n),"ccomp"|"xcomp")&&pos(n)=="VERB"){return Ok(vec![]);}
 let roles=lexical(model,root,bank,cancel)?;if roles.is_empty(){return Ok(vec![]);}
 let mut result=vec![];
 let paths=matrix_paths(nodes,rid,&roles,s.text.trim_end().ends_with('?'),"en",&Value::Null,&mut |n|lexical(model,n,bank,cancel))?;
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
 if !children(nodes,rid).any(|n|matches!(rel(n),"ccomp"|"xcomp")&&pos(n)=="VERB"){return Ok(vec![]);}
 let roles=foreign_lexical(language,pack,root,english,dictionary,cancel)?;if roles.is_empty(){return Ok(vec![]);}let question=s.text.trim_end().ends_with(['?','？']);let mut result=vec![];
 let paths=matrix_paths(nodes,rid,&roles,question,language,&pack.surface,&mut |n|foreign_lexical(language,pack,n,english,dictionary,cancel))?;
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
 }Ok(result)
}
pub(super) fn begin_foreign(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !super::turn_synthesis::live_expression_source(s,&s.source)||!s.meaning.is_null(){return Ok(false);}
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
 if readings.is_empty()||automatic_language::english_source_conflict(s,&selection,grant,cancel)?{return Ok(false);}
 if readings.len()>1{
  let languages=readings.values().filter_map(|r|r["sourceLanguage"].as_str()).collect::<BTreeSet<_>>();
  if languages.len()!=1{return Ok(false);}
  let language=languages.into_iter().next().unwrap().to_owned();
  return retain_ambiguity(s,readings.into_values().collect(),&language);
 }
 let row=readings.into_values().next().unwrap();let language=row["sourceLanguage"].as_str().unwrap_or("en").to_owned();
 s.meaning=row["meaning"].clone();s.interpretations=json!([{"meaning":s.meaning,"sourceConversationWitness":row,"originalUtteranceSource":s.source}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language=language;experience(s,"language.native-multilingual-matrix-content",1,Some(true),Value::Null);Ok(true)
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !super::turn_synthesis::live_expression_source(s,&s.source)||!s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto"){return Ok(false);}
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
  return retain_ambiguity(s,queries.into_values().collect(),"en");
 }
 Ok(false)
}
/// Keep the original read-only content alternatives in their exact live
/// lease as well as in ordinary retained conversation. A response number
/// selects an actual original query, never a new assertion or action.
fn retain_ambiguity(s:&mut Interaction,rows:Vec<Value>,language:&str)->Result<bool,String>{
 if rows.len()<2||rows.iter().any(|r|r["meaning"]["act"]!="query"||r["meaning"]["originalUtteranceSource"]!=s.source){return Ok(false);}
 let lease=s.evidence.source_packet_lease().map(str::to_owned);
 if s.source.starts_with("transient:")&&lease.is_none(){return Ok(false);}
 let options=rows.iter().enumerate().map(|(i,r)|format!("{}. {}",i+1,r["meaning"]["atoms"])).collect::<Vec<_>>().join("\n");
 s.discourse["pendingConversationIntent"]=seal(json!({"source":s.source,"originalText":s.text,"originalTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"originalSourceLanguage":language,"liveSourcePacketLease":lease,"projectIdentity":super::super::meaning_context::project_identity(s),"alternatives":rows}))?;
 let question=match language{"fr"=>"Je comprends votre question de plusieurs façons. Quelle relation voulez-vous dire ?","de"=>"Ich kann Ihre Frage auf mehrere Arten verstehen. Welche Beziehung meinen Sie?","ja"=>"質問には複数の解釈があります。どの関係を指していますか？",_=>"I can read your question in more than one way. Which relationship did you mean?"};
 s.language=language.into();s.meaning=json!({"act":"source-conversation-clarification","originalUtteranceSource":s.source,"originalScopePreserved":true});
 s.responses.push(json!({"text":format!("{question}\n{options}")}));
 reject(s,"source-conversation-intent-ambiguity",json!({"alternatives":rows,"originalScopePreserved":true}));Ok(true)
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
  let text=if matches!(s.language.as_str(),"fr"|"de"|"ja"){
   surface_graph::realize_multilingual(s,&b.atom,grant,cancel)?.and_then(|row|row["text"].as_str().map(str::to_owned))
  }else{realize_scoped_leaf(s,&json!(b.atom),grant,cancel)?};
  if let Some(text)=text{support.push(json!({"text":text,"atom":b.atom,"sources":b.sources,"epistemic":b.epistemic}));}
 }
 let (unknown,intro,caveat)=match s.language.as_str(){
  "fr"=>("Les éléments actuels établissent la relation elle-même, mais pas une cause distincte.","Voici les éléments qui étayent cette conclusion :","Ces éléments justifient le raisonnement, sans nécessairement établir un mécanisme causal."),
  "de"=>("Die vorliegenden Belege stützen die Beziehung selbst, aber keine eigenständige Ursache.","Diese Informationen stützen die Schlussfolgerung:","Sie begründen die Schlussfolgerung, aber nicht unbedingt einen Kausalmechanismus."),
  "ja"=>("現在の証拠は関係そのものを裏付けますが、別の原因までは特定できません。","この結論を裏付ける情報です。","これらは推論の根拠ですが、因果の仕組みを確定するとは限りません。"),
  _=>("The current evidence supplies the relationship itself, but does not establish a separate underlying cause.","Here is the supporting information:","This establishes the source reasoning, not necessarily a causal mechanism.")};
 if support.is_empty(){return Ok(Some(format!("{base} {unknown}")));}
 let combined=if s.language=="en"{compositional_response::realize(s,&support,grant,cancel)?.map(|(text,_)|text)}else{None}.unwrap_or_else(||support.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join(" "));
 Ok(Some(format!("{base} {intro} {combined} {caveat}")))
}
fn root_set(v:&Value)->BTreeSet<String>{
 let mut out=BTreeSet::new();let mut pending=vec![v];while let Some(v)=pending.pop(){match v{
  Value::Object(m) if m.get("topicAffinityOnly")==Some(&Value::Bool(true))||m.get("sharedContentIsNotNewProof")==Some(&Value::Bool(true))=>{},
  Value::Object(m)=>for(k,v)in m{if matches!(k.as_str(),"source"|"originalSource"|"utteranceSource"|"originalUtteranceSource"|"goalSource"|"priorQuerySource"|"originalLexicalSourceRoot"){if let Some(id)=v.as_str().filter(|x|!x.is_empty()){out.insert(id.into());}else if v.is_object(){pending.push(v);}}else if matches!(k.as_str(),"sources"|"sourceRoots"|"referenceSources"){out.extend(v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));if v.is_object(){pending.push(v);}}else if v.is_array()||v.is_object(){pending.push(v);}},
  Value::Array(values)=>pending.extend(values.iter().filter(|v|v.is_array()||v.is_object())),_=>{}
 }}out
}
fn pin(v:&Value)->Result<String,String>{let mut v=v.clone();if let Some(m)=v.as_object_mut(){m.remove("digest");}digest("control.source-conversation-intent",&v)}
fn seal(mut v:Value)->Result<Value,String>{v["digest"]=json!(pin(&v)?);Ok(v)}
pub(super) fn validated_entries(s:&Interaction)->impl Iterator<Item=&Value>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|v|v["schema"]==SCHEMA&&v["digest"].as_str()==pin(v).ok().as_deref())}
pub(super) fn entries(s:&Interaction)->Vec<Value>{validated_entries(s).cloned().collect()}
/// A live prior occurrence is reusable only in the exact reviewed lease
/// which produced its original native turn. Older index versions lacking
/// this binding are deliberately not treated as live evidence.
pub(super) fn live_row_current(s:&Interaction,r:&Value)->bool{
 let Some(lease)=s.evidence.source_packet_lease()else{return false;};
 r["actualLiveSourcePacketLease"]==lease&&r["actualOriginalProjectIdentity"]==json!(super::super::meaning_context::project_identity(s))&&r["originalText"].as_str().is_some_and(|text|r["actualOriginalTextSha256"]==asterion_store::persistence::hash(text.as_bytes()))
}
pub(super) fn live_source_is_current(s:&Interaction,source:&str)->bool{
 entries(s).iter().any(|r|r["originalSource"]==source&&live_row_current(s,r))
}
/// Actual conversation insertion order, not event chronology or source-id sort.
/// A source may have multiple independently retained clauses; keep its single
/// conversational position, never derive temporal order from a hash.
pub(super) fn utterance_language(s:&Interaction)->&str{
 // A response preference or a resumed project's original language is
 // not the language of this actual current owner source occurrence.
 let meaning=&s.meaning;let current=&s.discourse["actualNativeCurrentRequestLanguageSelection"];
 let native_current=(current["actualOriginalRequestSource"]==s.source&&current["actualOriginalRequestSha256"]==asterion_store::persistence::hash(s.text.as_bytes())&&current["actualNativeSourceLanguageEvidence"]["sourceEvidenceQualified"]==true).then(||current["actualNativeSourceLanguageEvidence"]["language"].as_str()).flatten();
 meaning["foreignRoleShape"]["language"].as_str().or_else(||meaning["actualSourceScopedPredication"]["actualOriginalCanonicalScopedAtom"]["arguments"][0]["language"].as_str()).or_else(||meaning["conversationIntent"]["sourceLanguage"].as_str()).or(native_current).filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")).unwrap_or(&s.language)
}
pub(super) fn retained_source_language(s:&Interaction,source:&str)->Option<String>{if s.source==source&&utterance_language(s)!="auto"{return Some(utterance_language(s).to_owned());}entries(s).into_iter().find(|r|r["originalSource"]==source).and_then(|r|r["originalLanguage"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")).map(str::to_owned))}
/// Retain the latest actual proposition discourse, excluding future spans
/// and the current original clause. Multiple same-turn scopes are not one
/// proposition, and remain independent alternatives for later reference.
pub(super) fn proposition_group_available(s:&Interaction,group:&Value)->bool{super::super::meaning_context::proposition_group_available(s,group)||entries(s).iter().any(|r|r["originalSource"]==group["actualOriginalSource"]&&r["actualPropositionFocus"].as_array().is_some_and(|v|v.contains(group)))}
pub(super) fn proposition_source_label(s:&Interaction,group:&Value)->Option<String>{let(a,b)=group["actualOriginalSourceSpan"][0].as_u64().zip(group["actualOriginalSourceSpan"][1].as_u64())?;for r in entries(s).into_iter().filter(|r|r["originalSource"]==group["actualOriginalSource"]){let start=r["originalUtteranceByteSpan"][0].as_u64().unwrap_or(u64::MAX);if let Some(text)=a.checked_sub(start).zip(b.checked_sub(start)).and_then(|(a,b)|r["originalText"].as_str()?.get(a as usize..b as usize)){return Some(text.chars().take(240).collect());}}None}
pub(super) fn retained_proposition_groups(s:&Interaction)->Vec<Value>{let rows=entries(s);let mut selected=vec![];let mut source=None::<String>;let mut seen=BTreeSet::new();for row in rows{let Some(id)=row["originalSource"].as_str()else{continue;};if source.as_ref().is_some_and(|v|v!=id){break;}for group in row["actualPropositionFocus"].as_array().into_iter().flatten(){let Some((a,b))=group["actualOriginalSourceSpan"][0].as_u64().zip(group["actualOriginalSourceSpan"][1].as_u64())else{continue;};if id==s.source&&(a>=s.source_text_origin_offset||b>s.source_text_origin_offset){continue;}let key=json!([id,a,b,group["actualOriginalAnswerBindings"],group["actualGroundedPropositions"]]).to_string();if !seen.insert(key){continue;}source=Some(id.to_owned());selected.push(group.clone());}if source.is_none(){// A newer independently admitted topic with no proposition is not a license to recall an old unrelated fact.
 if row["actualAdmittedAct"].as_str().is_some_and(|v|v!="conversation-sequence"&&v!="source-proposition-discourse-query")&&id!=s.source{break;}}}selected}
pub(super) fn retained_source_order(s:&Interaction)->Vec<String>{let mut seen=BTreeSet::new();entries(s).into_iter().filter_map(|r|r["originalSource"].as_str().map(str::to_owned)).filter(|source|seen.insert(source.clone())).collect()}
pub(super) fn choose(s:&mut Interaction)->Result<bool,String>{
 let pending=s.discourse["pendingConversationIntent"].clone();if pending["digest"].as_str()!=pin(&pending).ok().as_deref(){return Ok(false);}
 let Some(source)=pending["source"].as_str()else{return Ok(false);};
 if !registered_utterance(source){
  let Some(lease)=s.evidence.source_packet_lease()else{return Ok(false);};
  let Some(original)=pending["originalText"].as_str()else{return Ok(false);};
  if !super::turn_synthesis::live_expression_source(s,&s.source)||!source.starts_with("transient:")||!s.source.starts_with("transient:")||pending["liveSourcePacketLease"]!=lease||pending["projectIdentity"]!=json!(super::super::meaning_context::project_identity(s))||pending["originalTextSha256"]!=asterion_store::persistence::hash(original.as_bytes())||!entries(s).iter().any(|r|r["originalSource"]==source&&r["originalText"]==original){return Ok(false);}
 }
 let Some(rows)=pending["alternatives"].as_array()else{return Ok(false);};
 let raw=normalized(&s.text);if !raw.starts_with("option ")&&entries(s).first().is_none_or(|r|r["originalSource"]!=source){return Ok(false);}let n=raw.strip_prefix("option ").unwrap_or(&raw).parse::<usize>().ok().and_then(|n|n.checked_sub(1));let Some(row)=n.and_then(|n|rows.get(n))else{return Ok(false);};
 let mut meaning=row["meaning"].clone();let atoms=decode::<Vec<Atom>>(&meaning["atoms"],"selected conversational semantic content")?;for a in atoms{a.validate(false)?;}
 if meaning["act"]!="query"||meaning["originalUtteranceSource"]!=source{return Ok(false);}
 meaning["clarifiedBy"]=json!({"source":source,"choiceSource":s.source,"referenceSources":[source,s.source],"originalSourceText":pending["originalText"],"selectedAlternative":n});
 s.meaning=meaning;s.interpretations=json!([{"meaning":s.meaning,"sourceConversationWitness":row,"originalUtteranceSource":source}]);s.discourse.as_object_mut().map(|o|o.remove("pendingConversationIntent"));s.phase="interpret".into();s.pending=None;s.blocker=Value::Null;let selected_language=pending["originalSourceLanguage"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")).unwrap_or("en");if s.language=="auto"{s.language=selected_language.into();}Ok(true)
}
/// Keep actual source meaning even when complete downstream proofs are too
/// large for a durable discourse row. A compact view retains exact original
/// source terms/spans and the full receipt digest; omissions stay explicit.
fn compact_field(v:&Value,limit:u64)->Value{
 if crate::cognition::workspace::serialized_extent(v).is_ok_and(|n|n<=limit){return v.clone();}
 let candidates=v["candidateObligations"].as_array().into_iter().flatten().take(24).map(|r|json!({"clauseId":r["clauseId"],"predicateSpan":r["predicateSpan"],"originalPredicate":r["originalPredicate"],"originalArgumentRoles":r["originalArgumentRoles"].as_array().into_iter().flatten().take(8).map(|a|json!({"originalSpan":a["originalSpan"],"originalText":a["originalText"],"role":a["role"]})).collect::<Vec<_>>(),"parentRelation":r["parentRelation"],"directiveMorphology":r["directiveMorphology"],"negativeDirectiveSignal":r["negativeDirectiveSignal"],"meaningEstablished":false})).collect::<Vec<_>>();
 json!({"compactSourceView":true,"fullOriginalReceiptDigest":digest("control.source-conversation-large-field",v).ok(),"originalSha256":v["originalSha256"],"sourceStructureRevision":v["sourceStructureRevision"],"candidateObligations":candidates,"originalCandidateObligationCount":v["candidateObligations"].as_array().map(Vec::len),"originalPriorAtom":v["priorAtom"],"actualReplacementAtoms":v["replacementAtoms"],"sourceRoots":root_set(v),"originalScopeNotCompletelyCopied":true,"originalMeaningNotReconstructed":true})
}
fn compact_turn(row:&Value)->Result<Value,String>{
 if row["boundedSourceMeaningView"]==true{return Ok(row.clone());}
 let mut v=json!({"schema":SCHEMA,"actualPropositionFocus":row["actualPropositionFocus"],"actualComposedScopeFocus":row["actualComposedScopeFocus"],"actualContextualOperationSelectionObservation":row["actualContextualOperationSelectionObservation"],"originalSource":row["originalSource"],"originalText":row["originalText"],"originalLanguage":row["originalLanguage"],"actualLiveSourcePacketLease":row["actualLiveSourcePacketLease"],"actualOriginalProjectIdentity":row["actualOriginalProjectIdentity"],"actualOriginalTextSha256":row["actualOriginalTextSha256"],"originalUtteranceByteSpan":row["originalUtteranceByteSpan"],"actualAdmittedAct":row["actualAdmittedAct"],"sourceOnlyUnresolvedTurn":row["sourceOnlyUnresolvedTurn"],"semanticAtoms":row["semanticAtoms"],"actualSourceRoleParticipants":row["actualSourceRoleParticipants"],"actualOriginalSourceRoleOccurrences":row["actualOriginalSourceRoleOccurrences"],"independentClauseActs":row["independentClauseActs"],"sourceRoots":row["sourceRoots"],"actualOriginalIntentSourceRoots":row["actualOriginalIntentSourceRoots"],"actualIndependentAnswerProofSourceRoots":row["actualIndependentAnswerProofSourceRoots"],"actualAnswerProofSourceWithdrawalApplied":row["actualAnswerProofSourceWithdrawalApplied"],"priorTurnLinks":row["priorTurnLinks"],"actualTopicAffinityReconstructedFromSourceRoles":row["actualTopicAffinityReconstructedFromSourceRoles"],"verifiedAnswerStatus":row["verifiedAnswerStatus"],"responseDigest":row["responseDigest"],"fullSourceTurnReceiptDigest":row["digest"],"boundedSourceMeaningView":true,"omittedStructuresNotReconstructed":true,"effectAuthorityChanged":false});
 if row["actualObservedOwnObjectiveProcess"].is_object(){v["actualObservedOwnObjectiveProcess"]=row["actualObservedOwnObjectiveProcess"].clone();}
 if row["actualNativePreparedReply"].is_object(){v["actualNativePreparedReply"]=row["actualNativePreparedReply"].clone();}
 if row["actualNativeLanguageRepresentation"].is_object(){v["actualNativeLanguageRepresentation"]=row["actualNativeLanguageRepresentation"].clone();}
 if row["actualRecoverablePreviousNativeLanguageRepresentation"].is_object(){v["actualRecoverablePreviousNativeLanguageRepresentation"]=row["actualRecoverablePreviousNativeLanguageRepresentation"].clone();}
 if row["correctionReceipt"].is_object(){v["correctionReceipt"]=compact_field(&row["correctionReceipt"],4<<10);}
 if row["sourceSpeechIntent"].is_object(){v["sourceSpeechIntent"]=compact_field(&row["sourceSpeechIntent"],4<<10);}
 seal(v)
}
fn semantic_participants(atoms:&[Atom])->BTreeSet<String>{let mut out=BTreeSet::new();for a in atoms{for(i,v)in a.arguments.iter().enumerate(){if a.predicate=="be"&&i>0||a.predicate=="event_argument"&&i!=2||matches!(a.predicate.as_str(),"event_relation"|"event_grammatical_tense"|"event_source_statement"){continue;}if let Some(v)=v.as_str().filter(|v|!matches!(*v,"i"|"me"|"you"|"we"|"us")){out.insert(v.into());}}}out}
/// A single, source-indexed conversation graph records actual admitted acts
/// from every native route. Prior question, topic, goal, correction and
/// response receipts are links, not copied world knowledge.
pub(super) fn observe(s:&mut Interaction)->Result<(),String>{
 if !matches!(s.phase.as_str(),"done"|"blocked")||!super::turn_synthesis::live_expression_source(s,&s.source){return Ok(());}
 let mut rows=entries(s);let mut roots=root_set(&s.meaning);roots.insert(s.source.clone());let mut intent_roots=roots.clone();let proof_roots=root_set(&s.answers);roots.extend(proof_roots.iter().cloned());
 let mut links=vec![];let atoms=atoms(&s.meaning).unwrap_or_default();let members=semantic_participants(&atoms);let source_span=json!([s.source_text_origin_offset,s.source_text_origin_offset.saturating_add(s.text.len()as u64)]);
 let clauses=s.answers["clauses"].as_array().into_iter().flatten().filter_map(|r|{
  let act=r["meaning"]["act"].as_str()?;let span=r.get("sourceSpan").cloned().unwrap_or_else(||json!([r["clause"]["startByte"],r["clause"]["endByte"]]));let (a,b)=span[0].as_u64().zip(span[1].as_u64())?;let original=s.text.get(a as usize..b as usize)?;if original!=r.get("originalText").or_else(||r["clause"].get("text"))?.as_str()?{return None;}
  Some(json!({"sourceSpan":[s.source_text_origin_offset.saturating_add(a),s.source_text_origin_offset.saturating_add(b)],"originalText":original,"admittedAct":act,"atoms":compact_field(&r["meaning"]["atoms"],8<<10),"intent":compact_field(&r["meaning"]["conversationIntent"],8<<10),"answered":r["answered"],"sourceScopedOnly":true}))
 }).collect::<Vec<_>>();
 for old in &rows{let Some(src)=old["originalSource"].as_str()else{continue;};if src==s.source{if old["originalUtteranceByteSpan"]!=source_span&&old["originalUtteranceByteSpan"][1].as_u64().is_some_and(|end|end<=s.source_text_origin_offset){links.push(json!({"source":src,"sourceSpan":old["originalUtteranceByteSpan"],"relation":"preceding-independent-clause-in-same-utterance","actualAdmittedAct":old["actualAdmittedAct"],"sequenceNotNewProof":true}));}continue;}
  if roots.contains(src){links.push(json!({"source":src,"relation":"explicit-source-dependency"}));continue;}
  // Mere shared role/entity/content affinity is re-derived from the
  // retained exact semantic atoms by the shared semantic context resolver.
  // It is not a source dependency and must not retract this turn if
  // another turn mentioning the same entity is removed.

 }
 let proposition_focus=super::discourse_proposition_context::focus(s);let composed_focus=super::composed_scope::retained_focus(s);let operation_observation=super::intent_context::contextual_operation_observation(s)?;roots.extend(root_set(&operation_observation));intent_roots.extend(root_set(&operation_observation));let mut row=seal(json!({"schema":SCHEMA,"actualContextualOperationSelectionObservation":operation_observation,"actualPropositionFocus":proposition_focus,"actualComposedScopeFocus":composed_focus,"originalSource":s.source,"originalText":s.text,"originalLanguage":utterance_language(s),"actualLiveSourcePacketLease":if s.source.starts_with("transient:"){s.evidence.source_packet_lease()}else{None},"actualOriginalProjectIdentity":super::super::meaning_context::project_identity(s),"actualOriginalTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"originalUtteranceByteSpan":source_span,"actualAdmittedAct":s.meaning["act"],"sourceOnlyUnresolvedTurn":s.meaning["act"].is_null(),"semanticAtoms":atoms,"actualSourceRoleParticipants":members,"actualOriginalSourceRoleOccurrences":super::referent_context::source_occurrences::current_role_occurrences(s),"independentClauseActs":clauses,"crossClauseConjunctionAssumed":false,"sourceSpeechIntent":compact_field(&s.meaning["conversationIntent"],12<<10),"sourceSynthesisIntent":compact_field(&s.meaning["acquiredIntent"],12<<10),"originalSourceObligationContract":compact_field(&s.meaning["sourceObligationContract"],32<<10),"sourceRoots":roots,"actualOriginalIntentSourceRoots":intent_roots,"actualIndependentAnswerProofSourceRoots":proof_roots,"priorTurnLinks":links,"actualTopicAffinityReconstructedFromSourceRoles":true,"verifiedAnswerStatus":s.answers["status"],"correctionReceipt":compact_field(&s.revision_receipt,16<<10),"responseDigest":digest("control.conversation-response",&json!(s.responses))?,"effectAuthorityChanged":false}))?;
 // The common meaning graph owns full accepted semantic scope. This
 // conversational index retains exact original turn text, proposition
 // bindings, links, and source roots; duplicate implementation receipts
 // can be compacted without silently truncating original meaning.
 let existing_extent=crate::cognition::workspace::serialized_extent(&s.discourse[FIELD])?;
 let resident=crate::cognition::workspace::serialized_extent(s)?;
 let budget=if s.meaning_memory_grant>0{existing_extent.saturating_add(s.meaning_memory_grant.saturating_sub(resident.saturating_mul(4))/4)}else{existing_extent.max(128<<10)};
 if crate::cognition::workspace::serialized_extent(&row)?>budget.saturating_sub(existing_extent).max(existing_extent/rows.len().max(1)as u64){
  row=compact_turn(&row)?;
 }
 rows.retain(|r|r["originalSource"]!=s.source||r["originalUtteranceByteSpan"]!=source_span);rows.insert(0,row.clone());
 let mut extent=crate::cognition::workspace::serialized_extent(&rows)?;
 if extent>budget{for old in rows.iter_mut().rev(){let compact=compact_turn(old)?;let before=crate::cognition::workspace::serialized_extent(old)?;let after=crate::cognition::workspace::serialized_extent(&compact)?;if after<before{*old=compact;extent=extent.saturating_sub(before-after);}if extent<=budget{break;}}}
 // Physical resource admission may leave this auxiliary index unresolved.
 // Do not discard older source scopes to manufacture a complete new view.
 // The authoritative accepted graph remains available and revalidates
 // any subsequent reference independently of this convenience index.
 if extent<=budget{s.discourse[FIELD]=json!(rows);if s.answers.is_object(){s.answers["sourceConversationIntent"]=json!({"source":s.source,"admittedAct":row["actualAdmittedAct"],"priorTurnLinks":links,"matrixIntent":row["sourceSpeechIntent"],"originalContentPreserved":true,"actualRetainedConversationSourceCount":s.discourse[FIELD].as_array().map(Vec::len)});}}
 else{s.discourse["sourceConversationIndexResourceBoundary"]=json!({"originalSource":s.source,"actualOriginalSourceSpan":source_span,"actualOriginalTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"requiredIndexBytes":extent,"admittedIndexBytes":budget,"actualOriginalMeaningGraphRemainsAuthoritative":true,"completeContextIndexNotEstablished":true});}

 Ok(())
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut r=entries(s).iter().flat_map(|v|root_set(v)).collect::<BTreeSet<_>>();r.extend(root_set(&s.discourse["pendingConversationIntent"]));r.extend(super::discourse_proposition_context::pending_roots(s));r.extend(root_set(&s.discourse["actualHistoricalNativeRepresentationRenewal"]));r}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{let mut rows=vec![];for mut row in entries(s){if root_set(&row).is_disjoint(removed){rows.push(row);continue;}
 // The original owner reference/intent survives withdrawal of an answer
 // proof only when all independently retained original meaning roots
 // survive. Legacy receipts without this split remain conservative.
 let Some(intent)=row["actualOriginalIntentSourceRoots"].as_array().map(|v|v.iter().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>())else{continue;};let Some(source)=row["originalSource"].as_str()else{continue;};if !intent.contains(source)||!intent.is_disjoint(removed)||row["originalText"].as_str().is_none_or(|v|row["actualOriginalTextSha256"]!=asterion_store::persistence::hash(v.as_bytes())){continue;}
 // Drop every evidence-bearing answer projection before re-sealing an
 // original source turn. A later source inquiry must obtain fresh proof.
 if let Some(fields)=row.as_object_mut(){for key in ["actualPropositionFocus","actualComposedScopeFocus","actualObservedOwnObjectiveProcess","correctionReceipt","responseDigest","actualIndependentAnswerProofSourceRoots","actualNativePreparedReply","actualNativeLanguageRepresentation","actualRecoverablePreviousNativeLanguageRepresentation"]{fields.remove(key);}}
 row["actualIndependentAnswerProofSourceRoots"]=json!([]);row["sourceRoots"]=json!(intent);row["verifiedAnswerStatus"]=json!("source-proof-withdrawn-original-meaning-retained");row["actualAnswerProofSourceWithdrawalApplied"]=json!(true);
 if let Some(links)=row["priorTurnLinks"].as_array_mut(){links.retain(|r|root_set(r).is_disjoint(removed));}
 if root_set(&row).is_disjoint(removed){if let Ok(record)=seal(row){rows.push(record);}}
 }let pending=&s.discourse["pendingConversationIntent"];let renewal=&s.discourse["actualHistoricalNativeRepresentationRenewal"];let renewal_roots=root_set(renewal);let keep_renewal=renewal.is_object()&&!renewal_roots.is_empty()&&renewal_roots.is_disjoint(removed)&&rows.iter().any(|r|r["originalSource"]==renewal["actualOriginalSource"]&&r["actualOriginalTextSha256"]==renewal["actualRenewalIdentity"][2]&&r["actualOriginalProjectIdentity"]==renewal["actualRenewalIdentity"][4]);json!({(FIELD):rows,"pendingConversationIntent":if root_set(pending).is_disjoint(removed){pending.clone()}else{Value::Null},"pendingPropositionDiscourseReference":super::discourse_proposition_context::surviving_pending(s,removed),"actualHistoricalNativeRepresentationRenewal":if keep_renewal{renewal.clone()}else{Value::Null}})}

/// Retain the native's exact final prepared response in its existing source
/// conversation row. This is language context, not a verified world fact or
/// a claim that the Android surface actually displayed it.
pub(super) fn retain_native_prepared_reply(s:&mut Interaction,answer:&str)->Result<(),String>{
 if answer.is_empty()||!matches!(s.phase.as_str(),"done"|"blocked")||!super::turn_synthesis::live_expression_source(s,&s.source){return Ok(());}
 let mut rows=entries(s);let hash=asterion_store::persistence::hash(s.text.as_bytes());let project=json!(super::super::meaning_context::project_identity(s));
 let Some(row)=rows.iter_mut().find(|r|r["originalSource"]==s.source&&r["actualOriginalTextSha256"]==hash&&r["actualOriginalProjectIdentity"]==project)else{return Ok(());};
 let mut roots=root_set(&s.answers);roots.insert(s.source.clone());let existing=root_set(row);roots.extend(existing);
 let n=(answer.len()as u64).saturating_mul(8);if super::super::serialized_extent(s)?.saturating_mul(8).saturating_add(n)>s.meaning_memory_grant{return Ok(());}
 row["actualNativePreparedReply"]=json!({"actualPreparedText":answer,"actualPreparedTextSha256":asterion_store::persistence::hash(answer.as_bytes()),
  "actualOriginalSource":s.source,"sourceRoots":roots,"actualNativeResponseNotWorldEvidence":true,"actualHostDeliveryNotEstablished":true,"externalEffectsAuthorized":false});
 let representation=&s.learned_dialogue["actualCurrentNativeLanguageRepresentation"];
 if s.learned_dialogue["checkpointSha256"].as_str().is_some_and(|pin|exact_learned_vector(representation,&s.text,pin).is_some()){
  row["actualNativeLanguageRepresentation"]=representation.clone();let existing=root_set(row);let mut roots=existing;roots.extend(s.learned_dialogue["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));row["sourceRoots"]=json!(roots);
 }
 *row=seal(row.clone())?;s.discourse[FIELD]=json!(rows);Ok(())
}
/// Source-aware chronological dialogue prefix for the native numerical
/// model. Recent turns and relevant earlier source topics compete for the
/// actual model context extent; source bytes and speaker boundaries are
/// preserved, never paraphrased into invented owner/assistant turns.
pub(super) fn exact_learned_vector(row:&Value,text:&str,pin:&str)->Option<Vec<f64>>{
 if !matches!(row["schema"].as_str(),Some("asterion.control.native-learned-contextual-representation/1"|"asterion.control.native-learned-contextual-representation/2"))||row["checkpointSha256"]!=pin||
    row["originalTextSha256"]!=asterion_store::persistence::hash(text.as_bytes())||row["actualNativeNumericalContextObserved"]!=true||
    row["actualSemanticEquivalenceEstablished"]!=false{return None;}
 let values=row["actualNativeStateVector"].as_array()?;
 if row["schema"]=="asterion.control.native-learned-contextual-representation/2"&&(!row["actualFinalAndWholeSourcePooledComponents"].as_bool().unwrap_or(false)||row["actualComponentWidth"].as_u64().and_then(|v|v.checked_mul(2))!=Some(values.len()as u64)||row["actualOriginalPositionsRepresented"]!=row["actualEncodedOriginalTokens"]){return None;}
 let vector=values.iter().map(Value::as_f64).collect::<Option<Vec<_>>>()?;
 if vector.is_empty()||vector.iter().any(|v|!v.is_finite())||row["actualNativeStateVectorSha256"]!=asterion_store::persistence::hash(&serde_json::to_vec(values).ok()?){return None;}Some(vector)
}
/// Re-derive an earlier exact original conversation source when the native
/// learned checkpoint evolves. Coordinates from different learned spaces
/// are never compared. A recoverable previous representation remains
/// available for exact rollback; source withdrawal removes both.
/// A partially processed long source keeps its own renewable causal state
/// in the same discourse scope, not an unbound process-local cache.
pub(super) fn refresh_historical_native_context(s:&mut Interaction,pin:&str,memory:u64,work:u64,c:&AtomicBool)->Result<u64,String>{
 if work==0||pin.is_empty()||exact_learned_vector(&s.learned_dialogue["actualCurrentNativeLanguageRepresentation"],&s.text,pin).is_none(){return Ok(0);}
 let project=json!(super::super::meaning_context::project_identity(s));let referenced=super::grounded_reference_sources(s);
 let allocated=super::super::serialized_extent(s)?.saturating_mul(8);let free=memory.saturating_sub(allocated);
 if free==0{return Ok(0);}
 let mut rows=entries(s);let original_rows_extent=super::super::serialized_extent(&rows)?;let row_bytes=original_rows_extent.saturating_mul(4);if row_bytes>free{return Ok(0);}
 let query=s.text.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect::<BTreeSet<_>>();
 let lease=s.discourse["actualHistoricalNativeRepresentationRenewal"].clone();
 let mut candidates=Vec::new();
 for(i,row)in rows.iter_mut().enumerate(){
  let Some(source)=row["originalSource"].as_str()else{continue;};let Some(text)=row["originalText"].as_str()else{continue;};
  if source==s.source||row["actualOriginalProjectIdentity"]!=project||row["actualOriginalTextSha256"]!=asterion_store::persistence::hash(text.as_bytes())||(!registered_utterance(source)&&!live_row_current(s,row)){continue;}
  if exact_learned_vector(&row["actualNativeLanguageRepresentation"],text,pin).is_some(){continue;}
  // Exact rollback needs no numerical recomputation.
  if exact_learned_vector(&row["actualRecoverablePreviousNativeLanguageRepresentation"],text,pin).is_some(){
   let current=row["actualNativeLanguageRepresentation"].clone();row["actualNativeLanguageRepresentation"]=row["actualRecoverablePreviousNativeLanguageRepresentation"].clone();row["actualRecoverablePreviousNativeLanguageRepresentation"]=current;*row=seal(row.clone())?;continue;
  }
  let preceding=&row["actualNativeLanguageRepresentation"];let Some(old_pin)=preceding["checkpointSha256"].as_str()else{continue;};if exact_learned_vector(preceding,text,old_pin).is_none(){continue;}
  let id=json!([source,row["originalUtteranceByteSpan"],row["actualOriginalTextSha256"],pin,project]);
  let words=text.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect::<BTreeSet<_>>();
  let overlap=query.intersection(&words).count();let continued=lease["actualRenewalIdentity"]==id;
  candidates.push((continued,referenced.contains(source),overlap,i,id));
 }
 candidates.sort_by(|a,b|b.0.cmp(&a.0).then(b.1.cmp(&a.1)).then(b.2.cmp(&a.2)).then(a.3.cmp(&b.3)));
 let mut remaining=work;let mut continuation=Value::Null;let mut refreshed=0u64;let mut added=0u64;
 for(_,_,_,i,id)in candidates{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native retained source representation renewal".into());}if remaining==0{break;}
  let text=rows[i]["originalText"].as_str().ok_or("E_INTEGRITY: exact historical source text")?.to_owned();
  let cursor=(lease["actualRenewalIdentity"]==id).then(||lease.get("actualOriginalRepresentationCursor")).flatten();
  let available=free.saturating_sub(row_bytes).saturating_sub(added);let before=remaining;
  match control_language_structure::causal_sequence::conversation_runtime::represent_resumable(pin,&text,cursor,available,remaining,c){
   Ok(mut receipt)=>{remaining=receipt["remainingWork"].as_u64().filter(|v|*v<=before).ok_or("E_EVIDENCE: exact historical numerical work")?;
    if receipt["actualNativeRepresentationComplete"]==false{
     let saved=receipt.as_object_mut().and_then(|v|v.remove("actualRepresentationContinuation")).filter(Value::is_object).ok_or("E_INTEGRITY: historical numerical renewal cursor")?;
     let mut roots=root_set(&rows[i]);roots.extend(s.learned_dialogue["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));if let Some(source)=rows[i]["originalSource"].as_str(){roots.insert(source.to_owned());}let next=json!({"actualRenewalIdentity":id,"actualOriginalSource":rows[i]["originalSource"],"sourceRoots":roots,"actualOriginalRepresentationCursor":saved,"actualOriginalSourceRetained":true,"externalEffectsAuthorized":false});
     if super::super::serialized_extent(&next)?.saturating_mul(8)<=available{continuation=next;}break;
    }
    if exact_learned_vector(&receipt,&text,pin).is_none(){return Err("E_INTEGRITY: renewed historical native representation".into());}
    let additional=super::super::serialized_extent(&receipt)?.saturating_mul(8);if additional>available{break;}added=added.saturating_add(additional);
    let row=&mut rows[i];row["actualRecoverablePreviousNativeLanguageRepresentation"]=row["actualNativeLanguageRepresentation"].clone();row["actualNativeLanguageRepresentation"]=receipt;let mut roots=root_set(row);roots.extend(s.learned_dialogue["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));row["sourceRoots"]=json!(roots);*row=seal(row.clone())?;refreshed+=1;
   },
   Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),
   Err(_)=>{remaining=0;break;}
  }
 }
 let delta=super::super::serialized_extent(&rows)?.saturating_sub(original_rows_extent).saturating_mul(8);let continuation_extent=super::super::serialized_extent(&continuation)?.saturating_mul(8);if delta.saturating_add(continuation_extent)<=free{s.discourse[FIELD]=json!(rows);s.discourse["actualHistoricalNativeRepresentationRenewal"]=continuation;s.learned_dialogue["actualHistoricalNativeRepresentationsRenewed"]=json!(refreshed);}
 Ok(work.saturating_sub(remaining))
}
pub(super) fn learned_association(current:&[f64],prior:&[f64])->Option<f64>{
 if current.len()!=prior.len()||current.is_empty(){return None;}
 let dot=current.iter().zip(prior).map(|(a,b)|a*b).sum::<f64>();let a=current.iter().map(|x|x*x).sum::<f64>();let b=prior.iter().map(|x|x*x).sum::<f64>();
 let norm=(a*b).sqrt();(norm.is_finite()&&norm>0.&&dot.is_finite()).then(||(dot/norm).clamp(-1.,1.))
}
/// Actual learned representations can propose strategy transfer from the
/// same project's earlier source-bound execution observations. They neither
/// admit a missing prerequisite nor prove that an analogous objective is
/// fulfilled. Distinct outcomes, including relevant unsuccessful attempts,
/// modify only the marginal preference of an already applicable mechanism.
pub(super) fn native_mechanism_associations(s:&Interaction)->Value{
 let model=s.learned_dialogue["checkpointSha256"].as_str().unwrap_or("");let Some(current)=exact_learned_vector(&s.learned_dialogue["actualCurrentNativeLanguageRepresentation"],&s.text,model)else{return Value::Null;};
 let mut observations=BTreeMap::<(String,String),(u8,f64,String)>::new();
 for row in validated_entries(s){let Some(source)=row["originalSource"].as_str()else{continue;};let Some(text)=row["originalText"].as_str()else{continue;};if source==s.source||text==s.text{continue;}
  let Some(old)=exact_learned_vector(&row["actualNativeLanguageRepresentation"],text,model)else{continue;};let Some(association)=learned_association(&current,&old)else{continue;};if association<=0.{continue;}
  let Some(body)=own_process::validated_process_body(s,row)else{continue;};let strength=association*association;
  for attempt in body["actualObservedMechanismAttempts"].as_array().into_iter().flatten(){let Some(id)=attempt["mechanism"].as_str()else{continue;};
   let positive=attempt["actualLocalObligationComplete"]==true&&attempt["actualCurrentLocalProofSurfaceComplete"]==true;
   let negative=attempt["actualSourceCandidateProduced"]==true&&attempt["actualLocalOutcomeRecorded"]==true&&attempt["actualLocalObligationComplete"]==false&&attempt["actualLocalAttributedEvidenceDelivered"]==false;
   if !positive&&!negative{continue;}let Some(pin)=attempt["actualOriginalAttemptDigest"].as_str()else{continue;};let state=if positive{1}else{2};
   observations.entry((id.to_owned(),source.to_owned())).and_modify(|previous|{if previous.0!=state{previous.0=3;}previous.1=previous.1.max(strength);}).or_insert((state,strength,pin.to_owned()));
  }
 }
 let mut scores=BTreeMap::<String,(f64,f64,u64,u64)>::new();for ((mechanism,_),(state,weight,_))in &observations{let entry=scores.entry(mechanism.clone()).or_default();match state{1=>entry.0+=weight,2=>entry.1+=weight,_=>entry.3+=1};entry.2+=1;}
 if scores.is_empty(){return Value::Null;}
 let evidence=observations.iter().map(|((mechanism,source),(state,weight,pin))|json!({"actualObservedMechanism":mechanism,"actualOriginalHistoricalSource":source,"actualHistoricalOutcomeState":state,"actualLearnedContextStrength":weight,"actualOriginalMechanismAttemptDigest":pin})).collect::<Vec<_>>();
 let mechanisms=scores.into_iter().map(|(id,(positive,negative,count,competing))|(id,json!({"actualPositiveWeightedSourceObservations":positive,"actualNegativeWeightedSourceObservations":negative,"actualDistinctSourceObservations":count,"actualCompetingObservationCount":competing,"actualLearnedStrategyMarginalPreference":1.+0.25*(positive-negative)/(positive+negative+4.),"actualCurrentCompetenceNotEstablishedByAssociation":true}))).collect::<serde_json::Map<String,Value>>();
 json!({"schema":"asterion.control.native-learned-source-strategy-associations/1","actualModelCheckpointSha256":model,"actualCurrentOriginalSource":s.source,"actualCurrentOriginalTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalOutcomeEvidenceDigest":digest("control.native-learned-strategy-evidence",&json!(evidence)).ok(),"actualObservedMechanismSourceCount":evidence.len(),"actualMechanismAssociations":mechanisms,"actualSourcePrerequisitesOrEffectAuthorityChanged":false,"actualIndependentCompetenceEstablished":false})
}
pub(super) fn native_language_prefix_packer(s:&Interaction)->impl Fn(u64,u64,bool)->Result<(String,Value),String>+'_ {
 let mut rows=vec![];let mut seen=BTreeSet::new();let project=json!(super::super::meaning_context::project_identity(s));let model=s.learned_dialogue["checkpointSha256"].as_str().unwrap_or("");let current=exact_learned_vector(&s.learned_dialogue["actualCurrentNativeLanguageRepresentation"],&s.text,model);let terms=|v:&str|v.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect::<BTreeSet<_>>();let query=terms(&s.text);let exact_reference_roots=super::grounded_reference_sources(s);
 for (position,row) in validated_entries(s).enumerate(){
  let Some(source)=row["originalSource"].as_str()else{continue;};let Some(text)=row["originalText"].as_str()else{continue;};
  let digest=asterion_store::persistence::hash(text.as_bytes());
  if source==s.source||row["actualOriginalProjectIdentity"]!=project||row["actualOriginalTextSha256"]!=digest||
   !registered_utterance(source)&&!live_row_current(s,row){continue;}
  // Repeated native observations of one exact source occurrence are not
  // repeated utterances. Different clauses or spans remain independent.
  let occurrence=json!([source,row["originalUtteranceByteSpan"],digest]).to_string();if !seen.insert(occurrence){continue;}
  let mut transcript_bytes=("\n[user]\n\n".len()+text.len())as u64;let reply=&row["actualNativePreparedReply"];let mut actual_reply=None;
  if reply["actualOriginalSource"]==source&&reply["externalEffectsAuthorized"]==false{
   if let Some(answer)=reply["actualPreparedText"].as_str().filter(|v|reply["actualPreparedTextSha256"]==asterion_store::persistence::hash(v.as_bytes())){transcript_bytes=transcript_bytes.saturating_add(("\n[assistant]\n\n".len()+answer.len())as u64);actual_reply=Some(answer);}
  }
  let relevant=query.intersection(&terms(text)).count();let association=current.as_ref().and_then(|v|exact_learned_vector(&row["actualNativeLanguageRepresentation"],text,model).and_then(|old|learned_association(v,&old))).unwrap_or(0.);
  let referenced=exact_reference_roots.contains(source);let minimum=[("user",Some(text)),("assistant",actual_reply)].into_iter().filter_map(|(role,body)|body.map(|body|(role,body))).flat_map(|(role,body)|body.split_inclusive(['.','!','?','\n','。','！','？']).filter(|part|!part.trim().is_empty()).map(move |part|((role.len()+part.len()+5)as u64,part))).min_by_key(|(n,part)|(std::cmp::Reverse(query.intersection(&terms(part)).count()),*n)).map(|(n,_)|n).unwrap_or(transcript_bytes);rows.push((position,relevant,association,transcript_bytes,source.to_owned(),digest,text,actual_reply,referenced,minimum));
 }
 // Distinguish the soft attention planning estimate from the actual physical
 // source admission. A long recent turn or most relevant original topic is
 // not silently thrown out just because it exceeds a small attention window.
 // The native recurrent prefill can renew work without losing these bytes.
 let latest=rows.iter().map(|r|r.0).min();
 rows.sort_by(|a,b|{let score=|r:&(usize,usize,f64,u64,String,String,&str,Option<&str>,bool,u64)|((r.1+1)as f64*1024./(r.0+1)as f64)+r.2.max(0.)*512.;score(b).total_cmp(&score(a)).then(a.0.cmp(&b.0))});
 let best=rows.iter().find(|r|Some(r.0)!=latest).or_else(||rows.first()).map(|r|r.0);
 // Reserve the immediate prior original occurrence, then the best remaining
 // topic, before filling the soft context with the other ranked sources.
 rows.sort_by(|a,b|{let priority=|r:&(usize,usize,f64,u64,String,String,&str,Option<&str>,bool,u64)|if r.8{0}else if Some(r.0)==latest{1}else if Some(r.0)==best{2}else{3};priority(a).cmp(&priority(b))});
 move |attention_hint,physical_budget,direct_attention_only|{
 let soft=attention_hint.min(physical_budget);let capacity=if direct_attention_only{soft}else{physical_budget};let mut selected=vec![];let mut omitted=vec![];let mut extent=0u64;let mut soft_expanded=false;
 let critical_row=|r:&(usize,usize,f64,u64,String,String,&str,Option<&str>,bool,u64)|r.8||Some(r.0)==latest||Some(r.0)==best;
 for (index,(position,relevant,association,original_cost,source,digest,text,reply,referenced,minimum)) in rows.iter().cloned().enumerate(){
  let critical=referenced||Some(position)==latest||Some(position)==best;let available=capacity.saturating_sub(extent);
  // Reserve actual role-preserving fragments for other known relevant source
  // occurrences before one long recent answer consumes the entire context.
  // No fixed per-turn quota or fabricated summary replaces any original.
  let future_minimum=if direct_attention_only&&critical{rows[index+1..].iter().filter(|r|critical_row(r)).map(|r|r.9).fold(0u64,u64::saturating_add)}else{0};let reserved=if minimum.saturating_add(future_minimum)<=available{future_minimum}else{0};let allotted=available.saturating_sub(reserved);
  let mut spans=Value::Null;let mut transcript=String::new();
  if original_cost<=allotted&&(extent.saturating_add(original_cost)<=soft||critical){transcript=format!("\n[user]\n{text}\n");if let Some(answer)=reply{transcript.push_str(&format!("\n[assistant]\n{answer}\n"));}}
  if direct_attention_only&&original_cost>allotted&&critical{
   // A previous long original occurrence remains available in discourse.
   // For direct-attention architectures, put a role-preserving exact relevant
   // clause into the working window rather than silently dropping the entire
   // occurrence or pretending the model still directly attends every byte.
   let available=allotted;let mut candidates=Vec::new();
   for(role,body)in [("user",Some(text)),("assistant",reply)]{let Some(body)=body else{continue;};let body_pin=asterion_store::persistence::hash(body.as_bytes());let mut at=0usize;
    for part in body.split_inclusive(['.','!','?','\n','。','！','？']){let start=at;at+=part.len();if part.trim().is_empty(){continue;}
     let fragment=format!("\n[{role}]\n{part}\n");if fragment.len()as u64>available{continue;}
     let overlap=query.intersection(&terms(part)).count();candidates.push((overlap,start,at,fragment,role,body_pin.clone(),asterion_store::persistence::hash(part.as_bytes())));
    }
   }
   candidates.sort_by(|a,b|b.0.cmp(&a.0).then(b.1.cmp(&a.1)));let mut chosen=vec![];let mut byte_count=0u64;
   for row in candidates{let n=row.3.len()as u64;if byte_count.saturating_add(n)<=available{byte_count+=n;chosen.push(row);}}
   chosen.sort_by(|a,b|(a.4!="user").cmp(&(b.4!="user")).then(a.1.cmp(&b.1)));transcript=chosen.iter().map(|r|r.3.as_str()).collect();
   spans=json!(chosen.iter().map(|r|json!({"actualOriginalSpeakerRole":r.4,"actualOriginalSourceByteSpan":[r.1,r.2],"actualOriginalRoleTextSha256":r.5,"actualOriginalFragmentSha256":r.6})).collect::<Vec<_>>());
  }
  let cost=transcript.len()as u64;let total=extent.saturating_add(cost);
  if cost>0&&total<=capacity&&(total<=soft||critical){if total>soft{soft_expanded=true;}extent=total;selected.push((position,transcript,source,digest,relevant,association,spans,referenced,reserved));}
  else{omitted.push(json!({"originalSource":source,"actualOriginalTextSha256":digest,"actualExactContextBytes":original_cost,"actualNotIncludedInCurrentNativePrompt":true,"actualSourceStillRetained":true,"actualStructurallyGroundedOriginalReference":referenced}));}
 }
 selected.sort_by_key(|r|std::cmp::Reverse(r.0));let receipts=selected.iter().map(|r|json!({"originalSource":r.2,"actualOriginalTextSha256":r.3,"actualExactContextBytes":r.1.len(),"actualLexicalOverlap":r.4,"actualNativeLearnedAssociation":r.5,"actualSelectedOriginalRoleSpans":r.6,"actualSourceMeaningNotReplacedByRelevance":true,"actualStructurallyGroundedOriginalReference":r.7,"actualReservedOtherRequiredContextBytes":r.8})).collect::<Vec<_>>();
 let deferred_pin=digest("control.exact-deferred-native-dialogue-context",&json!(omitted))?;
 Ok((selected.into_iter().map(|r|r.1).collect(),json!({"actualSelectedOriginalContext":receipts,"actualDeferredOriginalContextCount":omitted.len(),"actualDeferredOriginalContextDigest":deferred_pin,"actualDeferredOriginalContextStillRetainedInCommonDiscourse":true,"actualContextBytes":extent,"attentionPlanningHintBytes":attention_hint,"actualPhysicalContextGrantBytes":physical_budget,"actualWholeOriginalContextBeyondAttentionHintRetained":soft_expanded,"actualBoundedCausalWindowSelection":direct_attention_only,"actualExactHistoryWorkingSetReusedForPromptPacking":true,"actualSourceMeaningOrAuthorityChanged":false})))
 }
}
