//! Sustained evidence-seeking dialogue. Connect the native abductive engine's
//! actual source-rule alternatives to natural missing-observation requests,
//! then revisit the original query when a later ordinary assertion supplies
//! that evidence. No hypothesis becomes a fact; no external action occurs.
use super::*;
const FIELD:&str="activeSourceInvestigation";const SCHEMA:&str="asterion.control.source-evidence-dialogue/1";
fn actual_rule(s:&Interaction,rule:&Rule)->bool{!rule.epistemic.conditional()&&!rule.sources.is_empty()&&s.knowledge.rules.iter().any(|r|r.id==rule.id)}
pub(super) fn should_investigate(s:&Interaction)->bool{
 if s.language!="en"||s.meaning["act"]!="query"||s.answers["status"]!="unknown"||s.answers["closureComplete"]!=true||!registered_utterance(&s.source){return false;}
 let Ok(rows)=atoms(&s.meaning)else{return false;};let [goal]=rows.as_slice()else{return false;};if goal.validate(true).is_err(){return false;}
 s.knowledge.rules.iter().any(|r|actual_rule(s,r)&&semantic::unify_atom(&r.conclusion,goal,&mut Bindings::new()).unwrap_or(false))
}
fn identities(row:&Value,field:&str)->BTreeSet<String>{row[field].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn selected_alternatives(s:&Interaction,goal:&Atom)->Vec<Value>{
 let mut rows=vec![];let mut unique=BTreeSet::new();
 for row in s.answers["hypotheses"].as_array().into_iter().flatten(){
  let rules=identities(row,"rules");if rules.is_empty()||rules.iter().any(|id|!s.knowledge.rules.iter().any(|r|r.id==*id&&actual_rule(s,r))){continue;}
  let Ok(mut assumptions)=decode::<Vec<Atom>>(&row["assumptions"],"source evidence inquiry alternatives")else{continue;};
  if assumptions.is_empty()||assumptions.iter().any(|a|a==goal||a.validate(true).is_err()){continue;}
  assumptions.sort_by_key(Atom::key);assumptions.dedup();let key=assumptions.iter().map(Atom::key).collect::<Vec<_>>();
  if !unique.insert(key){continue;}
  rows.push(json!({"assumptions":assumptions,"ruleIds":rules,"sources":row["sources"],"supportSources":row["supportSources"],"constraintSources":row["constraintSources"],"scope":row["valid"],"established":false}));
 }
 rows.sort_by(|a,b|a["assumptions"].as_array().map(Vec::len).cmp(&b["assumptions"].as_array().map(Vec::len)).then(a.to_string().cmp(&b.to_string())));let minimum=rows.first().and_then(|r|r["assumptions"].as_array()).map(Vec::len).unwrap_or(0);rows.retain(|r|r["assumptions"].as_array().is_some_and(|v|v.len()==minimum));rows.truncate(12);rows
}
fn candidate(rows:&[Value])->Option<(Atom,usize,usize)>{
 let mut counts=BTreeMap::<String,(Atom,usize)>::new();for row in rows{for v in row["assumptions"].as_array().into_iter().flatten(){if let Ok(atom)=decode::<Atom>(v,"missing observation"){counts.entry(atom.key()).or_insert((atom,0)).1+=1;}}}
 let n=rows.len();let (_, (atom,count))=counts.into_iter().max_by_key(|(_,(_,count))|((*count).min(n.saturating_sub(*count)),*count))?;Some((atom,count,n))
}
fn natural(s:&Interaction,atom:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Option<String>,String>{
 if atom.arguments.get(1).is_some_and(|v|v.get("proposition").is_some()){open_dialogue::render_scoped_atom(s,&json!(atom),grant,cancel)}else{realize_scoped_leaf(s,&json!(atom),grant,cancel)}
}
pub(super) fn complete(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if s.answers["hypothesesAreFacts"]!=false||!should_investigate(s){return Ok(false);}let goal=atoms(&s.meaning)?.remove(0);let rows=selected_alternatives(s,&goal);let Some((need,count,total))=candidate(&rows)else{return Ok(false);};
 let Some(goal_text)=natural(s,&goal,grant,cancel)?else{return Ok(false);};let Some(need_text)=natural(s,&need,grant,cancel)?else{return Ok(false);};
 let roots=rows.iter().flat_map(|r|identities(r,"sources")).collect::<BTreeSet<_>>();
 let record=json!({"schema":SCHEMA,"querySource":s.source,"goal":goal,"goalSurface":goal_text,"alternatives":rows,"candidateObservation":need,"candidateSurface":need_text,"candidateInAlternatives":count,"alternativesConsidered":total,"originalKnowledgeRevision":s.knowledge.revision,"sourceRoots":roots,"status":"awaiting-independent-observation","requestedTime":s.time,"hypothesesAreFacts":false,"externalEffectsAuthorized":false});
 s.discourse[FIELD]=record.clone();s.answers["conversationalEvidenceInquiry"]=record;
 let question=need_text.trim_end_matches(['.','!','?']);
 s.responses.push(json!({"text":format!("I can't establish this yet: {goal_text} I found {total} source-rule {} that could account for it. To move forward, can you establish whether this is true: {question}?",if total==1{"explanation"}else{"explanations"}),"basis":SCHEMA}));
 s.pending=None;s.phase="done".into();s.blocker=Value::Null;experience(s,"semantic.conversational-evidence-inquiry",1,Some(true),Value::Null);Ok(true)
}
pub(super) fn observe(s:&mut Interaction,budget:usize,cancel:&AtomicBool)->Result<(),String>{
 if budget<1||cancel.load(Ordering::Acquire)||s.phase!="done"||s.meaning["act"]!="assert"||s.answers["status"]!="supported"||s.answers["closureComplete"]!=true||!s.knowledge.complete(){return Ok(());}
 let prior=s.discourse[FIELD].clone();if prior["schema"]!=SCHEMA||prior["status"]!="awaiting-independent-observation"||prior["requestedTime"]!=json!(s.time)||prior["querySource"]==s.source{return Ok(());}
 let needed=decode::<Atom>(&prior["candidateObservation"],"prior evidence inquiry")?;let goal=decode::<Atom>(&prior["goal"],"prior investigation goal")?;
 let current=atoms(&s.meaning)?;let Some(observation)=current.iter().find(|a|**a==needed||**a==needed.opposite())else{return Ok(());};
 if s.knowledge.beliefs.len()>budget.saturating_mul(4){return Ok(());} // bounded optional automatic replay
 let witnesses=s.knowledge.bases.iter().filter(|f|f.atom==*observation&&f.sources.contains(&s.source)&&!f.epistemic.conditional()&&f.valid.contains(s.time)).map(|f|json!({"fact":f.id,"sources":f.sources,"atom":f.atom})).collect::<Vec<_>>();if witnesses.is_empty(){return Ok(());}
 let result=s.knowledge.query(&goal,s.time)?;if result["closureComplete"]!=true{return Ok(());}
 let state=result["status"].as_str().unwrap_or("unknown");let sentence=prior["goalSurface"].as_str().unwrap_or("the previously investigated relationship");
 let text=match state{"supported"=>format!("That supplies evidence for the earlier question. I can now establish: {sentence}"),"refuted"=>"That observation lets me resolve the earlier question in the negative.".into(),"inconsistent"=>"The new observation leaves conflicting evidence for the earlier question.".into(),_ if observation.negative!=needed.negative=>"That observation rules out the proposed missing condition. The earlier conclusion is still not established.".into(),_=>"That supplies the requested missing observation, but the earlier conclusion is still not established.".into()};
 let receipt=json!({"schema":SCHEMA,"priorQuerySource":prior["querySource"],"originalGoal":goal,"newObservation":observation,"newWitnesses":witnesses,"currentKnowledgeRevision":s.knowledge.revision,"replayedQuery":result,"newSource":s.source,"hypothesesAreFacts":false,"externalEffectsAuthorized":false});
 s.answers["conversationalEvidenceFeedback"]=receipt.clone();s.responses.push(json!({"text":text,"basis":SCHEMA}));s.discourse[FIELD]["status"]=json!(if state=="supported"||state=="refuted"{"resolved-by-new-source-evidence"}else{"reassessment-needed"});s.discourse[FIELD]["lastFeedback"]=receipt;Ok(())
}

fn source_roots(v:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();fn walk(v:&Value,o:&mut BTreeSet<String>){match v{Value::Object(m)=>for(k,v)in m{if matches!(k.as_str(),"source"|"newSource"|"priorQuerySource"|"querySource"){if let Some(s)=v.as_str(){o.insert(s.into());}}else if matches!(k.as_str(),"sources"|"sourceRoots"|"supportSources"|"constraintSources"){o.extend(v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}else{walk(v,o);}},Value::Array(a)=>for v in a{walk(v,o)},_=>{}}}walk(v,&mut out);out}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{source_roots(&s.discourse[FIELD])}
pub(super) fn retained_after_retraction(s:&Interaction,removed:&BTreeSet<String>)->Value{let mut record=s.discourse[FIELD].clone();if record["schema"]!=SCHEMA{return Value::Null;}let mut original=record.clone();if let Some(m)=original.as_object_mut(){m.remove("lastFeedback");}if !source_roots(&original).is_disjoint(removed){return Value::Null;}if !source_roots(&record["lastFeedback"]).is_disjoint(removed){if let Some(m)=record.as_object_mut(){m.remove("lastFeedback");}record["status"]=json!("awaiting-independent-observation");}record}
