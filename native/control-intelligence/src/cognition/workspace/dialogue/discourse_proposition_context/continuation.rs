//! A source-qualified ordinary discourse objective is a resumable proof
//! agenda. Its original proposition cohorts, requested speech purpose,
//! source time and current time remain independent. Native reasoning is
//! activated only for the dependency slice needed by that objective;
//! explanation and consequence are generated from actual proof structure.
use super::*;
const FIELD:&str="nativePropositionContextProofAgenda";
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Task{group_indices:Vec<usize>,time:Option<i64>,mode:String,atoms:Vec<Atom>,#[serde(default)] derived:Vec<Value>}
fn seal(body:&Value)->Result<Value,String>{Ok(json!({"body":body,"digest":digest("control.source-proposition-context-proof-agenda",body)?}))}
fn save(s:&mut Interaction,body:&Value)->Result<(),String>{s.discourse[FIELD]=seal(body)?;Ok(())}
fn identity(s:&Interaction,groups:&Value,intent:&Value)->Result<String,String>{digest("control.source-proposition-context-proof-identity",&json!([s.source,s.text,s.source_text_origin_offset,s.time,s.language,super::super::super::meaning_context::project_identity(s),groups,intent]))}
fn read(s:&Interaction)->Result<Value,String>{let row=&s.discourse[FIELD];let body=&row["body"];if row["digest"]!=digest("control.source-proposition-context-proof-agenda",body)?||body["identity"]!=identity(s,&body["groups"],&body["intent"])?{return Err("E_CONTINUATION: original proposition discourse proof agenda changed".into());}Ok(body.clone())}
fn charge(s:&mut Interaction,remaining:&mut u64,used:u64,mechanism:&str){let used=used.min(*remaining);*remaining-=used;experience(s,mechanism,used,None,Value::Null);}
fn group_atoms(group:&Value)->Result<Vec<Atom>,String>{let mut atoms=Vec::new();for row in group["actualGroundedPropositions"].as_array().into_iter().flatten(){let atom=decode::<Atom>(&row["atom"],"actual retained proposition scope")?;atom.validate(true)?;if !atoms.contains(&atom){atoms.push(atom);}}Ok(atoms)}
fn sig(atom:&Atom)->(String,usize,bool){(atom.predicate.clone(),atom.arguments.len(),atom.negative)}
/// Consequence asks for actual proof descendants of the selected source
/// proposition, not every unrelated consequence in the world. The native
/// demand engine computes the exact backward premises for every reachable
/// rule conclusion, retaining unrelated pending work.
fn dependency_slice(s:&Interaction,tasks:&[Task],consequence:bool,c:&AtomicBool)->Result<Vec<Atom>,String>{
 let mut signatures=BTreeSet::<(String,usize,bool)>::new();let mut queue=std::collections::VecDeque::new();for atom in tasks.iter().flat_map(|t|t.atoms.iter()){let key=sig(atom);if signatures.insert(key.clone()){queue.push_back(key);}}
 if consequence{let mut edges=BTreeMap::<(String,usize,bool),BTreeSet<(String,usize,bool)>>::new();
  for rule in &s.knowledge.rules{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native contextual consequence dependency slice".into());}if rule.epistemic.conditional(){continue;}let target=sig(&rule.conclusion);for premise in &rule.premises{edges.entry(sig(premise)).or_default().insert(target.clone());}}
  while let Some(key)=queue.pop_front(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native contextual consequence dependency slice".into());}for next in edges.get(&key).into_iter().flatten(){if signatures.insert(next.clone()){queue.push_back(next.clone());}}}
 }
 Ok(signatures.into_iter().map(|(predicate,arity,negative)|Atom{predicate,arguments:(0..arity).map(|i|json!({"var":format!("context_dependency_{i}")})).collect(),negative}).collect())
}
pub(super) fn begin(s:&mut Interaction,groups:Vec<Value>,intent:Value,language:String,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let op=intent["operation"].as_str().unwrap_or("");if !matches!(op,"verify"|"explain"|"consequence")||intent["isolatedConditionalScope"].is_object(){return Ok(false);}
 let context=super::super::semantic_context::reference_propositions(s);let mut tasks=vec![];for (i,group) in groups.iter().enumerate(){if group["actualOriginalSource"].as_str().is_none_or(|source|!context.iter_source_groups(source).any(|g|g==group)){return Ok(false);}let atoms=group_atoms(group)?;if atoms.is_empty(){return Ok(false);}
  let time=decode::<Option<i64>>(&group["originalQuestionTime"],"actual prior proposition temporal scope")?;
  tasks.push(Task{group_indices:vec![i],time,mode:if time==s.time{"retained-and-current"}else{"retained-original-time"}.into(),atoms:atoms.clone(),derived:vec![]});
  if time!=s.time{tasks.push(Task{group_indices:vec![i],time:s.time,mode:"current-question-time".into(),atoms,derived:vec![]});}
 }
 if tasks.is_empty(){return Ok(false);}
 let demand=dependency_slice(s,&tasks,op=="consequence",c)?;let groups=json!(groups);let original_task_count=tasks.len();
 let previous_language=std::mem::replace(&mut s.language,language);
 let body=json!({"identity":identity(s,&groups,&intent)?,"groups":groups,"intent":intent,"tasks":tasks,"demand":demand,"originalTaskCount":original_task_count,"stage":"reason","knowledgeRevision":null,"taskIndex":0,"queryCheckpoint":null,"actualVerifiedScopes":[],"actualConsequenceRows":[],"consequenceTimeIndex":0,"consequenceSlot":0,"actualReachedProofs":null,"actualConsequenceByAtom":{},"surfacePartIndex":0,"actualProofDiscourseParts":[]});
 let extent=crate::cognition::workspace::serialized_extent(s)?.saturating_add(crate::cognition::workspace::serialized_extent(&body)?).saturating_mul(8);if extent>grant["memoryBytes"].as_u64().unwrap_or(64<<20){s.language=previous_language;s.blocker=json!({"kind":"memory","minimumMemoryBytes":extent,"actualSelectedOriginalPropositionScopesPreserved":true});return Ok(true);}
 s.meaning=json!({"act":"source-proposition-discourse-query","actualOriginalContextOperation":intent,"actualRetainedPropositionGroups":groups,"actualResumableContextualProofAgenda":true,"sourceIdentityNotInferredFromLexicalSimilarity":true,"externalEffectsAuthorized":false});
 save(s,&body)?;s.phase="source-proposition-proof".into();s.blocker=Value::Null;Ok(true)
}
fn scope_record(s:&Interaction,task:&Task,ordinal:usize,proof:&Value)->Result<Value,String>{
 let id=digest("control.contextual-proof-scope",&json!([s.source,ordinal,task]))?;
 Ok(json!({"actualScopeIdentity":id,"originalGroupIndices":task.group_indices,"time":task.time,"mode":task.mode,"atoms":task.atoms,"actualDerivedConsequenceWitnesses":task.derived,"answer":proof,"actualIndependentSourceAndTimeScope":true,"absenceIsFalse":false}))
}
fn actual_slot(s:&Interaction,atom:&Atom,id:&str)->Option<usize>{let mut at=0;while let Some(slot)=s.knowledge.next_query_candidate(atom,at){at=slot.checked_add(1)?;if s.knowledge.beliefs.get(slot).and_then(Option::as_ref).is_some_and(|b|b.atom==*atom&&b.id==id){return Some(slot);}}None}
fn exact_seed_slots(s:&Interaction,scope:&Value)->Result<BTreeMap<usize,BTreeSet<usize>>,String>{
 let mut reached=BTreeMap::new();let group_indices=decode::<Vec<usize>>(&scope["originalGroupIndices"],"contextual consequence source groups")?;let time=decode::<Option<i64>>(&scope["time"],"actual contextual proof time")?;
 // Use each independently verified positive original proposition as a
 // seed. A refuted or conflicting conjunct never becomes an assumption.
 for row in scope["answer"]["conjuncts"].as_array().into_iter().flatten(){let atom=decode::<Atom>(&row["query"],"actual source consequence seed")?;
  if row["status"]!="supported"{continue;}for w in row["positive"].as_array().into_iter().flatten(){let Some(id)=w["belief"].as_str()else{continue;};let Some(slot)=actual_slot(s,&atom,id)else{continue;};let Some(b)=s.knowledge.beliefs[slot].as_ref()else{continue;};if b.atom==atom&&!b.epistemic.conditional()&&b.valid.contains(time)&&w["sources"]==json!(b.sources){reached.entry(slot).or_insert_with(BTreeSet::new).extend(group_indices.iter().copied());}}
 }
 // Native single ground query can carry its supporting proof in solutions
 // only; the same exact current source checks apply.
 if scope["answer"]["status"]=="supported"{for solution in scope["answer"]["solutions"].as_array().into_iter().flatten(){for w in solution["evidence"].as_array().into_iter().flatten(){let Some(id)=w["belief"].as_str()else{continue;};let Ok(atom)=decode::<Atom>(&w["atom"],"actual contextual solution proof atom")else{continue;};let Some(slot)=actual_slot(s,&atom,id)else{continue;};let Some(b)=s.knowledge.beliefs[slot].as_ref()else{continue;};if !b.epistemic.conditional()&&b.valid.contains(time)&&w["atom"]==json!(b.atom)&&w["sources"]==json!(b.sources){reached.entry(slot).or_insert_with(BTreeSet::new).extend(group_indices.iter().copied());}}}}
 Ok(reached)
}
fn original_scopes<'a>(s:&Interaction,body:&'a Value)->Result<&'a[Value],String>{let rows=body["actualVerifiedScopes"].as_array().ok_or("E_STATE: actual contextual proof scope ledger")?;let n=body["originalTaskCount"].as_u64().ok_or("E_STATE: original contextual proof task count")?as usize;if rows.len()<n{return Err("E_STATE: original contextual proof not complete".into());}exact_current_roots(s,body)?;Ok(&rows[..n])}
fn exact_current_roots(s:&Interaction,body:&Value)->Result<(),String>{let groups=body["groups"].as_array().ok_or("E_STATE: actual original contextual groups")?;let index=super::super::semantic_context::reference_propositions(s);if groups.iter().any(|g|g["actualOriginalSource"].as_str().is_none_or(|source|!index.iter_source_groups(source).any(|r|r==g))){return Err("E_CONTINUATION: prior proposition source no longer retained".into());}Ok(())}
fn consequence_step(s:&mut Interaction,body:&mut Value,remaining:&mut u64,memory:u64,c:&AtomicBool)->Result<bool,String>{
 let original=original_scopes(s,body)?;let times=original.iter().filter_map(|r|decode::<Option<i64>>(&r["time"],"actual contextual consequence time").ok()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();let ti=body["consequenceTimeIndex"].as_u64().unwrap_or(0)as usize;let Some(&time)=times.get(ti)else{return Ok(true);};
 let mut reached=if body["actualReachedProofs"].is_null(){let mut seeds=BTreeMap::<usize,BTreeSet<usize>>::new();for scope in original.iter().filter(|r|r["time"]==json!(time)){for (slot,groups)in exact_seed_slots(s,scope)?{seeds.entry(slot).or_default().extend(groups);}}seeds}else{decode::<BTreeMap<usize,BTreeSet<usize>>>(&body["actualReachedProofs"],"actual resumed contextual proof reachability")?};
 let mut consequences=decode::<BTreeMap<String,Value>>(&body["actualConsequenceByAtom"],"actual contextual consequence candidates")?;let mut pos=body["consequenceSlot"].as_u64().unwrap_or(0)as usize;let mut used=0u64;let mut resident=crate::cognition::workspace::serialized_extent(s)?.saturating_add(crate::cognition::workspace::serialized_extent(body)?).saturating_add(crate::cognition::workspace::serialized_extent(&reached)?).saturating_add(crate::cognition::workspace::serialized_extent(&consequences)?).saturating_mul(8);
 // Native belief slots are proof-topological; actual parent links, not
 // lexical affinity or temporal precedence, establish proof dependency.
 while pos<s.knowledge.beliefs.len()&&used<*remaining{
  if c.load(Ordering::Acquire){break;}let i=pos;pos+=1;used+=1;let Some(b)=s.knowledge.beliefs[i].as_ref()else{continue;};
  if b.epistemic.conditional()||!b.valid.contains(time)||b.rule.is_none(){continue;}let source_groups=b.parents.iter().filter_map(|p|reached.get(p)).flat_map(|g|g.iter().copied()).collect::<BTreeSet<_>>();if source_groups.is_empty()||s.knowledge.live_relation_beliefs(&b.atom.predicate,b.atom.arguments.len(),time).any(|p|p.atom==b.atom.opposite()&&!p.epistemic.conditional()){continue;}
  let Some(rule)=rule_replay(s,b,time)?else{continue;};let was_seed=reached.contains_key(&i);let witness=json!({"belief":b.id,"actualSourceRoots":b.sources,"actualRuleReplay":rule});
  let extra=if was_seed{(source_groups.len()as u64).saturating_mul(256)}else{crate::cognition::workspace::serialized_extent(&witness)?.saturating_mul(24).saturating_add((source_groups.len()as u64).saturating_mul(256)).saturating_add(1024)};
  if resident.saturating_add(extra)>memory{pos=i;used=used.saturating_sub(1);s.blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(extra),"actualUnprocessedProofSlot":i,"actualContextualConsequenceProgressRetained":true});break;}
  resident=resident.saturating_add(extra);reached.entry(i).or_default().extend(source_groups.iter().copied());if was_seed{continue;}
  let entry=consequences.entry(b.atom.key()).or_insert_with(||json!({"actualConsequenceAtom":b.atom,"actualOriginalSourceGroupOrdinals":[],"actualAlternativeNativeDerivations":[],"actualDerivationBelief":b.id,"actualSourceRoots":b.sources,"actualRuleReplay":rule,"actualConclusionTime":time,"nativeProofDependencyFromPriorProposition":true,"actualCausalIdentificationEstablished":false}));
  let mut sources=decode::<BTreeSet<usize>>(&entry["actualOriginalSourceGroupOrdinals"],"consequence source sets").unwrap_or_default();sources.extend(source_groups);entry["actualOriginalSourceGroupOrdinals"]=json!(sources);entry["actualAlternativeNativeDerivations"].as_array_mut().ok_or("E_STATE: alternative proof consequence")?.push(witness);
 }
 charge(s,remaining,used,"language.contextual-consequence-proof-dependency");
 if pos<s.knowledge.beliefs.len(){body["actualReachedProofs"]=json!(reached);body["actualConsequenceByAtom"]=json!(consequences);body["consequenceSlot"]=json!(pos);return Ok(false);}
 let mut tasks=vec![];let mut proof_rows=vec![];for result in consequences.into_values(){let atom=decode::<Atom>(&result["actualConsequenceAtom"],"actual proof descendant")?;let group_indices=decode::<Vec<usize>>(&result["actualOriginalSourceGroupOrdinals"],"actual original premises cohort ordinals")?;let task=Task{group_indices,time,mode:"derived-consequence".into(),atoms:vec![atom],derived:vec![result.clone()]};tasks.push(json!(task));proof_rows.push(result);}body["tasks"].as_array_mut().ok_or("E_STATE: contextual consequence task ledger")?.extend(tasks);body["actualConsequenceRows"].as_array_mut().ok_or("E_STATE: actual consequence proofs")?.extend(proof_rows);
 body["actualReachedProofs"]=Value::Null;body["actualConsequenceByAtom"]=json!({});body["consequenceSlot"]=json!(0);body["consequenceTimeIndex"]=json!(ti+1);Ok(ti+1>=times.len())
}
fn make_answers(s:&mut Interaction,body:&Value)->Result<(),String>{
 let scopes=body["actualVerifiedScopes"].as_array().ok_or("E_STATE: exact contextual proof scopes")?;let groups=body["groups"].as_array().ok_or("E_STATE: original prior proposition scopes")?;let mut revalidated=Vec::new();let mut visited=BTreeSet::new();let mut times=BTreeSet::<Option<i64>>::new();
 for scope in scopes{let time=decode::<Option<i64>>(&scope["time"],"actual contextual evaluation time")?;times.insert(time);if scope["mode"]=="derived-consequence"{continue;}
  for index in scope["originalGroupIndices"].as_array().into_iter().flatten().filter_map(Value::as_u64){if !visited.insert(index){continue;}let Some(group)=groups.get(index as usize)else{continue;};for claim in group["actualGroundedPropositions"].as_array().into_iter().flatten(){let mut row=super::super::semantic_context::reassess(s,group,claim)?;row["actualIndependentOriginalAndCurrentProofScopes"]=json!(true);if !revalidated.contains(&row){revalidated.push(row);}}}
 }
 s.answers=json!({"status":"source-proposition-discourse-query","actualRevalidatedOriginalPropositions":revalidated,"actualContextualProofQueryScopes":scopes,"actualLogicalDerivations":body["actualConsequenceRows"],"actualIndependentLogicalConsequences":body["actualConsequenceRows"],"actualNativeSurfaces":[],"actualOriginalPropositionTimes":times,"originalPropositionTime":if times.len()==1{*times.first().unwrap()}else{None},"independentTemporalScopes":times.len()>1,"actualContextualDependencyClosureComplete":true,"actualConsequenceDependencySearchComplete":body["intent"]["operation"]=="consequence","currentFactualContextUnmodified":true,"sourceTruthIndependentlyEstablished":false,"causalIdentificationEstablished":false,"externalEffectsAuthorized":false});Ok(())
}
fn time_heading(language:&str,time:Option<i64>,current:Option<i64>)->String{let t=time.map(|v|v.to_string()).unwrap_or_else(||match language{"fr"=>"non précisée","de"=>"nicht angegeben",_=>"unspecified"}.into());match(language,time==current){("fr",true)=>format!("Dans le contexte actuel ({t}) :"),("de",true)=>format!("Im aktuellen Kontext ({t}):"),("fr",false)=>format!("Dans le contexte temporel d'origine ({t}) :"),("de",false)=>format!("Im ursprünglichen zeitlichen Kontext ({t}):"),(_,true)=>format!("At the current scope ({t}):"),_=>format!("At the original time ({t}):")}}
fn finish(s:&mut Interaction,body:&Value)->Result<(),String>{
 let parts=body["actualProofDiscourseParts"].as_array().ok_or("E_STATE: contextual proof discourse parts")?;let mut blocks=Vec::new();let mut surfaces=vec![];let distinct_times=parts.iter().map(|r|r["time"].to_string()).collect::<BTreeSet<_>>();let mut last_time=None::<Option<i64>>;for part in parts{let text=part["text"].as_str().unwrap_or("");if text.is_empty(){continue;}let time=decode::<Option<i64>>(&part["time"],"actual realized contextual proof time")?;if distinct_times.len()>1&&last_time!=Some(time){blocks.push(format!("{}\n{text}",time_heading(&s.language,time,s.time)));}else{blocks.push(text.to_owned());}last_time=Some(time);
  for paragraph in part["proof"]["program"]["paragraphs"].as_array().into_iter().flatten().filter(|r|r["segment"]=="direct-answer"){for slot in paragraph["slots"].as_array().into_iter().flatten().filter_map(Value::as_u64){let atom=part["proof"]["program"]["nodes"][slot.to_string()]["atom"].clone();if atom.is_object(){surfaces.push(json!({"actualAtom":atom,"actualNativeSurface":paragraph["text"],"actualProofTemporalScope":time}));}}}
 }
 if body["intent"]["operation"]=="consequence"&&body["actualConsequenceCount"]==0{blocks.push(message(&s.language,"none").into());}
 if blocks.is_empty(){blocks.push(match s.language.as_str(){"fr"=>"Je ne peux pas établir ces propositions dans les contextes demandés.","de"=>"Ich kann diese Aussagen in den erfragten Kontexten nicht belegen.",_=>"I can't establish those propositions in the requested contexts."}.into());}
 s.answers["actualContextualProofDiscourseParts"]=json!(parts);s.answers["actualNativeSurfaces"]=json!(surfaces);
 s.responses.push(json!({"text":blocks.join("\n\n"),"basis":"native-contextual-proof-discourse-with-original-source-and-temporal-scopes"}));s.discourse.as_object_mut().map(|o|o.remove(FIELD));s.phase="done".into();s.blocker=Value::Null;s.pending=None;Ok(())
}
/// Called by the common proof discourse program. A temporal part is not
/// a terminal response; the parent agenda resumes and composes all parts.
pub(super) fn complete_part(s:&mut Interaction,text:String,mut proof:Value,time:Option<i64>)->Result<(),String>{
 let mut body=read(s)?;if body["stage"]!="realize"||body["pendingScopeSelection"]!=proof["program"]["queryOutcome"]["actualContextualProofScopeOrdinals"]||proof["program"]["queryOutcome"]["actualProofEvaluationTime"]!=json!(time){return Err("E_STATE: contextual proof discourse parent scope changed".into());}
 let selected=decode::<Vec<usize>>(&body["pendingScopeSelection"],"actual contextual discourse completed scope indices")?;let mut completed=decode::<BTreeSet<usize>>(&body["completedScopeIndices"],"contextual discourse completed scopes")?;if selected.iter().any(|i|!completed.insert(*i)){return Err("E_INTEGRITY: duplicate contextual proof discourse scope".into());}
 if let Some(program)=proof["program"].as_object_mut(){for key in ["pending","renderOrder","renderIndex","associationIndex","dependentGroups","classSurfacePending","groupTrace"]{program.remove(key);}}
 let parts=body["actualProofDiscourseParts"].as_array_mut().ok_or("E_STATE: contextual proof discourse parts")?;parts.push(json!({"time":time,"text":text,"proof":proof,"actualScopeOrdinals":selected}));
 body["completedScopeIndices"]=json!(completed);body["pendingScopeSelection"]=Value::Null;body["actualContextualScopeAdmissionHint"]=Value::Null;let i=body["surfacePartIndex"].as_u64().unwrap_or(0);body["surfacePartIndex"]=json!(i+1);save(s,&body)?;s.phase="source-proposition-proof".into();s.blocker=Value::Null;Ok(())
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let mut body=read(s)?;exact_current_roots(s,&body)?;s.blocker=Value::Null;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut work=grant["work"].as_u64().unwrap_or(0);
 loop{
  if c.load(Ordering::Acquire){save(s,&body)?;s.blocker=json!({"kind":"interrupted","actualContextualProofAgendaRetained":true});return Ok(());}
  let extent=crate::cognition::workspace::serialized_extent(s)?.saturating_add(crate::cognition::workspace::serialized_extent(&body)?).saturating_mul(8);if extent>memory{save(s,&body)?;s.blocker=json!({"kind":"memory","minimumMemoryBytes":extent,"actualContextualProofAgendaRetained":true});return Ok(());}
  if work==0{save(s,&body)?;s.blocker=Value::Null;return Ok(());}
  match body["stage"].as_str().unwrap_or(""){
   "reason"=>{let demand=decode::<Vec<Atom>>(&body["demand"],"actual contextual proof dependency demand")?;let result=s.knowledge.advance_native(work,memory,&demand,c)?;charge(s,&mut work,result["progress"]["workThisGrant"].as_u64().unwrap_or(0),"language.contextual-proof-dependency-closure");if result["complete"]!=true{save(s,&body)?;s.blocker=json!({"kind":result["suspensionReason"].as_str().unwrap_or("work-grant"),"actualContextualProofAgendaRetained":true});return Ok(());}body["knowledgeRevision"]=json!(s.knowledge.revision);body["stage"]=json!("query");}
   "query"=>{if body["knowledgeRevision"]!=json!(s.knowledge.revision){return Err("E_CONTINUATION: native contextual proof revision changed".into());}let i=body["taskIndex"].as_u64().unwrap_or(0)as usize;let Some(task)=body["tasks"].as_array().and_then(|v|v.get(i)).cloned()else{if body["intent"]["operation"]=="consequence"&&body["consequenceSearchComplete"]!=true{body["stage"]=json!("consequences");continue;}make_answers(s,&body)?;body["actualContextualScopeLedgerDigest"]=json!(digest("control.contextual-proof-scope-ledger",&s.answers["actualContextualProofQueryScopes"])?);body["actualConsequenceCount"]=json!(body["actualConsequenceRows"].as_array().map_or(0,Vec::len));for key in ["actualVerifiedScopes","tasks","demand","actualConsequenceRows","actualReachedProofs","actualConsequenceByAtom"]{body.as_object_mut().map(|m|m.remove(key));}body["completedScopeIndices"]=json!([]);body["stage"]=json!("realize");continue;};let task=decode::<Task>(&task,"actual contextual proof task")?;
    let mut local=grant.clone();local["work"]=json!(work);local["memoryBytes"]=json!(memory.saturating_sub(extent));let result=match query::execute(&s.knowledge,&task.atoms,task.time,body.get("queryCheckpoint").filter(|v|!v.is_null()),&local,query::Projection::Bindings,None,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{save(s,&body)?;s.blocker=json!({"kind":if e.starts_with("E_CANCELLED"){"interrupted"}else{"primitive-grant"},"detail":e,"actualContextualProofAgendaRetained":true});return Ok(());},Err(e)=>return Err(e)};charge(s,&mut work,result["progress"]["workThisGrant"].as_u64().unwrap_or(0),"language.contextual-source-proof-query");if result["complete"]!=true{body["queryCheckpoint"]=result["checkpoint"].clone();save(s,&body)?;s.blocker=result["blocker"].clone();return Ok(());}let record=scope_record(s,&task,i,&result["answer"])?;body["actualVerifiedScopes"].as_array_mut().ok_or("E_STATE: exact contextual proof scope ledger")?.push(record);body["queryCheckpoint"]=Value::Null;body["taskIndex"]=json!(i+1);}
   "consequences"=>{if consequence_step(s,&mut body,&mut work,memory,c)?{body["consequenceSearchComplete"]=json!(true);body["stage"]=json!("query");}else{save(s,&body)?;if s.blocker["kind"]!="memory"{s.blocker=Value::Null;}return Ok(());}}
   "realize"=>{
    let rows=s.answers["actualContextualProofQueryScopes"].as_array().ok_or("E_STATE: actual contextual source proof scopes")?;
    if body["actualContextualScopeLedgerDigest"]!=digest("control.contextual-proof-scope-ledger",&s.answers["actualContextualProofQueryScopes"])?{return Err("E_CONTINUATION: contextual proof ledger changed before realization".into());}
    let completed=decode::<BTreeSet<usize>>(&body["completedScopeIndices"],"actual completed contextual discourse scopes")?;if completed.len()==rows.len(){return finish(s,&body);}
    let mut pending=BTreeMap::<Option<i64>,Vec<usize>>::new();for(i,row)in rows.iter().enumerate(){if !completed.contains(&i){let time=decode::<Option<i64>>(&row["time"],"actual contextual proof realization time")?;pending.entry(time).or_default().push(i);}}
    let Some((time,indices))=pending.into_iter().next()else{return finish(s,&body);};
    // Retain every original scope, but admit only the proof graph portion
    // supported by this actual physical grant. No fixed content ceiling.
    let budget=memory.saturating_sub(extent).max(1)/16;let mut estimated=0u64;let mut selected=vec![];
    let hint=body["actualContextualScopeAdmissionHint"].as_u64().map(|n|n as usize);for i in indices{if hint.is_some_and(|n|selected.len()>=n){break;}let cost=crate::cognition::workspace::serialized_extent(&rows[i])?.saturating_mul(2);if !selected.is_empty()&&estimated.saturating_add(cost)>budget{break;}estimated=estimated.saturating_add(cost);selected.push(i);}
    body["pendingScopeSelection"]=json!(selected);save(s,&body)?;let mut local=grant.clone();local["work"]=json!(work);
    match super::super::proof_discourse_program::begin_contextual(s,&selected,time,&local,c){Ok(true)=>return Ok(()),Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{if selected.len()>1{body["actualContextualScopeAdmissionHint"]=json!(selected.len().div_ceil(2));save(s,&body)?;}s.blocker=json!({"kind":if e.starts_with("E_CANCELLED"){"interrupted"}else{"primitive-grant"},"detail":e,"actualContextualProofAgendaRetained":true});return Ok(());},Err(e)=>return Err(e),Ok(false)=>{if selected.len()>1{body["actualContextualScopeAdmissionHint"]=json!(selected.len().div_ceil(2));save(s,&body)?;}s.blocker=json!({"kind":"memory","actualContextualProofAgendaRetained":true,"actualOriginalScopeAwaitingCommonMeaningGraphAdmission":true});return Ok(());}}
   }
   _=>return Err("E_STATE: unknown contextual proof agenda phase".into())
  }
 }
}
