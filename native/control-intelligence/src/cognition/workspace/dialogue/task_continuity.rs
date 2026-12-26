//! Semantic continuity across actual project, skill and research receipts.
//! A task's original specification and source artifacts remain immutable.
//! New attributed statements can change assumptions or evidence, attach a
//! selective reassessment and propagate that need through real source links.
//! They do not execute work, silently edit requirements or fabricate results.
use super::*;
mod observed_procedure;
const FIELD:&str="sourceSemanticTaskContinuity";
const SCHEMA:&str="asterion.control.source-semantic-task-continuity/1";
const MAX:usize=16;
fn task_kind(act:&str)->Option<&'static str>{match act{
 "construct-original-native-mechanism"|"construct-hybrid-native-workflow"|"native-computation-skill-proposal"=>Some("project-construction"),
 "run-native-computation-skill"=>Some("retained-skill"),
 "native-research-claim-comparison"|"source-grounded-explanatory-research"=>Some("research"),
 "observed-relational-query"=>Some("connector-observed-computation"),
 "goal-deliberation"|"goal"=>Some("goal"),
 "invoke"=>Some("proposed-integration"),
 _=>None,
}}
fn source_roots(v:&Value)->BTreeSet<String>{
 fn walk(v:&Value,o:&mut BTreeSet<String>,depth:usize){
  if depth>16||o.len()>128{return;}
  match v{Value::Object(m)=>for(k,v)in m{
   if matches!(k.as_str(),"source"|"sourceRoot"|"originalSource"|"utteranceSource"|"goalSource"|"originalProgramSource"|"creationSource"|"priorQuerySource"|"originalQuestionSource"){
    if let Some(id)=v.as_str().filter(|v|!v.is_empty()&&v.len()<=256){o.insert(id.to_owned());}
   }else if matches!(k.as_str(),"sourceRoots"|"operandSources"|"sourceDependencies"|"derivedSkillSources"|"referenceSources"|"fitSources"|"heldoutSources"){
    o.extend(v.as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|!v.is_empty()&&v.len()<=256).map(str::to_owned));
   }else if !matches!(k.as_str(),"generatedFiles"|"sourceText"|"program"|"code"|"rawBody"){walk(v,o,depth+1);}
  },Value::Array(a)=>for v in a.iter().take(128){walk(v,o,depth+1)},_=>{}}
 }
 let mut out=BTreeSet::new();walk(v,&mut out,0);out
}
fn pin(record:&Value)->Result<String,String>{let mut r=record.clone();if let Some(o)=r.as_object_mut(){o.remove("digest");}digest("control.source-task-continuity",&r)}
fn seal(mut record:Value)->Result<Value,String>{record["digest"]=json!(pin(&record)?);Ok(record)}
fn valid(record:&Value)->bool{
 record["schema"]==SCHEMA&&record["taskSource"].as_str().is_some_and(registered_utterance)&&record["digest"].as_str()==pin(record).ok().as_deref()&&record["externalEffectsAuthorized"]==false&&record["sourceRoots"].as_array().is_some_and(|v|v.len()<=128)&&record["conditions"].as_array().is_some_and(|v|v.len()<=32)&&serde_json::to_vec(record).is_ok_and(|v|v.len()<=192<<10)
}
fn entries(s:&Interaction)->Vec<Value>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|v|valid(v)).take(MAX).cloned().collect()}
fn write(s:&mut Interaction,rows:&[Value]){if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FIELD]=json!(rows);}
fn condition(s:&Interaction,atom:Atom,kind:&str,source:Value,cancel:&AtomicBool)->Option<Value>{
 if atom.validate(true).is_err(){return None;}
 let candidates=if atom.predicate.contains(':'){role_equivalence_learning::correction_candidates(s,&atom,cancel).into_iter().filter(|r|r["atom"]["predicate"].as_str().is_some_and(|p|!p.contains(':'))).collect::<Vec<_>>()}else{vec![]};
 let canonical=if atom.predicate.contains(':')&&candidates.len()==1{candidates[0].clone()}else{Value::Null};
 Some(json!({"atom":atom,"kind":kind,"originalSourceEvidence":source,"qualifiedCanonicalReading":canonical,"conditionIsWorldFact":false}))
}
fn add_condition(out:&mut Vec<Value>,seen:&mut BTreeSet<String>,row:Value){let key=json!([row["atom"],row["kind"],row["originalSourceEvidence"]["source"]]).to_string();if out.len()<32&&seen.insert(key){out.push(row);}}
fn original_spans(text:&str)->Vec<(usize,usize)>{
 let mut spans=vec![];let mut start=0;
 for(i,c)in text.char_indices(){if !matches!(c,'.'|';'|'\n'){continue;}let end=i+c.len_utf8();
  if c=='.'&&text.get(end..).and_then(|v|v.chars().next()).is_some_and(|v|!v.is_whitespace()){continue;}
  let raw=text.get(start..end).unwrap_or_default();let trimmed=raw.trim();let a=start+raw.find(trimmed).unwrap_or_default();
  if !trimmed.is_empty(){spans.push((a,a+trimmed.len()));}
  start=end;if spans.len()>=12{break;}
 }
 if spans.len()<12{let raw=text.get(start..).unwrap_or_default();let trimmed=raw.trim();let a=start+raw.find(trimmed).unwrap_or_default();if !trimmed.is_empty(){spans.push((a,a+trimmed.len()));}}spans
}
fn read_source_condition(s:&Interaction,text:&str,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 // Independent declarations in a task objective are not silently promoted
 // to world observations. Only complete single-clause readings qualify.
 if matches!(s.language.as_str(),"fr"|"de"){
  return Ok(foreign_roles::read(s,text,&s.language,grant,cancel)?.map(|v|v["meaning"].clone()).filter(|v|v["act"]=="assert"));
 }
 Ok(compose(s,text,0).ok().filter(|v|v["act"]=="assert"&&v["supersedesFact"].is_null()&&v["atoms"].as_array().is_some_and(|v|!v.is_empty())))
}
fn conditions(s:&Interaction,kind:&str,grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let mut out=vec![];let mut seen=BTreeSet::new();
 if matches!(kind,"goal"){
  for atom in atoms(&s.meaning).unwrap_or_default(){if let Some(row)=condition(s,atom,"desired-goal-condition",json!({"source":s.source,"meaning":s.meaning}),cancel){add_condition(&mut out,&mut seen,row);}}
 }
 if kind=="research"{
  for claim in s.answers["claims"].as_array().into_iter().flatten().take(32){
   if claim["sourceRoot"].as_str().is_none_or(str::is_empty)||!claim["sourceSpan"].is_array()||claim["sourceReceiptSha256"].as_str().is_none_or(str::is_empty){continue;}
   let Ok(atom)=decode::<Atom>(&claim["atom"],"actual attributed claim")else{continue;};
   if let Some(row)=condition(s,atom,"research-attributed-claim",json!({"source":claim["sourceRoot"],"originalSpan":claim["originalSpan"],"sourceSpan":claim["sourceSpan"],"sourceReceiptSha256":claim["sourceReceiptSha256"],"factId":claim["factId"]}),cancel){add_condition(&mut out,&mut seen,row);}
  }
 }
 if matches!(kind,"project-construction"|"proposed-integration"|"retained-skill"){
  // Source spans are independently parsed from the original objective, not
  // generated output, task labels, inferred requirements or guessed aliases.
  // Limit structural parsing to explicit sentence-like source conditions.
  if s.text.len()<=8192{for(start,end)in original_spans(&s.text){
   if cancel.load(Ordering::Acquire){break;}
   let raw=s.text.get(start..end).unwrap_or_default();let text=raw.trim_end_matches(';');
   if text.len()>768||text.split_whitespace().count()<3{continue;}
   let Some(meaning)=read_source_condition(s,text,grant,cancel)?else{continue;};
   let Ok(atoms)=decode::<Vec<Atom>>(&meaning["atoms"],"original task condition")else{continue;};
   for atom in atoms{if let Some(row)=condition(s,atom,"original-task-declaration",json!({"source":s.source,"sourceSpan":[start,start+text.len()],"originalText":text,"independentlyParsedMeaning":meaning,"sourceConditionNotObserved":true}),cancel){add_condition(&mut out,&mut seen,row);}}
  }}
 }
 Ok(out)
}
fn capture(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if !matches!(s.phase.as_str(),"done"|"awaiting-action")||!registered_utterance(&s.source){return Ok(None);}
 let Some(kind)=s.meaning["act"].as_str().and_then(task_kind)else{return Ok(None);};
 let mut roots=BTreeSet::from([s.source.clone()]);roots.extend(source_roots(&s.meaning));
 // Only original artifact/source references; do not make generated source
 // proof roots a new owner's requirement.
 for v in [&s.answers["candidate"]["sourceRoot"],&s.answers["goalDeliberation"]["agendaIdentitySource"]]{if let Some(id)=v.as_str(){roots.insert(id.to_owned());}}
 if roots.len()>128{return Ok(None);}
 let mut conditions=conditions(s,kind,grant,cancel)?;
 let procedure=observed_procedure::capture(s)?;roots.extend(source_roots(&procedure));
 for c in &conditions{roots.extend(source_roots(c));}if roots.len()>128{return Ok(None);}
 // Capture actual status where current closure is independently complete.
 let cost=s.knowledge.beliefs.len().max(1).saturating_mul(conditions.len());
 if s.knowledge.complete()&&cost<=8192{for c in &mut conditions{
  let atom=decode::<Atom>(c.get("qualifiedCanonicalReading").and_then(|v|v.get("atom")).filter(|v|!v.is_null()).unwrap_or(&c["atom"]),"task condition projection")?;
  c["lastActualStatus"]=s.knowledge.query(&atom,s.time)?["status"].clone();
 }}
 let identity=digest("control.semantic-task-identity",&json!([s.id,s.source,s.meaning["act"]]))?;
 let record=seal(json!({"schema":SCHEMA,"taskIdentity":identity,"taskSource":s.source,"taskKind":kind,"originalObjective":s.text.chars().take(16384).collect::<String>(),"originalObjectiveSha256":asterion_store::persistence::hash(s.text.as_bytes()),"originalObjectiveTruncated":s.text.chars().count()>16384,"meaningAct":s.meaning["act"],"originalTaskState":s.answers["status"],"originalTaskPhase":s.phase,"originalTaskReceiptIdentity":s.answers["candidate"]["mechanismDigest"],"originalSourceObligationContract":if s.objective_analysis["originalObjective"]==s.text{s.objective_analysis["sourceObligationContract"].clone()}else{s.meaning["sourceObligationContract"].clone()},"candidateTraceNotIndependentFulfillment":true,"sourceRoots":roots,"conditions":conditions,"actualObservedReusableProcedure":procedure,"originalTime":s.time,"externalEffectsAuthorized":false,"actualExecutionInferred":false,"originalObjectiveModified":false}))?;
 Ok(valid(&record).then_some(record))
}
fn predicate(a:&Atom)->(String,usize){(a.predicate.clone(),a.arguments.len())}
fn exact_condition(v:&Value)->Option<Atom>{
 decode::<Atom>(v.get("qualifiedCanonicalReading").and_then(|r|r.get("atom")).filter(|v|!v.is_null()).unwrap_or(&v["atom"]),"source task semantic condition").ok()
}
fn affected(s:&Interaction)->BTreeSet<(String,usize)>{
 let mut changed=s.knowledge.bases.iter().filter(|f|f.sources.contains(&s.source)).map(|f|predicate(&f.atom)).collect::<BTreeSet<_>>();
 for v in std::iter::once(&s.revision_receipt["priorAtom"]).chain(s.revision_receipt["priorAtoms"].as_array().into_iter().flatten()){if let Ok(a)=decode::<Atom>(v,"revised source task relation"){changed.insert(predicate(&a));}}
 for rule in &s.knowledge.rules{if rule.sources.contains(&s.source){changed.insert(predicate(&rule.conclusion));}}
 for _ in 0..64{let next=changed.iter().cloned().chain(s.knowledge.rules.iter().filter(|r|r.premises.iter().any(|a|changed.contains(&predicate(a)))).map(|r|predicate(&r.conclusion))).collect::<BTreeSet<_>>();if next==changed||next.len()>256{break;}changed=next;}changed
}
/// Relevant actual source changes are evaluated on original task conditions.
/// Dependencies then propagate only along registered task source identities,
/// not matching names, guesses about intent or generated project content.
pub(super) fn observe(s:&mut Interaction,grant:&Value,budget:u64,cancel:&AtomicBool)->Result<(),String>{
 if !matches!(s.phase.as_str(),"done"|"awaiting-action")||cancel.load(Ordering::Acquire){return Ok(());}
 let mut rows=entries(s);
 if let Some(record)=capture(s,grant,cancel)?{rows.retain(|r|r["taskIdentity"]!=record["taskIdentity"]);rows.insert(0,record);rows.truncate(MAX);write(s,&rows);}
 if s.phase!="done"||!s.knowledge.complete()||!matches!(s.meaning["act"].as_str(),Some("assert"|"rule"))||!registered_utterance(&s.source){return Ok(());}
 let affected=affected(s);let mut remaining=budget;let scan=s.knowledge.beliefs.len().max(1)as u64;
 let mut direct=BTreeMap::<String,Value>::new();let mut changed_sources=BTreeSet::new();
 for update in s.answers["goalAgendaUpdates"].as_array().into_iter().flatten(){if let Some(id)=update["goalSource"].as_str(){changed_sources.insert(id.to_owned());}}
 for update in s.answers["conversationPurposeUpdates"].as_array().into_iter().flatten(){if let Some(id)=update["originalQuestionSource"].as_str(){changed_sources.insert(id.to_owned());}}
 let previous_atom=decode::<Atom>(&s.revision_receipt["priorAtom"],"superseded actual owner atom").ok().or_else(||decode::<Atom>(&s.meaning["crossContextCorrection"]["target"]["priorAtom"],"superseded interlingual owner atom").ok());let previous_batch=s.revision_receipt["priorAtoms"].as_array().into_iter().flatten().filter_map(|v|decode::<Atom>(v,"superseded atomic owner statement").ok()).collect::<Vec<_>>();
 for record in &mut rows{
  let mut changes=vec![];let mut new_conditions=record["conditions"].as_array().cloned().unwrap_or_default();
  for c in &mut new_conditions{
   if remaining<scan||cancel.load(Ordering::Acquire){break;}
   let Some(atom)=exact_condition(c)else{continue;};
   if !affected.contains(&predicate(&atom)){continue;}
   let proof=s.knowledge.query(&atom,s.time)?;remaining=remaining.saturating_sub(scan);
   let status=proof["status"].as_str().unwrap_or("unknown");let old=c["lastActualStatus"].as_str().unwrap_or("unassessed");
   let explicitly_revised=previous_atom.as_ref().is_some_and(|a|*a==atom)||previous_batch.contains(&atom);
   if status!=old||explicitly_revised{
    changes.push(json!({"originalCondition":c["atom"],"actualQueryAtom":atom,"conditionKind":c["kind"],"previousActualStatus":old,"currentActualStatus":status,"currentProof":proof,"earlierStatementExplicitlyRevised":explicitly_revised,"originalConditionModified":false}));
    c["lastActualStatus"]=json!(status);
   }
  }
  if changes.is_empty(){continue;}
  let id=record["taskSource"].as_str().unwrap_or_default().to_owned();changed_sources.insert(id.clone());
  direct.insert(id,json!(changes));record["conditions"]=json!(new_conditions);
 }
 let mut updates=vec![];
 // Transitive effect through explicit (actual) artifact/source dependencies.
 for _ in 0..MAX{
  let before=changed_sources.clone();
  for record in &rows{if record["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|id|before.contains(id)){if let Some(id)=record["taskSource"].as_str(){changed_sources.insert(id.to_owned());}}}
  if before==changed_sources{break;}
 }
 for record in &mut rows{
  let id=record["taskSource"].as_str().unwrap_or_default();
  if !changed_sources.contains(id){continue;}
  let dependencies=record["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|root|*root!=id&&changed_sources.contains(*root)).map(str::to_owned).collect::<Vec<_>>();
  let changes=direct.get(id).cloned().unwrap_or_else(||json!([]));
  let update=json!({"schema":SCHEMA,"taskIdentity":record["taskIdentity"],"taskSource":id,"newEvidenceSource":s.source,"knowledgeRevision":s.knowledge.revision,"directConditionChanges":changes,"changedSourceDependencies":dependencies,"reassessmentRequired":true,"originalObjectiveModified":false,"artifactModified":false,"actualExecutionPerformed":false,"externalEffectsAuthorized":false});
  let mut candidate=record.clone();candidate["lastReassessment"]=update.clone();candidate=seal(candidate)?;
  if valid(&candidate){*record=candidate;updates.push(update);}
 }
 if !updates.is_empty(){
  write(s,&rows);let names=updates.iter().filter_map(|u|rows.iter().find(|r|r["taskIdentity"]==u["taskIdentity"]&&r["taskKind"]!="goal").and_then(|r|r["originalObjective"].as_str())).take(2).map(|v|v.chars().take(120).collect::<String>()).collect::<Vec<_>>();
  if !names.is_empty(){s.responses.push(json!({"basis":"source-task-continuity","text":format!("This also affects the evidence or assumptions behind {} of your retained tasks, including {}. Their original specifications are preserved; they need reassessment, not automatic modification.",updates.len(),names.join(" / "))}));}
  s.answers["semanticTaskContinuityUpdates"]=json!(updates);
 }
 if remaining<budget{experience(s,"language.task-source-continuity",budget.saturating_sub(remaining),Some(true),Value::Null);}
 Ok(())
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{entries(s).iter().flat_map(source_roots).collect()}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{
 let mut out=vec![];
 for mut r in entries(s){
  if r["taskSource"].as_str().is_some_and(|id|removed.contains(id)){continue;}
  if !source_roots(&r).is_disjoint(removed){
   if let Some(conditions)=r["conditions"].as_array_mut(){conditions.retain(|v|source_roots(&v["originalSourceEvidence"]).is_disjoint(removed));for v in conditions{if !source_roots(v).is_disjoint(removed){v["qualifiedCanonicalReading"]=Value::Null;v["lastActualStatus"]=Value::Null;}}}
   if let Some(roots)=r["sourceRoots"].as_array_mut(){roots.retain(|v|v.as_str().is_some_and(|id|!removed.contains(id)));}
   if !source_roots(&r["actualObservedReusableProcedure"]).is_disjoint(removed){r["actualObservedReusableProcedure"]=Value::Null;}r.as_object_mut().map(|m|m.remove("lastReassessment"));r["reassessmentRequiredAfterWithdrawal"]=json!(true);
  }
  if let Ok(r)=seal(r){if valid(&r){out.push(r);}}
 }
 json!(out)
}
