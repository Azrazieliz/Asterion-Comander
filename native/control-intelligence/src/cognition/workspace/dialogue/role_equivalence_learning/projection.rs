//! Durable exact source-qualified semantic projections. Every derived
//! relation follows a currently accepted original owner fact and an
//! independently qualified role correspondence path. Computation can span
//! grants; only a complete revalidated projection set is committed.
use super::*;
const CURSOR:&str="nativeRoleProjectionAcquisition";
const SCHEME:&str="asterion.control.source-role-projection-acquisition/2";
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Cursor{schema:String,identity:String,graph_identity:String,facts:Vec<String>,index:usize,active:Option<closure::Search>,#[serde(default)] fact_context:Value,#[serde(default)] lexical_fact_contexts:BTreeMap<String,Value>,candidates:Vec<Value>,candidate_index:usize,generated:BTreeMap<String,Rule>,receipts:Vec<Value>,ambiguous_originals:usize,ambiguous_relations:usize,actual_completed_originals:usize,#[serde(default)]read_only_unmarked_scope_paths:usize}
fn pin(p:&Cursor)->Result<Value,String>{let body=json!(p);Ok(json!({"body":body,"digest":digest("control.source-role-projection-acquisition",&body)?}))}
fn store(s:&mut Interaction,p:&Cursor)->Result<(),String>{s.discourse[CURSOR]=pin(p)?;Ok(())}
fn restore(s:&Interaction,identity:&str)->Result<Option<Cursor>,String>{let Some(r)=s.discourse.get(CURSOR)else{return Ok(None);};if r["digest"]!=digest("control.source-role-projection-acquisition",&r["body"])?{return Err("E_INTEGRITY: source role projection cursor".into());}let p:Cursor=decode(&r["body"],"source role projection cursor")?;if p.schema!=SCHEME||p.index>p.facts.len()||p.candidate_index>p.candidates.len(){return Err("E_INTEGRITY: source role projection cursor scope".into());}Ok((p.identity==identity).then_some(p))}
fn original_owner_fact(f:&Fact,_s:&Interaction)->bool{!f.epistemic.conditional()&&f.sources.first().is_some_and(|id|registered_utterance(id)&&owner_statement_id(id,&f.atom).is_ok_and(|hash|hash==f.id))}
fn finish(s:&mut Interaction,p:Cursor,old:BTreeSet<String>)->Result<bool,String>{
 let wanted=p.generated.keys().cloned().collect::<BTreeSet<_>>();let removed=old.difference(&wanted).cloned().collect::<BTreeSet<_>>();let added=p.generated.into_iter().filter_map(|(id,r)|(!old.contains(&id)).then_some(r)).collect::<Vec<_>>();
 if !removed.is_empty()||!added.is_empty(){s.knowledge.revise(&BTreeSet::new(),&removed,vec![],added)?;}
 s.discourse[PROJECTION_STATE]=json!({"schema":"asterion.control.source-role-projection/2","identity":p.identity,"ruleIds":wanted,"receipts":p.receipts,"removedRules":removed,"ambiguousOriginalReadings":p.ambiguous_originals,"ambiguousTargetRoleAssignments":p.ambiguous_relations,"actualOriginalOwnerFactsCompleted":p.actual_completed_originals,"actualAllEligibleSourceFactsExamined":true,"actualFiniteRoleGraphClosureComplete":true,"canonicalCoverageComplete":p.ambiguous_originals==0&&p.ambiguous_relations==0&&p.read_only_unmarked_scope_paths==0,"actualReadOnlyUnmarkedScopePathsNotPromoted":p.read_only_unmarked_scope_paths,"actualUnmarkedSourceFactsRetainedWithoutTenseOrPolarityAssertion":true,"sourceQualifiedBidirectionalTransfer":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 s.discourse.as_object_mut().map(|d|d.remove(CURSOR));s.blocker=Value::Null;Ok(true)
}
pub(super) fn synchronize(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let graph=closure::Graph::compile(s)?;let old=s.knowledge.rules.iter().filter(|r|r.id.starts_with(PROJECTION_PREFIX)).map(|r|r.id.clone()).collect::<BTreeSet<_>>();
 if graph.empty()&&old.is_empty()&&s.discourse[PROJECTION_STATE].is_null(){s.discourse.as_object_mut().map(|d|d.remove(CURSOR));return Ok(true);}
 let original=s.knowledge.bases.iter().filter(|f|original_owner_fact(f,s)&&graph.has(&f.atom)).collect::<Vec<_>>();let facts=original.iter().map(|f|f.id.clone()).collect::<Vec<_>>();let identity=digest("control.semantic-role-projection-input/3",&json!({"mappingGraph":graph.identity,"facts":original,"project":super::super::super::meaning_context::project_identity(s),"actualOriginalRoleCorrectionContextDigest":digest("control.source-role-projection-current-corrections",&s.discourse["sourceKnowledgeRevisionDiscourse"])?}))?;
 if s.discourse[PROJECTION_STATE]["identity"]==identity&&s.discourse[PROJECTION_STATE]["ruleIds"]==json!(old){return Ok(true);}
 let mut p=restore(s,&identity)?.unwrap_or_else(||Cursor{schema:SCHEME.into(),identity,graph_identity:graph.identity.clone(),facts,index:0,active:None,fact_context:Value::Null,lexical_fact_contexts:BTreeMap::new(),candidates:vec![],candidate_index:0,generated:BTreeMap::new(),receipts:vec![],ambiguous_originals:0,ambiguous_relations:0,actual_completed_originals:0,read_only_unmarked_scope_paths:0});
 if p.graph_identity!=graph.identity{return Err("E_INTEGRITY: source qualification graph changed".into());}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut work=grant["work"].as_u64().unwrap_or(0);let held=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8);
 while p.index<p.facts.len(){
  if c.load(Ordering::Acquire){store(s,&p)?;s.blocker=json!({"kind":"interrupted","actualSourceRoleProjectionWorkRetained":true});return Ok(false);}
  let extent=held.saturating_add(crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8));if extent>memory{store(s,&p)?;s.blocker=json!({"kind":"memory","minimumMemoryBytes":extent,"actualSourceRoleProjectionWorkRetained":true});return Ok(false);}
  if work==0{store(s,&p)?;s.blocker=json!({"kind":"renewable-work-grant","actualSourceRoleProjectionWorkRetained":true});return Ok(false);}
  let fact=original.get(p.index).copied().filter(|f|f.id==p.facts[p.index]).ok_or("E_STATE: source role projection fact changed")?;
  if p.active.is_none()&&p.candidates.is_empty(){
   p.fact_context=Value::Null;let mut sense=original_owner_sense(s,&fact.atom);
   if graph.requires_source_concept(&fact.atom)&&sense.is_none(){
    if let Some(cached)=p.lexical_fact_contexts.get(&fact.atom.predicate){p.fact_context=cached.clone();p.fact_context["actualOriginalFactConceptSourceRoots"]=json!(fact.sources);}else{
     let result=independently_qualified_fact_context(s,fact,memory.saturating_sub(extent),c);
     p.fact_context=match result{Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{store(s,&p)?;s.blocker=json!({"kind":"native-role-projection-concept-resource","detail":e,"actualOriginalFactsRetained":true});return Ok(false);},Err(e)=>return Err(e)};
     if p.fact_context["actualOriginalSourceLexicalInventory"].is_object(){let mut cached=p.fact_context.clone();cached.as_object_mut().map(|m|m.remove("actualOriginalFactConceptSourceRoots"));p.lexical_fact_contexts.insert(fact.atom.predicate.clone(),cached);}
    }
    sense=p.fact_context["actualIndependentlyQualifiedFactConcept"].as_str().map(str::to_owned);
    let used=32u64.min(work);work-=used;s.total_work=s.total_work.saturating_add(used);
   }
   p.active=Some(closure::Search::new(&graph,&fact.atom,sense));
  }
  if let Some(active)=p.active.as_mut(){
   let before=active.work();let blocker=active.advance(&graph,work,memory.saturating_sub(extent),c)?;let used=active.work().saturating_sub(before);work=work.saturating_sub(used);s.total_work=s.total_work.saturating_add(used);
   if !active.complete(){store(s,&p)?;s.blocker=blocker;if let Some(n)=s.blocker["minimumMemoryBytes"].as_u64(){s.blocker["minimumMemoryBytes"]=json!(n.saturating_add(extent));}return Ok(false);}
   let original_direct=active.first_candidates(&graph)?;let original_all=active.candidates(&graph)?;let prior_direct_empty=original_direct.is_empty();
   // A source unmarked Japanese relation can be reinterpreted for an
   // explicitly owner-qualified read-only question. It cannot provide
   // tense or polarity information for a permanent canonical fact.
   p.read_only_unmarked_scope_paths=p.read_only_unmarked_scope_paths.saturating_add(original_all.iter().filter(|row|unmarked_scope_crossing(&row["mappingPath"])).count());
   let direct=original_direct.into_iter().filter(|r|!unmarked_scope_crossing(&r["mappingPath"])).collect::<Vec<_>>();let all=original_all.into_iter().filter(|r|!unmarked_scope_crossing(&r["mappingPath"])).collect::<Vec<_>>();
   // Multiple direct source readings are not jointly asserted. The ordinary
   // dialogue can resolve them as a source meaning choice; absent that
   // exact resolution, leave the original fact intact without projection.
   if direct.len()!=1{if direct.len()>1||direct.is_empty()&&prior_direct_empty&&graph.requires_source_concept(&fact.atom)&&p.fact_context.is_null()&&original_owner_sense(s,&fact.atom).is_none(){p.ambiguous_originals+=1;}p.active=None;p.index+=1;p.actual_completed_originals+=1;continue;}
   let mut signatures=BTreeMap::<String,BTreeSet<String>>::new();for row in &all{let a=decode::<Atom>(&row["atom"],"source role projection target")?;signatures.entry(key(&a)).or_default().insert(a.key());}
   if all.iter().any(|r|decode::<Atom>(&r["atom"],"source role projection cycle").ok().is_some_and(|a|a==fact.atom.opposite())){p.ambiguous_originals+=1;p.active=None;p.index+=1;p.actual_completed_originals+=1;continue;}
   p.ambiguous_relations+=signatures.values().filter(|v|v.len()>1).count();
   p.candidates=all.into_iter().filter(|r|decode::<Atom>(&r["atom"],"source role projection target").ok().is_some_and(|a|a.validate(true).is_ok()&&signatures.get(&key(&a)).is_some_and(|rows|rows.len()==1))).collect();p.candidate_index=0;p.active=None;
  }
  if p.candidate_index>=p.candidates.len(){p.index+=1;p.actual_completed_originals+=1;p.candidates.clear();p.candidate_index=0;p.fact_context=Value::Null;continue;}
  let candidate=&p.candidates[p.candidate_index];let atom=decode::<Atom>(&candidate["atom"],"qualified original source projection")?;let mut sources=path_roots(&candidate["mappingPath"]);if sources.len()>=3&&!unmarked_scope_crossing(&candidate["mappingPath"]){
   sources.extend(fact.sources.iter().cloned());sources.extend(p.fact_context["actualOriginalFactConceptSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));let id=format!("{PROJECTION_PREFIX}{}",digest("control.source-role-projection-rule",&json!({"originalFact":fact.id,"replacementMeaning":atom,"validatedMappingPath":candidate["mappingPath"],"sources":sources}))?);
   let rule=Rule{id:id.clone(),premises:vec![fact.atom.clone()],conclusion:atom.clone(),sources:sources.iter().cloned().collect(),epistemic:Epistemic::Acquired};
   p.receipts.push(json!({"ruleId":id,"originalFactId":fact.id,"originalAtom":fact.atom,"canonicalAtom":atom,"sourceRoots":sources,"mappingPath":candidate["mappingPath"],"worldFactsAsserted":false,"actualSourceAssertionRequired":true,"actualOriginalFactValidity":fact.valid,"actualSourceMappingPathRevalidated":true,"actualOriginalFactContextConceptEvidence":p.fact_context}));p.generated.insert(id,rule);
  }
  p.candidate_index+=1;work=work.saturating_sub(1);s.total_work=s.total_work.saturating_add(1);
 }
 finish(s,p,old)
}
pub(super) fn clear(s:&mut Interaction){s.discourse.as_object_mut().map(|d|d.remove(CURSOR));}
