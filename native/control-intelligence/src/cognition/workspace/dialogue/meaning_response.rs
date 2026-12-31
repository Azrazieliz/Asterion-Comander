//! Meaning-driven response construction. The answer remains a set of scoped
//! proof obligations, not a bag of lexical matches or prewritten reply forms.
//! Each grammatical unit is a reversible projection of a live graph claim;
//! no choice of wording creates a new fact, participant, or causal edge.
use super::*;
use crate::cognition::semantic::meaning_graph::{Admission,ContextLinkKind,Expression,MeaningGraph,Qualification,SpeechForce};
#[path="meaning_response/surface_cache.rs"] pub(super) mod surface_cache;
#[path="meaning_response/semantic_change.rs"] pub(super) mod semantic_change;

#[derive(Clone)]
struct Unit { atom:Atom, expression:String, witness:Value }
#[derive(Clone)]
struct Group { identity:String, bindings:Bindings, units:Vec<Unit> }

fn collect(g:&MeaningGraph,id:&str,s:&Interaction,out:&mut Vec<Unit>)->Option<()> {
 let mut pending=vec![id];let mut visited=BTreeSet::new();while let Some(id)=pending.pop(){if !visited.insert(id){continue;}let n=g.expressions.get(id)?;if n.qualification!=Qualification::ProofBacked{return None;}
  match &n.expression{Expression::All{children}=>pending.extend(children.iter().rev().map(String::as_str)),Expression::Atom{atom,..}=>{if atom.validate(true).is_err(){return None;}let proof=n.proof_references.iter().find(|p|p.atom==*atom&&p.current(&s.knowledge,s.time))?;if s.knowledge.live_relation_beliefs(&atom.predicate,atom.arguments.len(),s.time).any(|p|p.atom==atom.opposite()){return None;}out.push(Unit{atom:atom.clone(),expression:id.into(),witness:json!({"belief":proof.belief_id,"atom":proof.atom,"sources":proof.source_roots})});},_=>return None,}
 }Some(())
}
fn groups(g:&MeaningGraph,root:&str,queries:&[Atom],s:&Interaction,memory:u64)->Result<Option<Vec<Group>>,String>{
 let mut by_binding=BTreeMap::<String,Group>::new();let mut bytes=0u64;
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
  let key=json!(bindings).to_string();if by_binding.contains_key(&key){continue;}for u in &ordered{bytes=bytes.saturating_add(crate::cognition::workspace::serialized_extent(&u.atom)?.saturating_mul(4)).saturating_add(crate::cognition::workspace::serialized_extent(&u.witness)?.saturating_mul(4)+128);}if bytes>memory/8{return Ok(None);}by_binding.insert(key,Group{identity:link.to.clone(),bindings:bindings.clone(),units:ordered});
 }
 let expected=s.answers["solutions"].as_array().into_iter().flatten().map(|r|r["bindings"].to_string()).collect::<BTreeSet<_>>();
 if expected.is_empty()||by_binding.keys().cloned().collect::<BTreeSet<_>>()!=expected{return Ok(None);}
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
 if revision_response(s,grant,c)?{return Ok(true);}
 if class_surface::communicate(s,grant,c)?{return Ok(true);}
 if unresolved_scope_response(s,grant,c)?{return Ok(true);}
 if s.meaning["act"]!="query"||s.answers["status"]!="supported"||s.answers["closureComplete"]!=true||s.answers["absenceIsFalse"]!=false||s.answers["reviewedSourceQuery"].is_object()||s.answers["conditionalSolutions"].is_array()||read_only_context(&s.meaning)||s.meaning["sourceTypedAnswerConstraint"].is_object()||s.meaning["sourceTypedAnswerConstraints"].is_array()||s.meaning["purposeExplanation"].is_object()||s.meaning["scenarioSource"].is_string()||s.meaning["openEventFrame"].is_object()||s.meaning["relativeConjunction"]==true||s.meaning["excludedBinding"].is_object(){return Ok(false);}
 if !matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){return Ok(false);}
 let Some((g,roots))=super::super::meaning_context::response_graph(s)?else{return Ok(false);};let [root]=roots.as_slice()else{return Ok(false);};
 let Some(node)=g.expressions.get(root)else{return Ok(false);};let Expression::Speech{force,content,..}=&node.expression else{return Ok(false);};if !matches!(force,SpeechForce::Question|SpeechForce::Explain){return Ok(false);}
 let Some(queries)=g.native_atoms(content)else{return Ok(false);};if g.alternatives.iter().filter(|a|a.admission==Admission::CompetingCompleteReading&&a.expression!=*root).any(|a|g.exact_native_query(&a.expression).is_none_or(|(f,atoms)|f!=*force||atoms!=queries)){return Ok(false);}if queries.is_empty()||queries.iter().any(|a|a.predicate.starts_with("event_")){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let Some(groups)=groups(&g,root,&queries,s,memory)?else{return Ok(false);};let explanation=matches!(force,SpeechForce::Explain)||s.meaning["conversationIntent"]["explanatoryPurpose"]==true;
 // A multi-binding question can be answered directly from the exact
 // proof-backed answer relation; no repeated generation of one sentence
 // per grounded fact is needed. A rendered factor scope is collective,
 // never a fabricated grammatical replay of each separate atom.
 if !explanation&&groups.len()>1{
  let checked=groups.iter().map(|group|json!({"actualOriginalBinding":group.bindings,"answerExpression":group.identity,"groundedOriginalClaims":group.units.iter().map(|unit|json!({"atom":unit.atom,"sourceMeaningExpression":unit.expression,"actualSourceWitnesses":[unit.witness]})).collect::<Vec<_>>(),"wholeConjunctionWitnessed":true,"distinctBindingMembershipPreserved":true})).collect::<Vec<_>>();
  if let Some(mut factored)=binding_discourse::compose_checked(s,&queries,&checked,grant,c)?{
   let body=factored["text"].as_str().unwrap_or("").to_owned();if !body.is_empty(){
    let reported=groups.iter().flat_map(|group|group.units.iter()).any(|unit|unit.witness["sources"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|root|!registered_utterance(root)));let text=body;factored["actualAnswerAttributedToAvailableEvidence"]=json!(true);factored["actualSomeProofSourcesReportedRatherThanOwnerAsserted"]=json!(reported);
    factored["text"]=json!(text);factored["actualOutputTextSha256"]=json!(asterion_store::persistence::hash(text.as_bytes()));
    let mut records=Vec::new();for group in &groups{let binding_key=json!(group.bindings).to_string();let Some(section)=factored["actualCompleteAnswerFactorization"]["actualOriginalSurfaceSections"].as_array().into_iter().flatten().find(|r|r["actualOriginalBindingKeysCovered"].as_array().is_some_and(|keys|keys.iter().any(|k|k.as_str()==Some(binding_key.as_str()))))else{return Ok(false);};let Some(scope_text)=section["text"].as_str()else{return Ok(false);};
     records.push(json!({"answerExpression":group.identity,"actualBinding":group.bindings,"actualClaimRealizations":group.units.iter().map(|unit|json!({"atom":unit.atom,"sourceMeaningExpression":unit.expression,"exactLiveProof":unit.witness,"actualDeliveredThroughExactBindingFactorScope":true})).collect::<Vec<_>>(),"actualSyntaxComposition":{"text":scope_text,"actualExactBindingFactorScope":section,"actualCollectiveBindingProjectionNotIndividualPropositionReplay":true},"actualExplanation":[]}));
    }
    let delivery=super::super::meaning_context::current_voice_delivery(s)?;let result=json!({"schema":"asterion.control.meaning-driven-communicative-program/1","originalRequestExpression":root,"actualAnswerGroups":records,"actualKnowledgeRevision":s.knowledge.revision,"allCurrentAnswerBindingsRealized":true,"allOriginalQueryRelationsRealized":true,"actualExactBindingProjectionNotIndividualGrammaticalReplay":true,"actualCompleteAnswerFactorization":factored["actualCompleteAnswerFactorization"],"actualVoiceDeliveryContext":delivery,"priorDeliveryAssumed":false,"sourceTruthIndependentlyEstablished":false,"novelCausalRelationEstablished":false,"externalEffectsAuthorized":false});
    if crate::cognition::workspace::serialized_extent(&result)?.saturating_mul(4).saturating_add(crate::cognition::workspace::serialized_extent(&factored)?.saturating_mul(4))<=memory/4{
     s.total_work=s.total_work.saturating_add(factored["actualFactorizationWork"].as_u64().unwrap_or(0));s.answers["actualBindingFactorizationCommunication"]=factored;s.answers["actualMeaningCommunicativeProgram"]=result;s.responses.push(json!({"text":text,"basis":"exact-native-query-binding-relation-realization"}));s.phase="done".into();s.blocker=Value::Null;return Ok(true)
    }
   }
  }
 }
 let count=groups.iter().map(|g|g.units.len()).sum::<usize>();let distinct=groups.iter().flat_map(|g|g.units.iter().map(|u|u.atom.key())).collect::<BTreeSet<_>>().len();let work=grant["work"].as_u64().unwrap_or(0);if count==0||work<(distinct as u64).saturating_mul(16){return Ok(false);}
 let mut records=Vec::new();let mut paragraphs=Vec::new();let mut reported=false;let mut retained_bytes=0u64;
 // Reserve a shared realization frontier only for actual connected proof
 // clauses. Unused composition work is returned to subsequent groups,
 // rather than consuming a fixed allowance regardless of actual progress.
 let mut comp_remaining=if (distinct>1||explanation)&&work>=768{work/3}else{0};
 let composition_initial=comp_remaining;let mut group_count=groups.len();
 let mut cache=surface_cache::Cache::new(grant,work.saturating_sub(comp_remaining),if explanation{distinct.saturating_mul(2)}else{distinct});
 for group in groups{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: whole semantic answer group".into());}
  let group_share=comp_remaining/group_count.max(1)as u64;group_count=group_count.saturating_sub(1);let mut group_comp=group_share;
  let mut claims=Vec::new();
  for unit in &group.units{reported|=unit.witness["sources"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|root|!registered_utterance(root));let Some(r)=cache.native(s,&unit.atom,c)?else{return Ok(false);};if r["text"].as_str().is_none_or(|t|t.trim().is_empty()){return Ok(false);}claims.push(surface(s,unit,r));}
  let optional=if explanation{group_comp/2}else{group_comp};
  let mut composition=None;
  if claims.len()>1&&optional>0{
   let mut scoped=grant.clone();scoped["work"]=json!(optional);
   let exact=claims.iter().map(|claim|&claim["nativeRealization"]).collect::<Vec<_>>();
   let witness=json!({"actualOriginalAnswerExpression":group.identity,"actualExactJoinedBinding":group.bindings,"actualAllOriginalAnswerClaims":claims.iter().map(|claim|json!({"actualOriginalMeaning":claim["sourceMeaningExpression"],"actualExactLiveProof":claim["exactLiveProof"],"atom":claim["atom"]})).collect::<Vec<_>>(),"actualOriginalConjunctiveQueryBinding":true,"novelCausalRelationEstablished":false});
   let result=multilingual_discourse::compose_group(s,&exact,multilingual_discourse::Relation::All,&witness,&scoped,c)?;
   group_comp=group_comp.saturating_sub(result.work);comp_remaining=comp_remaining.saturating_sub(result.work);
   if let Some(row)=result.surface{if let Some(text)=row["text"].as_str(){composition=Some((text.to_owned(),row));}}
   // Retain the incumbent independently verified English contextual
   // pronoun/partial-clause realization, but only as a distinct fallback
   // with unconsumed grant. Do not label it whole-group grammar.
   if composition.is_none()&&s.language=="en"{
    let remaining=optional.saturating_sub(result.work);if remaining>=192{
     scoped["work"]=json!(remaining);
     if let Some((text,mut row))=surface_graph::compose_joined(s,&claims,&scoped,c)?{row["text"]=json!(text);row["actualCompleteGroupGrammarQualified"]=json!(false);row["actualOriginalStandaloneClaimsRetained"]=json!(true);composition=Some((text,row));}
     group_comp=group_comp.saturating_sub(remaining);comp_remaining=comp_remaining.saturating_sub(remaining);
    }
   }
  }
  let (mut text,syntax)=if let Some((t,r))=composition{(t,r)}else{let mut t=String::new();for row in &claims{append_sentence(&mut t,row["text"].as_str().unwrap_or(""),&s.language);}(t,Value::Null)};
  let mut explanations=Vec::new();
  if explanation{
   let mut visited=BTreeSet::new();
   for(unit_index,unit)in group.units.iter().enumerate(){
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: source-bound explanation composition".into());}
    let Some((receipt,premises))=proof_premises(s,unit)?else{
     // Direct source evidence is an explanation of the knowledge basis,
     // not a fabricated derivation. A derived fact whose exact premises
     // could not be reopened stays an explicitly partial explanation.
     let current=s.knowledge.live_relation_beliefs(&unit.atom.predicate,unit.atom.arguments.len(),s.time).find(|b|b.id==unit.witness["belief"].as_str().unwrap_or("")&&b.atom==unit.atom&&!b.epistemic.conditional());
     let direct=current.is_some_and(|b|b.rule.is_none()&&b.parents.is_empty());
     let owner=direct&&unit.witness["sources"].as_array().is_some_and(|roots|!roots.is_empty()&&roots.iter().all(|r|r.as_str().is_some_and(registered_utterance)));
     let lead=match s.language.as_str(){"fr"=>"Pour cette conclusion :","de"=>"Zu dieser Schlussfolgerung:","ja"=>"この結論について：",_=>"For this conclusion:"};
     let note=match(s.language.as_str(),direct,owner){
      ("fr",true,true)=>"Elle repose directement sur une déclaration antérieure, pas sur une déduction.",("fr",true,false)=>"Elle repose directement sur une source enregistrée, pas sur une déduction.",("fr",false,_)=>"Je n’ai pas encore pu restituer ses prémisses exactes.",
      ("de",true,true)=>"Sie beruht unmittelbar auf einer früheren Aussage, nicht auf einer Ableitung.",("de",true,false)=>"Sie beruht unmittelbar auf einer erfassten Quelle, nicht auf einer Ableitung.",("de",false,_)=>"Ihre genauen Prämissen konnte ich noch nicht vollständig darstellen.",
      ("ja",true,true)=>"推論ではなく、以前の発言を直接の根拠としています。",("ja",true,false)=>"推論ではなく、記録された情報源を直接の根拠としています。",("ja",false,_)=>"正確な前提をまだすべて提示できていません。",
      (_,true,true)=>"It rests directly on an earlier statement, not on a deduction.",(_,true,false)=>"It rests directly on a recorded source, not on a deduction.",_=>"I have not yet been able to express its exact premises."
     };
     let mut delivered=String::new();if group.units.len()>1{delivered.push_str(lead);append_sentence(&mut delivered,claims[unit_index]["text"].as_str().unwrap_or(""),&s.language);if s.language!="ja"{delivered.push(' ');}}delivered.push_str(note);
     if s.language!="ja"{text.push(' ');}text.push_str(&delivered);
     explanations.push(json!({"actualOriginalConclusion":unit.atom,"actualOriginalConclusionExpression":unit.expression,"actualExactLiveSourceWitness":unit.witness,"actualDirectEvidenceExplanation":direct,"actualOwnerUtteranceSourceBasis":owner,"actualExactDerivedPremisesNotReopened":!direct,"actualExactExplanatorySurface":delivered,"actualAllOriginalPremiseScopesPreserved":direct}));continue;
    };
    // One rule may be instantiated with different original role bindings,
    // producing different conclusions or required premise witnesses.
    // Deduplicate only the exact grounded proof, never the rule name.
    let identity=digest("control.exact-grounded-communicative-rule-instance",&receipt)?;if !visited.insert(identity){continue;}
    let mut body=String::new();let mut replay=Vec::new();
    for atom in premises{let Some(r)=cache.native(s,&atom,c)?else{return Ok(false);};let Some(t)=r["text"].as_str()else{return Ok(false);};append_sentence(&mut body,t,&s.language);replay.push(json!({"atom":atom,"surface":r}));}
    if body.is_empty(){continue;}
    let mut joined=None;let optional=group_comp/(group.units.len().saturating_sub(unit_index).max(1)as u64);
    if optional>0{
     let mut scoped=grant.clone();scoped["work"]=json!(optional);
     let surfaces=std::iter::once(&claims[unit_index]["nativeRealization"]).chain(replay.iter().map(|p|&p["surface"])).collect::<Vec<_>>();
     let witness=json!({"actualExactBoundRuleInstance":receipt,"actualOriginalConclusionExpression":unit.expression,"actualOriginalAnswerBinding":group.bindings,"actualAllPremisesJointlyRequired":true,"logicalRuleNotCausalIdentification":true});
     let result=multilingual_discourse::compose_group(s,&surfaces,multilingual_discourse::Relation::Explanation,&witness,&scoped,c)?;
     group_comp=group_comp.saturating_sub(result.work);comp_remaining=comp_remaining.saturating_sub(result.work);joined=result.surface;
    }
    let mut delivered=String::new();
    if let Some(row)=joined.as_ref(){if let Some(surface)=row["text"].as_str(){delivered=surface.to_owned();}}
    if delivered.is_empty(){
     // Explicitly bind the explanatory premises to their own conclusion.
     // Generic "because" across neighboring claims would create a new
     // dependence. This fallback preserves the exact grounded rule scope.
     if group.units.len()>1{
      let lead=match s.language.as_str(){"fr"=>"Conclusion concernée :","de"=>"Betroffene Schlussfolgerung:","ja"=>"対象の結論：",_=>"Conclusion in question:"};
      delivered.push_str(lead);append_sentence(&mut delivered,claims[unit_index]["text"].as_str().unwrap_or(""),&s.language);if s.language!="ja"{delivered.push(' ');}
     }
     delivered.push_str(reason_intro(&s.language));append_sentence(&mut delivered,&body,&s.language);
    }
    if group.units.len()==1&&joined.is_some()&&explanations.is_empty(){text=delivered.clone();}
    else{if s.language!="ja"{text.push(' ');}text.push_str(&delivered);}
    explanations.push(json!({"actualOriginalConclusion":unit.atom,"actualOriginalConclusionExpression":unit.expression,"actualRuleReplay":receipt,"actualPremiseRealizations":replay,"actualNativeExplanationComposition":joined,"actualExactExplanatorySurface":delivered,"actualAllOriginalPremiseScopesPreserved":true}));
   }
   if explanations.is_empty(){return Ok(false);}
  }
  let record=json!({"answerExpression":group.identity,"actualBinding":group.bindings,"actualClaimRealizations":claims,"actualSyntaxComposition":syntax,"actualExplanation":explanations,"actualExactNativeAnswerGroupText":text,"actualExactNativeAnswerGroupTextSha256":asterion_store::persistence::hash(text.as_bytes())});retained_bytes=retained_bytes.saturating_add(crate::cognition::workspace::serialized_extent(&record)?.saturating_mul(4)).saturating_add(text.len()as u64);if retained_bytes>memory/4{return Ok(false);}paragraphs.push(text);records.push(record);
 }
 let body=paragraphs.join(if s.language=="ja"{"\n"}else{"\n\n"});if body.trim().is_empty(){return Ok(false);}
 // The source is reported even when the native inference proof is exact.
 // Do not imply previous voice playback was heard, or suppress the answer
 // on the basis of an assumed conversational delivery.
 let delivery=super::super::meaning_context::current_voice_delivery(s)?;
 let text=if reported{format!("{}{}{}",attributed_intro(&s.language),if s.language=="ja"{""}else{" "},body)}else{body};
 let result=json!({"schema":"asterion.control.meaning-driven-communicative-program/1","originalRequestExpression":root,"actualOriginalOwnerUtteranceSource":s.source,"actualOriginalUtteranceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalMeaningDigest":digest("control.delivery-original-meaning",&s.meaning)?,"actualExactNativeResponseSha256":asterion_store::persistence::hash(text.as_bytes()),"actualAnswerGroups":records,"actualKnowledgeRevision":s.knowledge.revision,"allCurrentAnswerBindingsRealized":true,"allOriginalQueryRelationsRealized":true,"actualRequestedExplanationsComplete":!explanation||records.iter().all(|group|group["actualClaimRealizations"].as_array().is_some_and(|claims|claims.iter().all(|claim|group["actualExplanation"].as_array().is_some_and(|proofs|proofs.iter().any(|proof|proof["actualOriginalConclusion"]==claim["atom"]&&proof["actualOriginalConclusionExpression"]==claim["sourceMeaningExpression"]&&proof["actualAllOriginalPremiseScopesPreserved"]==true))))),"actualVoiceDeliveryContext":delivery,"priorDeliveryAssumed":false,"sourceTruthIndependentlyEstablished":false,"novelCausalRelationEstablished":false,"externalEffectsAuthorized":false});
 if crate::cognition::workspace::serialized_extent(&result)?.saturating_mul(4)>memory/4{return Ok(false);}
 s.total_work=s.total_work.saturating_add(cache.work_used()).saturating_add(composition_initial.saturating_sub(comp_remaining));s.answers["actualMeaningCommunicativeProgram"]=result;s.responses.push(json!({"text":text,"basis":"source-qualified-meaning-graph-native-grammar-realization"}));s.phase="done".into();s.blocker=Value::Null;Ok(true)
}

