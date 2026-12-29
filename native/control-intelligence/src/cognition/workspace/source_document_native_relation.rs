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
 let Some(first)=reading(model,text,graph)else{return Ok(None);};let mut agreeing=0usize;let mut unresolved=0usize;
 for a in lattice["hypotheses"].as_array().into_iter().flatten(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source lexical relation".into());}match reading(model,text,&a["graph"]){Some(other)if other.identity==first.identity=>agreeing+=1,Some(_)=>return Ok(None),None=>unresolved+=1}}
 if agreeing==0{return Ok(None);}
 Ok(Some(json!({"meaning":{"act":"assert","atoms":first.atoms},"sourceRoleEvidence":{"basis":"open-original-native-predicate-and-complete-nominal-role-agreement/1","actualOriginalRoleWitness":first.witness,"actualNativeStructureRevision":model.revision,"actualNativeStructureLanguage":model.language,"actualOriginalSentenceSha256":asterion_store::persistence::hash(text.as_bytes()),"actualAgreeingStructuralHypotheses":agreeing,"actualUnresolvedStructuralHypotheses":unresolved,"conditionalSourceInterpretationOnly":true},"actualSource":source,"sharedStructuralInterpreter":true,"externalEffectsAuthorized":false,"sourceTruthIndependentlyEstablished":false})))
}
