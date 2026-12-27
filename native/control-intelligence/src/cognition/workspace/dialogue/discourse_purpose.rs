//! A general read-only conversational purpose graph. The product remembers
//! its *questions*, not just the most recent noun or a cached answer.
//! When new owner-attributed evidence changes a previous answer, revisit
//! the original semantic query in the actual native proof engine. Never
//! count absence as false, replay a work command, or restore revoked data.
use super::*;
use super::super::query::{self,Projection};
const FIELD:&str="sourceDialoguePurposes";
const FOCUS:&str="activeSourceDialoguePurpose";
const EXPLAIN_SELECTION:&str="pendingSourcePurposeExplanation";
const LAST_TURN:&str="lastSourcePurposeDialogueTurn";
const SCHEMA:&str="asterion.control.grounded-conversation-purpose/1";
const MAX:usize=12;
#[path="question_reassessment.rs"]mod reassessment;
pub(super) fn canonical_question_outcome(answer:&Value)->Option<Value>{outcome(answer)}
pub(super) fn exact_query_descriptor(meaning:&Value,answer:&Value)->Option<Value>{reassessment::descriptor(meaning,answer)}
pub(super) fn exact_query_reassessment(s:&Interaction,query:&Value,time:Option<i64>,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{reassessment::evaluate(s,query,time,grant,c)}
pub(super) fn corrected_question_response(s:&Interaction,original:&str,query:&Value,before:&Value,current:&Value,lang:&str,grant:&Value,c:&AtomicBool)->Result<(String,Value),String>{reassessment::render(s,original,query,before,current,lang,grant,c)}
fn projection(act:&str)->Option<Projection>{match act{"query"=>Some(Projection::Bindings),"count-query"=>Some(Projection::DistinctCount),"alternative-query"=>Some(Projection::GroundedAlternatives),_=>None}}
fn seal(r:&Value)->Result<String,String>{let mut a=r.clone();if let Some(o)=a.as_object_mut(){o.remove("digest");}digest("control.conversation-purpose",&a)}
fn pin(mut r:Value)->Result<Value,String>{r["digest"]=json!(seal(&r)?);Ok(r)}
fn registered(v:&Value)->bool{v.as_str().is_some_and(registered_utterance)}
fn evidence_roots(v:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();fn walk(v:&Value,o:&mut BTreeSet<String>){match v{Value::Object(m)=>for(k,v)in m{if matches!(k.as_str(),"sources"|"sourceRoots"|"supportSources"|"constraintSources"|"referenceSources"|"fitSources"|"heldoutSources"){o.extend(v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}else{walk(v,o)}},Value::Array(a)=>for v in a{walk(v,o)},_=>{}}}walk(v,&mut out);out}
fn read_atoms(r:&Value)->Option<Vec<Atom>>{let a=decode::<Vec<Atom>>(&r["query"]["atoms"],"conversation purpose query").ok()?;let limit=if r["query"]["act"]=="scoped-quantified-query"{32}else{8};if a.is_empty()||a.len()>limit||a.iter().any(|q|q.validate(false).is_err()){return None;}Some(a)}
fn valid(r:&Value)->bool{
 if r["schema"]!=SCHEMA||!registered(&r["originalSource"])||r["originalText"].as_str().is_none_or(|v|v.is_empty()||v.len()>4096)||r["digest"].as_str()!=seal(r).ok().as_deref()||(r["query"]["act"].as_str().and_then(projection).is_none()&&!(r["query"]["act"]=="scoped-quantified-query"&&r["query"]["readings"].as_array().is_some_and(|v|(1..=4).contains(&v.len()))))||read_atoms(r).is_none(){return false;}
 if r["worldFactsAsserted"]!=false||r["externalEffectsAuthorized"]!=false||r["meaningRoots"].as_array().is_none_or(|v|v.is_empty()||v.len()>96||!v.iter().all(Value::is_string))||r["proofRoots"].as_array().is_none_or(|v|v.len()>256||!v.iter().all(Value::is_string)){return false;}
 serde_json::to_vec(r).is_ok_and(|v|v.len()<=96<<10)
}
fn entries(s:&Interaction)->Vec<Value>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(r)).take(MAX).cloned().collect()}
fn write(s:&mut Interaction,items:&[Value]){if !s.discourse.is_object(){s.discourse=json!({});}if items.is_empty(){if let Some(o)=s.discourse.as_object_mut(){o.remove(FIELD);}}else{s.discourse[FIELD]=json!(items);}}
fn tuples(v:&Value)->Option<Vec<Value>>{
 let mut values=BTreeMap::<String,Value>::new();for row in v.as_array().into_iter().flatten(){let b=row["bindings"].as_object()?;if b.len()>12{return None;}let a=json!(b);values.entry(a.to_string()).or_insert(a);if values.len()>64{return None;}}
 Some(values.into_values().collect())
}
/// Canonical semantic answer rather than a cached sentence: support sets,
/// conflicts, count, actual per-conjunct status. Ignore proof ID churn when
/// the answer is unchanged. Every fresh proof is still retained in its update.
fn outcome(a:&Value)->Option<Value>{
 if a["allOriginalReadingsEvaluated"]==true&&a["absenceIsFalse"]==false{
  let status=a["status"].as_str()?;if !matches!(status,"supported"|"refuted"|"inconsistent"|"unknown"|"ambiguous"){return None;}
  let readings=a["readings"].as_array()?;if !(1..=4).contains(&readings.len()){return None;}
  let mut scoped=vec![];for r in readings{
   if !matches!(r["status"].as_str(),Some("supported"|"refuted"|"inconsistent"|"unknown")){return None;}
   scoped.push(json!({"status":r["status"],"operator":r["operator"],"outerNegation":r["outerNegation"],"knownDomainMembers":r["knownDomainMembers"],"knownAffirmativeMembers":r["knownAffirmativeMembers"],"knownContraryMembers":r["knownContraryMembers"],"symbolicEntailmentEstablished":r["symbolicEntailmentEstablished"]}));
  }
  return Some(json!({"status":status,"scopedQuantifiedReadings":scoped,"conclusionInvariantAcrossReadings":a["conclusionInvariantAcrossReadings"],"absenceIsFalse":false}));
 }
 let status=a["status"].as_str()?;if !matches!(status,"supported"|"refuted"|"inconsistent"|"conditional"|"unknown")||a["closureComplete"]!=true||a["absenceIsFalse"]!=false||a["reviewedSourceQuery"].is_object(){return None;}
 let conjuncts=a["conjuncts"].as_array().or_else(||a["alternatives"].as_array())?;if !(1..=8).contains(&conjuncts.len()){return None;}
 let mut states=vec![];for c in conjuncts{let state=c["status"].as_str()?;if !matches!(state,"supported"|"refuted"|"inconsistent"|"conditional"|"unknown"|"bindings"){return None;}let positive=tuples(&c["positive"])?;let negative=tuples(&c["negative"])?;let conditional=tuples(&c["conditional"])?;states.push(json!({"status":state,"positiveBindings":positive,"negativeBindings":negative,"conditionalBindings":conditional}));}
 Some(json!({"status":status,"conjunctStates":states,"supportedBindings":tuples(&a["solutions"])?,"conflictingBindings":tuples(&a["conflicts"])?,"aggregate":a["aggregate"],"absenceIsFalse":false}))
}
fn capture_scoped(s:&Interaction,meaning:&Value,answer:&Value,text:&str,span:Value)->Result<Option<Value>,String>{
  let Some(previous)=outcome(answer)else{return Ok(None);};
  let Some(readings)=meaning["readings"].as_array().filter(|v|(1..=4).contains(&v.len()))else{return Ok(None);};
  let mut dependencies=vec![];let mut keys=BTreeSet::new();
  for reading in readings{
   let Ok(restrictions)=decode::<Vec<Atom>>(&reading["premises"],"quantifier restriction dependencies")else{return Ok(None);};
   let Ok(head)=decode::<Atom>(&reading["conclusion"],"quantifier conclusion dependency")else{return Ok(None);};
   for atom in restrictions.into_iter().chain(std::iter::once(head)){if keys.insert(atom.key()){dependencies.push(atom);}}
  }
  if dependencies.is_empty()||dependencies.len()>32{return Ok(None);}
  let query=json!({"act":"scoped-quantified-query","atoms":dependencies,"readings":readings,"dependencyAtomsNotConjoined":true});
  let id=digest("control.dialogue-purpose-query",&json!([query,s.time,span]))?;
  let mut roots=BTreeSet::from([s.source.clone()]);roots.extend(evidence_roots(meaning));if roots.len()>96{return Ok(None);}
  let mut proven=evidence_roots(answer);let actual=s.knowledge.bases.iter().flat_map(|f|f.sources.iter()).chain(s.knowledge.rules.iter().flat_map(|r|r.sources.iter())).cloned().collect::<BTreeSet<_>>();
  proven.retain(|v|actual.contains(v));if proven.len()>256{return Ok(None);}
  let record=pin(json!({"schema":SCHEMA,"queryIdentity":id,"originalSource":s.source,"originalText":text,"originalSourceSpan":span,"originalLanguage":s.language,"originalTime":s.time,"query":query,"meaningRoots":roots,"proofRoots":proven,"lastOutcome":previous,"lastEvaluatedRevision":s.knowledge.revision,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))?;
  return Ok(valid(&record).then_some(record));
}
fn capture(s:&Interaction)->Result<Option<Value>,String>{
 if !s.knowledge.complete()||!matches!(s.phase.as_str(),"done"|"blocked")||!registered_utterance(&s.source)||s.text.is_empty()||s.text.len()>4096||read_only_context(&s.meaning)||s.meaning["purposeExplanation"].is_object()||s.meaning["clarifiedBy"].is_object()||s.answers["reviewedSourceQuery"].is_object(){return Ok(None);}
 if s.meaning["act"]=="scoped-quantified-query"{return capture_scoped(s,&s.meaning,&s.answers,&s.text,Value::Null);}
 if s.meaning["act"].as_str().and_then(projection).is_none(){return Ok(None);}let Some(previous)=outcome(&s.answers)else{return Ok(None);};let queries=atoms(&s.meaning)?;if queries.is_empty()||queries.len()>8||queries.iter().any(|q|q.validate(false).is_err()){return Ok(None);}
 query::validate_exclusion(&queries,s.meaning.get("excludedBinding").filter(|v|!v.is_null()))?;
 let Some(query)=exact_query_descriptor(&s.meaning,&s.answers)else{return Ok(None);};let key=digest("control.dialogue-purpose-query",&json!([query,s.time]))?;
 let mut roots=BTreeSet::from([s.source.clone()]);roots.extend(evidence_roots(&s.meaning));roots.extend(super::grounded_reference_sources(s));if let Some(source)=s.discourse["source"].as_str().filter(|v|registered_utterance(v)){roots.insert(source.to_owned());}if roots.len()>96{return Ok(None);}
 let proven=evidence_roots(&s.answers);if proven.len()>256{return Ok(None);}
 let record=pin(json!({"schema":SCHEMA,"queryIdentity":key,"originalSource":s.source,"originalText":s.text,"originalLanguage":s.language,"originalTime":s.time,"query":query,"meaningRoots":roots,"proofRoots":proven,"lastOutcome":previous,"lastEvaluatedRevision":s.knowledge.revision,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))?;
 Ok(valid(&record).then_some(record))
}
/// A compound turn is several question objects, not a single flattened
/// witness conjunction. Preserve each exact sentence span and its independently
/// admitted (possibly source-role projected) query.
fn capture_compound(s:&Interaction)->Result<Vec<Value>,String>{
 if s.phase!="done"||!matches!(s.answers["status"].as_str(),Some("compound-answered"|"conversation-sequence-complete"))||!registered_utterance(&s.source)||!s.knowledge.complete(){return Ok(vec![]);}
 let mut records=vec![];
 for row in s.answers["clauses"].as_array().into_iter().flatten().take(8){
  let clause=&row["clause"];let meaning=&row["meaning"];let sequence=s.answers["status"]=="conversation-sequence-complete";
  if read_only_context(meaning)||if sequence{row["answered"]!=true||row["externalEffectsAuthorized"]!=false}else{clause["verifiedSingleMeaning"]!=true}{continue;}
  let (a,b,original,answer)=if sequence{(&row["sourceSpan"][0],&row["sourceSpan"][1],&row["originalText"],&row["answerReceipt"])}else{(&clause["startByte"],&clause["endByte"],&clause["text"],&row["answer"])};
  let Some((start,end))=a.as_u64().zip(b.as_u64()).and_then(|(a,b)|usize::try_from(a).ok().zip(usize::try_from(b).ok()))else{continue;};
  let Some(text)=s.text.get(start..end).filter(|v|Some(*v)==original.as_str())else{continue;};
  if meaning["act"]=="scoped-quantified-query"{if let Some(r)=capture_scoped(s,meaning,answer,text,json!([start,end]))?{records.push(r);}continue;}
  if meaning["act"].as_str().and_then(projection).is_none(){continue;}
  let Some(previous)=outcome(answer)else{continue;};
  let Ok(queries)=decode::<Vec<Atom>>(&meaning["atoms"],"original compound question scope")else{continue;};
  if queries.is_empty()||queries.len()>8||queries.iter().any(|q|q.validate(false).is_err()){continue;}
  if query::validate_exclusion(&queries,meaning.get("excludedBinding").filter(|v|!v.is_null())).is_err(){continue;}
  let Some(query)=exact_query_descriptor(meaning,answer)else{continue;};
  let original_time=if sequence&&row.get("answerTime").is_some(){row["answerTime"].clone()}else{json!(s.time)};let id=digest("control.dialogue-purpose-query",&json!([query,original_time,start,end]))?;
  let mut roots=BTreeSet::from([s.source.clone()]);roots.extend(evidence_roots(meaning));roots.extend(evidence_roots(&clause["interpretations"]));
  let proven=evidence_roots(answer);if roots.len()>96||proven.len()>256{continue;}
  let record=pin(json!({"schema":SCHEMA,"queryIdentity":id,"originalSource":s.source,"originalText":text,"originalSourceSpan":[start,end],"originalLanguage":row["answerLanguage"].as_str().unwrap_or(&s.language),"originalTime":original_time,"query":query,"meaningRoots":roots,"proofRoots":proven,"lastOutcome":previous,"lastEvaluatedRevision":row["answerKnowledgeRevision"].as_str().unwrap_or(&s.knowledge.revision),"worldFactsAsserted":false,"externalEffectsAuthorized":false}))?;
  if valid(&record){records.push(record);}
 }
 Ok(records)
}
fn predicates(a:&[Atom])->BTreeSet<(String,usize)>{a.iter().map(|q|(q.predicate.clone(),q.arguments.len())).collect()}
fn affected_predicates(s:&Interaction,mut changed:BTreeSet<(String,usize)>)->BTreeSet<(String,usize)>{
 for _ in 0..64{let mut next=changed.clone();for r in &s.knowledge.rules{if r.premises.iter().any(|a|changed.contains(&(a.predicate.clone(),a.arguments.len()))){next.insert((r.conclusion.predicate.clone(),r.conclusion.arguments.len()));}}if next==changed||next.len()>256{break;}changed=next;}changed
}
fn changed_predicates(s:&Interaction)->BTreeSet<(String,usize)>{
 let mut changed=s.knowledge.bases.iter().filter(|f|f.sources.contains(&s.source)).map(|f|(f.atom.predicate.clone(),f.atom.arguments.len())).collect::<BTreeSet<_>>();
 for prior in std::iter::once(&s.revision_receipt["priorAtom"]).chain(s.revision_receipt["priorAtoms"].as_array().into_iter().flatten()).chain(s.revision_receipt["atomicCorrectionTargets"].as_array().into_iter().flatten().map(|r|&r["priorAtom"])) {if let Ok(atom)=decode::<Atom>(prior,"exact prior revision dependency"){changed.insert((atom.predicate,atom.arguments.len()));}}
 for rule in &s.knowledge.rules{if rule.sources.contains(&s.source){changed.insert((rule.conclusion.predicate.clone(),rule.conclusion.arguments.len()));}}
 affected_predicates(s,changed)
}
/// Match a hypothetical's actual semantic predicates and source-rule
/// dependencies to previous independent read-only question purposes. Keep
/// their original individual binding scopes rather than flattening every
/// question into a single conjunction. Counts/alternatives requiring a
/// distinct conditional aggregation stay separate until such semantics exist.
pub(super) fn hypothetical_purposes(s:&Interaction,assumptions:&[Atom],retract:&[Atom])->Vec<Value>{
 let changed=affected_predicates(s,assumptions.iter().chain(retract.iter()).map(|a|(a.predicate.clone(),a.arguments.len())).collect());let mut used=0usize;let mut out=vec![];
 for r in entries(s){if r["query"]["act"]!="query"||r["originalTime"]!=json!(s.time){continue;}let Some(a)=read_atoms(&r)else{continue;};if predicates(&a).is_disjoint(&changed)||used+a.len()>24{continue;}used+=a.len();let mut purpose=json!({"queryIdentity":r["queryIdentity"],"originalSource":r["originalSource"],"originalText":r["originalText"],"query":a});
  if !r["query"]["excludedBinding"].is_null(){purpose["excludedBinding"]=r["query"]["excludedBinding"].clone();}out.push(purpose);if out.len()>=6{break;}
 }out
}
fn neighbors(records:&[Value])->Vec<Value>{
 let mut links=vec![];for i in 0..records.len(){for j in i+1..records.len(){let(Some(a),Some(b))=(read_atoms(&records[i]),read_atoms(&records[j]))else{continue;};let aa=a.iter().map(Atom::key).collect::<BTreeSet<_>>();let bb=b.iter().map(Atom::key).collect::<BTreeSet<_>>();
  let overlap=aa.intersection(&bb).cloned().collect::<Vec<_>>();let (kind,keys)=if !overlap.is_empty(){(if aa.is_subset(&bb)||bb.is_subset(&aa){"shared-subquestion"}else{"overlapping-conjunctive-purpose"},overlap)}else{let p=predicates(&a);let q=predicates(&b);let shared=p.intersection(&q).map(|(p,n)|format!("{p}/{n}")).collect::<Vec<_>>();if shared.is_empty(){continue;}("shared-predicate-purpose",shared)};
  links.push(json!({"from":records[i]["queryIdentity"],"to":records[j]["queryIdentity"],"relation":kind,"originalSharedSemanticStructure":keys,"newWorldRelationAsserted":false}));}}
 links
}
fn binding_labels(s:&Interaction,new:&Value)->Vec<String>{new["supportedBindings"].as_array().into_iter().flatten().filter_map(Value::as_object).filter(|b|!b.is_empty()).map(|b|b.values().map(|v|v.as_str().map(|x|scoped_subject_label(s,x)).unwrap_or_else(||v.to_string())).collect::<Vec<_>>().join(", ")).take(8).collect()}
fn feedback_text(s:&Interaction,r:&Value,old:&Value,next:&Value)->String{
 let original=r["originalText"].as_str().unwrap_or("the earlier question");let status=next["status"].as_str().unwrap_or("unknown");let before=old["status"].as_str().unwrap_or("unestablished");let mut text=if old.is_null(){format!("We can revisit your earlier question, “{original}”")}else{format!("That also changes the evidence for your earlier question, “{original}”")};
 if before!=status||old.is_null(){let answer=match status{"supported"=>" The available evidence now supports it.","refuted"=>" The current evidence explicitly contradicts it.","inconsistent"=>" There is now conflicting evidence; I can't establish a consistent answer.","conditional"=>" The relationship is only conditionally evidenced.",_=>" The conclusion is not established by the current evidence."};text.push_str(answer);}else if old["supportedBindings"]!=next["supportedBindings"]{text.push_str(" The supported matches have changed.");}else if old["aggregate"]!=next["aggregate"]{text.push_str(" The supported count has changed.");}else{text.push_str(" Some parts of the question now have different support; the overall conclusion is unchanged.");}
 if let Some(scopes)=next["scopedQuantifiedReadings"].as_array(){for scope in scopes.iter().take(2){
  let n=scope["knownDomainMembers"].as_array().map(Vec::len).unwrap_or(0);let yes=scope["knownAffirmativeMembers"].as_array().map(Vec::len).unwrap_or(0);let no=scope["knownContraryMembers"].as_array().map(Vec::len).unwrap_or(0);
  text.push_str(&format!(" Current evidence covers {n} known matching members, with {yes} affirmative and {no} contrary witnesses; this is not an exhaustive population."));
 }return text;}
 if let Some(n)=next["aggregate"]["count"].as_u64(){text.push_str(&format!(" Verified matches: {n}."));}else if status=="supported"{let labels=binding_labels(s,next);if !labels.is_empty(){text.push_str(&format!(" Current supported values: {}.",labels.join("; ")));}}
 if status=="unknown"||status=="conditional"||status=="inconsistent"{let states=next["conjunctStates"].as_array().cloned().unwrap_or_default();let supported=states.iter().filter(|r|r["status"]=="supported").count();if states.len()>1&&supported>0{text.push_str(&format!(" {supported} of the {} conditions have affirmative source support.",states.len()));}}
 text
}
/// Only a real source change from this ordinary turn can prompt an
/// unsolicited conversational update. The new query uses precisely the
/// same bounded native conjunctive/alternative/count proof mechanism.
pub(super) fn observe(s:&mut Interaction,grant:&Value,budget:u64,cancel:&AtomicBool)->Result<(),String>{
 if !matches!(s.phase.as_str(),"done"|"blocked")||!s.knowledge.complete()||!registered_utterance(&s.source)||cancel.load(Ordering::Acquire){return Ok(());}
 let mut records=entries(s);let changes=changed_predicates(s);let current_utterance_is_mutation=matches!(s.meaning["act"].as_str(),Some("assert"|"rule"));
 if s.phase=="done"&&current_utterance_is_mutation&&!changes.is_empty()&&budget>0{
  let mut remaining=budget;let mut feedback=vec![];let mut evaluated=0;
  let revision=s.knowledge.revision.clone();
  for r in &mut records{if remaining<16||evaluated>=4||feedback.len()>=2||cancel.load(Ordering::Acquire){break;}if r["lastEvaluatedRevision"]==revision||r["originalSource"]==s.source||r["query"]["act"]!="scoped-quantified-query"&&r["query"]["exactNativeQueryScopeVerified"]!=true{continue;}
   let Some(queries)=read_atoms(r)else{continue;};if predicates(&queries).is_disjoint(&changes){continue;}let original_time:Option<i64>=decode(&r["originalTime"],"retained original conversational question time")?;
   let limit=remaining.min(4096);let local=json!({"work":limit,"memoryBytes":grant["memoryBytes"].as_u64().unwrap_or(64<<20).min(96<<20)});
   let exclusion=r["query"].get("excludedBinding").filter(|v|!v.is_null());
   let result=if r["query"]["act"]=="scoped-quantified-query"{
    match super::super::open_dialogue::evaluate_quantified_scopes(&s.knowledge,&r["query"]["readings"],original_time,None,&local,cancel){
     Ok(mut v)=>{v.as_object_mut().map(|m|m.remove("checkpoint"));json!({"complete":v["complete"],"progress":v["progress"],"answer":v})},Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)}
   }else{let Some(p)=r["query"]["act"].as_str().and_then(projection)else{continue;};match query::execute(&s.knowledge,&queries,original_time,None,&local,p,exclusion,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)}};
   let used=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);remaining=remaining.saturating_sub(used);evaluated+=1;experience(s,"language.revisit-conversational-purpose",used,(result["complete"]==true).then_some(true),Value::Null);
   if result["complete"]!=true{continue;}let Some(now)=outcome(&result["answer"])else{continue;};let before=r["lastOutcome"].clone();let mut roots=evidence_roots(&result["answer"]);if r["query"]["act"]=="scoped-quantified-query"{let actual=s.knowledge.bases.iter().flat_map(|f|f.sources.iter()).chain(s.knowledge.rules.iter().flat_map(|r|r.sources.iter())).cloned().collect::<BTreeSet<_>>();roots.retain(|id|actual.contains(id));}if roots.len()>256{continue;}
   if before!=now&&s.answers["conversationalEvidenceFeedback"]["priorQuerySource"]!=r["originalSource"]{
    let (response,realized)=if r["query"]["exactNativeQueryScopeVerified"]==true{corrected_question_response(s,r["originalText"].as_str().unwrap_or(""),&r["query"],&before,&result["answer"],&s.language,&local,cancel)?}else{(feedback_text(s,r,&before,&now),Value::Null)};let update=json!({"schema":"asterion.control.conversational-purpose-reassessment/1","originalQuestionSource":r["originalSource"],"originalQuestionText":r["originalText"],"originalQuery":r["query"],"priorAnswerOutcome":before,"currentAnswerOutcome":now,"currentActualQueryProof":result["answer"],"actualSemanticResponsePlan":realized,"originalTime":original_time,"currentSource":s.source,"currentKnowledgeRevision":revision,"sourceRoots":roots,"independentNativeQueryReplayed":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
    if serde_json::to_vec(&update).is_ok_and(|v|v.len()<=128<<10){s.responses.push(json!({"text":response,"basis":"grounded-conversation-purpose-reassessment"}));feedback.push(update);}
   }
   r["lastOutcome"]=now;r["proofRoots"]=json!(roots);r["lastEvaluatedRevision"]=json!(revision);*r=pin(r.clone())?;
  }
  if !feedback.is_empty(){s.answers["conversationPurposeUpdates"]=json!(feedback);}
 }
 for r in capture_compound(s)?{if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FOCUS]=r["queryIdentity"].clone();records.retain(|p|p["queryIdentity"]!=r["queryIdentity"]);records.insert(0,r);}
 if let Some(r)=capture(s)?{if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FOCUS]=r["queryIdentity"].clone();records.retain(|p|p["queryIdentity"]!=r["queryIdentity"]);records.insert(0,r);}
 records.truncate(MAX);write(s,&records);Ok(())
}
pub(super) fn carry(s:&Interaction,d:&mut Value){let r=entries(s);if !d.is_object(){if r.is_empty(){return;}*d=json!({});}if r.is_empty(){d.as_object_mut().map(|v|v.remove(FIELD));d.as_object_mut().map(|v|v.remove("sourceDialoguePurposeGraph"));}else{d["sourceDialoguePurposeGraph"]=json!({"purposes":r.iter().map(|v|&v["queryIdentity"]).collect::<Vec<_>>(),"relations":neighbors(&r),"worldFactsAsserted":false,"externalEffectsAuthorized":false});d[FIELD]=json!(r);if r.iter().any(|v|v["queryIdentity"]==s.discourse[FOCUS]){d[FOCUS]=s.discourse[FOCUS].clone();}if valid_selection(s,&r){d[EXPLAIN_SELECTION]=s.discourse[EXPLAIN_SELECTION].clone();}if matches!(s.phase.as_str(),"done"|"blocked")&&registered_utterance(&s.source){d[LAST_TURN]=json!(s.source);}}}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut roots=BTreeSet::new();for r in entries(s){roots.extend(r["meaningRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));roots.extend(r["proofRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}if let Some(source)=s.discourse[EXPLAIN_SELECTION]["source"].as_str().filter(|v|registered_utterance(v)){roots.insert(source.to_owned());}roots}
/// Revoking an earlier answer's proof never retains the withdrawn answer,
/// even if the original independently authored question remains legitimate.
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>,rules_removed:bool)->Value{
 let mut out=vec![];for mut r in entries(s){let mut meaning=r["meaningRoots"].as_array().into_iter().flatten().filter_map(Value::as_str);if meaning.any(|id|removed.contains(id)){continue;}let revoked=r["proofRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|id|removed.contains(id));
  if revoked||rules_removed{r["lastOutcome"]=Value::Null;r["proofRoots"]=json!([]);r["lastEvaluatedRevision"]=Value::Null;}if let Ok(record)=pin(r){out.push(record);}
 }json!(out)
}

/// A question is a semantic object, not the set of example witnesses that
/// happened to answer it. The follow-up can select its original object even
/// when an intervening topic replaced the ordinary entity focus.
fn comparable(text:&str)->String{
 text.split_whitespace().map(|w|w.trim_matches(|c:char|!c.is_alphanumeric()).to_lowercase()).filter(|w|!w.is_empty()).collect::<Vec<_>>().join(" ")
}
fn valid_selection(s:&Interaction,records:&[Value])->bool{
 let selection=&s.discourse[EXPLAIN_SELECTION];
 registered(&selection["source"])&&selection["ids"].as_array().is_some_and(|ids|{
  (2..=MAX).contains(&ids.len())&&ids.iter().all(|id|records.iter().any(|r|&r["queryIdentity"]==id))
 })
}
fn choose(s:&mut Interaction,r:&Value)->Result<(),String>{
 let mut meaning=r["query"].clone();
 if meaning["act"]=="scoped-quantified-query"{meaning.as_object_mut().map(|m|m.remove("atoms"));}
 if meaning["excludedBinding"].is_null(){meaning.as_object_mut().unwrap().remove("excludedBinding");}
 meaning["explain"]=json!(true);meaning["composition"]=json!("relational-discourse/1");
 meaning["purposeExplanation"]=json!({"queryIdentity":r["queryIdentity"],"originalSource":r["originalSource"],"originalText":r["originalText"],"originalTime":r["originalTime"],"previousOutcome":r["lastOutcome"],"previousKnowledgeRevision":r["lastEvaluatedRevision"],"meaningRoots":r["meaningRoots"],"originalQueryPreserved":true,"readOnly":true});
 s.discourse[FOCUS]=r["queryIdentity"].clone();s.discourse.as_object_mut().map(|o|o.remove(EXPLAIN_SELECTION));
 s.interpretations=json!([{"meaning":meaning,"utteranceSource":s.source,"priorSource":r["originalSource"],"independentComposition":"source-purpose-replay/1"}]);
 s.meaning=meaning;s.language="en".into();s.phase="reason".into();s.blocker=Value::Null;
 experience(s,"language.explanation-purpose-selection",1,Some(true),Value::Null);Ok(())
}
fn select_or_ask(s:&mut Interaction,records:&[Value])->Result<bool,String>{
 if records.is_empty(){return Ok(false);}
 if records.len()==1{choose(s,&records[0])?;return Ok(true);}
 let questions=records.iter().enumerate().map(|(i,r)|format!("{}. {}",i+1,r["originalText"].as_str().unwrap_or_default())).collect::<Vec<_>>();
 s.discourse[EXPLAIN_SELECTION]=json!({"source":s.source,"ids":records.iter().map(|r|&r["queryIdentity"]).collect::<Vec<_>>()});
 s.responses.push(json!({"text":format!("Which earlier question would you like me to explain?\n{}",questions.join("\n")),"state":"clarification"}));
 reject(s,"explanation-purpose-selection",json!({"options":records.iter().map(|r|&r["originalText"]).collect::<Vec<_>>(),"originalQueryPreserved":true}));Ok(true)
}
pub(super) fn explanation_first(s:&mut Interaction)->Result<bool,String>{
 if !matches!(s.language.as_str(),"en"|"auto"){return Ok(false);}
 let text=comparable(&s.text);let records=entries(s).into_iter().filter(|r|r["originalTime"]==json!(s.time)).collect::<Vec<_>>();
 if records.is_empty(){return Ok(false);}
 if valid_selection(s,&records){
  let ids=s.discourse[EXPLAIN_SELECTION]["ids"].as_array().unwrap().clone();
  let options=ids.iter().filter_map(|id|records.iter().find(|r|&r["queryIdentity"]==id).cloned()).collect::<Vec<_>>();
  let ordinal=text.strip_prefix("option ").unwrap_or(&text).parse::<usize>().ok().and_then(|n|n.checked_sub(1)).or_else(||match text.as_str(){"the first one"|"first"=>Some(0),"the second one"|"second"=>Some(1),"the third one"|"third"=>Some(2),_=>None});
  if let Some(record)=ordinal.and_then(|i|options.get(i)){choose(s,record)?;return Ok(true);}
  let matching=options.into_iter().filter(|r|comparable(r["originalText"].as_str().unwrap_or_default())==text).collect::<Vec<_>>();
  if !matching.is_empty(){return select_or_ask(s,&matching);}
 }
 // Explicit mention of the original question can recall its scope without
 // requiring the older facts or answer witnesses to still be true.
 let reference=["explain your answer to ","explain the answer to ","explain why you answered ","explain the earlier question ","explain ","why did you answer ","why did you say "].iter().find_map(|p|text.strip_prefix(p));
 if let Some(reference)=reference{
  let candidates=records.iter().filter(|r|comparable(r["originalText"].as_str().unwrap_or_default())==reference).cloned().collect::<Vec<_>>();
  if !candidates.is_empty(){return select_or_ask(s,&candidates);}
 }
 let earlier=matches!(text.as_str(),"explain your earlier answer"|"explain your previous answer"|"explain the earlier answer"|"explain the previous answer"|"explain the earlier question"|"why did you answer that earlier"|"why did you say that earlier");
 if earlier{return select_or_ask(s,&records);}
 let bare=matches!(text.as_str(),"why"|"why is that"|"how do you know"|"how do you know that"|"explain that"|"explain your answer");
 if !bare||s.discourse["lastConditionalQuery"].is_object(){return Ok(false);}
 let direct=records.iter().filter(|r|r["originalSource"]==s.discourse[LAST_TURN]||r["originalSource"]==s.discourse["source"]&&s.discourse[LAST_TURN].is_null()||r["queryIdentity"]==s.discourse[FOCUS]&&s.discourse["meaning"]["purposeExplanation"]["queryIdentity"]==r["queryIdentity"]).cloned().collect::<Vec<_>>();
 if !direct.is_empty(){return select_or_ask(s,&direct);}

 Ok(false)
}
/// The current scoped result remains independent of the old answer. The
/// summary explains the operation, records changed evidence, and explicitly
/// distinguishes a proof of an entire conjunction from partial support.
pub(super) fn explanation_summary(s:&Interaction)->Option<String>{
 let context=&s.meaning["purposeExplanation"];if !context.is_object(){return None;}
 let original=context["originalText"].as_str()?;let current=outcome(&s.answers)?;
 let mut text=format!("For your earlier question, “{original}”:");
 let previous=&context["previousOutcome"];
 if previous.is_object()&&previous!=&current{text.push_str(" The evidence has changed since my last retained evaluation.");}
 match s.meaning["act"].as_str(){
  Some("count-query")=>{
   if let Some(count)=current["aggregate"]["count"].as_u64(){text.push_str(&format!(" I found {count} distinct verified matches. Repeated proofs of a match are counted only once; this is not a claim that no other matches exist."));}
   else{text.push_str(" The current evidence does not establish a verified count.");}
  },
  Some("alternative-query")=>{let supported=s.answers["alternativesSupported"].as_u64().unwrap_or(0);let refuted=s.answers["alternativesRefuted"].as_u64().unwrap_or(0);let total=s.answers["alternatives"].as_array().map(Vec::len).unwrap_or(0);
   text.push_str(&format!(" Of {total} alternatives, {supported} are supported and {refuted} explicitly refuted. Unsupported alternatives are not necessarily false."));}
  _=>{
   match current["status"].as_str(){Some("supported")=>{let n=current["supportedBindings"].as_array().map(Vec::len).unwrap_or(0);text.push_str(if n>1{" These conclusions satisfy the original conditions together, with the same bindings in each match."}else{" The evidence satisfies the original conditions together."});},Some("refuted")=>text.push_str(" Explicit contrary evidence prevents the original conclusion."),Some("inconsistent")=>text.push_str(" The evidence conflicts; I cannot establish a consistent conclusion."),_=>text.push_str(" The current evidence does not establish the whole conclusion. Individual matching premises do not show that they hold together.")};
  }
 }
 if !s.meaning["excludedBinding"].is_null(){text.push_str(" The original exclusions still apply.");}
 Some(text)
}

/// Re-enter the actual original native question from the shared thought
/// context, preserving projection, exclusions, original temporal scope and
/// original evidence identity rather than inventing a new query.
pub(super) fn resume_identity(s:&mut Interaction,identity:&str,explain:bool,requested_language:&str,source_witness:&Value)->Result<bool,String>{
 let Some(r)=entries(s).into_iter().find(|r|r["queryIdentity"]==identity)else{return Ok(false);};
 let time:Option<i64>=decode(&r["originalTime"],"retained original query time")?;s.time=time;
 if explain{
  choose(s,&r)?;s.language=requested_language.to_owned();s.meaning["requestedResponseLanguage"]=json!(requested_language);
 }else{
  let mut meaning=r["query"].clone();if meaning["act"]=="scoped-quantified-query"{meaning.as_object_mut().map(|m|m.remove("atoms"));}
  if meaning["excludedBinding"].is_null(){meaning.as_object_mut().map(|m|m.remove("excludedBinding"));}
  meaning["sharedIntentReplay"]=json!({"queryIdentity":identity,"originalSource":r["originalSource"],"originalText":r["originalText"],"originalTime":r["originalTime"],"meaningRoots":r["meaningRoots"],"previousOutcome":r["lastOutcome"],"originalQueryPreserved":true});
  s.meaning=meaning;s.language=r["originalLanguage"].as_str().filter(|v|*v!="auto").unwrap_or(requested_language).to_owned();s.phase="interpret".into();s.pending=None;s.blocker=Value::Null;
 }
 s.meaning["selectedIntentIdentity"]=json!(identity);s.meaning["contextualResumeWitness"]=source_witness.clone();s.meaning["requestedResponseLanguage"]=json!(requested_language);
 s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"retainedOriginalQuestionSource":r["originalSource"],"sourceMeaningReplayed":true}]);Ok(true)
}
/// Read an exact original semantic question for an isolated hypothetical
/// follow-up. No stored outcome or assumption is promoted to a new fact.
pub(super) fn query_identity(s:&Interaction,identity:&str)->Option<Value>{entries(s).into_iter().find(|r|r["queryIdentity"]==identity)}
