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
    let a=spans.first()?.0;let b=spans.last()?.1;let raw=text.get(a..b)?;roles.push(json!({"actualOriginalDependencyRole":name,"actualOriginalNominalRoleSpan":[a,b],"actualOriginalRoleText":raw,"actualOriginalRoleTokenIds":ids,"actualRoleHeadSourceToken":noun,"sourceEntityIdentityNotAsserted":true}));covered.extend(ids);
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
pub(super) fn acquire(text:&str,source:&str,model:&control_language_structure::StructureModel,graph:&Value,lattice:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let Some(first)=candidate(model,text,graph)else{return Ok(None);};let mut agreeing=0usize;let mut unresolved=0usize;
 for a in lattice["hypotheses"].as_array().into_iter().flatten(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source lexical relation".into());}match candidate(model,text,&a["graph"]){Some(other)if other.identity==first.identity=>agreeing+=1,Some(_)=>return Ok(None),None=>unresolved+=1}}
 if agreeing==0{return Ok(None);}
 Ok(Some(json!({"meaning":{"act":"assert","atoms":[first.atom]},"sourceRoleEvidence":{"basis":"open-original-native-predicate-and-complete-nominal-role-agreement/1","actualOriginalRoleWitness":first.witness,"actualNativeStructureRevision":model.revision,"actualOriginalSentenceSha256":asterion_store::persistence::hash(text.as_bytes()),"actualAgreeingStructuralHypotheses":agreeing,"actualUnresolvedStructuralHypotheses":unresolved,"conditionalSourceInterpretationOnly":true},"actualSource":source,"sharedStructuralInterpreter":true,"externalEffectsAuthorized":false,"sourceTruthIndependentlyEstablished":false})))
}
