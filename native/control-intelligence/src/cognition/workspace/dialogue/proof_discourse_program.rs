//! Native discourse generation as a typed, resumable proof-to-surface
//! program. The accepted semantic graph supplies the answer expressions;
//! the actual verified native derivation DAG supplies explanatory steps.
//! Each proof group remains scoped to its exact binding tuple. A logical
//! dependency is not a physical cause, prior delivery is not assumed, and
//! no surface candidate may change a proposition or create a new relation.
use super::*;
use crate::cognition::semantic::meaning_graph::{Admission,ContextLinkKind,Expression,MeaningGraph,Qualification,ScopeMode,SpeechForce};

#[path="proof_discourse_program/scoped_groups.rs"] mod scoped_groups;
#[path="proof_discourse_program/semantic_description.rs"] mod semantic_description;
#[path="proof_discourse_program/cohort_projection.rs"] mod cohort_projection;
#[path="proof_discourse_program/reopened_inquiry.rs"] mod reopened_inquiry;
pub(super) fn validate_reopened_inquiry(s:&Interaction,proof:&Value,grant:&Value,c:&AtomicBool,remaining:&mut u64)->Result<bool,String>{reopened_inquiry::validate(s,proof,grant,c,remaining)}
pub(super) fn project_reopened_inquiry(s:&Interaction,record:&Value,result:&Value,grant:&Value,c:&AtomicBool,remaining:&mut u64)->Result<Option<Value>,String>{reopened_inquiry::project(s,record,result,grant,c,remaining)}
pub(super) fn project_completed_discourse(s:&Interaction,row:&Value,ordinal:usize,grant:&Value,c:&AtomicBool,budget:&mut u64)->Result<Option<Value>,String>{cohort_projection::project(s,row,ordinal,grant,c,budget)}
pub(super) fn describe_semantic_scope(s:&Interaction,a:&Atom,query:bool,grant:&Value,c:&AtomicBool)->Result<Value,String>{semantic_description::describe(s,a,query,grant,c)}
const FIELD:&str="nativeProofDiscourseProgram";
const SCHEMA:&str="asterion.control.resumable-proof-discourse-program/1";
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct RootClaim{atom:Atom,expression:String,selected:usize,alternative_proof_ids:Vec<String>}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct AnswerGroup{identity:String,bindings:Bindings,claims:Vec<RootClaim>,#[serde(default)] scope:Value,#[serde(default)] unresolved:Vec<Atom>}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct ProofNode{slot:usize,belief:String,atom:Atom,sources:BTreeSet<String>,epistemic:Epistemic,actual_rule:Option<Value>,parents:Vec<usize>,contrary:Vec<Value>,prior_context:Vec<String>}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Paragraph{group:String,segment:String,text:String,slots:Vec<usize>,actual_surface_program:Value}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Program{
 schema:String,identity:String,source:String,query_expression:String,language:String,explanation:bool,groups:Vec<AnswerGroup>,#[serde(default)] query_outcome:Value,
 pending:Vec<usize>,nodes:BTreeMap<usize,ProofNode>,render_order:Vec<usize>,render_index:usize,association_index:usize,dependent_groups:BTreeMap<usize,BTreeSet<String>>,
 surfaces:BTreeMap<String,Value>,#[serde(default)] class_surface_pending:Value,#[serde(default)] unresolved_order:Vec<Atom>,#[serde(default)] unresolved_index:usize,#[serde(default)] unresolved_surfaces:BTreeMap<String,Value>,#[serde(default)] unresolved_surface_pending:Value,paragraphs:Vec<Paragraph>,group_index:usize,answer_index:usize,step_index:usize,group_trace:Vec<usize>,
 stage:String,actual_grammar_coverage:usize,actual_grammar_gaps:usize,actual_explanation_steps:usize,
}
fn identity(s:&Interaction)->Result<String,String>{digest("control.proof-discourse.current-identity",&json!([s.source,s.meaning,s.answers,s.knowledge.revision,s.time,s.language,super::super::meaning_context::project_identity(s)]))}
fn seal(p:&Program)->Result<Value,String>{let body=json!(p);Ok(json!({"body":body,"digest":digest("control.proof-discourse-program",&body)?}))}
fn store(s:&mut Interaction,p:&Program)->Result<(),String>{s.discourse[FIELD]=seal(p)?;Ok(())}
pub(super) fn clear(s:&mut Interaction){s.discourse.as_object_mut().map(|d|d.remove(FIELD));}
fn spend(s:&mut Interaction,remaining:&mut u64,used:u64){let used=used.min(*remaining);*remaining-=used;s.total_work=s.total_work.saturating_add(used);}
fn safe_scope(m:&Value)->bool{!m["openEventFrame"].is_object()&&m["relativeConjunction"]!=true&&!m["sourceTypedAnswerConstraint"].is_object()&&!m["sourceTypedAnswerConstraints"].is_array()&&!m["purposeExplanation"].is_object()&&!m["scenarioSource"].is_string()&&!read_only_context(m)&&!m["actualFactorizedJointDiscourse"].is_object()&&!m["excludedBinding"].is_object()}
fn claim_nodes(g:&MeaningGraph,content:&str)->Option<Vec<(String,Atom)>>{
 let mut agenda=vec![content];let mut claims=vec![];let mut visited=BTreeSet::new();while let Some(id)=agenda.pop(){if !visited.insert(id){continue;}let node=g.expressions.get(id)?;if node.qualification!=Qualification::ProofBacked||node.scope.mode!=ScopeMode::NativeContext{return None;}match &node.expression{Expression::All{children}=>agenda.extend(children.iter().rev().map(String::as_str)),Expression::Atom{atom,..}if atom.validate(true).is_ok()=>claims.push((id.to_owned(),atom.clone())),_=>return None}}
 Some(claims)
}
/// Source graph admission and proof roots are fixed before conducting
/// discourse generation. Every original complete binding is represented,
/// including alternate proof identities, without conflating them.
pub(super) fn begin(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if begin_scoped(s,grant,c)?{return Ok(true);}
 if s.meaning["act"]!="query"||s.answers["status"]!="supported"||s.answers["closureComplete"]!=true||s.answers["absenceIsFalse"]!=false||s.answers["reviewedSourceQuery"].is_object()||s.answers["conditionalSolutions"].is_array()||!safe_scope(&s.meaning)||!matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){return Ok(false);}
 let explanation=s.meaning["explain"]==true||s.meaning["conversationIntent"]["explanatoryPurpose"]==true;
 let queries=atoms(&s.meaning)?;let solutions=s.answers["solutions"].as_array().cloned().unwrap_or_default();
 if queries.is_empty()||queries.iter().any(|a|a.predicate.starts_with("event_"))||solutions.is_empty(){return Ok(false);}
 // Ordinary one-clause answers already have a fast, proof-backed realizer.
 // Full discourse planning is useful for actual explanation, multi-clause
 // content, or multiple answer groups, regardless of subject vocabulary.
 if !explanation&&queries.len()==1&&solutions.len()==1&&s.language=="en"{return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8)>memory{return Ok(false);}
 let Some((g,roots))=super::super::meaning_context::response_graph(s)?else{return Ok(false);};let [root]=roots.as_slice()else{return Ok(false);};let Some((force,actual_queries))=g.exact_native_query(root)else{return Ok(false);};if actual_queries!=queries||!matches!(force,SpeechForce::Question|SpeechForce::Explain){return Ok(false);}
 if g.alternatives.iter().filter(|a|a.admission==Admission::CompetingCompleteReading&&a.expression!=*root).any(|a|g.exact_native_query(&a.expression).is_none_or(|(f,atoms)|f!=force||atoms!=queries)){return Ok(false);}
 let explanation=explanation||force==SpeechForce::Explain;
 let wanted=solutions.iter().map(|r|r["bindings"].to_string()).collect::<BTreeSet<_>>();let slots=s.knowledge.beliefs.iter().enumerate().filter_map(|(i,b)|b.as_ref().map(|b|(b.id.as_str(),i))).collect::<BTreeMap<_,_>>();
 let mut groups=BTreeMap::<String,AnswerGroup>::new();for link in g.context_links.iter().filter(|l|l.from==*root&&l.kind==ContextLinkKind::DerivedFrom){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native discourse proof admission".into());}let Some(answer)=g.expressions.get(&link.to)else{continue;};let Expression::Answer{content,original_query,bindings}= &answer.expression else{continue;};if original_query!=root||answer.qualification!=Qualification::ProofBacked{continue;}let key=json!(bindings).to_string();if !wanted.contains(&key){continue;}let Some(nodes)=claim_nodes(&g,content)else{return Ok(false);};let expected=queries.iter().map(|a|semantic::substitute_atom(a,bindings)).collect::<Result<Vec<_>,_>>()?;if expected.iter().any(|a|a.validate(true).is_err()){return Ok(false);}
  let mut claims=vec![];for atom in expected{let Some((expression,_))=nodes.iter().find(|(_,a)|*a==atom)else{return Ok(false);};let Some(node)=g.expressions.get(expression)else{return Ok(false);};let mut actual=node.proof_references.iter().filter(|p|p.atom==atom&&p.current(&s.knowledge,s.time)).filter_map(|p|slots.get(p.belief_id.as_str()).copied().map(|i|(i,p))).collect::<Vec<_>>();if actual.is_empty(){return Ok(false);}
   // A concise witness is preferred, not asserted unique. Explanation
   // favours a genuine derivation over an unconnected lexical association.
   actual.sort_by_key(|(i,p)|{let b=s.knowledge.beliefs[*i].as_ref().unwrap();(if explanation{b.rule.is_none()}else{b.rule.is_some()},b.rules_used.len(),b.bases.len(),p.source_roots.len(),*i)});
   let selected=actual[0].0;claims.push(RootClaim{atom,expression:expression.clone(),selected,alternative_proof_ids:actual.iter().map(|(_,p)|p.belief_id.clone()).collect()});}
  groups.entry(key).or_insert(AnswerGroup{identity:link.to.clone(),bindings:bindings.clone(),claims,scope:Value::Null,unresolved:vec![]});
 }
 if groups.keys().cloned().collect::<BTreeSet<_>>()!=wanted{return Ok(false);}
 let groups=groups.into_values().collect::<Vec<_>>();let pending=groups.iter().flat_map(|g|g.claims.iter().map(|c|c.selected)).collect::<BTreeSet<_>>().into_iter().rev().collect::<Vec<_>>();
 let p=Program{schema:SCHEMA.into(),identity:identity(s)?,source:s.source.clone(),query_expression:root.clone(),language:s.language.clone(),explanation,groups,query_outcome:Value::Null,pending,nodes:BTreeMap::new(),render_order:vec![],render_index:0,association_index:0,dependent_groups:BTreeMap::new(),surfaces:BTreeMap::new(),class_surface_pending:Value::Null,unresolved_order:vec![],unresolved_index:0,unresolved_surfaces:BTreeMap::new(),unresolved_surface_pending:Value::Null,paragraphs:vec![],group_index:0,answer_index:0,step_index:0,group_trace:vec![],stage:"trace".into(),actual_grammar_coverage:0,actual_grammar_gaps:0,actual_explanation_steps:0};
 if crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8)>memory.saturating_sub(crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8)){return Ok(false);}
 store(s,&p)?;s.phase="semantic-discourse-realize".into();s.blocker=Value::Null;Ok(true)
}
/// The same proof-to-surface program carries independently scoped partial,
/// contrary, alternative and count results. The accepted original graph
/// fixes the question before any answer bindings are inspected.
fn begin_scoped(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let act=s.meaning["act"].as_str().unwrap_or("");let state=s.answers["status"].as_str().unwrap_or("");
 if !matches!(act,"query"|"count-query"|"alternative-query")||act=="query"&&state=="supported"||s.answers["closureComplete"]!=true||s.answers["absenceIsFalse"]!=false||s.answers["reviewedSourceQuery"].is_object()||s.answers["conditionalSolutions"].is_array()||!safe_scope(&s.meaning)||!matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){return Ok(false);}
 let queries=atoms(&s.meaning)?;if queries.is_empty()||queries.iter().any(|a|a.predicate.starts_with("event_")){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let held=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8);if held>memory{return Ok(false);}
 let Some((g,roots))=super::super::meaning_context::accepted_query_projection(s)?else{return Ok(false);};let [root]=roots.as_slice()else{return Ok(false);};let Some((force,actual_queries))=g.exact_native_query(root)else{return Ok(false);};if actual_queries!=queries{return Ok(false);}
 if g.alternatives.iter().filter(|a|a.admission==Admission::CompetingCompleteReading&&a.expression!=*root).any(|a|g.exact_native_query(&a.expression).is_none_or(|(f,atoms)|f!=force||atoms!=queries)){return Ok(false);}
 let explanation=force==SpeechForce::Explain||s.meaning["explain"]==true||s.meaning["conversationIntent"]["explanatoryPurpose"]==true;
 let Some(plan)=scoped_groups::plan(s,root,&queries,&force,explanation,c)?else{return Ok(false);};let groups=plan.groups;let pending=groups.iter().flat_map(|g|g.claims.iter().map(|c|c.selected)).collect::<BTreeSet<_>>().into_iter().rev().collect::<Vec<_>>();
 let p=Program{schema:SCHEMA.into(),identity:identity(s)?,source:s.source.clone(),query_expression:root.clone(),language:s.language.clone(),explanation,groups,query_outcome:plan.outcome,pending,nodes:BTreeMap::new(),render_order:vec![],render_index:0,association_index:0,dependent_groups:BTreeMap::new(),surfaces:BTreeMap::new(),class_surface_pending:Value::Null,unresolved_order:vec![],unresolved_index:0,unresolved_surfaces:BTreeMap::new(),unresolved_surface_pending:Value::Null,paragraphs:vec![],group_index:0,answer_index:0,step_index:0,group_trace:vec![],stage:"trace".into(),actual_grammar_coverage:0,actual_grammar_gaps:0,actual_explanation_steps:0};
 if crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8)>memory.saturating_sub(held){return Ok(false);}
 store(s,&p)?;s.phase="semantic-discourse-realize".into();s.blocker=Value::Null;Ok(true)
}
/// Admit independent original question components to the same proof discourse
/// engine. The source graph fixes component scope, not the available answers.
pub(super) fn begin_factorized(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let factor=s.answers["actualFactorizedJointAnswer"].clone();
 if factor["actualIndependentComponentsNotCartesianExpanded"]!=true||factor["actualJointSolutionsNotInvented"]!=true||s.answers["closureComplete"]!=true||s.meaning["act"]!="query"{return Ok(false);}
 let queries=atoms(&s.meaning)?;let components=decode::<Vec<Vec<usize>>>(&factor["actualOriginalQueryComponents"],"original independently scoped queries")?;
 let Some(answers)=factor["actualVerifiedComponentAnswers"].as_array()else{return Ok(false);};if components.len()!=answers.len()||components.len()<2{return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let held=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8);if held>memory{return Ok(false);}
 let Some((graph,roots))=super::super::meaning_context::response_graph(s)?else{return Ok(false);};let [root]=roots.as_slice()else{return Ok(false);};
 let Some((force,original))=graph.exact_native_query(root)else{return Ok(false);};if original!=queries||!matches!(force,SpeechForce::Question|SpeechForce::Explain){return Ok(false);}
 if graph.alternatives.iter().filter(|a|a.admission==Admission::CompetingCompleteReading&&a.expression!=*root).any(|a|graph.exact_native_query(&a.expression).is_none_or(|(f,atoms)|f!=force||atoms!=queries)){return Ok(false);}
 let explanation=force==SpeechForce::Explain||s.meaning["explain"]==true||s.meaning["conversationIntent"]["explanatoryPurpose"]==true;
 let mut groups=Vec::new();let mut outcomes=Vec::new();let mut original_indices=BTreeSet::new();
 for (ordinal,(indices,answer)) in components.iter().zip(answers).enumerate(){
  if indices.is_empty()||indices.iter().any(|i|*i>=queries.len()||!original_indices.insert(*i)){return Ok(false);}
  let atoms=indices.iter().map(|&i|queries[i].clone()).collect::<Vec<_>>();let binding_scope=digest("control.meaning.factorized-query-binding",&json!([s.source,indices]))?;
  let candidates=graph.context_links.iter().filter(|l|l.from==*root&&l.kind==ContextLinkKind::SourceDependency).filter_map(|l|graph.expressions.get(&l.to).filter(|n|n.scope.binding_scope.as_ref()==Some(&binding_scope)).map(|_|&l.to)).collect::<Vec<_>>();
  let [child]=candidates.as_slice()else{return Ok(false);};
  if graph.exact_native_query(child).is_none_or(|(f,a)|f!=SpeechForce::Question||a!=atoms){return Ok(false);}
  let Some(mut plan)=scoped_groups::plan_for(s,child,&atoms,&SpeechForce::Question,explanation,answer,"query",true,c)?else{return Ok(false);};
  for group in &mut plan.groups{group.scope["actualOriginalQueryComponentIndex"]=json!(ordinal);group.scope["actualOriginalQueryIndices"]=json!(indices);}
  groups.extend(plan.groups);outcomes.push(plan.outcome);
 }
 if original_indices.len()!=queries.len()||!groups.iter().any(|g|!g.claims.is_empty()){return Ok(false);}
 let pending=groups.iter().flat_map(|g|g.claims.iter().map(|c|c.selected)).collect::<BTreeSet<_>>().into_iter().rev().collect::<Vec<_>>();
 let outcome=json!({"actualOriginalMeaningGraphQuery":root,"actualOriginalSpeechForce":force,"actualOriginalAnswerStatus":s.answers["status"],"actualIndependentOriginalComponentOutcomes":outcomes,"actualOriginalScopesPreserved":true,"actualJointSolutionsNotInvented":true,"absenceIsFalse":false});
 let p=Program{schema:SCHEMA.into(),identity:identity(s)?,source:s.source.clone(),query_expression:root.clone(),language:s.language.clone(),explanation,groups,query_outcome:outcome,pending,nodes:BTreeMap::new(),render_order:vec![],render_index:0,association_index:0,dependent_groups:BTreeMap::new(),surfaces:BTreeMap::new(),class_surface_pending:Value::Null,unresolved_order:vec![],unresolved_index:0,unresolved_surfaces:BTreeMap::new(),unresolved_surface_pending:Value::Null,paragraphs:vec![],group_index:0,answer_index:0,step_index:0,group_trace:vec![],stage:"trace".into(),actual_grammar_coverage:0,actual_grammar_gaps:0,actual_explanation_steps:0};
 if crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8)>memory.saturating_sub(held){return Ok(false);}
 store(s,&p)?;s.phase="semantic-discourse-realize".into();s.blocker=Value::Null;Ok(true)
}
/// Reuse the common proof DAG, native grammar realization and scoped
/// answer program for a prior-context proposition agenda. Each temporal
/// part has its own exact validity boundary and immutable query scopes,
/// so a contrary proof at another time cannot contaminate this part.
pub(super) fn begin_contextual(s:&mut Interaction,indices:&[usize],time:Option<i64>,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if indices.is_empty()||s.meaning["act"]!="source-proposition-discourse-query"||s.meaning["actualResumableContextualProofAgenda"]!=true{return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let held=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8);if held>memory{return Ok(false);}
 let Some((graph,roots))=super::super::meaning_context::contextual_response_graph(s,indices)?else{return Ok(false);};let [root]=roots.as_slice()else{return Ok(false);};
 let scopes=s.answers["actualContextualProofQueryScopes"].as_array().ok_or("E_STATE: actual contextual proof scope ledger")?;let explanation=matches!(s.meaning["actualOriginalContextOperation"]["operation"].as_str(),Some("explain"|"consequence"));
 let mut groups=Vec::new();let mut outcomes=Vec::new();
 for &i in indices{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native contextual proof discourse admission".into());}let Some(scope)=scopes.get(i)else{return Ok(false);};if scope["time"]!=json!(time)||scope["actualIndependentSourceAndTimeScope"]!=true{return Ok(false);}
  let qs=decode::<Vec<Atom>>(&scope["atoms"],"actual contextual proof query atoms")?;let binder=digest("control.meaning.contextual-proof-scope-binding",&json!([s.source,scope["actualScopeIdentity"]]))?;
  let children=graph.context_links.iter().filter(|l|l.from==*root&&l.kind==ContextLinkKind::SourceDependency).filter_map(|l|graph.expressions.get(&l.to).filter(|n|n.scope.binding_scope.as_ref()==Some(&binder)&&n.scope.time==time).map(|_|&l.to)).collect::<Vec<_>>();let [child]=children.as_slice()else{return Ok(false);};
  if graph.exact_native_query(child).is_none_or(|(force,a)|force!=SpeechForce::Question||a!=qs){return Ok(false);}
  let Some(mut plan)=scoped_groups::plan_for_at(s,child,&qs,&SpeechForce::Question,explanation,&scope["answer"],"query",true,time,c)?else{return Ok(false);};
  for group in &mut plan.groups{group.scope["actualContextualProofQueryScopeIndex"]=json!(i);group.scope["actualContextualTemporalScope"]=json!(time);group.scope["actualOriginalScopeMode"]=scope["mode"].clone();group.scope["actualOriginalSourceGroupOrdinals"]=scope["originalGroupIndices"].clone();}
  groups.extend(plan.groups);outcomes.push(plan.outcome);
 }
 if groups.is_empty(){return Ok(false);}let pending=groups.iter().flat_map(|g|g.claims.iter().map(|c|c.selected)).collect::<BTreeSet<_>>().into_iter().rev().collect::<Vec<_>>();
 let outcome=json!({"actualOriginalMeaningGraphQuery":root,"actualOriginalAnswerStatus":"contextual","actualOriginalSpeechForce":if explanation{"explain"}else{"verify"},"actualIndependentOriginalContextualScopes":outcomes,"actualProofEvaluationTimePresent":true,"actualProofEvaluationTime":time,"actualContextualContinuation":true,"actualContextualProofScopeOrdinals":indices,"actualOriginalScopeAndTimePreserved":true,"absenceIsFalse":false});
 let p=Program{schema:SCHEMA.into(),identity:identity(s)?,source:s.source.clone(),query_expression:root.clone(),language:s.language.clone(),explanation,groups,query_outcome:outcome,pending,nodes:BTreeMap::new(),render_order:vec![],render_index:0,association_index:0,dependent_groups:BTreeMap::new(),surfaces:BTreeMap::new(),class_surface_pending:Value::Null,unresolved_order:vec![],unresolved_index:0,unresolved_surfaces:BTreeMap::new(),unresolved_surface_pending:Value::Null,paragraphs:vec![],group_index:0,answer_index:0,step_index:0,group_trace:vec![],stage:"trace".into(),actual_grammar_coverage:0,actual_grammar_gaps:0,actual_explanation_steps:0};
 if crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8)>memory.saturating_sub(held){return Ok(false);}
 store(s,&p)?;s.phase="semantic-discourse-realize".into();s.blocker=Value::Null;Ok(true)
}
fn evaluation_time(s:&Interaction,p:&Program)->Result<Option<i64>,String>{if p.query_outcome["actualProofEvaluationTimePresent"]==true{decode(&p.query_outcome["actualProofEvaluationTime"],"actual contextual proof evaluation time")}else{Ok(s.time)}}
fn proof_node(s:&Interaction,slot:usize,prior:&BTreeMap<String,BTreeSet<String>>,explain:bool,time:Option<i64>)->Result<ProofNode,String>{
 let b=s.knowledge.beliefs.get(slot).and_then(Option::as_ref).ok_or("E_PROOF: discourse live belief disappeared")?;if b.epistemic.conditional()||!b.valid.contains(time)||b.atom.validate(true).is_err(){return Err("E_PROOF: discourse belief scope changed".into());}
 let contrary=s.knowledge.live_relation_beliefs(&b.atom.predicate,b.atom.arguments.len(),time).filter(|p|p.atom==b.atom.opposite()&&!p.epistemic.conditional()).map(|p|json!({"belief":p.id,"atom":p.atom,"sources":p.sources})).collect::<Vec<_>>();
 let mut parents=vec![];let mut actual_rule=None;
 if explain{if let Some(id)=&b.rule{
  let rule=s.knowledge.rules.iter().find(|r|&r.id==id&&!r.epistemic.conditional()).ok_or("E_PROOF: discourse original rule unavailable")?;
  let conclusion=semantic::substitute_atom(&rule.conclusion,&b.bindings)?;let premises=rule.premises.iter().map(|p|semantic::substitute_atom(p,&b.bindings)).collect::<Result<Vec<_>,_>>()?;
  if conclusion!=b.atom||premises.len()!=b.parents.len()||!rule.sources.iter().all(|r|b.sources.contains(r)){return Err("E_PROOF: discourse rule replay differs from accepted conclusion".into());}
  // Preserve actual premise positions, including repeated use of the same
  // source proof. Native rule support order is checked, not guessed.
  for (a,&idx) in premises.iter().zip(&b.parents){let parent=s.knowledge.beliefs.get(idx).and_then(Option::as_ref).ok_or("E_PROOF: discourse premise unavailable")?;if idx>=slot||parent.atom!=*a||parent.epistemic.conditional()||!parent.valid.contains(time)||!parent.sources.is_subset(&b.sources){return Err("E_PROOF: discourse rule premise scope changed".into());}parents.push(idx);}
  actual_rule=Some(json!({"ruleId":rule.id,"ruleSourceRoots":rule.sources,"actualRuleBindings":b.bindings,"exactGroundedPremises":premises,"exactGroundedConclusion":conclusion,"actualParentSlots":parents,"logicalRuleNotCausalIdentification":true}));
 }}
 let prior_context=prior.get(&b.id).into_iter().flatten().cloned().collect();
 Ok(ProofNode{slot,belief:b.id.clone(),atom:b.atom.clone(),sources:b.sources.clone(),epistemic:b.epistemic.clone(),actual_rule,parents,contrary,prior_context})
}
fn lexical(s:&Interaction,node:&ProofNode,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{let a=&node.atom;
 if a.predicate=="source_scoped_predication"{return surface_graph::realize_source_scoped(s,a,grant,c);}
 if s.language=="en"{match surface_graph::realize_atom(s,a,grant,c){Ok(Some(v))=>Ok(Some(v)),Ok(None)=>Ok(sentence(s,&json!(a)).map(|text|json!({"text":text,"actualExactNativeSentence":true,"meaning":{"act":"assert","atoms":[a]}}))),Err(e)=>Err(e)}}else{surface_graph::realize_multilingual(s,a,grant,c)}
}
fn fragment(s:&Interaction,p:&Program,slot:usize)->Result<String,String>{let node=p.nodes.get(&slot).ok_or("E_STATE: discourse proof node missing")?;let key=node.atom.key();let text=p.surfaces.get(&key).and_then(|v|v["text"].as_str());if let Some(text)=text{return Ok(text.to_owned());}
 let description=semantic_description::describe(s,&node.atom,false,&json!({"memoryBytes":0,"work":0}),&AtomicBool::new(false))?;Ok(description["text"].as_str().unwrap_or("").to_owned())
}
fn sentence_join(lang:&str,clauses:&[String])->String{let mut out=String::new();for clause in clauses{if !out.is_empty()&&lang!="ja"{out.push(' ');}out.push_str(clause.trim());if !out.ends_with(['.','!','?','。','！','？']){out.push(if lang=="ja"{'。'}else{'.'});}}out}
fn intro(lang:&str,kind:&str)->&'static str{match(lang,kind){
 ("fr","proof")=>"Voici le raisonnement qui relie ces éléments :",("de","proof")=>"So hängen die Prämissen und die Schlussfolgerung zusammen:",("ja","proof")=>"根拠から結論までの推論は次のとおりです：",
 ("fr","premise")=>"Prémisses conjointes :",("de","premise")=>"Gemeinsam erforderliche Prämissen:",("ja","premise")=>"必要な前提：",
 ("fr","conclusion")=>"La règle en déduit :",("de","conclusion")=>"Daraus folgt gemäß der Regel:",("ja","conclusion")=>"規則から導かれる結論：",
 ("fr","reported")=>"D'après les éléments rapportés :",("de","reported")=>"Nach den vorliegenden Angaben:",("ja","reported")=>"報告された情報によると：",
 ("fr","direct")=>"Ces relations sont directement rapportées ; aucune cause distincte n’est établie.",("de","direct")=>"Diese Beziehungen sind direkt berichtet; eine eigene Ursache ist nicht belegt.",("ja","direct")=>"これらは直接報告された関係であり、別の原因は確定していません。",(_,"direct")=>"These relationships are directly reported; the evidence does not establish a separate underlying cause.",
 ("fr","conflict")=>"Cette étape dépend d'éléments contradictoires.",("de","conflict")=>"Dieser Schluss stützt sich auf widersprüchliche Angaben.",("ja","conflict")=>"この推論には矛盾する情報が含まれます。",
 (_,"proof")=>"Here is how the evidence supports the conclusion:",(_,"premise")=>"The rule requires these premises together:",(_,"conclusion")=>"From those premises, the rule establishes:",(_,"conflict")=>"This step depends on conflicting evidence.",_=>"From the information available:"}}

