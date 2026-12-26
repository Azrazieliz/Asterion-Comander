//! A general read-only conversational purpose graph. The product remembers
//! its *questions*, not just the most recent noun or a cached answer.
//! When new owner-attributed evidence changes a previous answer, revisit
//! the original semantic query in the actual native proof engine. Never
//! count absence as false, replay a work command, or restore revoked data.
use super::*;
use super::super::query::{self,Projection};
const FIELD:&str="sourceDialoguePurposes";
const FOCUS:&str="activeSourceDialoguePurpose";
const SCHEMA:&str="asterion.control.grounded-conversation-purpose/1";
const MAX:usize=12;
fn projection(act:&str)->Option<Projection>{match act{"query"=>Some(Projection::Bindings),"count-query"=>Some(Projection::DistinctCount),"alternative-query"=>Some(Projection::GroundedAlternatives),_=>None}}
fn seal(r:&Value)->Result<String,String>{let mut a=r.clone();if let Some(o)=a.as_object_mut(){o.remove("digest");}digest("control.conversation-purpose",&a)}
fn pin(mut r:Value)->Result<Value,String>{r["digest"]=json!(seal(&r)?);Ok(r)}
fn registered(v:&Value)->bool{v.as_str().is_some_and(registered_utterance)}
fn evidence_roots(v:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();fn walk(v:&Value,o:&mut BTreeSet<String>){match v{Value::Object(m)=>for(k,v)in m{if matches!(k.as_str(),"sources"|"sourceRoots"|"supportSources"|"constraintSources"|"referenceSources"){o.extend(v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}else{walk(v,o)}},Value::Array(a)=>for v in a{walk(v,o)},_=>{}}}walk(v,&mut out);out}
fn read_atoms(r:&Value)->Option<Vec<Atom>>{let a=decode::<Vec<Atom>>(&r["query"]["atoms"],"conversation purpose query").ok()?;if a.is_empty()||a.len()>8||a.iter().any(|q|q.validate(false).is_err()){return None;}Some(a)}
fn valid(r:&Value)->bool{
 if r["schema"]!=SCHEMA||!registered(&r["originalSource"])||r["originalText"].as_str().is_none_or(|v|v.is_empty()||v.len()>4096)||r["digest"].as_str()!=seal(r).ok().as_deref()||r["query"]["act"].as_str().and_then(projection).is_none()||read_atoms(r).is_none(){return false;}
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
 let status=a["status"].as_str()?;if !matches!(status,"supported"|"refuted"|"inconsistent"|"conditional"|"unknown")||a["closureComplete"]!=true||a["absenceIsFalse"]!=false||a["reviewedSourceQuery"].is_object(){return None;}
 let conjuncts=a["conjuncts"].as_array().or_else(||a["alternatives"].as_array())?;if !(1..=8).contains(&conjuncts.len()){return None;}
 let mut states=vec![];for c in conjuncts{let state=c["status"].as_str()?;if !matches!(state,"supported"|"refuted"|"inconsistent"|"conditional"|"unknown"|"bindings"){return None;}let positive=tuples(&c["positive"])?;let negative=tuples(&c["negative"])?;let conditional=tuples(&c["conditional"])?;states.push(json!({"status":state,"positiveBindings":positive,"negativeBindings":negative,"conditionalBindings":conditional}));}
 Some(json!({"status":status,"conjunctStates":states,"supportedBindings":tuples(&a["solutions"])?,"conflictingBindings":tuples(&a["conflicts"])?,"aggregate":a["aggregate"],"absenceIsFalse":false}))
}
fn capture(s:&Interaction)->Result<Option<Value>,String>{
 if !s.knowledge.complete()||s.phase!="done"||!registered_utterance(&s.source)||s.text.is_empty()||s.text.len()>4096||read_only_context(&s.meaning)||s.meaning["clarifiedBy"].is_object()||s.answers["reviewedSourceQuery"].is_object(){return Ok(None);}
 let Some(act)=s.meaning["act"].as_str().filter(|v|projection(v).is_some())else{return Ok(None);};let Some(previous)=outcome(&s.answers)else{return Ok(None);};let queries=atoms(&s.meaning)?;if queries.is_empty()||queries.len()>8||queries.iter().any(|q|q.validate(false).is_err()){return Ok(None);}
 query::validate_exclusion(&queries,s.meaning.get("excludedBinding"))?;
 let query=json!({"act":act,"atoms":queries,"excludedBinding":s.meaning["excludedBinding"]});let key=digest("control.dialogue-purpose-query",&json!([query,s.time]))?;
 let mut roots=BTreeSet::from([s.source.clone()]);roots.extend(evidence_roots(&s.meaning));roots.extend(super::grounded_reference_sources(s));if let Some(source)=s.discourse["source"].as_str().filter(|v|registered_utterance(v)){roots.insert(source.to_owned());}if roots.len()>96{return Ok(None);}
 let proven=evidence_roots(&s.answers);if proven.len()>256{return Ok(None);}
 let record=pin(json!({"schema":SCHEMA,"queryIdentity":key,"originalSource":s.source,"originalText":s.text,"originalLanguage":s.language,"originalTime":s.time,"query":query,"meaningRoots":roots,"proofRoots":proven,"lastOutcome":previous,"lastEvaluatedRevision":s.knowledge.revision,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))?;
 Ok(valid(&record).then_some(record))
}
fn predicates(a:&[Atom])->BTreeSet<(String,usize)>{a.iter().map(|q|(q.predicate.clone(),q.arguments.len())).collect()}
fn affected_predicates(s:&Interaction,mut changed:BTreeSet<(String,usize)>)->BTreeSet<(String,usize)>{
 for _ in 0..64{let mut next=changed.clone();for r in &s.knowledge.rules{if r.premises.iter().any(|a|changed.contains(&(a.predicate.clone(),a.arguments.len()))){next.insert((r.conclusion.predicate.clone(),r.conclusion.arguments.len()));}}if next==changed||next.len()>256{break;}changed=next;}changed
}
fn changed_predicates(s:&Interaction)->BTreeSet<(String,usize)>{
 let mut changed=s.knowledge.bases.iter().filter(|f|f.sources.contains(&s.source)&&f.valid.contains(s.time)).map(|f|(f.atom.predicate.clone(),f.atom.arguments.len())).collect::<BTreeSet<_>>();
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
 if before!=status||old.is_null(){let answer=match status{"supported"=>" The available evidence now supports it.","refuted"=>" The current evidence explicitly contradicts it.","inconsistent"=>" There is now conflicting evidence; I can't establish a consistent answer.","conditional"=>" The relationship is only conditionally evidenced.","_"=>" The conclusion is not established by the current evidence."};text.push_str(answer);}else if old["supportedBindings"]!=next["supportedBindings"]{text.push_str(" The supported matches have changed.");}else if old["aggregate"]!=next["aggregate"]{text.push_str(" The supported count has changed.");}else{text.push_str(" Some parts of the question now have different support; the overall conclusion is unchanged.");}
 if let Some(n)=next["aggregate"]["count"].as_u64(){text.push_str(&format!(" Verified matches: {n}."));}else if status=="supported"{let labels=binding_labels(s,next);if !labels.is_empty(){text.push_str(&format!(" Current supported values: {}.",labels.join("; ")));}}
 if status=="unknown"||status=="conditional"||status=="inconsistent"{let states=next["conjunctStates"].as_array().cloned().unwrap_or_default();let supported=states.iter().filter(|r|r["status"]=="supported").count();if states.len()>1&&supported>0{text.push_str(&format!(" {supported} of the {} conditions have affirmative source support.",states.len()));}}
 text
}
/// Only a real source change from this ordinary turn can prompt an
/// unsolicited conversational update. The new query uses precisely the
/// same bounded native conjunctive/alternative/count proof mechanism.
pub(super) fn observe(s:&mut Interaction,grant:&Value,budget:u64,cancel:&AtomicBool)->Result<(),String>{
 if s.phase!="done"||!s.knowledge.complete()||!registered_utterance(&s.source)||cancel.load(Ordering::Acquire){return Ok(());}
 let mut records=entries(s);let changes=changed_predicates(s);let current_utterance_is_mutation=matches!(s.meaning["act"].as_str(),Some("assert"|"rule"));
 if current_utterance_is_mutation&&!changes.is_empty()&&s.language=="en"&&budget>0{
  let mut remaining=budget;let mut feedback=vec![];let mut evaluated=0;
  let revision=s.knowledge.revision.clone();
  for r in &mut records{if remaining<16||evaluated>=4||feedback.len()>=2||cancel.load(Ordering::Acquire){break;}if r["lastEvaluatedRevision"]==revision||r["originalTime"]!=json!(s.time)||r["originalSource"]==s.source{continue;}
   let Some(queries)=read_atoms(r)else{continue;};if predicates(&queries).is_disjoint(&changes){continue;}let Some(p)=r["query"]["act"].as_str().and_then(projection)else{continue;};
   let limit=remaining.min(4096);let local=json!({"work":limit,"memoryBytes":grant["memoryBytes"].as_u64().unwrap_or(64<<20).min(96<<20)});
   let exclusion=r["query"].get("excludedBinding").filter(|v|!v.is_null());let result=match query::execute(&s.knowledge,&queries,s.time,None,&local,p,exclusion,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};
   let used=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);remaining=remaining.saturating_sub(used);evaluated+=1;experience(s,"language.revisit-conversational-purpose",used,(result["complete"]==true).then_some(true),Value::Null);
   if result["complete"]!=true{continue;}let Some(now)=outcome(&result["answer"])else{continue;};let before=r["lastOutcome"].clone();let roots=evidence_roots(&result["answer"]);if roots.len()>256{continue;}
   if before!=now&&s.answers["conversationalEvidenceFeedback"]["priorQuerySource"]!=r["originalSource"]{
    let response=feedback_text(s,r,&before,&now);let update=json!({"schema":"asterion.control.conversational-purpose-reassessment/1","originalQuestionSource":r["originalSource"],"originalQuestionText":r["originalText"],"originalQuery":r["query"],"priorAnswerOutcome":before,"currentAnswerOutcome":now,"currentActualQueryProof":result["answer"],"originalTime":s.time,"currentSource":s.source,"currentKnowledgeRevision":revision,"sourceRoots":roots,"independentNativeQueryReplayed":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
    if serde_json::to_vec(&update).is_ok_and(|v|v.len()<=128<<10){s.responses.push(json!({"text":response,"basis":"grounded-conversation-purpose-reassessment"}));feedback.push(update);}
   }
   r["lastOutcome"]=now;r["proofRoots"]=json!(roots);r["lastEvaluatedRevision"]=json!(revision);*r=pin(r.clone())?;
  }
  if !feedback.is_empty(){s.answers["conversationPurposeUpdates"]=json!(feedback);}
 }
 if let Some(r)=capture(s)?{records.retain(|p|p["queryIdentity"]!=r["queryIdentity"]);records.insert(0,r);}
 records.truncate(MAX);write(s,&records);Ok(())
}
pub(super) fn carry(s:&Interaction,d:&mut Value){let r=entries(s);if !d.is_object(){if r.is_empty(){return;}*d=json!({});}if r.is_empty(){d.as_object_mut().map(|v|v.remove(FIELD));d.as_object_mut().map(|v|v.remove("sourceDialoguePurposeGraph"));}else{d["sourceDialoguePurposeGraph"]=json!({"purposes":r.iter().map(|v|&v["queryIdentity"]).collect::<Vec<_>>(),"relations":neighbors(&r),"worldFactsAsserted":false,"externalEffectsAuthorized":false});d[FIELD]=json!(r);}}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut roots=BTreeSet::new();for r in entries(s){roots.extend(r["meaningRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));roots.extend(r["proofRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}roots}
/// Revoking an earlier answer's proof never retains the withdrawn answer,
/// even if the original independently authored question remains legitimate.
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>,rules_removed:bool)->Value{
 let mut out=vec![];for mut r in entries(s){let mut meaning=r["meaningRoots"].as_array().into_iter().flatten().filter_map(Value::as_str);if meaning.any(|id|removed.contains(id)){continue;}let revoked=r["proofRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|id|removed.contains(id));
  if revoked||rules_removed{r["lastOutcome"]=Value::Null;r["proofRoots"]=json!([]);r["lastEvaluatedRevision"]=Value::Null;}if let Ok(record)=pin(r){out.push(record);}
 }json!(out)
}
