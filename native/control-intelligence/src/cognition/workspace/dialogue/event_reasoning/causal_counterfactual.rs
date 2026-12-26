//! Counterfactual sensitivity of the actual reported explanation network.
//! This is graph-level sensitivity, not a structural causal model or a
//! prediction that a hypothetical physical outcome will occur.
use super::*;
const MAX_ROUTES:usize=24;
#[derive(Clone)]
struct Hyperedge{causes:Vec<String>,effect:String,witness:Value,chronology:Value}
struct Network<'a>{incoming:BTreeMap<String,Vec<Hyperedge>>,skipped_group:Vec<Value>,budget:usize,omitted:usize,cancel:&'a AtomicBool}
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
fn build<'a>(s:&Interaction,ev:&'a BTreeMap<String,Event>,cancel:&'a AtomicBool)->Network<'a>{
 let mut network=Network{incoming:BTreeMap::new(),skipped_group:vec![],budget:1200,omitted:0,cancel};
 let chronology=edges(s,ev,"event_before",cancel);
 let mut candidates=vec![];
 for e in edges(s,ev,"event_reported_cause",cancel){candidates.push((vec![e.a],e.b,e.fact));}
 for f in &s.knowledge.bases{
  if cancel.load(Ordering::Acquire)||candidates.len()>256{network.omitted+=1;break;}
  if f.epistemic.conditional()||f.atom.negative||!f.valid.contains(s.time)||f.atom.predicate!="event_reported_group_relation"||f.atom.arguments.first().and_then(Value::as_str)!=Some("event_reported_cause"){continue;}
  if s.knowledge.bases.iter().any(|o|o.atom==f.atom.opposite()&&!o.epistemic.conditional()&&o.valid.contains(s.time)){continue;}
  let [_,antecedents,consequents]=f.atom.arguments.as_slice()else{continue;};
  let Some(causes)=antecedents.as_array().and_then(|r|r.iter().map(|v|v.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>())else{continue;};
  let Some(effects)=consequents.as_array().and_then(|r|r.iter().map(|v|v.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>())else{continue;};
  if causes.is_empty()||causes.iter().chain(&effects).any(|id|!ev.contains_key(id)){continue;}
  let witness=json!({"fact":f.id,"atom":f.atom,"sources":f.sources,"jointSourceScope":true});
  if effects.is_empty()||effects.len()>8{network.skipped_group.push(witness);continue;}
  // The graph compares the original jointly reported outcome against a
  // requested member occurrence. Keep the whole group on every path:
  // this is not an independent decomposition of physical causes.
  for effect in &effects{candidates.push((causes.clone(),effect.clone(),json!({"actualOriginalJointSourceWitness":witness,"originalJointReportedEffectGroup":effects,"selectedMemberForGraphSensitivity":effect,"jointEffectsNotIndependentlyIdentified":true})));if candidates.len()>=256{network.omitted+=1;break;}}
 }
 for(mut causes,effect,witness)in candidates.into_iter().take(256){
  causes.sort();causes.dedup();let mut temporal=vec![];
  for cause in &causes{
   let forward=path(&chronology,cause,&effect,true,cancel);let backward=path(&chronology,&effect,cause,true,cancel);
   temporal.push(json!({"cause":cause,"effect":effect,"precedence":path_receipt(&chronology,forward),"contraryChronology":path_receipt(&chronology,backward.clone()),"chronologyConflict":backward.is_some()}));
  }
  network.incoming.entry(effect.clone()).or_default().push(Hyperedge{causes,effect,witness,chronology:json!(temporal)});
 }
 network
}
#[derive(Clone,Default)]
struct Route{endpoints:BTreeSet<String>,members:BTreeSet<String>,edges:Vec<Value>,cycles:BTreeSet<String>,open:bool}
impl Route{
 fn merge(&self,other:&Route)->Self{
  let mut edges=self.edges.clone();for e in &other.edges{if !edges.contains(e){edges.push(e.clone());}}
  Self{endpoints:self.endpoints.union(&other.endpoints).cloned().collect(),members:self.members.union(&other.members).cloned().collect(),edges,cycles:self.cycles.union(&other.cycles).cloned().collect(),open:self.open||other.open}
 }
 fn receipt(&self,excluded:&BTreeSet<String>)->Value{
  let blocked=self.members.intersection(excluded).cloned().collect::<BTreeSet<_>>();
  json!({"allSourceOccurrences":self.members,"openExplanationEndpoints":self.endpoints,"actualReportedHyperedges":self.edges,"cycles":self.cycles,"routeUnavailableUnderExclusion":!blocked.is_empty(),"excludedOccurrencesOnRoute":blocked,"sourceRouteNotAProvedSufficientCause":true,"routeUnexpandedOrCircular":self.open})
 }
}
impl Network<'_>{
 fn routes(&mut self,target:&str,ancestors:&BTreeSet<String>,depth:usize)->Vec<Route>{
  if self.cancel.load(Ordering::Acquire)||self.budget==0||depth>8{self.omitted+=1;return vec![Route{members:BTreeSet::from([target.into()]),open:true,..Route::default()}];}
  self.budget-=1;
  if ancestors.contains(target){return vec![Route{members:BTreeSet::from([target.into()]),cycles:BTreeSet::from([target.into()]),open:true,..Route::default()}];}
  let mut parents=ancestors.clone();parents.insert(target.into());
  let source=self.incoming.get(target).cloned().unwrap_or_default();
  if source.is_empty(){return vec![Route{members:BTreeSet::from([target.into()]),endpoints:BTreeSet::from([target.into()]),..Route::default()}];}
  let mut result=vec![];
  for h in source{
   let contradiction=h.chronology.as_array().into_iter().flatten().any(|r|r["chronologyConflict"]==true);
   let mut choices=vec![Route{members:BTreeSet::from([target.into()]),edges:vec![json!({"actualSourceWitness":h.witness,"jointAntecedents":h.causes,"reportedEffect":h.effect,"actualChronologyAssessments":h.chronology,"containsContraryChronology":contradiction})],open:contradiction,..Route::default()}];
   // AND within a source hyperedge, OR between distinguished original
   // source explanations. Bound the cross product without merging routes.
   for cause in &h.causes{
    let sub=self.routes(cause,&parents,depth+1);
    let mut expanded=vec![];
    for a in &choices{for b in &sub{if expanded.len()>=MAX_ROUTES{self.omitted+=1;break;}expanded.push(a.merge(b));}}
    if expanded.is_empty(){break;}choices=expanded;
   }
   for r in choices{if result.len()>=MAX_ROUTES{self.omitted+=1;break;}result.push(r);}
  }
  result
 }
}
/// Use independently decoded hypothetical premises/queries from the native
/// scenario engine. Return graph sensitivity only for exact retained event
/// identities, or for unique explicitly qualified role-alignment proposals.
pub(super) fn compare(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if !s.knowledge.complete()||s.meaning["act"]!="counterfactual-query"||s.answers["baseModified"]!=false||s.answers["hypotheticalComputationComplete"]!=true||grant["work"].as_u64().unwrap_or(0)<64{return Ok(None);}
 let ev=events(s);if ev.is_empty()||ev.len()>128{return Ok(None);}
 let assumptions=decode::<Vec<Atom>>(&s.meaning["assumptions"],"original hypothetical assumptions").unwrap_or_default();
 let retractions=decode::<Vec<Atom>>(&s.meaning["retract"],"original hypothetical retractions").unwrap_or_default();
 let query=atoms(&s.meaning).unwrap_or_default();
 let removed=assumptions.iter().filter(|a|a.negative).chain(retractions.iter().filter(|a|!a.negative)).filter_map(|a|unique_alignment(s,&ev,a,cancel)).collect::<Vec<_>>();
 let excluded=removed.iter().filter_map(|r|r["candidateOccurrence"]["event"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 if excluded.is_empty(){return Ok(None);}
 let targets=query.iter().filter_map(|a|unique_alignment(s,&ev,a,cancel)).collect::<Vec<_>>();
 if targets.is_empty(){return Ok(None);}
 let mut net=build(s,&ev,cancel);net.budget=net.budget.min(grant["work"].as_u64().unwrap_or(0)as usize);
 let mut reports=vec![];let mut prose=vec![];let mut labels=BTreeMap::new();let mut surface_budget=10;
 let labeled=excluded.iter().cloned().chain(targets.iter().filter_map(|r|r["candidateOccurrence"]["event"].as_str().map(str::to_owned))).collect::<BTreeSet<_>>();
 for id in &labeled{
  let e=&ev[id];let text=if surface_budget>0{surface_budget-=1;surface_graph::realize_event(s,id,grant,cancel)?.and_then(|r|r["text"].as_str().map(str::to_owned))}else{None};
  let label=text.unwrap_or_else(||format!("{} {}",e.roles["subject"].as_str().unwrap_or(""),e.predicate));labels.insert(id.clone(),label);
 }
 for target in targets{
  let Some(id)=target["candidateOccurrence"]["event"].as_str()else{continue;};
  if !net.incoming.contains_key(id){continue;}
  let routes=net.routes(id,&BTreeSet::new(),0);
  let rows=routes.iter().map(|r|r.receipt(&excluded)).collect::<Vec<_>>();
  let affected=rows.iter().filter(|r|r["routeUnavailableUnderExclusion"]==true).count();
  let surviving=rows.iter().filter(|r|r["routeUnavailableUnderExclusion"]==false&&r["routeUnexpandedOrCircular"]==false).count();
  if affected==0{continue;}
  let incomplete=net.omitted>0||rows.iter().any(|r|r["routeUnexpandedOrCircular"]==true);
  let status=if surviving>0{"other-retained-explanation-routes-avoid-excluded-occurrences"}else if incomplete{"no-verified-surviving-enumerated-route-incomplete-search"}else{"all-enumerated-source-explanation-routes-involve-excluded-occurrence"};
  let label=labels.get(id).cloned().unwrap_or_else(||id.to_owned());
  if surviving>0{prose.push(format!("For the reported outcome ({label}), {affected} recorded explanation route(s) involve the excluded occurrence, but {surviving} other enumerated route(s) do not."));}
  else{prose.push(format!("For the reported outcome ({label}), no complete enumerated explanation route avoids the excluded occurrence. This does not establish that the outcome would cease to occur."));}
  reports.push(json!({"originalTargetAlignment":target,"actualReportedExplanationRoutes":rows,"affectedRouteCount":affected,"unaffectedCompleteEnumeratedRoutes":surviving,"status":status,"enumerationIncomplete":incomplete}));
 }
 if reports.is_empty(){return Ok(None);}
 if removed.iter().chain(reports.iter().map(|r|&r["originalTargetAlignment"])).any(|r|r["ordinaryPropositionNotSameAsOccurrence"]==true){prose.push("The ordinary proposition was aligned with a unique retained occurrence by matching its source roles. The graph comparison is conditional on that alignment identifying the event you intended.".into());}
 prose.push("This compares the retained reported explanations under the indicated occurrence exclusion. It is not proof of causal necessity, a physical intervention, or the real counterfactual outcome.".into());
 Ok(Some(json!({"schema":"asterion.control.reported-causal-network-counterfactual/1","originalExcludedOccurrenceAlignments":removed,"targetReports":reports,"unprojectedMultiEffectSourceRelations":net.skipped_group,"text":prose.join("\n\n"),"allActualSourceWitnessesReevaluated":true,"ordinaryRelationalAlignmentQualified":true,"actualCausalIdentificationEstablished":false,"actualWorldOutcomeUnchanged":true,"originalNativeHypotheticalAnswerUnchanged":true,"externalEffectsAuthorized":false})))
}
