//! General inductive relational mechanism acquisition from independently
//! supplied original source records. Discover connected multi-premise rule
//! structures from actual shared entities, not a predefined domain
//! vocabulary. Negative examples are explicit contrary original outcomes;
//! absence is never treated as a negative observation. The learned rule
//! remains conditional, even after independent held-source success.
use super::{Atom,Bindings,Rule,Epistemic,unify_atom,variables};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};


#[derive(Clone,Deserialize)]
#[serde(deny_unknown_fields)]
struct OriginalRecord{id:String,facts:Vec<Atom>,outcome:Atom}
#[derive(Clone,Serialize,Deserialize)]
struct Case{root:String,pin:String,id:String,facts:Vec<Atom>,outcome:Atom,expected:bool}
#[derive(Clone,Serialize,Deserialize)]
struct Candidate{head:Atom,body:Vec<Atom>,seed_root:String}
struct Search<'a>{work:u64,requested:u64,cancel:&'a AtomicBool,exhausted:bool}
impl Search<'_>{fn take(&mut self,n:u64)->Result<bool,String>{if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native relational mechanism acquisition".into());}if self.requested.saturating_sub(self.work)<n{self.exhausted=true;return Ok(false);}self.work+=n;Ok(true)}}
fn pin(value:&Value)->Result<String,String>{asterion_store::operative::digest("control.inductive.relational.mechanism",value).map_err(|e|e.to_string())}
fn signature(a:&Atom)->(String,usize){(a.predicate.clone(),a.arguments.len())}
fn source_cases(q:&Value,memory:u64)->Result<(Vec<Case>,Vec<Case>),String>{
 let rows=q["relationalSources"].as_array().ok_or("E_INPUT: original relational acquisition sources")?;
 if rows.is_empty()||rows.len() as u64>memory/512{return Err("E_RESOURCE: original source inventory extent".into());}
 let mut bytes=0u64;let mut fit=vec![];let mut held=vec![];let mut root_partition=BTreeMap::<String,String>::new();let mut pin_partition=BTreeMap::<String,String>::new();let mut record_ids=BTreeSet::new();let mut record_pins=BTreeMap::<String,String>::new();
 for row in rows{
  let root=row["sourceRoot"].as_str().filter(|v|!v.is_empty()).ok_or("E_PROVENANCE: exact original source root")?;
  let partition=row["partition"].as_str().filter(|v|matches!(*v,"fit"|"held")).ok_or("E_EVALUATION: independent source partition")?;
  let text=row["originalText"].as_str().ok_or("E_INPUT: exact original relational source bytes")?;let sha=asterion_store::persistence::hash(text.as_bytes());
  if row["sourceSha256"].as_str()!=Some(sha.as_str()){return Err("E_INTEGRITY: original relational source digest".into());}
  bytes=bytes.saturating_add(text.len()as u64);if bytes>memory/12{return Err("E_RESOURCE: original relational source extent".into());}
  for (map,key) in [(&mut root_partition,root.to_owned()),(&mut pin_partition,sha.clone())]{if map.insert(key,partition.into()).is_some_and(|p|p!=partition){return Err("E_EVALUATION: fit and held source lineage overlap".into());}}
  let raw:Value=serde_json::from_str(text).map_err(|_|"E_TYPE: original relational evidence JSON")?;
  let pointers=row["recordPointers"].as_array().ok_or("E_INPUT: explicit original record pointers")?;
  if pointers.is_empty(){return Err("E_INPUT: no original source records".into());}
  for pointer in pointers{let pointer=pointer.as_str().ok_or("E_TYPE: original record pointer")?;let value=raw.pointer(pointer).ok_or("E_PROVENANCE: original record pointer unavailable")?;
   let original:OriginalRecord=serde_json::from_value(value.clone()).map_err(|_|"E_TYPE: exact original relational record")?;
   if original.id.is_empty()||!record_ids.insert((root.to_owned(),original.id.clone())){return Err("E_PROVENANCE: distinct original observation record".into());}
   original.outcome.validate(true)?;for a in &original.facts{a.validate(true)?;}
   let key=pin(value)?;if let Some(previous)=record_pins.insert(key,partition.into()){if previous!=partition{return Err("E_EVALUATION: exact held relational record already in fit".into());}continue;}
   let mut facts=original.facts;facts.sort_by_key(Atom::key);facts.dedup();
   // An outcome may not be furnished to the candidate as its own premise.
   if facts.iter().any(|a|a==&original.outcome||a==&original.outcome.opposite()){return Err("E_SCOPE: original outcome also occurs in candidate input facts".into());}
   let expected=!original.outcome.negative;let case=Case{root:root.into(),pin:sha.clone(),id:original.id,facts,outcome:original.outcome,expected};
   if partition=="fit"{fit.push(case);}else{held.push(case);}
   if (fit.len()+held.len())as u64>memory/512{return Err("E_RESOURCE: original relational case memory grant".into());}
  }
 }
 Ok((fit,held))
}
fn variable_for(value:&Value,slots:&mut Vec<Value>)->Value{
 if let Some(i)=slots.iter().position(|v|v==value){return json!({"var":format!("v{i}")});}let i=slots.len();slots.push(value.clone());json!({"var":format!("v{i}")})
}
fn shared_constants(fit:&[Case])->BTreeMap<(String,usize,String),BTreeSet<String>>{
 let mut counts=BTreeMap::<(String,usize,String),BTreeSet<String>>::new();for c in fit.iter().filter(|c|c.expected){for atom in &c.facts{for(i,v)in atom.arguments.iter().enumerate(){if v.is_string()||v.is_boolean()||v.is_number(){if !c.outcome.arguments.contains(v){counts.entry((atom.index_key(),i,v.to_string())).or_default().insert(c.root.clone());}}}}}counts
}
fn structural_pattern(value:&Value,slots:&mut Vec<Value>,structured:bool,depth:usize)->Value{
 if slots.iter().any(|v|v==value)||!structured||depth>=8{return variable_for(value,slots);}
 match value{
  Value::Array(values)=>Value::Array(values.iter().map(|v|structural_pattern(v,slots,structured,depth+1)).collect()),
  Value::Object(map)=>Value::Object(map.iter().map(|(k,v)|(k.clone(),structural_pattern(v,slots,structured,depth+1))).collect()),
  _=>variable_for(value,slots)
 }
}
fn compile(seed:&Case,selected:&[usize],keep_constants:bool,structured:bool,constants:&BTreeMap<(String,usize,String),BTreeSet<String>>)->Option<Candidate>{
 let mut slots=vec![];let head=Atom{predicate:seed.outcome.predicate.clone(),arguments:seed.outcome.arguments.iter().map(|v|structural_pattern(v,&mut slots,structured,0)).collect(),negative:false};
 let mut order=selected.to_vec();order.sort_by_key(|&i|(seed.facts[i].index_key(),i));
 let mut body=vec![];for i in order{let fact=&seed.facts[i];let args=fact.arguments.iter().enumerate().map(|(i,v)|{
  if keep_constants&&!slots.contains(v)&&constants.get(&(fact.index_key(),i,v.to_string())).is_some_and(|roots|roots.len()>=2){v.clone()}else{structural_pattern(v,&mut slots,structured,0)}
 }).collect();body.push(Atom{predicate:fact.predicate.clone(),negative:fact.negative,arguments:args});}
 let bound=body.iter().flat_map(|a|a.arguments.iter().flat_map(variables)).collect::<BTreeSet<_>>();
 if !head.arguments.iter().flat_map(variables).all(|v|bound.contains(&v)){return None;}
 body.sort_by_key(Atom::key);body.dedup();if body.is_empty(){return None;}
 Some(Candidate{head,body,seed_root:seed.root.clone()})
}
fn nested_terms(values:&[Value])->Vec<Value>{
 let mut terms=vec![];let mut pending=values.iter().map(|v|(v,0usize)).collect::<Vec<_>>();while let Some((v,d))=pending.pop(){if terms.len()>=256{break;}if !terms.contains(v){terms.push(v.clone());}if d<8{match v{Value::Array(a)=>pending.extend(a.iter().map(|x|(x,d+1))),Value::Object(o)=>pending.extend(o.values().map(|x|(x,d+1))),_=>{}}}}
 terms
}
fn connected(seed:&Case,selected:&[usize])->Vec<Value>{
 let mut terms=nested_terms(&seed.outcome.arguments);for &i in selected{for v in nested_terms(&seed.facts[i].arguments){if !terms.contains(&v){terms.push(v);}}}terms
}
fn matches(candidate:&Candidate,case:&Case,search:&mut Search)->Result<Option<bool>,String>{
 let goal=Atom{negative:false,..case.outcome.clone()};let mut bindings=Bindings::new();
 if !unify_atom(&candidate.head,&goal,&mut bindings)?{return Ok(Some(false));}
 let mut index=BTreeMap::<String,Vec<&Atom>>::new();for a in &case.facts{index.entry(a.index_key()).or_default().push(a);}
 let mut stack=vec![(candidate.body.iter().enumerate().map(|(i,_)|i).collect::<Vec<_>>(),bindings)];
 while let Some((remaining,bindings))=stack.pop(){if !search.take(1)?{return Ok(None);}if remaining.is_empty(){return Ok(Some(true));}
  let choice=*remaining.iter().min_by_key(|&&i|index.get(&candidate.body[i].index_key()).map(Vec::len).unwrap_or(0)).ok_or("E_STATE: relational induction agenda")?;
  let mut later=remaining;later.retain(|&i|i!=choice);
  for fact in index.get(&candidate.body[choice].index_key()).into_iter().flatten(){if !search.take(1)?{return Ok(None);}let mut next=bindings.clone();if unify_atom(&candidate.body[choice],fact,&mut next)?{stack.push((later.clone(),next));}}
 }
 Ok(Some(false))
}
fn fits(candidate:&Candidate,cases:&[Case],search:&mut Search)->Result<Option<bool>,String>{
 for case in cases{let Some(actual)=matches(candidate,case,search)?else{return Ok(None);};if actual!=case.expected{return Ok(Some(false));}}Ok(Some(true))
}
fn validate_fit(fit:&[Case])->Result<(),String>{
 if fit.len()<3||fit.iter().map(|c|&c.root).collect::<BTreeSet<_>>().len()<2||fit.iter().map(|c|&c.pin).collect::<BTreeSet<_>>().len()<2{return Err("E_EVALUATION: independent original construction source groups required".into());}
 if !fit.iter().any(|c|c.expected)||!fit.iter().any(|c|!c.expected){return Err("E_EVALUATION: construction requires explicit positive and negative original outcomes".into());}
 let goal=signature(&fit[0].outcome);if fit.iter().any(|c|signature(&c.outcome)!=goal){return Err("E_INPUT: related original objective predicate and arity required".into());}Ok(())
}
fn lineage(q:&Value,partition:&str)->Result<BTreeSet<String>,String>{let mut out=BTreeSet::new();for row in q["relationalSources"].as_array().into_iter().flatten().filter(|r|r["partition"]==partition){let pin=row["sourceSha256"].as_str().ok_or("E_PROVENANCE: original relational content pin")?;out.insert(pin.into());for value in row["originalIndependentWitnessSha256s"].as_array().into_iter().flatten(){let pin=value.as_str().filter(|x|x.len()==64&&x.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("E_PROVENANCE: original upstream relational source pin")?;out.insert(pin.into());}}Ok(out)}
fn frozen_seal(body:Value)->Result<Value,String>{Ok(json!({"digest":pin(&body)?,"body":body}))}
fn freeze_cases(fit:&[Case],q:&Value,search:&mut Search)->Result<Value,String>{
 validate_fit(fit)?;
let constants=shared_constants(fit);
 let mut positive_roots=BTreeSet::new();let mut positive_pins=BTreeSet::new();let seeds=fit.iter().filter(|c|c.expected&&positive_roots.insert(c.root.clone())&&positive_pins.insert(c.pin.clone())).collect::<Vec<_>>();
 if seeds.len()<2{return Err("E_EVALUATION: positive transfer across independent original sources required".into());}
 let mut seen=BTreeSet::new();let mut successful=Vec::<Candidate>::new();let mut candidate_count=0usize;let mut bounded=false;let beam=(search.requested as f64).sqrt().max(128.) as usize;
 'seeds: for seed in seeds{
  let mut frontier=vec![Vec::<usize>::new()];
  for depth in 1..=seed.facts.len(){
   let mut next=BTreeSet::<Vec<usize>>::new();
   for partial in &frontier{let terms=connected(seed,partial);
    for (i,fact) in seed.facts.iter().enumerate(){if !search.take(1)?{break 'seeds;}if partial.contains(&i)||(!seed.outcome.arguments.is_empty()&&!nested_terms(&fact.arguments).iter().any(|v|terms.contains(v))){continue;}let mut body=partial.clone();body.push(i);body.sort_unstable();next.insert(body);if next.len()>beam.saturating_mul(4){bounded=true;break;}}
   }
   let mut ranked=next.into_iter().map(|row|{
    let connected=connected(seed,&row);
    let coverage=seed.outcome.arguments.iter().filter(|v|row.iter().any(|&i|nested_terms(&seed.facts[i].arguments).contains(v))).count();
    // Prefer original role coverage, then joint-node connections. General
    // names/values never determine a domain-specific algorithm family.
    let repetitions=row.iter().map(|&i|seed.facts[i].arguments.len()).sum::<usize>().saturating_sub(connected.len());
    (std::cmp::Reverse(coverage),std::cmp::Reverse(repetitions),row)
   }).collect::<Vec<_>>();ranked.sort();if ranked.len()>beam{bounded=true;ranked.truncate(beam);}
   frontier=ranked.into_iter().map(|(_,_,row)|row).collect();
   for body in &frontier{for (keep,structured) in [(false,false),(true,false),(false,true),(true,true)]{
    let Some(candidate)=compile(seed,body,keep,structured,&constants)else{continue;};let key=pin(&json!({"head":candidate.head,"body":candidate.body}))?;
    if !seen.insert(key){continue;}candidate_count+=1;if candidate_count as u64>search.requested{bounded=true;break 'seeds;}
    let Some(ok)=fits(&candidate,fit,search)?else{break 'seeds;};
    if ok{successful.push(candidate);}
   }}
   // An exact minimal source-fitting body exists at this depth. Longer
   // alternatives remain conceptually possible; no held outcome was used.
   if successful.iter().any(|c|c.body.len()<=depth){break;}
  }
 }
 if search.exhausted{return Ok(json!({"state":"source-search-resource-suspended","workUsed":search.work,"candidateCount":candidate_count,"generalizedRuleQualified":false,"heldEvaluationAccessed":false,"externalEffectsAuthorized":false}));}
 if successful.is_empty(){return Ok(json!({"state":"no-fit-qualified-rule-in-bounded-search","workUsed":search.work,"candidateCount":candidate_count,"searchBounded":bounded,"generalizedRuleQualified":false,"heldEvaluationAccessed":false,"externalEffectsAuthorized":false}));}
 frozen_report(fit,lineage(q,"fit")?,successful,candidate_count,bounded)
}
fn frozen_report(fit:&[Case],fit_lineage:BTreeSet<String>,mut successful:Vec<Candidate>,candidate_count:usize,bounded:bool)->Result<Value,String>{
 let minimum=successful.iter().map(|c|c.body.len()).min().unwrap_or(0);successful.retain(|c|c.body.len()==minimum);
 // Freeze the complete source-fit-minimal hypothesis set before held
 // execution. Never use an independent held result to add a premise or
 // silently retune a rule. All alternatives must make the held outcome.
 let mut frozen=successful.into_iter().map(|c|Ok((pin(&json!({"head":c.head,"body":c.body}))?,c))).collect::<Result<Vec<_>,String>>()?;frozen.sort_by(|a,b|a.0.cmp(&b.0));
 let manifest=pin(&json!(frozen.iter().map(|(id,_)|id).collect::<Vec<_>>()))?;

 let fit_pins=fit.iter().map(|c|(c.root.clone(),c.pin.clone())).collect::<BTreeSet<_>>();let inputs=fit.iter().map(|c|pin(&json!(c.facts))).collect::<Result<BTreeSet<_>,_>>()?;
 let candidates=frozen.iter().map(|(id,c)|json!({"ruleDigest":id,"originalSeedRoot":c.seed_root,"head":c.head,"premises":c.body})).collect::<Vec<_>>();
 // Distinguish candidate mechanisms by actual structural premises, rather
 // than inventing outcomes for an unobserved hypothetical experiment.
 let mut contrasts=Vec::new();for(i,(id,a))in frozen.iter().enumerate(){for(j,(other,b))in frozen.iter().enumerate().skip(i+1){if contrasts.len()>=64{break;}let aa=a.body.iter().map(Atom::key).collect::<BTreeSet<_>>();let bb=b.body.iter().map(Atom::key).collect::<BTreeSet<_>>();if aa==bb{continue;}
  let left=a.body.iter().filter(|x|!bb.contains(&x.key())).map(|x|json!({"predicate":x.predicate,"arity":x.arguments.len(),"negative":x.negative})).collect::<Vec<_>>();let right=b.body.iter().filter(|x|!aa.contains(&x.key())).map(|x|json!({"predicate":x.predicate,"arity":x.arguments.len(),"negative":x.negative})).collect::<Vec<_>>();contrasts.push(json!({"candidatePair":[id,other],"leftDistinctPremiseRoles":left,"rightDistinctPremiseRoles":right,"actualCandidateIndexes":[i,j],"requiresOriginalMatchedContextAndExplicitObservedOutcome":true,"unobservedOutcomeInvented":false,"externalEffectsAuthorized":false}));}}
 let body=json!({"schema":"asterion.control.frozen-native-relational-hypothesis-set/1","originalFitSourcePins":fit_pins,"originalFitUpstreamContentPins":fit_lineage,"fitOriginalRecordCount":fit.len(),"fitInputRelationPins":inputs,"originalTargetSignature":signature(&fit[0].outcome),"candidateCount":candidate_count,"searchBounded":bounded,"frozenCandidateSetSha256":manifest,"candidateRules":candidates,"prospectiveDiscriminatingObservationRequirements":contrasts,"heldEvaluationAccessed":false,"historicalOutcomeValuesRetained":false,"activationAuthorized":false,"externalEffectsAuthorized":false});
 Ok(json!({"state":"source-relational-hypotheses-frozen","frozen":frozen_seal(body)?,"heldEvaluationAccessed":false,"generalizedRuleQualified":false,"externalEffectsAuthorized":false}))
}
fn start_held(held:&[Case],q:&Value,frozen:&Value)->Result<HeldCursor,String>{
 let b=&frozen["body"];if frozen["digest"]!=pin(b)?||b["schema"]!="asterion.control.frozen-native-relational-hypothesis-set/1"||b["heldEvaluationAccessed"]!=false||b["historicalOutcomeValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||b["activationAuthorized"]!=false{return Err("E_INTEGRITY: frozen original relational hypotheses changed".into());}
 let fit_pins=serde_json::from_value::<BTreeSet<(String,String)>>(b["originalFitSourcePins"].clone()).map_err(|_|"E_EVIDENCE: frozen fit source pins")?;
 let fit_content=serde_json::from_value::<BTreeSet<String>>(b["originalFitUpstreamContentPins"].clone()).map_err(|_|"E_EVIDENCE: frozen fit source lineage")?;let held_content=lineage(q,"held")?;
 let fit_inputs=serde_json::from_value::<BTreeSet<String>>(b["fitInputRelationPins"].clone()).map_err(|_|"E_EVIDENCE: frozen fit input pins")?;
 let fit_count=b["fitOriginalRecordCount"].as_u64().ok_or("E_EVIDENCE: frozen fit count")?;let target=serde_json::from_value::<(String,usize)>(b["originalTargetSignature"].clone()).map_err(|_|"E_EVIDENCE: frozen target signature")?;
 let held_pins=held.iter().map(|c|(c.root.clone(),c.pin.clone())).collect::<BTreeSet<_>>();let fit_roots=fit_pins.iter().map(|(r,_)|r.as_str()).collect::<BTreeSet<_>>();
 if fit_pins.len()<2||fit_count<3||held.len()<2||!held.iter().any(|c|c.expected)||!held.iter().any(|c|!c.expected)||!fit_content.is_disjoint(&held_content)||held_pins.iter().any(|(r,p)|fit_roots.contains(r.as_str())||fit_pins.iter().any(|(_,x)|x==p)){return Err("E_EVALUATION: independent contrasting held source groups required".into());}
 for c in held{if signature(&c.outcome)!=target||fit_inputs.contains(&pin(&json!(c.facts))?){return Err("E_EVALUATION: held original relation signature or input context overlaps fit".into());}}
 let rows=b["candidateRules"].as_array().filter(|a|!a.is_empty()).ok_or("E_INTEGRITY: bounded frozen relational candidates")?;
 let mut ids=Vec::new();let mut candidates=Vec::new();for r in rows{let id=r["ruleDigest"].as_str().ok_or("E_INTEGRITY: frozen candidate pin")?.to_owned();let head=serde_json::from_value::<Atom>(r["head"].clone()).map_err(|_|"E_INTEGRITY: frozen head")?;let premises=serde_json::from_value::<Vec<Atom>>(r["premises"].clone()).map_err(|_|"E_INTEGRITY: frozen premises")?;let seed=r["originalSeedRoot"].as_str().filter(|x|fit_roots.contains(*x)).ok_or("E_INTEGRITY: original fit seed root")?.to_owned();if id!=pin(&json!({"head":head,"body":premises}))?||signature(&head)!=target||ids.contains(&id){return Err("E_INTEGRITY: frozen original candidate mechanism changed".into());}ids.push(id.clone());candidates.push((id,Candidate{head,body:premises,seed_root:seed}));}
 let manifest=pin(&json!(ids))?;if b["frozenCandidateSetSha256"]!=manifest{return Err("E_INTEGRITY: frozen candidate set changed".into());}
 Ok(HeldCursor{frozen:frozen.clone(),held:held.to_vec(),fit_pins,held_pins,fit_content,held_content,fit_inputs,fit_count,manifest,candidates,assessed:vec![],qualified:vec![],position:0,pending:None,outcomes:vec![],work_total:0,native_pending:None,native_program_version:3})
}
#[derive(Serialize,Deserialize)]struct HeldCursor{frozen:Value,held:Vec<Case>,fit_pins:BTreeSet<(String,String)>,held_pins:BTreeSet<(String,String)>,fit_content:BTreeSet<String>,held_content:BTreeSet<String>,fit_inputs:BTreeSet<String>,fit_count:u64,manifest:String,candidates:Vec<(String,Candidate)>,assessed:Vec<Value>,qualified:Vec<Rule>,position:usize,pending:Option<Eval>,outcomes:Vec<Value>,work_total:u64,#[serde(default)]native_pending:Option<NativePending>,#[serde(default="legacy_rule_program_version")]native_program_version:u8}
fn legacy_rule_program_version()->u8{1}
#[derive(Serialize,Deserialize)]struct NativePending{predicted:bool,checkpoint:Value}
fn resume_held(mut state:HeldCursor,search:&mut Search,memory:u64)->Result<Value,String>{
 let dep=state.fit_pins.union(&state.held_pins).map(|(r,_)|r.clone()).collect::<BTreeSet<_>>();
 while state.position<state.candidates.len(){
  if !search.take(1)?{break;}
  let mut pending=state.pending.take().unwrap_or_else(||{let (id,candidate)=&state.candidates[state.position];Eval{candidate:candidate.clone(),id:id.clone(),case_index:0,stack:None}});
  let observed=state.held.get(pending.case_index).ok_or("E_INTEGRITY: held observation position")?;
  let rule=Rule{id:format!("source-induced:{}",pending.id),premises:pending.candidate.body.clone(),conclusion:pending.candidate.head.clone(),sources:dep.iter().cloned().collect(),epistemic:Epistemic::Hypothesis};
  let program=super::rule_program::compile_rule_version(&rule,state.native_program_version).ok();
  let resumed=state.native_pending.take();
  let predicted=if let Some(ref prior)=resumed{prior.predicted}else{let Some(value)=continue_fit_match(&mut pending,observed,search)?else{state.pending=Some(pending);break;};value};
  let mut execution=Value::Null;
  if let Some(program)=program.as_ref(){
   let input=super::rule_program::original_input(&observed.facts,&Atom{negative:false,..observed.outcome.clone()})?;
   let checkpoint=if let Some(prior)=resumed{prior.checkpoint}else{super::super::continuation::start(program,&input)?};
   let available=search.requested.saturating_sub(search.work);
   if available==0{state.native_pending=Some(NativePending{predicted,checkpoint});state.pending=Some(pending);break;}
   let native=super::super::continuation::resume(&checkpoint,&json!({"steps":available,"memoryBytes":memory}),search.cancel)?;
   let used=native["receipt"]["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: owned relational proof execution work")?;
   if !search.take(used)?{return Err("E_EVIDENCE: native relational program exceeded granted work".into());}
   if native["state"]=="suspended"{let Some(next)=native.get("checkpoint")else{return Err("E_RESOURCE: native relational execution blocked without resumable state".into());};state.native_pending=Some(NativePending{predicted,checkpoint:next.clone()});state.pending=Some(pending);break;}
   if native["state"]=="completed"{
    let program_digest=asterion_store::operative::digest("control.continuation.program",program).map_err(|e|e.to_string())?;
    let input_digest=asterion_store::operative::digest("control.continuation.input",&input).map_err(|e|e.to_string())?;
    if native["receipt"]["sourceProgramDigest"]!=program_digest||native["receipt"]["inputDigest"]!=input_digest{return Err("E_INTEGRITY: native relational continuation changed exact program or source input".into());}
   execution=json!({"actualOwnedProgramDigest":pin(program)?,"exactOriginalInputDigest":pin(&input)?,"actualNativeConditionalPrediction":native["result"],"actualNativeExecutionReceipt":native["receipt"],"actualNativeAgreesWithInterpreter":native["result"].as_bool()==Some(predicted),"actualNativeMatchesOriginalOutcome":native["result"].as_bool()==Some(observed.expected)});}else{execution=json!({"actualOwnedProgramDigest":pin(program)?,"actualNativeExecutionBlocked":true,"actualNativeExecutionBlocker":native["blocker"]});}
  }
  let actual_case=super::relational_context_identity::original_record_case(&observed.pin,&original_relational_input_pin(&observed.facts)?,&super::relational_context_identity::anonymous_query_pin(&Atom{negative:false,..observed.outcome.clone()}),&json!(observed.expected));
  let mut comparison=json!({"actualExactIndependentRelationalCase":actual_case,"originalObservationId":observed.id,"sourceRoot":observed.root,"sourceSha256":observed.pin,"exactOriginalInputRelationDigest":pin(&json!(observed.facts))?,"actualObservedOutcomePolarity":observed.expected,"actualFrozenCandidatePrediction":predicted,"actualPredictionMatched":predicted==observed.expected,"actualOwnedNativeExecution":execution});
  comparison["actualOriginalNativeComparisonDigest"]=json!(asterion_store::persistence::hash(comparison.to_string().as_bytes()));state.outcomes.push(comparison);
  pending.case_index+=1;pending.stack=None;
  if pending.case_index<state.held.len(){state.pending=Some(pending);continue;}
  let pass=state.outcomes.iter().all(|o|o["actualPredictionMatched"]==true);
  let rule=Rule{id:format!("source-induced:{}",pending.id),premises:pending.candidate.body,conclusion:pending.candidate.head,sources:dep.iter().cloned().collect(),epistemic:Epistemic::Hypothesis};super::reason::validate_rule(&rule)?;
  let executable=pass&&program.is_some()&&state.outcomes.iter().all(|o|o["actualOwnedNativeExecution"]["actualNativeAgreesWithInterpreter"]==true&&o["actualOwnedNativeExecution"]["actualNativeMatchesOriginalOutcome"]==true);
  state.assessed.push(json!({"ruleDigest":pending.id,"originalSeedRoot":pending.candidate.seed_root,"actualFrozenCandidateRule":rule,"allIndependentlyObservedHeldOutcomesMatched":pass,"actualIndependentlyQualifiedOwnedProgram":if executable{program}else{None},"actualOwnedProgramIndependentlyQualified":executable,"actualOwnedProgramLoweringVersion":state.native_program_version,"actualIndependentOutcomeComparisons":std::mem::take(&mut state.outcomes)}));if pass{state.qualified.push(rule);}state.position+=1;
 }
 state.work_total=state.work_total.saturating_add(search.work);
 if state.position<state.candidates.len(){let body=serde_json::to_value(&state).map_err(|e|e.to_string())?;return Ok(json!({"state":"independent-source-assessment-resource-suspended","checkpoint":frozen_seal(body)?,"workUsed":search.work,"actualAssessmentWorkTotal":state.work_total,"frozenCandidateSetSha256":state.manifest,"generalizedRuleQualified":false,"heldEvaluationAccessed":true,"externalEffectsAuthorized":false}));}
 let HeldCursor{frozen,held,fit_pins,held_pins,fit_content,held_content,fit_inputs,fit_count,manifest,assessed,qualified,work_total,..}=state;let b=&frozen["body"];let source_pins=fit_pins.union(&held_pins).cloned().collect::<BTreeSet<_>>();let dep=source_pins.iter().map(|(r,_)|r.clone()).collect::<BTreeSet<_>>();let held_inputs=held.iter().map(|c|pin(&json!(c.facts))).collect::<Result<BTreeSet<_>,_>>()?;
 let surviving=qualified.iter().filter_map(|r|r.id.strip_prefix("source-induced:")).collect::<BTreeSet<_>>();let unresolved=b["prospectiveDiscriminatingObservationRequirements"].as_array().into_iter().flatten().filter(|r|r["candidatePair"].as_array().is_some_and(|p|p.iter().all(|id|id.as_str().is_some_and(|x|surviving.contains(x))))).cloned().collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.independently-qualified-relational-mechanism/1","state":if qualified.is_empty(){"candidate-rules-refuted"}else{"source-validated-conditional-mechanism-alternatives"},"frozenCandidateSetSha256":manifest,"fitOriginalRecordCount":fit_count,"heldOriginalRecordCount":held.len(),"candidateCount":b["candidateCount"],"workUsed":work_total,"searchBounded":b["searchBounded"],"candidateRules":qualified,"independentAssessment":assessed,"originalSourcePins":source_pins,"originalFitSourcePins":fit_pins,"originalIndependentHeldSourcePins":held_pins,"originalFitSourceGroups":fit_pins.len(),"originalIndependentHeldSourceGroups":held_pins.len(),"originalFitUpstreamContentPins":fit_content,"originalIndependentHeldUpstreamContentPins":held_content,"originalFitInputRelationPins":fit_inputs,"originalIndependentHeldInputRelationPins":held_inputs,"exactFitHeldSourceAndInputDisjoint":true,"actualSourceRoots":dep,"generalizedRuleQualified":!qualified.is_empty(),"actualRemainingConditionalExplanationAlternatives":unresolved,"heldOutcomesUsedToSelectOrFitMechanism":false,"causalDirectionEstablished":false,"semanticTruthEstablished":false,"worldStateModified":false,"activationAuthorized":false,"externalEffectsAuthorized":false}))
}
fn assess_cases(held:&[Case],q:&Value,frozen:&Value,search:&mut Search,memory:u64)->Result<Value,String>{resume_held(start_held(held,q,frozen)?,search,memory)}

fn budget(q:&Value)->Result<(u64,u64),String>{let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let work=q["grant"]["work"].as_u64().unwrap_or(500000);if memory==0||work==0{return Err("E_RESOURCE: genuine relational acquisition grant required".into());}Ok((memory,work))}
const FIT_CURSOR:&str="asterion.control.resumable-native-relational-fit/1";
#[derive(Serialize,Deserialize)]struct Partial{seed:usize,chosen:Vec<usize>,variant:usize,next_fact:usize}
#[derive(Serialize,Deserialize)]struct JoinFrame{remaining:Vec<usize>,bindings:Bindings,next_fact:usize}
#[derive(Serialize,Deserialize)]struct Eval{candidate:Candidate,id:String,case_index:usize,stack:Option<Vec<JoinFrame>>}
#[derive(Serialize,Deserialize)]struct FitCursor{schema:String,fit:Vec<Case>,fit_lineage:BTreeSet<String>,agenda:VecDeque<Partial>,queued:BTreeSet<(usize,Vec<usize>)>,seen:BTreeSet<String>,successful:Vec<Candidate>,pending:Option<Eval>,best_depth:Option<usize>,work_total:u64}
fn start_resumable_fit(q:&Value,memory:u64)->Result<FitCursor,String>{
 let(fit,held)=source_cases(q,memory)?;if !held.is_empty(){return Err("E_SCOPE: held source must remain unopened during relational construction".into());}validate_fit(&fit)?;
 let mut roots=BTreeSet::new();let mut pins=BTreeSet::new();let mut agenda=VecDeque::new();let mut queued=BTreeSet::new();
 for(i,case)in fit.iter().enumerate(){if case.expected{roots.insert(case.root.clone());pins.insert(case.pin.clone());agenda.push_back(Partial{seed:i,chosen:vec![],variant:4,next_fact:0});queued.insert((i,vec![]));}}
 if roots.len()<2||pins.len()<2{return Err("E_EVALUATION: positive transfer across independent original sources required".into());}
 Ok(FitCursor{schema:FIT_CURSOR.into(),fit,fit_lineage:lineage(q,"fit")?,agenda,queued,seen:BTreeSet::new(),successful:vec![],pending:None,best_depth:None,work_total:0})
}
fn fit_cursor(v:&FitCursor)->Result<Value,String>{frozen_seal(serde_json::to_value(v).map_err(|e|e.to_string())?)}
fn open_fit(q:&Value)->Result<FitCursor,String>{let v=&q["checkpoint"];if q.get("relationalSources").is_some()||v["digest"]!=pin(&v["body"])?{return Err("E_INTEGRITY: exact native relational fit cursor and no additional original source".into());}
 let s:FitCursor=serde_json::from_value(v["body"].clone()).map_err(|e|e.to_string())?;if s.schema!=FIT_CURSOR||s.agenda.iter().any(|a|a.seed>=s.fit.len()||a.variant>4||a.next_fact>s.fit[a.seed].facts.len()||a.chosen.iter().any(|&i|i>=s.fit[a.seed].facts.len()))||s.pending.as_ref().is_some_and(|p|p.case_index>=s.fit.len()){return Err("E_INTEGRITY: native relational fit cursor extent".into());}validate_fit(&s.fit)?;Ok(s)}
fn continue_fit_match(eval:&mut Eval,case:&Case,search:&mut Search)->Result<Option<bool>,String>{
 if eval.stack.is_none(){let target=Atom{negative:false,..case.outcome.clone()};let mut bindings=Bindings::new();if !unify_atom(&eval.candidate.head,&target,&mut bindings)?{return Ok(Some(false));}eval.stack=Some(vec![JoinFrame{remaining:(0..eval.candidate.body.len()).collect(),bindings,next_fact:0}]);}
 let stack=eval.stack.as_mut().unwrap();loop{if stack.is_empty(){return Ok(Some(false));}if !search.take(1)?{return Ok(None);}let frame=stack.last_mut().unwrap();if frame.remaining.is_empty(){return Ok(Some(true));}
 let choice=*frame.remaining.iter().min_by_key(|&&i|case.facts.iter().filter(|a|a.index_key()==eval.candidate.body[i].index_key()).count()).ok_or("E_STATE: relational fit join frame")?;
 if frame.next_fact>=case.facts.len(){stack.pop();continue;}let fact=&case.facts[frame.next_fact];frame.next_fact+=1;if fact.index_key()!=eval.candidate.body[choice].index_key(){continue;}let mut bindings=frame.bindings.clone();if unify_atom(&eval.candidate.body[choice],fact,&mut bindings)?{let mut remaining=frame.remaining.clone();remaining.retain(|&i|i!=choice);stack.push(JoinFrame{remaining,bindings,next_fact:0});}
 }
}
fn resume_fit(mut state:FitCursor,memory:u64,work:u64,cancel:&AtomicBool)->Result<Value,String>{
 let mut search=Search{work:0,requested:work,cancel,exhausted:false};let constants=shared_constants(&state.fit);let mut resource_pending=false;let mut resident=serde_json::to_vec(&state).map_err(|e|e.to_string())?.len()as u64;let mut added=0usize;
 loop{
  if !search.take(1)?{break;}
  if let Some(mut pending)=state.pending.take(){let case=&state.fit[pending.case_index];match continue_fit_match(&mut pending,case,&mut search)?{None=>{state.pending=Some(pending);break;},Some(actual)=>{if actual!=case.expected{continue;}pending.case_index+=1;pending.stack=None;if pending.case_index==state.fit.len(){let depth=pending.candidate.body.len();state.best_depth=Some(state.best_depth.map_or(depth,|old|old.min(depth)));state.successful.push(pending.candidate);}else{state.pending=Some(pending);}continue;}}}
  let Some(mut partial)=state.agenda.pop_front()else{break;};if state.best_depth.is_some_and(|d|partial.chosen.len()>d){break;}
  let seed=&state.fit[partial.seed];
  if partial.variant<4{let variant=partial.variant;partial.variant+=1;let candidate=compile(seed,&partial.chosen,variant%2==1,variant>=2,&constants);state.agenda.push_front(partial);if let Some(candidate)=candidate{let id=pin(&json!({"head":candidate.head,"body":candidate.body}))?;if state.seen.insert(id.clone()){state.pending=Some(Eval{candidate,id,case_index:0,stack:None});}}continue;}
  if state.best_depth.is_some_and(|d|partial.chosen.len()>=d)||partial.next_fact>=seed.facts.len(){continue;}
  // Keep the entire connected breadth frontier, resource-sized rather than
  // imposing a fixed maximum premise count, beam width or seed count.
  let i=partial.next_fact;partial.next_fact+=1;let shared=connected(seed,&partial.chosen);
  if !partial.chosen.contains(&i)&&(seed.outcome.arguments.is_empty()||nested_terms(&seed.facts[i].arguments).iter().any(|v|shared.contains(v))){
   let mut chosen=partial.chosen.clone();chosen.push(i);chosen.sort_unstable();let key=(partial.seed,chosen.clone());
   if !state.queued.contains(&key){
    if added%128==0{resident=serde_json::to_vec(&state).map_err(|e|e.to_string())?.len()as u64;}let extra=512+chosen.len()as u64*24;
    if resident.saturating_add(extra)>memory/4{partial.next_fact-=1;state.agenda.push_front(partial);resource_pending=true;break;}
    resident=resident.saturating_add(extra);added+=1;state.queued.insert(key);state.agenda.push_back(Partial{seed:partial.seed,chosen,variant:0,next_fact:0});
   }
  }
  state.agenda.push_front(partial);
 }
 state.work_total=state.work_total.saturating_add(search.work);
 let incomplete=resource_pending||search.exhausted&&(state.pending.is_some()||!state.agenda.is_empty());
 if incomplete{return Ok(json!({"state":"source-search-resource-suspended","checkpoint":fit_cursor(&state)?,"workUsed":search.work,"actualConstructionWorkTotal":state.work_total,"actualPendingConnectedAlternatives":state.agenda.len(),"candidateCount":state.seen.len(),"sourceHypothesisDepthEstablished":state.best_depth,"resourcePressure":if resource_pending{"retained-frontier-memory"}else{"native-work-grant"},"generalizedRuleQualified":false,"heldEvaluationAccessed":false,"externalEffectsAuthorized":false}));}
 if state.successful.is_empty(){return Ok(json!({"state":"no-fit-qualified-rule-in-bounded-search","workUsed":state.work_total,"candidateCount":state.seen.len(),"searchBounded":false,"generalizedRuleQualified":false,"heldEvaluationAccessed":false,"externalEffectsAuthorized":false}));}
 frozen_report(&state.fit,state.fit_lineage,state.successful,state.seen.len(),false)
}
pub(in crate::cognition) fn freeze_original(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let(memory,work)=budget(q)?;let s=if q.get("checkpoint").is_some(){open_fit(q)?}else{if q["relationalSources"].as_array().is_none_or(|a|a.iter().any(|r|r["partition"]!="fit")){return Err("E_SCOPE: held source must remain unopened during relational construction".into());}start_resumable_fit(q,memory)?};resume_fit(s,memory,work,cancel)
}
pub(in crate::cognition) fn assess_original(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let(memory,work)=budget(q)?;let mut search=Search{work:0,requested:work,cancel,exhausted:false};if q.get("checkpoint").is_some(){let v=&q["checkpoint"];if q.get("relationalSources").is_some()||v["digest"]!=pin(&v["body"])?{return Err("E_INTEGRITY: exact native held cursor and no additional original source".into());}let state:HeldCursor=serde_json::from_value(v["body"].clone()).map_err(|e|e.to_string())?;if state.position>=state.candidates.len()||state.pending.as_ref().is_some_and(|p|p.case_index>=state.held.len())||state.held.is_empty(){return Err("E_INTEGRITY: exact held cursor extent".into());}return resume_held(state,&mut search,memory);}
 if q["relationalSources"].as_array().is_none_or(|a|a.iter().any(|r|r["partition"]!="held")){return Err("E_SCOPE: construction source may not reopen during frozen held assessment".into());}let(fit,held)=source_cases(q,memory)?;if !fit.is_empty(){return Err("E_SCOPE: construction source may not reopen during frozen held assessment".into());}assess_cases(&held,q,&q["frozen"],&mut search,memory)
}
pub(super) fn acquire(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let(memory,work)=budget(q)?;let(fit,held)=source_cases(q,memory)?;let mut search=Search{work:0,requested:work,cancel,exhausted:false};let frozen=freeze_cases(&fit,q,&mut search)?;
 if frozen["state"]!="source-relational-hypotheses-frozen"{return Ok(frozen);}assess_cases(&held,q,&frozen["frozen"],&mut search,memory)
}
pub(in crate::cognition) fn predict_conditional(rule:&Rule,facts:&[Atom],query:&Atom,work:u64,cancel:&AtomicBool)->Result<Option<bool>,String>{Ok(predict_conditional_measured(rule,facts,query,work,cancel)?.0)}
pub(in crate::cognition) fn predict_conditional_measured(rule:&Rule,facts:&[Atom],query:&Atom,work:u64,cancel:&AtomicBool)->Result<(Option<bool>,u64),String>{
 super::reason::validate_rule(rule)?;if rule.epistemic!=Epistemic::Hypothesis||rule.conclusion.negative{return Err("E_SCOPE: exact source-qualified conditional relation mechanism required".into());}query.validate(true)?;for a in facts{a.validate(true)?;}
 let mut input=facts.to_vec();input.sort_by_key(Atom::key);input.dedup();let target=Atom{negative:false,..query.clone()};if input.iter().any(|a|a==&target||a==&target.opposite()){return Err("E_SCOPE: current original outcome also supplied as a predictive premise".into());}
 let candidate=Candidate{head:rule.conclusion.clone(),body:rule.premises.clone(),seed_root:String::new()};let case=Case{root:String::new(),pin:String::new(),id:String::new(),facts:input,outcome:target,expected:false};let mut search=Search{work:0,requested:work,cancel,exhausted:false};let result=matches(&candidate,&case,&mut search)?;Ok((result,search.work))
}

/// Same normalized input identity is used by construction, blind
/// assessment and later independent source transfer.
pub(in crate::cognition) fn original_relational_input_pin(facts:&[Atom])->Result<String,String>{let mut a=facts.to_vec();a.sort_by_key(Atom::key);a.dedup();pin(&json!(a))}
