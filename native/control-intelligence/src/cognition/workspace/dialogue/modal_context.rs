//! Native modal discourse: actual occurrence, source-reported possibility,
//! commitment, necessity, capacity and permission are different meanings.
//! Keep modal content in scoped intent memory and evaluate later observations
//! without promoting them to facts or treating ability as authorization.
use super::*;
#[path="modal_context/predicate_modal.rs"] mod predicate_modal;
#[path="modal_context/lexical_clause.rs"] mod lexical_clause;
const FIELD:&str="sourceModalIntentGraph";
const SCHEMA:&str="asterion.control.source-modal-intent/1";
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn word(n:&Value)->String{n["surface"].as_str().unwrap_or("").to_lowercase()}
fn modal(n:&Value)->Option<Vec<&'static str>>{
 if n["partOfSpeech"]!="AUX"||!n["relation"].as_str().is_some_and(|r|r=="aux"||r=="aux:modal"){return None;}
 // Closed-class grammatical operators encode candidate semantic scopes,
 // not domain-specific replies. Ambiguity is retained rather than erased.
 Some(match word(n).as_str(){
 "can"|"could"=>vec!["capacity","permission","possibility"],"may"=>vec!["permission","possibility"],"might"=>vec!["possibility"],
 "must"=>vec!["necessity","obligation"],"should"|"ought"=>vec!["expectation","obligation"],"will"=>vec!["future-commitment","prediction"],"would"=>vec!["conditional-intention","hypothetical-expectation"],"shall"=>vec!["future-commitment","obligation"],_=>return None})
}
fn pin(v:&Value)->Result<String,String>{let mut r=v.clone();r.as_object_mut().map(|m|m.remove("digest"));digest("control.source-modal-intent-row",&r)}
fn seal(mut v:Value)->Result<Value,String>{v["digest"]=json!(pin(&v)?);Ok(v)}
fn valid(v:&Value)->bool{v["schema"]==SCHEMA&&v["originalSource"].as_str().is_some_and(registered_utterance)&&v["digest"].as_str()==pin(v).ok().as_deref()&&v["contentAssertedAsFact"]==false}
fn all_rows(s:&Interaction)->Vec<Value>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(r)).take(32).cloned().collect()}
pub(super) fn rows(s:&Interaction)->Vec<Value>{all_rows(s).into_iter().filter(|r|r["supersededBy"].is_null()&&r["revisionWithdrawn"]!=true).collect()}
fn atom(v:&Value)->Option<Atom>{decode::<Atom>(v,"modal scope atom").ok().filter(|a|a.validate(false).is_ok())}
fn candidate_key(r:&Value)->String{json!([r["modalOperator"],r["possibleScopes"],r["contentMeaning"]["atoms"],r["possibleNegationScopes"]]).to_string()}
fn readings(s:&Interaction,model:&control_language_structure::StructureModel,g:&Value,rank:usize,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let inherited_projection=open_dialogue::inherited_question_marker_projection(s,g);let g=inherited_projection.as_ref().unwrap_or(g);
 let Some(nodes)=g["tokens"].as_array()else{return Ok(vec![]);};let Some(root)=nodes.iter().find(|r|r["head"]==0&&r["partOfSpeech"]=="VERB").and_then(id)else{return Ok(vec![]);};
 let modals=nodes.iter().filter(|n|n["head"]==root).filter_map(|n|modal(n).map(|scope|(n,scope))).collect::<Vec<_>>();let [(marker,scope)]=modals.as_slice()else{return Ok(vec![]);};let Some(mid)=id(marker)else{return Ok(vec![]);};
 if nodes.iter().any(|n|n["head"]==mid){return Ok(vec![]);}
 let ask=open_dialogue::inherited_question_force(s)||s.text.trim_end().ends_with('?')||nodes.iter().any(|n|n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int")));
 let neg=nodes.iter().filter(|n|n["head"]==root&&(word(n)=="not"||word(n)=="n't")).filter_map(id).collect::<BTreeSet<_>>();
 let mut projected=g.clone();projected["tokens"]=json!(nodes.iter().filter(|n|id(n)!=Some(mid)).collect::<Vec<_>>());
 let mut out=vec![];for r in open_dialogue::modal_content_candidates(s,model,&projected,rank,memory,ask,cancel)?{
  let meaning=&r["meaning"];let terms=meaning["atoms"].as_array().into_iter().flatten().filter_map(atom).collect::<Vec<_>>();
  if terms.is_empty(){continue;}
  // A second-person modal interrogative can be an indirect request, not
  // a factual ability question. Leave it to the ordinary pragmatic/action
  // understanding routes unless the owner explicitly asks about ability.
  if ask&&terms.iter().any(|a|a.arguments.first().and_then(Value::as_str)==Some("you")){continue;}
  let possible_negation=if neg.is_empty(){vec!["none"]}else if scope.iter().any(|v|matches!(*v,"obligation"|"possibility"|"permission"|"capacity")){vec!["modal-operator-negated","content-negated"]}else{vec!["content-negated","modal-operator-negated"]};
  out.push(json!({"modalOperator":word(marker),"possibleScopes":scope,"modalSourceSpan":marker["byteSpan"],"modalSourceGrammar":marker,"contentMeaning":meaning,"contentWitness":r,"possibleNegationScopes":possible_negation,"originalNegationSourceTokens":neg,"originalQuestion":ask,"originalSourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null).unwrap_or(Value::Null),"allContentSourceCovered":true,"contentAssertedAsFact":false,"externalEffectsAuthorized":false}));
 }
 Ok(out)
}
fn content_atoms(v:&Value)->Vec<Atom>{v["contentMeaning"]["atoms"].as_array().into_iter().flatten().filter_map(atom).collect()}
fn actual_assessment(s:&Interaction,atoms:&[Atom],budget:&mut u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let scan=s.knowledge.beliefs.len().max(1)as u64;let mut out=vec![];
 for a in atoms{if cancel.load(Ordering::Acquire)||*budget<scan||!s.knowledge.complete()||a.validate(false).is_err(){continue;}if a.predicate.starts_with("event_")||a.predicate=="source_modal_constraint_scope"{continue;}*budget=budget.saturating_sub(scan);
  let proof=s.knowledge.query(a,s.time)?;out.push(json!({"contentAtom":a,"actualContentProof":proof,"contentProofDoesNotEstablishModalScope":true,"actualCapabilityOrPermissionInferred":false}));
 }Ok(out)
}
fn comparable(a:&[Atom],b:&[Atom])->bool{a.len()==b.len()&&a.iter().all(|v|b.iter().any(|w|{let mut p=v.clone();p.negative=w.negative;semantic::unify_atom(&p,w,&mut Bindings::new()).unwrap_or(false)}))}
fn text(s:&Interaction,a:&Atom,grant:&Value,cancel:&AtomicBool)->Result<String,String>{if s.language=="en"{if let Some(v)=realize_scoped_leaf(s,&json!(a),grant,cancel)?{return Ok(v);}}Ok(format!("{}{}({})",if a.negative{"not "}else{""},a.predicate,a.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", ")))}
/// A clearly predicative foreign modal must precede generic foreign class
/// admission. Full coverage is still required; multi-sentence turns are
/// delegated to the independent source-clause dispatcher instead.
fn try_predicative(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{match lexical_clause::begin(s,grant,cancel){Ok(true)=>return Ok(true),Ok(false)=>{},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_SOURCE")=>{},Err(e)=>return Err(e)}match predicate_modal::begin(s,grant,cancel){Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_SOURCE")=>Ok(false),other=>other}}
pub(super) fn predicative_foreign_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{if !registered_utterance(&s.source)||!s.meaning.is_null()||!matches!(s.language.as_str(),"fr"|"de")||s.text.char_indices().filter(|(i,ch)|matches!(*ch,'.'|'?'|'!'|'。'|'？')&&s.text[*i+ch.len_utf8()..].chars().next().is_none_or(char::is_whitespace)).count()>1{return Ok(false);}try_predicative(s,grant,cancel)}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||s.text.len()>1024{return Ok(false);}if !matches!(s.language.as_str(),"en"|"auto"){return try_predicative(s,grant,cancel);}
 // Cheap source token precondition only: actual auxiliary root and
 // structural role evidence still decide admission below.
 if !s.text.split(|c:char|!c.is_alphabetic()).any(|v|matches!(v.to_lowercase().as_str(),"may"|"might"|"must"|"can"|"could"|"should"|"ought"|"will"|"would"|"shall")){return try_predicative(s,grant,cancel);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let model=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;
 let mut unique=BTreeMap::new();for(rank,g)in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate(){for r in readings(s,model,g,rank,memory,cancel)?{unique.entry(candidate_key(&r)).or_insert(r);}}
 // An orthographic modal analysis has independent exact bare predicate,
 // source nominal roles and original auxiliary order. It may recover a
 // scoped modal when the dependency tagger treated it as a lexical verb.
 if unique.is_empty(){for recovered in control_language_structure::orthographic_clause::decode_modal(model,&s.text,&graph,memory,open_dialogue::inherited_question_force(s)||s.text.trim_end().ends_with('?'),cancel)?{
  for mut r in readings(s,model,&recovered["nativeRoleGraph"],0,memory,cancel)?{
   r["independentOrthographicModalEvidence"]=recovered.clone();unique.entry(candidate_key(&r)).or_insert(r);
  }
 }}
 if unique.is_empty(){return try_predicative(s,grant,cancel);}if unique.len()!=1{return Ok(false);}let reading=unique.into_values().next().unwrap();s.language="en".into();let atoms=content_atoms(&reading);let ask=reading["originalQuestion"]==true;
 let mut budget=grant["work"].as_u64().unwrap_or(0).min(8192);let before=budget;let actual=actual_assessment(s,&atoms,&mut budget,cancel)?;
 let mut prior=all_rows(s);let related=prior.iter().filter(|r|r["supersededBy"].is_null()&&r["revisionWithdrawn"]!=true).filter(|r|comparable(&atoms,&content_atoms(&r["reading"]))).cloned().collect::<Vec<_>>();
 let mut message=String::new();let mut perspective=Value::Null;
 if ask{
  if related.is_empty(){message.push_str("I understand the relationship you're considering, but I don't have a confirmed source for that possibility, obligation, or ability.");}
  else{message.push_str("You previously described this under these modal conditions: ");message.push_str(&related.iter().map(|r|r["originalText"].as_str().unwrap_or("")).collect::<Vec<_>>().join(" / "));message.push_str(". Those are your reported conditions, not independent proof of the outcome.");}
  if let [q]=atoms.as_slice(){if let Some((description,p))=event_reasoning::perspective_evidence(s,q,grant,cancel)?{message.push_str(&format!(" {description}"));perspective=p;}}
  for a in actual.iter().filter(|a|matches!(a["actualContentProof"]["status"].as_str(),Some("supported"|"refuted"))){if let Some(p)=atom(&a["contentAtom"]){let t=text(s,&p,grant,cancel)?;message.push_str(&format!(" For the underlying occurrence, the recorded evidence is {} ({t}).",a["actualContentProof"]["status"].as_str().unwrap_or("unresolved")));}}
  for a in &actual{
   let proof=&a["actualContentProof"];if proof["status"]!="bindings"{continue;}
   let mut names=BTreeSet::new();let contrary=proof["negative"].as_array().into_iter().flatten().filter_map(|r|r["bindings"].get("answer")).map(Value::to_string).collect::<BTreeSet<_>>();
   for r in proof["positive"].as_array().into_iter().flatten(){if let Some(v)=r["bindings"].get("answer"){if !contrary.contains(&v.to_string()){if let Some(name)=v.as_str(){names.insert(scoped_subject_label(s,name));}}}}
   if !names.is_empty(){message.push_str(&format!(" For the underlying recorded relationship itself, the supported matches are {}. That evidence is not by itself proof of permission, capacity or obligation.",names.into_iter().collect::<Vec<_>>().join(", ")));}
  }
 }else{
  let record=seal(json!({"schema":SCHEMA,"originalSource":s.source,"originalText":s.text,"reading":reading,"actualContentAssessment":actual,"contentAssertedAsFact":false,"externalEffectsAuthorized":false}))?;
  prior.insert(0,record);prior.truncate(32);if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FIELD]=json!(prior);
  let options=reading["possibleScopes"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>();message=format!("I've retained that as {} rather than as an established occurrence.",if options.len()==1{options[0].to_owned()}else{format!("a statement with possible meanings: {}",options.join(", "))});
 }
 s.meaning=json!({"act":"source-modal-conversation","originalSource":s.source,"modalReading":reading,"sourceObligationContract":reading["originalSourceObligationContract"],"modalContentNotAssertedAsFact":true});
 s.answers=json!({"status":"source-modal-scope-understood","modalReading":reading,"actualUnderlyingContentAssessment":actual,"relatedSourceModalStatements":related,"sourceEventPerspectiveEvidence":perspective,"modalTruthIndependentlyEstablished":false,"permissionInferred":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":message}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;s.language="en".into();experience(s,"language.source-modal-scope",before.saturating_sub(budget).max(1),Some(true),Value::Null);Ok(true)
}
pub(super) fn observe(s:&mut Interaction,budget:u64,cancel:&AtomicBool)->Result<(),String>{
 if s.meaning["act"]!="assert"||s.phase!="done"||!s.knowledge.complete(){return Ok(());}
 let changed=s.knowledge.bases.iter().filter(|f|f.sources.contains(&s.source)).map(|f|&f.atom).collect::<Vec<_>>();if changed.is_empty(){return Ok(());}
 let mut prior=all_rows(s);let mut remaining=budget;let mut updates=vec![];
 for r in &mut prior{if !r["supersededBy"].is_null()||r["revisionWithdrawn"]==true{continue;}let a=content_atoms(&r["reading"]);if !a.iter().any(|v|changed.iter().any(|w|v==*w||v.opposite()==**w)){continue;}
  let actual=actual_assessment(s,&a,&mut remaining,cancel)?;if actual.is_empty()||json!(actual)==r["actualContentAssessment"]{continue;}r["actualContentAssessment"]=json!(actual);r["lastContentReassessmentSource"]=json!(s.source);*r=seal(r.clone())?;
  updates.push(json!({"modalStatementSource":r["originalSource"],"originalModalScopes":r["reading"]["possibleScopes"],"newContentAssessment":actual,"modalForceUnchanged":true,"actualFutureFulfillmentNotInferred":true}));
 }
 if !updates.is_empty(){s.discourse[FIELD]=json!(prior);s.answers["sourceModalContextUpdates"]=json!(updates);}
 Ok(())
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut out=lexical_clause::pending_roots(s);for r in all_rows(s){for v in [&r["originalSource"],&r["lastContentReassessmentSource"],&r["supersededBy"],&r["constraintRevision"]["priorModalSource"],&r["reading"]["actualPriorModalScopeReference"]["source"]]{if let Some(v)=v.as_str().filter(|v|registered_utterance(v)){out.insert(v.into());}}}out}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{json!(all_rows(s).into_iter().filter(|r|[&r["originalSource"],&r["constraintRevision"]["priorModalSource"],&r["reading"]["actualPriorModalScopeReference"]["source"]].iter().all(|v|v.as_str().is_none_or(|v|!removed.contains(v)))).map(|mut r|{r["actualContentAssessment"]=Value::Null;r["lastContentReassessmentSource"]=Value::Null;if r["supersededBy"].as_str().is_some_and(|v|removed.contains(v)){r["supersededBy"]=Value::Null;r["revisionWithdrawn"]=json!(true);}seal(r.clone()).unwrap_or(r)}).collect::<Vec<_>>())}