fn render_pair(s:&Interaction,p:&Program,left:usize,right:usize,rule:Option<&Value>,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let l=&p.nodes[&left];let r=&p.nodes[&right];if !l.contrary.is_empty()||!r.contrary.is_empty(){return Ok(None);}let(Some(a),Some(b))=(p.surfaces.get(&l.atom.key()),p.surfaces.get(&r.atom.key()))else{return Ok(None);};
 if a["actualSourceAttributedSurfaceNotGeneratedGrammar"]==true||b["actualSourceAttributedSurfaceNotGeneratedGrammar"]==true{return Ok(None);}
 let witness=rule.cloned().unwrap_or_else(||json!({"actualLeftProof":l.belief,"actualRightProof":r.belief,"actualSameAnswerGroup":true,"noNewCausalRelation":true}));
 if s.language=="en"{surface_graph::compose_proof_pair(s,a,b,rule.is_some(),&witness,grant,c)}else if matches!(s.language.as_str(),"fr"|"de"){multilingual_discourse::compose(s,a,b,if rule.is_some(){multilingual_discourse::Relation::Explanation}else{multilingual_discourse::Relation::All},&witness,grant,c)}else{Ok(None)}
}
fn answer_paragraph(s:&Interaction,p:&Program,g:&AnswerGroup,begin:usize,grant:&Value,c:&AtomicBool)->Result<(Paragraph,usize),String>{
 let left=g.claims.get(begin).ok_or("E_STATE: source answer position")?.selected;let available=grant["work"].as_u64().unwrap_or(0);let mut work=0u64;let mut slots=vec![left];let mut clauses=Vec::<String>::new();let mut replays=Vec::new();
 // The exact accepted answer tuple, not a lexical topic guess, supplies the
 // conjunction scope. A contrary witness or source-attributed display is a
 // real boundary: do not merge it into an unqualified fluent statement.
 let mut group_slots=Vec::new();let mut group_surfaces=Vec::new();for claim in g.claims.iter().skip(begin){let node=&p.nodes[&claim.selected];if !node.contrary.is_empty(){break;}let Some(surface)=p.surfaces.get(&node.atom.key()).filter(|row|row["actualSourceAttributedSurfaceNotGeneratedGrammar"]!=true)else{break;};if !(surface["exactSemanticReplay"]==true||surface["exactRoleAndPolarityReplay"]==true&&surface["speechForcePreserved"]==true){break;}let estimated=(group_slots.len()as u64+1).saturating_mul(384);if estimated>available.saturating_sub(64){break;}group_slots.push(claim.selected);group_surfaces.push(surface);}
 let mut width=group_slots.len();while width>=3&&work<available.saturating_sub(64){let mut local=grant.clone();local["work"]=json!(available.saturating_sub(work).saturating_sub(64u64.saturating_mul(width as u64)));let group_result=multilingual_discourse::compose_group(s,&group_surfaces[..width],multilingual_discourse::Relation::All,&json!({"actualSameAcceptedAnswerGroup":g.identity,"actualExactBinding":g.bindings,"actualIndependentSelectedProofSlots":&group_slots[..width],"actualSelectedProofBeliefs":group_slots[..width].iter().map(|slot|p.nodes[slot].belief.clone()).collect::<Vec<_>>(),"originalAnswerTuplePreserved":true,"noNewCausalRelation":true}),&local,c)?;work=work.saturating_add(group_result.work);if let Some(row)=group_result.surface{clauses.push(row["text"].as_str().unwrap_or("").into());slots=group_slots[..width].to_vec();replays.push(row);break;}width/=2;}
 if clauses.is_empty()&&available.saturating_sub(work)>=256{if let Some(right)=g.claims.get(begin+1).map(|r|r.selected).filter(|r|p.nodes[&left].atom.arguments.first()==p.nodes[r].atom.arguments.first()){let mut local=grant.clone();local["work"]=json!(available.saturating_sub(work).saturating_sub(128));if let Some(r)=render_pair(s,p,left,right,None,&local,c)?{work=work.saturating_add(r["actualNativeSurfaceWorkUsed"].as_u64().unwrap_or(128));clauses.push(r["text"].as_str().unwrap_or("").into());slots.push(right);replays.push(r);}}}
 if clauses.is_empty(){clauses.push(fragment(s,p,left)?);}
 let used=slots.len();let text=sentence_join(&s.language,&clauses);Ok((Paragraph{group:g.identity.clone(),segment:"direct-answer".into(),text,slots,actual_surface_program:json!({"actualNativeSourceDiscourseReplays":replays,"actualNativeDiscourseCompositionWork":work,"actualExactBinding":g.bindings,"originalAnswerTuplePreserved":true})},used))
}

