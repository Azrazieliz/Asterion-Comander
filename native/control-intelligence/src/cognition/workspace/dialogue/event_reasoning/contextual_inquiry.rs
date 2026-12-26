//! Contextual event inquiries inferred from original grammatical roles and
//! acquired lexical concepts. A question operator is not a world statement;
//! a retained occurrence identity is reused only while its immediate source
//! context and native event witnesses still survive.
use super::*;
const OPS:[(&str,&str,&[&str]);9]=[
 ("cause-verb","v",&["cause","produce","bring about"]),
 ("occurrence-verb","v",&["happen","occur","take place"]),
 ("cause-nominal","n",&["cause","reason","explanation"]),
 ("outcome-nominal","n",&["consequence","result","effect","outcome"]),
 ("time-nominal","n",&["time","date","occasion"]),
 ("later-adverb","r",&["afterward","subsequently","later"]),
 ("earlier-adverb","r",&["beforehand","previously","earlier"]),
 ("nearest-later","r",&["next","immediately afterward"]),
 ("nearest-earlier","r",&["immediately before","just before"]),
];
struct Concepts{bank:control_language_structure::lexical_knowledge::Bank,anchors:BTreeMap<&'static str,BTreeSet<String>>,cache:BTreeMap<(String,String),BTreeSet<String>>}
impl Concepts{
 fn new(memory:u64)->Self{Self{bank:control_language_structure::lexical_knowledge::Bank::new(memory),anchors:BTreeMap::new(),cache:BTreeMap::new()}}
 fn senses(&mut self,word:&str,part:&str,c:&AtomicBool)->Result<BTreeSet<String>,String>{let key=(word.into(),part.into());if let Some(v)=self.cache.get(&key){return Ok(v.clone());}let v=self.bank.original_candidates(word,part,c)?.into_keys().collect::<BTreeSet<_>>();self.cache.insert(key,v.clone());Ok(v)}
 fn lexical(&mut self,node:&Value,model:&control_language_structure::StructureModel,c:&AtomicBool)->Result<BTreeMap<String,Value>,String>{let part=match pos(node){"VERB"=>"v","NOUN"=>"n","ADV"|"ADP"|"SCONJ"=>"r",_=>return Ok(BTreeMap::new())};let mut forms=BTreeSet::from([word(node).to_lowercase()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(word(node)));}let mut out=BTreeMap::new();for(kind,p,words)in OPS{if p!=part{continue;}if !self.anchors.contains_key(kind){let mut senses=BTreeSet::new();for anchor in words{senses.extend(self.senses(anchor,p,c)?);}self.anchors.insert(kind,senses);}for form in &forms{let senses=self.senses(form,p,c)?;let common=senses.intersection(&self.anchors[kind]).cloned().collect::<Vec<_>>();if !common.is_empty(){out.insert(kind.into(),json!({"sourceSurface":word(node),"originalByteSpan":node["byteSpan"],"sourceLemma":form,"originalLexicalConcepts":common,"sourceDependencyRole":node["relation"]}));}}}Ok(out)}
}
fn interrogative(n:&Value)->bool{n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int"))}
fn reference(n:&Value)->bool{n["tag"].as_str().is_some_and(|t|t.contains("PronType=Dem")||pos(n)=="PRON"&&t.contains("Person=3"))&&matches!(pos(n),"PRON"|"DET")&&!interrogative(n)}
fn pointer(n:&Value)->bool{reference(n)&&pos(n)=="PRON"}
fn functional_aux(n:&Value,model:&control_language_structure::StructureModel)->bool{let forms=model.semantic.as_ref().map(|m|m.lemmas(word(n))).unwrap_or_default().into_iter().chain(std::iter::once(word(n).to_lowercase()));forms.into_iter().any(|f|matches!(f.as_str(),"be"|"do"|"have"))}
fn reading(model:&control_language_structure::StructureModel,g:&Value,bank:&mut Concepts,c:&AtomicBool)->Result<Option<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(None);};let Some(root)=nodes.iter().find(|r|r["head"]==0)else{return Ok(None);};let Some(rid)=id(root)else{return Ok(None);};let wh=nodes.iter().filter(|n|interrogative(n)).collect::<Vec<_>>();let [wh]=wh.as_slice()else{return Ok(None);};let Some(wid)=id(wh)else{return Ok(None);};let refs=nodes.iter().filter(|n|pointer(n)).collect::<Vec<_>>();if refs.len()>1{return Ok(None);}let pointer=refs.first().copied();let root_concepts=bank.lexical(root,model,c)?;let mut evidence=vec![];let mut operators=BTreeSet::new();let mut covered=BTreeSet::from([rid,wid]);if let Some(p)=pointer{covered.insert(id(p).unwrap_or_default());}
 // Interrogative lexical category is part of the grammatical operation:
 // a person-WH asks for an actor, not an event cause. Generic event-noun
 // descriptors can additionally be admitted by independently lexicalized
 // occurrence semantics in future rather than silently treating all WH alike.
 let event_wh=word(wh).eq_ignore_ascii_case("what")&&pos(wh)=="PRON";let wh_role=rel(wh);let pointer_role=pointer.map(rel);
 if root_concepts.contains_key("cause-verb")&&event_wh{
  let direction=match (wh_role,pointer_role){("nsubj",Some("obj"))=>Some("reported-explanation"),("obj",Some("nsubj"))=>Some("reported-consequence"),_=>None};if let Some(direction)=direction{operators.insert(direction);evidence.push(root_concepts["cause-verb"].clone());}
 }
 if root_concepts.contains_key("occurrence-verb"){
  if pointer_role==Some("nsubj")&&wh_role=="advmod"{let k=if word(wh).eq_ignore_ascii_case("why"){Some("reported-explanation")}else if word(wh).eq_ignore_ascii_case("when"){Some("temporal-context")}else{None};if let Some(k)=k{operators.insert(k);evidence.push(root_concepts["occurrence-verb"].clone());}}
  if event_wh&&wh_role=="nsubj"{for n in children(nodes,rid).filter(|n|matches!(rel(n),"advmod"|"obl")){
    let mut temporal=bank.lexical(n,model,c)?;let mut marker_ids=vec![];if pointer.is_some_and(|p|id(p)==id(n))&&rel(n)=="obl"{for marker in children(nodes,id(n).unwrap_or_default()).filter(|m|rel(m)=="case"){let mut meanings=bank.lexical(marker,model,c)?;if word(marker).eq_ignore_ascii_case("after"){meanings.insert("later-adverb".into(),json!({"sourceTemporalCase":marker["byteSpan"],"grammaticalCaseOperator":true}));}else if word(marker).eq_ignore_ascii_case("before"){meanings.insert("earlier-adverb".into(),json!({"sourceTemporalCase":marker["byteSpan"],"grammaticalCaseOperator":true}));}if meanings.is_empty(){continue;}temporal.extend(meanings);marker_ids.push(id(marker).unwrap_or_default());}}
    let later=temporal.contains_key("later-adverb")||temporal.contains_key("nearest-later");let earlier=temporal.contains_key("earlier-adverb")||temporal.contains_key("nearest-earlier");if later==earlier{continue;}let op=if temporal.contains_key("nearest-later"){"nearest-successor"}else if temporal.contains_key("nearest-earlier"){"nearest-predecessor"}else if later{"successors"}else{"predecessors"};operators.insert(op);covered.insert(id(n).unwrap_or_default());covered.extend(marker_ids);evidence.extend(temporal.into_values());evidence.push(root_concepts["occurrence-verb"].clone());
  }}
 }
 if pos(root)=="NOUN"&&event_wh&&wh_role=="nsubj"&&pointer.is_some_and(|n|rel(n)=="nmod"&&n["head"]==rid){
  let p=pointer.unwrap();let marker=children(nodes,id(p).unwrap_or_default()).filter(|n|rel(n)=="case"&&word(n).eq_ignore_ascii_case("of")).collect::<Vec<_>>();if let [marker]=marker.as_slice(){covered.insert(id(marker).unwrap_or_default());for (kind,op)in [("cause-nominal","reported-explanation"),("outcome-nominal","reported-consequence"),("time-nominal","temporal-context")]{if let Some(v)=root_concepts.get(kind){operators.insert(op);evidence.push(v.clone());}}}
 }
 if operators.len()!=1{return Ok(None);}for n in nodes{let Some(i)=id(n)else{return Ok(None);};if covered.contains(&i){continue;}let allowed=pos(n)=="PUNCT"||n["head"]==rid&&matches!(rel(n),"aux"|"cop")&&functional_aux(n,model)||n["head"]==rid&&rel(n)=="det"&&!interrogative(n)&&!reference(n);if !allowed{return Ok(None);}covered.insert(i);}
 let operation=operators.into_iter().next().unwrap();Ok(Some(json!({"eventInquiry":operation,"originalLexicalOperationWitnesses":evidence,"originalInterrogativeRole":wh,"originalEventReferenceRole":pointer,"sourceTokenCoverage":covered,"completeOriginalSourceCoverage":true,"originalStructure":g,"questionDirectionFromGrammaticalRoles":true})))
}
pub(super) fn available(s:&Interaction)->bool{let focus=&s.discourse[FIELD];let Some(src)=focus["source"].as_str()else{return false;};focus["schema"]==SCHEMA&&focus["currentEventScope"].as_array().is_some_and(|a|!a.is_empty())&&super::super::conversation_graph::retained_source_order(s).first().is_some_and(|v|v==src)}
pub(super) fn begin(s:&mut Interaction,model:&control_language_structure::StructureModel,graph:&Value,memory:u64,c:&AtomicBool,forced_question:bool)->Result<bool,String>{
 if !available(s)||(!forced_question&&!s.text.trim_end().ends_with('?'))||memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}let mut bank=Concepts::new(memory/4);let mut readings=BTreeMap::new();if let Some(r)=reading(model,graph,&mut bank,c)?{readings.insert(r["eventInquiry"].to_string(),r);}else if !graph["tokens"].as_array().is_some_and(|nodes|nodes.iter().any(interrogative)){return Ok(false);}
 let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,c)?;for row in lattice["hypotheses"].as_array().into_iter().flatten(){if let Some(r)=reading(model,&row["graph"],&mut bank,c)?{readings.entry(r["eventInquiry"].to_string()).or_insert(r);}}
 if readings.len()!=1{return Ok(false);}let mut r=readings.into_values().next().unwrap();let kind=r["eventInquiry"].as_str().unwrap_or("").to_owned();let focus=&s.discourse[FIELD];let all=events(s);let candidates=focus["currentEventScope"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|id|all.contains_key(*id)).map(str::to_owned).collect::<BTreeSet<_>>();if candidates.is_empty(){return Ok(false);}
 let roots=candidates.iter().filter_map(|id|all.get(id)).flat_map(|e|e.sources.iter().cloned()).chain(focus["source"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();r["actualImmediateEventFocusSource"]=focus["source"].clone();r["originalSourceObligationContract"]=control_language_structure::objective::source_contract_from_graph(model,&s.text,&r["originalStructure"],&Value::Null).unwrap_or(Value::Null);
 if candidates.len()!=1{s.meaning=json!({"act":"source-event-relation-query","composition":SCHEMA,"originalSource":s.source,"sourceEventReading":r,"sourceRoots":roots,"eventReferenceAmbiguous":true});s.answers=json!({"status":"source-event-reference-unresolved","occurrenceCandidates":candidates.iter().filter_map(|id|all.get(id)).map(describe).collect::<Vec<_>>(),"eventIdentityNotAssumed":true,"externalEffectsAuthorized":false});s.responses.push(json!({"text":"Which of the occurrences we just discussed do you mean? The relationship depends on that reference."}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;return Ok(true);}
 s.meaning=json!({"act":"source-event-relation-query","composition":SCHEMA,"atoms":[],"eventInquiry":kind,"targetEvents":candidates,"originalSource":s.source,"sourceEventReading":r,"sourceRoots":roots,"sourceObligationContract":r["originalSourceObligationContract"],"directCurrentOccurrenceWitnessRevalidated":true});s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"sourceEventInquiryComposed":true}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language="en".into();Ok(true)
}
