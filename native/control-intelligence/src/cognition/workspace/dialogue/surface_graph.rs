//! Realize the actual shared semantic frame, not a stringified atom list.
//! Event records reconstruct every source role and tense from independent
//! native facts, then use a general grammar search and exact source replay.
use super::*;
fn display(s:&Interaction,v:&Value,subject:bool)->Option<String>{
 let name=v.as_str()?;if name=="you"&&!subject{return Some("me".into());}Some(addressed(s,name))
}
fn render_frame(s:&Interaction,frame:Value,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if s.language!="en"{return Ok(None);}let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let model=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 control_language_structure::compositional_surface::realize(model,&frame,memory/2,cancel)
}
fn subject_features(s:&Interaction,v:&Value)->(Value,Value){
 let Some(name)=v.as_str()else{return (Value::Null,Value::Null);};match name{"i"=>return (json!("2"),Value::Null),"you"=>return(json!("1"),json!("Sing")),"we"=>return(json!("1"),json!("Plur")),"they"=>return(json!("3"),json!("Plur")),_=>{}}
 let plural=s.knowledge.beliefs.iter().flatten().any(|b|b.atom.predicate=="grammatical_number"&&!b.atom.negative&&b.atom.arguments==vec![v.clone(),json!("plural")]&&!b.epistemic.conditional()&&b.valid.contains(s.time));
 (json!("3"),if plural{json!("Plur")}else{Value::Null})
}
/// Generate a complete finite scoped predicate only when the acquired
/// target grammar can represent every role and tense/operator. Otherwise
/// retain exact source attribution separately from generated grammar.
pub(super) fn realize_source_scoped(s:&Interaction,a:&Atom,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if a.predicate!="source_scoped_predication"||a.validate(true).is_err(){return Ok(None);}
 let [predicate,frame]=a.arguments.as_slice()else{return Ok(None);};let scope=&frame["scope"];
 if s.language=="en"&&predicate["language"]=="en"&&["auxiliaryOperators","mandatorySourceModifiers","mandatoryEmbeddedClauseScopes","particleOperators","aspectAlternatives"].iter().all(|k|scope[*k].as_array().is_some_and(|v|v.is_empty())){
  let tense=scope["tenseAlternatives"].as_array().and_then(|v|if v.len()==1{v.first().and_then(Value::as_str)}else{None});
  if let Some(tense)=tense.filter(|v|matches!(*v,"Past"|"Pres")){
   let mut roles=vec![];let mut subj=None;let mut complete=true;
   for row in frame["roles"].as_array().into_iter().flatten(){
    let Some(role)=row["role"].as_str()else{complete=false;break;};let operand=&row["operand"];let Some(original)=operand["display"].as_str().filter(|v|!v.is_empty())else{complete=false;break;};
    let (name,case)=if let Some((kind,encoded))=role.split_once(':'){
      let Ok(cases)=serde_json::from_str::<Vec<Value>>(encoded)else{complete=false;break;};
      let actual=if cases.is_empty(){None}else if cases.len()==1{cases[0]["alternatives"].as_array().and_then(|v|if v.len()==1{v.first().and_then(Value::as_str).map(str::to_owned)}else{None})}else{None};
      if !cases.is_empty()&&actual.is_none(){complete=false;break;}
      let native=match kind{"temporal"=>"temporal".to_owned(),"location"=>"location".to_owned(),"oblique"=>{let Some(v)=actual.as_ref()else{complete=false;break;};format!("oblique:{v}")},_=>{complete=false;break;}};
      (native,actual)
    }else{(role.to_owned(),None)};
    let term=&operand["term"];let label=if operand["mode"]=="source-resolved-entity"{term.as_str().and_then(|_|display(s,term,role=="subject")).unwrap_or_else(||original.to_owned())}else{original.to_owned()};
    if role=="subject"{subj=Some((term.clone(),label.clone(),operand["grammaticalNumber"].clone()));}
    roles.push(json!({"role":name,"value":term,"display":label,"case":case,"actualSourceOperand":operand}));
   }
   if complete&&frame["roles"].as_array().is_some_and(|v|v.len()==roles.len()){
    if let Some((term,label,number))=subj{let(mut person,mut subject_number)=subject_features(s,&term);if number.is_string(){subject_number=number;}match label.to_ascii_lowercase().as_str(){"i"=>{person=json!("1");subject_number=json!("Sing")},"you"=>{person=json!("2");subject_number=json!("Plur")},"we"=>{person=json!("1");subject_number=json!("Plur")},_=>{}}
     let candidate=json!({"predicate":predicate["lemma"],"roles":roles,"negative":a.negative,"tense":tense,"subjectPerson":person,"subjectNumber":subject_number,"speechAct":"assert","semanticAtom":a,"sourceSemanticRolesExact":true});
     if let Some(mut surface)=render_frame(s,candidate,grant,c)?{surface["state"]=json!("realized");surface["meaning"]=json!({"act":"assert","atoms":[a]});surface["realizer"]=json!("native-source-scoped-predication-grammar-replay");surface["actualCompleteOriginalSourceScopePreserved"]=json!(true);return Ok(Some(surface));}
    }
   }
  }
 }
 // Do not surface structured procedural terms or fabricate a translation.
 // The owned original source display remains an exact attributed witness,
 // never a claim of independent target-language grammar generation.
 let Some(text)=frame["actualOriginalSourceClauseDisplay"].as_str().filter(|v|!v.trim().is_empty())else{return Ok(None);};
 let Some(fact)=s.knowledge.bases.iter().find(|f|f.atom==*a&&!f.epistemic.conditional()&&f.valid.contains(s.time)&&f.sources.first().is_some_and(|source|registered_utterance(source)&&owner_statement_id(source,a).ok().as_deref()==Some(f.id.as_str())))else{return Ok(None);};
 let attribution=match s.language.as_str(){"fr"=>format!("Vous aviez indiqué : « {text} »"),"de"=>format!("Du hattest angegeben: „{text}“"),"ja"=>format!("以前の記述では「{text}」と述べられていました。"),_=>format!("Your original statement was: “{text}”")};
 Ok(Some(json!({"text":attribution,"meaning":{"act":"assert","atoms":[a]},"actualSourceAttributedSurfaceNotGeneratedGrammar":true,"actualOriginalOwnerStatementFactId":fact.id,"actualOriginalSourceRoots":fact.sources,"actualOriginalSourceLanguage":predicate["language"],"actualCompleteOriginalSourceScopePreserved":true,"targetLanguageTranslationEstablished":false})))
}
/// Direct relational clauses have exact subject/object roles in the shared
/// native representation. Unlabelled third arguments are not guessed.
pub(super) fn realize_atom(s:&Interaction,atom:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if atom.predicate=="source_scoped_predication"{return Ok(realize_source_scoped(s,atom,grant,cancel)?.filter(|v|v["actualSourceAttributedSurfaceNotGeneratedGrammar"]!=true));}
 if atom.validate(true).is_err()||!(1..=2).contains(&atom.arguments.len())||atom.predicate.starts_with("event_"){return Ok(None);}
 let owner=if atom.predicate.starts_with("owner-lexeme:"){source_lexeme_context::surface_label(s,&atom.predicate)}else{None};if atom.predicate.contains(':')&&owner.is_none(){return Ok(None);}
 let predicate=owner.as_ref().and_then(|v|v["lexicalLabel"].as_str()).unwrap_or(&atom.predicate);
 let subject=&atom.arguments[0];let Some(ds)=display(s,subject,true)else{return Ok(None);};let(mut person,mut number)=subject_features(s,subject);
 // Existing display perspective may switch owner/assistant; agreement is
 // evaluated from the actual output subject rather than internal pronoun.
 match ds.to_lowercase().as_str(){"i"=>{person=json!("1");number=json!("Sing")},"you"=>{person=json!("2");number=json!("Plur")},"we"=>{person=json!("1");number=json!("Plur")},_=>{}}
 let mut roles=vec![json!({"role":"subject","value":subject,"display":ds})];
 if let Some(obj)=atom.arguments.get(1){let Some(d)=display(s,obj,false)else{return Ok(None);};roles.push(json!({"role":if atom.predicate=="be"{"complement"}else{"object"},"value":obj,"display":d}));}
 let frame=json!({"predicate":predicate,"ownerLexicalSource":owner,"roles":roles,"negative":atom.negative,"tense":"present","subjectPerson":person,"subjectNumber":number,"speechAct":"assert","semanticAtom":atom,"sourceSemanticRolesExact":true});
 let result=render_frame(s,frame,grant,cancel)?;Ok(result.map(|mut row|{row["state"]=json!("realized");row["meaning"]=json!({"act":"assert","atoms":[atom]});row["realizer"]=json!("native-source-compositional-frame-replay");row}))
}
/// A shared multilingual proposition realizer. Canonical and foreign
/// predicates remain distinct until actual independently qualified source
/// role equivalence supplies the target atom, including polarity and slots.
pub(super) fn realize_multilingual(s:&Interaction,a:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if a.predicate=="source_scoped_predication"{return Ok(realize_source_scoped(s,a,grant,cancel)?.filter(|v|v["actualSourceAttributedSurfaceNotGeneratedGrammar"]!=true));}
 let language=s.language.as_str();if !matches!(language,"fr"|"de"|"ja")||a.validate(true).is_err(){return Ok(None);}
 if a.predicate=="be"{if let Some(realized)=class_surface::realize(s,a,grant,cancel)?{return Ok(Some(realized));}if let Some((target,mapping))=class_surface::qualified_local_projection(s,a){if let Some(mut realized)=class_surface::realize(s,&target,grant,cancel)?{realized["meaning"]=json!({"act":"assert","atoms":[a]});realized["actualOriginalCanonicalReplyAtom"]=json!(a);realized["actualQualifiedCurrentClassCorrectionSurface"]=mapping;return Ok(Some(realized));}}}
 let mut mapped=vec![];let prefix=format!("{language}:");
 if a.predicate.starts_with(&prefix){mapped.push((a.clone(),Value::Null));}
 else{
  let mut proposals=role_equivalence_learning::correction_candidates(s,a,cancel).into_iter().filter_map(|r|{let atom=decode::<Atom>(&r["atom"],"source-equivalent target proposition").ok()?;if !atom.predicate.starts_with(&prefix)||atom.negative!=a.negative||atom.arguments.len()!=a.arguments.len(){return None;}Some((atom,r))}).collect::<Vec<_>>();
  proposals.sort_by_key(|(a,_)|a.key());proposals.dedup_by(|a,b|a.0==b.0);if proposals.len()==1{mapped.extend(proposals);}else if proposals.is_empty(){
   // A previous owner correction can establish an exact local bilingual
   // tuple without qualifying global predicate transfer. Only re-realize
   // that same canonical participant tuple; no fresh role or name guessed.
   let mut local=BTreeMap::<String,(Atom,Vec<Value>)>::new();for receipt in source_revision_discourse::applicable_role_corrections(s){if receipt["historicalConditionalOnly"]==true{continue;}let Ok(canonical)=decode::<Atom>(&receipt["targetAtom"],"corrected canonical surface")else{continue;};let Ok(mut foreign)=decode::<Atom>(&receipt["foreignAtom"],"corrected original foreign surface")else{continue;};if canonical.predicate!=a.predicate||canonical.arguments!=a.arguments||!foreign.predicate.starts_with(&prefix)||foreign.arguments.len()!=a.arguments.len()||foreign.negative!=canonical.negative{continue;}foreign.negative=a.negative;let entry=local.entry(foreign.key()).or_insert_with(||(foreign,vec![]));entry.1.push(receipt);}
   if local.len()==1{let (foreign,witnesses)=local.into_values().next().unwrap();mapped.push((foreign,json!({"actualLocalOwnerCorrectionWitnesses":witnesses,"exactCanonicalParticipantTuple":true,"globalRoleEquivalenceNotClaimed":true,"localSourceScopeOnly":true})));}
  }
 }
 let Some((target,mapping))=mapped.into_iter().next()else{return Ok(None);};
 let result=if language=="ja"{japanese_roles::render_original_atom(s,&target,grant,cancel)?}else{foreign_roles::render_reply_atom(s,&target,grant,cancel)?};
 Ok(result.map(|mut r|{r["originalCanonicalAtom"]=json!(a);r["realizedTargetAtom"]=json!(target);if mapping["localSourceScopeOnly"]==true{r["ownerQualifiedLocalSourceRoleMapping"]=mapping;}else{r["independentlyQualifiedSourceRoleMapping"]=mapping;}r["originalSemanticScopePreserved"]=json!(true);r}))
}
/// Coherent target-language proof clauses ordered by original witness
/// dependency, while leaving bindings and inference strength untouched.
pub(super) fn multilingual_answer(s:&Interaction,claims:&[Value],grant:&Value,cancel:&AtomicBool)->Result<Option<(String,Value)>,String>{
 if !matches!(s.language.as_str(),"fr"|"de"|"ja")||claims.is_empty()||claims.len()>12{return Ok(None);}
 let mut result=vec![];let mut seen=BTreeSet::new();
 for c in claims{let Ok(a)=decode::<Atom>(&c["atom"],"native multilingual answer claim")else{return Ok(None);};if !seen.insert(a.key()){continue;}
  let Some(replay)=realize_multilingual(s,&a,grant,cancel)?else{return Ok(None);};result.push(json!({"atom":a,"originalClaim":c,"surface":replay}));
 }
 if result.is_empty(){return Ok(None);}let text=result.iter().filter_map(|r|r["surface"]["text"].as_str()).collect::<Vec<_>>().join(if s.language=="ja"{""}else{" "});
 Ok(Some((text,json!({"actualTargetLanguageClauses":result,"allOriginalPropositionsReplayed":true,"logicalScopeUnchanged":true,"newCausalRelationInferred":false}))))
}
pub(super) fn realize_event(s:&Interaction,event:&str,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if s.language!="en"||!event.starts_with("event:"){return Ok(None);}
 let mut predicate=None;let mut roles=BTreeMap::<String,Value>::new();let mut tense=None;let mut witnesses=vec![];let mut roots=BTreeSet::new();
 for b in s.knowledge.beliefs.iter().flatten().filter(|b|!b.epistemic.conditional()&&b.valid.contains(s.time)&&b.atom.arguments.first().and_then(Value::as_str)==Some(event)&&!b.atom.negative){
  match b.atom.predicate.as_str(){
   "event_relation"=>{let v=b.atom.arguments.get(1).and_then(Value::as_str).unwrap_or("");if predicate.as_deref().is_some_and(|p|p!=v){return Ok(None);}predicate=Some(v.to_owned());},
   "event_argument"=>{let(Some(k),Some(v))=(b.atom.arguments.get(1).and_then(Value::as_str),b.atom.arguments.get(2))else{continue;};if roles.insert(k.to_owned(),v.clone()).is_some_and(|old|old!=*v){return Ok(None);}},
   "event_grammatical_tense"=>{let Some(v)=b.atom.arguments.get(1).and_then(Value::as_str)else{continue;};if tense.as_deref().is_some_and(|p|p!=v){return Ok(None);}tense=Some(v.to_owned());},
   _=>continue
  }
  witnesses.push(json!({"belief":b.id,"atom":b.atom,"sources":b.sources}));roots.extend(b.sources.iter().cloned());
 }
 let Some(predicate)=predicate else{return Ok(None);};let Some(subj)=roles.get("subject")else{return Ok(None);};let(person,number)=subject_features(s,subj);let mut frame_roles=vec![];
 // Existing explicit location projection duplicate has same value as
 // oblique source case role. Preserve its exact original case rather than
 // adding a second unverified modifier.
 let oblique_values=roles.iter().filter(|(k,_)|k.starts_with("oblique:")).map(|(_,v)|v.clone()).collect::<Vec<_>>();
 for(k,v)in roles{if k=="location"&&oblique_values.contains(&v){continue;}let Some(label)=display(s,&v,k=="subject")else{return Ok(None);};frame_roles.push(json!({"role":k,"value":v,"display":label}));}
 let Some(tense)=tense else{return Ok(None);};
 let frame=json!({"predicate":predicate,"roles":frame_roles,"negative":false,"tense":tense,"subjectPerson":person,"subjectNumber":number,"speechAct":"assert","originalEventIdentity":event,"actualSourceRoleWitnesses":witnesses,"sourceRoots":roots,"sourceEventNotNewObservation":true});
 render_frame(s,frame,grant,cancel)
}
fn complete_claim_scope(realization:&Value,claims:&[Value])->bool{
 let available=claims.iter().filter_map(|r|decode::<Atom>(&r["atom"],"source event answer scope").ok()).map(|a|a.key()).collect::<BTreeSet<_>>();
 realization["originalSemanticFrame"]["actualSourceRoleWitnesses"].as_array().into_iter().flatten().filter_map(|r|decode::<Atom>(&r["atom"],"source frame witness").ok()).all(|a|available.contains(&a.key()))
}
/// Contextual nominal references are admitted only when actual class
/// evidence identifies exactly one of the source participants. No gender,
/// personhood or new identity is inferred to make prose smoother.
fn contextual_reference(s:&Interaction,prior:&Value,next:&Value,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let left=&prior["originalSemanticFrame"];let right=&next["originalSemanticFrame"];let Some(a)=left["roles"].as_array().into_iter().flatten().find(|r|r["role"]=="subject")else{return Ok(None);};let Some(b)=right["roles"].as_array().into_iter().flatten().find(|r|r["role"]=="subject")else{return Ok(None);};
 if a["value"]!=b["value"]{return Ok(None);}let Some(entity)=a["value"].as_str().filter(|v|!matches!(*v,"i"|"me"|"you"|"we"|"us"|"they"))else{return Ok(None);};
 let participants=left["roles"].as_array().into_iter().flatten().chain(right["roles"].as_array().into_iter().flatten()).filter_map(|r|r["value"].as_str()).collect::<BTreeSet<_>>();
 let mut candidates=vec![];
 for fact in s.knowledge.beliefs.iter().flatten().filter(|v|!v.epistemic.conditional()&&!v.atom.negative&&v.valid.contains(s.time)&&v.atom.predicate=="be"&&v.atom.arguments.first().and_then(Value::as_str)==Some(entity)){
  let Some(class)=fact.atom.arguments.get(1).and_then(Value::as_str)else{continue;};let Some(class_label)=class.strip_prefix("a ").or_else(||class.strip_prefix("an "))else{continue;};if class_label.is_empty()||class_label.split_whitespace().count()>4{continue;}
  let mut owners=BTreeSet::new();for name in &participants{let a=Atom{predicate:"be".into(),arguments:vec![json!(name),json!(class)],negative:false};if s.knowledge.query(&a,s.time)?.get("status").and_then(Value::as_str)==Some("supported"){owners.insert(*name);}}
  if owners.len()!=1||!owners.contains(entity){continue;}candidates.push(json!({"display":format!("the {class_label}"),"canonicalEntity":entity,"sourceClassWitness":{"atom":fact.atom,"belief":fact.id,"sources":fact.sources},"allCurrentSourceParticipants":participants,"uniqueWithinActualDiscoursePair":true,"referenceMeaningRevalidated":true}));
 }
 candidates.sort_by_key(|r|(r["display"].as_str().map(str::len).unwrap_or(usize::MAX),r["display"].to_string()));candidates.dedup_by(|a,b|a["display"]==b["display"]);
 let Some(reference)=candidates.first()else{return Ok(None);};let mut frame=right.clone();if let Some(role)=frame["roles"].as_array_mut().and_then(|v|v.iter_mut().find(|r|r["role"]=="subject")){role["display"]=reference["display"].clone();role["sourceContextReference"]=reference.clone();}
 frame["originalReferenceContinuity"]=reference.clone();if let Some(mut realized)=render_frame(s,frame,grant,cancel)?{realized["originalReferenceContinuity"]=reference.clone();return Ok(Some(realized));}Ok(None)
}
/// Group source proof propositions that actually describe one event before
/// realizing a multi-sentence answer; never say internal role triples as
/// though they were distinct events. Return exact covered original atoms.
pub(super) fn grouped_claims(s:&Interaction,claims:&[Value],grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let mut out=vec![];let mut seen=BTreeSet::new();let mut grouped=BTreeMap::<String,Vec<Value>>::new();let mut relations=vec![];
 for c in claims{let Ok(a)=decode::<Atom>(&c["atom"],"source surface claim")else{out.push(c.clone());continue;};if matches!(a.predicate.as_str(),"event_relation"|"event_argument"|"event_grammatical_tense"|"event_source_statement"){if let Some(event)=a.arguments.first().and_then(Value::as_str){grouped.entry(event.into()).or_default().push(c.clone());continue;}}
  if !a.negative&&matches!(a.predicate.as_str(),"event_before"|"event_reported_cause"|"event_overlap"|"event_temporal_association"|"event_reported_contrast"){relations.push((a,c.clone()));continue;}
  if seen.insert(a.key()){out.push(c.clone());}
 }
 let mut realized=BTreeMap::new();for(event,rows)in grouped{if let Some(r)=realize_event(s,&event,grant,cancel)?{if complete_claim_scope(&r,&rows){realized.insert(event,(rows,r));}else{out.extend(rows);}}else{out.extend(rows);}}
 let mut consumed=BTreeSet::new();let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let model=if s.language=="en"{control_language_structure::embedded::model(memory).ok()}else{None};
 for(a,claim)in relations{let [left,right]=a.arguments.as_slice()else{out.push(claim);continue;};let(Some(l),Some(r))=(left.as_str(),right.as_str())else{out.push(claim);continue;};
  let supported=s.knowledge.query(&a,s.time).ok().is_some_and(|v|v["status"]=="supported");
  if supported&&!consumed.contains(l)&&!consumed.contains(r){
   if let(Some(model),Some((lc,lr)),Some((rc,rr)))=(model,realized.get(l),realized.get(r)){
    let source=json!({"relation":a.predicate,"actualSourceWitness":claim,"sourceAtom":a,"sourceReportedCauseNotIdentified":a.predicate=="event_reported_cause"});
    let reference_realization=contextual_reference(s,lr,rr,grant,cancel)?;let chosen=reference_realization.as_ref().unwrap_or(rr);
    let composed=control_language_structure::compositional_surface::compose_pair(model,lr,chosen,&source,memory/2,cancel)?;let composed=if composed.is_none()&&reference_realization.is_some(){control_language_structure::compositional_surface::compose_pair(model,lr,rr,&source,memory/2,cancel)?}else{composed};
    if let Some(row)=composed{
     let text=row["text"].as_str().unwrap_or("");let text=if a.predicate=="event_reported_cause"{format!("The source reports: {text}")}else{text.to_owned()};
     out.push(json!({"text":text,"sourceEventIdentity":[l,r],"originalClaimsCovered":lc.iter().chain(rc).cloned().chain(std::iter::once(claim)).collect::<Vec<_>>(),"nativeEventFrameRealization":row,"allOriginalClaimsPreserved":true}));consumed.insert(l.to_owned());consumed.insert(r.to_owned());continue;
    }
   }
  }
  out.push(claim);
 }
 for(event,(rows,r))in realized{if !consumed.contains(&event){out.push(json!({"text":r["text"],"sourceEventIdentity":event,"originalClaimsCovered":rows,"nativeEventFrameRealization":r,"allOriginalClaimsPreserved":true}));}}
 Ok(out)
}

