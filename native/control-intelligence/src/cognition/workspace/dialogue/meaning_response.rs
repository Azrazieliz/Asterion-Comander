//! Meaning-driven response construction. The answer remains a set of scoped
//! proof obligations, not a bag of lexical matches or prewritten reply forms.
//! Each grammatical unit is a reversible projection of a live graph claim;
//! no choice of wording creates a new fact, participant, or causal edge.
use super::*;
use crate::cognition::semantic::meaning_graph::{Admission,ContextLinkKind,Expression,MeaningGraph,Qualification,SpeechForce};

#[derive(Clone)]
struct Unit { atom:Atom, expression:String, witness:Value }
#[derive(Clone)]
struct Group { identity:String, bindings:Bindings, units:Vec<Unit> }

fn collect(g:&MeaningGraph,id:&str,s:&Interaction,out:&mut Vec<Unit>)->Option<()> {
 let n=g.expressions.get(id)?;
 if n.qualification!=Qualification::ProofBacked{return None;}
 match &n.expression {
  Expression::All{children}=>{for child in children{collect(g,child,s,out)?;}}
  Expression::Atom{atom,..}=>{
   if atom.validate(true).is_err(){return None;}
   let proof=n.proof_references.iter().find(|p|p.atom==*atom&&p.current(&s.knowledge,s.time))?;
   if s.knowledge.live_relation_beliefs(&atom.predicate,atom.arguments.len(),s.time).any(|p|p.atom==atom.opposite()){return None;}
   out.push(Unit{atom:atom.clone(),expression:id.into(),witness:json!({"belief":proof.belief_id,"atom":proof.atom,"sources":proof.source_roots})});
  },
  _=>return None,
 }
 Some(())
}
fn groups(g:&MeaningGraph,root:&str,queries:&[Atom],s:&Interaction)->Result<Option<Vec<Group>>,String>{
 let mut by_binding=BTreeMap::<String,Group>::new();
 for link in &g.context_links{
  if link.from!=root||link.kind!=ContextLinkKind::DerivedFrom{continue;}
  let Some(node)=g.expressions.get(&link.to)else{continue;};
  let Expression::Answer{content,original_query,bindings}= &node.expression else{continue;};
  if original_query!=root||node.qualification!=Qualification::ProofBacked{continue;}
  let mut units=Vec::new();if collect(g,content,s,&mut units).is_none(){return Ok(None);}
  let expected=queries.iter().map(|q|semantic::substitute_atom(q,bindings)).collect::<Result<Vec<_>,_>>()?;
  if expected.iter().any(|a|!units.iter().any(|u|u.atom==*a)){return Ok(None);}
  // Match exact query scope, not an incidental proof premise or class label.
  let mut ordered=Vec::new();for a in expected{if ordered.iter().any(|u:&Unit|u.atom==a){continue;}let Some(u)=units.iter().find(|u|u.atom==a)else{return Ok(None);};ordered.push(u.clone());}
  by_binding.entry(json!(bindings).to_string()).or_insert(Group{identity:link.to.clone(),bindings:bindings.clone(),units:ordered});
 }
 let expected=s.answers["solutions"].as_array().into_iter().flatten().map(|r|r["bindings"].to_string()).collect::<BTreeSet<_>>();
 if expected.is_empty()||expected.len()>12||by_binding.keys().cloned().collect::<BTreeSet<_>>()!=expected{return Ok(None);}
 Ok(Some(by_binding.into_values().collect()))
}
fn realize(s:&Interaction,a:&Atom,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: native meaning response".into());}
 let result=if s.language=="en"{surface_graph::realize_atom(s,a,grant,c)}else{surface_graph::realize_multilingual(s,a,grant,c)};
 match result{Ok(Some(v))=>Ok(Some(v)),Ok(None)=>Ok(if s.language=="en"{sentence(s,&json!(a)).map(|text|json!({"text":text,"exactNativeRelationalSurface":true,"originalAtom":a}))}else{None}),Err(e)if e.starts_with("E_RESOURCE")=>Ok(None),Err(e)=>Err(e)}
}
fn surface(s:&Interaction,u:&Unit,replay:Value)->Value{json!({"atom":u.atom,"text":replay["text"],"sourceMeaningExpression":u.expression,"exactLiveProof":u.witness,"nativeRealization":replay,"outputLanguage":s.language})}
fn append_sentence(out:&mut String,text:&str,lang:&str){if !out.is_empty()&&lang!="ja"{out.push(' ');}out.push_str(text.trim());if !out.ends_with(['.','!','?','。','！','？']){out.push(if lang=="ja"{'。'}else{'.'});}}
fn attributed_intro(language:&str)->&'static str{match language{"fr"=>"D'après les éléments rapportés :", "de"=>"Nach den vorliegenden Angaben:","ja"=>"報告された情報によると：",_=>"From the information available:"}}
fn reason_intro(language:&str)->&'static str{match language{"fr"=>"Le raisonnement repose sur les éléments suivants :", "de"=>"Die Schlussfolgerung stützt sich auf Folgendes:","ja"=>"この結論の根拠は次のとおりです：",_=>"The reasoning is based on the following:"}}
fn proof_premises(s:&Interaction,u:&Unit)->Result<Option<(Value,Vec<Atom>)>,String>{
 let Some(b)=s.knowledge.live_relation_beliefs(&u.atom.predicate,u.atom.arguments.len(),s.time).find(|b|b.id==u.witness["belief"].as_str().unwrap_or(""))else{return Ok(None);};
 let Some(rule)=b.rule.as_ref().and_then(|id|s.knowledge.rules.iter().find(|r|&r.id==id&&!r.epistemic.conditional()))else{return Ok(None);};
 let conclusion=semantic::substitute_atom(&rule.conclusion,&b.bindings)?;if conclusion!=u.atom{return Ok(None);}
 let premises=rule.premises.iter().map(|p|semantic::substitute_atom(p,&b.bindings)).collect::<Result<Vec<_>,_>>()?;
 let parents=b.parents.iter().filter_map(|i|s.knowledge.beliefs.get(*i).and_then(Option::as_ref)).collect::<Vec<_>>();
 if parents.len()!=premises.len()||premises.iter().any(|a|!parents.iter().any(|p|p.atom==*a&&p.valid.contains(s.time)&&!p.epistemic.conditional())||s.knowledge.live_relation_beliefs(&a.predicate,a.arguments.len(),s.time).any(|p|p.atom==a.opposite())){return Ok(None);}
 if parents.iter().any(|p|!premises.contains(&p.atom)||!p.sources.is_subset(&b.sources))||!rule.sources.iter().all(|r|b.sources.contains(r)){return Ok(None);}
 Ok(Some((json!({"rule":rule.id,"sources":rule.sources,"conclusion":conclusion,"actualParentWitnesses":parents.iter().map(|p|json!({"belief":p.id,"atom":p.atom,"sources":p.sources})).collect::<Vec<_>>(),"logicalRuleNotCausalIdentification":true}),premises)))
}
/// Build and realize the graph's direct answer once, using the existing
/// acquired native syntax. Full answer tuples remain separate; only syntax
/// can coordinate clauses within a binding. Fall back intact if any
/// obligatory surface or explanation cannot be derived.
pub(super) fn finish(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if s.meaning["act"]!="query"||s.answers["status"]!="supported"||s.answers["closureComplete"]!=true||s.answers["absenceIsFalse"]!=false||s.answers["reviewedSourceQuery"].is_object()||s.answers["conditionalSolutions"].is_array()||read_only_context(&s.meaning)||s.meaning["sourceTypedAnswerConstraint"].is_object()||s.meaning["sourceTypedAnswerConstraints"].is_array()||s.meaning["purposeExplanation"].is_object()||s.meaning["scenarioSource"].is_string()||s.meaning["openEventFrame"].is_object()||s.meaning["relativeConjunction"]==true||s.meaning["excludedBinding"].is_object(){return Ok(false);}
 if !matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){return Ok(false);}
 let Some((g,roots))=super::super::meaning_context::response_graph(s)?else{return Ok(false);};let [root]=roots.as_slice()else{return Ok(false);};
 let Some(node)=g.expressions.get(root)else{return Ok(false);};let Expression::Speech{force,content,..}=&node.expression else{return Ok(false);};if !matches!(force,SpeechForce::Question|SpeechForce::Explain){return Ok(false);}
 let Some(queries)=g.native_atoms(content)else{return Ok(false);};if g.alternatives.iter().filter(|a|a.admission==Admission::CompetingCompleteReading&&a.expression!=*root).any(|a|g.exact_native_query(&a.expression).is_none_or(|(f,atoms)|f!=*force||atoms!=queries)){return Ok(false);}if queries.is_empty()||queries.iter().any(|a|a.predicate.starts_with("event_")){return Ok(false);}
 let Some(groups)=groups(&g,root,&queries,s)?else{return Ok(false);};let explanation=matches!(force,SpeechForce::Explain)||s.meaning["conversationIntent"]["explanatoryPurpose"]==true;
 let count=groups.iter().map(|g|g.units.len()).sum::<usize>();let work=grant["work"].as_u64().unwrap_or(0);if count==0||count>12||work<(count as u64).saturating_mul(64){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut records=Vec::new();let mut paragraphs=Vec::new();let mut reported=false;let mut budget=(work/64).min(24) as usize;
 for group in groups{
  let mut claims=Vec::new();for unit in &group.units{reported|=unit.witness["sources"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|root|!registered_utterance(root));if budget==0{return Ok(false);}budget-=1;let Some(r)=realize(s,&unit.atom,grant,c)?else{return Ok(false);};if r["text"].as_str().is_none_or(|t|t.trim().is_empty()){return Ok(false);}claims.push(surface(s,unit,r));}
  let composition=if claims.len()>1&&s.language=="en"&&budget>=3{budget-=3;surface_graph::compose_joined(s,&claims,grant,c)?}else{None};
  let (mut text,syntax)=if let Some((t,r))=composition{(t,r)}else{let mut t=String::new();for row in &claims{append_sentence(&mut t,row["text"].as_str().unwrap_or(""),&s.language);}(t,Value::Null)};
  let mut explanations=Vec::new();if explanation{let mut visited=BTreeSet::new();for unit in &group.units{if let Some((receipt,premises))=proof_premises(s,unit)?{if !visited.insert(receipt["rule"].to_string()){continue;}let mut body=String::new();let mut replay=Vec::new();for atom in premises{if budget==0{return Ok(false);}budget-=1;let Some(r)=realize(s,&atom,grant,c)?else{return Ok(false);};let Some(t)=r["text"].as_str()else{return Ok(false);};append_sentence(&mut body,t,&s.language);replay.push(json!({"atom":atom,"surface":r}));}if !body.is_empty(){if s.language!="ja"{text.push(' ');}text.push_str(reason_intro(&s.language));append_sentence(&mut text,&body,&s.language);explanations.push(json!({"actualRuleReplay":receipt,"actualPremiseRealizations":replay}));}}}if explanations.is_empty(){return Ok(false);}}
  paragraphs.push(text);records.push(json!({"answerExpression":group.identity,"actualBinding":group.bindings,"actualClaimRealizations":claims,"actualSyntaxComposition":syntax,"actualExplanation":explanations}));
 }
 let body=paragraphs.join(if s.language=="ja"{"\n"}else{"\n\n"});if body.trim().is_empty(){return Ok(false);}
 // The source is reported even when the native inference proof is exact.
 // Do not imply previous voice playback was heard, or suppress the answer
 // on the basis of an assumed conversational delivery.
 let delivery=super::super::meaning_context::current_voice_delivery(s)?;
 let text=if reported{format!("{}{}{}",attributed_intro(&s.language),if s.language=="ja"{""}else{" "},body)}else{body};
 let result=json!({"schema":"asterion.control.meaning-driven-communicative-program/1","originalRequestExpression":root,"actualAnswerGroups":records,"actualKnowledgeRevision":s.knowledge.revision,"allCurrentAnswerBindingsRealized":true,"allOriginalQueryRelationsRealized":true,"actualVoiceDeliveryContext":delivery,"priorDeliveryAssumed":false,"sourceTruthIndependentlyEstablished":false,"novelCausalRelationEstablished":false,"externalEffectsAuthorized":false});
 if crate::cognition::workspace::serialized_extent(&result)?.saturating_mul(4)>memory/4{return Ok(false);}
 s.answers["actualMeaningCommunicativeProgram"]=result;s.responses.push(json!({"text":text,"basis":"source-qualified-meaning-graph-native-grammar-realization"}));s.phase="done".into();s.blocker=Value::Null;Ok(true)
}
