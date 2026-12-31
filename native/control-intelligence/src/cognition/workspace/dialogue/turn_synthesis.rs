//! Full-turn conversational planning over actual native understanding and
//! retained proof/intent context. The same source clause graph supports open
//! conceptual questions, provisional goal clarification and ordinary answer
//! synthesis; missing meaning is never silently replaced by an invented task.
use super::*;
#[path="turn_synthesis/semantic_moves.rs"] mod semantic_moves;
const SCHEMA:&str="asterion.control.source-conversational-turn-plan/1";
/// The same conversational realization can consume a *live* transient
/// Elysium owner source. This does not make it an approved durable utterance
/// or broaden any parsing, learning, execution or publication authority.
pub(super) fn live_expression_source(s:&Interaction,source:&str)->bool{
 if registered_utterance(source){return true;}
 if s.evidence.source_packet_lease().is_none()||!s.source.starts_with("transient:")||source.strip_prefix("transient:").is_none_or(|v|v.len()!=64||!v.bytes().all(|b|b.is_ascii_hexdigit())){return false;}
 if source==s.source{return true;}
 if !super::conversation_graph::live_source_is_current(s,source){return false;}
 let Ok(Some(graph))=super::super::meaning_context::retained(s)else{return false;};
 graph.alternatives.iter().any(|a|graph.sources.get(&a.original_source_pin).is_some_and(|p|p.root==source&&p.modality==crate::cognition::semantic::meaning_graph::Modality::OwnerUtterance)&&graph.expressions.get(&a.expression).is_some_and(|n|n.scope.project_identity==super::super::meaning_context::project_identity(s)))
}
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn rel(n:&Value)->&str{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn word(n:&Value)->&str{n["surface"].as_str().unwrap_or("")}
fn children(nodes:&[Value],root:u64)->impl Iterator<Item=&Value>{nodes.iter().filter(move|n|n["head"].as_u64()==Some(root))}
fn norm(text:&str)->String{text.split_whitespace().map(|w|w.trim_matches(|c:char|!c.is_alphanumeric()).to_lowercase()).filter(|w|!w.is_empty()).collect::<Vec<_>>().join(" ")}
fn source_span(nodes:&[Value],root:u64,text:&str,exclude:&BTreeSet<u64>)->Option<Value>{
 fn visit(nodes:&[Value],root:u64,exclude:&BTreeSet<u64>,seen:&mut BTreeSet<u64>)->Option<()>{
  if !seen.insert(root){return None;}for n in children(nodes,root){let i=id(n)?;if exclude.contains(&i){continue;}if !matches!(rel(n),"det"|"amod"|"compound"|"flat"|"fixed"|"nummod"|"case"){return None;}visit(nodes,i,exclude,seen)?;}Some(())
 }
 let mut seen=BTreeSet::new();visit(nodes,root,exclude,&mut seen)?;
 let mut spans=nodes.iter().filter(|n|id(n).is_some_and(|i|seen.contains(&i))).map(|n|Some((n["byteSpan"][0].as_u64()?as usize,n["byteSpan"][1].as_u64()?as usize))).collect::<Option<Vec<_>>>()?;spans.sort();
 if spans.windows(2).any(|p|text.get(p[0].1..p[1].0).is_none_or(|x|!x.chars().all(char::is_whitespace))){return None;}
 let a=spans.first()?.0;let b=spans.last()?.1;let raw=text.get(a..b)?;
 // The original term retains modifiers. Lookup candidates include the exact
 // nominal phrase and its acquired head lemma, with separate evidence.
 let head=nodes.iter().find(|n|id(n)==Some(root))?;
 let lexical=nodes.iter().filter(|n|id(n).is_some_and(|i|seen.contains(&i))&&!matches!(pos(n),"DET"|"ADP")&&rel(n)!="case").map(word).collect::<Vec<_>>();let separator=if raw.chars().any(|c|matches!(c as u32,0x3040..=0x30ff|0x4e00..=0x9faf))&&!raw.chars().any(char::is_whitespace){""}else{" "};let semantic=lexical.join(separator);
 Some(json!({"originalText":raw,"sourceSpan":[a,b],"tokenIds":seen,"nominalLookupText":semantic,"headSurface":word(head),"headPartOfSpeech":pos(head),"headSpan":head["byteSpan"],"actualOriginalHeadTokenId":root}))
}
fn grammar_forms(model:&control_language_structure::StructureModel,n:&Value)->BTreeSet<String>{let mut forms=BTreeSet::from([word(n).to_lowercase()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(word(n)));}forms}
fn interrogative(n:&Value)->bool{n["tag"].as_str().is_some_and(|v|v.contains("PronType=Int"))}
fn sense_roles(model:&control_language_structure::StructureModel,n:&Value,bank:&mut control_language_structure::lexical_knowledge::Bank,dictionary:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<BTreeMap<String,Value>,String>{
 let part=match pos(n){"VERB"=>"v","NOUN"=>"n","ADJ"=>"a",_=>return Ok(BTreeMap::new())};
 let roles:[(&str,&[&str]);4]=[("definition",&["define","definition","mean","meaning","signify","denote"]),("comparison",&["compare","comparison","contrast","difference","different"]),("classification",&["class","category","kind","type","classify"]),("goal",&["want","wish","desire","need","intend"])];
 let mut result=BTreeMap::new();
 for form in grammar_forms(model,n){let senses=if model.language=="en"{bank.original_candidates(&form,part,cancel)?.into_keys().collect::<BTreeSet<_>>()}else{match dictionary.english_senses(&model.language,&form,Some(part),cancel){Ok(rows)=>rows.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>(),Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)}};if senses.is_empty(){continue;}
  for(kind,anchors)in roles{let mut evidence=vec![];for a in anchors{let source=bank.original_candidates(a,part,cancel)?.into_keys().collect::<BTreeSet<_>>();let common=source.intersection(&senses).cloned().collect::<Vec<_>>();if !common.is_empty(){evidence.push(json!({"anchor":a,"originalSharedSynsetIds":common}));}}
   if !evidence.is_empty(){result.insert(kind.into(),json!({"sourceLemma":form,"actualOriginalOperationLanguage":model.language,"sourceSpan":n["byteSpan"],"originalLexicalSourceRoot":control_language_structure::lexical_knowledge::SOURCE_ROOT,"senseEvidence":evidence}));}
  }
 }
 Ok(result)
}
/// A conceptual question's semantic operator can be an original nominal
/// complement rather than the dependency root. Bind the actual operator's
/// lexical concept and independently scoped nominal arguments. The
/// interrogative/coplanar matrix is speech force, not a subject to compare.
fn read_only_focused_graph(s:&Interaction,graph:&Value)->Option<(Value,Value)>{
 let nodes=graph["tokens"].as_array()?;
 let original=nodes.iter().map(|t|json!({"tokenId":t["id"],"predictedParent":t["head"],"dependentRole":t["relation"],"partOfSpeech":t["partOfSpeech"],"observedStructuralTag":t["tag"],"originalText":t["surface"],"originalSpan":t["byteSpan"]})).collect::<Vec<_>>();
 let focus=control_language_structure::discourse::read_only_prefatory_scope(&s.text,&original)?;
 let entry=focus["actualExactOriginalFocusEntryToken"]["tokenId"].as_u64()?;
 let ids=focus["actualOriginalFocusedTokenIds"].as_array()?.iter().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
 let mut local=nodes.iter().filter(|t|id(t).is_some_and(|i|ids.contains(&i))).cloned().collect::<Vec<_>>();
 let root=local.iter_mut().find(|t|id(t)==Some(entry))?;root["actualOriginalDiscourseAttachmentHead"]=root["head"].clone();root["actualOriginalDiscourseAttachmentRelation"]=root["relation"].clone();root["head"]=json!(0);root["relation"]=json!("root");
 Some((json!({"tokens":local,"actualOriginalFramingScope":focus,"actualReadOnlyFocusGraphProjection":true,"externalEffectsAuthorized":false}),focus))
}
fn nominal_operator_intents(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,contract:Option<&Value>,bank:&mut control_language_structure::lexical_knowledge::Bank,dictionary:&mut control_language_structure::interlingual_bank::Bank,c:&AtomicBool)->Result<Vec<Value>,String>{
 let Some(original_nodes)=graph["tokens"].as_array()else{return Ok(vec![]);};let focused=read_only_focused_graph(s,graph);let nodes=focused.as_ref().and_then(|(g,_)|g["tokens"].as_array()).unwrap_or(original_nodes);
 let Some(matrix)=nodes.iter().find(|n|n["head"]==0)else{return Ok(vec![]);};let Some(mid)=id(matrix)else{return Ok(vec![]);};
 let wh=nodes.iter().filter(|n|interrogative(n)).filter_map(id).collect::<BTreeSet<_>>();
 let question=s.text.trim_end().ends_with(['?','？'])||!wh.is_empty();
 let copular=children(nodes,mid).any(|n|rel(n)=="cop")||model.language=="en"&&grammar_forms(model,matrix).contains("be");
 if !question||!copular{return Ok(vec![]);}
 let mut operators=vec![];if matches!(pos(matrix),"NOUN"|"ADJ")&&!wh.contains(&mid){operators.push(matrix);}
 if wh.contains(&mid)||matches!(pos(matrix),"PRON"|"AUX"|"VERB"){operators.extend(children(nodes,mid).filter(|n|matches!(pos(n),"NOUN"|"ADJ")&&matches!(rel(n),"nsubj"|"obj"|"obl"|"nmod"|"xcomp"|"ccomp")));}
 let mut answers=vec![];for op in operators{
  let Some(oid)=id(op)else{continue;};let roles=sense_roles(model,op,bank,dictionary,c)?;
  for kind in ["comparison","definition","classification"]{
   let Some(lexical)=roles.get(kind)else{continue;};
   let mut arg_heads=children(nodes,oid).filter(|n|matches!(pos(n),"NOUN"|"PROPN"|"ADJ")&&matches!(rel(n),"nmod"|"obl"|"obj"|"nsubj")&&!wh.contains(&id(n).unwrap_or(0))).filter_map(id).collect::<Vec<_>>();
   // Original coordination can attach to the operator rather than to its
   // first nominal argument. Keep such a conjunct as a candidate argument
   // only when it has its own source conjunction and is not another acquired
   // conceptual operator. Do not equate distinct coordinated meanings.
   if !arg_heads.is_empty(){for n in children(nodes,oid).filter(|n|rel(n)=="conj"&&matches!(pos(n),"NOUN"|"PROPN"|"ADJ")){
    let Some(i)=id(n)else{continue;};if !children(nodes,i).any(|x|rel(x)=="cc")||wh.contains(&i){continue;}
    let kinds=sense_roles(model,n,bank,dictionary,c)?;if ["comparison","classification","definition"].iter().any(|k|kinds.contains_key(*k)){continue;}arg_heads.push(i);
   }}
   let excluded=children(nodes,oid).filter(|n|arg_heads.contains(&id(n).unwrap_or(0))||matches!(rel(n),"cop"|"aux"|"punct"|"advmod")||wh.contains(&id(n).unwrap_or(0))).filter_map(id).collect::<BTreeSet<_>>();
   let Some(operator)=source_span(nodes,oid,&s.text,&excluded)else{continue;};
   let mut covered=BTreeSet::from([mid,oid]);covered.extend(operator["tokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64));covered.extend(wh.iter().copied());
   let mut terms=vec![];let mut term_ids=BTreeSet::new();
   for target in &arg_heads{
    if !term_ids.insert(*target){continue;}
    let conjuncts=children(nodes,*target).filter(|n|rel(n)=="conj"&&matches!(pos(n),"NOUN"|"PROPN"|"ADJ")).filter_map(id).collect::<BTreeSet<_>>();
    let target_markers=children(nodes,*target).filter(|n|rel(n)=="cc").filter_map(id).collect::<BTreeSet<_>>();let base_exclusions=conjuncts.union(&target_markers).copied().collect::<BTreeSet<_>>();
    if let Some(term)=source_span(nodes,*target,&s.text,&base_exclusions){covered.extend(target_markers);covered.extend(term["tokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64));terms.push(term);}
    for ci in conjuncts{if !term_ids.insert(ci){continue;}let markers=children(nodes,ci).filter(|n|rel(n)=="cc").filter_map(id).collect::<BTreeSet<_>>();if let Some(term)=source_span(nodes,ci,&s.text,&markers){covered.extend(markers);covered.extend(term["tokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64));terms.push(term);}}
   }
   terms.sort_by_key(|r|r["sourceSpan"][0].as_u64().unwrap_or(u64::MAX));
   if terms.len()<if kind=="comparison"{2}else{1}{continue;}
   for n in nodes{if pos(n)=="PUNCT"||n["head"].as_u64().is_some_and(|h|h==mid||h==oid)&&matches!(rel(n),"cop"|"aux"){if let Some(i)=id(n){covered.insert(i);}}}
   let unrepresented=nodes.iter().filter(|n|id(n).is_none_or(|i|!covered.contains(&i))).map(|n|json!({"originalText":word(n),"sourceSpan":n["byteSpan"],"sourceRole":n["relation"],"partOfSpeech":pos(n)})).collect::<Vec<_>>();
   if unrepresented.iter().any(|r|matches!(r["partOfSpeech"].as_str(),Some("VERB"|"AUX"))){continue;}
   let original=contract.cloned().unwrap_or_else(||control_language_structure::objective::source_contract_from_graph(model,&s.text,graph,&Value::Null).unwrap_or(Value::Null));
   answers.push(json!({"kind":kind,"actualOriginalConceptualLanguage":model.language,"terms":terms,"sourceIntentWitness":{(kind):lexical},"actualSourceLexicalNominalOperator":operator,"actualOriginalMatrixSpeechForceDistinctFromOperator":true,"originalDependencyGraph":graph,"actualFocusedOriginalDependencyGraph":focused.as_ref().map(|(g,_)|g),"actualOriginalPrefatoryDiscourseScope":focused.as_ref().map(|(_,f)|f),"unrepresentedScope":unrepresented,"completeSourceCoverage":unrepresented.is_empty(),"originalSourceObligationContract":original}));
  }
 }
 Ok(answers)
}
fn query_intent(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,bank:&mut control_language_structure::lexical_knowledge::Bank,dictionary:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let Some(original_nodes)=graph["tokens"].as_array()else{return Ok(None);};let focused=read_only_focused_graph(s,graph);let nodes=focused.as_ref().and_then(|(g,_)|g["tokens"].as_array()).unwrap_or(original_nodes);let Some(root)=nodes.iter().find(|n|n["head"]==0)else{return Ok(None);};let Some(rid)=id(root)else{return Ok(None);};
 let mut kinds=sense_roles(model,root,bank,dictionary,cancel)?;let mut wh=BTreeSet::new();for n in nodes.iter().filter(|n|interrogative(n)){if let Some(i)=id(n){wh.insert(i);}}
 let question=s.text.trim_end().ends_with(['?','？'])||!wh.is_empty();let imperative=root["tag"].as_str().is_some_and(|t|t.contains("Mood=Imp"))||pos(root)=="VERB"&&!children(nodes,rid).any(|n|rel(n)=="nsubj")&&children(nodes,rid).any(|n|rel(n)=="obj");
 let copular=children(nodes,rid).any(|n|rel(n)=="cop")||model.language=="en"&&grammar_forms(model,root).contains("be");
 // Copular question force plus an original interrogative nominal slot
 // supports concept definition, not an arbitrary predicate assertion.
 if copular&&question&&wh.len()==1&&matches!(pos(root),"NOUN"|"PROPN"|"ADJ"|"PRON"|"ADV"){kinds.entry("definition".into()).or_insert(json!({"acquiredCopularInterrogative":true,"sourceRoot":rid}));}
 if !question&&!imperative{return Ok(None);}
 let kind=if kinds.contains_key("comparison"){"comparison"}else if kinds.contains_key("classification"){"classification"}else if kinds.contains_key("definition"){"definition"}else{return Ok(None);};
 let mut terms=vec![];let mut covered=BTreeSet::from([rid]);let mut target_ids=BTreeSet::new();
 // The matrix's independent subject/object/oblique nominal roles provide
 // candidate concepts, including structured coordination of comparison terms.
 if copular&&matches!(pos(root),"NOUN"|"PROPN"|"ADJ")&&!wh.contains(&rid){
  let exclude=children(nodes,rid).filter(|n|matches!(rel(n),"cop"|"nsubj"|"punct"|"advmod")).filter_map(id).collect::<BTreeSet<_>>();
  if let Some(t)=source_span(nodes,rid,&s.text,&exclude){target_ids.insert(rid);covered.extend(t["tokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64));terms.push(t);}
 }
 for n in children(nodes,rid).filter(|n|matches!(rel(n),"nsubj"|"obj"|"obl"|"nmod")&&matches!(pos(n),"NOUN"|"PROPN"|"ADJ")){
  let Some(i)=id(n)else{continue;};if wh.contains(&i)||target_ids.contains(&i){continue;}
  let conjuncts=children(nodes,i).filter(|c|rel(c)=="conj"&&matches!(pos(c),"NOUN"|"PROPN"|"ADJ")).filter_map(id).collect::<BTreeSet<_>>();
  if let Some(t)=source_span(nodes,i,&s.text,&conjuncts){covered.extend(t["tokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64));terms.push(t);target_ids.insert(i);}
  for ci in conjuncts{let markers=children(nodes,ci).filter(|n|rel(n)=="cc").filter_map(id).collect::<BTreeSet<_>>();if let Some(t)=source_span(nodes,ci,&s.text,&markers){covered.extend(markers);covered.extend(t["tokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64));terms.push(t);target_ids.insert(ci);}}
 }
 for n in nodes{if pos(n)=="PUNCT"||wh.contains(&id(n).unwrap_or(0))||n["head"].as_u64()==Some(rid)&&matches!(rel(n),"cop"|"aux")||n["head"].as_u64()==Some(rid)&&pos(n)=="PRON"&&n["tag"].as_str().is_some_and(|t|t.contains("Person=1")||t.contains("Person=2")){if let Some(i)=id(n){covered.insert(i);}}}
 if terms.is_empty()||kind=="comparison"&&terms.len()<2{return Ok(None);}
 // Unknown restrictive material is not silently discarded. Preserve it as
 // context for lexical ranking only; never assert that the named sense wins.
 let unrepresented=nodes.iter().filter(|n|id(n).is_none_or(|i|!covered.contains(&i))).map(|n|json!({"originalText":word(n),"sourceSpan":n["byteSpan"],"sourceRole":n["relation"],"partOfSpeech":pos(n)})).collect::<Vec<_>>();
 if unrepresented.iter().any(|r|matches!(r["partOfSpeech"].as_str(),Some("VERB"|"AUX"))){return Ok(None);}
 Ok(Some(json!({"kind":kind,"actualOriginalConceptualLanguage":model.language,"terms":terms,"sourceIntentWitness":kinds,"originalDependencyGraph":graph,"actualFocusedOriginalDependencyGraph":focused.as_ref().map(|(g,_)|g),"actualOriginalPrefatoryDiscourseScope":focused.as_ref().map(|(_,f)|f),"unrepresentedScope":unrepresented,"completeSourceCoverage":unrepresented.is_empty(),"originalSourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,graph,&Value::Null).unwrap_or(Value::Null)})))
}
#[path="turn_synthesis/conceptual_inventory.rs"] mod conceptual_inventory;
/// Read conceptual content only when the actual acquired structural speech
/// force and nominal scope agree across independent original hypotheses.
pub(super) fn conceptual(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !live_expression_source(s,&s.source)||!s.meaning.is_null(){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["work"].as_u64().unwrap_or(0);if memory/2<control_language_structure::lexical_knowledge::minimum_verification_memory()?||work==0||(s.text.len()as u64).saturating_mul(64)>memory/4{return Ok(false);}
 let selection=automatic_language::candidates(s,grant)?;let mut languages=selection.languages;if languages.is_empty(){if matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){languages.push(s.language.clone());}else if s.language=="auto"{languages.push("en".into());}}let width=(work.ilog2()as usize/2).max(1);
 let english_only=languages.iter().all(|l|l=="en");let mut bank=control_language_structure::lexical_knowledge::Bank::new(if english_only{memory/2}else{memory/4});let mut dictionary=control_language_structure::interlingual_bank::Bank::new(if english_only{0}else{memory/2});
 let mut readings=BTreeMap::new();for language in languages.iter().filter(|l|matches!(l.as_str(),"en"|"fr"|"de"|"ja")){
  let pack=if language=="en"{None}else{control_language_structure::multilingual_pack::get(language,memory/2)?};let model=if let Some(pack)=pack{&pack.model}else if language=="en"{match control_language_structure::embedded::model(memory/2){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)}}else{continue;};
  let mut exact_nominal=false;
  if let Some(contract)=super::super::source_requested_operation::cached_current_contract(s).filter(|v|v["sourceStructureRevision"]==model.revision&&v["actualOriginalRequestSentenceSegments"].as_array().is_some_and(|a|a.len()==1)){
   let tokens=contract["sourceTokens"].as_array().into_iter().flatten().map(|t|json!({"id":t["tokenId"],"head":t["predictedParent"],"relation":t["dependentRole"],"partOfSpeech":t["partOfSpeech"],"tag":t["observedStructuralTag"],"surface":t["originalText"],"byteSpan":t["originalSpan"]})).collect::<Vec<_>>();
   let original=json!({"tokens":tokens,"actualExactSharedSourceContractTokenProjection":true,"actualOriginalSource":s.source,"actualStructureRevision":model.revision});
   for intent in nominal_operator_intents(s,model,&original,Some(contract),&mut bank,&mut dictionary,cancel)?{if intent["completeSourceCoverage"]==true{
    let key=json!([language,intent["kind"],intent["terms"].as_array().into_iter().flatten().map(|r|&r["sourceSpan"]).collect::<Vec<_>>()]).to_string();readings.entry(key).or_insert((language.clone(),intent));exact_nominal=true;
   }}
  }
  if exact_nominal{continue;}
  let graph=control_language_structure::analyze(model,&s.text,memory/2,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,width,width,memory/4,cancel)?;
  for original in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])){
   for intent in nominal_operator_intents(s,model,original,None,&mut bank,&mut dictionary,cancel)?.into_iter().chain(query_intent(s,model,original,&mut bank,&mut dictionary,cancel)?.into_iter()){
    let key=json!([language,intent["kind"],intent["terms"].as_array().into_iter().flatten().map(|r|&r["sourceSpan"]).collect::<Vec<_>>()]).to_string();readings.entry(key).or_insert((language.clone(),intent));
   }
  }
 }
 // An exact independently scoped lexical operator and its fully
 // covered arguments supersede a weaker generic copular definition only
 // when the original operator roles are unique. Preserve competing readings
 // as evidence; contradictory complete lexical readings stay unresolved.
 let strongest=readings.values().filter(|(_,r)|r["completeSourceCoverage"]==true&&r["actualSourceLexicalNominalOperator"].is_object()).map(|r|r.clone()).collect::<Vec<_>>();
 let(language,intent)=if strongest.len()==1{let(language,mut intent)=strongest.into_iter().next().unwrap();intent["actualCompetingOriginalConceptualIntentCandidates"]=json!(readings.values().filter(|(l,r)|*l!=language||r["kind"]!=intent["kind"]||r["terms"]!=intent["terms"]).map(|(l,r)|json!({"language":l,"kind":r["kind"],"terms":r["terms"],"completeSourceCoverage":r["completeSourceCoverage"]})).collect::<Vec<_>>());(language,intent)}else if strongest.is_empty()&&readings.len()==1{readings.into_values().next().unwrap()}else{return Ok(false);};let pack=if language=="en"{None}else{control_language_structure::multilingual_pack::get(&language,memory/2)?};let model=if let Some(pack)=pack{&pack.model}else{control_language_structure::embedded::model(memory/2)?};
 conceptual_inventory::answer(s,intent,model,&mut bank,&mut dictionary,grant,cancel)
}
/// Explore the concept interpretation of this exact original source
/// without copying the complete native knowledge/checkpoint and without
/// replacing its prior unknown relational query or proof receipt.
fn scoped_conceptual_fallback(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<Option<(String,Value)>,String>{
 let meaning=std::mem::replace(&mut s.meaning,Value::Null);let answers=std::mem::replace(&mut s.answers,Value::Null);let interpretations=std::mem::replace(&mut s.interpretations,Value::Null);let responses=std::mem::take(&mut s.responses);let pending=s.pending.take();let blocker=std::mem::replace(&mut s.blocker,Value::Null);let phase=std::mem::replace(&mut s.phase,"parse-native".into());let language=s.language.clone();
 let attempt=conceptual(s,grant,c);let result=if matches!(&attempt,Ok(true)){s.responses.first().and_then(|row|row["text"].as_str()).map(|text|(text.to_owned(),s.answers["conceptualConversation"].clone()))}else{None};
 s.meaning=meaning;s.answers=answers;s.interpretations=interpretations;s.responses=responses;s.pending=pending;s.blocker=blocker;s.phase=phase;s.language=language;attempt.map(|_|result)
}
fn render(s:&Interaction,a:&Atom,grant:&Value,cancel:&AtomicBool)->Result<String,String>{
 if s.language=="en"{if let Some(text)=realize_scoped_leaf(s,&json!(a),grant,cancel)?{return Ok(text);}}
 else if matches!(s.language.as_str(),"fr"|"de"|"ja"){if let Some(row)=surface_graph::realize_multilingual(s,a,grant,cancel)?{if let Some(text)=row["text"].as_str(){return Ok(text.into());}}}
 Ok(format!("{}{}({})",if a.negative{"¬"}else{""},a.predicate,a.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", ")))
}
fn source_scope(s:&Interaction)->Value{
 if let Some(v)=s.meaning.get("sourceObligationContract").filter(|v|!v.is_null()){return v.clone();}
 s.objective_analysis["sourceObligationContract"].clone()
}
fn actual_related(s:&Interaction,topics:&BTreeSet<String>,limit:usize)->Vec<Value>{
 let mut seen=BTreeSet::new();let mut out=vec![];for b in s.knowledge.beliefs.iter().flatten(){if b.epistemic.conditional()||!b.valid.contains(s.time)||!b.atom.arguments.iter().filter_map(Value::as_str).any(|v|topics.contains(&norm(v)))||!seen.insert(b.atom.key()){continue;}
  if s.knowledge.beliefs.iter().flatten().any(|o|o.atom==b.atom.opposite()&&!o.epistemic.conditional()&&o.valid.contains(s.time)){continue;}
  out.push(json!({"atom":b.atom,"belief":b.id,"sources":b.sources,"epistemic":b.epistemic,"directlyRelatedToOriginalTopic":true}));if out.len()>=limit{break;}
 }out
}
fn partial(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if !s.responses.is_empty()||!matches!(s.phase.as_str(),"blocked"|"done"){return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let (graph,source)=if s.objective_analysis["structure"]["tokens"].is_array()&&s.objective_analysis["originalObjective"]==s.text{(s.objective_analysis["structure"].clone(),source_scope(s))}else{
  let pack=if matches!(s.language.as_str(),"fr"|"de"|"ja"){control_language_structure::multilingual_pack::get(&s.language,memory)?}else{None};
  let model=if let Some(pack)=pack{&pack.model}else{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}};
  let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let contract=control_language_structure::objective::source_contract_from_graph(model,&s.text,&graph,&Value::Null).unwrap_or(Value::Null);(graph,contract)
 };let Some(tokens)=graph["tokens"].as_array()else{return Ok(None);};
 let mut salient=vec![];let mut topics=BTreeSet::new();
 for n in tokens.iter().filter(|n|matches!(pos(n),"NOUN"|"PROPN")&&!matches!(rel(n),"compound"|"flat"|"fixed")){
  let Some(i)=id(n)else{continue;};let exclude=children(tokens,i).filter(|r|matches!(rel(r),"acl"|"conj")).filter_map(id).collect::<BTreeSet<_>>();
  if let Some(t)=source_span(tokens,i,&s.text,&exclude){if let Some(label)=t["nominalLookupText"].as_str(){topics.insert(norm(label));salient.push(t);}}if salient.len()>=6{break;}
 }
 let mut examples=vec![];for mut row in actual_related(s,&topics,4){if let Ok(a)=decode::<Atom>(&row["atom"],"actual topic-related premise"){row["realization"]=json!(render(s,&a,grant,cancel)?);examples.push(row);}}
 let roles=graph["frames"].as_array().into_iter().flatten().take(6).cloned().collect::<Vec<_>>();
 if salient.is_empty()&&roles.is_empty(){return Ok(None);}
 let labels=salient.iter().filter_map(|r|r["originalText"].as_str()).collect::<Vec<_>>().join(", ");
 let mut text=if !labels.is_empty(){format!("I can identify the subject matter as {labels}, but I haven't reliably established the complete request.")}else{"I can identify parts of the sentence structure, but I haven't established its full meaning.".into()};
 if !examples.is_empty(){let related=examples.iter().filter_map(|r|r["realization"].as_str()).collect::<Vec<_>>().join(" ");text.push_str(&format!(" I do have these related recorded relationships: {related} They do not establish that I understood the whole request."));}
 let unknown=source["candidateObligations"].as_array().into_iter().flatten().filter(|r|r["meaningEstablished"]==false).take(3).filter_map(|r|r["originalPredicate"].as_str()).filter(|v|!v.is_empty()).collect::<Vec<_>>();
 if !unknown.is_empty(){text.push_str(&format!(" The unclear part is how {} relates to the outcome you want.",unknown.join(" / ")));}
 text.push_str(" Can you clarify the intended outcome or the specific relationship you want me to address?");
 Ok(Some(json!({"operator":"focused-source-clarification","text":text,"originalSourceObligationContract":source,"exactSourceMentions":salient,"sourceRoleHypotheses":roles,"relatedVerifiedPremises":examples,"wholeMeaningEstablished":false,"externalEffectsAuthorized":false})))
}
// Distinguish an unknown conjunction from its individually supported
// propositions. Preserve exact witnesses and communicate which relation is
// missing or which shared binding failed, rather than inventing a cause.
fn partial_query_reasoning(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if s.answers["status"]!="unknown"||s.answers["closureComplete"]!=true||s.meaning["act"]!="query"{return Ok(None);}
 let Some(rows)=s.answers["conjuncts"].as_array()else{return Ok(None);};if rows.len()<2||rows.len()>12{return Ok(None);}
 let mut established=vec![];let mut missing=vec![];
 for row in rows{
  let Ok(query)=decode::<Atom>(&row["query"],"ordinary unanswered relation")else{continue;};
  if row["status"]=="supported"{for w in row["positive"].as_array().into_iter().flatten().take(2){let Ok(a)=decode::<Atom>(&w["atom"],"ordinary partial proof")else{continue;};if a.validate(true).is_ok(){established.push(json!({"atom":a,"originalConjunct":query,"witness":w,"text":render(s,&a,grant,cancel)?}));}}}
  else if row["status"]=="unknown"{missing.push(json!({"originalConjunct":query,"text":render(s,&query,grant,cancel)?,"absenceNotFalse":true}));}
 }
 if established.is_empty(){return Ok(None);}
 let supported=established.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join(" ");
 let unresolved=missing.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join(" ");
 let text=match(s.language.as_str(),missing.is_empty()){
 ("fr",true)=>format!("Les relations suivantes sont étayées séparément : {supported} Mais aucun témoin commun ne satisfait la demande entière."),
 ("de",true)=>format!("Diese Beziehungen sind einzeln belegt: {supported} Ein gemeinsamer Nachweis der gesamten Anfrage fehlt."),
 ("ja",true)=>format!("各関係には個別の根拠があります：{supported} ただし要求をまとめて満たす根拠はありません。"),
 (_,true)=>format!("I can establish these relationships separately: {supported} I still have no common binding that establishes the whole request."),
 ("fr",false)=>format!("Je peux établir séparément : {supported} Les relations suivantes restent à vérifier : {unresolved}"),
 ("de",false)=>format!("Einzeln belegt ist: {supported} Folgende Beziehungen bleiben ungeklärt: {unresolved}"),
 ("ja",false)=>format!("個別に確認できる関係：{supported} 未確認の関係：{unresolved}"),
 _=>format!("I can establish these parts separately: {supported} What remains unresolved is: {unresolved}")};
 Ok(Some(json!({"operator":"source-independent-partial-query-reasoning","text":text,"actualPartialRelationWitnesses":established,"unresolvedOriginalConjuncts":missing,"wholeQueryStillUnknown":true,"partialWitnessesNotJoined":true,"externalEffectsAuthorized":false})))
}
fn unknown_move(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if s.answers["status"]!="unknown"||s.answers["closureComplete"]!=true||s.responses.iter().any(|r|r["basis"].as_str().is_some_and(|v|v.contains("evidence-inquiry")||v.contains("missing-observation")))||!matches!(s.meaning["act"].as_str(),Some("query"|"count-query"|"alternative-query")){return Ok(None);}
 let gap=&s.answers["evidenceGap"];let Ok(next)=decode::<Atom>(&gap["candidateObservation"],"source-selected missing observation")else{return Ok(None);};
 if gap["observationEstablished"]!=false{return Ok(None);}let query=atoms(&s.meaning).unwrap_or_default();if query.contains(&next)&&gap["alternativesEnumerated"].as_u64().unwrap_or(0)==0{return Ok(None);}
 let text=render(s,&next,grant,cancel)?;let intro=match s.language.as_str(){"fr"=>"Pour distinguer les explications possibles, il faudrait vérifier :", "de"=>"Um die möglichen Erklärungen zu unterscheiden, wäre Folgendes zu prüfen:", "ja"=>"考えられる説明を区別するには、次の点を確認する必要があります：",_=>"The most useful missing observation to distinguish the possible explanations is:"};
 Ok(Some(json!({"operator":"source-grounded-next-inquiry","text":format!("{intro} {text}"),"originalMissingObservation":next,"sourceGap":gap,"hypothesisNotFact":true,"externalEffectsAuthorized":false})))
}
/// Compose the actual direct answer, not the owner's wording or an unrelated
/// topic. Conjunction support is taken only from joined native solutions;
/// partial conjunct evidence stays separate. Every original witness and
/// original variable binding remains available in the structured answer.
fn ordinary_composition(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if s.meaning["act"]!="query"||s.meaning["explain"]==true||s.meaning["purposeExplanation"].is_object()||s.answers["closureComplete"]!=true||s.answers["status"]!="supported"{return Ok(None);}
 let queries=atoms(&s.meaning).unwrap_or_default();if queries.len()<2{return Ok(None);}
 let total=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut work=total/3;
 let Some(current)=super::contextual_exchange::grounded_turn::acquire(s,&queries,&mut work,memory,cancel)?else{return Ok(None);};
 let groups=current.claims.iter().filter_map(|c|c["actualCompleteOriginalTurnBinding"].as_str()).collect::<BTreeSet<_>>();if groups.len()!=1||current.atoms.len()<2{return Ok(None);}
 let mut cache=super::meaning_response::surface_cache::Cache::new(grant,total/3,current.atoms.len());let mut claims=vec![];let mut extent=0u64;
 for atom in &current.atoms{
  if cancel.load(Ordering::Acquire){return Ok(None);}let Some(surface)=super::contextual_exchange::native_surface(s,atom,&mut cache,cancel)?else{return Ok(None);};
  let Some(claim)=current.claims.iter().find(|r|r["actualOriginalProposition"]==json!(atom))else{return Ok(None);};let text=surface["text"].as_str().ok_or("E_STATE: source grounded direct answer surface")?;
  let row=json!({"atom":atom,"text":text,"actualNativeScopeSurface":surface,"actualCurrentOriginalExactWitnessGroup":claim,"originalJoinedSolutionBinding":claim["actualOriginalAnswerBinding"],"sourceProofs":claim["actualCurrentNativeAnswerWitnesses"]});
  extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(8));if extent>memory/4{return Ok(None);}claims.push(row);
 }
 // Let the same acquired discourse grammar coordinate arbitrary proof
 // groups; an incomplete native composition is never accepted in place
 // of the exact independently realized original leaves.
 let mut local=grant.clone();local["work"]=json!(total/3);let composed=compositional_response::realize(s,&claims,&local,cancel)?;
 let native=composed.filter(|(_,receipt)|receipt["allOriginalVerifiedSourceClaimsRetained"]==true&&receipt["originalRelations"].as_u64()==Some(claims.len()as u64));
 let(text,witness)=native.unwrap_or_else(||(claims.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join(if s.language=="ja"{""}else{" "}),Value::Null));
 if text.trim().is_empty(){return Ok(None);}
 let prefix=match s.language.as_str(){"fr"=>"Les éléments disponibles établissent ensemble :","de"=>"Die vorhandenen Belege stützen gemeinsam:","ja"=>"利用できる根拠は、次の関係をまとめて支持しています：",_=>"Taken together, the recorded evidence supports:"};
 let output=format!("{prefix} {text}");let actual_work=(total/3).saturating_sub(work).saturating_add(cache.work_used()).saturating_add(witness["actualOptionalDiscourseWorkUsed"].as_u64().unwrap_or(0));
 Ok(Some(json!({"operator":"compositional-direct-joined-answer","text":output,"originalJoinedClaims":claims,"nativeSurfaceComposition":witness,"actualJoinedSolutionScopePreserved":true,"actualAllGroundedOriginalClaimsTransported":true,"actualOriginalSource":s.source,"actualKnowledgeRevision":s.knowledge.revision,"actualOriginalQueryAtoms":queries,"actualOutputTextSha256":asterion_store::persistence::hash(output.as_bytes()),"actualOptionalTurnRealizationWork":actual_work,"externalEffectsAuthorized":false})))
}
/// Explain a committed source revision in ordinary conversation, not an
/// internal relation tuple. The original owner wording is a bounded fallback
/// if exact target-language generation is unavailable. Recheck each changed
/// relation so the prose never makes a withdrawn statement sound current.
fn correction_composition(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let record=&s.answers["sourceRevisionConversationRecord"];
 if s.phase!="done"||record["revisionSource"]!=s.source||!s.knowledge.complete(){return Ok(None);}
 let Some(changes)=record["changes"].as_array()else{return Ok(None);};if changes.is_empty(){return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["work"].as_u64().unwrap_or(0);let mut distinct=BTreeSet::<String>::new();let mut original=Vec::<Value>::new();let mut replacements=Vec::<Atom>::new();
 for change in changes{let old=decode::<Atom>(&change["priorAtom"],"source revision prior atom")?;if distinct.insert(old.key())&&!original.contains(&json!(old)){original.push(json!(old));}else if !original.contains(&json!(old)){original.push(json!(old));}
  for v in change["replacementAtoms"].as_array().into_iter().flatten(){let a=decode::<Atom>(v,"source revision replacement atom")?;distinct.insert(a.key());if !replacements.contains(&a){replacements.push(a);}}}
 let prior=s.answers["actualMeaningRevisionCommunication"].clone();
 // A prior ordinary correction renderer already established this precise
 // source transition and its live replacements. Reuse its exact text
 // instead of generating another account from the same observation.
 if prior["actualRevisionReceipt"]["replacementSource"]==s.source&&prior["priorPropositionsNotPresentedAsCurrent"]==true{
  let text=prior["actualRevisionExplanationText"].as_str().unwrap_or("");let rows=prior["actualCurrentReplacementRealizations"].as_array().cloned().unwrap_or_default();let realized=rows.iter().filter_map(|r|decode::<Atom>(&r["actualReplacement"],"already rendered replacement").ok()).map(|a|a.key()).collect::<BTreeSet<_>>();
  let old=prior["actualOriginalPriorPropositions"].as_array().into_iter().flatten().filter_map(|r|decode::<Atom>(r,"prior rendered original proposition").ok()).map(|a|a.key()).collect::<BTreeSet<_>>();
  let original_keys=original.iter().filter_map(|r|decode::<Atom>(r,"current revision original").ok()).map(|a|a.key()).collect::<BTreeSet<_>>();
  if !text.is_empty()&&prior["actualRevisionExplanationTextSha256"]==asterion_store::persistence::hash(text.as_bytes())&&realized==replacements.iter().map(Atom::key).collect()&&old==original_keys&&rows.iter().all(|r|decode::<Atom>(&r["actualReplacement"],"reused replacement proof").ok().is_some_and(|a|s.knowledge.live_relation_beliefs(&a.predicate,a.arguments.len(),s.time).any(|b|b.atom==a&&!b.epistemic.conditional()&&Some(b.id.as_str())==r["actualCurrentOwnerSourceWitness"]["belief"].as_str()&&json!(b.sources)==r["actualCurrentOwnerSourceWitness"]["sources"])&&!s.knowledge.live_relation_beliefs(&a.predicate,a.arguments.len(),s.time).any(|b|b.atom==a.opposite()))){
   return Ok(Some(json!({"operator":"source-verified-correction-conversation","text":text,"actualRevisionRecord":record,"actualReusedExactOrdinaryRevisionCommunication":prior,"currentProofs":rows,"allReplacementsCurrentlySupported":true,"fullTargetLanguageReplay":rows.iter().all(|r|r["actualFullGrammaticalReplayQualified"]==true),"externalEffectsAuthorized":false})));
  }
 }
 if crate::cognition::workspace::serialized_extent(&original)?.saturating_add(crate::cognition::workspace::serialized_extent(&replacements)?).saturating_mul(8)>memory/8{return Ok(None);}
 let mut cache=super::meaning_response::surface_cache::Cache::new(grant,work.saturating_sub(work/4),distinct.len());let mut proof=vec![];let mut surfaces=vec![];let mut all_current=true;let mut all_old_removed=true;
 for change in changes{if cancel.load(Ordering::Acquire){return Ok(None);}let old=decode::<Atom>(&change["priorAtom"],"source revision prior atom")?;let old_status=s.knowledge.query(&old,s.time)?;all_old_removed&=old_status["closureComplete"]==true&&matches!(old_status["status"].as_str(),Some("unknown"|"refuted"));let mut current=vec![];
  for v in change["replacementAtoms"].as_array().into_iter().flatten(){let a=decode::<Atom>(v,"source revision replacement atom")?;let q=s.knowledge.query(&a,s.time)?;all_current&=q["status"]=="supported"&&q["closureComplete"]==true;let surface=super::meaning_response::semantic_change::source_surface(s,&a,&mut cache,grant,cancel)?;
   if !surfaces.iter().any(|r:&Value|r["actualReplacement"]==json!(a)){surfaces.push(json!({"actualReplacement":a,"actualCurrentProof":q,"actualNativeSurface":surface,"actualFullGrammaticalReplayQualified":surface["actualSourceAttributedSurfaceNotGeneratedGrammar"]!=true&&(surface["exactSemanticReplay"]==true||surface["exactRoleAndPolarityReplay"]==true&&surface["speechForcePreserved"]==true)}));}
   current.push(json!({"atom":a,"currentProof":q,"nativeRealization":surface}));}
  if current.is_empty(){all_current=false;}proof.push(json!({"actualPriorAtom":old,"actualCurrentPriorProof":old_status,"actualReplacementProofs":current,"sourceRevision":change}));
 }
 let explanation=super::meaning_response::semantic_change::render(s,record,&original,&replacements,&surfaces,&mut cache,grant,cancel)?;let mut text=match(s.language.as_str(),all_current&&all_old_removed){
  ("fr",true)=>"Compris, j’ai pris en compte votre correction.",("de",true)=>"Verstanden, ich habe deine Korrektur übernommen.",("ja",true)=>"承知しました。訂正内容を反映しました。",(_,true)=>"Understood, I’ve applied your correction.",
  ("fr",false)=>"J’ai enregistré votre correction. Les éléments actuels ne permettent pas encore de confirmer toutes ses conséquences.",("de",false)=>"Ich habe deine Korrektur erfasst. Die aktuellen Belege bestätigen noch nicht alle Auswirkungen.",("ja",false)=>"訂正内容を記録しました。現在の根拠ではすべての影響を確認できません。",(_,false)=>"I've recorded your correction. The current evidence does not establish all its consequences yet.",
 }.to_owned();
 for block in explanation["actualSourceQualifiedTransitionTextBlocks"].as_array().into_iter().flatten().filter_map(Value::as_str){text.push(' ');text.push_str(block);}for row in explanation["actualUnpairedOrIndependentReplacementSurfaces"].as_array().into_iter().flatten(){if let Some(clause)=row["actualNativeSurface"]["text"].as_str(){text.push(' ');text.push_str(clause);if !text.ends_with(['.','!','?','。','！','？']){text.push(if s.language=="ja"{'。'}else{'.'});}}}
 let verified_surface=all_current&&surfaces.iter().all(|r|r["actualFullGrammaticalReplayQualified"]==true)&&!surfaces.is_empty();Ok(Some(json!({"operator":"source-verified-correction-conversation","text":text,"actualRevisionRecord":record,"actualOriginalPriorOwnerTexts":record["originalPriorSourceTexts"],"currentProofs":proof,"actualSourceRevisionSemanticExplanation":explanation,"allReplacementsCurrentlySupported":all_current,"priorClaimsNoLongerSupported":all_old_removed,"fullTargetLanguageReplay":verified_surface,"actualSourceAttributedFallbackPreserved":!verified_surface,"actualOptionalTurnRealizationWork":cache.work_used().saturating_add(replacements.len()as u64).saturating_add(original.len()as u64),"externalEffectsAuthorized":false})))
}

/// A turn plan is a small ordered graph of actual communicative operations.
/// Direct response, correction effects and optional inquiry remain distinct;
/// an unproved assertion is never added for conversational smoothness.
pub(super) fn finalize(s:&mut Interaction,grant:&Value,budget:u64,cancel:&AtomicBool)->Result<(),String>{
 if !matches!(s.phase.as_str(),"done"|"blocked"|"awaiting-action")||!live_expression_source(s,&s.source)||s.answers["sourceConversationalTurnPlan"].is_object(){return Ok(());}
 let mut moves=vec![];let mut text=vec![];
 let start_work=s.total_work;let mut direct_composition=None;let mut independent_context=None;
 if s.answers["actualBindingFactorizationCommunication"]["actualAllOriginalJoinedAnswerBindingsDelivered"]==true&&s.answers["actualBindingFactorizationCommunication"]["actualOriginalSource"]==s.source&&s.answers["actualBindingFactorizationCommunication"]["actualKnowledgeRevision"]==s.knowledge.revision{direct_composition=Some(s.answers["actualBindingFactorizationCommunication"].clone());}
 if budget>=64&&!cancel.load(Ordering::Acquire){
  let mut local=grant.clone();local["work"]=json!(budget);
  if direct_composition.is_none(){direct_composition=correction_composition(s,&local,cancel)?;if let Some(used)=direct_composition.as_ref().and_then(|r|r["actualOptionalTurnRealizationWork"].as_u64()){if used>0{experience(s,"language.native-source-revision-conversation-surface",used.min(budget),None,Value::Null);}}}
  // Coherent independently supported conversational content is not a
  // competitor to a direct binding answer. It can coexist with that answer.
  let available=budget.saturating_sub(s.total_work.saturating_sub(start_work));
  if available>=64&&direct_composition.as_ref().is_none_or(|r|r["operator"]!="source-verified-correction-conversation"){
   local["work"]=json!(available);independent_context=super::contextual_exchange::compose(s,&local,available,cancel)?;
  }
  let available=budget.saturating_sub(s.total_work.saturating_sub(start_work));
  if direct_composition.is_none()&&available>=64&&!cancel.load(Ordering::Acquire){
   local["work"]=json!(available);direct_composition=binding_discourse::compose(s,&local,cancel)?;
   if direct_composition.is_none(){direct_composition=ordinary_composition(s,&local,cancel)?;}
   if let Some(used)=direct_composition.as_ref().and_then(|r|r["actualOptionalTurnRealizationWork"].as_u64().or_else(||r["actualFactorizationWork"].as_u64())){if used>0{experience(s,"language.native-whole-source-dialogue-surface",used.min(available),None,Value::Null);}}
  }
 }

 for r in &s.responses{if let Some(t)=r["text"].as_str().filter(|v|!v.is_empty()){if !text.contains(&t.to_owned()){text.push(t.to_owned());moves.push(json!({"operator":"existing-native-response","text":t,"basis":r["basis"],"actualResponseReceiptDigest":digest("control.source-turn-response",r).ok(),"verifiedByOriginalRouteNotReclassified":true}));}}}
 let remaining=budget.saturating_sub(s.total_work.saturating_sub(start_work));
 if remaining>=64&&!cancel.load(Ordering::Acquire){
  let mut optional_grant=grant.clone();optional_grant["work"]=json!(remaining);let mut direct_lexical_read=false;
  if s.answers["status"]=="unknown"&&s.answers["closureComplete"]==true&&s.meaning["act"]=="query"&&matches!(s.language.as_str(),"en"|"auto"|"fr"|"de"|"ja"){
   if let Some((t,evidence))=scoped_conceptual_fallback(s,&optional_grant,cancel)?{
    let lead=match s.language.as_str(){"fr"=>"La recherche relationnelle n’a pas établi la réponse. Les sources lexicales éclairent cependant le sens du concept :","de"=>"Die relationale Suche hat keine Antwort belegt. Die Originalwortquellen geben aber Aufschluss über den Begriff:","ja"=>"関係の検索では答えを確定できませんでしたが、語彙の原資料は概念の意味を示しています：",_=>"The relational query did not establish an answer. The original lexical source provides a conceptual reading instead:"};
    // A fully covered source-qualified conceptual operator is a distinct
    // interpretation of the original request, not a missing fact about
    // the two terms. Retain the failed relational reading as counterevidence
    // but do not describe it to the owner as a premise they need to supply.
    let exact_nominal=evidence["originalSource"]==s.source&&evidence["originalUtterance"]==s.text&&evidence["sourceIntent"]["completeSourceCoverage"]==true&&evidence["sourceIntent"]["actualSourceLexicalNominalOperator"].is_object()&&evidence["actualOriginalAllRequestedTermsAddressed"]==true&&evidence["actualUnresolvedOriginalConceptualObligations"].as_array().is_some_and(Vec::is_empty)&&evidence["externalEffectsAuthorized"]==false&&evidence["actualResponseTextSha256"]==asterion_store::persistence::hash(t.as_bytes());
    let only_unknown=s.responses.iter().all(|r|r["verifiedEpistemicStatus"]=="unknown"&&r["state"]=="unresolved");
    direct_lexical_read=exact_nominal&&only_unknown;
    let contextual=if direct_lexical_read{
      s.answers["actualPriorUnestablishedRelationalResponse"]=json!({"actualOriginalSource":s.source,"actualOriginalFailedRelationalResponses":s.responses,"actualAlternativeLexicalReadNotAProvedRelationalAssertion":true});
      s.responses.clear();text.clear();moves.retain(|m|m["operator"]!="existing-native-response");t
    }else{format!("{lead}\n{t}")};
    s.responses.push(json!({"text":contextual,"basis":"source-conceptual-fallback"}));moves.push(json!({"operator":"lexical-meaning-as-distinct-evidence","text":contextual,"originalQueryRemainsUnknown":true,"actualExactNominalConceptualAlternativeDeliveredDirectly":direct_lexical_read,"lexicalSourceReceipt":evidence}));s.answers["conceptualFallback"]=evidence;
   }
  }
  optional_grant["work"]=json!(budget.saturating_sub(s.total_work.saturating_sub(start_work)));
  if let Some(p)=partial(s,&optional_grant,cancel)?{if let Some(t)=p["text"].as_str(){text.push(t.into());s.responses.push(json!({"text":t,"basis":"source-partial-turn-clarification"}));}moves.push(p);}
  if !direct_lexical_read{if let Some(p)=partial_query_reasoning(s,&optional_grant,cancel)?{if let Some(t)=p["text"].as_str(){text.push(t.into());s.responses.push(json!({"text":t,"basis":"source-partial-inference-explanation"}));}moves.push(p);}}
  if !direct_lexical_read{if let Some(p)=unknown_move(s,&optional_grant,cancel)?{if let Some(t)=p["text"].as_str(){if !text.iter().any(|r|r.contains(t)){text.push(t.into());s.responses.push(json!({"text":t,"basis":"native-typed-next-inquiry"}));}}moves.push(p);}}
 }
 if moves.is_empty()&&s.responses.is_empty()&&s.phase=="blocked"{
  let text=match s.language.as_str(){"fr"=>"Je n’ai pas encore établi un sens fiable pour cette demande. Quel résultat souhaitez-vous obtenir ?","de"=>"Ich habe die Bedeutung dieser Anfrage noch nicht zuverlässig erfasst. Welches Ergebnis wünschen Sie?","ja"=>"この依頼の意味をまだ確実に理解できていません。どのような結果を求めていますか？",_=>"I haven't established a reliable meaning for this request yet. What outcome did you want?"};
  s.responses.push(json!({"text":text,"basis":"unresolved-original-turn"}));moves.push(json!({"operator":"clarify-unresolved-turn","text":text,"meaningEstablished":false,"actualBlocker":s.blocker}));
 }
 let clauses=s.answers["clauses"].as_array().into_iter().flatten().filter_map(|r|Some(json!({"originalSourceText":r.get("originalText").or_else(||r["clause"].get("text"))?,"sourceSpan":r.get("sourceSpan").cloned().unwrap_or_else(||json!([r["clause"]["startByte"],r["clause"]["endByte"]])),"actualAdmittedAct":r["meaning"]["act"],"answerStatus":r["answerReceipt"]["status"],"answered":r["answered"],"separateScope":true}))).collect::<Vec<_>>();
 let downstream= ["semanticTaskContinuityUpdates","goalAgendaUpdates","conversationPurposeUpdates","sharedIntentContextUpdates","generalHypothesisObservationUpdates"].into_iter().filter_map(|k|s.answers.get(k).filter(|v|!v.is_null()).map(|v|json!({"nativeSource":k,"actualReassessment":v}))).collect::<Vec<_>>();
 let mut alternatives=vec![];if let Some(r)=&direct_composition{alternatives.push(r.clone());moves.insert(0,r.clone());}if let Some(r)=&independent_context{alternatives.push(r.clone());moves.push(r.clone());}
 let delivery_graph=semantic_moves::build(s,&mut moves,&alternatives)?;
 let source_plan=json!({"schema":SCHEMA,"originalSource":s.source,"originalUtterance":s.text,"sourceSpeechMeaning":s.meaning,"originalSourceObligationContract":source_scope(s),"originalClauseActs":clauses,"actualQueryStatus":s.answers["status"],"communicationMoves":moves,"compositionalDirectAnswer":direct_composition,"actualIndependentConversationalContinuation":independent_context,"actualSourceScopedDialogueDeliveryGraph":delivery_graph,"actualDownstreamReassessments":downstream,"originalResponseRetained":true,"actualSameNativeTransientConversationalExpression":s.source.starts_with("transient:")&&s.evidence.source_packet_lease().is_some(),"worldFactsAssertedByPlan":false,"externalEffectsAuthorized":false});
 if s.answers.is_null(){s.answers=json!({"status":"source-conversational-partial"});}if s.answers.is_object(){s.answers["sourceConversationalTurnPlan"]=source_plan;}Ok(())
}

/// Reopen the actual native source-qualified turn delivery after observers.
pub(super) fn delivery(s:&Interaction)->Option<String>{semantic_moves::delivery(s)}
