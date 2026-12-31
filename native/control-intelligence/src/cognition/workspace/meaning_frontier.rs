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
 for r in row["originalArgumentRoles"].as_array().into_iter().flatten(){if let Some(role)=role(s,g,sc,r)?{if let Some(span)=role.original_span{spans.push(span);}roles.push(role);}}
 for modifier in row["attachedModifierHypotheses"].as_array().into_iter().flatten(){if let Some(mut r)=role(s,g,sc,&modifier["token"])?{if let Some(span)=r.original_span{spans.push(span);}r.role=format!("source-scope-modifier:{}",r.role);roles.push(r);}}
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
 for row in contract["candidateObligations"].as_array().into_iter().flatten(){if let Some((id,spans))=clause(s,g,sc,owner,row)?{anchors.insert(id.clone(),spans);roots.push(id);}}
 for alternate in contract["alternativeStructuralReadings"].as_array().into_iter().flatten(){if alternate["actualCandidateMeaningNotEstablished"]!=true{continue;}let mut children=Vec::new();for row in alternate["alternativeOriginalObligations"].as_array().into_iter().flatten(){if let Some((id,spans))=clause(s,g,sc,owner,row)?{anchors.insert(id.clone(),spans);children.push(id);}}
  if !children.is_empty(){let node=g.add_conjunction(sc,children,Qualification::Unresolved,owner)?;roots.push(node);}}
 if roots.is_empty(){return Ok(roots);}
 // The independently acquired lexical inventory applies to the actual
 // original structural tokens. Source-sense candidates are typed concept
 // nodes (canonical synset IDs), not entities and not owner assertions.
 let lexical=&analysis["originalContextualSenseGraph"];
 if lexical["schema"]=="asterion.control.original-contextual-sense-graph/1"&&lexical["sourceRoot"]==control_language_structure::contextual_sense::SOURCE_ROOT&&lexical["contextualMeaningEstablished"]==false&&lexical["worldFactsAsserted"]==false{
  let foreign=lexical["actualOriginalForeignContextTransport"]==true;
  if foreign&&(lexical["actualOriginalSourceSha256"]!=hash(&s.text)||lexical["actualOriginalForeignLanguage"]!=s.language||lexical["foreignContextCompetenceQualified"]!=false||lexical["actualEnglishHeldAssessmentNotForeignQualification"]!=true){return Ok(roots);}
  let lineage=digest("control.meaning.original-contextual-sense-lineage",&json!([lexical["sourceRoot"],lexical["modelSourceSha256"],lexical["assessmentSha256"],lexical["sourceExpansionAssessmentSha256"],lexical["actualSourceStructureRevision"],lexical["actualOriginalForeignLanguage"]]))?;
  let source=g.add_source(SourcePin{root:control_language_structure::contextual_sense::SOURCE_ROOT.into(),modality:Modality::LearnedSource,sha256:lexical["modelSourceSha256"].as_str().map(str::to_owned),sha256_kind:Some("source-trained-contextual-sense-model".into()),scope_digest:None,original_byte_span:None,original_time_interval_us:None,model_revision:None,receipt_digest:Some(lineage)})?;
  for token in lexical["originalTokens"].as_array().into_iter().flatten(){let Some((raw,span))=text_at(s,&token["sourceSpan"])else{continue;};if token["originalSurface"]!=raw||token["contextualMeaningEstablished"]!=false{continue;}
   let attached=anchors.iter().filter(|(_,spans)|spans.iter().any(|[a,b]|*a<=span[0]&&span[1]<=*b)).map(|(id,_)|id.clone()).collect::<Vec<_>>();if attached.is_empty(){continue;}
   let form=term_scope(s,g,sc,span,raw,token["partOfSpeech"].as_str().unwrap_or(""))?;
   let mut candidates=BTreeMap::<String,Value>::new();let mut pins=BTreeSet::from([owner.into(),source.clone()]);let mut unresolved=Vec::new();for lemma in token["lemmaCandidates"].as_array().into_iter().flatten(){
    if foreign{let inventory=&lemma["actualOriginalForeignLemmaInventory"];if inventory["language"]!=s.language||inventory["originalLemma"]!=lemma["lemma"]||inventory["exactSourceLexicalMembershipOnly"]!=true{continue;}if let Some(sha)=inventory["sourceLexicalDataSha256"].as_str(){let pin=g.add_source(SourcePin{root:format!("original-interlingual-lexical:{}:{sha}",s.language),modality:Modality::LearnedSource,sha256:Some(sha.into()),sha256_kind:Some("original-multilingual-lexical-source".into()),scope_digest:None,original_byte_span:None,original_time_interval_us:None,model_revision:lexical["actualSourceStructureRevision"].as_str().map(str::to_owned),receipt_digest:Some(digest("control.meaning.original-foreign-lexical-inventory",inventory)? )})?;pins.insert(pin);}
     if inventory["originalUnmappedSourceSenseRows"].as_array().is_none_or(|r|!r.is_empty()){unresolved.push(json!({"actualOriginalForeignLemma":lemma["lemma"],"actualOriginalUnmappedSenseRows":inventory["originalUnmappedSourceSenseRows"],"actualNoSourceEnglishConceptInvented":true}));}}
    for rank in lemma["rankings"].as_array().into_iter().flatten(){let Some(id)=rank["synset"].as_str().filter(|v|!v.is_empty()&&v.len()<128)else{continue;};if foreign&&(rank["actualForeignSenseEstablished"]!=false||rank["actualOriginalSharedSourceConcept"]["actualOriginalEnglishSynset"]!=id){continue;}candidates.entry(id.into()).or_insert_with(||json!({"lemma":lemma["lemma"],"ranking":rank,"actualOriginalForeignSourceInventory":lemma["actualOriginalForeignLemmaInventory"]}));}}
   if foreign&&(!unresolved.is_empty()||token["actualUnresolvedSourceSenseMass"].as_f64().unwrap_or(1.0)>0.0){let gap=source_node(g,sc,pins.clone(),"source-unmapped-original-foreign-meaning",vec![SourceRole{role:"exact-source-form".into(),term:form.clone(),original_span:Some(span),span_coordinate:"exact-original-utterance-local-byte-span".into()}],&json!({"actualOriginalUnmappedForeignLexicalCandidates":unresolved,"actualUnresolvedOriginalSenseMass":token["actualUnresolvedSourceSenseMass"],"actualOriginalToken":token["sourceToken"],"actualSourceMeaningNotEstablished":true}),Qualification::Unresolved)?;for clause in &attached{g.link(clause,&gap,ContextLinkKind::SupportingEvidence,pins.clone())?;}}
   if candidates.is_empty(){continue;}
   let mut choices=Vec::new();for(id,witness)in candidates{let concept=g.add_term(sc,TermKind::Concept{namespace:"original-lexical-synset".into(),identity:id})?;
    let roles=vec![SourceRole{role:"exact-source-form".into(),term:form.clone(),original_span:Some(span),span_coordinate:"exact-original-utterance-local-byte-span".into()},SourceRole{role:"source-lexical-sense-candidate".into(),term:concept,original_span:None,span_coordinate:"original-acquired-lexical-concept".into()}];
    let candidate=source_node(g,sc,pins.clone(),"source-concept-role-alternative",roles,&json!({"originalToken":token["sourceToken"],"originalSpan":span,"actualCandidateWitness":witness,"sourceMeaningNotEstablished":true}),Qualification::CompetingInterpretation)?;choices.push(candidate);}
   let node=if choices.len()==1{choices.pop().unwrap()}else{g.add_expression(sc,Expression::Any{children:choices},Qualification::CompetingInterpretation,pins.clone())?};
   for clause in attached{g.link(&clause,&node,ContextLinkKind::SupportingEvidence,pins.clone())?;}
  }
 }
 Ok(roots)
}