fn unresolved_paragraph(s:&Interaction,p:&Program,g:&AnswerGroup,grant:&Value,c:&AtomicBool)->Result<Paragraph,String>{
 let mut surfaces=vec![];let mut clauses=vec![];for q in &g.unresolved{let surface=if let Some(v)=p.unresolved_surfaces.get(&q.key()){v.clone()}else{semantic_description::describe(s,q,true,grant,c)?};
  let text=surface["text"].as_str().filter(|v|!v.is_empty()).unwrap_or("");if !text.is_empty(){clauses.push(text.to_owned());}surfaces.push(json!({"actualOriginalUnresolvedQuery":q,"actualNativeScopeDescription":surface,"scopeOnlyNotAsserted":true}));}
 Ok(Paragraph{group:g.identity.clone(),segment:"unresolved-scope".into(),text:sentence_join(&s.language,&clauses),slots:vec![],actual_surface_program:json!({"actualUnresolvedScopeDescriptions":surfaces,"actualOriginalScope":g.scope,"absenceIsFalse":false})})
}
fn scope_intro(lang:&str,kind:&str)->&'static str{match(lang,kind){
 ("fr","joint")=>"Réponse établie pour la combinaison complète :",("de","joint")=>"Belegte Antwort für die vollständige Kombination:",("ja","joint")=>"全条件を満たす確認済みの答え：",
 ("fr","supported")=>"Établi séparément :",("de","supported")=>"Einzeln belegt:",("ja","supported")=>"個別に確認済み：",
 ("fr","refuted")=>"Élément contraire établi :",("de","refuted")=>"Beleg für das Gegenteil:",("ja","refuted")=>"反対の証拠がある内容：",
 ("fr","inconsistent")=>"Éléments contradictoires pour cette même portée :",("de","inconsistent")=>"Widersprüchliche Belege in diesem selben Zusammenhang:",("ja","inconsistent")=>"同じ条件に対する矛盾した証拠：",
 ("fr","unknown")=>"Je n’ai pas pu établir :",("de","unknown")=>"Nicht belegt:",("ja","unknown")=>"未確認：",
 ("fr","conditional")=>"La source l’évoque sous condition, sans le confirmer :",("de","conditional")=>"Nur bedingt durch die Quelle gestützt, nicht bestätigt:",("ja","conditional")=>"条件付きの情報のみで未確認：",
 ("fr","partial")=>"Je peux établir certaines parties, mais pas la réponse complète sous les mêmes conditions.",("de","partial")=>"Einzelne Teile sind belegt, aber keine vollständige Antwort unter denselben Bedingungen.",("ja","partial")=>"一部は確認できていますが、同じ条件で全体の答えは確定していません。",
 ("fr","conflict")=>"Les preuves se contredisent pour certaines réponses.",("de","conflict")=>"Für manche Antworten widersprechen sich die Belege.",("ja","conflict")=>"一部の答えについて証拠が矛盾しています。",
 ("fr","contrary")=>"Au moins une des conditions requises est contredite.",("de","contrary")=>"Mindestens eine erforderliche Bedingung wird widerlegt.",("ja","contrary")=>"少なくとも一つの必要条件には反対の証拠があります。",
 ("fr","alternatives")=>"Voici ce qui est établi pour chaque possibilité :",("de","alternatives")=>"Das ist für die einzelnen Möglichkeiten belegt:",("ja","alternatives")=>"各選択肢について確認できる内容：",
 ("fr","count-unknown")=>"Je ne peux pas établir un nombre exact de correspondances vérifiées.",("de","count-unknown")=>"Eine genaue Zahl belegter Übereinstimmungen ist noch nicht möglich.",("ja","count-unknown")=>"確認できた一致の正確な件数は未確定です。",
 (_, "joint")=>"Verified complete answer:",(_, "supported")=>"Established independently:",(_, "refuted")=>"Contrary evidence:",(_, "inconsistent")=>"Conflicting evidence for the same scope:",(_, "unknown")=>"Not established:",(_, "conditional")=>"Only conditionally reported, not established:",(_, "partial")=>"I can establish some parts independently, but not the complete answer under the same conditions.",(_, "conflict")=>"The evidence conflicts for some answers.",(_, "contrary")=>"At least one required condition is contradicted.",(_, "alternatives")=>"For the individual alternatives:",(_, "count-unknown")=>"I cannot establish an exact number of verified matches.",_=>""}}
