//! Semantic continuity across actual project, skill and research receipts.
//! A task's original specification and source artifacts remain immutable.
//! New attributed statements can change assumptions or evidence, attach a
//! selective reassessment and propagate that need through real source links.
//! They do not execute work, silently edit requirements or fabricate results.
use super::*;
mod observed_procedure;
mod semantic_conditions;
pub(super) mod scope_dag;
const FIELD:&str="sourceSemanticTaskContinuity";
const SCHEMA:&str="asterion.control.source-semantic-task-continuity/1";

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
 let mut out=BTreeSet::new();let mut pending=vec![v];
 while let Some(v)=pending.pop(){match v{Value::Object(m)=>for(k,v)in m{
  if matches!(k.as_str(),"source"|"sourceRoot"|"originalSource"|"utteranceSource"|"goalSource"|"originalProgramSource"|"creationSource"|"priorQuerySource"|"originalQuestionSource"|"newEvidenceSource"|"taskSource"){if let Some(id)=v.as_str().filter(|v|!v.is_empty()&&v.len()<=512){out.insert(id.to_owned());}}
  else if matches!(k.as_str(),"sources"|"sourceRoots"|"operandSources"|"sourceDependencies"|"derivedSkillSources"|"referenceSources"|"fitSources"|"heldoutSources"|"actualCurrentConditionDependencySourceRoots"){out.extend(v.as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|!v.is_empty()&&v.len()<=512).map(str::to_owned));}
  else if !matches!(k.as_str(),"generatedFiles"|"sourceText"|"program"|"code"|"rawBody"){pending.push(v);}
 },Value::Array(a)=>pending.extend(a),_=>{}}}out
}
fn pin(record:&Value)->Result<String,String>{let mut r=record.clone();if let Some(o)=r.as_object_mut(){o.remove("digest");}digest("control.source-task-continuity",&r)}
fn seal(mut record:Value)->Result<Value,String>{record["digest"]=json!(pin(&record)?);Ok(record)}
fn valid(record:&Value)->bool{
 record["schema"]==SCHEMA&&record["taskSource"].as_str().is_some_and(registered_utterance)&&record["digest"].as_str()==pin(record).ok().as_deref()&&record["externalEffectsAuthorized"]==false&&record["sourceRoots"].as_array().is_some_and(|v|v.iter().all(|id|id.as_str().is_some_and(|id|!id.is_empty()&&id.len()<=512)))&&record["conditions"].is_array()
}
fn entries(s:&Interaction)->Vec<Value>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|v|valid(v)).filter(|r|r.get("projectIdentity").is_none_or(|p|p==&json!(super::super::meaning_context::project_identity(s)))).cloned().collect()}
fn write(s:&mut Interaction,rows:&[Value]){if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FIELD]=json!(rows);}
fn condition(s:&Interaction,atom:Atom,kind:&str,source:Value,cancel:&AtomicBool)->Option<Value>{
 if atom.validate(true).is_err(){return None;}
 let candidates=if atom.predicate.contains(':'){role_equivalence_learning::correction_candidates(s,&atom,cancel).into_iter().filter(|r|r["atom"]["predicate"].as_str().is_some_and(|p|!p.contains(':'))).collect::<Vec<_>>()}else{vec![]};
 let canonical=if atom.predicate.contains(':')&&candidates.len()==1{candidates[0].clone()}else{Value::Null};
 Some(json!({"atom":atom,"kind":kind,"originalSourceEvidence":source,"qualifiedCanonicalReading":canonical,"conditionIsWorldFact":false}))
}
fn add_condition(out:&mut Vec<Value>,seen:&mut BTreeSet<String>,row:Value){let key=json!([row["atom"],row["kind"],row["originalSourceEvidence"]["source"],row["originalSourceEvidence"]["actualSourceScopeAnchor"],row["originalSourceEvidence"]["actualOriginalExpressionId"]]).to_string();if seen.insert(key){out.push(row);}}
fn original_spans(text:&str)->Vec<(usize,usize)>{
 let mut spans=vec![];let mut start=0;
 for(i,c)in text.char_indices(){if !matches!(c,'.'|';'|'\n'){continue;}let end=i+c.len_utf8();
  if c=='.'&&text.get(end..).and_then(|v|v.chars().next()).is_some_and(|v|!v.is_whitespace()){continue;}
  let raw=text.get(start..end).unwrap_or_default();let trimmed=raw.trim();let a=start+raw.find(trimmed).unwrap_or_default();
  if !trimmed.is_empty(){spans.push((a,a+trimmed.len()));}
  start=end;
 }
 {let raw=text.get(start..).unwrap_or_default();let trimmed=raw.trim();let a=start+raw.find(trimmed).unwrap_or_default();if !trimmed.is_empty(){spans.push((a,a+trimmed.len()));}}spans
}
fn read_source_condition(s:&Interaction,text:&str,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 // Independent declarations in a task objective are not silently promoted
 // to world observations. Only complete single-clause readings qualify.
 if matches!(s.language.as_str(),"fr"|"de"){
  return Ok(foreign_roles::read(s,text,&s.language,grant,cancel)?.map(|v|v["meaning"].clone()).filter(|v|v["act"]=="assert"));
 }
 Ok(compose(s,text,0).ok().filter(|v|v["act"]=="assert"&&v["supersedesFact"].is_null()&&v["atoms"].as_array().is_some_and(|v|!v.is_empty())))
}
fn conditions(s:&Interaction,kind:&str,grant:&Value,cancel:&AtomicBool)->Result<(Vec<Value>,Value),String>{
 let mut out=vec![];let mut seen=BTreeSet::new();
 let (semantic_rows,scope)=semantic_conditions::acquire(s,kind,grant,cancel)?;
 for row in semantic_rows{add_condition(&mut out,&mut seen,row);}
 if out.is_empty()&&matches!(kind,"goal"){
  for atom in atoms(&s.meaning).unwrap_or_default(){if let Some(row)=condition(s,atom,"desired-goal-condition",json!({"source":s.source,"meaning":s.meaning}),cancel){add_condition(&mut out,&mut seen,row);}}
 }
 if kind=="research"{
  for claim in s.answers["claims"].as_array().into_iter().flatten(){
   if claim["sourceRoot"].as_str().is_none_or(str::is_empty)||!claim["sourceSpan"].is_array()||claim["sourceReceiptSha256"].as_str().is_none_or(str::is_empty){continue;}
   let Ok(atom)=decode::<Atom>(&claim["atom"],"actual attributed claim")else{continue;};
   if let Some(row)=condition(s,atom,"research-attributed-claim",json!({"source":claim["sourceRoot"],"originalSpan":claim["originalSpan"],"sourceSpan":claim["sourceSpan"],"sourceReceiptSha256":claim["sourceReceiptSha256"],"factId":claim["factId"]}),cancel){add_condition(&mut out,&mut seen,row);}
  }
 }
 if out.is_empty()&&matches!(kind,"project-construction"|"proposed-integration"|"retained-skill"){
  // Source spans are independently parsed from the original objective, not
  // generated output, task labels, inferred requirements or guessed aliases.
  // Limit structural parsing to explicit sentence-like source conditions.
  {let mut remaining=grant["work"].as_u64().unwrap_or(0);for(start,end)in original_spans(&s.text){
   if cancel.load(Ordering::Acquire){break;}
   let raw=s.text.get(start..end).unwrap_or_default();let text=raw.trim_end_matches(';');
   let cost=text.split_whitespace().count()as u64;if cost<3{continue;}if cost>remaining{break;}remaining=remaining.saturating_sub(cost);
   let Some(meaning)=read_source_condition(s,text,grant,cancel)?else{continue;};
   let Ok(atoms)=decode::<Vec<Atom>>(&meaning["atoms"],"original task condition")else{continue;};
   for atom in atoms{if let Some(row)=condition(s,atom,"original-task-declaration",json!({"source":s.source,"sourceSpan":[start,start+text.len()],"originalText":text,"independentlyParsedMeaning":meaning,"sourceConditionNotObserved":true}),cancel){add_condition(&mut out,&mut seen,row);}}
  }}
 }
 Ok((out,scope))
}
fn capture(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if !matches!(s.phase.as_str(),"done"|"awaiting-action")||!registered_utterance(&s.source){return Ok(None);}
 let Some(kind)=s.meaning["act"].as_str().and_then(task_kind)else{return Ok(None);};
 let mut roots=BTreeSet::from([s.source.clone()]);roots.extend(source_roots(&s.meaning));
 // Only original artifact/source references; do not make generated source
 // proof roots a new owner's requirement.
 for v in [&s.answers["candidate"]["sourceRoot"],&s.answers["goalDeliberation"]["agendaIdentitySource"]]{if let Some(id)=v.as_str(){roots.insert(id.to_owned());}}
 let (mut conditions,scope)=conditions(s,kind,grant,cancel)?;let corrections=source_revision_discourse::applicable_role_corrections(s);for cond in &mut conditions{condition_identity(cond)?;if let Some(projection)=local_repair(cond,&corrections){cond["qualifiedCanonicalReading"]=projection;}}
 let procedure=observed_procedure::capture(s)?;roots.extend(source_roots(&procedure));
 for c in &conditions{roots.extend(source_roots(&c["originalSourceEvidence"]));}roots.extend(source_roots(&scope));
 // Capture actual status where current closure is independently complete.
 let mut available=grant["work"].as_u64().unwrap_or(0);
 {for c in &mut conditions{if available==0{break;}
  let atom=decode::<Atom>(c.get("qualifiedCanonicalReading").and_then(|v|v.get("atom")).filter(|v|!v.is_null()).unwrap_or(&c["atom"]),"task condition projection")?;
  if let Some(proof)=super::condition_revalidation::evaluate(s,&atom,grant,&mut available,cancel)?{c["lastActualStatus"]=proof["status"].clone();c["lastActualProof"]=proof;c["lastActualProofRevision"]=json!(s.knowledge.revision);}
 }}
 let assessment=scope_dag::evaluate(&scope,&json!(s.source),&json!(asterion_store::persistence::hash(s.text.as_bytes())),&conditions,&Value::Null)?;
 let identity=digest("control.semantic-task-identity",&json!([s.id,s.source,s.meaning["act"]]))?;
 let record=seal(json!({"schema":SCHEMA,"taskIdentity":identity,"taskSource":s.source,"taskKind":kind,"originalObjective":s.text,"originalObjectiveSha256":asterion_store::persistence::hash(s.text.as_bytes()),"originalObjectiveTruncated":false,"projectIdentity":super::super::meaning_context::project_identity(s),"meaningAct":s.meaning["act"],"originalTaskState":s.answers["status"],"originalTaskPhase":s.phase,"originalTaskReceiptIdentity":s.answers["candidate"]["mechanismDigest"],"originalSourceObligationContract":if s.objective_analysis["originalObjective"]==s.text{s.objective_analysis["sourceObligationContract"].clone()}else{s.meaning["sourceObligationContract"].clone()},"candidateTraceNotIndependentFulfillment":true,"sourceRoots":roots,"conditions":conditions,"actualOriginalTaskScopeDag":scope,"actualCurrentTaskScopeAssessment":assessment,"actualConditionEvidenceInputRevision":s.knowledge.revision,"actualConditionEvidenceTime":s.time,"actualObservedReusableProcedure":procedure,"originalTime":s.time,"externalEffectsAuthorized":false,"actualExecutionInferred":false,"originalObjectiveModified":false}))?;
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);Ok((valid(&record)&&crate::cognition::workspace::serialized_extent(&record)?.saturating_mul(8)<=memory/2).then_some(record))
}
fn predicate(a:&Atom)->(String,usize){(a.predicate.clone(),a.arguments.len())}
fn exact_condition(v:&Value)->Option<Atom>{
 decode::<Atom>(v.get("qualifiedCanonicalReading").and_then(|r|r.get("atom")).filter(|v|!v.is_null()).unwrap_or(&v["atom"]),"source task semantic condition").ok()
}
fn affected(s:&Interaction)->BTreeSet<(String,usize)>{
 let mut changed=s.knowledge.bases.iter().filter(|f|f.sources.contains(&s.source)).map(|f|predicate(&f.atom)).collect::<BTreeSet<_>>();
 let revision=&s.answers["sourceRevisionConversationRecord"];
 for v in std::iter::once(&s.revision_receipt["priorAtom"]).chain(s.revision_receipt["priorAtoms"].as_array().into_iter().flatten()).chain(revision["changes"].as_array().into_iter().flatten().map(|r|&r["priorAtom"])).chain(revision["changes"].as_array().into_iter().flatten().flat_map(|r|r["replacementAtoms"].as_array().into_iter().flatten())){
  if let Ok(a)=decode::<Atom>(v,"revised source task relation"){changed.insert(predicate(&a));}
 }
 let mut dependents=BTreeMap::<(String,usize),BTreeSet<(String,usize)>>::new();
 for rule in &s.knowledge.rules{let output=predicate(&rule.conclusion);if rule.sources.contains(&s.source){changed.insert(output.clone());}for p in &rule.premises{dependents.entry(predicate(p)).or_default().insert(output.clone());}}
 let mut agenda=changed.iter().cloned().collect::<Vec<_>>();while let Some(key)=agenda.pop(){for next in dependents.get(&key).into_iter().flatten(){if changed.insert(next.clone()){agenda.push(next.clone());}}}changed
}
fn condition_identity(c:&mut Value)->Result<String,String>{if let Some(id)=c["actualOriginalConditionIdentity"].as_str().filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())){return Ok(id.to_owned());}let id=digest("control.source-task-condition",&json!([c["atom"],c["kind"],c["originalSourceEvidence"]]))?;c["actualOriginalConditionIdentity"]=json!(id);Ok(id)}
fn local_repair(condition:&Value,corrections:&[Value])->Option<Value>{
 let original=decode::<Atom>(&condition["atom"],"actual original objective native atom").ok()?;if !original.predicate.contains(':'){return None;}let mut candidates=BTreeMap::<String,(Atom,Vec<Value>)>::new();
 for correction in corrections{if correction["historicalConditionalOnly"]==true{continue;}let(Ok(foreign),Ok(mut target))=(decode::<Atom>(&correction["foreignAtom"],"actual local repair source relation"),decode::<Atom>(&correction["targetAtom"],"actual local repair canonical relation"))else{continue;};
  if foreign.predicate!=original.predicate||foreign.arguments!=original.arguments||foreign.negative!=target.negative{continue;}target.negative=original.negative;
  let row=candidates.entry(target.key()).or_insert_with(||(target,vec![]));row.1.push(json!({"foreignAtom":correction["foreignAtom"],"targetAtom":correction["targetAtom"],"sourceRoots":correction["sourceRoots"],"revisionSource":correction["revisionSource"],"actualOriginalRoleEvidenceDigest":digest("control.task-source-role-correction",&correction["originalRoleEvidence"]).ok(),"actualOwnerConfirmedReading":correction["ownerConfirmedReading"]}));
 }
 if candidates.len()!=1{return None;}let (_, (atom,receipts))=candidates.into_iter().next().unwrap();let roots=receipts.iter().flat_map(|r|r["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect::<BTreeSet<_>>();
 Some(json!({"atom":atom,"actualSourceLocalCorrectionRoleReceipts":receipts,"sourceRoots":roots,"exactOriginalObjectiveParticipantTuple":true,"globalLexicalEquivalenceNotInferred":true,"originalObjectiveConditionNotRewritten":true}))
}
fn exact_prior_revisions(s:&Interaction)->BTreeSet<String>{
 let mut ids=BTreeSet::new();for row in s.answers["sourceRevisionConversationRecord"]["changes"].as_array().into_iter().flatten(){if let Ok(atom)=decode::<Atom>(&row["priorAtom"],"actual corrected prior proposition"){ids.insert(atom.key());}}
 for v in std::iter::once(&s.revision_receipt["priorAtom"]).chain(s.revision_receipt["priorAtoms"].as_array().into_iter().flatten()){if let Ok(a)=decode::<Atom>(v,"actual original source correction"){ids.insert(a.key());}}ids
}
fn condition_surface(s:&Interaction,a:&Atom,grant:&Value,c:&AtomicBool)->Result<Option<String>,String>{
 let rendered=if s.language=="en"||s.language=="auto"{surface_graph::realize_atom(s,a,grant,c)}else{surface_graph::realize_multilingual(s,a,grant,c)};
 match rendered{Ok(v)=>Ok(v.and_then(|r|r["text"].as_str().map(str::to_owned))),Err(e)if e.starts_with("E_RESOURCE")=>Ok(None),Err(e)=>Err(e)}
}
fn explain_updates(s:&Interaction,updates:&[Value],rows:&[Value],grant:&Value,remaining:&mut u64,c:&AtomicBool)->Result<String,String>{
 let mut lines=vec![];let lang=s.language.as_str();
 for update in updates{
  let Some(record)=rows.iter().find(|r|r["taskIdentity"]==update["taskIdentity"])else{continue;};if record["taskKind"]=="goal"{continue;}
  let label=record["originalObjective"].as_str().unwrap_or("").trim().lines().next().unwrap_or("").chars().take(120).collect::<String>();
  let changed=update["directConditionChanges"].as_array().cloned().unwrap_or_default();let mut details=vec![];
  for change in changed{if change["actualComplexScopedConstituentOnly"]==true{continue;}if c.load(Ordering::Acquire)||*remaining<16{break;}let Ok(mut a)=decode::<Atom>(&change["actualQueryAtom"],"actual reassessed task condition")else{continue;};let status=change["currentActualStatus"].as_str().unwrap_or("unknown");if status=="refuted"{a.negative=!a.negative;}*remaining-=16;
   if let Some(text)=condition_surface(s,&a,grant,c)?{let detail=match (lang,status){
    ("fr","supported")=>format!("Les éléments actuels confirment : {text}"),("fr","refuted")=>format!("Les éléments actuels contredisent la condition initiale : {text}"),("fr",_)=>format!("Cette condition n’est pas actuellement établie : {text}"),
    ("de","supported")=>format!("Aktuell belegt: {text}"),("de","refuted")=>format!("Die ursprüngliche Bedingung ist widersprochen: {text}"),("de",_)=>format!("Diese Bedingung ist derzeit nicht abschließend belegt: {text}"),
    ("ja","supported")=>format!("現在確認できる条件：{text}"),("ja","refuted")=>format!("元の条件とは反対の証拠があります：{text}"),("ja",_)=>format!("現在確定できていない条件：{text}"),
    (_,"supported")=>format!("Now supported: {text}"),(_,"refuted")=>format!("The original condition is contradicted: {text}"),_=>format!("Not currently established: {text}")};details.push(detail);}
  }
  let intro=match lang{"fr"=>format!("Cela concerne aussi votre objectif antérieur : « {label} »."),"de"=>format!("Das betrifft auch dein früheres Ziel: „{label}“."),"ja"=>format!("これは以前の目標「{label}」にも関係します。"),_=>format!("This also affects your earlier objective: “{label}”.")};
  for scope in update["actualComposedConditionChanges"].as_array().into_iter().flatten(){let before=scope["previous"]["status"].as_str().unwrap_or("unknown");let after=scope["current"]["status"].as_str().unwrap_or("unknown");let applicable=scope["current"]["details"]["actualCurrentApplicability"].as_str().unwrap_or("");if before==after&&applicable.is_empty(){continue;}let detail=scope_dag::describe_change(lang,scope);if !detail.is_empty()&&!details.contains(&detail){details.push(detail);}}
  if !details.is_empty(){lines.push(format!("{intro} {}",details.join(" ")));}else{lines.push(intro);}
 }
 if lines.is_empty(){return Ok(String::new());}lines.push(match lang{"fr"=>"Les exigences originales restent inchangées ; leurs conséquences doivent être réévaluées.","de"=>"Die ursprünglichen Anforderungen bleiben unverändert; ihre Folgen müssen neu bewertet werden.","ja"=>"元の要件は変更せず、その影響を再評価する必要があります。",_=>"The original requirements remain unchanged; their consequences need reassessment."}.into());Ok(lines.join("\n"))
}
/// Reuse original task identities and exact scoped condition dependencies
/// after intervening unrelated turns. Incomplete proof work is retained on
/// the original task record and revalidated against the next native grant.
pub(super) fn observe(s:&mut Interaction,grant:&Value,budget:u64,cancel:&AtomicBool)->Result<(),String>{
 if !matches!(s.phase.as_str(),"done"|"awaiting-action")||cancel.load(Ordering::Acquire)||!registered_utterance(&s.source){return Ok(());}
 let mut rows=entries(s);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut dirty=false;
 if let Some(record)=capture(s,grant,cancel)?{rows.retain(|r|r["taskIdentity"]!=record["taskIdentity"]);rows.insert(0,record);dirty=true;}
 let mutation=s.phase=="done"&&matches!(s.meaning["act"].as_str(),Some("assert"|"rule"));
 let affected=if mutation{affected(s)}else{BTreeSet::new()};let prior=if mutation{exact_prior_revisions(s)}else{BTreeSet::new()};
 let revision=&s.answers["sourceRevisionConversationRecord"];let revision_roots=if mutation{revision["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|*v!=s.source).map(str::to_owned).collect::<BTreeSet<_>>()}else{BTreeSet::new()};
 let mut changed_sources=BTreeSet::new();if mutation{
  for update in s.answers["goalAgendaUpdates"].as_array().into_iter().flatten(){if let Some(id)=update["goalSource"].as_str(){changed_sources.insert(id.to_owned());}}
  for update in s.answers["conversationPurposeUpdates"].as_array().into_iter().flatten(){if let Some(id)=update["originalQuestionSource"].as_str(){changed_sources.insert(id.to_owned());}}
 }
 let temporal_evidence=s.knowledge.bases.iter().any(|f|f.valid.from.is_some()||f.valid.until.is_some());
 let mut scope_previous=BTreeMap::<String,Value>::new();let mut demand=BTreeMap::<String,Atom>::new();let corrections=if mutation{source_revision_discourse::applicable_role_corrections(s)}else{vec![]};
 // Build exact source-indexed pending work, including any directly acquired
 // local bilingual role correction to an old original task condition.
 for record in &mut rows{
  let mut conditions=record["conditions"].as_array().cloned().unwrap_or_default();let mut pending=record["actualPendingConditionReassessments"].as_object().cloned().unwrap_or_default();
  let task_source=record["taskSource"].as_str().unwrap_or_default().to_owned();
  let input_changed=record["actualConditionEvidenceInputRevision"]!=json!(s.knowledge.revision);
  let time_changed=temporal_evidence&&record["actualConditionEvidenceTime"]!=json!(s.time);
  let require_full_reassessment=time_changed||(input_changed&&(!mutation||record["actualConditionEvidenceInputRevision"].is_null()))||record["reassessmentRequiredAfterWithdrawal"]==true;
  if input_changed||time_changed||record["reassessmentRequiredAfterWithdrawal"]==true{dirty=true;}
  if mutation&&revision_roots.iter().any(|id|record["sourceRoots"].as_array().into_iter().flatten().any(|v|v.as_str()==Some(id.as_str()))){changed_sources.insert(task_source.clone());}
  for cond in &mut conditions{
   let id=condition_identity(cond)?;let old_atom=exact_condition(cond);
   let mut changed_projection=false;
   if mutation{
    if let Some(projection)=local_repair(cond,&corrections){if cond["qualifiedCanonicalReading"]!=projection{cond["qualifiedCanonicalReading"]=projection;changed_projection=true;}}else if cond["qualifiedCanonicalReading"]["actualSourceLocalCorrectionRoleReceipts"].is_array(){cond["qualifiedCanonicalReading"]=Value::Null;changed_projection=true;}
   }
   let Some(atom)=exact_condition(cond)else{pending.remove(&id);continue;};
   let explicit=prior.contains(&atom.key())||old_atom.as_ref().is_some_and(|a|prior.contains(&a.key()));
   if require_full_reassessment||cond["lastActualProof"].is_null()||mutation&&(affected.contains(&predicate(&atom))||old_atom.as_ref().is_some_and(|a|affected.contains(&predicate(a)))||changed_projection||explicit){
    let mut entry=pending.get(&id).cloned().unwrap_or_else(||json!({"actualOriginalConditionIdentity":id,"originalPreviousActualStatus":cond["lastActualStatus"],"sourceRoots":[],"actualPriorPropositionExplicitlyRevised":false,"actualLocalMeaningProjectionChanged":false}));
    let mut triggers=entry["sourceRoots"].as_array().cloned().unwrap_or_default();let root=json!(s.source);if !triggers.contains(&root){triggers.push(root);}entry["sourceRoots"]=json!(triggers);entry["actualPriorPropositionExplicitlyRevised"]=json!(entry["actualPriorPropositionExplicitlyRevised"]==true||explicit);entry["actualLocalMeaningProjectionChanged"]=json!(entry["actualLocalMeaningProjectionChanged"]==true||changed_projection);entry["actualLatestTriggerKnowledgeRevision"]=json!(s.knowledge.revision);entry["actualCurrentQueryAtom"]=json!(atom);pending.insert(id.clone(),entry);dirty=true;
   }
   if pending.contains_key(&id)&&atom.predicate!="source_scoped_predication"{demand.insert(atom.key(),atom);}
  }
  let condition_roots=conditions.iter().flat_map(|v|source_roots(&v["qualifiedCanonicalReading"])).collect::<BTreeSet<_>>();record["actualCurrentConditionDependencySourceRoots"]=json!(condition_roots);record["actualConditionEvidenceInputRevision"]=json!(s.knowledge.revision);record["actualConditionEvidenceTime"]=json!(s.time);record["reassessmentRequiredAfterWithdrawal"]=json!(false);record["conditions"]=json!(conditions);record["actualPendingConditionReassessments"]=json!(pending);if !record["actualPendingConditionReassessments"].as_object().is_some_and(serde_json::Map::is_empty){dirty=true;
   if !record["actualOriginalTaskScopeDag"].is_null(){scope_previous.insert(task_source.to_owned(),record["actualCurrentTaskScopeAssessment"].clone());record["actualCurrentTaskScopeAssessment"]=scope_dag::evaluate(&record["actualOriginalTaskScopeDag"],&record["taskSource"],&record["originalObjectiveSha256"],record["conditions"].as_array().map(Vec::as_slice).unwrap_or(&[]),&record["actualPendingConditionReassessments"])?;}
  }
 }
 // Publish the exact outstanding queue before expensive closure work.
 // A later resource/cancellation boundary cannot drop the acquired task
 // source or pending original condition.
 if dirty{for record in &mut rows{*record=seal(record.clone())?;}if crate::cognition::workspace::serialized_extent(&rows)?.saturating_mul(8)>memory{return Err("E_RESOURCE: native task continuity source queue exceeds this grant".into());}write(s,&rows);}
 let mut remaining=budget;
 // A proof demand is finite and resumable in the native ReasonState. Use
 // only actual outstanding task conditions, not unrestricted global closure.
 if !demand.is_empty()&&remaining>0{
  let atoms=demand.into_values().collect::<Vec<_>>();
  if !s.knowledge.query_complete(&atoms){let res=s.knowledge.advance_native(remaining,memory,&atoms,cancel)?;remaining=remaining.saturating_sub(res["progress"]["workThisGrant"].as_u64().unwrap_or(0));}
 }
 let mut direct=BTreeMap::<String,Value>::new();let mut composed=BTreeMap::<String,Value>::new();let mut pending_count=0usize;
 for record in &mut rows{
  let mut conditions=record["conditions"].as_array().cloned().unwrap_or_default();let mut pending=record["actualPendingConditionReassessments"].as_object().cloned().unwrap_or_default();let mut changes=vec![];
  for cond in &mut conditions{
   let id=condition_identity(cond)?;let Some(trigger)=pending.get(&id).cloned()else{continue;};let Some(atom)=exact_condition(cond)else{continue;};
   let Some(proof)=super::condition_revalidation::evaluate(s,&atom,grant,&mut remaining,cancel)?else{continue;};
   let status=proof["status"].as_str().unwrap_or("unknown");let old=trigger["originalPreviousActualStatus"].as_str().unwrap_or("unassessed");
   if status!=old||trigger["actualPriorPropositionExplicitlyRevised"]==true||trigger["actualLocalMeaningProjectionChanged"]==true{
    changes.push(json!({"originalCondition":cond["atom"],"actualQueryAtom":atom,"conditionKind":cond["kind"],"actualComplexScopedConstituentOnly":cond["originalSourceEvidence"]["actualConstituentUnderComplexScope"]==true,"actualOriginalConditionScope":cond["originalSourceEvidence"],"previousActualStatus":old,"currentActualStatus":status,"currentProof":proof,"earlierStatementExplicitlyRevised":trigger["actualPriorPropositionExplicitlyRevised"],"actualLocalMeaningProjectionChanged":trigger["actualLocalMeaningProjectionChanged"],"sourceRoots":trigger["sourceRoots"],"originalConditionModified":false,"actualConditionTruthNotWholeObjectiveAchievement":true}));
   }
   cond["lastActualStatus"]=json!(status);cond["lastActualProof"]=proof;cond["lastActualProofRevision"]=json!(s.knowledge.revision);pending.remove(&id);dirty=true;
  }
  pending_count+=pending.len();record["conditions"]=json!(conditions);record["actualPendingConditionReassessments"]=json!(pending);
  if let Some(old)=scope_previous.remove(record["taskSource"].as_str().unwrap_or_default()){
  let next=scope_dag::evaluate(&record["actualOriginalTaskScopeDag"],&record["taskSource"],&record["originalObjectiveSha256"],record["conditions"].as_array().map(Vec::as_slice).unwrap_or(&[]),&record["actualPendingConditionReassessments"])?;
  let scope_changes=scope_dag::changes(&old,&next);if record["actualCurrentTaskScopeAssessment"]!=next{record["actualCurrentTaskScopeAssessment"]=next;dirty=true;}
  if !scope_changes.is_empty(){let id=record["taskSource"].as_str().unwrap_or_default().to_owned();changed_sources.insert(id.clone());composed.insert(id,json!(scope_changes));}}
  if !changes.is_empty(){let id=record["taskSource"].as_str().unwrap_or_default().to_owned();changed_sources.insert(id.clone());direct.insert(id,json!(changes));}
 }
 // Exact source dependency propagation is finite even through cycles.
 loop{let before=changed_sources.clone();for record in &rows{if record["sourceRoots"].as_array().into_iter().flatten().chain(record["actualCurrentConditionDependencySourceRoots"].as_array().into_iter().flatten()).filter_map(Value::as_str).any(|id|before.contains(id)){if let Some(id)=record["taskSource"].as_str(){changed_sources.insert(id.to_owned());}}}if before==changed_sources{break;}}
 let mut updates=vec![];
 for record in &mut rows{
  let id=record["taskSource"].as_str().unwrap_or_default();if changed_sources.contains(id){
   let dependencies=record["sourceRoots"].as_array().into_iter().flatten().chain(record["actualCurrentConditionDependencySourceRoots"].as_array().into_iter().flatten()).filter_map(Value::as_str).filter(|root|*root!=id&&changed_sources.contains(*root)).map(str::to_owned).collect::<Vec<_>>();
   let changes=direct.get(id).cloned().unwrap_or_else(||json!([]));
   let update=json!({"schema":SCHEMA,"taskIdentity":record["taskIdentity"],"taskSource":id,"newEvidenceSource":s.source,"knowledgeRevision":s.knowledge.revision,"directConditionChanges":changes,"actualComposedConditionChanges":composed.get(id),"actualCurrentTaskScopeAssessment":record["actualCurrentTaskScopeAssessment"],"changedSourceDependencies":dependencies,"actualPendingConditionCount":record["actualPendingConditionReassessments"].as_object().map_or(0,serde_json::Map::len),"reassessmentRequired":true,"originalObjectiveModified":false,"artifactModified":false,"actualExecutionPerformed":false,"externalEffectsAuthorized":false});
   record["lastReassessment"]=update.clone();updates.push(update);dirty=true;
  }
  *record=seal(record.clone())?;
 }
 if dirty{
  if crate::cognition::workspace::serialized_extent(&rows)?.saturating_mul(8)>memory{return Err("E_RESOURCE: native task continuity retained source ledger exceeds this grant".into());}
  write(s,&rows);
 }
 if pending_count>0{s.answers["actualPendingSourceTaskConditionReassessments"]=json!({"actualUnfinishedOriginalConditionCount":pending_count,"actualSourceProofDemandRetained":true,"actualOriginalObjectivesUnmodified":true,"externalEffectsAuthorized":false});}
 if !updates.is_empty(){let text=explain_updates(s,&updates,&rows,grant,&mut remaining,cancel)?;if !text.is_empty(){s.responses.push(json!({"basis":"source-task-continuity","text":text}));}s.answers["semanticTaskContinuityUpdates"]=json!(updates);}
 if remaining<budget{experience(s,"language.task-source-continuity",budget.saturating_sub(remaining),Some(pending_count==0),Value::Null);}Ok(())
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{entries(s).iter().flat_map(source_roots).collect()}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{
 let mut out=vec![];
 for mut r in entries(s){
  if r["taskSource"].as_str().is_some_and(|id|removed.contains(id)){continue;}
  if !source_roots(&r).is_disjoint(removed){
   if !source_roots(&r["actualOriginalTaskScopeDag"]).is_disjoint(removed){r["actualOriginalTaskScopeDag"]=Value::Null;r["actualOriginalTaskScopeDependencyWithdrawn"]=json!(true);}r["actualCurrentTaskScopeAssessment"]=Value::Null;
   if let Some(conditions)=r["conditions"].as_array_mut(){conditions.retain(|v|source_roots(&v["originalSourceEvidence"]).is_disjoint(removed));for v in conditions{if !source_roots(v).is_disjoint(removed){v["qualifiedCanonicalReading"]=Value::Null;v["lastActualStatus"]=Value::Null;v["lastActualProof"]=Value::Null;v["lastActualProofRevision"]=Value::Null;}}}
   if let Some(roots)=r["sourceRoots"].as_array_mut(){roots.retain(|v|v.as_str().is_some_and(|id|!removed.contains(id)));}
   if !source_roots(&r["actualObservedReusableProcedure"]).is_disjoint(removed){r["actualObservedReusableProcedure"]=Value::Null;}if let Some(current)=r["actualCurrentConditionDependencySourceRoots"].as_array_mut(){current.retain(|v|v.as_str().is_some_and(|id|!removed.contains(id)));}if let Some(pending)=r["actualPendingConditionReassessments"].as_object_mut(){pending.retain(|_,v|source_roots(v).is_disjoint(removed));}r.as_object_mut().map(|m|m.remove("lastReassessment"));r["reassessmentRequiredAfterWithdrawal"]=json!(true);
  }
  if let Ok(r)=seal(r){if valid(&r){out.push(r);}}
 }
 json!(out)
}
