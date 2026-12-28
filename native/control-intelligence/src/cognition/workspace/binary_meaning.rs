//! The exact reviewed artifact receipt is a source-attributed meaning graph,
//! not a new factual or action authority. The host privately authenticates
//! the native report produced while original owner-selected bytes are live;
//! native admission independently checks report/source identity and replays
//! the static graph projection from that report's actual source ordinates.
use super::*;
use semantic::meaning_graph::{Admission,ContextScope,Expression,MeaningGraph,Modality,Qualification,ScopeMode,SourcePin};
fn pin(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
const SCHEMA:&str="asterion.control.reviewed-static-artifact-source/1";
#[path="binary_source_projection_cache.rs"]mod binary_source_projection_cache;
pub(super) fn revoke_cached_roots(removed:&BTreeSet<String>){binary_source_projection_cache::revoke(removed);}
pub(super) fn validate_source(v:&Value,root:&str,revision:&str)->Result<(),String>{
 let invalid=||"E_EVIDENCE: exact reviewed native static original artifact receipt differs".to_owned();
 let sha=v["actualOriginalArtifactSha256"].as_str().filter(|v|pin(v)).ok_or_else(invalid)?;let bytes=v["actualOriginalArtifactBytes"].as_u64().filter(|v|*v>0&&*v<=32<<20).ok_or_else(invalid)?;
 let r=&v["actualNativeStaticAnalysis"];
 if v["schema"]!=SCHEMA||v["sourceRoot"]!=root||!root.strip_prefix("reviewed-project:").is_some_and(pin)||v["projectSourceRevision"]!=revision||!pin(revision)||v["hostSelectedOriginalSourceRevalidated"]!=true||v["originalArtifactExecuted"]!=false||v["rawOriginalArtifactRetained"]!=false||v["externalEffectsAuthorized"]!=false||r["schema"]!="asterion.control.static-artifact-analysis/1"||r["originalSha256"]!=sha||r["originalBytes"]!=bytes||r["observedFromOriginalBytes"]!=true||r["executed"]!=false||r["externalEffectsAuthorized"]!=false||!r["analysis"].is_object(){return Err(invalid());}
 let body=binary_source_projection_cache::digest(v)?;if binary_source_projection_cache::verified(root,revision,&body){return Ok(());}
 if let Some(objective)=r["goalEvidence"]["originalObjective"].as_str(){
  if objective.len()>16384{return Err(invalid());}
  let expected=if r["goalEvidence"]["actualResourceGrant"].is_object(){
   let grant=crate::cognition::binary_objective::static_goal_grant();if r["goalEvidence"]["actualResourceGrant"]!=grant||r["goalEvidence"]["actualCurrentOriginalGoalSemanticAcquisition"]!=false{return Err(invalid());}
   crate::cognition::binary_objective::evidence_with_grant(&r["analysis"],sha,objective,&grant,false,&AtomicBool::new(false))?
  }else{crate::cognition::binary_objective::evidence(&r["analysis"],sha,objective)};
  if r["goalEvidence"]!=expected{return Err(invalid());}
 }
 binary_source_projection_cache::remember_verified(root,revision,&body);Ok(())
}
fn nested_shas(report:&Value,root:&str,out:&mut BTreeSet<String>,_depth:usize){let mut pending=vec![(report,root)];while let Some((r,sha))=pending.pop(){out.insert(sha.into());for row in r["boundedNestedAnalysis"].as_array().into_iter().flatten(){if let Some(next)=row["originalEntrySha256"].as_str().filter(|v|pin(v)){pending.push((&row["analysis"],next));}}}}
#[derive(Clone)]pub(super) struct Projection{pub root:String,pub artifact_sha:String,pub revision:String,pub source_digest:String,pub graph:MeaningGraph,pub original_goal:Value}
/// Build source relations for the current actual objective, not the earlier
/// analysis's lexical ranking. The source bytes are not re-executed or
/// re-fetched, and the complete original artifact receipt remains pinned.
pub(super) fn project(s:&Interaction,grant:Option<&Value>)->Result<Vec<Projection>,String>{
 let mut rows=Vec::new();let mut retained=0u64;let mut deferred=0usize;let host_memory=grant.and_then(|v|v["memoryBytes"].as_u64()).unwrap_or(s.meaning_memory_grant.max(1));let host_work=grant.and_then(|v|v["work"].as_u64()).unwrap_or(host_memory/512);let mut remaining_work=host_work;for (root,revision,source_digest,v) in s.evidence.reviewed_static_artifacts()?{
  let original_sha=v["actualOriginalArtifactSha256"].as_str().ok_or("E_EVIDENCE: exact original artifact pin")?;
  let r=&v["actualNativeStaticAnalysis"];
  // Expand retrieval only with the actual independently admitted query
  // roles and unique source-qualified grammatical reference constraints.
  // These are retrieval terms, not new user instructions or world claims.
  let mut retrieval=s.text.clone();if s.meaning["act"]=="query"{if let Ok(queries)=atoms(&s.meaning){for q in &queries{retrieval.push(' ');retrieval.push_str(&q.predicate);for (slot,term)in q.arguments.iter().enumerate(){if let Some(label)=term.as_str(){retrieval.push(' ');retrieval.push_str(label);}if let Some(reference)=reference_constraint(s,q,slot)?{if reference["exactCurrentSourceRoot"]==root{if let Some(label)=reference["exactOriginalSourceLabel"].as_str(){retrieval.push(' ');retrieval.push_str(label);}}}}}}}
  if retrieval.len()>16384{retrieval=s.text.clone();}if remaining_work==0{deferred+=1;continue;}let current_grant=json!({"work":remaining_work,"memoryBytes":host_memory});let key=binary_source_projection_cache::Key{root:root.clone(),source:source_digest.clone(),objective:asterion_store::persistence::hash(s.text.as_bytes()),retrieval:asterion_store::persistence::hash(retrieval.as_bytes()),language:s.language.clone(),memory:host_memory,work:remaining_work,build:env!("CONTROL_BUILD_INPUTS_SHA256")};if let Some(cached)=binary_source_projection_cache::get(&key){let bytes=super::super::engineering::resident_bytes(&cached.original_goal)?.saturating_mul(2);if retained.saturating_add(bytes)>host_memory/4{deferred+=1;continue;}retained+=bytes;remaining_work=remaining_work.saturating_sub(bytes/65536+1);rows.push(cached);continue;}let mut goal=crate::cognition::binary_objective::evidence_with_grant(&r["analysis"],original_sha,&retrieval,&current_grant,retrieval==s.text,&AtomicBool::new(false))?;remaining_work=remaining_work.saturating_sub(goal["actualSourceObjectiveWorkConsumed"].as_u64().unwrap_or(remaining_work));goal["actualExactOriginalOwnerUtteranceSha256"]=json!(asterion_store::persistence::hash(s.text.as_bytes()));goal["actualRetrievedThroughAcceptedRoleExpansion"]=json!(retrieval!=s.text);
  let u=&goal["sharedSourceQualifiedBinaryMeaning"];if u["actualProgramExecutionEstablished"]!=false||u["worldTruthEstablished"]!=false||u["externalEffectsAuthorized"]!=false{continue;}
  let graph:MeaningGraph=decode(&u["actualSourceQualifiedMeaningGraph"],"actual native reviewed artifact meaning graph")?;graph.validate()?;
  let mut shas=BTreeSet::new();nested_shas(&r["analysis"],original_sha,&mut shas,0);
  if !graph.sources.values().all(|p|p.modality==Modality::StructuredWork&&p.sha256.as_ref().is_some_and(|sha|shas.contains(sha)&&p.root==format!("artifact-sha256:{sha}"))&&p.scope_digest.as_deref()==Some(original_sha))||graph.expressions.values().any(|r|r.scope.mode!=ScopeMode::SourceAttributed||r.qualification!=Qualification::SourceAttributed||!r.proof_references.is_empty()){continue;}
  let projection=Projection{root,artifact_sha:original_sha.into(),revision,source_digest,graph,original_goal:goal};let bytes=super::super::engineering::resident_bytes(&projection.original_goal)?.saturating_mul(2);if retained.saturating_add(bytes)>host_memory/4{deferred+=1;continue;}retained+=bytes;binary_source_projection_cache::remember(key,&projection);rows.push(projection);
 }
 if deferred>0{for row in &mut rows{row.original_goal["actualAdditionalReviewedArtifactRootsDeferred"]=json!(deferred);}}Ok(rows)
}
/// Actual selected source graph expression IDs, scoped to the current
/// authenticated project receipt and original/nested artifact byte pin.
/// Source relations are never added to ReasonState's ordinary world facts.
pub(super) fn ingest(s:&Interaction,g:&mut MeaningGraph,request_roots:&[String],position:u64)->Result<Vec<Value>,String>{
 let mut records=Vec::new();for p in project(s,None)?{
  let source_scope=digest("control.meaning.current-reviewed-artifact-scope",&json!([p.root,p.revision,p.artifact_sha,p.source_digest]))?;
  let scope=ContextScope{mode:ScopeMode::SourceAttributed,identity:source_scope.clone(),original_source:Some(p.root.clone()),project_identity:super::meaning_context::project_identity(s),language:Some(s.language.clone()),time:s.time,binding_scope:Some(source_scope.clone())};
  let mut projected=BTreeMap::<String,String>::new();let mut pins=BTreeMap::<String,String>::new();let mut count=0usize;
  let original_pin=g.add_source(SourcePin{root:p.root.clone(),modality:Modality::StructuredWork,sha256:Some(p.artifact_sha.clone()),sha256_kind:Some("exact-original-artifact-bytes".into()),scope_digest:Some(source_scope.clone()),original_byte_span:None,original_time_interval_us:None,model_revision:None,receipt_digest:Some(p.source_digest.clone())})?;pins.insert(p.artifact_sha.clone(),original_pin.clone());
  let u=&p.original_goal["sharedSourceQualifiedBinaryMeaning"];let ids=u["actualOriginalSourceRoleExpressions"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>();
  let mut roles=BTreeMap::<String,&str>::new();let mut edges=Vec::new();for id in &ids{if let Some(row)=p.graph.expressions.get(*id){if let Expression::Atom{atom,..}=&row.expression{if atom.predicate=="binary-source:original-role"{if let Some(name)=atom.arguments.first().and_then(Value::as_str){roles.insert(name.into(),*id);}}else{edges.push((*id,atom));}}}}
  let mut chosen=Vec::new();let mut seen=BTreeSet::<&str>::new();let limit=48usize.min(64usize.saturating_sub(g.alternatives.len()));
  for (id,atom) in edges{let mut needed=atom.arguments.iter().filter_map(Value::as_str).filter_map(|v|roles.get(v).copied()).collect::<Vec<_>>();needed.push(id);if needed.iter().filter(|v|!seen.contains(**v)).count()+chosen.len()>limit{continue;}for id in needed{if seen.insert(id){chosen.push(id);}}}
  for id in &ids{if chosen.len()>=limit{break;}if seen.insert(*id){chosen.push(*id);}}
  for id in &chosen{let Some(node)=p.graph.expressions.get(*id)else{continue;};let Expression::Atom{atom,..}=&node.expression else{continue;};if !atom.predicate.starts_with("binary-source:")||atom.negative||atom.validate(true).is_err(){continue;}
   let mut row_pins=BTreeSet::new();for source_id in &node.source_pins{let Some(source)=p.graph.sources.get(source_id)else{continue;};let Some(sha)=source.sha256.as_ref()else{continue;};let key=if let Some(key)=pins.get(sha){key.clone()}else{let key=g.add_source(SourcePin{root:p.root.clone(),modality:Modality::StructuredWork,sha256:Some(sha.clone()),sha256_kind:Some("exact-original-artifact-bytes".into()),scope_digest:Some(source_scope.clone()),original_byte_span:None,original_time_interval_us:None,model_revision:None,receipt_digest:Some(p.source_digest.clone())})?;pins.insert(sha.clone(),key.clone());key};row_pins.insert(key);}
   let Some(first)=row_pins.iter().next().cloned()else{continue;};let expression=g.add_atom(&scope,atom,&first,Qualification::SourceAttributed)?;g.require_source_dependencies(&expression,&row_pins)?;projected.insert((*id).into(),expression.clone());
   g.admit_alternative(expression.clone(),first,digest("control.meaning.original-static-artifact-expression",&json!([id,node]))?,Admission::IndependentlyAdmitted,position,None)?;count+=1;
   if count>=48{break;}
  }
  if projected.is_empty(){continue;}
  // A directed static path survives only when each exact original transfer
  // step also survives in this bounded source graph. The typed relation is
  // an attributed source consequence, never runtime execution evidence.
  for path in u["actualDirectedStaticSourcePathProofs"].as_array().into_iter().flatten().take(6){if g.alternatives.len()>=64||path["actualProgramExecutionEstablished"]!=false||path["dynamicInvocationEstablished"]!=false{continue;}let(Some(from),Some(to))=(path["sourceFrom"].as_str(),path["sourceTo"].as_str())else{continue;};let Some(steps)=path["actualDirectedSteps"].as_array().filter(|r|!r.is_empty()&&r.len()<=12)else{continue;};let mut at=from;let mut proof_nodes=Vec::new();let mut proof_pins=BTreeSet::from([original_pin.clone()]);
   for step in steps{if step["actualOriginalFrom"]["entityId"]!=at||step["actualOriginalTransferWitnesses"].as_array().is_none_or(Vec::is_empty){break;}let(Some(next),Some(relation))=(step["actualOriginalTo"]["entityId"].as_str(),step["actualSourceRelation"].as_str())else{break;};if !matches!(relation,"observed-direct-call-target"|"observed-static-invoke-reference"){break;}let atom=Atom{predicate:format!("binary-source:{relation}"),arguments:vec![json!(at),json!(next)],negative:false};let Some((id,node))=g.expressions.iter().find(|(_,n)|n.scope==scope&&n.qualification==Qualification::SourceAttributed&&matches!(&n.expression,Expression::Atom{atom:a,..}if *a==atom))else{break;};proof_nodes.push(id.clone());proof_pins.extend(node.source_pins.iter().cloned());at=next;}
   if at!=to||proof_nodes.len()!=steps.len()||g.context_links.len().saturating_add(proof_nodes.len())>256{continue;}let atom=Atom{predicate:"binary-source:static-source-reachability".into(),arguments:vec![json!(from),json!(to)],negative:false};let id=g.add_atom(&scope,&atom,&original_pin,Qualification::SourceAttributed)?;g.require_source_dependencies(&id,&proof_pins)?;for premise in proof_nodes{g.link(&id,&premise,semantic::meaning_graph::ContextLinkKind::SourceDependency,proof_pins.clone())?;}
   let d=digest("control.meaning.exact-static-source-path",path)?;g.admit_alternative(id.clone(),original_pin.clone(),d.clone(),Admission::IndependentlyAdmitted,position,None)?;projected.insert(d,id);
  }
  // Keep the original static role graph reachable through the exact current
  // request, while preserving request meaning independently of the artifact.
  for root in request_roots{for expr in projected.values().take(16){let deps=g.expressions[expr].source_pins.clone();g.link(root,expr,semantic::meaning_graph::ContextLinkKind::SupportingEvidence,deps)?;}}
  records.push(json!({"actualReviewedSourceRoot":p.root,"actualOriginalArtifactSha256":p.artifact_sha,"actualProjectSourceRevision":p.revision,"actualOriginalReviewReceiptSha256":p.source_digest,"actualSourceScopeDigest":source_scope,"actualOriginalExpressionProjection":projected,"actualOriginalStaticPathProofs":u["actualDirectedStaticSourcePathProofs"],"sourceGraphProjectionBounded":count<ids.len()||u["sourceGraphProjectionBounded"]==true,"nativeWorldFactsAsserted":false,"actualProgramExecutionEstablished":false,"externalEffectsAuthorized":false}));
 }
 Ok(records)
}

#[derive(Clone)]struct SourceEntity{label:String,kind:String,identity:String,expression:String}
#[derive(Clone)]struct SourceRelation{from:String,to:String,predicate:String,proof:Value}
fn local_entities(p:&Projection)->BTreeMap<String,SourceEntity>{let mut entities=BTreeMap::new();for (expression,node)in &p.graph.expressions{let Expression::Atom{atom,..}=&node.expression else{continue;};if atom.predicate!="binary-source:original-role"{continue;}let [id,kind,label]=atom.arguments.as_slice()else{continue;};let(Some(id),Some(kind),Some(label))=(id.as_str(),kind.as_str(),label.as_str())else{continue;};entities.insert(id.into(),SourceEntity{label:label.into(),kind:kind.into(),identity:id.into(),expression:expression.clone()});}entities}
fn original_relations(p:&Projection,entities:&BTreeMap<String,SourceEntity>)->Vec<SourceRelation>{
 let pins=p.graph.sources.keys().cloned().collect::<BTreeSet<_>>();let mut out=Vec::new();let mut pending=Vec::new();for (expression,row)in &p.graph.expressions{let Expression::Atom{atom,..}=&row.expression else{continue;};let Some(predicate)=atom.predicate.strip_prefix("binary-source:")else{continue;};let [a,b]=atom.arguments.as_slice()else{continue;};let(Some(from),Some(to))=(a.as_str(),b.as_str())else{continue;};if !entities.contains_key(from)||!entities.contains_key(to){continue;}
  pending.push((expression.clone(),from.to_owned(),to.to_owned(),predicate.to_owned()));}
 let mut qualified=p.graph.source_qualified_proofs(&pending.iter().map(|(e,_,_,_)|e.clone()).collect(),&pins);for(expression,from,to,predicate)in pending{let Some(proof)=qualified.remove(&expression)else{continue;};if proof["status"]!="source-attributed"{continue;}out.push(SourceRelation{from,to,predicate,proof});}
 // Actual directed reachability proof produced from source instruction
 // references; a path never implies any invocation occurred at runtime.
 for path in p.original_goal["sharedSourceQualifiedBinaryMeaning"]["actualDirectedStaticSourcePathProofs"].as_array().into_iter().flatten(){let(Some(from),Some(to))=(path["sourceFrom"].as_str(),path["sourceTo"].as_str())else{continue;};if !entities.contains_key(from)||!entities.contains_key(to)||path["dynamicInvocationEstablished"]!=false||path["actualProgramExecutionEstablished"]!=false{continue;}let Some(steps)=path["actualDirectedSteps"].as_array().filter(|r|!r.is_empty()&&r.len()<=12)else{continue;};let mut at=from;let mut valid=true;for step in steps{if step["actualOriginalFrom"]["entityId"]!=at||!matches!(step["actualSourceRelation"].as_str(),Some("observed-direct-call-target"|"observed-static-invoke-reference"))||step["actualOriginalTransferWitnesses"].as_array().is_none_or(Vec::is_empty){valid=false;break;}let Some(next)=step["actualOriginalTo"]["entityId"].as_str()else{valid=false;break;};at=next;}if valid&&at==to{out.push(SourceRelation{from:from.into(),to:to.into(),predicate:"static-source-reachability".into(),proof:path.clone()});}}
 out
}
/// Typed source relation ontology. These are source-schema semantics, not
/// names of example functions or fixed requested sentences. A native query
/// must independently establish its lexical predicate and directed roles.
pub(super) fn relation_accepts(predicate:&str,relation:&str)->bool{
 let predicate=predicate.strip_prefix("binary-source:").unwrap_or(predicate);if predicate==relation{return true;}
 match relation{"observed-direct-call-target"|"observed-static-invoke-reference"=>matches!(predicate,"call"|"invoke"),"observed-pc-relative-reference-into-section"=>predicate=="reference","contains-section"|"contains-function"|"contains-original-member"=>predicate=="contain","declares-linked-name"|"declares-method-reference"|"declares-manifest-element"=>predicate=="declare","static-source-reachability"=>predicate=="reach",_=>false}
}
fn resolve_constant(term:&Value,entities:&BTreeMap<String,SourceEntity>)->Option<String>{let name=term.as_str()?;let exact=entities.values().filter(|r|r.label==name||r.identity==name).map(|r|r.identity.clone()).collect::<BTreeSet<_>>();if exact.len()==1{return exact.into_iter().next();}if !exact.is_empty(){return None;}let folded=entities.values().filter(|r|r.label.eq_ignore_ascii_case(name)).map(|r|r.identity.clone()).collect::<BTreeSet<_>>();if folded.len()==1{folded.into_iter().next()}else{None}}
fn bind_role(term:&Value,entity:&str,entities:&BTreeMap<String,SourceEntity>,bind:&mut BTreeMap<String,String>,reference:Option<&Value>)->bool{if let Some(var)=term["var"].as_str(){return bind.get(var).is_none_or(|v|v==entity)&&{bind.insert(var.into(),entity.into());true};}if let Some(reference)=reference{return reference["exactOriginalSourceEntityId"].as_str()==Some(entity);}resolve_constant(term,entities).as_deref()==Some(entity)}
fn predicate_label(v:&str)->&str{match v{"observed-direct-call-target"=>"has a directly encoded call target","observed-static-invoke-reference"=>"contains a static invoke reference to","observed-pc-relative-reference-into-section"=>"has a decoded relative reference into","contains-section"|"contains-function"|"contains-original-member"=>"contains","declares-linked-name"|"declares-method-reference"|"declares-manifest-element"=>"declares","static-source-reachability"=>"has a directed static call/invoke path to",_=>"has a static source relationship to"}}
/// Actual ordinary read-only source relation queries use complete native
/// linguistic atom roles, exact selected artifact identities, and static
/// source proof scope. A missing edge is never interpreted as false and a
/// positive source edge does not establish a dynamic behavior.
fn effect_name(v:&str)->String{v.replace('-', " ")}
fn effect_query(s:&Interaction,p:&Projection,queries:&[Atom],grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 let entities=local_entities(p);let effects=p.original_goal["sharedSourceQualifiedBinaryMeaning"]["actualStaticReachableEffectProofs"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 if effects.is_empty()||queries.is_empty(){return Ok(vec![]);}
 let mut work=grant["work"].as_u64().unwrap_or(0)/4;let mut lexical=control_language_structure::lexical_knowledge::Bank::new(grant["memoryBytes"].as_u64().unwrap_or(64<<20)/8);let mut out=Vec::new();
 for q in queries{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native exact static effect meaning".into());}if q.arguments.len()!=2||q.negative{return Ok(vec![]);}
  let predicate=q.predicate.strip_prefix("binary-source:").unwrap_or(&q.predicate);
  let generic=matches!(predicate,"do"|"perform"|"behave"|"behavior"|"effect"|"explain"|"describe");
  let mut selected=BTreeSet::<String>::new();
  for slot in 0..2{let ref_constraint=reference_constraint(s,q,slot)?;if q.arguments[slot].as_str().is_none()&&ref_constraint.is_none(){continue;}for(id,entity)in &entities{if !matches!(entity.kind.as_str(),"function"|"declared-method"){continue;}let mut bindings=BTreeMap::new();if bind_role(&q.arguments[slot],id,&entities,&mut bindings,ref_constraint.as_ref()){selected.insert(id.clone());}}}
  if selected.len()!=1{return Ok(vec![]);}let anchor=selected.first().unwrap();
  let query_senses=if generic{BTreeSet::new()}else{match lexical.original_candidates(predicate,"v",c){Ok(v)=>v.into_keys().collect::<BTreeSet<_>>(),Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>BTreeSet::new()}};
  let mut found=Vec::new();
  for effect in effects{
   if work==0{break;}work-=1;if effect["originalFunctionOrMethod"]!=*anchor||effect["actualProgramExecutionEstablished"]!=false||effect["actualRuntimeEffectEstablished"]!=false{continue;}
   let Some(label)=effect["actualReachableOriginalEffect"].as_str()else{continue;};let Some(source)=effect["actualOriginalEffectSourceRole"].as_str()else{continue;};if !entities.contains_key(source){continue;}
   let mut concept_match=generic||label.split('-').any(|word|word==predicate);
   if !concept_match&&!query_senses.is_empty(){for word in label.split('-'){if work==0{break;}work-=1;match lexical.original_candidates(word,"v",c){Ok(ids)if ids.keys().any(|id|query_senses.contains(id))=>{concept_match=true;break;},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),_=>{}}}}
   if !concept_match{continue;}let Some(path)=effect["actualDirectedSourcePath"].as_array()else{continue;};if source==anchor.as_str()&&!path.is_empty()||source!=anchor.as_str()&&path.is_empty(){continue;}
   let mut at=anchor.as_str();let mut valid=true;for step in path{if step["actualOriginalFrom"]["entityId"]!=at||step["actualOriginalTransferWitnesses"].as_array().is_none_or(Vec::is_empty){valid=false;break;}let Some(next)=step["actualOriginalTo"]["entityId"].as_str()else{valid=false;break;};at=next;}if !valid||at!=source{continue;}
   found.push(json!({"exactOriginalOwnerQuery":q,"actualOriginalFunctionLabel":entities[anchor].label,"actualOriginalEffectSourceLabel":entities[source].label,"actualNativeStaticEffectProof":effect,"actualOriginalNativePredicateConceptMatch":!generic,"sourceEffectNotRuntimeBehavior":true}));
  }
  if found.is_empty(){return Ok(vec![]);}out.extend(found);
 }
 Ok(out)
}
pub(super) fn answer(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if !s.evidence.only_reviewed_static_artifacts()||s.meaning["act"]!="query"||!matches!(s.language.as_str(),"en"|"auto")||read_only_context(&s.meaning)||s.meaning["purposeExplanation"].is_object()||s.meaning["sourceTypedAnswerConstraint"].is_object()||s.meaning["sourceTypedAnswerConstraints"].is_array()||s.meaning["relativeConjunction"]==true||s.meaning["openEventFrame"].is_object()||s.meaning["excludedBinding"].is_object()||grant["work"].as_u64().unwrap_or(0)<64{return Ok(false);}
 let queries=atoms(&s.meaning)?;if queries.is_empty()||queries.len()>6||queries.iter().any(|a|a.arguments.len()!=2||a.negative||a.arguments.iter().any(|v|!v.is_string()&&!v["var"].is_string())){return Ok(false);}
 let mut all=Vec::new();let mut text=Vec::new();let mut effect_rows=Vec::new();for p in project(s,Some(grant))?{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source artifact meaning".into());}let entities=local_entities(&p);let edges=original_relations(&p,&entities);let mut bindings=vec![(BTreeMap::<String,String>::new(),Vec::<Value>::new())];
  for q in &queries{let first_ref=reference_constraint(s,q,0)?;let second_ref=reference_constraint(s,q,1)?;if [first_ref.as_ref(),second_ref.as_ref()].into_iter().flatten().any(|r|r["exactCurrentSourceRoot"]!=p.root){bindings.clear();break;}let mut next=Vec::new();for (binding,proofs)in &bindings{for e in &edges{if !relation_accepts(&q.predicate,&e.predicate){continue;}let mut b=binding.clone();if !bind_role(&q.arguments[0],&e.from,&entities,&mut b,first_ref.as_ref())||!bind_role(&q.arguments[1],&e.to,&entities,&mut b,second_ref.as_ref()){continue;}let from=&entities[&e.from];let to=&entities[&e.to];let mut proof=proofs.clone();proof.push(json!({"exactOriginalOwnerQuery":q,"actualOriginalStaticRelation":e.predicate,"actualFrom":{"id":from.identity,"label":from.label,"kind":from.kind,"sourceExpression":from.expression},"actualTo":{"id":to.identity,"label":to.label,"kind":to.kind,"sourceExpression":to.expression},"actualNativeSourceProof":e.proof,"actualPriorSourceReferenceConstraints":[first_ref,second_ref]}));next.push((b,proof));if next.len()>24{return Ok(false);}}}bindings=next;if bindings.is_empty(){break;}}
  if bindings.is_empty(){let effects=effect_query(s,&p,&queries,grant,c)?;if !effects.is_empty(){effect_rows.push(json!({"actualReviewedSourceRoot":p.root,"actualOriginalArtifactSha256":p.artifact_sha,"actualOriginalReviewReceiptSha256":p.source_digest,"actualExactNativeEffectQueryProofs":effects}));}continue;}let mut emitted=BTreeSet::new();for (bindings,proofs)in bindings{if proofs.len()!=queries.len(){continue;}for pair in &proofs{let a=pair["actualFrom"]["label"].as_str().unwrap_or("");let b=pair["actualTo"]["label"].as_str().unwrap_or("");let relation=pair["actualOriginalStaticRelation"].as_str().unwrap_or("");let clean=|v:&str|v.chars().map(|ch|if ch.is_control(){' '}else{ch}).take(512).collect::<String>();let line=format!("[{}…] ‘{}’ {} ‘{}’.",&p.artifact_sha[..12],clean(a),predicate_label(relation),clean(b));if emitted.insert(line.clone()){text.push(line);}}
   all.push(json!({"actualReviewedSourceRoot":p.root,"actualOriginalArtifactSha256":p.artifact_sha,"actualProjectSourceRevision":p.revision,"actualOriginalReviewReceiptSha256":p.source_digest,"actualJointSourceRoleBindings":bindings,"actualCompleteDirectedSourceProofs":proofs,"actualProgramExecutionEstablished":false}));}
 }
 if all.is_empty()||text.is_empty(){
  if effect_rows.is_empty(){return Ok(false);}
  let receipt=json!({"schema":"asterion.control.native-reviewed-artifact-effect-query/1","actualOriginalQueryAtoms":queries,"actualSourceScopedEffectProofs":effect_rows,"sourceCoverageComplete":false,"actualProgramExecutionEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
  if crate::cognition::workspace::serialized_extent(&receipt)?.saturating_mul(4)>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4{return Ok(false);}
  let mut lines=BTreeSet::new();for group in receipt["actualSourceScopedEffectProofs"].as_array().into_iter().flatten(){for row in group["actualExactNativeEffectQueryProofs"].as_array().into_iter().flatten(){let effect=&row["actualNativeStaticEffectProof"];let label=effect_name(effect["actualReachableOriginalEffect"].as_str().unwrap_or("original static effect"));let from=row["actualOriginalFunctionLabel"].as_str().unwrap_or("");let to=row["actualOriginalEffectSourceLabel"].as_str().unwrap_or("");lines.insert(if effect["effectLocalToAnchor"]==true{format!("‘{from}’ contains {label}.")}else{format!("‘{from}’ has an encoded source call path to ‘{to}’, which contains {label}.")});}}
  s.answers=json!({"status":"source-attributed-static-artifact-effect-query","actualReviewedArtifactEffectMeaning":receipt,"closureComplete":false,"sourceTruthIndependentlyEstablished":false});s.responses.push(json!({"text":format!("From the original software’s static source evidence:\n{}\nThese are encoded source relationships and possible downstream effects, not verified runtime behavior or original developer intent.",lines.into_iter().collect::<Vec<_>>().join("\n")),"basis":"exact-reviewed-native-static-effect-summary"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;return Ok(true);
 }let summary=format!("From the selected original software’s static source evidence:\n{}\nThis establishes encoded source relationships, not that they are reached or executed at runtime.",text.join("\n"));
 let receipt=json!({"schema":"asterion.control.native-reviewed-artifact-relational-query/1","actualOriginalQueryAtoms":queries,"actualSourceScopedAnswerBindings":all,"sourceCoverageComplete":false,"worldFactsAsserted":false,"actualProgramExecutionEstablished":false,"externalEffectsAuthorized":false});if crate::cognition::workspace::serialized_extent(&receipt)?.saturating_mul(4)>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4{return Ok(false);}
 s.answers=json!({"status":"source-attributed-static-artifact-query","actualReviewedArtifactMeaning":receipt,"closureComplete":false,"sourceTruthIndependentlyEstablished":false});s.responses.push(json!({"text":summary,"basis":"exact-reviewed-native-static-source-role-query"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(true)
}

/// The exact source answer is a scoped proposition group linked to the
/// owner's current original query. It is not a ReasonState belief and is
/// intentionally not exposed among native factual answer witnesses.
pub(super) fn retain_source_answer(s:&Interaction,g:&mut MeaningGraph,roots:&[String])->Result<(),String>{
 let [query]=roots else{return Ok(());};let receipt=&s.answers["actualReviewedArtifactMeaning"];if receipt["schema"]!="asterion.control.native-reviewed-artifact-relational-query/1"||receipt["worldFactsAsserted"]!=false||receipt["actualProgramExecutionEstablished"]!=false{return Ok(());}
 let allowed=s.evidence.roots().collect::<BTreeSet<_>>();for group in receipt["actualSourceScopedAnswerBindings"].as_array().into_iter().flatten().take(6){let Some(root)=group["actualReviewedSourceRoot"].as_str().filter(|r|allowed.contains(r))else{continue;};let Some(sha)=group["actualOriginalArtifactSha256"].as_str()else{continue;};let Some((_,pin))=g.sources.iter().find(|(_,p)|p.root==root&&p.sha256.as_deref()==Some(sha)&&p.receipt_digest.as_deref()==group["actualOriginalReviewReceiptSha256"].as_str())else{continue;};let source_pin=pin.clone();let pins=g.sources.iter().filter(|(_,p)|p.root==root&&p.scope_digest==source_pin.scope_digest&&p.receipt_digest==source_pin.receipt_digest).map(|(id,_)|id.clone()).collect::<BTreeSet<_>>();
  let mut ids=Vec::new();for row in group["actualCompleteDirectedSourceProofs"].as_array().into_iter().flatten(){let Some(rel)=row["actualOriginalStaticRelation"].as_str()else{continue;};let Some(from)=row["actualFrom"]["id"].as_str()else{continue;};let Some(to)=row["actualTo"]["id"].as_str()else{continue;};let a=Atom{predicate:format!("binary-source:{rel}"),arguments:vec![json!(from),json!(to)],negative:false};
   if let Some((id,_))=g.expressions.iter().find(|(_,n)|n.qualification==Qualification::SourceAttributed&&n.source_pins.is_subset(&pins)&&matches!(&n.expression,Expression::Atom{atom,..}if *atom==a)){ids.push(id.clone());}
  }
  let count=group["actualCompleteDirectedSourceProofs"].as_array().map_or(0,Vec::len);if ids.is_empty()||ids.len()!=count{continue;}
  let Some(sc)=g.expressions.get(&ids[0]).map(|n|n.scope.clone())else{continue;};let Some(pin)=pins.iter().next()else{continue;};let content=g.add_conjunction(&sc,ids,Qualification::SourceAttributed,pin)?;
  let bindings=group["actualJointSourceRoleBindings"].as_object().into_iter().flatten().map(|(k,v)|(k.clone(),v.clone())).collect::<Bindings>();let answer=g.add_expression(&sc,Expression::Answer{content,original_query:query.clone(),bindings},Qualification::SourceAttributed,pins.clone())?;
  g.link(query,&answer,semantic::meaning_graph::ContextLinkKind::SupportingEvidence,pins)?;
 }
 Ok(())
}
/// Prior source-only answer groups can constrain later conversational
/// reference, but only where exact current source-review roots remain
/// admitted. No old source permission or world truth is replayed.
pub(super) fn retained_source_entities(s:&Interaction)->Result<Value,String>{
 let Some(g)=super::meaning_context::retained(s)?else{return Ok(Value::Null);};let current=s.evidence.roots().collect::<BTreeSet<_>>();let source=g.alternatives.iter().filter_map(|a|g.sources.get(&a.original_source_pin).filter(|p|p.modality==Modality::OwnerUtterance).map(|_|a.turn_position)).max();let Some(turn)=source else{return Ok(Value::Null);};let queries=g.alternatives.iter().filter(|a|a.turn_position==turn).map(|a|a.expression.as_str()).collect::<BTreeSet<_>>();let mut entities=BTreeMap::<String,Value>::new();
 for link in &g.context_links{if !queries.contains(link.from.as_str())||link.kind!=semantic::meaning_graph::ContextLinkKind::SupportingEvidence{continue;}let Some(node)=g.expressions.get(&link.to)else{continue;};let Expression::Answer{content,..}= &node.expression else{continue;};if node.qualification!=Qualification::SourceAttributed||node.scope.project_identity!=super::meaning_context::project_identity(s)||!node.source_pins.iter().all(|id|g.sources.get(id).is_some_and(|p|current.contains(p.root.as_str()))){continue;}
  let Some(atoms)=g.exact_atoms(content)else{continue;};let ids=atoms.iter().filter(|a|a.predicate.starts_with("binary-source:")).flat_map(|a|a.arguments.iter().filter_map(Value::as_str)).collect::<BTreeSet<_>>();for (expression,r) in &g.expressions{if r.scope!=node.scope||r.qualification!=Qualification::SourceAttributed{continue;}let Expression::Atom{atom,..}=&r.expression else{continue;};if atom.predicate!="binary-source:original-role"{continue;}let [id,kind,label]=atom.arguments.as_slice()else{continue;};if id.as_str().is_some_and(|id|ids.contains(id)){entities.insert(json!([node.scope.identity,id]).to_string(),json!({"exactOriginalSourceEntityId":id,"exactOriginalSourceLabel":label,"exactSourceRoleKind":kind,"actualSourceOwnerQuery":link.from,"actualSourceAttributedAnswer":link.to,"actualSourceEntityExpression":expression,"actualSourcePinIds":r.source_pins,"exactCurrentSourceRoot":node.scope.original_source,"sourceRoleIdentityNotWorldIdentity":true}));}}
 }
 Ok(json!({"actualPreviousScopedSourceEntityAlternatives":entities.into_values().collect::<Vec<_>>(),"originalSourcePermissionsCurrent":true,"roleReferenceSelected":false,"worldFactsAsserted":false}))
}

/// The exact prior source role may resolve an overt grammatical third-person
/// reference only when all structurally compatible retained source entities
/// reduce to one original occurrence. We do not choose whichever candidate
/// happens to have a supporting static edge for the current question.
fn reference_constraint(s:&Interaction,q:&Atom,slot:usize)->Result<Option<Value>,String>{
 let Some(term)=q.arguments.get(slot).and_then(Value::as_str)else{return Ok(None);};let role=if slot==0{"subject"}else{"object"};
 let original=s.meaning["sourceRoleParticipants"].as_array().into_iter().flatten().filter(|r|r["entity"]==term&&r["role"]==role&&r["sourceHeadTag"].as_str().is_some_and(|tag|tag.contains("PronType=Prs")&&tag.contains("Person=3")||tag.contains("PronType=Dem"))).filter(|r|{let a=r["originalSourceSpan"][0].as_u64().and_then(|v|v.checked_sub(s.source_text_origin_offset));let b=r["originalSourceSpan"][1].as_u64().and_then(|v|v.checked_sub(s.source_text_origin_offset));a.zip(b).and_then(|(a,b)|s.text.get(a as usize..b as usize)).is_some_and(|raw|r["sourceHeadSurface"].as_str().is_some_and(|label|raw==label))}).collect::<Vec<_>>();if original.len()!=1{return Ok(None);}
 let prior=retained_source_entities(s)?;let mut compatible=prior["actualPreviousScopedSourceEntityAlternatives"].as_array().into_iter().flatten().filter(|r|{let kind=r["exactSourceRoleKind"].as_str().unwrap_or("");let predicate=q.predicate.strip_prefix("binary-source:").unwrap_or(&q.predicate);match(predicate,slot){("call"|"invoke"|"reach",_)=>matches!(kind,"function"|"declared-method"),("contain",0)=>matches!(kind,"original-artifact"|"original-archive-member"),("contain",1)=>matches!(kind,"section"|"function"|"original-archive-member"),("reference",0)=>matches!(kind,"function"|"declared-method"),("reference",1)=>matches!(kind,"section"|"declared-method"),("declare",0)=>matches!(kind,"original-artifact"|"original-archive-member"),("declare",1)=>matches!(kind,"linked-name"|"declared-method"|"manifest-element"),_=>false}}).cloned().collect::<Vec<_>>();
 if compatible.len()!=1{return Ok(None);}let mut selected=compatible.pop().unwrap();selected["actualExactCurrentGrammaticalReference"]=original[0].clone();selected["actualTypedOriginalRoleConstraint"]=json!({"predicate":q.predicate,"slot":slot,"originalSourceRoleCompatibilityNotRelationProof":true});selected["originalReferenceUniqueAcrossCurrentPriorSourceContext"]=json!(true);Ok(Some(selected))
}
