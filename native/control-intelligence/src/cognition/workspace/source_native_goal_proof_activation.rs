//! Goal-conditioned source reasoning is activated by exact native clause
//! predicates, argument structure and current source role witnesses, not
//! lexical overlap alone. This is a conservative proof prioritizer: unresolved
//! textual reference remains a candidate for the full native conjunctive
//! solver and is not converted into asserted visual identity.
use super::*;
use crate::cognition::semantic::{Atom,Fact};
const VERSION:&str="asterion.control.native-original-goal-scoped-proof-activation/1";
#[derive(Clone)]struct Query{atom:Atom,clause:Value}
#[derive(Clone)]struct Name{phrase:String,witness:Value}
pub(super) struct Goal{queries:Vec<Query>,labels:BTreeMap<String,Vec<Name>>,event_ids:BTreeSet<String>,contextual_event_clause_witnesses:Vec<Value>,valid:bool}
fn exact(prepared:&Value,s:&Interaction,objective:&str)->bool{prepared["schema"]=="asterion.control.prepared-original-native-source-goal-scopes/1"&&prepared["actualOriginalObjectiveSource"]==s.source&&prepared["actualOriginalObjectiveSha256"]==asterion_store::persistence::hash(objective.as_bytes())}
fn norm(s:&str)->String{token(s).join(" ")}
fn safe(s:&str)->bool{!s.trim().is_empty()&&s.chars().count()<=160&&!s.contains(['\n','\r'])}
fn queries(prepared:&Value,s:&Interaction,objective:&str)->Vec<Query>{if !exact(prepared,s,objective){return vec![];}let mut out=vec![];let mut seen=BTreeSet::new();for clause in prepared["actualOriginalSourceNativeClauseScopes"].as_array().into_iter().flatten(){let span=&clause["actualOriginalObjectiveSpan"];let(Some(lo),Some(hi),Some(text))=(span[0].as_u64().and_then(|x|usize::try_from(x).ok()),span[1].as_u64().and_then(|x|usize::try_from(x).ok()),clause["actualOriginalObjectiveClause"].as_str())else{continue};if objective.get(lo..hi)!=Some(text)||clause["actualOriginalObjectiveClauseSha256"]!=asterion_store::persistence::hash(text.as_bytes())||clause["actualOriginalUnrecognizedScope"]==true{continue;}let m=&clause["actualOriginalNativeClauseMeaning"];for a in m["atoms"].as_array().into_iter().flatten(){let Ok(atom)=serde_json::from_value::<Atom>(a.clone())else{continue};if atom.validate(false).is_err(){continue;}let id=fingerprint(&(a,clause));if seen.insert(id){out.push(Query{atom,clause:json!({"actualOriginalNativeGoalClauseDigest":fingerprint(clause),"actualOriginalNativeGoalClauseMeaningDigest":fingerprint(m),"actualOriginalNativeGoalClauseSpan":clause["actualOriginalObjectiveSpan"],"actualOriginalNativeGoalClauseAtom":a})});}}}out}
pub(super) fn requested_atoms(prepared:&Value,s:&Interaction,objective:&str)->Vec<Atom>{queries(prepared,s,objective).into_iter().map(|q|q.atom).collect()}
pub(super) fn contextual_event_clauses(prepared:&Value,s:&Interaction,objective:&str)->Vec<Value>{
 let mut contextual_event_clause_witnesses=vec![];let valid=exact(prepared,s,objective);
 if valid{for cl in prepared["actualOriginalSourceNativeClauseScopes"].as_array().into_iter().flatten(){
  if cl["actualOriginalNegativeDirective"]==true{continue;}let span=&cl["actualOriginalObjectiveSpan"];
  let(Some(lo),Some(hi),Some(text))=(span[0].as_u64().and_then(|n|usize::try_from(n).ok()),span[1].as_u64().and_then(|n|usize::try_from(n).ok()),cl["actualOriginalObjectiveClause"].as_str())else{continue;};
  if objective.get(lo..hi)!=Some(text)||cl["actualOriginalObjectiveClauseSha256"]!=asterion_store::persistence::hash(text.as_bytes()){continue;}
  let ops=cl["actualNativeOperationCandidateWitnesses"].as_array().into_iter().flatten().filter(|r|matches!(r["operationId"].as_str(),Some("source-overview"|"source-meaning-and-uncertainty"))&&r["actualOriginalNativeOperationWitnesses"].as_array().is_some_and(|v|!v.is_empty())).cloned().collect::<Vec<_>>();
  if !ops.is_empty(){contextual_event_clause_witnesses.push(json!({"actualOriginalEventContextGoalClauseSpan":span,"actualOriginalEventContextGoalClauseDigest":fingerprint(cl),"actualIndependentNativeSourceEventContextOperationWitnesses":ops,"actualContextualFrameNotIndependentGoalBinding":true}));}
 }}
 contextual_event_clause_witnesses
}
pub(super) fn goal(scene:&Scene,s:&Interaction,world:&Value,scope:&Scope,concepts:&source_native_role_concepts::Grounding,prepared:&Value,objective:&str)->Goal{let query=queries(prepared,s,objective);let selected=world["actualRoleAssignments"].as_array().into_iter().flatten().filter_map(|r|r["conditionalChosenSourceRoleCandidateId"].as_str()).collect::<BTreeSet<_>>();let explicit=world["actualRoleAssignments"].as_array().into_iter().flatten().filter_map(|r|r["actualSourceOccurrenceId"].as_str()).collect::<BTreeSet<_>>();let mut scope_ids=scene.occurrences.values().filter(|o|&o.scope==scope).map(|o|o.id.as_str()).collect::<BTreeSet<_>>();
 // A native projected source event is clock-scoped, but its actual role
 // operands are exact original raster occurrences. Admit their reference
 // labels only through the already validated explicit participation link,
 // never by flattening arbitrary cross-source scopes into the event.
 if matches!(scope,Scope::Clock{..}){let mut additional=BTreeSet::new();for id in &scope_ids{let o=&scene.occurrences[*id];for attr in &o.source_attributes{let frame=&attr["actualNativeSourceProjectedEventFrame"];if frame["actualNativeSourceProjectedEventOccurrenceId"]==o.id&&frame["actualOriginalSourceClockScope"]==json!(scope)&&frame["conditionalProjectedRelationNotPhysicalActionOrCausalFact"]==true{for r in frame["actualOriginalSourceProjectedEventRoleBindings"].as_array().into_iter().flatten(){let(Some(target),Some(link))=(r["actualOriginalSourceOccurrenceId"].as_str(),r["actualOriginalSourceEventParticipationRelationId"].as_str())else{continue;};if let Some(rel)=scene.relations.get(link){if rel.from==o.id&&rel.to==target&&rel.relation==RelationKind::EventParticipation&&rel.status==Status::Conditional&&!rel.source_facts.is_empty()&&scene.occurrences.get(target).is_some_and(|x|!x.source_facts.is_empty()){additional.insert(target);}}}}
 let context=&attr["actualOriginalSourceCrossModalEpisodeAssociations"];for r in context["actualOriginalEpisodePresentationAssociations"].as_array().into_iter().flatten(){let(Some(target),Some(link))=(r["actualIndependentSourcePresentationIntervalOccurrenceId"].as_str(),r["actualOriginalClockCorrespondenceRelationId"].as_str())else{continue;};if scene.relations.get(link).is_some_and(|x|x.from==o.id&&x.to==target&&x.status==Status::Conditional&&!x.source_facts.is_empty())&&scene.occurrences.contains_key(target){additional.insert(target);}}
 for r in context["actualOriginalEpisodeAcousticClockAssociations"].as_array().into_iter().flatten(){let(Some(visual),Some(audio),Some(link))=(r["actualOriginalVisualPresentationIntervalOccurrenceId"].as_str(),r["actualOriginalAcousticIntervalOccurrenceId"].as_str(),r["actualConditionalSourceClockAssociationRelationId"].as_str())else{continue;};if additional.contains(visual)&&scene.relations.get(link).is_some_and(|x|x.from==visual&&x.to==audio&&x.status==Status::Conditional&&!x.source_facts.is_empty())&&scene.occurrences.contains_key(audio){additional.insert(audio);}}
 for r in context["actualOriginalEpisodeAttributedDocumentAssociations"].as_array().into_iter().flatten(){let(Some(visual),Some(link))=(r["actualOriginalSourcePresentationOccurrenceId"].as_str(),r["actualOriginalAttributedDocumentSourceReferenceRelationId"].as_str())else{continue;};if !additional.contains(visual){continue;}let Some(rel)=scene.relations.get(link).filter(|r|!r.source_facts.is_empty())else{continue;};let target=if rel.from==visual{rel.to.as_str()}else if rel.to==visual{rel.from.as_str()}else{continue;};if scene.occurrences.contains_key(target){additional.insert(target);}}
 }}scope_ids.extend(additional);}
 let mut labels=BTreeMap::<String,Vec<Name>>::new();for o in scene.occurrences.values().filter(|o|scope_ids.contains(o.id.as_str())){labels.entry(o.id.clone()).or_default();for cue in &o.source_cues{if !super::super::source_role_identity::cue_can_name(o,cue)||!safe(&cue.text){continue;}let model=cue.authority.contains("hypothesis")||cue.authority.contains("learned-original-source-role")||cue.authority.contains("model-candidate");if model&&explicit.contains(o.id.as_str())&&!scene.concepts.iter().any(|r|r.occurrence==o.id&&r.phrase==cue.text&&selected.contains(r.id.as_str())){continue;}labels.entry(o.id.clone()).or_default().push(Name{phrase:cue.text.clone(),witness:json!({"actualOriginalSourceOccurrenceId":o.id,"actualOriginalSourceRoleCue":cue})});}}
 for role in scene.concepts.iter().filter(|r|selected.contains(r.id.as_str())&&safe(&r.phrase)&&super::super::source_unified_scene_inference::contextual_role_qualified(world,r)){let Some(o)=scene.occurrences.get(&role.occurrence)else{continue};if !scope_ids.contains(o.id.as_str()){continue;}labels.entry(o.id.clone()).or_default().push(Name{phrase:role.phrase.clone(),witness:json!({"actualSelectedConditionalSourceRoleCandidate":role})});for bridge in concepts.by_role.get(&role.id).into_iter().flatten(){if bridge["conditionalNativeSceneClassSeedQualified"]!=true{continue;}if let Some(target)=bridge["actualRetainedNativeRuleClass"].as_str().filter(|s|safe(s)){labels.entry(o.id.clone()).or_default().push(Name{phrase:target.into(),witness:bridge.clone()});}}}
 let valid=exact(prepared,s,objective);
 let event_ids=scene.occurrences.values().filter(|o|scope_ids.contains(o.id.as_str())&&o.source_attributes.iter().any(|a|a["actualNativeSourceProjectedEventFrame"]["actualNativeSourceProjectedEventOccurrenceId"]==o.id&&a["actualNativeSourceProjectedEventFrame"]["actualOriginalSourceClockScope"]==json!(o.scope))).map(|o|o.id.clone()).collect();
 let contextual_event_clause_witnesses=contextual_event_clauses(prepared,s,objective);
 Goal{queries:query,labels,event_ids,contextual_event_clause_witnesses,valid}}
