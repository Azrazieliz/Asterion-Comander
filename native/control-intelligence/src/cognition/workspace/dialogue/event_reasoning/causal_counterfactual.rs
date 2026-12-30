//! Counterfactual sensitivity of the actual reported explanation network.
//! This is graph-level sensitivity, not a structural causal model or a
//! prediction that a hypothetical physical outcome will occur.
use super::*;

#[derive(Clone)]
struct Hyperedge{causes:Vec<String>,effect:String,witness:Value,chronology:Value,usable:bool}
struct Network<'a>{edges:Vec<Hyperedge>,incoming:BTreeMap<String,Vec<usize>>,outgoing:BTreeMap<String,Vec<usize>>,skipped_group:Vec<Value>,unavailable_occurrences:BTreeSet<String>,budget:u64,memory:u64,extent:u64,omitted:bool,cancel:&'a AtomicBool}
fn event_match(ev:&BTreeMap<String,Event>,a:&Atom)->Vec<String>{
 if a.validate(true).is_err(){return vec![];}
 if a.predicate=="event_relation"{
  if let Some(id)=a.arguments.first().and_then(Value::as_str){if let Some(e)=ev.get(id){if a.predicate=="event_relation"&&a.arguments.get(1).and_then(Value::as_str)!=Some(e.predicate.as_str()){return vec![];}return vec![id.to_owned()];}}
  return vec![];
 }
 // A canonical relational proposition only supplies a candidate occurrence
 // alignment, not an assertion that state and event identity are equivalent.
 if !(1..=2).contains(&a.arguments.len()){return vec![];}
 ev.values().filter(|e|e.predicate==a.predicate&&e.roles.get("subject")==a.arguments.first()&&a.arguments.get(1).is_none_or(|v|e.roles.get("object")==Some(v))
  &&(a.arguments.len()==2||!e.roles.contains_key("object"))).map(|e|e.event.clone()).collect()
}
fn unique_alignment(s:&Interaction,ev:&BTreeMap<String,Event>,a:&Atom,cancel:&AtomicBool)->Option<Value>{
 let ids=event_match(ev,a);if ids.len()>1{return None;}if let [id]=ids.as_slice(){let e=ev.get(id)?;
 return Some(json!({"originalAtom":a,"candidateOccurrence":describe(e),"explicitEventIdentity":a.predicate=="event_relation","ordinaryPropositionNotSameAsOccurrence":a.predicate!="event_relation","uniqueExactRoleAlignmentAmongRetainedEvents":true}));}
 // Only independently qualified exact role mappings may bridge source
 // languages. Identical translated words or event descriptions alone do
 // not identify an occurrence. Preserve ambiguous occurrence matches.
 let mut mapped=BTreeMap::<String,Vec<Value>>::new();for row in role_equivalence_learning::correction_candidates(s,a,cancel){if row["sourceDisjointValidated"]!=true{continue;}let Ok(atom)=decode::<Atom>(&row["atom"],"causal source role projection")else{continue;};if atom.negative!=a.negative{continue;}for id in event_match(ev,&atom){mapped.entry(id).or_default().push(row.clone());}}
 if mapped.len()!=1{return None;}let(id,evidence)=mapped.into_iter().next()?;let e=ev.get(&id)?;
 Some(json!({"originalAtom":a,"candidateOccurrence":describe(e),"actualQualifiedSourceRoleAlignment":evidence,"explicitEventIdentity":false,"ordinaryPropositionNotSameAsOccurrence":true,"uniqueExactRoleAlignmentAmongRetainedEvents":true,"crossLanguageRoleIdentityNotOccurrenceProof":true}))
}
impl Network<'_>{
 fn charge(&mut self,work:u64,bytes:u64)->bool{
  if self.cancel.load(Ordering::Acquire)||self.budget<work||self.extent.saturating_add(bytes)>self.memory{
   self.omitted=true;return false;
  }
  self.budget-=work;self.extent=self.extent.saturating_add(bytes);true
 }
}
// Compare complete source occurrence inventories and exact signed facts.
// The physical grant bounds acquired work, not the number of source
// mechanisms, structural depth, antecedents or jointly reported effects.
fn build<'a>(s:&Interaction,ev:&BTreeMap<String,Event>,targets:&BTreeSet<String>,grant:&Value,cancel:&'a AtomicBool)->Network<'a>{
 let mut net=Network{edges:vec![],incoming:BTreeMap::new(),outgoing:BTreeMap::new(),skipped_group:vec![],unavailable_occurrences:BTreeSet::new(),
    budget:grant["work"].as_u64().unwrap_or(0).saturating_mul(7)/8,memory:grant["memoryBytes"].as_u64().unwrap_or(64<<20)/2,extent:0,omitted:false,cancel};
 let valid=|f:&semantic::Fact|!f.epistemic.conditional()&&f.valid.contains(s.time);
 let mut opposition=BTreeSet::<String>::new();
 for f in &s.knowledge.bases{
  if !net.charge(1,0){return net;}
  if valid(f)&&f.atom.negative&&matches!(f.atom.predicate.as_str(),"event_before"|"event_reported_cause"|"event_reported_group_relation"){
   if !net.charge(0,128+f.atom.key().len() as u64){return net;}
   opposition.insert(f.atom.opposite().key());
  }
 }
 let mut chronology=Vec::<Edge>::new();let mut chronological_index=BTreeMap::<String,Vec<usize>>::new();
 let mut candidates=Vec::<(Vec<String>,Vec<String>,&semantic::Fact,bool)>::new();
 let mut candidate_by_effect=BTreeMap::<String,Vec<usize>>::new();
 for f in &s.knowledge.bases{
  if !net.charge(1,0){return net;}
  if !valid(f)||f.atom.negative||f.sources.is_empty(){continue;}
  let atom=&f.atom;let opposed=opposition.contains(&atom.key());
  if atom.predicate=="event_before"{
   let [a,b]=atom.arguments.as_slice()else{continue;};let(Some(a),Some(b))=(a.as_str(),b.as_str())else{continue;};
   if opposed||!ev.contains_key(a)||!ev.contains_key(b){continue;}
   let fact=json!({"fact":f.id,"atom":atom,"sources":f.sources,"kind":"original-attributed-event-relation"});
   let extent=crate::cognition::workspace::json_wire_extent(&fact)+256;
   if !net.charge(1,extent){return net;}
   chronological_index.entry(a.into()).or_default().push(chronology.len());
   chronology.push(Edge{a:a.into(),b:b.into(),sources:f.sources.iter().cloned().collect(),fact});continue;
  }
  let (causes,effects)=if atom.predicate=="event_reported_cause"{
    let [a,b]=atom.arguments.as_slice()else{continue;};let(Some(a),Some(b))=(a.as_str(),b.as_str())else{continue;};
    (vec![a.to_owned()],vec![b.to_owned()])
  }else if atom.predicate=="event_reported_group_relation"&&atom.arguments.first().and_then(Value::as_str)==Some("event_reported_cause"){
    let [_,a,b]=atom.arguments.as_slice()else{continue;};
    let Some(a)=a.as_array().and_then(|v|v.iter().map(|x|x.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>())else{continue;};
    let Some(b)=b.as_array().and_then(|v|v.iter().map(|x|x.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>())else{continue;};(a,b)
  }else{continue;};
  if effects.is_empty(){continue;}
  // Index original source relations by their possible result without
  // cloning every unrelated original premise, provenance receipt or
  // chronology. The original source fact remains available by reference.
  let extent=256u64.saturating_mul((causes.len()+effects.len()) as u64+1);
  if !net.charge(1,extent){return net;}
  let slot=candidates.len();for effect in &effects{candidate_by_effect.entry(effect.clone()).or_default().push(slot);}
  candidates.push((causes,effects,f,opposed));
 }
 // Activate all and only the complete original dependency cone of the
 // requested outcomes. A relevant unknown source occurrence remains an
 // unresolved antecedent; an unrelated incomplete group cannot erase
 // qualification of this actual objective.
 let mut frontier=targets.iter().cloned().collect::<Vec<_>>();let mut visited=BTreeSet::<String>::new();
 let mut selected=BTreeSet::<(usize,String)>::new();
 while let Some(effect)=frontier.pop(){
   if !net.charge(1,0){return net;}if !visited.insert(effect.clone()){continue;}
   if !ev.contains_key(&effect){net.unavailable_occurrences.insert(effect);net.omitted=true;continue;}
   for &i in candidate_by_effect.get(&effect).into_iter().flatten(){
      if !net.charge(1,0){return net;}
      if selected.insert((i,effect.clone())){frontier.extend(candidates[i].0.iter().cloned());}
   }
 }
 // A shortest source path, using exact adjacency and predecessor indices,
 // distinguishes unavailable chronology from contradictory chronology.
 fn route(net:&mut Network<'_>,index:&BTreeMap<String,Vec<usize>>,edges:&[Edge],start:&str,end:&str)->(Option<Vec<usize>>,bool){
  let mut queue=VecDeque::from([start.to_owned()]);let mut seen=BTreeSet::from([start.to_owned()]);let mut pred=BTreeMap::<String,usize>::new();
  while let Some(at)=queue.pop_front(){if !net.charge(1,0){return(None,false);}
   for &i in index.get(&at).into_iter().flatten(){if !net.charge(1,0){return(None,false);}let edge=&edges[i];if edge.b==end{
      let mut path=vec![i];let mut node=at.clone();while node!=start{let Some(&j)=pred.get(&node)else{return(None,false);};path.push(j);node=edges[j].a.clone();}path.reverse();return(Some(path),true);
   }if seen.insert(edge.b.clone()){pred.insert(edge.b.clone(),i);queue.push_back(edge.b.clone());}}
  }(None,true)
 }
 let mut cache=BTreeMap::<(String,String),(Value,bool,bool)>::new();
 for (index,effect) in selected{
   let (source_causes,effects,f,opposed)=&candidates[index];let mut causes=source_causes.clone();causes.sort();causes.dedup();
   let witness=json!({"fact":f.id,"atom":f.atom,"sources":f.sources,"jointSourceScope":f.atom.predicate=="event_reported_group_relation","actualOriginalSignedOpposition":opposed});
   let mut temporal=vec![];let mut usable=!*opposed&&!causes.is_empty()&&causes.iter().all(|v|ev.contains_key(v));
   if causes.is_empty()||causes.iter().chain(effects).any(|v|!ev.contains_key(v)){
      net.skipped_group.push(witness.clone());net.omitted=true;
   }
   for cause in &causes{
    if !ev.contains_key(cause){
      temporal.push(json!({"cause":cause,"effect":effect,"actualOriginalCauseOccurrenceUnresolved":true,"actualChronologySearchComplete":false}));continue;
    }
    let key=(cause.clone(),effect.clone());
    if !cache.contains_key(&key){
     let (forward,f_complete)=route(&mut net,&chronological_index,&chronology,cause,&effect);
     let (backward,b_complete)=route(&mut net,&chronological_index,&chronology,&effect,cause);
     let dates=ev.get(cause).and_then(|a|a.roles.get("temporal")).and_then(date).zip(ev.get(&effect).and_then(|a|a.roles.get("temporal")).and_then(date));
     let date_conflict=dates.is_some_and(|(a,b)|a>b);let conflict=backward.is_some()||date_conflict;
     let value=json!({"cause":cause,"effect":effect,"precedence":path_receipt(&chronology,forward),"contraryChronology":path_receipt(&chronology,backward),
        "exactCalendarDateComparison":dates,"chronologyConflict":conflict,"actualChronologySearchComplete":f_complete&&b_complete});
     if !net.charge(1,crate::cognition::workspace::json_wire_extent(&value)+128){return net;}
     cache.insert(key.clone(),(value,conflict,f_complete&&b_complete));
    }
    let (value,conflict,complete)=&cache[&key];usable&=!*conflict&&*complete;temporal.push(value.clone());
   }
   let source=json!({"actualOriginalJointSourceWitness":witness,"originalJointReportedEffectGroup":effects,"selectedMemberForGraphSensitivity":effect,"jointEffectsNotIndependentlyIdentified":true});
   let temporal=json!(temporal);
   if !net.charge(1,crate::cognition::workspace::json_wire_extent(&source).saturating_add(crate::cognition::workspace::json_wire_extent(&temporal)).saturating_add(256u64.saturating_mul(causes.len() as u64+1))){return net;}
   let id=net.edges.len();net.incoming.entry(effect.clone()).or_default().push(id);
   for cause in &causes{net.outgoing.entry(cause.clone()).or_default().push(id);}
   net.edges.push(Hyperedge{causes:causes.clone(),effect:effect.clone(),witness:source,chronology:temporal,usable});
 }
 net
}
#[derive(Default)]
struct Closure{
 rooted:BTreeSet<String>,with_exclusion:BTreeSet<String>,witness:BTreeMap<String,usize>,taint_witness:BTreeMap<String,usize>,complete:bool,
}
impl Network<'_>{
 /// Least-fixed-point AND/OR proof network with one local counter per
 /// hyperedge. Cycles cannot manufacture a rooted proof. Alternatives
 /// are represented factored, not multiplied into an exponential set of
 /// complete routes. Each real support or exclusion state changes once.
 fn closure(&mut self,excluded:&BTreeSet<String>,disable_excluded:bool)->Closure{
  let mut out=Closure::default();
  let nodes=self.incoming.keys().chain(self.outgoing.keys()).cloned().collect::<BTreeSet<_>>();
  let bytes=256u64.saturating_mul(nodes.len() as u64).saturating_add(32u64.saturating_mul(self.edges.len() as u64));
  if !self.charge(1,bytes){return out;}
  let mut remaining=self.edges.iter().map(|e|e.causes.len()).collect::<Vec<_>>();let mut queue=VecDeque::<(String,bool)>::new();
  for node in nodes.iter().filter(|n|!self.incoming.contains_key(*n)&&!self.unavailable_occurrences.contains(*n)){
   if disable_excluded&&excluded.contains(node){continue;}
   out.rooted.insert(node.clone());queue.push_back((node.clone(),false));
   if excluded.contains(node){out.with_exclusion.insert(node.clone());queue.push_back((node.clone(),true));}
  }
  while let Some((node,taint))=queue.pop_front(){
   if !self.charge(1,0){return out;}
   let outgoing=self.outgoing.get(&node).cloned().unwrap_or_default();
   for i in outgoing{
    if !self.charge(1,0){return out;}
    let edge=&self.edges[i];
    if !edge.usable||disable_excluded&&excluded.contains(&edge.effect){continue;}
    if !taint{remaining[i]=remaining[i].saturating_sub(1);}
    if remaining[i]!=0{continue;}
    if out.rooted.insert(edge.effect.clone()){out.witness.insert(edge.effect.clone(),i);queue.push_back((edge.effect.clone(),false));}
    if (excluded.contains(&edge.effect)||edge.causes.iter().any(|c|out.with_exclusion.contains(c)))&&out.with_exclusion.insert(edge.effect.clone()){
      out.taint_witness.insert(edge.effect.clone(),i);queue.push_back((edge.effect.clone(),true));
    }
   }
  }
  out.complete=true;out
 }
 fn explanation(&mut self,target:&str,baseline:&Closure,remaining:&Closure,excluded:&BTreeSet<String>)->Value{
  let mut frontier=vec![target.to_owned()];let mut visited=BTreeSet::<String>::new();let mut rows=vec![];
  while let Some(node)=frontier.pop(){
   if !visited.insert(node.clone()){continue;}
   if !self.charge(1,0){break;}
   let incoming=self.incoming.get(&node).cloned().unwrap_or_default();
   let mut alternatives=vec![];
   for i in incoming{
    let edge=&self.edges[i];
    let row=json!({"actualReportedHyperedgeId":i,"jointAntecedents":edge.causes,"reportedEffect":edge.effect,
       "actualSourceWitness":edge.witness,"actualChronologyAssessments":edge.chronology,
       "actualSourceEdgeAdmitted":edge.usable,"actualAllAntecedentsRooted":edge.causes.iter().all(|v|baseline.rooted.contains(v)),
       "actualAllAntecedentsRootedWithoutExclusion":!excluded.contains(&node)&&edge.causes.iter().all(|v|remaining.rooted.contains(v)),
       "actualSelectedFiniteBaselineWitness":baseline.witness.get(&node)==Some(&i),
       "actualSelectedAffectedWitness":baseline.taint_witness.get(&node)==Some(&i),
       "actualSelectedSurvivingWitness":remaining.witness.get(&node)==Some(&i)});
    if self.extent.saturating_add(crate::cognition::workspace::json_wire_extent(&row))>self.memory{self.omitted=true;break;}
    self.extent=self.extent.saturating_add(crate::cognition::workspace::json_wire_extent(&row));
    frontier.extend(edge.causes.iter().cloned());alternatives.push(row);
   }
   rows.push(json!({"event":node,"actualIndependentSourceExplanationEndpoint":!self.incoming.contains_key(&node)&&!self.unavailable_occurrences.contains(&node),"actualOriginalOccurrenceIdentityAdmitted":!self.unavailable_occurrences.contains(&node),
     "actualRootedSourceExplanationExists":baseline.rooted.contains(&node),"actualRootedSourceExplanationThroughExcludedOccurrenceExists":baseline.with_exclusion.contains(&node),
     "actualRootedSourceExplanationWithoutExcludedOccurrenceExists":remaining.rooted.contains(&node),
     "actualOriginalReportedAlternatives":alternatives}));
  }
  json!({"schema":"asterion.control.factorized-reported-explanation-network/1","originalTarget":target,"actualNodes":rows,
    "actualAllAlternativeHyperedgesRetainedWithoutRouteEnumeration":!self.omitted,
    "actualFiniteRootedSupportComputed":baseline.complete&&remaining.complete,"actualNoCircularProofAssumed":true,
    "actualUnevaluatedOrCircularRootsNotEstablished":true,"actualPhysicalCausalIdentification":false})
 }
}
/// Use independently decoded hypothetical premises/queries from the native
/// scenario engine. Return graph sensitivity only for exact retained event
/// identities, or for unique explicitly qualified role-alignment proposals.
pub(super) fn compare(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if !s.knowledge.complete()||s.meaning["act"]!="counterfactual-query"||s.answers["baseModified"]!=false||s.answers["hypotheticalComputationComplete"]!=true||grant["work"].as_u64().unwrap_or(0)<64{return Ok(None);}
 let ev=events(s);if ev.is_empty(){return Ok(None);}
 let assumptions=decode::<Vec<Atom>>(&s.meaning["assumptions"],"original hypothetical assumptions").unwrap_or_default();
 let retractions=decode::<Vec<Atom>>(&s.meaning["retract"],"original hypothetical retractions").unwrap_or_default();
 let query=atoms(&s.meaning).unwrap_or_default();
 let removed=assumptions.iter().filter(|a|a.negative).chain(retractions.iter().filter(|a|!a.negative)).filter_map(|a|unique_alignment(s,&ev,a,cancel)).collect::<Vec<_>>();
 let excluded=removed.iter().filter_map(|r|r["candidateOccurrence"]["event"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 if excluded.is_empty(){return Ok(None);}
 let targets=query.iter().filter_map(|a|unique_alignment(s,&ev,a,cancel)).collect::<Vec<_>>();
 if targets.is_empty(){return Ok(None);}
 let target_ids=targets.iter().filter_map(|row|row["candidateOccurrence"]["event"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 let mut net=build(s,&ev,&target_ids,grant,cancel);let baseline=net.closure(&excluded,false);let remaining=net.closure(&excluded,true);
 let mut reports=vec![];let mut prose=vec![];let mut labels=BTreeMap::new();
 let labeled=excluded.iter().cloned().chain(targets.iter().filter_map(|r|r["candidateOccurrence"]["event"].as_str().map(str::to_owned))).collect::<BTreeSet<_>>();
 let mut surface_grant=grant.clone();let surface_work=grant["work"].as_u64().unwrap_or(0)/8/labeled.len().max(1) as u64;
 surface_grant["work"]=json!(surface_work);
 for id in &labeled{
  let e=&ev[id];let text=if surface_work>0{surface_graph::realize_event(s,id,&surface_grant,cancel)?.and_then(|r|r["text"].as_str().map(str::to_owned))}else{None};
  let label=text.unwrap_or_else(||format!("{} {}",e.roles["subject"].as_str().unwrap_or(""),e.predicate));labels.insert(id.clone(),label);
 }
 for target in targets{
  let Some(id)=target["candidateOccurrence"]["event"].as_str()else{continue;};
  if !net.incoming.contains_key(id){continue;}
  let affected=baseline.with_exclusion.contains(id);let survives=remaining.rooted.contains(id);
  if !affected{continue;}
  let factorized=net.explanation(id,&baseline,&remaining,&excluded);
  let incomplete=net.omitted||!baseline.complete||!remaining.complete;
  let status=if survives&&!incomplete{"other-retained-rooted-explanation-avoids-excluded-occurrences"}else if incomplete{"source-explanation-sensitivity-incomplete-physical-grant-or-evidence"}else{"no-rooted-retained-explanation-avoids-excluded-occurrences"};
  let label=labels.get(id).cloned().unwrap_or_else(||id.to_owned());
  if survives&&!incomplete{prose.push(format!("For the reported outcome ({label}), there is a source-grounded explanation involving the excluded occurrence, and another complete rooted explanation that does not."));}
  else if incomplete{prose.push(format!("For the reported outcome ({label}), the available source graph indicates a dependence on the excluded occurrence, but the original evidence or computation has not been fully acquired. I cannot establish whether an independent explanation survives."));}
  else{prose.push(format!("For the reported outcome ({label}), the retained source explanation graph has no complete rooted explanation avoiding the excluded occurrence. This does not establish that the real outcome would cease to occur."));}
  reports.push(json!({"originalTargetAlignment":target,"actualFactorizedReportedExplanationNetwork":factorized,
    "actualRootedExplanationThroughExcludedOccurrenceExists":affected,"actualRootedExplanationWithoutExclusionExists":survives,
    "actualExactFactorizedSourceReachabilityComplete":!incomplete,"status":status,"enumerationIncomplete":incomplete,
    "actualRouteCountNotComputedBecauseExistenceUsesFactorizedReachability":true}));
 }
 if reports.is_empty(){return Ok(None);}
 if removed.iter().chain(reports.iter().map(|r|&r["originalTargetAlignment"])).any(|r|r["ordinaryPropositionNotSameAsOccurrence"]==true){prose.push("The ordinary proposition was aligned with a unique retained occurrence by matching its source roles. The graph comparison is conditional on that alignment identifying the event you intended.".into());}
 prose.push("This compares the retained reported explanations under the indicated occurrence exclusion. It is not proof of causal necessity, a physical intervention, or the real counterfactual outcome.".into());
 Ok(Some(json!({"schema":"asterion.control.reported-causal-network-counterfactual/1","originalExcludedOccurrenceAlignments":removed,"targetReports":reports,"unprojectedMultiEffectSourceRelations":net.skipped_group,"text":prose.join("\n\n"),"allActualSourceWitnessesReevaluated":false,"actualAllRelevantOriginalExplanationSourceWitnessesReevaluated":!net.omitted&&baseline.complete&&remaining.complete,"actualObjectiveSelectedDependencyCone":true,"ordinaryRelationalAlignmentQualified":true,"actualCausalIdentificationEstablished":false,"actualWorldOutcomeUnchanged":true,"originalNativeHypotheticalAnswerUnchanged":true,"externalEffectsAuthorized":false})))
}