const PENDING:&str="pendingNativeMeaningFrontierClarification";
fn seal(v:&Value)->Result<String,String>{digest("control.meaning.frontier-clarification",v)}
fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
/// An Elysium source sense selection is eligible only inside the same
/// authenticated foreground packet lease and after its exact native prompt
/// was actually displayed. A generated option is not a displayed option.
#[path="meaning_frontier/reviewed_display.rs"] mod reviewed_display;
pub(super) fn reviewed_display(s:&Interaction,record:&Value)->Option<SourcePin>{reviewed_display::verified(s,record)}
/// Ask about a single exact unresolved lexical role only where the complete
/// acquired candidate inventory supplies genuinely distinct concrete senses.
/// No request wording or domain-specific term selects this path.
#[path="meaning_frontier/clarification.rs"] mod clarification;
#[path="meaning_frontier/replay.rs"] mod replay;
fn publish(s:&mut Interaction,record:Value,text:String)->Result<bool,String>{
 s.discourse[PENDING]=json!({"digest":seal(&record)?,"body":record});s.responses.push(json!({"text":text,"basis":"source-qualified-semantic-frontier-clarification"}));s.answers=json!({"status":"clarification","actualOriginalMeaningNotEstablished":true,"actualSourceRoleClarification":record,"externalEffectsAuthorized":false});reject(s,"native-source-concept-clarification",json!({"originalMeaningUnresolved":true,"sourceSenseAlternativesPreserved":true}));Ok(true)
}
pub(super) fn communicate(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if s.meaning.is_object()||!super::meaning_context::contextual_owner_source(s,&s.source)||grant["work"].as_u64().unwrap_or(0)<64{return Ok(false);}
 let Some((graph,roots))=super::meaning_context::frontier_graph(s)?else{return Ok(false);};let mut work=grant["work"].as_u64().unwrap_or(0);let initial_work=work;
 let mut candidates=BTreeMap::<String,Value>::new();
 for anchor in &roots{for l in graph.context_links.iter().filter(|l|l.from==*anchor&&l.kind==ContextLinkKind::SupportingEvidence){
  if work==0||c.load(Ordering::Acquire){return Ok(false);}work-=1;
  let Some(node)=graph.expressions.get(&l.to)else{continue;};let Expression::Any{children}= &node.expression else{continue;};if children.len()<2||node.qualification!=Qualification::CompetingInterpretation{continue;}
  let mut senses=Vec::new();let mut span=None;for id in children{let Some(row)=graph.expressions.get(id)else{continue;};let Expression::SourceRole{roles,..}= &row.expression else{continue;};let Some(a)=roles.iter().find(|r|r.role=="exact-source-form")else{continue;};let Some(b)=roles.iter().find(|r|r.role=="source-lexical-sense-candidate")else{continue;};let Some(p)=a.original_span else{continue;};if span.is_some_and(|v|v!=p){senses.clear();break;}span=Some(p);
   let Some(TermKind::Concept{namespace,identity})=graph.terms.get(&b.term).map(|t|&t.term)else{continue;};if namespace!="original-lexical-synset"{continue;}senses.push(json!({"synset":identity,"candidateExpression":id,"conceptTerm":b.term}));}
  if senses.len()!=children.len(){continue;}let Some(span)=span else{continue;};let row=candidates.entry(json!([span,l.to]).to_string()).or_insert(json!({"sourceSpan":span,"choiceExpression":l.to,"actualOptions":senses,"actualAffectedOriginalClauseAnchors":[]}));if let Some(anchors)=row["actualAffectedOriginalClauseAnchors"].as_array_mut(){if !anchors.contains(&json!(anchor)){anchors.push(json!(anchor));}}
 }}
 // More than one ambiguous role is not a reason to abandon the request.
 // Prefer the distinction with greatest complete source-obligation reach,
 // then information gained over distinct original hypotheses.
 let contract=super::source_requested_operation::cached_current_contract(s).unwrap_or(&s.objective_analysis["sourceObligationContract"]);let tokens=contract["sourceTokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let exact_contract=contract["originalObjective"]==s.text&&contract["originalSha256"]==hash(&s.text);
 let framing=exact_contract.then(||control_language_structure::discourse::read_only_prefatory_scope(&s.text,tokens)).flatten();
 let selected_documents=s.evidence.explanatory_prose_document_refs()?;
 let mut candidates=candidates.into_values().filter(|candidate|{
  let span=&candidate["sourceSpan"];
  // A named label in exact selected original material is a source
  // reference, not a request for its dictionary definition. Its actual
  // relation or function may still need reasoning. Preserve lexical
  // alternatives without asking the owner to redefine the source label.
  if let Some((form,_))=text_at(s,span){
   let source_label=(form.chars().any(char::is_alphabetic)&&form.chars().filter(|c|c.is_alphabetic()).all(char::is_uppercase))
     ||exact_contract&&tokens.iter().any(|t|t["originalSpan"]==*span&&t["partOfSpeech"]=="PROPN");
   if source_label&&selected_documents.iter().any(|(_,_,_,text)|text.split(|ch:char|!ch.is_alphanumeric()&&ch!='_').any(|word|word==form)){return false;}
  }
  if framing.as_ref().and_then(|f|f["actualOriginalInterrogativeFocusSpan"][0].as_u64()).is_some_and(|a|span[1].as_u64().is_some_and(|b|b<=a)){return false;}
  // An interrogative nominal is the role of the expected answer (e.g.
  // a temporal or spatial value), not itself an independently ambiguous
  // object to define. Preserve its candidate lexical senses in the graph
  // while asking for actual contextual role resolution rather than a menu
  // of dictionary meanings.
  if exact_contract&&s.text.trim_end().ends_with(['?','？'])&&tokens.iter().find(|t|t["originalSpan"]==*span).is_some_and(|head|tokens.iter().any(|t|t["predictedParent"]==head["tokenId"]&&t["dependentRole"]=="det"&&t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("PronType=Int")||v.contains("PronType=Rel")))){return false;}
  true
 }).collect::<Vec<_>>();candidates.sort_by_key(|r|(std::cmp::Reverse(r["actualAffectedOriginalClauseAnchors"].as_array().map(Vec::len).unwrap_or(0)),std::cmp::Reverse(r["actualOptions"].as_array().map(Vec::len).unwrap_or(0)),r["sourceSpan"].to_string()));
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let minimum=control_language_structure::lexical_knowledge::minimum_verification_memory()?;if memory/4<minimum{return Ok(false);}
 let graph_digest=digest("control.meaning.frontier-graph",&json!(graph))?;let lang=match s.language.as_str(){"fr"=>"fr","de"=>"de","ja"=>"ja",_=>"en"}.to_owned();
 for mut record in candidates{let Some((form,_))=text_at(s,&record["sourceSpan"])else{continue;};let form=form.to_owned();let options=match clarification::acquire_options(&lang,&record,memory/2,&mut work,c){Ok(Some(v))=>v,Ok(None)=>continue,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};let ids=options.iter().filter_map(|r|r["synset"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();if ids.len()!=options.len(){continue;}
  record["actualOptions"]=json!(options);record["actualRemainingSenseIds"]=json!(ids);record["actualPriorNarrowingSelections"]=json!([]);record["schema"]=json!("asterion.control.native-meaning-frontier-clarification/1");record["originalSource"]=json!(s.source);record["originalUtteranceSha256"]=json!(hash(&s.text));record["actualOriginalSourceText"]=json!(s.text);record["actualOriginalSourceOriginOffset"]=json!(s.source_text_origin_offset);record["actualOriginalSourceForm"]=json!(form);record["actualGraphDigest"]=json!(graph_digest);record["actualProjectIdentity"]=json!(super::meaning_context::project_identity(s));record["actualPromptLanguage"]=json!(lang);record["externalEffectsAuthorized"]=json!(false);if let Some(lease)=super::meaning_context::ephemeral_elysium_context(s){record["actualEphemeralElysiumSourcePacketLease"]=json!(lease);record["actualEphemeralElysiumContextOnly"]=json!(true);}
  let text=match clarification::prompt(&mut record,&s.source,memory/2,&mut work,c){Ok(Some(v))=>v,Ok(None)=>continue,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};if serialized_extent(&record)?.saturating_mul(8)>memory/4{continue;}s.total_work=s.total_work.saturating_add(initial_work.saturating_sub(work));return publish(s,record,text);
 }Ok(false)
}
/// A delayed exact definition must also identify the original source form,
/// unless a still-visible Elysium prompt independently establishes it.
pub(super) fn exact_delayed_choice(text:&str,body:&Value,option:&Value)->bool{
 let form=body["actualOriginalSourceForm"].as_str().unwrap_or("");let value=option["actualDisplayDefinition"].as_str().or_else(||option["definition"].as_str()).unwrap_or("");let text=text.trim();
 !form.is_empty()&&!value.is_empty()&&[format!("‘{form}’: {value}"),format!("\"{form}\": {value}"),format!("« {form} » : {value}"),format!("「{form}」: {value}")].iter().any(|v|v==text)
}
/// A selection establishes only a meaning of an earlier exact occurrence.
pub(super) fn choose(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let pending=s.discourse[PENDING].clone();if pending.is_null(){return Ok(false);}
 let mut body=pending["body"].clone();if body["schema"]!="asterion.control.native-meaning-frontier-clarification/1"||body["externalEffectsAuthorized"]!=false||pending["digest"].as_str()!=seal(&body).ok().as_deref(){if let Some(row)=s.discourse.as_object_mut(){row.remove(PENDING);}return Ok(false);}
 let ephemeral=super::meaning_context::ephemeral_elysium_context(s).is_some();let reviewed=if ephemeral{reviewed_display(s,&body)}else{None};let source=body["originalSource"].as_str().unwrap_or("");
 if !super::meaning_context::contextual_owner_source(s,&s.source)||!super::meaning_context::contextual_owner_source(s,source)||body["actualProjectIdentity"]!=json!(super::meaning_context::project_identity(s))||ephemeral&&reviewed.is_none()||!ephemeral&&body["actualEphemeralElysiumContextOnly"]==true{
  if let Some(row)=s.discourse.as_object_mut(){row.remove(PENDING);}return Ok(false);
 }
 let immediate=s.discourse["sourceNativeSemanticMeaningContext"]["lastOriginalOwnerSource"].as_str()==body["actualPromptSource"].as_str().or(body["originalSource"].as_str());
 let presented=body["actualPresentedOptions"].as_array().cloned().unwrap_or_else(||body["actualOptions"].as_array().into_iter().flatten().map(|r|json!({"actualLabel":r["definition"],"actualSenseIds":[r["synset"]]})).collect());let labels=presented.iter().map(|r|r["actualLabel"].clone()).collect::<Vec<_>>();
 let direct_options=body["actualOptions"].as_array().cloned().unwrap_or_default();
 let exact=direct_options.iter().filter(|r|exact_delayed_choice(&s.text,&body,r)||ephemeral&&r["definition"].as_str()==Some(s.text.trim())).collect::<Vec<_>>();
 let selection=if exact.len()==1{Some(vec![exact[0]["synset"].clone()])}else if immediate{dialogue::select_option(&s.text,&labels).and_then(|i|presented.get(i)).and_then(|v|v["actualSenseIds"].as_array().cloned())}else{None};
 let Some(ids)=selection else{return Ok(false);};if ids.is_empty(){if let Some(row)=s.discourse.as_object_mut(){row.remove(PENDING);}s.answers=json!({"status":"clarification","actualOwnerRejectedAvailableSourceSenseCandidates":true,"actualOriginalScopeStillUnresolved":true,"externalEffectsAuthorized":false});s.responses.push(json!({"text":match s.language.as_str(){"fr"=>"D’accord. Peux-tu préciser le sens dans ce contexte ?","de"=>"Verstanden. Welche Bedeutung meinst du in diesem Zusammenhang?","ja"=>"わかりました。この文脈での意味を教えてください。",_=>"Understood. What meaning did you intend in that context?"},"basis":"owner-rejected-incomplete-lexical-frontier"}));s.phase="done".into();return Ok(true);}
 let remaining=body["actualRemainingSenseIds"].as_array().cloned().unwrap_or_else(||direct_options.iter().map(|r|r["synset"].clone()).collect());if ids.iter().any(|id|!remaining.contains(id)){return Ok(false);}
 if ids.len()>1{
  if ids.len()>=remaining.len(){return Ok(false);}let before=body.clone();body["actualRemainingSenseIds"]=json!(ids);let Some(history)=body["actualPriorNarrowingSelections"].as_array_mut()else{return Ok(false);};history.push(json!({"actualChoiceSource":s.source,"actualChoiceText":s.text,"actualChoiceTextSha256":hash(&s.text),"actualPriorPresentedOptions":before["actualPresentedOptions"],"actualPriorPromptSource":before["actualPromptSource"],"actualPriorPromptSha256":before["actualClarificationTextSha256"],"actualPriorReviewedDisplaySourceRoot":reviewed.as_ref().map(|p|&p.root),"actualPriorRemainingSenseIds":remaining,"actualSelectedRemainingSenseIds":ids,"actualNotFinalSenseSelection":true}));let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut work=grant["work"].as_u64().unwrap_or(0);let initial=work;let text=match clarification::prompt(&mut body,&s.source,memory/2,&mut work,c){Ok(Some(v))=>v,Ok(None)=>return Ok(false),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};if serialized_extent(&body)?.saturating_mul(8)>memory/4{return Ok(false);}if !super::meaning_context::narrow_frontier(s,&before,&body)?{return Ok(false);}s.total_work=s.total_work.saturating_add(initial.saturating_sub(work));return publish(s,body,text);
 }
 let Some(option)=direct_options.iter().find(|r|r["synset"]==ids[0])else{return Ok(false);};
 if !super::meaning_context::confirm_frontier(s,&body,option)?{return Ok(false);}
 if let Some(row)=s.discourse.as_object_mut(){row.remove(PENDING);}
 // The exact source-local meaning is independently established even
 // when the complete prior objective could not yet be reopened. Keep its
 // source graph certificate available to ordinary later conceptual
 // conversation, without changing the original unresolved objective.
 let source_choice=super::meaning_context::frontier_choice_certificate(s,&body,option)?;
 if replay::attempt(s,&body,option,grant,c)?{return Ok(true);}
 s.answers=json!({"status":"source-concept-sense-clarified","actualSelectedOriginalSense":option,"actualOwnerSelectedOriginalSenseContext":source_choice,"originalScopeMeaningStillUnresolved":true,"originalObjectiveReexecuted":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 let form=body["actualOriginalSourceForm"].as_str().unwrap_or("");let definition=option["actualDisplayDefinition"].as_str().or_else(||option["definition"].as_str()).unwrap_or("");let lang=body["actualPromptLanguage"].as_str().unwrap_or("en");let text=match lang{"fr"=>format!("Compris : « {form} » signifie ici {definition}. Je garde ce sens dans le contexte original."),"de"=>format!("Verstanden: „{form}“ bedeutet hier {definition}. Ich behalte diese Bedeutung im ursprünglichen Kontext."),"ja"=>format!("わかりました。「{form}」はここでは {definition} という意味ですね。元の文脈にこの意味を保持します。"),_=>format!("Understood: by ‘{form}’, you meant {definition}. I’ve retained that meaning for the original context.")};s.responses.push(json!({"text":text,"basis":"explicit-owner-source-local-concept-selection"}));s.phase="done".into();s.blocker=Value::Null;Ok(true)
}