/// Reopen the current original graph, binding inventory and grounded rule
/// witnesses before the common executive calls the response complete.
/// A grammatically incomplete presentation does not erase the underlying
/// proof; it does retain the original requested delivery as unfinished.
pub(super) fn verified_delivery(s:&Interaction,answer:&str)->bool{
 let program=&s.answers["actualMeaningCommunicativeProgram"];
 if program["actualExactNativeResponseSha256"].is_null(){return true;}
 if program["schema"]!="asterion.control.meaning-driven-communicative-program/1"||program["actualOriginalOwnerUtteranceSource"]!=s.source||program["actualOriginalUtteranceSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||program["actualOriginalMeaningDigest"].as_str()!=digest("control.delivery-original-meaning",&s.meaning).ok().as_deref()||program["actualKnowledgeRevision"]!=s.knowledge.revision||program["externalEffectsAuthorized"]!=false{return false;}
 let Some(response)=s.responses.iter().find(|r|r["basis"]=="source-qualified-meaning-graph-native-grammar-realization"&&r["text"].as_str().is_some_and(|text|program["actualExactNativeResponseSha256"]==asterion_store::persistence::hash(text.as_bytes()))).and_then(|r|r["text"].as_str())else{return false;};
 if !answer.contains(response){return false;}
 let Some(requested_root)=program["originalRequestExpression"].as_str()else{return false;};let Ok(Some((graph,roots)))=super::super::meaning_context::current_response_proof_graph(s,requested_root)else{return false;};let [root]=roots.as_slice()else{return false;};
 if program["originalRequestExpression"]!=*root{return false;}let Some(node)=graph.expressions.get(root)else{return false;};
 let Expression::Speech{force,content,..}=&node.expression else{return false;};
 if !matches!(force,SpeechForce::Question|SpeechForce::Explain){return false;}
 let Some(queries)=graph.native_atoms(content)else{return false;};
 let requested_explanation=matches!(force,SpeechForce::Explain)||s.meaning["conversationIntent"]["explanatoryPurpose"]==true;
 let Ok(Some(expected))=groups(&graph,root,&queries,s,crate::cognition::workspace::serialized_extent(program).unwrap_or(0).saturating_mul(16))else{return false;};
 let Some(rows)=program["actualAnswerGroups"].as_array()else{return false;};
 if rows.len()!=expected.len(){return false;}
 let mut position=0usize;
 for(group,row)in expected.iter().zip(rows){
  if row["answerExpression"]!=group.identity||row["actualBinding"]!=json!(group.bindings){return false;}
  let Some(surface)=row["actualExactNativeAnswerGroupText"].as_str().filter(|v|!v.trim().is_empty())else{return false;};
  if row["actualExactNativeAnswerGroupTextSha256"]!=asterion_store::persistence::hash(surface.as_bytes()){return false;}
  let Some(offset)=response.get(position..).and_then(|v|v.find(surface))else{return false;};position=position.saturating_add(offset).saturating_add(surface.len());
  let Some(claims)=row["actualClaimRealizations"].as_array()else{return false;};
  if claims.len()!=group.units.len(){return false;}
  for(unit,claim)in group.units.iter().zip(claims){
   if claim["atom"]!=json!(unit.atom)||claim["sourceMeaningExpression"]!=unit.expression||claim["exactLiveProof"]!=unit.witness||claim["text"]!=claim["nativeRealization"]["text"]{return false;}
  }
  let synt=&row["actualSyntaxComposition"];
  if synt["schema"]=="asterion.control.native-whole-proof-discourse-realization/1"{
   let canonical=group.units.iter().map(|unit|&unit.atom).collect::<Vec<_>>();
   if synt["actualOriginalCanonicalClaims"]!=json!(canonical)||synt["actualOriginalProofRelationWitness"]["actualOriginalAnswerExpression"]!=group.identity||synt["actualOriginalProofRelationWitness"]["actualExactJoinedBinding"]!=json!(group.bindings)||synt["actualIndependentCombinedSourceReplay"]["allOriginalSemanticClausesExactlyOnce"]!=true||synt["actualIndependentCombinedSourceReplay"]["actualCompleteComponentReplays"].as_array().is_none_or(|v|v.len()!=canonical.len())||synt["text"].as_str().is_none_or(|v|!surface.contains(v)){return false;}
  }else if synt["actualGeneralFrameCompositions"].is_array(){
   let covered=synt["originalClaimsCoveredByComposition"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
   if covered.is_empty()||covered.iter().any(|i|*i>=claims.len()as u64)||synt["actualGeneralFrameCompositions"].as_array().is_none_or(Vec::is_empty)||synt["text"].as_str().is_none_or(|v|!surface.contains(v))||claims.iter().enumerate().any(|(i,claim)|!covered.contains(&(i as u64))&&claim["text"].as_str().is_none_or(|v|!surface.contains(v.trim()))){return false;}
  }else if !synt.is_null(){return false;}
  let Some(explanations)=row["actualExplanation"].as_array()else{return false;};
  if !requested_explanation{if !explanations.is_empty(){return false;}if synt.is_null()&&claims.iter().any(|claim|claim["text"].as_str().is_none_or(|v|!surface.contains(v.trim()))){return false;}continue;}
  // Every original grounded conclusion requires its own explanation.
  // Source-backed direct statements and exact current instantiated rules
  // are replayed independently; a missing derivation is not a success.
  for unit in &group.units{
   let Some(proof)=explanations.iter().find(|p|p["actualOriginalConclusion"]==json!(unit.atom)&&p["actualOriginalConclusionExpression"]==unit.expression)else{return false;};
   if proof["actualAllOriginalPremiseScopesPreserved"]!=true||proof["actualExactExplanatorySurface"].as_str().is_none_or(|v|!surface.contains(v)){return false;}
   if proof["actualDirectEvidenceExplanation"]==true{
    if proof["actualExactLiveSourceWitness"]!=unit.witness||!s.knowledge.live_relation_beliefs(&unit.atom.predicate,unit.atom.arguments.len(),s.time).any(|b|b.id==unit.witness["belief"].as_str().unwrap_or("")&&b.atom==unit.atom&&!b.epistemic.conditional()&&b.rule.is_none()&&b.parents.is_empty()){return false;}
   }else{
    let Ok(Some((receipt,premises)))=proof_premises(s,unit)else{return false;};
    if proof["actualRuleReplay"]!=receipt||proof["actualPremiseRealizations"].as_array().is_none_or(|rows|rows.len()!=premises.len()||rows.iter().zip(&premises).any(|(r,a)|r["atom"]!=json!(a))){return false;}
    let joined=&proof["actualNativeExplanationComposition"];
    if joined.is_null()&&(proof["actualPremiseRealizations"].as_array().into_iter().flatten().any(|r|r["surface"]["text"].as_str().is_none_or(|t|!surface.contains(t.trim())))){return false;}
    if !joined.is_null()&&(joined["actualOriginalProofRelationWitness"]["actualExactBoundRuleInstance"]!=receipt||joined["actualIndependentCombinedSourceReplay"]["allOriginalSemanticClausesExactlyOnce"]!=true||joined["actualOriginalCanonicalClaims"]!=json!(std::iter::once(&unit.atom).chain(premises.iter()).collect::<Vec<_>>())||joined["text"].as_str().is_none_or(|text|!surface.contains(text))){return false;}
   }
  }
  if synt.is_null()&&(group.units.len()>1||!explanations.iter().any(|p|p["actualNativeExplanationComposition"].is_object()))&&claims.iter().any(|claim|claim["text"].as_str().is_none_or(|v|!surface.contains(v.trim()))){return false;}
 }
 !requested_explanation||program["actualRequestedExplanationsComplete"]==true
}

/// An actual committed owner revision deserves a new-state answer, not an
/// echo of the correction string. The previous statement remains historical
/// context; never realize it as a current fact or assert its logical negation.
fn revision_response(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if s.meaning["act"]!="assert"||s.answers["closureComplete"]!=true||s.answers["status"]!="supported"||s.revision_receipt["replacementSource"]!=s.source&&s.meaning["actualOriginalUtteranceCorrections"].as_array().is_none_or(Vec::is_empty)||grant["work"].as_u64().unwrap_or(0)<64||!matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){return Ok(false);}
 let mut receipt=s.revision_receipt.clone();let local=s.meaning["actualOriginalUtteranceCorrections"].as_array().cloned().unwrap_or_default();let local_only=!local.is_empty()&&receipt["replacementAtoms"].is_null();if local_only{let corrected=local.iter().map(|r|r["replacementAtom"].clone()).collect::<Vec<_>>();let replacements=s.meaning["atoms"].as_array().cloned().unwrap_or_default();let independent=replacements.iter().filter(|a|!corrected.contains(a)).cloned().collect::<Vec<_>>();let prior=local.iter().map(|r|r["priorAtom"].clone()).collect::<Vec<_>>();receipt=json!({"replacementAtoms":replacements,"actualIndependentNewAssertionAtoms":independent,"priorAtoms":prior,"actualOriginalUtteranceCorrectionOnly":true,"actualExactSourceLocalRevisions":local,"replacementSource":s.source});}
 let Ok(replacements)=decode::<Vec<Atom>>(&receipt["replacementAtoms"],"actual committed replacement propositions")else{return Ok(false);};if replacements.is_empty(){return Ok(false);}
 let original=if let Some(rows)=receipt["priorAtoms"].as_array(){rows.clone()}else if receipt["priorAtom"].is_object(){vec![receipt["priorAtom"].clone()]}else{return Ok(false);};
 if original.is_empty()||!receipt["supersededFact"].is_string()&&!receipt["supersededFacts"].is_array()&&receipt["historicalOwnerCorrection"]!=true&&!local_only{return Ok(false);}
 let work=grant["work"].as_u64().unwrap_or(0);let distinct=replacements.iter().map(Atom::key).chain(original.iter().filter_map(|v|decode::<Atom>(v,"original revised source").ok().map(|a|a.key()))).collect::<BTreeSet<_>>().len();let mut cache=surface_cache::Cache::new(grant,work.saturating_sub(work/4),distinct);let mut surfaces=Vec::new();for a in &replacements{if a.validate(true).is_err(){return Ok(false);}let Some(proof)=s.knowledge.live_relation_beliefs(&a.predicate,a.arguments.len(),s.time).find(|b|b.atom==*a&&b.sources.contains(&s.source)&&!b.epistemic.conditional())else{return Ok(false);};
  if s.knowledge.live_relation_beliefs(&a.predicate,a.arguments.len(),s.time).any(|b|b.atom==a.opposite()){return Ok(false);}let surface=semantic_change::source_surface(s,a,&mut cache,grant,c)?;if surface["text"].as_str().is_none_or(|t|t.trim().is_empty()){return Ok(false);}surfaces.push(json!({"actualReplacement":a,"actualCurrentOwnerSourceWitness":{"belief":proof.id,"sources":proof.sources},"actualNativeSurface":surface,"actualFullGrammaticalReplayQualified":surface["actualSourceAttributedSurfaceNotGeneratedGrammar"]!=true&&(surface["exactSemanticReplay"]==true||surface["exactRoleAndPolarityReplay"]==true&&surface["speechForcePreserved"]==true)}));}
 let historical=receipt["historicalOwnerCorrection"]==true;let intro=if local_only{match s.language.as_str(){"fr"=>"J’ai retenu votre rectification dans ce message :","de"=>"Ich habe deine Berichtigung in dieser Nachricht übernommen:","ja"=>"このメッセージ内の訂正を理解しました：",_=>"I’ve retained the correction within your message:"}}else{match(s.language.as_str(),historical){("fr",true)=>"J’ai retenu votre nouvelle précision :",("fr",false)=>"Correction prise en compte :",("de",true)=>"Ich habe Ihre neue Klarstellung festgehalten:",("de",false)=>"Berichtigung übernommen:",("ja",true)=>"新しい説明を記録しました：",("ja",false)=>"訂正を反映しました：",(_,true)=>"I've retained your clarification:",_=>"Correction applied:"}};
 let explanation=semantic_change::render(s,&receipt,&original,&replacements,&surfaces,&mut cache,grant,c)?;let mut text=intro.to_owned();for block in explanation["actualSourceQualifiedTransitionTextBlocks"].as_array().into_iter().flatten().filter_map(Value::as_str){text.push(' ');text.push_str(block);}
 let independent=receipt["actualIndependentNewAssertionAtoms"].as_array().cloned().unwrap_or_default();let remaining=explanation["actualUnpairedOrIndependentReplacementSurfaces"].as_array().cloned().unwrap_or_default();for (addition,rows) in [(false,remaining.iter().filter(|r|!independent.contains(&r["actualReplacement"])).collect::<Vec<_>>()),(true,remaining.iter().filter(|r|independent.contains(&r["actualReplacement"])).collect::<Vec<_>>())]{if rows.is_empty(){continue;}let note=if addition{match s.language.as_str(){"fr"=>"J’ai aussi retenu :","de"=>"Außerdem habe ich festgehalten:","ja"=>"さらに次の内容を記録しました：",_=>"I also noted:"}}else{match s.language.as_str(){"fr"=>"Les nouvelles déclarations sont :","de"=>"Die neuen Aussagen lauten:","ja"=>"新しい発言の内容：",_=>"The new statements are:"}};text.push(' ');text.push_str(note);for row in rows{append_sentence(&mut text,row["actualNativeSurface"]["text"].as_str().unwrap_or(""),&s.language);}}
 s.total_work=s.total_work.saturating_add(explanation["actualSemanticDifferenceWork"].as_u64().unwrap_or(0));
 s.answers["actualMeaningRevisionCommunication"]=json!({"actualOriginalPriorPropositions":original,"actualRevisionReceipt":receipt,"actualCurrentReplacementRealizations":surfaces,"actualSourceRevisionSemanticExplanation":explanation,"actualRevisionExplanationText":text,"actualRevisionExplanationTextSha256":asterion_store::persistence::hash(text.as_bytes()),"priorPropositionsNotPresentedAsCurrent":true,"historicalSourcePreserved":historical,"actualNewWorldTruthNotIndependentlyEstablished":true});s.responses.push(json!({"text":text,"basis":"exact-owner-revised-semantic-state-native-realization"}));s.phase="done".into();s.blocker=Value::Null;Ok(true)
}

/// Four-valued response realization for complete *grounded* query scopes.
/// Contrast refers to contrary evidence, not a rhetorical merge of two
/// mutually contradictory facts. Unknown remains lack of proof, never false.
fn unresolved_scope_response(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let status=s.answers["status"].as_str().unwrap_or("unknown").to_owned();if !matches!(status.as_str(),"unknown"|"refuted"|"inconsistent")||s.meaning["act"]!="query"||s.answers["closureComplete"]!=true||s.answers["absenceIsFalse"]!=false||s.answers["reviewedSourceQuery"].is_object()||s.answers["conditionalSolutions"].is_array()||status=="unknown"&&!s.evidence.is_empty()||read_only_context(&s.meaning)||s.meaning["sourceTypedAnswerConstraint"].is_object()||s.meaning["sourceTypedAnswerConstraints"].is_array()||s.meaning["purposeExplanation"].is_object()||s.meaning["scenarioSource"].is_string()||s.meaning["openEventFrame"].is_object()||s.meaning["relativeConjunction"]==true||s.meaning["excludedBinding"].is_object()||s.meaning["explain"]==true||s.meaning["conversationIntent"]["explanatoryPurpose"]==true{return Ok(false);}
 if !matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){return Ok(false);}let Some((graph,roots))=super::super::meaning_context::response_graph(s)?else{return Ok(false);};let [root]=roots.as_slice()else{return Ok(false);};let Some((SpeechForce::Question,queries))=graph.exact_native_query(root)else{return Ok(false);};
 if queries.is_empty()||queries.iter().any(|a|a.validate(true).is_err()||a.predicate.starts_with("event_"))||!s.knowledge.query_complete(&queries)||graph.alternatives.iter().filter(|a|a.admission==Admission::CompetingCompleteReading&&a.expression!=*root).any(|a|graph.exact_native_query(&a.expression).is_none_or(|(f,atoms)|f!=SpeechForce::Question||atoms!=queries)){return Ok(false);}
 // Do not turn a single unsupported request into a terminal response before
 // the ordinary evidence acquisition and abduction mechanisms can act.
 if status=="unknown"&&queries.len()==1{return Ok(false);}let mut cache=surface_cache::Cache::new(grant,grant["work"].as_u64().unwrap_or(0),queries.len().saturating_mul(2));
 let mut parts=Vec::new();let mut scopes=Vec::new();for a in queries{let proof=s.knowledge.query(&a,s.time)?;if proof["closureComplete"]!=true{return Ok(false);}let state=proof["status"].as_str().unwrap_or("unknown");let (positive,negative)=match state{"supported"=>(true,false),"refuted"=>(false,true),"inconsistent"=>(true,true),"unknown"=>(false,false),_=>return Ok(false)};
  let qualification=|side:&str|->&'static str{match(s.language.as_str(),side){("fr","positive")=>"Les éléments actuels étayent :",("fr","negative")=>"Les éléments contraires étayent :",("fr",_)=>"Je n’ai pas pu établir cette proposition :",("de","positive")=>"Die aktuellen Belege stützen:",("de","negative")=>"Die Gegenbelege stützen:",("de",_)=>"Diese Aussage konnte ich nicht belegen:",("ja","positive")=>"現時点の証拠が支持する内容：",("ja","negative")=>"反対の証拠が支持する内容：",("ja",_)=>"確認できていない内容：",(_,"positive")=>"The current evidence supports:",(_,"negative")=>"The contrary evidence supports:",_=>"I haven't established this proposition:"}};
  let mut realized=Vec::new();for (claimed,kind,witness) in [(a.clone(),if positive{"positive"}else{"unknown"},&proof["positive"]),(a.opposite(),"negative",&proof["negative"])]{
   if kind=="unknown"&&(positive||negative)||kind=="negative"&&!negative{continue;}
   if kind!="unknown"&&witness.as_array().is_none_or(|r|!r.iter().any(|row|s.knowledge.live_relation_beliefs(&claimed.predicate,claimed.arguments.len(),s.time).any(|b|b.atom==claimed&&!b.epistemic.conditional()&&Some(b.id.as_str())==row["belief"].as_str()&&json!(b.sources)==row["sources"]))){return Ok(false);}
   let Some(rendered)=cache.native(s,&claimed,c)?else{return Ok(false);};let Some(text)=rendered["text"].as_str()else{return Ok(false);};let mut line=qualification(kind).to_owned();append_sentence(&mut line,text,&s.language);parts.push(line);realized.push(json!({"exactScopedProposition":claimed,"actualProofPolarity":kind,"actualNativeProofWitnesses":if kind=="unknown"{Value::Null}else{witness.clone()},"actualTargetSurface":rendered,"assertedWorldFact":false}));}
  scopes.push(json!({"actualOriginalQueryAtom":a,"actualFourValuedState":state,"actualNativeQueryProof":proof,"actualScopedRealizations":realized}));
 }
 if parts.is_empty()||status=="unknown"&&scopes.iter().all(|r|r["actualFourValuedState"]=="unknown"){return Ok(false);}let record=json!({"schema":"asterion.control.native-scoped-uncertainty-realization/1","actualOriginalQueryExpression":root,"actualOriginalAggregateStatus":status,"actualIndependentConjunctScopes":scopes,"absenceIsFalse":false,"jointBindingNotClaimed":true,"sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false});if crate::cognition::workspace::serialized_extent(&record)?.saturating_mul(4)>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4{return Ok(false);}
 s.answers["actualMeaningScopedUncertaintyCommunication"]=record;s.responses.push(json!({"text":parts.join("\n"),"basis":"exact-native-meaning-four-valued-scope-realization"}));s.phase="done".into();s.blocker=Value::Null;Ok(true)
}
