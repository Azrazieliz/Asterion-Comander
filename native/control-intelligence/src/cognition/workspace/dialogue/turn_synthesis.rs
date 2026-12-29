//! Full-turn conversational planning over actual native understanding and
//! retained proof/intent context. The same source clause graph supports open
//! conceptual questions, provisional goal clarification and ordinary answer
//! synthesis; missing meaning is never silently replaced by an invented task.
use super::*;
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
 let semantic=nodes.iter().filter(|n|id(n).is_some_and(|i|seen.contains(&i))&&!matches!(pos(n),"DET"|"ADP")).map(word).collect::<Vec<_>>().join(" ");
 Some(json!({"originalText":raw,"sourceSpan":[a,b],"tokenIds":seen,"nominalLookupText":semantic,"headSurface":word(head),"headPartOfSpeech":pos(head),"headSpan":head["byteSpan"]}))
}
fn grammar_forms(model:&control_language_structure::StructureModel,n:&Value)->BTreeSet<String>{let mut forms=BTreeSet::from([word(n).to_lowercase()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(word(n)));}forms}
fn interrogative(n:&Value)->bool{n["tag"].as_str().is_some_and(|v|v.contains("PronType=Int"))}
fn sense_roles(model:&control_language_structure::StructureModel,n:&Value,bank:&mut control_language_structure::lexical_knowledge::Bank,cancel:&AtomicBool)->Result<BTreeMap<String,Value>,String>{
 let part=match pos(n){"VERB"=>"v","NOUN"=>"n","ADJ"=>"a",_=>return Ok(BTreeMap::new())};
 let roles:[(&str,&[&str]);4]=[("definition",&["define","definition","mean","meaning","signify","denote"]),("comparison",&["compare","comparison","contrast","difference","different"]),("classification",&["class","category","kind","type","classify"]),("goal",&["want","wish","desire","need","intend"])];
 let mut result=BTreeMap::new();
 for form in grammar_forms(model,n){let senses=bank.original_candidates(&form,part,cancel)?.into_keys().collect::<BTreeSet<_>>();if senses.is_empty(){continue;}
  for(kind,anchors)in roles{let mut evidence=vec![];for a in anchors{let source=bank.original_candidates(a,part,cancel)?.into_keys().collect::<BTreeSet<_>>();let common=source.intersection(&senses).cloned().collect::<Vec<_>>();if !common.is_empty(){evidence.push(json!({"anchor":a,"originalSharedSynsetIds":common}));}}
   if !evidence.is_empty(){result.insert(kind.into(),json!({"sourceLemma":form,"sourceSpan":n["byteSpan"],"originalLexicalSourceRoot":control_language_structure::lexical_knowledge::SOURCE_ROOT,"senseEvidence":evidence}));}
  }
 }
 Ok(result)
}
fn query_intent(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,bank:&mut control_language_structure::lexical_knowledge::Bank,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(None);};let Some(root)=nodes.iter().find(|n|n["head"]==0)else{return Ok(None);};let Some(rid)=id(root)else{return Ok(None);};
 let mut kinds=sense_roles(model,root,bank,cancel)?;let mut wh=BTreeSet::new();for n in nodes.iter().filter(|n|interrogative(n)){if let Some(i)=id(n){wh.insert(i);}}
 let question=s.text.trim_end().ends_with('?')||!wh.is_empty();let imperative=root["tag"].as_str().is_some_and(|t|t.contains("Mood=Imp"))||pos(root)=="VERB"&&!children(nodes,rid).any(|n|rel(n)=="nsubj")&&children(nodes,rid).any(|n|rel(n)=="obj");
 let copular=children(nodes,rid).any(|n|rel(n)=="cop")||grammar_forms(model,root).contains("be");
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
 for n in nodes{if pos(n)=="PUNCT"||wh.contains(&id(n).unwrap_or(0))||n["head"].as_u64()==Some(rid)&&matches!(rel(n),"cop"|"aux")||n["head"].as_u64()==Some(rid)&&pos(n)=="PRON"&&matches!(word(n).to_lowercase().as_str(),"you"|"me"){if let Some(i)=id(n){covered.insert(i);}}}
 if terms.is_empty()||terms.len()>2||kind=="comparison"&&terms.len()!=2||kind!="comparison"&&terms.len()!=1{return Ok(None);}
 // Unknown restrictive material is not silently discarded. Preserve it as
 // context for lexical ranking only; never assert that the named sense wins.
 let unrepresented=nodes.iter().filter(|n|id(n).is_none_or(|i|!covered.contains(&i))).map(|n|json!({"originalText":word(n),"sourceSpan":n["byteSpan"],"sourceRole":n["relation"],"partOfSpeech":pos(n)})).collect::<Vec<_>>();
 if unrepresented.iter().any(|r|matches!(r["partOfSpeech"].as_str(),Some("VERB"|"AUX"))){return Ok(None);}
 Ok(Some(json!({"kind":kind,"terms":terms,"sourceIntentWitness":kinds,"originalDependencyGraph":graph,"unrepresentedScope":unrepresented,"completeSourceCoverage":unrepresented.is_empty(),"originalSourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,graph,&Value::Null).unwrap_or(Value::Null)})))
}
fn definition_rows(bank:&mut control_language_structure::lexical_knowledge::Bank,term:&Value,context:&str,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let phrase=term["nominalLookupText"].as_str().unwrap_or("");let head=term["headSurface"].as_str().unwrap_or("");let part=match term["headPartOfSpeech"].as_str(){Some("ADJ")=>"ADJ",_=>"NOUN"};
 let mut readings=vec![];
 // Retain full original phrase first; head-only fallback is explicitly
 // classified as lexical meaning, not definition of all modifiers.
 for(label,whole)in [(phrase,true),(head,false)]{if label.is_empty()||!whole&&label.eq_ignore_ascii_case(phrase){continue;}let r=bank.lookup(label,Some(part),context,cancel)?;let mut rows=r["senses"].as_array().cloned().unwrap_or_default();
  if rows.is_empty(){continue;}rows.truncate(6);for sense in rows{let syn=&sense["originalSynset"];let definition=syn["definition"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(" ");if definition.is_empty(){continue;}
   let mut hypernyms=vec![];for key in ["hypernym","instance_hypernym"]{for id in syn[key].as_array().into_iter().flatten().filter_map(Value::as_str).take(4){if let Some(h)=bank.original_concept(id,cancel)?{hypernyms.push(json!({"synset":id,"originalMembers":h["originalSynset"]["members"],"originalSource":h["originalSynset"]["sourceFile"]}));}}}
   readings.push(json!({"lookupText":label,"wholeOriginalNominal":whole,"sourceDefinition":definition,"sourceSense":sense,"directOriginalHypernyms":hypernyms,"contextRankingOnly":true,"senseSelected":false}));}
  if !readings.is_empty(){break;}
 }
 Ok(readings)
}
// Exact original concept ancestry, retained separately for each sense.
// A shared ancestor supplies a reason for similarity, not referent identity.
fn ancestor_paths(bank:&mut control_language_structure::lexical_knowledge::Bank,start:&str,cancel:&AtomicBool)->Result<BTreeMap<String,Vec<String>>,String>{
 let mut paths=BTreeMap::from([(start.to_owned(),vec![start.to_owned()])]);let mut frontier=std::collections::VecDeque::from([start.to_owned()]);
 while let Some(current)=frontier.pop_front(){if cancel.load(Ordering::Acquire)||paths.len()>=48{break;}let path=paths[&current].clone();if path.len()>=7{continue;}
  let Some(row)=bank.original_concept(&current,cancel)?else{continue;};let syn=&row["originalSynset"];
  for k in ["hypernym","instance_hypernym"]{for next in syn[k].as_array().into_iter().flatten().filter_map(Value::as_str){if paths.contains_key(next){continue;}let mut n=path.clone();n.push(next.into());paths.insert(next.into(),n);frontier.push_back(next.into());}}
 }Ok(paths)
}
fn contextual_category_evidence(s:&Interaction,bank:&mut control_language_structure::lexical_knowledge::Bank,term:&Value,readings:&[Value],cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let label=norm(term["nominalLookupText"].as_str().unwrap_or(""));let mut evidence=vec![];
 for b in s.knowledge.beliefs.iter().flatten().filter(|b|!b.epistemic.conditional()&&b.valid.contains(s.time)&&!b.atom.negative&&b.atom.predicate=="be"&&b.atom.arguments.len()==2&&b.atom.arguments[0].as_str().is_some_and(|v|norm(v)==label)).take(8){
  if s.knowledge.beliefs.iter().flatten().any(|o|o.atom==b.atom.opposite()&&!o.epistemic.conditional()&&o.valid.contains(s.time)){continue;}
  let Some(category)=b.atom.arguments[1].as_str()else{continue;};let targets=bank.original_candidates(category,"n",cancel)?.into_keys().collect::<BTreeSet<_>>();if targets.is_empty(){continue;}
  for r in readings{let Some(id)=r["sourceSense"]["lexicalSense"]["synset"].as_str()else{continue;};let paths=ancestor_paths(bank,id,cancel)?;
   for (target,path) in paths.iter().filter(|(k,_)|targets.contains(*k)){evidence.push(json!({"candidateSense":id,"originalCategorySense":target,"actualContextClassAtom":b.atom,"actualContextSources":b.sources,"originalLexicalAncestry":path,"contextRelationNotUniqueSenseProof":true}));}
  }
 }Ok(evidence)
}
fn lexical_answer(s:&mut Interaction,intent:Value,bank:&mut control_language_structure::lexical_knowledge::Bank,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if let Some([term])=intent["terms"].as_array().map(Vec::as_slice){if let Some(record)=source_lexeme_context::prior_definition(s,term["nominalLookupText"].as_str().unwrap_or("")){
  let label=record["lexicalLabel"].as_str().unwrap_or("");let body=record["definitionBody"]["text"].as_str().unwrap_or("");
  s.meaning=json!({"act":"source-conceptual-conversation","originalSource":s.source,"sourceOwnerLexicalEvidence":record,"sourceObligationContract":intent["originalSourceObligationContract"]});s.answers=json!({"status":"source-owner-concept-definition-recalled","actualOwnerDefinition":record,"independentWorldFactsNotAsserted":true});s.responses.push(json!({"text":format!("In your terminology, {label} means {body}.")}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;return Ok(true);
 }}
 let mut concepts=vec![];for term in intent["terms"].as_array().into_iter().flatten(){let mut rows=definition_rows(bank,term,&s.text,cancel)?;if rows.is_empty(){return Ok(false);}
  // Proper names found in owned context are not definition requests for a
  // dictionary namesake. Prefer actual source relationship evidence.
  let label=norm(term["nominalLookupText"].as_str().unwrap_or(""));let named=s.knowledge.bases.iter().any(|f|f.atom.arguments.iter().any(|a|a.as_str().is_some_and(|x|norm(x)==label))&&f.valid.contains(s.time));
  if named&&term["headPartOfSpeech"]=="PROPN"{return Ok(false);}
  let support=contextual_category_evidence(s,bank,term,&rows,cancel)?;rows.sort_by_key(|r|std::cmp::Reverse(support.iter().filter(|e|e["candidateSense"]==r["sourceSense"]["lexicalSense"]["synset"]).count()));
  concepts.push(json!({"originalTerm":term,"sourceSenseCandidates":rows,"actualContextCategoryEvidence":support,"knownConversationEntity":named,"senseSelectionEstablished":false}));
 }
 let mut paragraphs=vec![];for c in &concepts{
  let term=c["originalTerm"]["originalText"].as_str().unwrap_or("");let senses=c["sourceSenseCandidates"].as_array().cloned().unwrap_or_default();
  let labels=senses.iter().take(4).enumerate().map(|(i,r)|{let d=r["sourceDefinition"].as_str().unwrap_or("");let categories=r["directOriginalHypernyms"].as_array().into_iter().flatten().flat_map(|h|h["originalMembers"].as_array().into_iter().flatten().filter_map(Value::as_str)).take(5).collect::<Vec<_>>();if intent["kind"]=="classification"&&!categories.is_empty(){format!("{}. Broader source category: {}. {}",i+1,categories.join(", "),d)}else{format!("{}. {d}",i+1)}}).collect::<Vec<_>>();
  let one=senses.len()==1&&senses[0]["wholeOriginalNominal"]==true&&intent["completeSourceCoverage"]==true;
  let header=if one{format!("{term}:")}else{format!("{term} has these source-attested possible meanings:")};
  if one&&intent["kind"]!="classification"{paragraphs.push(format!("{header} {}",senses[0]["sourceDefinition"].as_str().unwrap_or("")));}else{paragraphs.push(format!("{header}\n{}",labels.join("\n")));}
  if !c["actualContextCategoryEvidence"].as_array().is_none_or(Vec::is_empty){paragraphs.push("The first meanings are compatible with a category established in our earlier conversation. This is contextual evidence, not proof that you intended that particular meaning.".into());}
 }
 let mut comparison=vec![];if concepts.len()==2{
  let pairs=concepts[0]["sourceSenseCandidates"].as_array().into_iter().flatten().take(3).flat_map(|a|concepts[1]["sourceSenseCandidates"].as_array().into_iter().flatten().take(3).map(move|b|(a,b)));
  for(a,b)in pairs{let aid=a["sourceSense"]["lexicalSense"]["synset"].as_str();let bid=b["sourceSense"]["lexicalSense"]["synset"].as_str();
   let aa=a["directOriginalHypernyms"].as_array().into_iter().flatten().filter_map(|r|r["synset"].as_str()).collect::<BTreeSet<_>>();let bb=b["directOriginalHypernyms"].as_array().into_iter().flatten().filter_map(|r|r["synset"].as_str()).collect::<BTreeSet<_>>();let common=aa.intersection(&bb).copied().collect::<Vec<_>>();
   let mut nearest=Value::Null;if let (Some(aid),Some(bid))=(aid,bid){let aa=ancestor_paths(bank,aid,cancel)?;let bb=ancestor_paths(bank,bid,cancel)?;if let Some((id,path,other))=aa.iter().filter_map(|(id,path)|bb.get(id).map(|p|(id,path,p))).min_by_key(|(_,p,q)|p.len()+q.len()){let original=bank.original_concept(id,cancel)?;nearest=json!({"sharedOriginalSynset":id,"originalMembers":original.as_ref().map(|r|r["originalSynset"]["members"].clone()),"firstOriginalPath":path,"secondOriginalPath":other,"boundedSourceTraversal":true});}}
   if aid.is_some()&&aid==bid||!common.is_empty()||nearest.is_object(){comparison.push(json!({"firstOriginalSense":aid,"secondOriginalSense":bid,"sameOriginalSynset":aid.is_some()&&aid==bid,"sharedDirectHypernyms":common,"closestSharedSourceAncestor":nearest,"senseSelectionEstablished":false}));}
  }
  if comparison.iter().any(|r|r["sameOriginalSynset"]==true){paragraphs.push("At least one original lexical sense is shared. That does not establish that the terms are interchangeable in every context.".into());}
  else if !comparison.is_empty(){let cats=comparison.iter().flat_map(|r|r["closestSharedSourceAncestor"]["originalMembers"].as_array().into_iter().flatten()).filter_map(Value::as_str).take(4).collect::<BTreeSet<_>>();let label=cats.into_iter().collect::<Vec<_>>().join(", ");paragraphs.push(if label.is_empty(){"Some meanings share an original broader lexical category, although the specific senses differ.".into()}else{format!("Some meanings meet in these broader source categories: {label}. Their separate meanings are preserved.")});}
  else{paragraphs.push("The retained lexical records do not establish an exact shared sense or direct category. The definitions above are the source-backed distinction, not a proof of unrelated meanings.".into());}
 }
 if concepts.iter().any(|c|c["sourceSenseCandidates"].as_array().is_some_and(|v|v.len()>1)||c["sourceSenseCandidates"][0]["wholeOriginalNominal"]!=true)||intent["completeSourceCoverage"]!=true{paragraphs.push("The original wording does not uniquely establish which sense you intend. I kept the alternatives separate.".into());}
 let record=json!({"schema":SCHEMA,"originalSource":s.source,"originalUtterance":s.text,"sourceIntent":intent,"concepts":concepts,"sourceSenseComparisons":comparison,"originalLexicalSourceRoot":control_language_structure::lexical_knowledge::SOURCE_ROOT,"sourceMeaningNotWorldObservation":true,"externalEffectsAuthorized":false});
 s.meaning=json!({"act":"source-conceptual-conversation","originalSource":s.source,"sourceIntent":record["sourceIntent"],"sourceObligationContract":record["sourceIntent"]["originalSourceObligationContract"]});s.interpretations=json!([{"meaning":s.meaning,"originalSource":s.source,"sourceConceptualEvidence":record}]);s.answers=json!({"status":"source-conceptual-conversation-answered","conceptualConversation":record,"externalEffectsAuthorized":false});s.responses.push(json!({"text":paragraphs.join("\n\n")}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;s.language="en".into();experience(s,"language.native-conceptual-turn",grant["work"].as_u64().unwrap_or(1).min(1),Some(true),Value::Null);Ok(true)
}
/// Read conceptual content only when the actual acquired structural speech
/// force and nominal scope agree across independent source hypotheses.
pub(super) fn conceptual(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !live_expression_source(s,&s.source)||!s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto")||s.text.len()>1024{return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/2<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}
 let model=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/2);
 let first=query_intent(s,model,&graph,&mut bank,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;
 let mut readings=BTreeMap::new();let key=|v:&Value|json!([v["kind"],v["terms"].as_array().into_iter().flatten().map(|r|&r["sourceSpan"]).collect::<Vec<_>>()]).to_string();if let Some(first)=first{readings.insert(key(&first),first);}
 for r in lattice["hypotheses"].as_array().into_iter().flatten(){if let Some(intent)=query_intent(s,model,&r["graph"],&mut bank,cancel)?{readings.entry(key(&intent)).or_insert(intent);}}
 if readings.len()!=1{return Ok(false);}lexical_answer(s,readings.into_values().next().unwrap(),&mut bank,grant,cancel)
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
 let queries=atoms(&s.meaning).unwrap_or_default();if queries.len()<2||queries.len()>12{return Ok(None);}
 let mut seen=BTreeSet::new();let mut claims=vec![];
 for row in s.answers["solutions"].as_array().into_iter().flatten().take(6){for e in row["evidence"].as_array().into_iter().flatten(){
  let Ok(a)=decode::<Atom>(&e["atom"],"actual direct answer proposition")else{continue;};if a.validate(true).is_err()||!seen.insert(a.key()){continue;}
  let realized=render(s,&a,grant,cancel)?;claims.push(json!({"atom":a,"text":realized,"sources":e["sources"],"epistemic":e["epistemic"],"originalJoinedSolutionBinding":row["bindings"],"originalBelief":e["belief"]}));if claims.len()>=12{break;}
 }if claims.len()>=12{break;}}
 if claims.len()<2{return Ok(None);}
 // Do not collapse distinct WH bindings into an ambiguous list of mixed
 // conjuncts. Keep binding groups explicit when there are alternatives.
 let binding_rows=s.answers["solutions"].as_array().into_iter().flatten().filter_map(|r|r["bindings"].as_object()).map(|r|json!(r).to_string()).collect::<BTreeSet<_>>();
 if binding_rows.len()>1{return Ok(None);}
 let grouped=surface_graph::grouped_claims(s,&claims,grant,cancel)?;
 let event_grouped=grouped.iter().any(|r|r["nativeEventFrameRealization"].is_object());
 let native=if s.language=="en"&&!event_grouped{let first=compositional_response::realize(s,&claims,grant,cancel)?;if first.as_ref().is_some_and(|(_,r)|r["verifiedCoveredRelations"].as_u64().unwrap_or(0)>0){first}else{surface_graph::compose_joined(s,&claims,grant,cancel)?.or(first)}}else if !event_grouped{surface_graph::multilingual_answer(s,&claims,grant,cancel)?}else{None};
 let(text,witness)=native.unwrap_or_else(||(grouped.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join(if s.language=="ja"{""}else{" "}),Value::Null));
 if text.is_empty(){return Ok(None);}
 let prefix=match s.language.as_str(){"fr"=>"Les éléments disponibles établissent ensemble :","de"=>"Die vorhandenen Belege stützen gemeinsam:","ja"=>"利用できる根拠は、次の関係をまとめて支持しています：",_=>"Taken together, the recorded evidence supports:"};
 Ok(Some(json!({"operator":"compositional-direct-joined-answer","text":format!("{prefix} {text}"),"originalJoinedClaims":claims,"groupedEventSurfaceClaims":grouped,"nativeSurfaceComposition":witness,"actualJoinedSolutionScopePreserved":true,"externalEffectsAuthorized":false})))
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
 let verified_surface=all_current&&surfaces.iter().all(|r|r["actualFullGrammaticalReplayQualified"]==true)&&!surfaces.is_empty();Ok(Some(json!({"operator":"source-verified-correction-conversation","text":text,"actualRevisionRecord":record,"actualOriginalPriorOwnerTexts":record["originalPriorSourceTexts"],"currentProofs":proof,"actualSourceRevisionSemanticExplanation":explanation,"allReplacementsCurrentlySupported":all_current,"priorClaimsNoLongerSupported":all_old_removed,"fullTargetLanguageReplay":verified_surface,"actualSourceAttributedFallbackPreserved":!verified_surface,"externalEffectsAuthorized":false})))
}

/// A turn plan is a small ordered graph of actual communicative operations.
/// Direct response, correction effects and optional inquiry remain distinct;
/// an unproved assertion is never added for conversational smoothness.
pub(super) fn finalize(s:&mut Interaction,grant:&Value,budget:u64,cancel:&AtomicBool)->Result<(),String>{
 if !matches!(s.phase.as_str(),"done"|"blocked"|"awaiting-action")||!live_expression_source(s,&s.source)||s.answers["sourceConversationalTurnPlan"].is_object(){return Ok(());}
 let mut moves=vec![];let mut text=vec![];
 let direct_composition=if s.answers["actualBindingFactorizationCommunication"]["actualAllOriginalJoinedAnswerBindingsDelivered"]==true&&s.answers["actualBindingFactorizationCommunication"]["actualOriginalSource"]==s.source&&s.answers["actualBindingFactorizationCommunication"]["actualKnowledgeRevision"]==s.knowledge.revision{Some(s.answers["actualBindingFactorizationCommunication"].clone())}else if budget>=64&&!cancel.load(Ordering::Acquire){let correction=correction_composition(s,grant,cancel)?;if correction.is_some(){correction}else{let exchange=super::contextual_exchange::compose(s,grant,budget,cancel)?;if exchange.is_some(){exchange}else{let joined=binding_discourse::compose(s,grant,cancel)?;if joined.is_some(){joined}else{ordinary_composition(s,grant,cancel)?}}}}else{None};
 for r in &s.responses{if let Some(t)=r["text"].as_str().filter(|v|!v.is_empty()){if !text.contains(&t.to_owned()){text.push(t.to_owned());moves.push(json!({"operator":"existing-native-response","text":t,"basis":r["basis"],"actualResponseReceiptDigest":digest("control.source-turn-response",r).ok(),"verifiedByOriginalRouteNotReclassified":true}));}}}
 if budget>=64&&!cancel.load(Ordering::Acquire){
  if s.answers["status"]=="unknown"&&s.answers["closureComplete"]==true&&s.meaning["act"]=="query"&&matches!(s.language.as_str(),"en"|"auto"){
   let mut local=s.clone();local.meaning=Value::Null;local.answers=Value::Null;local.responses.clear();local.pending=None;local.phase="parse-native".into();
   if conceptual(&mut local,grant,cancel)?{
    if let Some(t)=local.responses.first().and_then(|r|r["text"].as_str()){
     let contextual=format!("The relational query did not establish an answer. The original lexical source provides a conceptual reading instead:\n{t}");s.responses.push(json!({"text":contextual,"basis":"source-conceptual-fallback"}));
     moves.push(json!({"operator":"lexical-meaning-as-distinct-evidence","text":contextual,"originalQueryRemainsUnknown":true,"lexicalSourceReceipt":local.answers["conceptualConversation"]}));s.answers["conceptualFallback"]=local.answers["conceptualConversation"].clone();
    }
   }
  }
  if let Some(p)=partial(s,grant,cancel)?{if let Some(t)=p["text"].as_str(){text.push(t.into());s.responses.push(json!({"text":t,"basis":"source-partial-turn-clarification"}));}moves.push(p);}
  if let Some(p)=partial_query_reasoning(s,grant,cancel)?{if let Some(t)=p["text"].as_str(){text.push(t.into());s.responses.push(json!({"text":t,"basis":"source-partial-inference-explanation"}));}moves.push(p);}
  if let Some(p)=unknown_move(s,grant,cancel)?{if let Some(t)=p["text"].as_str(){if !text.iter().any(|r|r.contains(t)){text.push(t.into());s.responses.push(json!({"text":t,"basis":"native-typed-next-inquiry"}));}}moves.push(p);}
 }
 if moves.is_empty()&&s.responses.is_empty()&&s.phase=="blocked"{
  let text=match s.language.as_str(){"fr"=>"Je n’ai pas encore établi un sens fiable pour cette demande. Quel résultat souhaitez-vous obtenir ?","de"=>"Ich habe die Bedeutung dieser Anfrage noch nicht zuverlässig erfasst. Welches Ergebnis wünschen Sie?","ja"=>"この依頼の意味をまだ確実に理解できていません。どのような結果を求めていますか？",_=>"I haven't established a reliable meaning for this request yet. What outcome did you want?"};
  s.responses.push(json!({"text":text,"basis":"unresolved-original-turn"}));moves.push(json!({"operator":"clarify-unresolved-turn","text":text,"meaningEstablished":false,"actualBlocker":s.blocker}));
 }
 let clauses=s.answers["clauses"].as_array().into_iter().flatten().filter_map(|r|Some(json!({"originalSourceText":r.get("originalText").or_else(||r["clause"].get("text"))?,"sourceSpan":r.get("sourceSpan").cloned().unwrap_or_else(||json!([r["clause"]["startByte"],r["clause"]["endByte"]])),"actualAdmittedAct":r["meaning"]["act"],"answerStatus":r["answerReceipt"]["status"],"answered":r["answered"],"separateScope":true}))).collect::<Vec<_>>();
 let downstream= ["semanticTaskContinuityUpdates","goalAgendaUpdates","conversationPurposeUpdates","sharedIntentContextUpdates","generalHypothesisObservationUpdates"].into_iter().filter_map(|k|s.answers.get(k).filter(|v|!v.is_null()).map(|v|json!({"nativeSource":k,"actualReassessment":v}))).collect::<Vec<_>>();
 if let Some(r)=&direct_composition{moves.insert(0,r.clone());}
 let source_plan=json!({"schema":SCHEMA,"originalSource":s.source,"originalUtterance":s.text,"sourceSpeechMeaning":s.meaning,"originalSourceObligationContract":source_scope(s),"originalClauseActs":clauses,"actualQueryStatus":s.answers["status"],"communicationMoves":moves,"compositionalDirectAnswer":direct_composition,"actualDownstreamReassessments":downstream,"originalResponseRetained":true,"actualSameNativeTransientConversationalExpression":s.source.starts_with("transient:")&&s.evidence.source_packet_lease().is_some(),"worldFactsAssertedByPlan":false,"externalEffectsAuthorized":false});
 if s.answers.is_null(){s.answers=json!({"status":"source-conversational-partial"});}if s.answers.is_object(){s.answers["sourceConversationalTurnPlan"]=source_plan;}Ok(())
}
