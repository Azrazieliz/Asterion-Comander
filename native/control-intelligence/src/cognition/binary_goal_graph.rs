//! Resource-sized static program relationship and transitive possible-effect
//! evidence. Actual transfer instructions, local dataflow and source pins
//! remain separate from any unobserved runtime behavior or intent.
use super::{Graph,GraphBudget,graph,tokens};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
fn stopped(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native static source objective graph".into())}else{Ok(())}}
fn stop_budget(work:&mut u64,n:u64)->bool{if *work<n{return false;}*work-=n;true}
pub(in crate::cognition) fn actual_effects(source:&Value)->Vec<&'static str>{
 let mut effects=vec![];
 for(k,effect)in [("observedScalarReads","observed-local-scalar-read"),("observedScalarWrites","observed-local-scalar-write"),("observedBackwardBranches","observed-local-backward-control-transfer"),("actualLocalFrameEventWitnesses","observed-local-frame-dataflow")]{
  if source[k].as_u64().unwrap_or(0)>0{effects.push(effect);}
 }
 if source["actualWholeFunctionAbstractFixedPointState"]=="source-fixed-point-complete"{effects.push("native-source-register-role-fixed-point");}
 effects
}
fn transfer<'a>(g:&'a Graph,a:&str,b:&str,r:&str)->Option<&'a Vec<Value>>{g.witnesses.get(&(a.into(),b.into(),r.into())).filter(|v|!v.is_empty())}
fn reconstruct(g:&Graph,parents:&BTreeMap<String,(String,String)>,from:&str,to:&str,work:&mut u64,byte_limit:u64)->Option<Vec<Value>>{
 let mut reversed=vec![];let mut at=to;let mut bytes=0u64;
 while at!=from{if !stop_budget(work,1){return None;}let (prev,rel)=parents.get(at)?;let witnesses=transfer(g,prev,at,rel)?;
 let a=g.nodes.get(prev)?;let b=g.nodes.get(at)?;let extent=witnesses.iter().try_fold(0u64,|sum,row|Some(sum.saturating_add(super::super::engineering::resident_bytes(row).ok()?)))?.saturating_add(super::super::engineering::resident_bytes(&a.source).ok()?).saturating_add(super::super::engineering::resident_bytes(&b.source).ok()?).saturating_add((a.id.len()+a.label.len()+b.id.len()+b.label.len()+128)as u64).saturating_mul(2);bytes=bytes.saturating_add(extent);if bytes>byte_limit{return None;}reversed.push(json!({"actualOriginalFrom":{"entityId":a.id,"label":a.label,"sourceEvidence":a.source},"actualOriginalTo":{"entityId":b.id,"label":b.label,"sourceEvidence":b.source},"actualSourceRelation":rel,"actualOriginalTransferWitnesses":witnesses,"runtimeInvocationNotEstablished":true}));
 at=prev;
 }
 reversed.reverse();Some(reversed)
}
pub(in crate::cognition) fn evidence_with_grant(report:&Value,root:&str,objective:&str,grant:&Value,current_semantic:bool,c:&AtomicBool)->R<Value>{
 stopped(c)?;if objective.trim().is_empty(){return Ok(Value::Null);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["work"].as_u64().unwrap_or(50000);
 let mut g=Graph{resource:Some(GraphBudget{remaining_work:work/3,remaining_bytes:memory/3,..GraphBudget::default()}),..Graph::default()};
 g.node("artifact".into(),report["format"].as_str().unwrap_or("artifact").into(),"original-artifact",json!({"artifactSha256":root}),"");graph(&mut g,report,"artifact",root,0);
 let source_budget=g.resource.as_ref().unwrap();
 let mut remaining=work.saturating_sub(work/3-source_budget.remaining_work);
 let mut presentation=memory/3;let wanted=tokens(objective);let mut matched=BTreeMap::<String,(usize,Vec<String>,Value)>::new();
 let mut matcher=if current_semantic{super::super::source_native_goal_role_relevance::Matcher::acquire(objective,memory/3,remaining/4,c)?}else{None};
 for node in g.nodes.values(){stopped(c)?;if !stop_budget(&mut remaining,1){break;}
  let terms=node.terms.intersection(&wanted).cloned().collect::<Vec<_>>();
  let role=if terms.is_empty()&&matches!(node.kind,"function"|"declared-method"|"linked-name"){if let Some(m)=&mut matcher{m.field(&node.label,"",c)?}else{None}}else{None};
  if terms.is_empty()&&role.is_none(){continue;}let score=if terms.is_empty(){role.as_ref().and_then(|r|r["actualMatchedOriginalGoalRoleCount"].as_u64()).unwrap_or(1)as usize*16}else{terms.len()*32};
  matched.insert(node.id.clone(),(score,terms,role.unwrap_or_default()));
 }
 if let Some(m)=&matcher{remaining=remaining.saturating_sub(m.used());}
 let mut ranked=matched.into_iter().collect::<Vec<_>>();ranked.sort_by(|a,b|b.1.0.cmp(&a.1.0).then(a.0.cmp(&b.0)));
 let mut selected=BTreeSet::<String>::from(["artifact".into()]);let mut candidates=Vec::new();let mut anchors=Vec::new();let mut deferred=0usize;
 for(id,(score,terms,role))in ranked{let Some(node)=g.nodes.get(&id)else{continue;};let item=json!({"name":node.label,"kind":node.kind,"sourceEvidence":node.source,"matchedOriginalObjectiveTerms":terms,"actualOriginalGoalRoleConceptWitness":role,"ordinalRelevance":score,"actualPurposeIndependentlyEstablished":false});let bytes=super::super::engineering::resident_bytes(&item)?.saturating_mul(2);
  if bytes>presentation{deferred+=1;continue;}presentation-=bytes;selected.insert(id.clone());candidates.push(item);
  if matches!(node.kind,"function"|"declared-method"){anchors.push(id);}
 }
 let anchor_set=anchors.iter().cloned().collect::<BTreeSet<_>>();let mut paths=Vec::new();let mut effects=Vec::new();let mut expanded=0u64;let mut deferred_search=false;
 for anchor in &anchors{
  stopped(c)?;let mut queue=VecDeque::from([anchor.clone()]);let mut seen=BTreeSet::from([anchor.clone()]);let mut parents=BTreeMap::<String,(String,String)>::new();let mut seen_effects=BTreeSet::new();let mut traversal_bytes=0u64;
  while let Some(id)=queue.pop_front(){stopped(c)?;if !stop_budget(&mut remaining,1){deferred_search=true;break;}expanded+=1;let Some(node)=g.nodes.get(&id)else{continue;};
   for effect in actual_effects(&node.source){if !seen_effects.insert(effect){continue;}let Some(path)=reconstruct(&g,&parents,anchor,&id,&mut remaining,presentation)else{deferred_search=true;continue;};let value=json!({"originalFunctionOrMethod":anchor,"actualReachableOriginalEffect":effect,"actualOriginalEffectSourceRole":id,"actualOriginalEffectEvidence":node.source,"actualDirectedSourcePath":path,"effectLocalToAnchor":anchor==&id,"actualRuntimeEffectEstablished":false,"actualProgramExecutionEstablished":false});
    let bytes=super::super::engineering::resident_bytes(&value)?.saturating_mul(2);if bytes<=presentation{presentation-=bytes;selected.insert(id.clone());for step in &path{if let Some(a)=step["actualOriginalFrom"]["entityId"].as_str(){selected.insert(a.into());}if let Some(b)=step["actualOriginalTo"]["entityId"].as_str(){selected.insert(b.into());}}effects.push(value);}else{deferred_search=true;}
   }
   if id!=*anchor&&anchor_set.contains(&id){if let Some(path)=reconstruct(&g,&parents,anchor,&id,&mut remaining,presentation){let value=json!({"interpretation":"static-source-call-or-invoke-reachability","sourceFrom":anchor,"sourceTo":id,"actualDirectedSteps":path,"dynamicInvocationEstablished":false,"actualProgramExecutionEstablished":false});let bytes=super::super::engineering::resident_bytes(&value)?.saturating_mul(2);if bytes<=presentation{presentation-=bytes;for step in &path{if let Some(a)=step["actualOriginalFrom"]["entityId"].as_str(){selected.insert(a.into());}if let Some(b)=step["actualOriginalTo"]["entityId"].as_str(){selected.insert(b.into());}}paths.push(value);}else{deferred_search=true;}}}
   for(next,relation)in g.edges.get(&id).into_iter().flatten(){if !stop_budget(&mut remaining,1){deferred_search=true;break;}if !matches!(relation.as_str(),"observed-direct-call-target"|"observed-static-invoke-reference")||transfer(&g,&id,next,relation).is_none()||!seen.insert(next.clone()){continue;}
    let cost=(next.len()+id.len()+relation.len()+96)as u64;if traversal_bytes.saturating_add(cost)>memory/12{deferred_search=true;continue;}traversal_bytes+=cost;parents.insert(next.clone(),(id.clone(),relation.clone()));queue.push_back(next.clone());
   }
  }
  if remaining==0{deferred_search=true;break;}
 }
 use super::super::semantic::{Atom,meaning_graph::{MeaningGraph,SourcePin,Modality,ContextScope,ScopeMode,Qualification}};
 let mut meaning=MeaningGraph::default();let mut pins=BTreeMap::<String,String>::new();let mut expressions=Vec::new();
 let scope=ContextScope{mode:ScopeMode::SourceAttributed,identity:format!("binary-source:{}",asterion_store::persistence::hash(format!("{root}:{objective}").as_bytes())),original_source:Some(format!("artifact-sha256:{root}")),project_identity:None,language:None,time:None,binding_scope:None};
 let mut pin=|g:&mut MeaningGraph,sha:&str|->R<String>{if let Some(id)=pins.get(sha){return Ok(id.clone());}let id=g.add_source(SourcePin{root:format!("artifact-sha256:{sha}"),modality:Modality::StructuredWork,sha256:Some(sha.into()),sha256_kind:Some("exact-original-artifact-bytes".into()),scope_digest:Some(root.into()),original_byte_span:None,original_time_interval_us:None,model_revision:None,receipt_digest:None})?;pins.insert(sha.into(),id.clone());Ok(id)};
 let root_pin=pin(&mut meaning,root)?;let mut admitted=BTreeSet::new();let mut graph_bytes=0u64;
 for id in &selected{let Some(node)=g.nodes.get(id)else{continue;};let bytes=(node.id.len()+node.label.len()+node.kind.len()+1024)as u64;if graph_bytes.saturating_add(bytes)>memory/6{deferred_search=true;continue;}
  let sha=node.source["artifactSha256"].as_str().filter(|v|v.len()==64).unwrap_or(root);let p=pin(&mut meaning,sha)?;
  let atom=Atom{predicate:"binary-source:original-role".into(),arguments:vec![json!(node.id),json!(node.kind),json!(node.label)],negative:false};if let Ok(expr)=meaning.add_atom(&scope,&atom,&p,Qualification::SourceAttributed){expressions.push(expr);graph_bytes+=bytes;admitted.insert(id.clone());}else{deferred_search=true;}
 }
 for id in &admitted{for(next,rel)in g.edges.get(id).into_iter().flatten(){if !admitted.contains(next)||rel.starts_with("inverse-of-"){continue;}let bytes=(id.len()+next.len()+rel.len()+768)as u64;if graph_bytes.saturating_add(bytes)>memory/6{deferred_search=true;continue;}
  let sha=g.nodes[id].source["artifactSha256"].as_str().filter(|v|v.len()==64).unwrap_or(root);let p=pin(&mut meaning,sha)?;let a=Atom{predicate:format!("binary-source:{rel}"),arguments:vec![json!(id),json!(next)],negative:false};if let Ok(expr)=meaning.add_atom(&scope,&a,&p,Qualification::SourceAttributed){expressions.push(expr);graph_bytes+=bytes;}else{deferred_search=true;}
 }}
 if !expressions.is_empty(){let _=meaning.add_conjunction(&scope,expressions.clone(),Qualification::SourceAttributed,&root_pin)?;}meaning.validate()?;
 let covered=candidates.iter().flat_map(|v|v["matchedOriginalObjectiveTerms"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect::<BTreeSet<_>>();
 let u=json!({"actualSourceQualifiedMeaningGraph":meaning,"actualOriginalSourceRoleExpressions":expressions,"actualDirectedStaticSourcePathProofs":paths,"actualStaticReachableEffectProofs":effects,"actualSourceGraphSearchExpansion":expanded,"sourceGraphProjectionBounded":deferred_search||deferred>0||source_budget.deferred_nodes>0||source_budget.deferred_edges>0||source_budget.deferred_witnesses>0,"sourceCoverageComplete":false,"actualProgramExecutionEstablished":false,"worldTruthEstablished":false,"externalEffectsAuthorized":false});
 Ok(json!({"schema":"asterion.control.static-artifact-goal-evidence/1","originalObjective":objective,"originalArtifactSha256":root,"observedGraphNodes":g.nodes.len(),"rankedCandidates":candidates,"sharedSourceQualifiedBinaryMeaning":u,"unrepresentedObjectiveTerms":wanted.difference(&covered).collect::<Vec<_>>(),"actualResourceGrant":{"memoryBytes":memory,"work":work},"actualCurrentOriginalGoalSemanticAcquisition":current_semantic,"actualSourceObjectiveWorkConsumed":work.saturating_sub(remaining),"actualResourceDeferredOriginalGraphNodes":source_budget.deferred_nodes,"actualResourceDeferredOriginalGraphEdges":source_budget.deferred_edges,"actualResourceDeferredOriginalTransferWitnesses":source_budget.deferred_witnesses,"actualOriginalSemanticsEstablished":false,"objectiveComplete":false,"externalEffectsAuthorized":false}))
}
