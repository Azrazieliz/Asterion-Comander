//! Source-grounded counterpart-role inference. Direction-changing lexical
//! readings are compared to an actual source event's complete participant
//! roles. The result is a qualified answer projection, not a new factual
//! relation, proof of permission, or universal lexical equivalence.
use super::*;
#[derive(Clone,Copy,PartialEq,Eq)]
enum Direction{Out,In}
impl Direction{fn name(self)->&'static str{match self{Self::Out=>"transfer-out",Self::In=>"transfer-in"}}}
fn original_anchors(bank:&mut control_language_structure::lexical_knowledge::Bank,cancel:&AtomicBool)->Result<BTreeMap<String,BTreeSet<String>>,String>{
 let mut out=BTreeMap::new();
 for (kind,words) in [("transfer-out",&["give","deliver","provide","convey","supply","transfer"][..]),("transfer-in",&["receive","obtain","acquire","get","take"][..])]{let mut ids=BTreeSet::new();for word in words{ids.extend(bank.original_candidates(word,"v",cancel)?.into_keys());}out.insert(kind.into(),ids);}
 Ok(out)
}
fn original_path(bank:&mut control_language_structure::lexical_knowledge::Bank,start:&str,anchors:&BTreeSet<String>,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let mut queue=VecDeque::from([(start.to_owned(),vec![start.to_owned()])]);let mut seen=BTreeSet::new();while let Some((id,p))=queue.pop_front(){
  if cancel.load(Ordering::Acquire)||seen.len()>=40{break;}if !seen.insert(id.clone()){continue;}
  if anchors.contains(&id){return Ok(Some(json!({"originalSynsetPath":p,"originalAnchorSynset":id,"originalConcept":bank.original_concept(&id,cancel)?})));}
  if p.len()>=4{continue;}let Some(row)=bank.original_concept(&id,cancel)?else{continue;};
  for k in ["hypernym","instance_hypernym"]{for next in row["originalSynset"][k].as_array().into_iter().flatten().filter_map(Value::as_str){let mut v=p.clone();v.push(next.into());queue.push_back((next.into(),v));}}
 }
 Ok(None)
}
fn gloss_words(v:&Value)->BTreeSet<String>{v["originalSynset"]["definition"].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(|x|x.split(|c:char|!c.is_alphabetic())).filter(|w|w.len()>=5&&!matches!(*w,"someone"|"something"|"person"|"another"|"become"|"having"|"without"|"especially"|"thing"|"cause"|"transfer"|"other"|"place"|"state"|"order"|"means"|"using"|"given"|"usually")).map(str::to_lowercase).collect()}
fn directions(bank:&mut control_language_structure::lexical_knowledge::Bank,sense:&Value,anchors:&BTreeMap<String,BTreeSet<String>>,cancel:&AtomicBool)->Result<Vec<(Direction,Value)>,String>{
 let Some(syn)=sense["lexicalSense"]["synset"].as_str()else{return Ok(vec![]);};let mut out=vec![];
 let gloss=sense["originalSynset"]["definition"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(" ");
 for direction in [Direction::Out,Direction::In]{
  let ids=&anchors[direction.name()];let path=original_path(bank,syn,ids,cancel)?;
  let mut gloss_witnesses=vec![];
  // A dictionary definition's initial verb is a source-backed superclass
  // proposal, rather than a topic vocabulary or a complete stored answer.
  for phrase in gloss.split([';',',','.']).take(4){let word=phrase.trim().split(|c:char|!c.is_alphabetic()).find(|x|!x.is_empty()).unwrap_or("").to_lowercase();if word.is_empty(){continue;}
   let overlap=bank.original_candidates(&word,"v",cancel)?.into_keys().filter(|v|ids.contains(v)).collect::<Vec<_>>();if !overlap.is_empty(){gloss_witnesses.push(json!({"originalDefinitionClause":phrase,"originalLeadVerb":word,"originalSourceDirectionSynsets":overlap}));}}
  if path.is_some()||!gloss_witnesses.is_empty(){out.push((direction,json!({"actualOriginalSense":sense,"directionCandidate":direction.name(),"originalConceptAncestry":path,"actualSourceDefinitionDirectionEvidence":gloss_witnesses,"notUniversalRoleEquivalence":true})));}
 }
 Ok(out)
}
fn case_role<'a>(e:&'a Event,direction:Direction)->Option<(&'a str,&'a Value)>{
 let expected=match direction{Direction::Out=>"oblique:to",Direction::In=>"oblique:from"};
 e.roles.get_key_value(expected).or_else(||if direction==Direction::Out{e.roles.get_key_value("indirect-object")}else{None}).map(|(k,v)|(k.as_str(),v))
}
fn display_event(s:&Interaction,e:&Event,grant:&Value,cancel:&AtomicBool)->Result<String,String>{
 if let Some(t)=surface_graph::realize_event(s,&e.event,grant,cancel)?.and_then(|r|r["text"].as_str().map(str::to_owned)){return Ok(t);}
 if let Some(t)=s.knowledge.bases.iter().find(|f|!f.epistemic.conditional()&&!f.atom.negative&&f.valid.contains(s.time)&&f.atom.predicate=="event_source_statement"&&f.atom.arguments.first().and_then(Value::as_str)==Some(e.event.as_str())).and_then(|f|f.atom.arguments.get(1)).and_then(Value::as_str){return Ok(t.to_owned());}
 Ok(format!("{} {} {}",e.roles["subject"].as_str().unwrap_or(""),e.predicate,e.roles.get("object").and_then(Value::as_str).unwrap_or("")))
}
pub(super) fn compose(s:&Interaction,q:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Option<(String,Value)>,String>{
 if q.negative||q.arguments.len()!=2||q.predicate.contains(':')||q.predicate.starts_with("event_"){return Ok(None);}
 let vars=q.arguments.iter().flat_map(semantic::variables).collect::<BTreeSet<_>>();if vars.len()!=1||!vars.contains("answer"){return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(None);}
 let ev=events(s);if ev.is_empty()||ev.len()>128||!ev.values().any(|e|q.arguments.iter().filter(|v|semantic::variables(v).is_empty()).all(|v|e.roles.values().any(|r|r==v))){return Ok(None);}
 let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/3);let anchors=original_anchors(&mut bank,cancel)?;
 let query=bank.lookup(&q.predicate,Some("VERB"),&s.text,cancel)?;let mut qdirs=vec![];
 for sense in query["senses"].as_array().into_iter().flatten().take(6){qdirs.extend(directions(&mut bank,sense,&anchors,cancel)?);}
 if qdirs.is_empty(){return Ok(None);}
 let mut projections=vec![];let mut answer_names=BTreeSet::new();let mut contextual=vec![];let mut related_seen=BTreeSet::new();let mut direction_cache=BTreeMap::<String,Vec<(Direction,Value)>>::new();
 for e in ev.values().take(32){
  if cancel.load(Ordering::Acquire){return Ok(None);}
  let Some(object)=e.roles.get("object")else{continue;};let Some(source_subject)=e.roles.get("subject")else{continue;};
  // At least the known query role must actually match this event's
  // object or participant. Unrelated lexical examples never contribute.
  if !q.arguments.iter().filter(|v|semantic::variables(v).is_empty()).all(|v|e.roles.values().any(|r|r==v)){continue;}
  let role_supported=|role:&str,value:&Value|s.knowledge.query(&Atom{predicate:"event_argument".into(),arguments:vec![json!(e.event),json!(role),value.clone()],negative:false},s.time).ok().is_some_and(|r|r["status"]=="supported");
  if !role_supported("subject",source_subject)||!role_supported("object",object){continue;}
  let source_dirs=if let Some(cached)=direction_cache.get(&e.predicate){cached.clone()}else{
   let actual=bank.lookup(&e.predicate,Some("VERB"),&s.text,cancel)?;let mut found=vec![];
   for sense in actual["senses"].as_array().into_iter().flatten().take(6){found.extend(directions(&mut bank,sense,&anchors,cancel)?);}direction_cache.insert(e.predicate.clone(),found.clone());found
  };
  for (qd,qp) in &qdirs{for(sd,sp)in &source_dirs{
   if qd==sd{continue;}
   let Some((case,other_subject))=case_role(e,*sd)else{continue;};if !role_supported(case,other_subject){continue;}
   let a=Atom{predicate:q.predicate.clone(),arguments:vec![other_subject.clone(),object.clone()],negative:false};let mut binding=Bindings::new();if !semantic::unify_atom(q,&a,&mut binding)?{continue;}
   let Some(value)=binding.get("answer")else{continue;};let aa=gloss_words(&qp["actualOriginalSense"]);let bb=gloss_words(&sp["actualOriginalSense"]);let shared=aa.intersection(&bb).cloned().collect::<Vec<_>>();
   // A counterpart direction by itself is insufficient: use the actual
   // shared distinctive qualification (duration, transaction or object
   // semantics) rather than inventing the query's more specific meaning.
   if shared.is_empty(){continue;}
   let event_text=display_event(s,e,grant,cancel)?;
   if let Some(v)=value.as_str(){answer_names.insert(scoped_subject_label(s,v));}
   projections.push(json!({"sourceEvent":describe(e),"sourceEventSurface":event_text,"originalQuery":q,"candidateCounterpartAtom":a,"candidateAnswerBinding":binding,"actualSourceCaseRole":case,"actualPartnerRoleValue":other_subject,"actualSourceObject":object,"originalSourcePredicateDirection":sp,"originalQueryPredicateDirection":qp,"sharedDistinctiveSourceDefinitionTerms":shared,"specificSharedOriginalQualificationRequired":true,"sourceRoleCounterpartHypothesisNotIndependentRelationProof":true}));
   // The current source may separately describe more items under the
   // original operation. Do not copy this occurrence's recipient onto them.
   for f in s.knowledge.bases.iter().filter(|f|!f.epistemic.conditional()&&f.valid.contains(s.time)&&f.atom.predicate==e.predicate&&f.atom.arguments.len()==2&&f.atom.arguments.first()==Some(source_subject)&&f.atom.arguments.get(1)!=Some(object)){
    if !related_seen.insert(f.atom.key())||s.knowledge.query(&f.atom,s.time)?["status"]!="supported"{continue;}
    let rendered=realize_scoped_leaf(s,&json!(f.atom),grant,cancel)?.unwrap_or_else(||format!("{}{}({})",if f.atom.negative{"not "}else{""},f.atom.predicate,f.atom.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", ")));
    contextual.push(json!({"actualOtherSourceStatement":f.atom,"actualFactId":f.id,"sourceRoots":f.sources,"surface":rendered,"partnerRoleNotEstablishedForThisSeparateStatement":true}));
   }
   if projections.len()>=8{break;}
  }if projections.len()>=8{break;}}
  if projections.len()>=8{break;}
 }
 if projections.is_empty()||answer_names.is_empty(){return Ok(None);}
 let names=answer_names.into_iter().collect::<Vec<_>>().join(", ");let mut seen=BTreeSet::new();let events=projections.iter().filter_map(|r|r["sourceEventSurface"].as_str()).filter(|v|seen.insert(*v)).collect::<Vec<_>>().join(" ");
 let mut text=format!("From the recorded counterpart relationship, the item or participant matching your question is {names}. The original attributed event is: {events}");
 if !contextual.is_empty(){let extra=contextual.iter().filter_map(|r|r["surface"].as_str()).collect::<Vec<_>>().join(" ");text.push_str(&format!(" You also established these separate statements about the same source operation: {extra} Their recipient or partner role was not explicitly stated for that separate occurrence."));}
 text.push_str(" This is a source-grounded perspective interpretation; it does not independently establish a permission, current capacity, or every unstated participant role.");
 Ok(Some((text,json!({"schema":"asterion.control.source-event-counterpart-projection/1","originalQuery":q,"actualCounterpartRoleProposals":projections,"relatedCurrentSourceStatements":contextual,"answerProjectionNotWorldFact":true,"independentModalTruthNotEstablished":true,"externalEffectsAuthorized":false}))))
}
