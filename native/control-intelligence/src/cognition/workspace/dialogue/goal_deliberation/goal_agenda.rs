//! Source-grounded, revisable conversational intent graph. Independent goals
//! survive topic changes; each revised conjunction retains its own original
//! components. Observed progress is evidence, not execution permission.
use super::*;
const CATALOG:&str="sourceGoalAgenda";
const SELECT:&str="pendingSourceGoalSelection";
const MAX:usize=8;
const VERSION:&str="asterion.control.source-goal-agenda/1";
fn normalized(text:&str)->String{text.split_whitespace().map(|w|w.trim_matches(|c:char|!c.is_alphanumeric()).to_lowercase()).filter(|v|!v.is_empty()).collect::<Vec<_>>().join(" ")}
fn identity(r:&Value)->&Value{r.get("agendaIdentity").filter(|v|v.is_string()).unwrap_or(&r["agendaIdentitySource"])}
fn registered(v:&Value)->bool{v.as_str().is_some_and(registered_utterance)}
fn goal_atoms(v:&Value)->Option<Vec<Atom>>{let atoms=decode::<Vec<Atom>>(v,"retained goal atoms").ok()?;(!atoms.is_empty()&&atoms.len()<=12&&atoms.iter().all(|a|a.validate(true).is_ok())).then_some(atoms)}
fn component(source:&str,text:&str,atoms:&[Atom],evidence:Value,span:Value)->Value{json!({"source":source,"text":text,"atoms":atoms,"originalStructuralEvidence":evidence,"originalSourceByteSpan":span})}
fn valid_component(v:&Value)->bool{
 registered(&v["source"])&&v["text"].as_str().is_some_and(|s|!s.is_empty()&&s.len()<=4096)&&goal_atoms(&v["atoms"]).is_some()&&v["originalStructuralEvidence"].is_object()
}
fn collect_atoms(components:&[Value])->Option<Vec<Atom>>{
 let mut atoms=vec![];let mut keys=BTreeSet::new();
 for c in components{if !valid_component(c){return None;}for a in goal_atoms(&c["atoms"])?{
  if keys.insert(a.key()){atoms.push(a);}
 }}
 (!atoms.is_empty()&&atoms.len()<=12).then_some(atoms)
}
fn valid_record(r:&Value)->bool{
 if r["schema"]!=SCHEMA||r["agendaSchema"]!=VERSION||!registered(&r["goalSource"])||!registered(&r["agendaIdentitySource"])||r["externalEffectsAuthorized"]!=false{return false;}
 let Some(components)=r["goalComponents"].as_array().filter(|v|(1..=MAX).contains(&v.len()))else{return false;};
 let Some(atoms)=collect_atoms(components)else{return false;};json!(atoms)==r["goals"]&&serde_json::to_vec(r).is_ok_and(|v|v.len()<=160<<10)
}
fn entries(s:&Interaction)->Vec<Value>{
 let mut rows=s.discourse[CATALOG].as_array().into_iter().flatten().filter(|r|valid_record(r)).take(MAX).cloned().collect::<Vec<_>>();
 // Import the previous single-goal form instead of losing already retained
 // original objectives on the first new-version conversation.
 let old=&s.discourse[FIELD];
 if rows.is_empty()&&old["schema"]==SCHEMA&&registered(&old["goalSource"]){
  if let Some(atoms)=goal_atoms(&old["goals"]){if let Some(raw)=old["originalGoalEvidence"]["sourceGoalText"].as_str().filter(|t|!t.is_empty()){
   let mut imported=old.clone();imported["agendaSchema"]=json!(VERSION);imported["agendaIdentitySource"]=old["goalSource"].clone();imported["goalComponents"]=json!([component(old["goalSource"].as_str().unwrap(),raw,&atoms,old["originalGoalEvidence"].clone(),json!([0,raw.len()]))]);
   if valid_record(&imported){rows.push(imported);}
  }}
 }
 rows
}
/// Discover actual reuse relationships between independently authored goals.
/// A shared argument is a contextual link only; a prerequisite relationship
/// is only shown when the earlier native proof route contains that condition.
fn graph(rows:&[Value])->Value{
 let mut relations=vec![];
 for i in 0..rows.len(){for j in i+1..rows.len(){
  let(Some(a),Some(b))=(goal_atoms(&rows[i]["goals"]),goal_atoms(&rows[j]["goals"]))else{continue;};
  let aa=a.iter().map(Atom::key).collect::<BTreeSet<_>>();let bb=b.iter().map(Atom::key).collect::<BTreeSet<_>>();
  let common=aa.intersection(&bb).cloned().collect::<Vec<_>>();
  if !common.is_empty(){relations.push(json!({"from":identity(&rows[i]),"to":identity(&rows[j]),"kind":"shared-goal-condition","conditionKeys":common}));}
  for (from,to,keys) in [(i,j,&aa),(j,i,&bb)]{
   let prerequisites=rows[to]["alternatives"].as_array().into_iter().flatten().filter(|v|v["sourceProofGraph"]["independentProofVerified"]==true).flat_map(|v|goal_atoms(&v["unobservedPrerequisites"]).unwrap_or_default()).map(|a|a.key()).collect::<BTreeSet<_>>();
   let linked=keys.intersection(&prerequisites).cloned().collect::<Vec<_>>();
   if !linked.is_empty(){relations.push(json!({"from":identity(&rows[from]),"to":identity(&rows[to]),"kind":"target-matches-prior-verified-route-prerequisite","conditionKeys":linked,"routeRevision":rows[to]["knowledgeRevision"],"actualActionDependencyEstablished":false}));}
  }
 }}
 json!({"schema":VERSION,"goals":rows.iter().map(identity).collect::<Vec<_>>(),"relations":relations,"worldFactsAsserted":false,"externalEffectsAuthorized":false})
}
fn write(s:&mut Interaction,rows:&[Value]){if !s.discourse.is_object(){s.discourse=json!({});}s.discourse["sourceGoalAgendaGraph"]=graph(rows);s.discourse[CATALOG]=json!(rows);}
fn label(r:&Value)->String{r["goalComponents"].as_array().into_iter().flatten().filter_map(|c|c["text"].as_str()).collect::<Vec<_>>().join(" + ")}
fn meaning(goals:&[Atom],components:Vec<Value>,source:Value,identity:Value,revision:&str,from:Value)->Value{
 json!({"act":"goal-deliberation","composition":SCHEMA,"atoms":goals,"goalSource":source,"agendaIdentitySource":identity,"goalComponents":components,"originalGoalEvidence":{"schema":VERSION,"operation":revision,"originalComponents":components,"priorGoalSource":from,"actualGoalReadingPreserved":true},"planningIsReadOnly":true,"externalEffectsAuthorized":false,"worldFactsAsserted":false})
}
pub(super) fn new_meaning(s:&Interaction,goals:Vec<Atom>,evidence:Value)->Result<Value,String>{
 let text=s.text.trim();let start=s.text.find(text).unwrap_or(0);
 let span=json!([s.source_text_origin_offset.saturating_add(start as u64),s.source_text_origin_offset.saturating_add((start+text.len())as u64)]);let parts=vec![component(&s.source,text,&goals,evidence,span.clone())];
 let goals=collect_atoms(&parts).ok_or("E_GOAL_AGENDA: unsupported goal composition")?;let mut result=meaning(&goals,parts,json!(s.source),json!(s.source),"new-objective",Value::Null);result["agendaIdentity"]=json!(digest("control.source-goal-component-identity",&json!([s.source,span,goals]))?);Ok(result)
}
fn replay(r:&Value)->Option<Value>{
 let components=r["goalComponents"].as_array()?.clone();let goals=collect_atoms(&components)?;
 let mut result=meaning(&goals,components,r["goalSource"].clone(),r["agendaIdentitySource"].clone(),"reconsider-existing-objective",r["goalSource"].clone());result["agendaIdentity"]=identity(r).clone();Some(result)
}
fn selected(s:&Interaction,rows:&[Value])->Option<Value>{
 let active=&s.discourse[FIELD];
 rows.iter().find(|r|identity(r)==identity(active)).cloned().or_else(||(rows.len()==1).then(||rows[0].clone()))
}
fn offer(s:&mut Interaction,rows:&[Value],operation:&str,followup:Option<Value>)->Value{
 s.discourse[SELECT]=json!({"source":s.source,"identities":rows.iter().map(identity).collect::<Vec<_>>(),"operation":operation,"newComponent":followup});
 s.responses.push(json!({"text":format!("Which objective do you mean?\n{}",rows.iter().enumerate().map(|(i,r)|format!("{}. {}",i+1,label(r))).collect::<Vec<_>>().join("\n")),"state":"clarification"}));
 reject(s,"source-goal-selection",json!({"options":rows.iter().map(label).collect::<Vec<_>>(),"goalSelectionNotAssumed":true}));Value::Null
}
fn amend(r:&Value,new:Value,operation:&str)->Option<Value>{
 let mut parts=if operation=="extend-objective"{r["goalComponents"].as_array()?.clone()}else{vec![]};
 if parts.len()>=MAX||!valid_component(&new){return None;}
 let source=new["source"].clone();parts.push(new);let goals=collect_atoms(&parts)?;
 // Explicit contrary obligations are not silently resolved by the latest
 // one. The goal can only be revised by an explicit replacement request.
 if goals.iter().any(|a|goals.iter().any(|b|*b==a.opposite())){return None;}
 let mut result=meaning(&goals,parts,source,r["agendaIdentitySource"].clone(),operation,r["goalSource"].clone());result["agendaIdentity"]=identity(r).clone();Some(result)
}
fn amendment(s:&mut Interaction,r:&Value,new:Value,op:&str)->Value{
 if let Some(m)=amend(r,new,op){return m;}
 reject(s,"goal-constraint-conflict",json!({"detail":"The requested goal extension conflicts with an existing condition or exceeds the current compositional scope.","existingGoalRetained":true}));
 s.responses.push(json!({"text":"That addition conflicts with the existing objective or cannot be represented together with it. Should I replace the earlier requirement instead?"}));Value::Null
}
/// For an explicit goal continuation, pronouns and ordinal references belong
/// to the earlier goal's source mentions, not an unrelated preceding topic.
/// Only the interpretive view is changed, and the original source roots are
/// attached to the new component. Goals are never installed as facts.
fn continuation_reading(s:&mut Interaction,r:Option<&Value>,clause:&str,grant:&Value,cancel:&AtomicBool)->Result<Option<(Vec<Atom>,Value)>,String>{
 let Some(r)=r else{return parse_text(s,clause,grant,cancel);};
 let referential=normalized(clause).split_whitespace().any(|w|matches!(w,"it"|"they"|"this"|"that"|"those"|"them"|"he"|"she"|"him"|"her"|"former"|"latter"));
 if !referential{return parse_text(s,clause,grant,cancel);}
 let mut saved=vec![];
 if let Some(d)=s.discourse.as_object_mut(){
  for(k,v)in [("focus",r["goals"].clone()),("source",r["goalSource"].clone()),("meaning",json!({"atoms":r["goals"]})),("groundedDiscourseHistory",json!([])),("namedReferences",json!({})),("independentFocus",json!(false))]{saved.push((k,d.insert(k.to_owned(),v)));}
 }
 let result=parse_text(s,clause,grant,cancel);
 if let Some(d)=s.discourse.as_object_mut(){for(k,v)in saved{if let Some(v)=v{d.insert(k.into(),v);}else{d.remove(k);}}}
 result.map(|reading|reading.map(|(atoms,mut evidence)|{
  evidence["goalContextReferenceSources"]=json!(r["goalComponents"].as_array().into_iter().flatten().filter_map(|v|v["source"].as_str()).collect::<Vec<_>>());
  let mut roots=source_roots(&r["originalGoalEvidence"]);roots.extend(r["goalComponents"].as_array().into_iter().flatten().filter_map(|v|v["source"].as_str()).map(str::to_owned));evidence["sourceRoots"]=json!(roots);
  evidence["originalGoalReferenceContextUsed"]=json!(true);
  (atoms,evidence)
 }))
}
pub(super) fn select(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let rows=entries(s);if rows.is_empty(){return Ok(None);}
 let raw=s.text.trim().to_owned();let lower=raw.to_lowercase();let text=normalized(&raw);
 if let Some(pending)=s.discourse.get(SELECT).filter(|p|registered(&p["source"])).cloned(){
  let options=pending["identities"].as_array().into_iter().flatten().filter_map(|id|rows.iter().find(|r|identity(r)==id).cloned()).collect::<Vec<_>>();
  let ordinal=text.strip_prefix("option ").unwrap_or(&text).parse::<usize>().ok().and_then(|n|n.checked_sub(1)).or_else(||match text.as_str(){"first"|"the first one"=>Some(0),"second"|"the second one"=>Some(1),"third"|"the third one"=>Some(2),_=>None});
  let chosen=ordinal.and_then(|i|options.get(i)).or_else(||options.iter().find(|r|normalized(&label(r))==text));
  if let Some(r)=chosen{
   s.discourse.as_object_mut().map(|d|d.remove(SELECT));
   return Ok(Some(if pending["operation"]=="reconsider-existing-objective"{replay(r).unwrap_or_default()}else{amendment(s,r,pending["newComponent"].clone(),pending["operation"].as_str().unwrap_or_default())}));
  }
 }
 let reference=["return to the goal ","return to the objective ","revisit the goal ","what remains for ","what is still required for "].iter().find_map(|p|text.strip_prefix(p));
 if let Some(reference)=reference{
  let matches=rows.iter().filter(|r|normalized(&label(r))==reference||r["goalComponents"].as_array().into_iter().flatten().any(|v|normalized(v["text"].as_str().unwrap_or_default())==reference)).cloned().collect::<Vec<_>>();
  if matches.len()==1{return Ok(replay(&matches[0]));}
  if matches.len()>1{return Ok(Some(offer(s,&matches,"reconsider-existing-objective",None)));}
 }
 let follow=matches!(text.as_str(),"what remains to achieve that"|"what would be the next step"|"what is still required"|"how can we achieve that now"|"what remains to be done"|"what is left");
 if follow{
  if let Some(r)=selected(s,&rows){return Ok(replay(&r));}
  return Ok(Some(offer(s,&rows,"reconsider-existing-objective",None)));
 }
 // Add and replace operate on independently parsed original utterance
 // spans, never stringify earlier atoms as synthetic training examples.
 let revision=[("also, ","extend-objective"),("additionally, ","extend-objective"),("in addition, ","extend-objective"),("instead, ","replace-objective"),("rather, ","replace-objective")].iter().find_map(|(prefix,op)|lower.strip_prefix(prefix).map(|_|(*prefix,*op)));
 if let Some((prefix,op))=revision{
  let Some(clause)=raw.get(prefix.len()..).map(str::trim)else{return Ok(None);};
  let active=selected(s,&rows);
  let Some((atoms,evidence))=continuation_reading(s,active.as_ref(),clause,grant,cancel)?else{
   reject(s,"goal-continuation-reference",json!({"detail":"The new goal clause does not yet have a unique source-grounded interpretation.","priorObjectiveRetained":true}));
   s.responses.push(json!({"text":"I kept the existing objective. Please identify the subject and condition you want to add or replace so I do not attach the request to the wrong entity."}));
   return Ok(Some(Value::Null));
  };
  let start=s.text.find(&raw).unwrap_or(0)+raw.find(clause).unwrap_or(prefix.len());
  let new=component(&s.source,clause,&atoms,evidence,json!([start,start+clause.len()]));
  if let Some(r)=active{return Ok(Some(amendment(s,&r,new,op)));}
  return Ok(Some(offer(s,&rows,op,Some(new))));
 }
 Ok(None)
}
/// Retain all independent intents; revisions replace just their own lineage.
pub(super) fn retain_finished(s:&mut Interaction,record:&mut Value){
 record["agendaSchema"]=json!(VERSION);record["agendaIdentitySource"]=s.meaning["agendaIdentitySource"].clone();record["agendaIdentity"]=identity(&s.meaning).clone();record["goalComponents"]=s.meaning["goalComponents"].clone();
 if !valid_record(record){return;}
 let mut rows=entries(s);rows.retain(|r|identity(r)!=identity(record));rows.insert(0,record.clone());rows.truncate(MAX);write(s,&rows);
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{
 let mut roots=BTreeSet::new();for r in entries(s){roots.extend(source_roots(&r));if let Some(id)=r["agendaIdentitySource"].as_str(){roots.insert(id.to_owned());}}
 if let Some(id)=s.discourse[SELECT]["source"].as_str().filter(|v|registered_utterance(v)){roots.insert(id.to_owned());}
 roots
}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{
 let mut rows=vec![];
 for mut r in entries(s){
  if source_roots(&r["originalGoalEvidence"]).is_disjoint(removed)&&r["goalComponents"].as_array().is_some_and(|parts|parts.iter().all(|p|source_roots(p).is_disjoint(removed))){
   if !source_roots(&r).is_disjoint(removed){
    r["state"]=json!("recompute-after-source-retraction");r["derivedRoutesInvalidated"]=json!(true);
    if let Some(m)=r.as_object_mut(){for k in ["currentGoalEvidence","alternatives","transitionPlan","independentSymbolicVerification","initialEvidence","sourceRoots","observedGoalProgress"]{m.remove(k);}}
   }
   if r["agendaIdentitySource"].as_str().is_some_and(|id|removed.contains(id)){
    r["agendaIdentitySource"]=r["goalSource"].clone();r["agendaIdentity"]=r["goalSource"].clone();
    if let Some(o)=r["originalGoalEvidence"].as_object_mut(){o.remove("priorGoalSource");}
   }
   if valid_record(&r){rows.push(r);}
  }
 }
 let active=identity(&s.discourse[FIELD]).as_str().or(s.discourse[FIELD]["goalSource"].as_str());
 let focus=rows.iter().find(|r|identity(r).as_str()==active).cloned().unwrap_or_default();
 json!({(CATALOG):rows,(FIELD):focus,"sourceGoalAgendaGraph":graph(&rows)})
}
fn predicate(a:&Atom)->(String,usize){(a.predicate.clone(),a.arguments.len())}
fn affected(s:&Interaction)->BTreeSet<(String,usize)>{
 let mut changed=s.knowledge.bases.iter().filter(|f|f.sources.contains(&s.source)).map(|f|predicate(&f.atom)).collect::<BTreeSet<_>>();
 for rule in &s.knowledge.rules{if rule.sources.contains(&s.source){changed.insert(predicate(&rule.conclusion));}}
 for _ in 0..64{
  let next=changed.iter().cloned().chain(s.knowledge.rules.iter().filter(|r|r.premises.iter().any(|a|changed.contains(&predicate(a)))).map(|r|predicate(&r.conclusion))).collect::<BTreeSet<_>>();
  if changed==next||next.len()>256{break;}changed=next;
 }
 changed
}
fn status_snapshot(record:&Value)->BTreeMap<String,String>{
 let mut out=BTreeMap::new();
 for row in record["currentGoalEvidence"].as_array().into_iter().flatten(){
  if let(Ok(a),Some(status))=(decode::<Atom>(&row["goal"],"goal status"),row["proof"]["status"].as_str()){out.insert(a.key(),status.to_owned());}
 }
 for route in record["alternatives"].as_array().into_iter().flatten(){
  for atom in route["unobservedPrerequisites"].as_array().into_iter().flatten(){
   if let Ok(a)=decode::<Atom>(atom,"prior route condition"){out.entry(a.key()).or_insert_with(||"unknown".into());}
  }
 }
 for row in record["observedGoalProgress"]["conditions"].as_array().into_iter().flatten(){
  if let(Ok(a),Some(status))=(decode::<Atom>(&row["atom"],"goal condition"),row["proof"]["status"].as_str()){out.insert(a.key(),status.to_owned());}
 }
 out
}
/// Only completed, attributed world-evidence turns can revise observed goal
/// progress. Recheck the relevant existing obligations and prerequisite
/// route conditions, sharing a strict scan budget. Never trigger execution
/// or silently count missing evidence as false.
pub(super) fn observe(s:&mut Interaction,budget:u64,cancel:&AtomicBool)->Result<(),String>{
 if s.phase!="done"||!s.knowledge.complete()||!matches!(s.meaning["act"].as_str(),Some("assert"|"rule"))||!registered_utterance(&s.source){return Ok(());}
 let changed=affected(s);if changed.is_empty(){return Ok(());}
 let mut rows=entries(s);let mut updates=vec![];let mut remaining=budget;let scan=s.knowledge.beliefs.len().max(1) as u64;
 for r in &mut rows{
  if remaining<scan||updates.len()>=2||cancel.load(Ordering::Acquire){break;}
  let Some(targets)=goal_atoms(&r["goals"])else{continue;};
  let target_keys=targets.iter().map(Atom::key).collect::<BTreeSet<_>>();
  let mut conditions=targets.clone();let mut seen=target_keys.clone();
  for route in r["alternatives"].as_array().into_iter().flatten().take(6){
   if let Some(atoms)=goal_atoms(&route["unobservedPrerequisites"]){for a in atoms{if seen.insert(a.key())&&conditions.len()<32{conditions.push(a);}}}
  }
  if conditions.iter().all(|a|!changed.contains(&predicate(a))){continue;}
  let before=status_snapshot(r);
  let required=scan.saturating_mul(conditions.len()as u64);
  if required>remaining{continue;}
  let mut fresh=vec![];let mut modifications=vec![];
  for a in conditions{
   if cancel.load(Ordering::Acquire){return Ok(());}
   let proof=s.knowledge.query(&a,s.time)?;remaining=remaining.saturating_sub(scan);
   let status=proof["status"].as_str().unwrap_or("unknown");
   let prior=before.get(&a.key()).map(String::as_str).unwrap_or("unknown");
   let kind=if target_keys.contains(&a.key()){"objective-condition"}else{"prior-route-prerequisite"};
   if prior!=status{
    modifications.push(json!({"atom":a,"kind":kind,"previousStatus":prior,"currentStatus":status}));
   }
   fresh.push(json!({"atom":a,"kind":kind,"proof":proof}));
  }
  if modifications.is_empty(){continue;}
  let established=fresh.iter().filter(|v|v["kind"]=="objective-condition"&&v["proof"]["status"]=="supported").count();
  let total=targets.len();
  let mut response=format!("That changes the evidence for your earlier objective, “{}”. {established} of {total} goal conditions are now supported.",label(r));
  if established==total{response.push_str(" All of its stated conditions are supported by the current record; this is not evidence that I performed an action.");}
  else if modifications.iter().any(|v|matches!(v["currentStatus"].as_str(),Some("refuted"|"inconsistent"))){response.push_str(" Some conditions now have contrary or conflicting evidence. The previous route should be reconsidered.");}
  else if modifications.iter().any(|v|v["kind"]=="prior-route-prerequisite"&&v["currentStatus"]=="supported"){response.push_str(" A previously missing route prerequisite now has support. The route itself still needs fresh deliberation.");}
  let progress=json!({"schema":"asterion.control.source-goal-progress/1","agendaIdentitySource":r["agendaIdentitySource"],"agendaIdentity":identity(r),"goalSource":r["goalSource"],"newEvidenceSource":s.source,"knowledgeRevision":s.knowledge.revision,"conditions":fresh,"changedConditions":modifications,"establishedGoalConditions":established,"totalGoalConditions":total,"routeRequiresFreshDeliberation":established!=total,"proofQueryPerformed":true,"externalEffectsAuthorized":false,"actualExecutionPerformed":false,"worldFactsAsserted":false});
  if serde_json::to_vec(&progress).is_ok_and(|v|v.len()<=96<<10){
   let mut amended=r.clone();amended["observedGoalProgress"]=progress.clone();
   amended["sourceRoots"]=json!(source_roots(&amended));
   if valid_record(&amended){*r=amended;updates.push(progress);s.responses.push(json!({"text":response,"basis":"source-goal-progress-observation"}));}
  }
 }
 if !updates.is_empty(){
  let active=identity(&s.discourse[FIELD]).clone();
  if let Some(r)=rows.iter().find(|r|identity(r)==&active){s.discourse[FIELD]=r.clone();}
  write(s,&rows);s.answers["goalAgendaUpdates"]=json!(updates);
 }
 if remaining<budget{experience(s,"language.reassess-conversational-goals",budget.saturating_sub(remaining),Some(true),Value::Null);}
 Ok(())
}

pub(super) fn resume_identity(s:&Interaction,identity:&str)->Option<Value>{let r=entries(s).into_iter().find(|r|self::identity(r).as_str()==Some(identity))?;replay(&r)}
