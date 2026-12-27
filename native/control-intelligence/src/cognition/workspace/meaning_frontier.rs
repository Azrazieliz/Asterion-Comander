//! The unresolved semantic frontier is a first-class part of meaning, not
//! a failed parser log. Compile original structural roles and lexical sense
//! alternatives into typed source scope even when no native predicate can
//! yet be admitted. Exact source spans and the acquired inventory remain
//! independent of one another and of any eventual owner interpretation.
use super::*;
use semantic::meaning_graph::{ContextLinkKind,ContextScope,Expression,MeaningGraph,Modality,Qualification,SourcePin,SourceRole,TermKind};

fn text_at<'a>(s:&'a Interaction,span:&Value)->Option<(&'a str,[u64;2])>{
 let a=span[0].as_u64()?;let b=span[1].as_u64()?;if a>=b{return None;}Some((s.text.get(usize::try_from(a).ok()?..usize::try_from(b).ok()?)?,[a,b]))
}
fn term_scope(s:&Interaction,g:&mut MeaningGraph,sc:&ContextScope,span:[u64;2],raw:&str,pos:&str)->Result<String,String>{
 let value=if matches!(pos,"VERB"|"AUX"|"ADJ"|"ADV"){TermKind::Concept{namespace:format!("{}:unresolved-original-form",s.language),identity:format!("{}:{}:{}",span[0],span[1],raw)}}else if pos=="NUM"{let value=raw.parse::<i64>().ok().map_or_else(||json!(raw),|v|json!(v));TermKind::Literal{value}}else{TermKind::Entity{canonical:json!(raw)}};
 g.add_term(sc,value)
}
fn role(s:&Interaction,g:&mut MeaningGraph,sc:&ContextScope,r:&Value)->Result<Option<SourceRole>,String>{
 let Some((raw,span))=text_at(s,&r["originalSpan"])else{return Ok(None);};if r["originalText"]!=raw{return Ok(None);}
 let tag=r["partOfSpeech"].as_str().unwrap_or("");let term=term_scope(s,g,sc,span,raw,tag)?;
 let role=r["role"].as_str().or_else(||r["dependentRole"].as_str()).unwrap_or("source-role");
 Ok(Some(SourceRole{role:role.into(),term,original_span:Some(span),span_coordinate:"exact-original-utterance-local-byte-span".into()}))
}
fn source_node(g:&mut MeaningGraph,sc:&ContextScope,pins:BTreeSet<String>,predicate:&str,roles:Vec<SourceRole>,body:&Value,qualification:Qualification)->Result<String,String>{
 g.add_expression(sc,Expression::SourceRole{predicate:predicate.into(),roles,original_scope_digest:digest("control.meaning.source-frontier-structure",body)?},qualification,pins)
}
fn clause(s:&Interaction,g:&mut MeaningGraph,sc:&ContextScope,owner:&str,row:&Value)->Result<Option<(String,Vec<[u64;2]>)>,String>{
 let Some((raw,predicate_span))=text_at(s,&row["predicateSpan"])else{return Ok(None);};if row["originalPredicate"]!=raw||row["meaningEstablished"]!=false{return Ok(None);}
 let term=term_scope(s,g,sc,predicate_span,raw,"VERB")?;
 let mut roles=vec![SourceRole{role:"source-clause-predicate".into(),term,original_span:Some(predicate_span),span_coordinate:"exact-original-utterance-local-byte-span".into()}];let mut spans=vec![predicate_span];
 for r in row["originalArgumentRoles"].as_array().into_iter().flatten().take(12){if let Some(role)=role(s,g,sc,r)?{if let Some(span)=role.original_span{spans.push(span);}roles.push(role);}}
 for modifier in row["attachedModifierHypotheses"].as_array().into_iter().flatten().take(12){if let Some(mut r)=role(s,g,sc,&modifier["token"])?{if let Some(span)=r.original_span{spans.push(span);}r.role=format!("source-scope-modifier:{}",r.role);roles.push(r);}}
 let id=source_node(g,sc,BTreeSet::from([owner.into()]),raw,roles,row,Qualification::Unresolved)?;Ok(Some((id,spans)))
}
/// Build explicit structural alternatives and lexically acquired candidates
/// attached to exact original role spans. Ranking is not interpretation;
/// later experience can independently resolve the source role rather than
/// silently selecting the highest scored sense.
pub(super) fn acquire(s:&Interaction,g:&mut MeaningGraph,sc:&ContextScope,owner:&str,analysis:&Value)->Result<Vec<String>,String>{
 let contract=&analysis["sourceObligationContract"];
 if analysis["originalObjective"]!=s.text||contract["originalObjective"]!=s.text||contract["originalSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||contract["meaningEstablished"]==true||contract["generatedCandidateConsulted"]!=false{return Ok(vec![]);}
 let mut roots=Vec::new();let mut anchors=BTreeMap::<String,Vec<[u64;2]>>::new();
 for row in contract["candidateObligations"].as_array().into_iter().flatten().take(12){if let Some((id,spans))=clause(s,g,sc,owner,row)?{anchors.insert(id.clone(),spans);roots.push(id);}}
 for alternate in contract["alternativeStructuralReadings"].as_array().into_iter().flatten().take(6){if alternate["actualCandidateMeaningNotEstablished"]!=true{continue;}let mut children=Vec::new();for row in alternate["alternativeOriginalObligations"].as_array().into_iter().flatten().take(8){if let Some((id,spans))=clause(s,g,sc,owner,row)?{anchors.insert(id.clone(),spans);children.push(id);}}
  if !children.is_empty(){let node=g.add_conjunction(sc,children,Qualification::Unresolved,owner)?;roots.push(node);}}
 if roots.is_empty(){return Ok(roots);}
 // The independently acquired lexical inventory applies to the actual
 // original structural tokens. Source-sense candidates are typed concept
 // nodes (canonical synset IDs), not entities and not owner assertions.
 let lexical=&analysis["originalContextualSenseGraph"];
 if lexical["schema"]=="asterion.control.original-contextual-sense-graph/1"&&lexical["sourceRoot"]==control_language_structure::contextual_sense::SOURCE_ROOT&&lexical["contextualMeaningEstablished"]==false&&lexical["worldFactsAsserted"]==false{
  let lineage=digest("control.meaning.original-contextual-sense-lineage",&json!([lexical["sourceRoot"],lexical["modelSourceSha256"],lexical["assessmentSha256"],lexical["sourceExpansionAssessmentSha256"]]))?;
  let source=g.add_source(SourcePin{root:control_language_structure::contextual_sense::SOURCE_ROOT.into(),modality:Modality::LearnedSource,sha256:lexical["modelSourceSha256"].as_str().map(str::to_owned),sha256_kind:Some("source-trained-contextual-sense-model".into()),scope_digest:None,original_byte_span:None,original_time_interval_us:None,model_revision:None,receipt_digest:Some(lineage)})?;
  let mut emitted=0usize;let mut total_candidates=0usize;
  for token in lexical["originalTokens"].as_array().into_iter().flatten(){if emitted>=20{break;}let Some((raw,span))=text_at(s,&token["sourceSpan"])else{continue;};if token["originalSurface"]!=raw||token["contextualMeaningEstablished"]!=false{continue;}
   let attached=anchors.iter().filter(|(_,spans)|spans.iter().any(|[a,b]|*a<=span[0]&&span[1]<=*b)).map(|(id,_)|id.clone()).collect::<Vec<_>>();if attached.is_empty(){continue;}
   let form=term_scope(s,g,sc,span,raw,token["partOfSpeech"].as_str().unwrap_or(""))?;
   let mut candidates=BTreeMap::<String,Value>::new();for lemma in token["lemmaCandidates"].as_array().into_iter().flatten(){for rank in lemma["rankings"].as_array().into_iter().flatten(){let Some(id)=rank["synset"].as_str().filter(|v|!v.is_empty()&&v.len()<128)else{continue;};candidates.entry(id.into()).or_insert_with(||json!({"lemma":lemma["lemma"],"ranking":rank}));}}
   if candidates.is_empty()||candidates.len()>12||total_candidates.saturating_add(candidates.len())>48{continue;}total_candidates+=candidates.len();
   let pins=BTreeSet::from([owner.into(),source.clone()]);let mut choices=Vec::new();for(id,witness)in candidates{let concept=g.add_term(sc,TermKind::Concept{namespace:"original-lexical-synset".into(),identity:id})?;
    let roles=vec![SourceRole{role:"exact-source-form".into(),term:form.clone(),original_span:Some(span),span_coordinate:"exact-original-utterance-local-byte-span".into()},SourceRole{role:"source-lexical-sense-candidate".into(),term:concept,original_span:None,span_coordinate:"original-acquired-lexical-concept".into()}];
    let candidate=source_node(g,sc,pins.clone(),"source-concept-role-alternative",roles,&json!({"originalToken":token["sourceToken"],"originalSpan":span,"actualCandidateWitness":witness,"sourceMeaningNotEstablished":true}),Qualification::CompetingInterpretation)?;choices.push(candidate);}
   let node=if choices.len()==1{choices.pop().unwrap()}else{g.add_expression(sc,Expression::Any{children:choices},Qualification::CompetingInterpretation,pins.clone())?};
   for clause in attached{g.link(&clause,&node,ContextLinkKind::SupportingEvidence,pins.clone())?;}emitted+=1;
  }
 }
 Ok(roots)
}

const PENDING:&str="pendingNativeMeaningFrontierClarification";
fn seal(v:&Value)->Result<String,String>{digest("control.meaning.frontier-clarification",v)}
/// Ask about a single exact unresolved lexical role only where the complete
/// acquired candidate inventory supplies genuinely distinct concrete senses.
/// No request wording or domain-specific term selects this path.
pub(super) fn communicate(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if s.meaning.is_object()||s.language!="en"&&s.language!="auto"||!registered_utterance(&s.source)||grant["work"].as_u64().unwrap_or(0)<64{return Ok(false);}
 let Some((graph,roots))=super::meaning_context::frontier_graph(s)?else{return Ok(false);};
 let mut candidates=BTreeMap::<String,Value>::new();
 for anchor in &roots{for l in graph.context_links.iter().filter(|l|l.from==*anchor&&l.kind==ContextLinkKind::SupportingEvidence){
  let Some(node)=graph.expressions.get(&l.to)else{continue;};let Expression::Any{children}= &node.expression else{continue;};if !(2..=3).contains(&children.len())||node.qualification!=Qualification::CompetingInterpretation{continue;}
  let mut senses=Vec::new();let mut span=None;for id in children{let Some(row)=graph.expressions.get(id)else{continue;};let Expression::SourceRole{roles,..}= &row.expression else{continue;};let Some(a)=roles.iter().find(|r|r.role=="exact-source-form")else{continue;};let Some(b)=roles.iter().find(|r|r.role=="source-lexical-sense-candidate")else{continue;};let Some(p)=a.original_span else{continue;};if span.is_some_and(|v|v!=p){senses.clear();break;}span=Some(p);
   let Some(TermKind::Concept{namespace,identity})=graph.terms.get(&b.term).map(|t|&t.term)else{continue;};if namespace!="original-lexical-synset"{continue;}senses.push(json!({"synset":identity,"candidateExpression":id,"conceptTerm":b.term}));}
  if senses.len()!=children.len(){continue;}let Some(span)=span else{continue;};candidates.entry(json!(span).to_string()).or_insert(json!({"sourceSpan":span,"choiceExpression":l.to,"actualOptions":senses}));
 }}
 // Several ambiguous roles require broader semantic recovery; selecting one
 // by rank/position would misrepresent the actual first unresolved meaning.
 if candidates.len()!=1{return Ok(false);}let mut record=candidates.into_values().next().unwrap();let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let minimum=control_language_structure::lexical_knowledge::minimum_verification_memory()?;if memory/4<minimum{return Ok(false);}
 let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut labels=BTreeSet::new();let mut options=Vec::new();
 for candidate in record["actualOptions"].as_array().into_iter().flatten(){let Some(id)=candidate["synset"].as_str()else{return Ok(false);};let Some(source)=bank.original_concept(id,c)?else{return Ok(false);};let definition=source["originalSynset"]["definition"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(" ");if definition.is_empty()||definition.len()>256||!labels.insert(definition.clone()){return Ok(false);}let mut row=candidate.clone();row["definition"]=json!(definition);row["actualOriginalSenseSource"]=json!({"sourceRoot":source["sourceRoot"],"originalSynsetFileSha256":source["originalSynsetFileSha256"],"originalSynset":id});options.push(row);}
 let Some((form,_))=text_at(s,&record["sourceSpan"])else{return Ok(false);};
 let text=format!("What do you mean by ‘{form}’ here?\n{}",options.iter().enumerate().map(|(i,r)|format!("{}. {}",i+1,r["definition"].as_str().unwrap_or(""))).collect::<Vec<_>>().join("\n"));
 record["actualOptions"]=json!(options);record["schema"]=json!("asterion.control.native-meaning-frontier-clarification/1");record["originalSource"]=json!(s.source);record["originalUtteranceSha256"]=json!(asterion_store::persistence::hash(s.text.as_bytes()));record["actualOriginalSourceForm"]=json!(form);record["actualGraphDigest"]=json!(digest("control.meaning.frontier-graph",&json!(graph))?);record["externalEffectsAuthorized"]=json!(false);
 s.discourse[PENDING]=json!({"digest":seal(&record)?,"body":record});s.responses.push(json!({"text":text,"basis":"source-qualified-semantic-frontier-clarification"}));s.answers=json!({"status":"clarification","actualOriginalMeaningNotEstablished":true,"actualSourceRoleClarification":record,"externalEffectsAuthorized":false});reject(s,"native-source-concept-clarification",json!({"originalMeaningUnresolved":true,"sourceSenseAlternativesPreserved":true}));Ok(true)
}
/// A selected original lexical sense establishes only the meaning of that
/// prior exact occurrence. Never interpret a numeric selection as a new
/// command or restart an unresolved original objective automatically.
pub(super) fn choose(s:&mut Interaction)->Result<bool,String>{
 let pending=s.discourse[PENDING].clone();if pending.is_null(){return Ok(false);}
 let body=&pending["body"];if body["schema"]!="asterion.control.native-meaning-frontier-clarification/1"||body["externalEffectsAuthorized"]!=false||pending["digest"].as_str()!=seal(body).ok().as_deref(){if let Some(row)=s.discourse.as_object_mut(){row.remove(PENDING);}return Ok(false);}
 let labels=body["actualOptions"].as_array().into_iter().flatten().map(|r|r["definition"].clone()).collect::<Vec<_>>();
 let choice=dialogue::select_option(&s.text,&labels);if let Some(row)=s.discourse.as_object_mut(){row.remove(PENDING);}
 let Some(choice)=choice else{return Ok(false);};let Some(option)=body["actualOptions"].get(choice)else{return Ok(false);};
 if !super::meaning_context::confirm_frontier(s,body,option)?{return Ok(false);}
 s.answers=json!({"status":"source-concept-sense-clarified","actualSelectedOriginalSense":option,"originalScopeMeaningStillUnresolved":true,"originalObjectiveReexecuted":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 let form=body["actualOriginalSourceForm"].as_str().unwrap_or("");let definition=option["definition"].as_str().unwrap_or("");s.responses.push(json!({"text":format!("Understood: by ‘{form}’, you meant {definition}. I’ve retained that meaning for the original context."),"basis":"explicit-owner-source-local-concept-selection"}));s.phase="done".into();s.blocker=Value::Null;Ok(true)
}
