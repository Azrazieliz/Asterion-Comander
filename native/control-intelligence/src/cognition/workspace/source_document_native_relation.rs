//! Open lexical source-relation acquisition from the existing independently
//! acquired structural lattice. Unlike a finite predicate vocabulary, this
//! admits an unfamiliar original source verb if exact direct nominal roles,
//! local polarity and full original span coverage agree. No modal, indirect,
//! conditional or embedded scope is silently flattened into a fact.
use super::*;
fn span(v:&Value,text:&str)->Option<(usize,usize)>{let a=v["byteSpan"][0].as_u64()?as usize;let b=v["byteSpan"][1].as_u64()?as usize;(a<b&&text.get(a..b)==v["surface"].as_str()).then_some((a,b))}
fn normalized(raw:&str)->String{raw.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
#[derive(Clone)]struct Candidate{atom:Atom,witness:Value,identity:Value}
fn candidate(model:&control_language_structure::StructureModel,text:&str,graph:&Value)->Option<Candidate>{
 if graph["questionPunctuation"]==true{return None;}let tokens=graph["tokens"].as_array()?;let mut nodes=BTreeMap::<u64,&Value>::new();for t in tokens{let id=t["id"].as_u64()?;span(t,text)?;if nodes.insert(id,t).is_some(){return None;}}
 let roots=graph["frames"].as_array()?.iter().filter(|f|f["parent"].as_u64()==Some(0)||f["parentRelation"]=="root").collect::<Vec<_>>();let [root]=roots.as_slice()else{return None;};let head=root["head"].as_u64()?;let predicate=nodes.get(&head)?;
 if predicate["partOfSpeech"]!="VERB"||root["directiveMorphology"]==true||root["questionPunctuation"]==true{return None;}
 let pspan=span(predicate,text)?;
 // Embedded predicates, coordination or independent modal/temporal
 // modifiers must use the richer operator/event path, never this adapter.
 if graph["frames"].as_array()?.iter().any(|f|f["head"].as_u64()!=Some(head)&&f["head"].as_u64().and_then(|i|nodes.get(&i)).is_some_and(|t|matches!(t["partOfSpeech"].as_str(),Some("VERB"|"AUX")))){return None;}
 let mut covered=BTreeSet::from([head]);let mut roles=Vec::new();
 for name in ["nsubj","obj"]{
    let found=root["arguments"].as_array()?.iter().filter(|r|r["relation"]==name).collect::<Vec<_>>();
    let [role]=found.as_slice()else{return None;};let rid=role["head"].as_u64()?;let noun=nodes.get(&rid)?;
    if !matches!(noun["partOfSpeech"].as_str(),Some("NOUN"|"PROPN")){return None;}
    let ids=role["tokens"].as_array()?.iter().map(Value::as_u64).collect::<Option<BTreeSet<_>>>()?;
    if !ids.contains(&rid)||ids.is_empty()||!ids.is_disjoint(&covered){return None;}
    let mut spans=Vec::new();
    for i in &ids{let t=nodes.get(i)?;
      if matches!(t["partOfSpeech"].as_str(),Some("VERB"|"AUX"|"PRON"|"SCONJ"|"CCONJ"))||t["tag"].as_str().is_some_and(|tag|tag.contains("Polarity=Neg")||tag.contains("PronType=Neg")||tag.contains("PronType=Int")||tag.contains("PronType=Tot")){return None;}
      spans.push(span(t,text)?);
    }
    spans.sort_unstable();if spans.windows(2).any(|p|text.get(p[0].1..p[1].0).is_none_or(|v|!v.chars().all(char::is_whitespace))){return None;}
    let a=spans.first()?.0;let b=spans.last()?.1;let raw=text.get(a..b)?;let numeric=ids.iter().filter_map(|i|nodes.get(i)).filter(|t|t["partOfSpeech"]=="NUM").filter_map(|t|{let (a,b)=span(t,text)?;let raw=text.get(a..b)?;let v=raw.replace('−',"-").parse::<f64>().ok()?;v.is_finite().then(||json!({"actualOriginalNumericTokenSpan":[a,b],"actualOriginalNumericToken":raw,"conditionalNumericLiteralValue":v,"unitOrOperatorNotInferred":true}))}).collect::<Vec<_>>();roles.push(json!({"actualOriginalDependencyRole":name,"actualOriginalNominalRoleSpan":[a,b],"actualOriginalRoleText":raw,"actualOriginalRoleTokenSpans":spans,"actualOriginalRoleNumericLiterals":numeric,"actualOriginalRoleTokenIds":ids,"actualRoleHeadSourceToken":noun,"sourceEntityIdentityNotAsserted":true}));covered.extend(ids);
 }
 let mut negative=false;let mut operator_spans=Vec::new();let mut auxiliary=Vec::new();
 for (&id,t) in &nodes{if covered.contains(&id){continue;}
    let raw=t["surface"].as_str()?;let related=t["head"].as_u64()==Some(head)||t["head"].as_u64().and_then(|h|nodes.get(&h)).is_some_and(|p|p["head"].as_u64()==Some(head)&&p["relation"]=="aux");
    if t["partOfSpeech"]=="PUNCT"&&matches!(raw,"."|"!"){continue;}
    if related&&t["tag"].as_str().is_some_and(|tag|tag.contains("Polarity=Neg"))&&matches!(t["relation"].as_str(),Some("advmod"|"neg")){if negative{return None;}negative=true;operator_spans.push(json!({"actualOriginalLocalNegativeOperatorSpan":span(t,text)?,"actualOriginalToken":t}));continue;}
    if related&&t["relation"]=="aux"&&t["partOfSpeech"]=="AUX"{let mut forms=model.semantic.as_ref().map(|m|m.lemmas(raw)).unwrap_or_default();forms.push(raw.to_lowercase());if forms.iter().any(|v|v=="do"){auxiliary.push(t.clone());continue;}}
    return None;
 }
 if !auxiliary.is_empty()&&(!negative||auxiliary.len()!=1){return None;}
 let surface=predicate["surface"].as_str()?;let mut lemmas=model.semantic.as_ref().map(|m|m.lemmas(surface)).unwrap_or_default();lemmas.retain(|v|!v.trim().is_empty());lemmas.sort();lemmas.dedup();let lemma=if let [single]=lemmas.as_slice(){single.clone()}else if lemmas.is_empty(){normalized(surface)}else{return None;};
 let a=normalized(roles[0]["actualOriginalRoleText"].as_str()?);let b=normalized(roles[1]["actualOriginalRoleText"].as_str()?);if a.is_empty()||b.is_empty(){return None;}
 let atom=Atom{predicate:lemma.clone(),arguments:vec![json!(a),json!(b)],negative};atom.validate(true).ok()?;
 let identity=json!([atom,pspan,roles[0]["actualOriginalNominalRoleSpan"],roles[1]["actualOriginalNominalRoleSpan"],operator_spans]);
 let witness=json!({"actualOriginalPredicateSpan":pspan,"actualOriginalPredicateSurface":surface,"actualNativeSourceLemmaCandidates":lemmas,"actualOriginalSubjectObjectRoles":roles,"actualCompleteOriginalSourceTokenCoverage":true,"actualOriginalLocalPolarityWitnesses":operator_spans,"actualOriginalNegationAuxiliaries":auxiliary,"originalPredicateLexicalConceptNotUniversalSynonym":true,"sourceTruthIndependentlyEstablished":false});
 Some(Candidate{atom,witness,identity})
}
struct Reading{atoms:Vec<Atom>,witness:Value,identity:Value}
fn reading(model:&control_language_structure::StructureModel,text:&str,graph:&Value)->Option<Reading>{
 if let Some(single)=candidate(model,text,graph){return Some(Reading{atoms:vec![single.atom],witness:single.witness,identity:json!([single.identity])});}
 // Separately articulated, source-attested conjunctive relations may be
 // composed without collapsing a complete sentence into one predicate.
 // Embedded conditionals, suppression, alternative choices and implicit
 // shared controllers remain unresolved, not asserted as conjunctions.
 if graph["questionPunctuation"]==true{return None;}
 let scope=control_language_structure::conceptual_roles::structural_scope(model,graph,text,0).ok()?;
 let clauses=scope["clauses"].as_array()?;if clauses.len()<2||scope["unassignedOriginalTokens"].as_array()?.iter().any(|t|t["predictedPartOfSpeech"]!="PUNCT"){return None;}
 let edges=scope["scopeEdges"].as_array()?;if edges.len()+1!=clauses.len(){return None;}
 let mut markers=BTreeSet::<u64>::new();let mut connections=Vec::new();
 for edge in edges{
    if edge["actualPredictedAttachment"]!="conj"||edge["possibleSharedScopeAcrossCoordination"]!=true{return None;}let m=edge["originalOperatorMarkers"].as_array()?;let [mark]=m.as_slice()else{return None;};
    if !mark["originalMarkerModifiers"].as_array()?.is_empty(){return None;}let op=&mark["originalMarker"];let raw=op["originalText"].as_str()?.to_lowercase();
    // Generic grammatical conjunction marker in the actual native source,
    // never a task-specific predicate or object category.
    if !matches!(raw.as_str(),"and"|"et"|"und"){return None;}
    markers.insert(op["tokenId"].as_u64()?);connections.push(edge.clone());
 }
 let tokens=graph["tokens"].as_array()?;let frames=graph["frames"].as_array()?;let mut selected=Vec::<Candidate>::new();let mut covered=markers.clone();
 for clause in clauses{
    if clause["hasIndependentSubject"]!=true{return None;}
    let head=clause["clauseTokenId"].as_u64()?;let owned=clause["ownedSourceTokenIds"].as_array()?.iter().map(Value::as_u64).collect::<Option<BTreeSet<_>>>()?;
    let ids=owned.difference(&markers).copied().collect::<BTreeSet<_>>();if !ids.is_disjoint(&covered){return None;}covered.extend(ids.iter().copied());
    let mut frame=frames.iter().find(|f|f["head"].as_u64()==Some(head))?.clone();frame["parent"]=json!(0);frame["parentRelation"]=json!("root");
    let mut local=Vec::new();for t in tokens.iter().filter(|t|t["id"].as_u64().is_some_and(|id|ids.contains(&id))){let mut t=t.clone();if t["id"].as_u64()==Some(head){t["head"]=json!(0);t["relation"]=json!("root");}local.push(t);}
    let mini=json!({"tokens":local,"frames":[frame],"questionPunctuation":false,"root":head});
    let part=candidate(model,text,&mini)?;if part.atom.negative{return None;}selected.push(part);
 }
 if tokens.iter().any(|t|t["partOfSpeech"]!="PUNCT"&&t["id"].as_u64().is_none_or(|id|!covered.contains(&id))){return None;}
 selected.sort_by_key(|r|r.witness["actualOriginalPredicateSpan"][0].as_u64().unwrap_or(u64::MAX));
 let identities=selected.iter().map(|r|r.identity.clone()).collect::<Vec<_>>();let source_roles=selected.iter().map(|r|r.witness.clone()).collect::<Vec<_>>();let atoms=selected.into_iter().map(|r|r.atom).collect::<Vec<_>>();
 Some(Reading{atoms,witness:json!({"actualOriginalIndependentConjunctiveRoleWitnesses":source_roles,"actualOriginalSourceCoordinationEdges":connections,"actualEachConjunctIndependentlyGrounded":true,"actualCompleteOriginalSourceTokenCoverage":true}),identity:json!(identities)})
}
pub(super) fn acquire(text:&str,source:&str,model:&control_language_structure::StructureModel,graph:&Value,lattice:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if let Some(frame)=acquire_nary(text,source,model,graph,lattice,c)?{return Ok(Some(frame));}
 let Some(first)=reading(model,text,graph)else{return Ok(None);};let mut agreeing=0usize;let mut unresolved=0usize;
 for a in lattice["hypotheses"].as_array().into_iter().flatten(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source lexical relation".into());}match reading(model,text,&a["graph"]){Some(other)if other.identity==first.identity=>agreeing+=1,Some(_)=>return Ok(None),None=>unresolved+=1}}
 if agreeing==0{return Ok(None);}
 Ok(Some(json!({"meaning":{"act":"assert","atoms":first.atoms},"sourceRoleEvidence":{"basis":"open-original-native-predicate-and-complete-nominal-role-agreement/1","actualOriginalRoleWitness":first.witness,"actualNativeStructureRevision":model.revision,"actualNativeStructureLanguage":model.language,"actualOriginalSentenceSha256":asterion_store::persistence::hash(text.as_bytes()),"actualAgreeingStructuralHypotheses":agreeing,"actualUnresolvedStructuralHypotheses":unresolved,"conditionalSourceInterpretationOnly":true},"actualSource":source,"sharedStructuralInterpreter":true,"externalEffectsAuthorized":false,"sourceTruthIndependentlyEstablished":false})))
}

/// Original source event atoms retain the independently acquired native
/// grammatical roles and exact attached marker spans. A source may bind
/// an instrument, destination, origin, recipient or unfamiliar case role
/// without a preinstalled domain verb or a guessed semantic category.
#[derive(Clone)]
struct Nary{atoms:Vec<Atom>,witness:Value,identity:Value}
fn nary_candidate(model:&control_language_structure::StructureModel,text:&str,graph:&Value)->Option<Nary>{
 if graph["questionPunctuation"]==true{return None;}
 let mut nodes=BTreeMap::<u64,&Value>::new();for t in graph["tokens"].as_array()?{let id=t["id"].as_u64()?;span(t,text)?;if nodes.insert(id,t).is_some(){return None;}}
 let roots=graph["frames"].as_array()?.iter().filter(|f|f["parent"].as_u64()==Some(0)||f["parentRelation"]=="root").collect::<Vec<_>>();let [root]=roots.as_slice()else{return None;};
 let head=root["head"].as_u64()?;let predicate=nodes.get(&head)?;
 if predicate["partOfSpeech"]!="VERB"||root["directiveMorphology"]==true||root["questionPunctuation"]==true{return None;}
 // Nested propositions, conditionals, passive/voice ambiguity and
 // cross-clause controllers remain the common structured scope reader's
 // responsibility. This adapter does not invent an event anchor.
 if graph["frames"].as_array()?.iter().any(|f|f["head"].as_u64()!=Some(head)&&f["head"].as_u64().and_then(|i|nodes.get(&i)).is_some_and(|t|matches!(t["partOfSpeech"].as_str(),Some("VERB"|"AUX")))){return None;}
 let pspan=span(predicate,text)?;
 let mut covered=BTreeSet::from([head]);let mut roles=Vec::<Value>::new();
 for r in root["arguments"].as_array()?{
    let dependency=r["relation"].as_str()?;let family=dependency.split(':').next()?;
    if !matches!(family,"nsubj"|"obj"|"iobj"|"obl"){continue;}
    if dependency.contains("pass"){return None;}
    let rid=r["head"].as_u64()?;let noun=nodes.get(&rid)?;
    if !matches!(noun["partOfSpeech"].as_str(),Some("NOUN"|"PROPN")){return None;}
    let ids=r["tokens"].as_array()?.iter().map(Value::as_u64).collect::<Option<BTreeSet<_>>>()?;
    if ids.is_empty()||!ids.contains(&rid)||!ids.is_disjoint(&covered){return None;}
    let mut nominal_spans=vec![];let mut markers=vec![];let mut negation=vec![];let mut marker_text=vec![];
    for t_id in &ids{
      let t=nodes.get(t_id)?;let part=t["partOfSpeech"].as_str()?;let relation=t["relation"].as_str()?;let raw=t["surface"].as_str()?;let (a,b)=span(t,text)?;
      if relation=="case"&&t["head"].as_u64()==Some(rid)&&matches!(part,"ADP"|"PART"){
        markers.push(json!({"actualOriginalCaseMarkerSpan":[a,b],"actualOriginalCaseMarkerText":raw,"actualOriginalCaseMarkerToken":t}));marker_text.push((a,normalized(raw)));continue;
      }
      if t["head"].as_u64()==Some(rid)&&t["tag"].as_str().is_some_and(|g|g.contains("Polarity=Neg")||g.contains("PronType=Neg"))&&matches!(relation,"det"|"advmod"|"neg"){
        negation.push(json!({"actualOriginalRoleLocalNegativeOperatorSpan":[a,b],"actualOriginalRoleLocalNegativeToken":t}));continue;
      }
      if matches!(part,"VERB"|"AUX"|"PRON"|"SCONJ"|"CCONJ")||t["tag"].as_str().is_some_and(|g|g.contains("Polarity=Neg")||g.contains("PronType=Neg")||g.contains("PronType=Int")||g.contains("PronType=Tot"))||matches!(relation,"conj"|"cc"|"mark"|"advcl"|"ccomp"|"xcomp"){return None;}
      nominal_spans.push((a,b));
    }
    if negation.len()>1||nominal_spans.is_empty(){return None;}
    nominal_spans.sort_unstable();marker_text.sort_by_key(|r|r.0);
    if nominal_spans.windows(2).any(|p|text.get(p[0].1..p[1].0).is_none_or(|v|!v.chars().all(char::is_whitespace))){return None;}
    let (a,b)=(nominal_spans.first()?.0,nominal_spans.last()?.1);let raw=text.get(a..b)?;
    if raw.trim().is_empty(){return None;}
    let native=match family{"nsubj"=>"subject".to_owned(),"obj"=>"object".to_owned(),"iobj"=>"indirect_object".to_owned(),_=>{
      let marker=marker_text.iter().map(|(_,m)|m.as_str()).filter(|v|!v.is_empty()).collect::<Vec<_>>().join("_");
      if marker.is_empty(){format!("source_role:{dependency}")}else{format!("source_role:{dependency}:{marker}")}
    }};
    let numeric=ids.iter().filter_map(|i|nodes.get(i)).filter(|t|t["partOfSpeech"]=="NUM").filter_map(|t|{let (a,b)=span(t,text)?;let raw=text.get(a..b)?;let v=raw.replace('−',"-").parse::<f64>().ok()?;v.is_finite().then(||json!({"actualOriginalNumericTokenSpan":[a,b],"actualOriginalNumericToken":raw,"conditionalNumericLiteralValue":v,"unitOrOperatorNotInferred":true}))}).collect::<Vec<_>>();
    roles.push(json!({"actualOriginalDependencyRole":dependency,"actualNativeSourceEventArgumentRole":native,"actualOriginalNominalRoleSpan":[a,b],"actualOriginalRoleText":raw,"actualOriginalRoleTokenSpans":nominal_spans,"actualOriginalRoleNumericLiterals":numeric,"actualOriginalRoleTokenIds":ids,"actualRoleHeadSourceToken":noun,"actualOriginalAttachedCaseMarkerWitnesses":markers,"actualOriginalRoleLocalNegativeOperatorWitnesses":negation,"actualOriginalRoleNegativePolarity":!negation.is_empty(),"sourceEntityIdentityNotAsserted":true,"grammaticalRoleNotIndependentlyInferredPhysicalFunction":true}));covered.extend(ids);
 }
 // Preserve the established two-role reader for a simple binary source
 // claim. This path addresses complete additional or nonbinary roles.
 if roles.len()<2||roles.iter().filter(|r|r["actualNativeSourceEventArgumentRole"]=="subject").count()!=1{return None;}
 let ordinary=roles.len()==2&&roles.iter().any(|r|r["actualNativeSourceEventArgumentRole"]=="object")&&roles.iter().all(|r|r["actualOriginalRoleNegativePolarity"]==false);
 if ordinary{return None;}
 roles.sort_by_key(|r|r["actualOriginalNominalRoleSpan"][0].as_u64());
 let mut negative=false;let mut operators=vec![];let mut auxiliary=vec![];
 for(&id,t)in &nodes{if covered.contains(&id){continue;}
    let raw=t["surface"].as_str()?;let related=t["head"].as_u64()==Some(head)||t["head"].as_u64().and_then(|h|nodes.get(&h)).is_some_and(|p|p["head"].as_u64()==Some(head)&&p["relation"]=="aux");
    if t["partOfSpeech"]=="PUNCT"&&matches!(raw,"."|"!"){continue;}
    if related&&t["tag"].as_str().is_some_and(|g|g.contains("Polarity=Neg"))&&matches!(t["relation"].as_str(),Some("advmod"|"neg")){
      if negative{return None;}negative=true;operators.push(json!({"actualOriginalLocalNegativeOperatorSpan":span(t,text)?,"actualOriginalToken":t}));continue;
    }
    if related&&t["relation"]=="aux"&&t["partOfSpeech"]=="AUX"{let mut forms=model.semantic.as_ref().map(|m|m.lemmas(raw)).unwrap_or_default();forms.push(raw.to_lowercase());if forms.iter().any(|v|v=="do"){auxiliary.push(t.clone());continue;}}
    // Explicit modal, unbound quantifier, unknown qualifier or additional
    // operator does not silently become an unconditional source assertion.
    return None;
 }
 if !auxiliary.is_empty()&&(!negative||auxiliary.len()!=1){return None;}
 let surface=predicate["surface"].as_str()?;let mut lemmas=model.semantic.as_ref().map(|m|m.lemmas(surface)).unwrap_or_default();
 lemmas.retain(|v|!v.trim().is_empty());lemmas.sort();lemmas.dedup();let lemma=if let [single]=lemmas.as_slice(){single.clone()}else if lemmas.is_empty(){normalized(surface)}else{return None;};
 let role_identity=roles.iter().map(|r|json!([r["actualOriginalDependencyRole"],r["actualNativeSourceEventArgumentRole"],r["actualOriginalNominalRoleSpan"],r["actualOriginalRoleText"],r["actualRoleHeadSourceToken"]["byteSpan"],r["actualRoleHeadSourceToken"]["surface"],r["actualOriginalRoleNegativePolarity"],r["actualOriginalAttachedCaseMarkerWitnesses"].as_array().into_iter().flatten().map(|v|json!([v["actualOriginalCaseMarkerSpan"],v["actualOriginalCaseMarkerText"]])).collect::<Vec<_>>(),r["actualOriginalRoleLocalNegativeOperatorWitnesses"].as_array().into_iter().flatten().map(|v|v["actualOriginalRoleLocalNegativeOperatorSpan"].clone()).collect::<Vec<_>>()])).collect::<Vec<_>>();
 let event_predicate=if model.language=="en"{lemma.clone()}else{format!("{}:{lemma}",model.language)};
 let event=format!("event:{}",asterion_store::persistence::hash(&serde_json::to_vec(&json!([text,pspan,&event_predicate,&role_identity,negative])).ok()?));
 let mut atoms=vec![Atom{predicate:"event_relation".into(),arguments:vec![json!(event),json!(event_predicate)],negative}];
 for r in &roles{let raw=normalized(r["actualOriginalRoleText"].as_str()?);let role=r["actualNativeSourceEventArgumentRole"].as_str()?;
    if raw.is_empty()||role.is_empty(){return None;}atoms.push(Atom{predicate:"event_argument".into(),arguments:vec![json!(event),json!(role),json!(raw)],negative:r["actualOriginalRoleNegativePolarity"]==true});
 }
 if atoms.iter().any(|a|a.validate(true).is_err()){return None;}
 let subject_object=roles.iter().filter(|r|matches!(r["actualNativeSourceEventArgumentRole"].as_str(),Some("subject"|"object"))).cloned().collect::<Vec<_>>();
 let identity=json!([atoms,role_identity,pspan,operators.iter().map(|v|v["actualOriginalLocalNegativeOperatorSpan"].clone()).collect::<Vec<_>>()]);
 let witness=json!({"actualOriginalPredicateSpan":pspan,"actualOriginalPredicateSurface":surface,"actualNativeSourceLemmaCandidates":lemmas,"actualOriginalNativeEventOccurrenceId":event,"actualOriginalNativeEventPredicate":event_predicate,"actualOriginalSubjectObjectRoles":subject_object,"actualOriginalNativeEventRoles":roles,"actualCompleteOriginalSourceTokenCoverage":true,"actualOriginalLocalPolarityWitnesses":operators,"actualOriginalNegationAuxiliaries":auxiliary,"actualOriginalSignedEventAndRolePolarityIndependent":true,"actualOriginalNativeRoleStructureNotPhysicalIdentityOrCausation":true});
 Some(Nary{atoms,witness,identity})
}
pub(super) fn acquire_nary(text:&str,source:&str,model:&control_language_structure::StructureModel,graph:&Value,lattice:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let Some(first)=nary_candidate(model,text,graph)else{return Ok(None);};let(mut agreeing,mut unresolved)=(0usize,0usize);
 for h in lattice["hypotheses"].as_array().into_iter().flatten(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native original source n-ary relation".into());}match nary_candidate(model,text,&h["graph"]){Some(other)if other.identity==first.identity=>agreeing+=1,Some(_)=>return Ok(None),None=>unresolved+=1}}
 if agreeing==0{return Ok(None);}
 Ok(Some(json!({"meaning":{"act":"assert","atoms":first.atoms},"actualCompleteOriginalSourceReading":unresolved==0,"sourceRoleEvidence":{"basis":"open-original-native-predicate-and-complete-nary-role-agreement/1","actualOriginalRoleWitness":first.witness,"actualNativeStructureRevision":model.revision,"actualNativeStructureLanguage":model.language,"actualOriginalSentenceSha256":asterion_store::persistence::hash(text.as_bytes()),"actualAgreeingStructuralHypotheses":agreeing,"actualUnresolvedStructuralHypotheses":unresolved,"conditionalSourceInterpretationOnly":true},"actualSource":source,"sharedStructuralInterpreter":true,"externalEffectsAuthorized":false,"sourceTruthIndependentlyEstablished":false})))
}

/// Extract only a *jointly unique* original binary event anchor, preserving
/// the exact event predicate's polarity rather than folding a negated
/// participant into event polarity. Both visual and prose source producers
/// consume this same original native meaning contract.
pub(super) fn event_anchors(meaning:&Value)->Vec<(String,String,String,bool)>{
 #[derive(Default)]struct Frame{p:BTreeSet<(String,bool)>,subjects:BTreeSet<(String,bool)>,objects:BTreeSet<(String,bool)>}
 let mut frames=BTreeMap::<String,Frame>::new();let mut out=vec![];
 if meaning["act"]!="assert"{return out;}
 for a in meaning["atoms"].as_array().into_iter().flatten(){
  let Some(p)=a["predicate"].as_str()else{continue;};let Some(args)=a["arguments"].as_array()else{continue;};let neg=a["negative"]==true;
  if p=="event_relation"&&args.len()==2{if let(Some(id),Some(pred))=(args[0].as_str(),args[1].as_str()){frames.entry(id.into()).or_default().p.insert((pred.into(),neg));}}
  if p=="event_argument"&&args.len()==3{if let(Some(id),Some(role),Some(entity))=(args[0].as_str(),args[1].as_str(),args[2].as_str()){
    let f=frames.entry(id.into()).or_default();match role{"subject"=>{f.subjects.insert((entity.into(),neg));},"object"=>{f.objects.insert((entity.into(),neg));},_=>{}}
  }}
 }
 for f in frames.into_values(){
  if f.p.len()!=1||f.subjects.len()!=1||f.objects.len()!=1{continue;}
  let(Some((p,n)),Some((a,an)),Some((b,bn)))=(f.p.into_iter().next(),f.subjects.into_iter().next(),f.objects.into_iter().next())else{continue;};
  if an||bn||p.is_empty()||a.is_empty()||b.is_empty()||a==b{continue;}
  out.push((p,a,b,n));
 }out.sort();out.dedup();out
}

/// A binary source localization is not the whole claim when the exact
/// original event has more participant/role structure or multiple event
/// occurrences that share the same displayed predicate and binary operands.
pub(super) fn event_anchor_requires_frame(meaning:&Value,p:&str,a:&str,b:&str,negative:bool)->bool{
 let rows=meaning["atoms"].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut matching=0usize;
 for event in rows.iter().filter(|e|e["predicate"]=="event_relation"&&e["arguments"][1]==p&&(e["negative"]==true)==negative){
  let Some(id)=event["arguments"][0].as_str()else{continue;};
  let roles=rows.iter().filter(|r|r["predicate"]=="event_argument"&&r["arguments"][0]==id).collect::<Vec<_>>();
  if !roles.iter().any(|r|r["arguments"][1]=="subject"&&r["arguments"][2]==a&&r["negative"]!=true)||!roles.iter().any(|r|r["arguments"][1]=="object"&&r["arguments"][2]==b&&r["negative"]!=true){continue;}
  matching+=1;
  let exact=roles.iter().map(|r|serde_json::to_string(r).unwrap_or_default()).collect::<BTreeSet<_>>();
  if exact.len()!=2||roles.iter().any(|r|r["negative"]==true){return true;}
 }
 matching>1
}