fn count_text(lang:&str,count:u64)->String{match lang{"fr"=>format!("Je peux vérifier {count} correspondances distinctes."),"de"=>format!("Ich kann {count} unterschiedliche Übereinstimmungen belegen."),"ja"=>format!("確認できた異なる一致は{count}件です。"),_=>format!("I can verify {count} distinct {}.",if count==1{"match"}else{"matches"})}}
fn count_explanation(lang:&str)->&'static str{match lang{"fr"=>"Chaque combinaison complète distincte a été comptée une seule fois, même si plusieurs preuves la soutiennent.","de"=>"Jede vollständig belegte unterschiedliche Kombination wurde einmal gezählt, auch wenn mehrere Belege dafür vorliegen.","ja"=>"複数の証拠があっても、全条件を満たす同じ組み合わせは一度だけ数えています。",_=>"Each distinct complete binding is counted once, even when several independent proofs support it."}}
fn scope_blocks(s:&Interaction,p:&Program)->Vec<String>{
 let outcome=&p.query_outcome;let count=outcome["actualVerifiedCount"].as_u64();let alternatives=outcome["actualAlternativeRequested"]==true;let status=outcome["actualOriginalAnswerStatus"].as_str().unwrap_or("");let mut blocks=vec![];
 if let Some(count)=count{blocks.push(count_text(&s.language,count));if p.explanation{blocks.push(count_explanation(&s.language).into());}return blocks;}
 if outcome["actualCountRequested"]==true{blocks.push(scope_intro(&s.language,"count-unknown").into());}
 if alternatives{blocks.push(scope_intro(&s.language,"alternatives").into());}
 else if status=="unknown"{blocks.push(scope_intro(&s.language,"partial").into());}
 else if status=="inconsistent"{blocks.push(scope_intro(&s.language,"conflict").into());}
 else if status=="refuted"{blocks.push(scope_intro(&s.language,"contrary").into());}
 let contextual=outcome["actualContextualContinuation"]==true;let mut contextual_blocks=Vec::<(String,Vec<String>)>::new();let mut paragraph_index=BTreeMap::<&str,Vec<&str>>::new();for row in p.paragraphs.iter().filter(|r|matches!(r.segment.as_str(),"direct-answer"|"unresolved-scope")){paragraph_index.entry(row.group.as_str()).or_default().push(row.text.as_str());}
 for g in &p.groups{let paragraphs=paragraph_index.get(g.identity.as_str()).map(Vec::as_slice).unwrap_or(&[]);if paragraphs.is_empty(){continue;}
  let kind=g.scope["kind"].as_str().unwrap_or("");let state=g.scope["status"].as_str().unwrap_or("");let label=if kind=="complete-joint-binding"{"joint"}else if state=="source-conditional-unqualified"{"conditional"}else{state};let lead=scope_intro(&s.language,label);
  let text=paragraphs.join(" ");if contextual{
   let mode=g.scope["actualOriginalScopeMode"].as_str().unwrap_or("");let heading=if mode=="derived-consequence"&&kind=="complete-joint-binding"{match s.language.as_str(){"fr"=>"Conséquences déduites :","de"=>"Abgeleitete Konsequenzen:","ja"=>"導出された帰結：",_=>"Derived consequences:"}}else{lead};
   let key=heading.to_owned();if let Some((_,parts))=contextual_blocks.last_mut().filter(|(k,_)|*k==key){if !parts.contains(&text){parts.push(text);}}else{contextual_blocks.push((key,vec![text]));}
  }else if lead.is_empty(){blocks.push(text);}else{blocks.push(format!("{lead} {text}"));}
 }
 for (label,parts) in contextual_blocks{let text=parts.join(" ");if label.is_empty(){blocks.push(text);}else{blocks.push(format!("{label} {text}"));}}
 blocks
}
fn step_paragraph(s:&Interaction,p:&Program,g:&AnswerGroup,slot:usize,grant:&Value,c:&AtomicBool)->Result<Paragraph,String>{
 let node=&p.nodes[&slot];let Some(rule)=node.actual_rule.as_ref()else{return Err("E_STATE: non-rule step admitted as proof explanation".into());};let premises=node.parents.iter().map(|i|fragment(s,p,*i)).collect::<Result<Vec<_>,_>>()?;let conclusion=fragment(s,p,slot)?;
 let conflict=node.parents.iter().any(|i|!p.nodes[i].contrary.is_empty())||!node.contrary.is_empty();
 // A binary grammatical explanation is valid only for a complete
 // single-premise rule. Never use "because P" for an omitted conjunction.
 let available=grant["work"].as_u64().unwrap_or(0);let mut work=0u64;let mut joined_premises=None;let mut pair=None;if !conflict&&node.parents.len()==1&&available>=192{let mut local=grant.clone();local["work"]=json!(available.saturating_sub(64));pair=render_pair(s,p,slot,node.parents[0],Some(rule),&local,c)?;if let Some(row)=&pair{work=row["actualNativeSurfaceWorkUsed"].as_u64().unwrap_or(128);}}
 if !conflict&&node.parents.len()>1{let surfaces=std::iter::once(slot).chain(node.parents.iter().copied()).map(|slot|p.surfaces.get(&p.nodes[&slot].atom.key())).collect::<Option<Vec<_>>>();if let Some(surfaces)=surfaces{let mut local=grant.clone();local["work"]=json!(available.saturating_sub(64));let result=multilingual_discourse::compose_group(s,&surfaces,multilingual_discourse::Relation::Explanation,rule,&local,c)?;work=work.saturating_add(result.work);pair=result.surface;if pair.is_none()&&available.saturating_sub(work)>64{local["work"]=json!(available.saturating_sub(work).saturating_sub(64));let result=multilingual_discourse::compose_group(s,&surfaces[1..],multilingual_discourse::Relation::All,&json!({"actualExactNativeRulePremiseConjunction":rule,"actualAllJointPremisesRequired":true,"logicalRelationNotPhysicalCausalIdentification":true}),&local,c)?;work=work.saturating_add(result.work);joined_premises=result.surface;}}}
 let text=if let Some(v)=pair.as_ref(){v["text"].as_str().unwrap_or("").to_owned()}else{let ptext=joined_premises.as_ref().and_then(|r|r["text"].as_str()).map(str::to_owned).unwrap_or_else(||sentence_join(&s.language,&premises));format!("{} {} {} {}",intro(&s.language,"premise"),ptext,intro(&s.language,"conclusion"),sentence_join(&s.language,&[conclusion]))};
 let text=if conflict{format!("{} {}",intro(&s.language,"conflict"),text)}else{text};
 Ok(Paragraph{group:g.identity.clone(),segment:"logical-proof-step".into(),text,slots:std::iter::once(slot).chain(node.parents.iter().copied()).collect(),actual_surface_program:json!({"actualRuleReplay":rule,"actualNativeClauseComposition":pair,"actualNativeJointPremiseComposition":joined_premises,"actualNativeDiscourseCompositionWork":work,"actualEveryPremiseRetainedTogether":true,"actualContraryWitnesses":node.parents.iter().flat_map(|i|p.nodes[i].contrary.iter()).chain(node.contrary.iter()).collect::<Vec<_>>(),"logicalRelationNotPhysicalCausalIdentification":true})})
}
/// An independently closed direct answer group can be delivered before the
/// remaining surface generation finishes. It must already be an immutable
/// prefix of the actual native discourse program, not a second speculative
/// presentation. Scoped uncertainty, competing proofs and current mutation
/// are deliberately left on the ordinary final response path.
pub(super) fn stable_live_prefix(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let Some(lease)=super::super::meaning_context::ephemeral_elysium_context(s)else{return Ok(None);};let Some(generation)=s.evidence.source_packet_generation()else{return Ok(None);};
 if s.phase!="semantic-discourse-realize"||s.meaning["act"]!="query"||s.answers["status"]!="supported"||s.answers["closureComplete"]!=true||!s.compound.is_null()||s.plan["kind"].is_string(){return Ok(None);}
 let r=&s.discourse[FIELD];if r["digest"]!=digest("control.proof-discourse-program",&r["body"])?{return Ok(None);}
 let p:Program=decode(&r["body"],"progressive exact native proof discourse")?;
 if p.schema!=SCHEMA||p.identity!=identity(s)?||p.source!=s.source||p.language!=s.language||p.query_outcome.is_object()||p.group_index==0||!p.pending.is_empty()||p.nodes.is_empty()||p.nodes.values().any(|n|!n.contrary.is_empty()||n.epistemic.conditional()){return Ok(None);}
 let Some(g)=p.groups.first()else{return Ok(None);};if g.claims.is_empty()||!g.unresolved.is_empty(){return Ok(None);}
 // A complete first binding, not one member of a conjunction.
 let paragraphs=p.paragraphs.iter().filter(|row|row.group==g.identity&&row.segment=="direct-answer").collect::<Vec<_>>();
 let slots=paragraphs.iter().flat_map(|row|row.slots.iter().copied()).collect::<Vec<_>>();if slots!=g.claims.iter().map(|r|r.selected).collect::<Vec<_>>(){return Ok(None);}
 let mut roots=BTreeSet::from([s.source.clone()]);let mut claims=Vec::new();
 for claim in &g.claims{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native progressive proof unit".into());}let Some(n)=p.nodes.get(&claim.selected)else{return Ok(None);};let Some(b)=s.knowledge.beliefs.get(claim.selected).and_then(Option::as_ref)else{return Ok(None);};
  if b.id!=n.belief||b.atom!=claim.atom||b.sources!=n.sources||b.epistemic.conditional()||!b.valid.contains(s.time)||!n.contrary.is_empty(){return Ok(None);}
  let Some(surface)=p.surfaces.get(&n.atom.key())else{return Ok(None);};
  if surface["actualSourceAttributedSurfaceNotGeneratedGrammar"]==true||surface["actualSourceLanguageFallback"]==true||surface["actualSourceAttributedSurfaceNotRequestedGrammar"]==true||!(surface["exactSemanticReplay"]==true||surface["exactRoleAndPolarityReplay"]==true&&surface["speechForcePreserved"]==true){return Ok(None);}
  roots.extend(n.sources.iter().cloned());claims.push(json!({"actualOriginalAnswerExpression":claim.expression,"actualGroundedAtom":claim.atom,"actualSelectedProofBelief":n.belief,"actualOriginalProofSourceRoots":n.sources,"actualExactNativeSurfaceSha256":digest("control.progressive-native-proof-surface",surface)?}));
 }
 if roots.iter().any(|r|!super::super::evidence::packet_source_allowed(lease,generation,r)){return Ok(None);}
 let mut text=paragraphs.iter().map(|row|row.text.as_str()).collect::<Vec<_>>().join(" ");if text.trim().is_empty(){return Ok(None);}
 // Exactly the same outer attribution and paragraph order as complete.
 if p.nodes.values().any(|n|n.sources.iter().any(|r|!registered_utterance(r))){text=format!("{} {}",intro(&s.language,"reported"),text);}
 // The selected first group independently replayed every exact target
 // surface; its actual native connective composition is in paragraphs.
 // Unverified/mixed source spellings are not streamed in this path.
 if paragraphs.iter().flat_map(|q|q.actual_surface_program["actualNativeSourceDiscourseReplays"].as_array().into_iter().flatten()).any(|v|v["actualSourceLanguageFallback"]==true||v["actualSourceAttributedSurfaceNotGeneratedGrammar"]==true){return Ok(None);}
 let sha=asterion_store::persistence::hash(text.as_bytes());
 let speech=json!({"schema":"asterion.control.exact-native-discourse-speech-presentation/1","finalAnswerSha256":sha,"exactSpeechUnits":[{"exactFinalAnswerUtf8Span":[0,text.len()],"text":text,"language":s.language,"actualOriginalLanguageVerified":true,"actualExactSourceSpanSha256":sha}],"homogeneousLanguage":s.language,"mixedLanguage":false,"actualAllSourceLanguageSpansVerified":true,"actualExactLanguageOrExplicitPronunciationContextCoverage":true,"sharedConversationIdentityPreserved":true,"playbackAuthorized":false});
 let body=json!({"schema":"asterion.control.native-progressive-proof-prefix/1","actualOriginalOwnerSource":s.source,"actualOriginalInputSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualSourcePacketLease":lease,"actualSourcePacketGeneration":generation,"actualNativeModelRevision":s.model["revision"],"actualKnowledgeRevision":s.knowledge.revision,"actualOriginalProofDiscourseIdentity":p.identity,"actualOriginalQuestionExpression":p.query_expression,"actualCompleteFirstAnswerGroupIdentity":g.identity,"actualCompleteOriginalBinding":g.bindings,"actualIndependentlyLiveOriginalProofClaims":claims,"actualOriginalSourceRoots":roots,"actualExactPrefixText":text,"actualExactPrefixSha256":asterion_store::persistence::hash(text.as_bytes()),"actualExactPrefixUtf8Bytes":text.len(),"actualPrefixSpeechPresentation":speech,"actualOriginalNativeResponseLanguage":s.language,"actualCompleteOriginalObjectiveFulfillmentEstablished":false,"actualDeviceDeliveryOrOwnerUnderstandingEstablished":false,"newCaptureOrExternalExecutionAuthorized":false});
 if crate::cognition::engineering::resident_bytes(&body)?.saturating_mul(2)>grant["memoryBytes"].as_u64().unwrap_or(0)/48{return Ok(None);}
 Ok(Some(json!({"body":body,"digest":digest("control.native-progressive-proof-prefix",&body)?})))
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let record=s.discourse[FIELD].clone();if record["digest"]!=digest("control.proof-discourse-program",&record["body"])?{return Err("E_INTEGRITY: native proof discourse checkpoint".into());}let mut p:Program=decode(&record["body"],"native proof discourse program")?;if p.schema!=SCHEMA||p.identity!=identity(s)?||p.source!=s.source||p.language!=s.language{return Err("E_CONTINUATION: native proof discourse original meaning changed".into());}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut remaining=grant["work"].as_u64().unwrap_or(0);let held=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8);let mut resident=crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8);let mut prior=BTreeMap::<String,BTreeSet<String>>::new();let retained=super::semantic_context::reference_propositions(s);for g in &retained.groups{let Some(source)=g["actualOriginalSource"].as_str()else{continue;};for row in g["actualGroundedPropositions"].as_array().into_iter().flatten(){if let Some(b)=row["originalBeliefId"].as_str(){prior.entry(b.into()).or_default().insert(source.into());}}}
 loop{
  if c.load(Ordering::Acquire){store(s,&p)?;s.blocker=json!({"kind":"interrupted","actualProofDiscourseWorkRetained":true});return Ok(());}
  let mut needed=held.saturating_add(resident);if needed>memory{resident=crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8);needed=held.saturating_add(resident);}if needed>memory{store(s,&p)?;s.blocker=json!({"kind":"memory","minimumMemoryBytes":needed,"actualProofDiscourseWorkRetained":true});return Ok(());}
  if remaining==0{store(s,&p)?;s.blocker=Value::Null;return Ok(());}
  match p.stage.as_str(){
   "trace"=>{if let Some(slot)=p.pending.pop(){if p.nodes.contains_key(&slot){spend(s,&mut remaining,1);continue;}let n=proof_node(s,slot,&prior,p.explanation,evaluation_time(s,&p)?)?;resident=resident.saturating_add(crate::cognition::workspace::serialized_extent(&n)?.saturating_mul(16)).saturating_add((n.parents.len()as u64).saturating_mul(128));p.pending.extend(n.parents.iter().rev().copied());p.nodes.insert(slot,n);spend(s,&mut remaining,1);}else{p.render_order=p.nodes.keys().copied().collect();for g in &p.groups{for claim in &g.claims{p.dependent_groups.entry(claim.selected).or_default().insert(g.identity.clone());}}resident=crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8);p.stage="associate".into();}}
   "associate"=>{if p.association_index>=p.render_order.len(){
     // Dependency association has completed in topological order. Only
     // subsequent surface generation is reordered: the selected original
     // answer slots precede explanatory premises for early useful speech.
     if super::super::meaning_context::ephemeral_elysium_context(s).is_some()&&p.query_outcome.is_null(){
      let mut seen=BTreeSet::new();let mut prioritized=p.groups.iter().flat_map(|g|g.claims.iter().map(|r|r.selected)).filter(|r|seen.insert(*r)).collect::<Vec<_>>();prioritized.extend(p.render_order.iter().copied().filter(|r|seen.insert(*r)));p.render_order=prioritized;
     }p.stage="realize".into();continue;}let slot=p.render_order[p.render_order.len()-1-p.association_index];let members=p.dependent_groups.get(&slot).cloned().unwrap_or_default();let parents=&p.nodes[&slot].parents;for parent in parents{let entry=p.dependent_groups.entry(*parent).or_default();for member in &members{if entry.insert(member.clone()){resident=resident.saturating_add((member.len()as u64).saturating_mul(16).saturating_add(256));}}}p.association_index+=1;spend(s,&mut remaining,1);}
   "realize"=>{
    // Interleave the actual first group assembly once all its independent
    // proof surfaces exist. These become the same immutable paragraphs the
    // final renderer consumes; no alternate preview sentence is generated.
    if super::super::meaning_context::ephemeral_elysium_context(s).is_some()&&p.query_outcome.is_null()&&p.group_index==0&&p.nodes.values().all(|n|n.contrary.is_empty()){
     if let Some(first)=p.groups.first().filter(|g|g.unresolved.is_empty()&&!g.claims.is_empty()&&g.claims.iter().all(|r|p.nodes.get(&r.selected).is_some_and(|n|p.surfaces.get(&n.atom.key()).is_some_and(|v|v["actualSourceAttributedSurfaceNotGeneratedGrammar"]!=true&&v["actualSourceLanguageFallback"]!=true)))).cloned(){
      if p.answer_index>=first.claims.len(){p.group_index=1;p.answer_index=0;}
      else if remaining>=64{let mut local=grant.clone();local["work"]=json!(remaining);
       let (paragraph,used)=match answer_paragraph(s,&p,&first,p.answer_index,&local,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{store(s,&p)?;s.blocker=json!({"kind":if e.starts_with("E_CANCELLED"){"interrupted"}else{"primitive-grant"},"detail":e,"actualProofDiscourseWorkRetained":true});return Ok(());},Err(e)=>return Err(e)};
       resident=resident.saturating_add(crate::cognition::workspace::serialized_extent(&paragraph)?.saturating_mul(16));let work=paragraph.actual_surface_program["actualNativeDiscourseCompositionWork"].as_u64().unwrap_or(0);p.paragraphs.push(paragraph);p.answer_index+=used;if p.answer_index>=first.claims.len(){p.group_index=1;p.answer_index=0;}spend(s,&mut remaining,work.saturating_add(64u64.saturating_mul(used as u64)));continue;
      }
     }
    }
    if p.render_index>=p.render_order.len(){let mut unique=BTreeSet::new();p.unresolved_order=p.groups.iter().flat_map(|g|g.unresolved.iter().cloned()).filter(|q|unique.insert(q.key())).collect();p.stage="realize-unresolved".into();continue;}
    if remaining<64{store(s,&p)?;s.blocker=json!({"kind":"primitive-grant","minimumWork":64,"detail":"native grammar realization work budget","actualProofDiscourseWorkRetained":true});return Ok(());}
    let slot=p.render_order[p.render_index];let node=p.nodes[&slot].clone();let key=node.atom.key();let mut consumed=64;
    if !p.surfaces.contains_key(&key){let mut local=grant.clone();local["work"]=json!(remaining);
     let result=if node.atom.predicate=="source_scoped_predication"&&matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){
      use super::scoped_predication::surface::ResultState as Surface;
      match super::scoped_predication::surface::search(s,&node.atom,&mut p.class_surface_pending,&local,c){
       Ok(Surface::Realized(v,work))=>{consumed=work.max(1);Ok(Some(v))},
       Ok(Surface::Exhausted(work))=>{consumed=work.max(1);lexical(s,&node,&local,c)},
       Ok(Surface::Unsupported)=>lexical(s,&node,&local,c),
       Ok(Surface::Pending(work))=>{spend(s,&mut remaining,work);store(s,&p)?;s.blocker=json!({"kind":"primitive-grant","minimumWork":64,"actualNativeWholeScopeSurfaceSearchRetained":true,"actualProofDiscourseWorkRetained":true});return Ok(());},
       Ok(Surface::Blocked(detail,work))=>{spend(s,&mut remaining,work);store(s,&p)?;s.blocker=json!({"kind":if detail.starts_with("E_CANCELLED"){"interrupted"}else{"primitive-grant"},"detail":detail,"actualNativeWholeScopeSurfaceSearchRetained":true,"actualProofDiscourseWorkRetained":true});return Ok(());},Err(e)=>Err(e)
      }
     }else if node.atom.predicate=="be"&&matches!(s.language.as_str(),"fr"|"de"){
      match class_surface::search(s,&node.atom,&mut p.class_surface_pending,&local,c){
       Ok(class_surface::SearchResult::Realized(v,work))=>{consumed=work.max(1);Ok(Some(v))},
       Ok(class_surface::SearchResult::Exhausted(work))=>{consumed=work.max(1);Ok(None)},
       Ok(class_surface::SearchResult::Unsupported)=>lexical(s,&node,&local,c),
       Ok(class_surface::SearchResult::Pending(work))=>{spend(s,&mut remaining,work);store(s,&p)?;s.blocker=json!({"kind":"primitive-grant","minimumWork":64,"actualNativeMorphologicalSearchRetained":true,"actualProofDiscourseWorkRetained":true});return Ok(());},
       Ok(class_surface::SearchResult::Blocked(detail,work))=>{spend(s,&mut remaining,work);store(s,&p)?;s.blocker=json!({"kind":if detail.starts_with("E_CANCELLED"){"interrupted"}else{"primitive-grant"},"detail":detail,"actualNativeMorphologicalSearchRetained":true,"actualProofDiscourseWorkRetained":true});return Ok(());},Err(e)=>Err(e)
      }
     }else{
      use surface_graph::FlatSurfaceSearch as R;
      match surface_graph::search_flat(s,&node.atom,false,&mut p.class_surface_pending,&local,c){
       Ok(R::Realized(v,w))=>{consumed=w.max(1);Ok(Some(v))},
       Ok(R::Exhausted(w))=>{consumed=w.max(1);Ok(None)},
       Ok(R::Incomplete(gap,w))=>{consumed=w.max(1);let mut v=semantic_description::describe(s,&node.atom,false,&local,c)?;v["actualNativeSurfaceContinuation"]=gap;v["actualSourceAttributedSurfaceNotGeneratedGrammar"]=json!(true);Ok(Some(v))},
       Ok(R::Unsupported)=>lexical(s,&node,&local,c),
       Ok(R::Pending(w))=>{spend(s,&mut remaining,w);store(s,&p)?;s.blocker=json!({"kind":"primitive-grant","actualNativeFlatSurfaceSearchRetained":true,"actualProofDiscourseWorkRetained":true});return Ok(());},
       Ok(R::Blocked(detail,w))=>{spend(s,&mut remaining,w);store(s,&p)?;s.blocker=detail;return Ok(());},Err(e)=>Err(e)
      }
     };
     match result{Ok(Some(v))=>{super::scoped_predication::surface::remember_canonical_surface(s,&v,&local)?;resident=resident.saturating_add(crate::cognition::workspace::serialized_extent(&v)?.saturating_mul(16)).saturating_add(key.len()as u64*16+256);if v["actualSourceAttributedSurfaceNotGeneratedGrammar"]==true{p.actual_grammar_gaps+=1;}else{p.actual_grammar_coverage+=1;}p.surfaces.insert(key,v);},Ok(None)=>{let description=semantic_description::describe(s,&node.atom,false,&local,c)?;resident=resident.saturating_add(crate::cognition::workspace::serialized_extent(&description)?.saturating_mul(16)).saturating_add(key.len()as u64*16+256);p.surfaces.insert(key,description);p.actual_grammar_gaps+=1;},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{store(s,&p)?;s.blocker=json!({"kind":if e.starts_with("E_CANCELLED"){"interrupted"}else{"primitive-grant"},"detail":e,"actualProofDiscourseWorkRetained":true});return Ok(());},Err(e)=>return Err(e)}
    }
    p.class_surface_pending=Value::Null;p.render_index+=1;spend(s,&mut remaining,consumed);
   }

   "realize-unresolved"=>{
    if p.unresolved_index>=p.unresolved_order.len(){p.stage="assemble".into();continue;}
    if remaining<64{store(s,&p)?;s.blocker=json!({"kind":"primitive-grant","minimumWork":64,"actualUnresolvedMeaningSurfaceSearchRetained":true});return Ok(());}
    let q=p.unresolved_order[p.unresolved_index].clone();let key=q.key();let mut local=grant.clone();local["work"]=json!(remaining);let mut consumed=64;
    let result=if q.predicate=="source_scoped_predication"{
     use super::scoped_predication::surface::ResultState as Surface;
     match super::scoped_predication::surface::query_search(s,&q,&mut p.unresolved_surface_pending,&local,c){
      Ok(Surface::Realized(v,w))=>{consumed=w.max(1);Ok(Some(v))},
      Ok(Surface::Exhausted(w))=>{consumed=w.max(1);Ok(None)},Ok(Surface::Unsupported)=>Ok(None),
      Ok(Surface::Pending(w))=>{spend(s,&mut remaining,w);store(s,&p)?;s.blocker=json!({"kind":"primitive-grant","actualUnresolvedMeaningSurfaceSearchRetained":true});return Ok(());},
      Ok(Surface::Blocked(detail,w))=>{spend(s,&mut remaining,w);store(s,&p)?;s.blocker=json!({"kind":if detail.starts_with("E_CANCELLED"){"interrupted"}else{"primitive-grant"},"detail":detail,"actualUnresolvedMeaningSurfaceSearchRetained":true});return Ok(());},Err(e)=>Err(e)}
    }else{
     use surface_graph::FlatSurfaceSearch as R;
     match surface_graph::search_flat(s,&q,s.language=="en"||q.validate(true).is_err(),&mut p.unresolved_surface_pending,&local,c){
      Ok(R::Realized(v,w))=>{consumed=w.max(1);Ok(Some(v))},
      Ok(R::Exhausted(w))=>{consumed=w.max(1);Ok(None)},
      Ok(R::Incomplete(gap,w))=>{consumed=w.max(1);let mut v=semantic_description::describe(s,&q,true,&local,c)?;v["actualNativeSurfaceContinuation"]=gap;v["actualSourceAttributedSurfaceNotGeneratedGrammar"]=json!(true);Ok(Some(v))},
      Ok(R::Unsupported)=>Ok(None),
      Ok(R::Pending(w))=>{spend(s,&mut remaining,w);store(s,&p)?;s.blocker=json!({"kind":"primitive-grant","actualUnresolvedMeaningSurfaceSearchRetained":true});return Ok(());},
      Ok(R::Blocked(detail,w))=>{spend(s,&mut remaining,w);store(s,&p)?;s.blocker=detail;return Ok(());},Err(e)=>Err(e)
     }
    };
    let surface=match result{Ok(Some(v))=>{super::scoped_predication::surface::remember_canonical_surface(s,&v,&local)?;v},Ok(None)=>semantic_description::describe(s,&q,true,&local,c)?,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{store(s,&p)?;s.blocker=json!({"kind":if e.starts_with("E_CANCELLED"){"interrupted"}else{"primitive-grant"},"detail":e,"actualUnresolvedMeaningSurfaceSearchRetained":true});return Ok(());},Err(e)=>return Err(e)};
    if surface["actualSourceAttributedSurfaceNotGeneratedGrammar"]==true{p.actual_grammar_gaps+=1;}else{p.actual_grammar_coverage+=1;}
    resident=resident.saturating_add(crate::cognition::workspace::serialized_extent(&surface)?.saturating_mul(16));p.unresolved_surfaces.insert(key,surface);p.unresolved_index+=1;p.unresolved_surface_pending=Value::Null;spend(s,&mut remaining,consumed);
   }
   "assemble"=>{
    if p.group_index<p.groups.len(){let g=p.groups[p.group_index].clone();if p.answer_index>=g.claims.len(){
     if !g.unresolved.is_empty()&&!p.paragraphs.iter().any(|r|r.group==g.identity&&r.segment=="unresolved-scope"){let mut local=grant.clone();local["work"]=json!(remaining);let paragraph=unresolved_paragraph(s,&p,&g,&local,c)?;resident=resident.saturating_add(crate::cognition::workspace::serialized_extent(&paragraph)?.saturating_mul(16));p.paragraphs.push(paragraph);spend(s,&mut remaining,64);}
     p.group_index+=1;p.answer_index=0;continue;}let mut local=grant.clone();local["work"]=json!(remaining);let (paragraph,used)=match answer_paragraph(s,&p,&g,p.answer_index,&local,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{store(s,&p)?;s.blocker=json!({"kind":if e.starts_with("E_CANCELLED"){"interrupted"}else{"primitive-grant"},"detail":e,"actualProofDiscourseWorkRetained":true});return Ok(());},Err(e)=>return Err(e)};resident=resident.saturating_add(crate::cognition::workspace::serialized_extent(&paragraph)?.saturating_mul(16));let composition_work=paragraph.actual_surface_program["actualNativeDiscourseCompositionWork"].as_u64().unwrap_or(0);p.paragraphs.push(paragraph);p.answer_index+=used;spend(s,&mut remaining,composition_work.saturating_add(64u64.saturating_mul(used as u64)));continue;}
    p.group_trace=if p.explanation{p.nodes.iter().filter(|(_,n)|n.actual_rule.is_some()).map(|(&i,_)|i).collect()}else{vec![]};p.step_index=0;p.stage="explain".into();
   }
   "explain"=>{if p.step_index>=p.group_trace.len(){p.stage="complete".into();continue;}let slot=p.group_trace[p.step_index];let groups=p.dependent_groups.get(&slot).ok_or("E_STATE: source answer dependency missing")?.iter().cloned().collect::<Vec<_>>();let Some(group)=p.groups.iter().find(|g|groups.contains(&g.identity))else{return Err("E_STATE: proof step lacks original accepted answer dependency".into());};let mut local=grant.clone();local["work"]=json!(remaining);let mut paragraph=match step_paragraph(s,&p,group,slot,&local,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{store(s,&p)?;s.blocker=json!({"kind":if e.starts_with("E_CANCELLED"){"interrupted"}else{"primitive-grant"},"detail":e,"actualProofDiscourseWorkRetained":true});return Ok(());},Err(e)=>return Err(e)};paragraph.group="shared-proof".into();paragraph.actual_surface_program["actualDependentAnswerExpressions"]=json!(groups);resident=resident.saturating_add(crate::cognition::workspace::serialized_extent(&paragraph)?.saturating_mul(16));let composition_work=paragraph.actual_surface_program["actualNativeDiscourseCompositionWork"].as_u64().unwrap_or(0);p.paragraphs.push(paragraph);p.actual_explanation_steps+=1;p.step_index+=1;spend(s,&mut remaining,64u64.saturating_add(composition_work));}
   "complete"=>{
    let scoped=p.query_outcome.is_object();let mut blocks=if scoped{scope_blocks(s,&p)}else{let mut blocks=Vec::new();for g in &p.groups{let rows=p.paragraphs.iter().filter(|x|x.group==g.identity&&x.segment=="direct-answer").map(|x|x.text.as_str()).collect::<Vec<_>>();if !rows.is_empty(){blocks.push(rows.join(" "));}}blocks};
    let explanation=p.paragraphs.iter().filter(|x|x.segment=="logical-proof-step").map(|x|x.text.as_str()).collect::<Vec<_>>();if !explanation.is_empty(){blocks.push(format!("{}\n{}",intro(&s.language,"proof"),explanation.join("\n")));}else if p.explanation&&!p.nodes.is_empty()&&p.query_outcome["actualVerifiedCount"].is_null(){blocks.push(intro(&s.language,"direct").to_owned());}
    if (!scoped&&p.actual_grammar_coverage==0&&!p.surfaces.values().any(|v|v["actualSourceAttributedSurfaceNotGeneratedGrammar"]==true))||blocks.is_empty(){s.answers["actualProofDiscourseGenerationGap"]=json!({"actualOriginalGraphQuery":p.query_expression,"actualOriginalAnswerGroups":p.groups.len(),"actualSelectedProofNodes":p.nodes.len(),"actualNoQualifiedNativeSurface":true});clear(s);s.phase="formulate".into();s.blocker=Value::Null;return Ok(());}
    let reported=p.nodes.values().any(|n|n.sources.iter().any(|r|!registered_utterance(r)));let mut text=blocks.join("\n\n");if reported{text=format!("{} {}",intro(&s.language,"reported"),text);}
    let speech=surface_graph::mixed_speech_presentation(s,&text,p.surfaces.values().chain(p.unresolved_surfaces.values()));let delivery=super::super::meaning_context::current_voice_delivery(s)?;let receipt=json!({"program":p,"actualAllOriginalAnswerGroupsPreserved":true,"actualOriginalSemanticGraphQuery":p.query_expression,"actualSelectedDerivationDAGRetained":p.explanation,"actualAlternativeQualifiedProofIdentitiesRetained":true,"actualAllNativeSurfacesQualified":p.actual_grammar_gaps==0,"actualOriginalFourValuedScopeOutcome":p.query_outcome,"actualNoJointBindingInventedFromPartialScopes":true,"actualVoiceDeliveryContext":delivery,"speechPresentation":speech,"priorDeliveryAssumed":false,"newWorldFactsAsserted":false,"causalIdentificationEstablished":false,"externalEffectsAuthorized":false});
    if p.query_outcome["actualContextualContinuation"]==true{let time=evaluation_time(s,&p)?;clear(s);return super::discourse_proposition_context::complete_contextual_proof_part(s,text,receipt,time);}s.answers["actualNativeDiscourseSpeechPresentation"]=speech;s.answers["actualResumableProofDiscourseProgram"]=receipt;
    s.responses.push(json!({"text":text,"basis":"native source-grounded typed proof discourse"}));clear(s);s.phase="done".into();s.blocker=Value::Null;return Ok(());}
   _=>return Err("E_STATE: unknown proof discourse program phase".into()),
  }
 }
}