/// Coherent direct answer generation for actual joined propositions, using
/// general frame composition for shapes not covered by the older acquired
/// binary conjunction profile. Exact source relation witnesses are required.
pub(super) fn compose_joined(s:&Interaction,claims:&[Value],grant:&Value,cancel:&AtomicBool)->Result<Option<(String,Value)>,String>{
 if s.language!="en"||claims.len()<2||claims.len()>12{return Ok(None);}let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let model=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let mut consumed=BTreeSet::new();let mut sections=vec![];let mut proof=vec![];let mut attempted=0;
 for i in 0..claims.len(){if consumed.contains(&i){continue;}let Some(a)=claims.get(i).and_then(|r|decode::<Atom>(&r["atom"],"direct source clause").ok())else{continue;};
  for j in i+1..claims.len(){if attempted>=3||consumed.contains(&j){continue;}let Some(b)=claims.get(j).and_then(|r|decode::<Atom>(&r["atom"],"direct source clause").ok())else{continue;};
   if a.opposite()==b||a.arguments.iter().all(|v|!b.arguments.contains(v)){continue;}attempted+=1;
   let(Some(left),Some(right))=(realize_atom(s,&a,grant,cancel)?,realize_atom(s,&b,grant,cancel)?)else{continue;};
   let relation=json!({"relation":"source_coordinated_conjunction","actualSourceWitness":{"first":claims[i],"second":claims[j],"joinedSolutionScopePreserved":true},"causalRelationImplied":false});
   let reference=contextual_reference(s,&left,&right,grant,cancel)?;let chosen=reference.as_ref().unwrap_or(&right);let mut composed=control_language_structure::compositional_surface::compose_pair(model,&left,chosen,&relation,memory/2,cancel)?;if composed.is_none()&&reference.is_some(){composed=control_language_structure::compositional_surface::compose_pair(model,&left,&right,&relation,memory/2,cancel)?;}
   if let Some(row)=composed{if let Some(text)=row["text"].as_str(){sections.push((i,text.to_owned()));proof.push(row);consumed.insert(i);consumed.insert(j);break;}}
  }
 }
 if proof.is_empty(){return Ok(None);}for (i,c) in claims.iter().enumerate(){if !consumed.contains(&i){let Some(text)=c["text"].as_str()else{return Ok(None);};sections.push((i,text.to_owned()));}}
 sections.sort_by_key(|r|r.0);Ok(Some((sections.into_iter().map(|(_,v)|v).collect::<Vec<_>>().join(" "),json!({"actualGeneralFrameCompositions":proof,"originalClaimsCoveredByComposition":consumed,"originalClaimsRetained":true,"sourceScopePreserved":true}))))
}