#[derive(Default)]struct Comparison{exact:usize,grounded:usize,unresolved:usize,mismatch:usize,witnesses:Vec<Value>,variables:BTreeMap<String,Value>}
fn compare(q:&Value,v:&Value,labels:&BTreeMap<String,Vec<Name>>,event_ids:&BTreeSet<String>,r:&mut Comparison){if let Some(name)=crate::cognition::semantic::variable(q){if let Some(old)=r.variables.get(name){if old!=v{r.mismatch+=1;}}else{r.variables.insert(name.into(),v.clone());}return;}if q==v{r.exact+=1;return;}if let (Some(a),Some(b))=(q.as_array(),v.as_array()){if a.len()!=b.len(){r.mismatch+=1;return;}for(x,y)in a.iter().zip(b){compare(x,y,labels,event_ids,r);}return;}if let (Some(a),Some(b))=(q.as_object(),v.as_object()){if a.len()!=b.len(){r.mismatch+=1;return;}for(k,x)in a{if let Some(y)=b.get(k){compare(x,y,labels,event_ids,r);}else{r.mismatch+=1;}}return;}let(Some(a),Some(b))=(q.as_str(),v.as_str())else{r.mismatch+=1;return};if a.starts_with("event:")&&(b.starts_with("source-semantic-event:")||event_ids.contains(b)){r.unresolved+=1;return;}if let Some(rows)=labels.get(b){let n=norm(a);let matches=rows.iter().filter(|x|norm(&x.phrase)==n).collect::<Vec<_>>();if matches.is_empty(){r.unresolved+=1;}else{r.grounded+=1;r.witnesses.push(json!({"actualOriginalGoalArgument":a,"actualConditionalSourceOccurrence":b,"actualExactSourceRoleReferenceAlternatives":matches.iter().map(|x|&x.witness).collect::<Vec<_>>()}));}}else{r.mismatch+=1;}}
impl Goal{
/// Unite labels of exact original scopes in one selected connected source
/// world. The queries remain the same original goal; no label is assigned
/// to an occurrence in another scope and no physical identity is inferred.
pub(super) fn merge_cross_scope(&mut self,other:Self){self.valid &= other.valid;self.event_ids.extend(other.event_ids);for w in other.contextual_event_clause_witnesses{if !self.contextual_event_clause_witnesses.contains(&w){self.contextual_event_clause_witnesses.push(w);}}for(id,names)in other.labels{self.labels.entry(id).or_default().extend(names);}}
pub(super) fn add_exact_projection_references(&mut self,receipt:&Value){for g in receipt["actualExactSourceProjectionAliasComponents"].as_array().into_iter().flatten(){let Some(rep)=g["actualSelectedProofRepresentativeOccurrence"].as_str()else{continue};let mut names=vec![];for row in g["actualExactSourceProjectionAliasWitnesses"].as_array().into_iter().flatten(){let Some(id)=row["actualOriginalSourceOccurrence"].as_str()else{continue};if row["actualExactSameProjectionRepresentativeOccurrence"]!=rep||row["actualProjectionAliasNotPhysicalIdentity"]!=true{continue;}for name in self.labels.get(id).into_iter().flatten(){names.push(Name{phrase:name.phrase.clone(),witness:json!({"actualOriginalSourceRoleReference":name.witness,"actualExactSameProjectionReferenceWitness":row,"actualProjectionRoleReferenceNotPhysicalIdentity":true})});}}self.labels.entry(rep.into()).or_default().extend(names);}}
/// Exact original source-goal arguments can activate an acquired rule
/// about a related functional effect even when that rule's conclusion is
/// not itself an already observed source proposition. These witnesses
/// establish goal relevance, not complete intent fulfillment or identity.
pub(super) fn contextual_rule_references(&self,atoms:&[Atom])->Vec<Value>{
 if !self.valid{return vec![];}let mut referenced=BTreeSet::new();
 for a in atoms{let mut stack=a.arguments.iter().collect::<Vec<_>>();while let Some(v)=stack.pop(){if let Some(id)=v.as_str(){if self.labels.contains_key(id){referenced.insert(id);}}else if let Some(a)=v.as_array(){stack.extend(a);}else if let Some(o)=v.as_object(){stack.extend(o.values());}}}
 let mut out=Vec::new();for q in &self.queries{let mut stack=q.atom.arguments.iter().collect::<Vec<_>>();while let Some(v)=stack.pop(){if crate::cognition::semantic::variable(v).is_some(){continue;}if let Some(literal)=v.as_str(){
  let candidate=norm(literal);if candidate.is_empty(){continue;}for id in &referenced{let matches=self.labels[*id].iter().filter(|n|norm(&n.phrase)==candidate).collect::<Vec<_>>();if literal!=*id&&matches.is_empty(){continue;}out.push(json!({"actualOriginalNativeGoalClauseWitness":q.clause,"actualOriginalGoalArgument":literal,"actualConditionalSourceOccurrence":id,"actualExactSourceRoleReferenceAlternatives":matches.iter().map(|n|&n.witness).collect::<Vec<_>>(),"actualOriginalGoalPredicateNotAutomaticallySatisfiedByContextualRule":true}));}
 }else if let Some(a)=v.as_array(){stack.extend(a);}else if let Some(o)=v.as_object(){stack.extend(o.values());}}}
 out
}
/// Independent original role-name candidates for a fully articulated
/// native goal atom. The literal reading is retained as an alternative;
/// variable goals can instead be grounded by rule premise observations.
pub(super) fn grounded_targets(&self,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<Atom>,bool),String>{
 if !self.valid{return Ok((vec![],true));}let mut complete=true;let mut output=Vec::new();let mut seen=BTreeSet::new();let mut resident=0u64;
 // Structured native terms are meaningful: a role can appear inside an
 // acquired procedure or relation argument, not only in a flat argument.
 // Expand exact current-world reference alternatives by path while leaving
 // field names, literal alternatives, and independent occurrences intact.
 fn leaves(v:&Value,path:&mut Vec<String>,out:&mut Vec<(Vec<String>,String)>,work:&mut u64,complete:&mut bool,c:&AtomicBool)->Result<(),String>{stop(c)?;if *work==0{*complete=false;return Ok(());}*work-=1;if crate::cognition::semantic::variable(v).is_some(){return Ok(());}match v{Value::String(raw)=>out.push((path.clone(),raw.clone())),Value::Array(a)=>for(i,x)in a.iter().enumerate(){path.push(i.to_string());leaves(x,path,out,work,complete,c)?;path.pop();},Value::Object(o)=>for(k,x)in o{path.push(k.clone());leaves(x,path,out,work,complete,c)?;path.pop();},_=>{}}Ok(())}
 fn at<'a>(mut v:&'a mut Value,path:&[String])->Option<&'a mut Value>{for k in path{v=match v{Value::Array(a)=>a.get_mut(k.parse::<usize>().ok()?)?,Value::Object(o)=>o.get_mut(k)?,_=>return None};}Some(v)}
 fn source_term(v:&Value,labels:&BTreeMap<String,Vec<Name>>)->bool{match v{Value::String(id)=>labels.contains_key(id),Value::Array(a)=>a.iter().any(|x|source_term(x,labels)),Value::Object(o)=>o.values().any(|x|source_term(x,labels)),_=>false}}
 for q in &self.queries{stop(c)?;if q.atom.validate(true).is_err(){continue;}let mut branches=vec![q.atom.clone()];let mut branch_bytes=0u64;let mut terminals=Vec::new();
  for(i,a)in q.atom.arguments.iter().enumerate(){let mut found=Vec::new();leaves(a,&mut Vec::new(),&mut found,work,&mut complete,c)?;terminals.extend(found.into_iter().map(|(p,v)|(i,p,v)));}
  for(i,path,raw)in terminals{let candidate=norm(&raw);if candidate.is_empty(){continue;}let mut alternatives=BTreeSet::from([raw.clone()]);for(id,names)in &self.labels{if *work==0{complete=false;break;}*work-=1;if id==&raw||names.iter().any(|n|norm(&n.phrase)==candidate){alternatives.insert(id.clone());}}if alternatives.len()==1{continue;}
   let mut next=Vec::new();let mut bytes=0u64;for branch in &branches{for target in &alternatives{stop(c)?;if *work==0{complete=false;break;}*work-=1;let mut atom=branch.clone();let Some(slot)=at(&mut atom.arguments[i],&path)else{complete=false;continue};*slot=json!(target);let cost=crate::cognition::engineering::resident_bytes(&json!(atom))?.saturating_mul(2);if bytes.saturating_add(branch_bytes).saturating_add(cost)>memory/2{complete=false;continue;}bytes+=cost;next.push(atom);}}if next.is_empty(){branches.clear();break;}branches=next;branch_bytes=bytes;
  }
  for a in branches{if !a.arguments.iter().any(|x|source_term(x,&self.labels))||a.validate(true).is_err(){continue;}let key=a.key();if seen.contains(&key){continue;}let cost=crate::cognition::engineering::resident_bytes(&json!(a))?.saturating_mul(2);if resident.saturating_add(cost)>memory/2{complete=false;continue;}resident+=cost;seen.insert(key);output.push(a);}
 }Ok((output,complete))
}
pub(super) fn assess(&self,a:&Atom)->(u64,Value){if !self.valid||self.queries.is_empty(){return(0,Value::Null);}let mut rows=vec![];let mut best=0u64;for q in self.queries.iter().filter(|q|q.atom.predicate==a.predicate&&q.atom.arguments.len()==a.arguments.len()){let mut r=Comparison::default();for(x,y)in q.atom.arguments.iter().zip(&a.arguments){compare(x,y,&self.labels,&self.event_ids,&mut r);}let exact_polarity=q.atom.negative==a.negative;let score=if r.mismatch>0{1}else if r.unresolved>0{100+r.exact as u64+r.grounded as u64*4}else{1000+r.exact as u64+r.grounded as u64*4+if exact_polarity{1}else{0}};best=best.max(score);rows.push(json!({"actualOriginalNativeGoalClauseWitness":q.clause,"actualNativeGoalPredicateArityMatch":true,"actualOriginalGoalPolarityMatches":exact_polarity,"actualExactLiteralArgumentCount":r.exact,"actualIndependentlyGroundedSourceRoleArgumentCount":r.grounded,"actualUnresolvedSourceGoalReferentCount":r.unresolved,"actualIncompatibleNativeArgumentCount":r.mismatch,"actualConditionalSourceGoalReferenceWitnesses":r.witnesses,"actualNativeGoalVariableBindings":r.variables,"actualCurrentGoalProofPriority":score,"actualGoalActivationNotConjunctiveQueryProof":true}));} (best,json!({"schema":VERSION,"actualOriginalGoalNativeClauseEvidenceRevalidated":true,"actualConditionalGoalArgumentMatches":rows,"actualCurrentGoalProofPriority":best,"actualGoalActivationDoesNotAssertPhysicalIdentity":true}))}
}
fn new_source_semantic_witness(v:&Value,a:&Atom)->bool{a.predicate.starts_with("event_")||v["actualCanonicalSceneWitness"]["actualNativeCrossScopeSourcePremise"]==true||v["actualCanonicalSceneWitness"]["actualExactOriginalSourceProjectionAliasPremise"]==true||v["actualCanonicalSceneWitness"]["actualOriginalSourceMeasuredPropertyPremise"]==true||v["actualCanonicalSceneWitness"]["conditionalNativeRelationConceptPremiseQualified"]==true||v["actualCanonicalSceneWitness"]["actualOriginalVerbConceptFrameBridge"].is_object()}
pub(super) fn direct(goal:&Goal,seeds:&BTreeMap<String,(Fact,Value)>,memory:u64,c:&AtomicBool)->Result<Vec<Value>,String>{
 use super::source_native_event_proof_routes::{Routes,RouteKey};
 let routes=Routes::acquire(seeds);let mut direct=BTreeMap::<String,(u64,Value)>::new();let mut active=BTreeMap::<RouteKey,(u64,BTreeSet<String>)>::new();
 for(id,(fact,witness))in seeds{
  stop(c)?;let(priority,relevance)=goal.assess(&fact.atom);
  if priority<100||witness["notAdmittedWorldFact"]!=true||witness["actualSourceFactReferences"].as_array().is_none_or(Vec::is_empty){continue;}
  if priority<1000&&!new_source_semantic_witness(witness,&fact.atom){continue;}
  direct.insert(id.clone(),(priority,relevance));
  let keys=if let Some(k)=routes.by_seed.get(id){BTreeSet::from([k.clone()])}else{routes.events_in(&fact.atom).iter().filter_map(|e|routes.by_event.get(e)).flatten().cloned().collect()};
  for key in keys{let row=active.entry(key).or_default();row.0=row.0.max(priority);row.1.insert(id.clone());}
 }
 if goal.valid&&!goal.contextual_event_clause_witnesses.is_empty(){
  for (key,row) in &routes.routes{if !row.predicates.is_empty()&&!row.arguments.is_empty(){active.entry(key.clone()).or_insert((80,BTreeSet::new()));}}
 }
 let mut rows=vec![];let mut size=0u64;let mut agenda=Vec::new();
 for(id,(_,witness))in seeds{
  stop(c)?;let route=routes.by_seed.get(id);let companion=route.and_then(|k|active.get(k));
  let primary=direct.get(id);if primary.is_none()&&companion.is_none(){continue;}
  if witness["notAdmittedWorldFact"]!=true||witness["actualSourceFactReferences"].as_array().is_none_or(Vec::is_empty){continue;}
  let rank=primary.map(|r|r.0.saturating_mul(2)).or_else(||companion.map(|r|r.0.saturating_mul(2).saturating_sub(1))).unwrap_or(0);
  agenda.push((rank,id.clone()));
 }
 agenda.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
 let mut delivered=BTreeSet::<String>::new();
 for(_,id)in agenda{
  stop(c)?;let Some((fact,witness))=seeds.get(&id)else{continue;};let route=routes.by_seed.get(&id);let companion=route.and_then(|k|active.get(k));let primary=direct.get(&id);
  if primary.is_none()&&companion.is_some_and(|row|!row.1.is_empty()&&!row.1.iter().any(|p|delivered.contains(p))){continue;}
  let (priority,relevance)=primary.cloned().unwrap_or_else(||goal.assess(&fact.atom));
  let contextual=primary.is_none()&&companion.is_some_and(|r|r.1.is_empty())&&!goal.contextual_event_clause_witnesses.is_empty();
  let mut roles=BTreeSet::<String>::new();let events=routes.events_in(&fact.atom);let chosen=routes.selected([id.clone()]);let mut route_evidence=vec![];
  for event in &events{
   if let Some(keys)=routes.keys_for(event,&chosen){roles.extend(routes.invariant_roles(keys).into_iter().filter(|id|goal.labels.contains_key(id)));route_evidence.extend(keys.iter().map(|k|routes.receipt(k)));}
  }
  let mut stack=fact.atom.arguments.iter().collect::<Vec<_>>();while let Some(v)=stack.pop(){if let Some(id)=v.as_str(){if goal.labels.contains_key(id){roles.insert(id.into());}}else if let Some(a)=v.as_array(){stack.extend(a.iter());}else if let Some(o)=v.as_object(){stack.extend(o.values());}}
  let row=json!({"actualConditionalNativeProofBeliefId":id,"actualConditionalInferredAtom":fact.atom,"actualOriginalCurrentGoalNativePremise":true,
   "actualDirectOriginalGoalPredicateMatch":primary.is_some(),"actualContextualOriginalSceneEventAdmission":if contextual{json!(goal.contextual_event_clause_witnesses)}else{Value::Null},"actualOriginalCompanionSourceEventFrameActivation":if primary.is_none(){companion.map(|r|json!({"actualDirectOriginalParentGoalPremiseIds":r.1,"actualParentOriginalGoalProofPriority":r.0,"actualCompanionArgumentNotIndependentGoalMatch":true})).unwrap_or(Value::Null)}else{Value::Null},
   "actualDirectOriginalGoalProofPriority":priority,"actualBoundSourceOccurrenceIds":roles,"actualConditionalBoundSourceSemanticEventIds":events,
   "actualOriginalSourceEventFrameProofRoute":route.map(|k|routes.receipt(k)),"actualOriginalCompetingEventProofRouteReferences":route_evidence,
   "actualOriginalSourceConditionedPremiseWitness":witness,"actualOriginalProofSourceRoots":fact.sources,"actualExactOriginalGoalProofActivation":relevance,"actualGoalConditionedPremiseNotNativeRuleConclusionOrWorldFact":true});
  let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if size.saturating_add(cost)>memory{continue;}size+=cost;delivered.insert(id);rows.push(row);
 }Ok(rows)
}