/// Compose independent answer clauses at the surface only, using the
/// two complete original proofs and native grammar replay. They remain
/// independent queries; no binding join or causal implication is added.
pub(super) fn coordinate_independent(s:&Interaction,left:&Value,right:&Value,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let(Ok(a),Ok(b))=(decode::<Atom>(&left["claim"]["atom"],"independent left claim"),decode::<Atom>(&right["claim"]["atom"],"independent right claim"))else{return Ok(None);};
 if a.opposite()==b||a.arguments.first()!=b.arguments.first()||a.arguments.is_empty()||left["claim"]["exactNativeWitnesses"].as_array().is_none_or(Vec::is_empty)||right["claim"]["exactNativeWitnesses"].as_array().is_none_or(Vec::is_empty){return Ok(None);}
 let l=&left["nativeRealization"];let r=&right["nativeRealization"];if l["originalSemanticFrame"].is_null()||r["originalSemanticFrame"].is_null(){return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let model=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let relation=json!({"relation":"source_coordinated_conjunction","actualSourceWitness":{"left":left["claim"],"right":right["claim"],"surfaceCoordinationOnly":true,"independentAnswerVariableScopesPreserved":true},"causalRelationImplied":false});
 let Some(surface)=control_language_structure::compositional_surface::compose_pair(model,l,r,&relation,memory/2,cancel)?else{return Ok(None);};
 let Some(text)=surface["text"].as_str()else{return Ok(None);};let Some(before)=l["text"].as_str()else{return Ok(None);};
 if !text.starts_with(before.trim_end_matches('.')){return Ok(None);}Ok(Some(surface))
}

/// Realize a simple read-only meaning as a natural question for an owner's
/// ambiguity choice. The original source interrogative supplies the display
/// role; every generated role and polarity is independently replayed.
pub(super) fn realize_read_only_query(s:&Interaction,a:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if !matches!(s.language.as_str(),"auto"|"en")||a.validate(false).is_err()||!(1..=2).contains(&a.arguments.len())||a.predicate.starts_with("event_")||a.predicate.contains(':'){return Ok(None);}
 let vars=a.arguments.iter().flat_map(semantic::variables).collect::<BTreeSet<_>>();if vars.len()>1||a.arguments.iter().filter(|v|!semantic::variables(v).is_empty()).count()>1{return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let model=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let wh=if vars.is_empty(){None}else{let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let forms=graph["tokens"].as_array().into_iter().flatten().filter(|n|n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int"))&&matches!(n["partOfSpeech"].as_str(),Some("PRON"|"ADV"))).filter_map(|n|n["surface"].as_str()).collect::<Vec<_>>();if forms.len()!=1{return Ok(None);}Some(forms[0].to_owned())};
 let mut roles=vec![];for(i,v)in a.arguments.iter().enumerate(){let label=if semantic::variables(v).is_empty(){let Some(text)=display(s,v,i==0)else{return Ok(None);};text}else{let Some(label)=wh.clone()else{return Ok(None);};label};
 roles.push(json!({"role":if i==0{"subject"}else if a.predicate=="be"{"complement"}else{"object"},"value":v,"display":label}));}
 let(mut person,mut number)=subject_features(s,&a.arguments[0]);match roles[0]["display"].as_str().unwrap_or("").to_lowercase().as_str(){"i"=>{person=json!("1");number=json!("Sing")},"you"=>{person=json!("2");number=json!("Plur")},"we"=>{person=json!("1");number=json!("Plur")},_=>{}}
 let frame=json!({"predicate":a.predicate,"roles":roles,"negative":a.negative,"tense":"present","subjectPerson":person,"subjectNumber":number,"speechAct":"query","semanticAtom":a,"originalMeaningNotSelected":true});
 control_language_structure::compositional_surface::realize(model,&frame,memory/2,cancel)
}

/// Shared proof-discourse pair projection; a logical explanation is an
/// independently verified rule dependency, never a reported physical cause.
pub(super) fn compose_proof_pair(s:&Interaction,left:&Value,right:&Value,explanation:bool,witness:&Value,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if s.language!="en"||!witness.is_object(){return Ok(None);}let mem=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let model=match control_language_structure::embedded::model(mem){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let relation=json!({"relation":if explanation{"source_logical_rule_explanation"}else{"source_coordinated_conjunction"},"actualSourceWitness":witness,"logicalRuleNotPhysicalCausalIdentification":true});
 let reference=if explanation{None}else{contextual_reference(s,left,right,grant,c)?};let result=control_language_structure::compositional_surface::compose_pair(model,left,reference.as_ref().unwrap_or(right),&relation,mem/2,c)?;
 if result.is_none()&&reference.is_some(){return control_language_structure::compositional_surface::compose_pair(model,left,right,&relation,mem/2,c);}Ok(result)
}
