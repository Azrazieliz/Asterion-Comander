//! Shared original-objective mechanism acquisition. Preserve exact public
//! and source-producer role hypotheses rather than refusing every role with
//! competing owners/types. Synthesize a new executable operation once per
//! source-grounded meaning/type, then compose it with every compatible
//! actual origin graph. Whole-objective evidence selects among alternatives.
use super::*;
#[path="requirement_graph_role_hypothesis_search.rs"] mod hypotheses;
use hypotheses::{Pool,Role,Origin,Identity};
type Model=super::super::requirement_original_data_model::Model;
fn valid(s:&Value)->bool{shape_valid(s)&&s["kind"]!="any"}
fn add(pool:&mut Pool,name:&str,row:Value,origin:Option<Origin>){
 let slot=pool.entry(name.to_owned()).or_default();if !slot.iter().any(|r|r.row==row&&match(&r.origin,&origin){(None,None)=>true,(Some(a),Some(z))=>a.producer==z.producer&&a.path==z.path,_=>false}){slot.push(Role{row,origin});}
}
fn public_roles(model:Option<&Model>,pool:&mut Pool){
 let Some(model)=model else{return;};for(name,ty)in &model.public{for role in model.source_roles.iter().filter(|r|r["role"]==name.as_str()&&r["shape"]==*ty){if valid(ty){add(pool,name,role.clone(),None);}}}
 // A source type conflict may retain several explicit input declarations.
 // Ordinary linked source formals on their own do not create new public
 // roles here; only source evidence of an original public declaration does.
 for role in model.proof["actualOrdinaryOriginalGoalDataRoleHypotheses"].as_array().into_iter().flatten(){
  if role["originalRoleTypeUniquelyInterpreted"]==true{continue;}let Some(name)=role["role"].as_str()else{continue;};
  for candidate in role["competingOriginalTypeHypotheses"].as_array().into_iter().flatten(){let ty=&candidate["shape"];if !valid(ty){continue;}
   let explicit=candidate["actualOriginalSourceRoleEvidence"].as_array().into_iter().flatten().filter(|e|e["actualOriginalTypedPublicInputRole"]==name||e["actualOriginalCollectionRole"]==name).cloned().collect::<Vec<_>>();
   if !explicit.is_empty(){add(pool,name,json!({"role":name,"shape":ty,"actualOriginalExplicitPublicTypeAlternatives":explicit,"actualOriginalPublicMeaningIndependentlyEstablished":false}),None);}
  }
 }
}
fn available(model:Option<&Model>,nodes:&[Node],consumer:usize,edges:&BTreeSet<(u64,u64)>,b:&mut Budget,c:&AtomicBool)->Result<Pool,String>{
 let mut pool=Pool::new();public_roles(model,&mut pool);
 for(i,node)in nodes.iter().enumerate(){if i==consumer||!relation_possible(nodes,i,consumer,edges){continue;}
  for m in &node.options{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original dependent source mechanism role inventory".into());}b.spend(1,1)?;
   let Some(lineage)=hypotheses::lineage(nodes,i,m,consumer,b,c)?else{continue;};let producer=Identity{node:i,mechanism:m.identity.clone(),root:m.root.clone()};
   let mut pending=vec![(String::new(),m.output.clone())];
   // A named original whole result is also a real source role. Its exact
   // source alias/declaration is not a guessed scalar value.
   if let Some(name)=m.source["actualOriginalResultRoleAlias"].as_str().or_else(||m.source["actualSourceEntry"]["symbol"].as_str().map(|s|s.rsplit("::").next().unwrap_or(s).rsplit('.').next().unwrap_or(s))).filter(|n|!n.is_empty()){
    if valid(&m.output){add(&mut pool,name,json!({"role":name,"shape":m.output,"actualOriginalDerivedRequirementResultRole":{"producerRequirement":node.id,"actualProducerProgramDigest":m.identity,"actualOriginalProducerRoot":m.root,"actualOriginalProducerSourceSpan":node.span,"actualGuaranteedResultProjection":""},"actualOriginalWholeSourceResultNamedIdentity":true,"actualIndependentOwnerMeaningEstablished":false}),Some(Origin{producer:producer.clone(),path:String::new(),lineage:lineage.clone()}));}
   }
   while let Some((path,shape))=pending.pop(){let Ok(fields)=control_source_compiler::value_projection::guaranteed_fields(&shape)else{continue;};for(name,ty)in fields{b.spend(1,1)?;let path=format!("{path}/{}",esc(&name));
    if valid(&ty){add(&mut pool,&name,json!({"role":name,"shape":ty,"actualOriginalDerivedRequirementResultRole":{"producerRequirement":node.id,"actualProducerProgramDigest":m.identity,"actualOriginalProducerRoot":m.root,"actualOriginalProducerSourceSpan":node.span,"actualGuaranteedResultProjection":path},"actualIndependentOwnerMeaningEstablished":false}),Some(Origin{producer:producer.clone(),path:path.clone(),lineage:lineage.clone()}));}
    pending.push((path,ty));
   }}
  }
 }
 for roles in pool.values_mut(){roles.sort_by_key(|r|(r.row["shape"].to_string(),r.origin.as_ref().map(|o|(o.producer.clone(),o.path.clone())),r.row.to_string()));}
 let evidence=pool.values().flatten().map(|r|&r.row).collect::<Vec<_>>();b.memory(&json!(evidence))?;Ok(pool)
}
fn owner_segment(host:&super::super::application_computation_project::HostPlan,parts:&[(usize,usize)],model:Option<&Model>,body:&Value,node:&Node,objective:&str)->Option<(usize,usize)>{
 // An aggregate existing mechanism is already linked to its exact set
 // of requirements. A newly acquired local computation must still have
 // a single independently identifiable original predicate/source clause.
 if node.scope.len()!=1{return None;}let req=body["originalRequirementNodes"].as_array()?.iter().find(|r|r["sourceClauseId"]==node.id)?;
 if req["negativeDirectiveSignal"]!=false{return None;}let p=span(&req["predicateSpan"],objective)?;
 let choices=parts.iter().copied().filter(|(a,z)|{if model.is_some_and(|m|m.consumed.iter().any(|(x,y)|x<=a&&z<=y)){return false;}let(a,z)=host.span((*a,*z));a<=p.0&&p.1<=z}).collect::<Vec<_>>();
 let [part]=choices.as_slice()else{return None;};let(a,z)=host.span(*part);if objective.get(a..z)!=host.core.get(part.0..part.1){return None;}
 let owners=body["originalRequirementNodes"].as_array()?.iter().filter(|r|r["negativeDirectiveSignal"]==false&&r["actionHypotheses"].as_array().into_iter().flatten().any(|x|x=="original-predicted-action"||x=="coordinated-original-action-alternative")).filter_map(|r|{let s=span(&r["predicateSpan"],objective)?;(a<=s.0&&s.1<=z).then_some(r["sourceClauseId"].as_u64()?) }).collect::<BTreeSet<_>>();
 (owners.len()==1&&owners.contains(&node.id)).then_some(*part)
}
/// Retain exact acquired native mechanisms, not only their ranking or
/// a recipe that requires rediscovering and replaying the same source.
/// Their original source and lineage are reopened under the same graph.
pub(super) fn retained_mechanisms(nodes:&[Node],memory:u64)->Value{
 let mut rows=vec![];let mut omitted=vec![];let mut bytes=0u64;for n in nodes{for m in n.options.iter().filter(|m|m.source.get("actualCommonOriginalObjectiveRoleAcquisition").is_some()){
  let body=json!({"requirement":n.id,"identity":m.identity,"root":m.root,"program":m.program,"input":m.input,"output":m.output,"source":m.source,"score":m.score});let extent=(body.to_string().len()as u64).saturating_mul(4).saturating_add(128);
  if bytes.saturating_add(extent)>memory/8{omitted.push(m.identity.clone());continue;}bytes=bytes.saturating_add(extent);rows.push(body);
 }}
 json!({"actualRetainedCommonRoleSourcePrograms":rows,"actualCommonRoleSourceProgramsRequireReacquisition":omitted})
}
fn reopen_retained(q:&Value,objective:&str,graph:&Value,nodes:&mut[Node],b:&mut Budget,c:&AtomicBool)->Result<Vec<Value>,String>{
 let rows=q["nativeApplicationRoleAssignmentContinuation"]["body"]["actualRetainedCommonRoleMechanisms"]["actualRetainedCommonRoleSourcePrograms"].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut pending=rows.iter().collect::<Vec<_>>();let mut reopened=vec![];
 loop{let mut waiting=vec![];let mut progress=false;for row in pending{if c.load(Ordering::Acquire){return Err("E_CANCELLED: exact retained common role native mechanism reopening".into());}b.spend(1,1)?;
  let id=row["requirement"].as_u64().ok_or("E_INTEGRITY: retained common role requirement identity")?;let Some(i)=nodes.iter().position(|n|n.id==id)else{return Err("E_INTEGRITY: retained common role requirement node changed".into());};
  let source=&row["source"];let proof=&source["actualCommonOriginalObjectiveRoleAcquisition"];let original_artifact=&source["actualNewIntrinsicOriginalRequirementMechanism"];
  let p=&row["program"];let input=&row["input"];let output=&row["output"];let base=digest("control.requirement-constructed-mechanism",p)?;
  let empty=json!({});let public=source.get("actualPinnedObjectiveSourceRolePublicInputs").unwrap_or(&empty);let derived=source.get("actualPinnedJointRoleInputOrigins").unwrap_or(&empty);
  let identity=digest("control.original-common-requirement-role-construction",&json!({"program":base,"public":public,"derived":derived,"originalGraph":graph["digest"]}))?;
  let Some((a,z))=span(&proof["actualExactOriginalRequirementSpan"],objective)else{return Err("E_INTEGRITY: retained common role original source span changed".into());};
  let text=&objective[a..z];if row["identity"]!=identity||original_artifact["actualNativeProgramDigest"]!=base||original_artifact["actualOriginalRequirement"]!=text||original_artifact["actualOriginalRequirementSha256"]!=hash(text)||original_artifact["actualGeneratedSource"].as_str().is_none_or(|t|original_artifact["actualGeneratedSourceSha256"]!=hash(t))||proof["actualRequirementGraphDigest"]!=graph["digest"]||proof["actualOriginalRequirementIdentity"]!=json!(id)||source["sourceRoot"]!=row["root"]||root_input(input).is_none()||!valid(input)||!valid(output){return Err("E_INTEGRITY: exact retained common role program, source or original scope changed".into());}
  analysis::pure_closed(p)?;let mut ready=true;for(name,ty)in root_input(input).unwrap(){if let Some(pin)=public.get(name){if pin["publicRole"]!=name.as_str()||pin["originalDeclaredShape"]!=*ty||pin["actualOriginalSourceRoleHypothesis"]["role"]!=name.as_str()||pin["actualOriginalSourceRoleHypothesis"]["shape"]!=*ty||pin["originalRequirementGraphDigest"]!=graph["digest"]||pin["originalObjectiveSha256"]!=hash(objective)||derived.get(name).is_some(){return Err("E_INTEGRITY: retained common role exact public declaration changed".into());}}else if let Some(pin)=derived.get(name){let j=pin["producerNode"].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_INTEGRITY: retained common role exact producer index")?;if j==i||j>=nodes.len(){return Err("E_INTEGRITY: retained common role invalid producer dependency".into());}let Some(m)=nodes[j].options.iter().find(|m|pin["programDigest"]==m.identity&&pin["actualOriginalProducerRoot"].as_str().is_none_or(|root|root==m.root.as_str()))else{ready=false;break;};let Some(path)=pin["outputPath"].as_str()else{return Err("E_INTEGRITY: retained common role producer path".into())};if hypotheses::projected(&m.output,path).as_ref()!=Some(ty)||pin["outputShape"]!=*ty{return Err("E_INTEGRITY: retained common role exact producer type/path changed".into());}}
   else{return Err("E_INTEGRITY: retained common role source argument origin absent".into());}}
  if !ready{waiting.push(row);continue;}let m=Mechanism{identity:identity.clone(),root:row["root"].as_str().ok_or("E_INTEGRITY: retained common role source root")?.to_owned(),program:p.clone(),input:input.clone(),output:output.clone(),source:source.clone(),score:usize::try_from(row["score"].as_u64().ok_or("E_INTEGRITY: retained common role score")?).map_err(|_|"E_INTEGRITY: retained common role score extent")?};
  if !nodes[i].options.iter().any(|existing|existing.identity==identity){if hypotheses::lineage(nodes,i,&m,nodes.len(),b,c)?.is_none(){return Err("E_INTEGRITY: retained common role source dependencies conflict".into());}nodes[i].options.push(m);}
  reopened.push(json!({"actualOriginalRequirement":id,"actualExactReopenedCommonRoleMechanismIdentity":identity,"actualRetainedNativeProgramReusedWithoutResynthesis":true,"actualIndependentOriginalMeaningEstablished":false}));progress=true;
 }
 if waiting.is_empty()||!progress{break;}pending=waiting;}
 Ok(reopened)
}
struct Acquired{mechanisms:Vec<(Mechanism,Value)>,complete:bool}
fn acquire(q:&Value,objective:&str,root:&str,graph:&Value,nodes:&mut[Node],catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let retained_cursor=&q["nativeApplicationRoleAssignmentContinuation"];if !retained_cursor.is_null()&&(retained_cursor["digest"]!=digest("control.application.role-assignment-continuation",&retained_cursor["body"])?||retained_cursor["body"]["externalEffectsAuthorized"]!=false){return Err("E_INTEGRITY: exact common role mechanism continuation changed".into());}
 let reopened=reopen_retained(q,objective,graph,nodes,b,c)?;
 let retained=retained_cursor["body"].get("actualCommonRoleMechanismPins");
 let retained_pins=retained.and_then(Value::as_array).map(|rows|rows.iter().filter_map(|row|Some((row["actualOriginalRequirement"].as_u64()?,row["actualMechanismIdentity"].as_str()?.to_owned()))).collect::<BTreeSet<_>>());
 if nodes.iter().all(|n|!n.options.is_empty())&&retained_pins.as_ref().is_some_and(|pins|pins.iter().all(|(id,pin)|nodes.iter().any(|n|n.id==*id&&n.options.iter().any(|m|m.identity.as_str()==pin.as_str())))){return Ok(json!({"actualReopenedExactRetainedCommonRoleMechanisms":reopened,"actualMissingRetainedCommonRoleMechanismPins":[],"actualPreviousCommonRoleProgramsReopenedWithoutResynthesis":true,"actualOriginalMeaningIndependentlyEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false}));}
 let host=super::super::application_computation_project::split(objective);let parts=super::super::requirement_graph_ordinary_intent::segments(&host,graph);
 let model_attempt=(||{match super::super::requirement_original_data_model::acquire(&host.core,b,c)?{Some(m)=>Ok(Some(m)),None=>super::super::requirement_graph_ordinary_intent::infer(&host,objective,graph,catalog,&parts,b,c)}})();
 let(model,model_blocker)=match model_attempt{Ok(v)=>(v,Value::Null),Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")=>return Err(e),Err(e)=>(None,json!(e))};
 let model_pin=digest("control.original-common-requirement-data-model",&json!({"actualOriginalTypedDataModel":model.as_ref().map(|m|&m.proof),"actualOriginalRequirementGraphDigest":graph["digest"]}))?;
 let body=&graph["body"];let edges=graph_edges(body);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20).min(b.memory_limit());
 let prototype=model.as_ref().map(|m|m.records.values().chain(m.outputs.values()).cloned().collect::<Vec<_>>()).unwrap_or_default();

 let targets=nodes.iter().enumerate().filter(|(_,n)|n.options.is_empty()||retained_pins.as_ref().is_some_and(|pins|pins.iter().any(|(id,pin)|*id==n.id&&!n.options.iter().any(|m|m.identity.as_str()==pin.as_str())))).map(|(i,_)|i).collect::<BTreeSet<_>>();
 let mut prior=BTreeSet::<(usize,String)>::new();let mut cache=BTreeMap::<(usize,String),Acquired>::new();let mut cached_bytes=0u64;let mut resident_candidates=0u64;let mut acquired=vec![];let mut unresolved=vec![];let mut rounds=0usize;let mut suspended=false;let mut synthesized=0usize;let mut reused=0usize;
 loop{
  let mut additions=vec![];
  'targets:for i in targets.iter().copied(){
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: native common objective role-driven construction".into());}
   let Some(part)=owner_segment(&host,&parts,model.as_ref(),body,&nodes[i],objective)else{continue;};let segment=host.span(part);let text=&objective[segment.0..segment.1];let alias=super::super::requirement_graph_ordinary_intent::action_alias(&host,graph,part);
   let pool=match available(model.as_ref(),nodes,i,&edges,b,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{unresolved.push(json!({"actualOriginalRequirement":nodes[i].id,"actualOriginalSourceRoleInventoryResourceRenewal":e}));suspended=true;break;},Err(e)=>return Err(e)};
   let types=hypotheses::types(&pool,text);if types.is_empty(){continue;}
   let role_pin=digest("control.original-common-requirement-role-pool",&json!(types.iter().map(|(n,rows)|json!({"role":n,"actualCompetingTypedSourceRoleOrigins":rows.iter().map(|r|&r.role).collect::<Vec<_>>()})).collect::<Vec<_>>()))?;
   if !prior.insert((i,role_pin.clone())){continue;}
   let mut positions=vec![0usize;types.len()];
   loop{
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: original common typed role interpretation".into());}
    if b.remaining_steps()==0||b.remaining_primitive()==0{suspended=true;unresolved.push(json!({"actualOriginalRequirement":nodes[i].id,"actualRolePoolDigest":role_pin,"actualRemainingOriginalTypedRoleAssignment":positions}));break 'targets;}b.spend(1,1)?;
    let type_pin=hypotheses::type_pin(&types,&positions)?;let key=(i,type_pin.clone());
    if !cache.contains_key(&key){
     let rows=hypotheses::type_rows(&types,&positions);let source_root=format!("{root}:common-objective-source-role:{}:{}:{}:{type_pin}",nodes[i].id,segment.0,segment.1);
     let(mechanisms,complete)=match intrinsic_documentary::acquire_competing_with_role_alias(text,objective,segment,&source_root,&rows,&prototype,alias.as_ref().map(|(name,e)|(name.as_str(),e)),memory,b,c){
      Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_PROVENANCE")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>{unresolved.push(json!({"actualOriginalRequirement":nodes[i].id,"actualOriginalSourceSpan":segment,"actualRolePoolDigest":role_pin,"actualTypedRoleInterpretationDigest":type_pin,"actualRoleMechanismAcquisitionBlocker":e}));(vec![],!e.starts_with("E_RESOURCE"))}
     };
     synthesized+=1;let bytes=mechanisms.iter().map(|(m,e)|(m.program.to_string().len()as u64).saturating_add(m.source.to_string().len()as u64).saturating_add(e.to_string().len()as u64)).sum::<u64>().saturating_mul(4).saturating_add(128);
     if cached_bytes.saturating_add(bytes)>b.memory_limit()/8{suspended=true;unresolved.push(json!({"actualOriginalRequirement":nodes[i].id,"actualTypedRoleInterpretationDigest":type_pin,"actualOriginalTypedMechanismCacheMemoryRenewalRequired":true}));break 'targets;}
     cached_bytes=cached_bytes.saturating_add(bytes);cache.insert(key.clone(),Acquired{mechanisms,complete});
    }else{reused+=1;}
    let current=&cache[&key];let pending_meaning=!current.complete;
    for(base,evidence)in &current.mechanisms{
     let(variants,complete)=hypotheses::bindings(base,&pool,graph,objective,b,c)?;
     for binding in variants{
      let identity=digest("control.original-common-requirement-role-construction",&json!({"program":base.identity,"public":binding.public,"derived":binding.derived,"originalGraph":graph["digest"]}))?;
      if nodes[i].options.iter().any(|m|m.identity==identity)||additions.iter().any(|(j,m,_):&(usize,Mechanism,Value)|*j==i&&m.identity==identity){continue;}
      let mut mechanism=base.clone();let lineage=hypotheses::report_lineage(&binding);
      if !binding.derived.is_empty(){mechanism.source["actualPinnedJointRoleInputOrigins"]=json!(binding.derived);}
      if !binding.public.is_empty(){mechanism.source["actualPinnedObjectiveSourceRolePublicInputs"]=json!(binding.public);}
      mechanism.source["actualCommonOriginalObjectiveRoleAcquisition"]=json!({"actualRolePoolDigest":role_pin,"actualTypedRoleInterpretationDigest":type_pin,"actualRequirementGraphDigest":graph["digest"],"actualOriginalRequirementIdentity":nodes[i].id,"actualExactOriginalRequirementSpan":segment,"actualOriginalDataRoleModelDigest":model_pin,"actualRoleComputationEvidenceSha256":hash(&evidence.to_string()),"actualOriginalCompatibleTransitiveSourceProducerLineage":lineage,"actualIndependentOriginalMeaningEstablished":false});
      mechanism.identity=identity;
      let proof=json!({"actualOriginalRequirement":nodes[i].id,"actualOriginalSourceSpan":segment,"actualAcquiredNativeProgramDigest":mechanism.identity,"actualSharedTypedSourceProgramDigest":base.identity,"actualComputationSourceEvidenceSha256":hash(&evidence.to_string()),"actualPinnedOriginalProducerRoles":binding.derived,"actualPinnedOriginalPublicRoles":binding.public,"actualOriginalCompatibleTransitiveSourceProducerLineage":lineage});
      let bytes=(mechanism.program.to_string().len()as u64).saturating_add(mechanism.source.to_string().len()as u64).saturating_add(proof.to_string().len()as u64).saturating_mul(4);if resident_candidates.saturating_add(bytes)>b.memory_limit()/8{suspended=true;unresolved.push(json!({"actualOriginalRequirement":nodes[i].id,"actualTypedRoleInterpretationDigest":type_pin,"actualOriginalSourceRoleCandidateMemoryRenewalRequired":true}));break 'targets;}
      resident_candidates=resident_candidates.saturating_add(bytes);additions.push((i,mechanism,proof));
     }
     if !complete{suspended=true;unresolved.push(json!({"actualOriginalRequirement":nodes[i].id,"actualTypedRoleInterpretationDigest":type_pin,"actualOriginalRoleOriginAssignmentsPending":true}));break 'targets;}
    }
    if pending_meaning{suspended=true;unresolved.push(json!({"actualOriginalRequirement":nodes[i].id,"actualTypedRoleInterpretationDigest":type_pin,"actualOriginalCompetingTypedMechanismInterpretationsPending":true}));break 'targets;}
    if !hypotheses::advance(&types,&mut positions){break;}
   }
  }
  if additions.is_empty(){break;}rounds+=1;for(i,mechanism,proof)in additions{nodes[i].options.push(mechanism);acquired.push(proof);}if suspended{break;}
 }
 let missing_retained=retained_pins.as_ref().map(|pins|pins.iter().filter(|(id,pin)|!nodes.iter().any(|n|n.id==*id&&n.options.iter().any(|m|m.identity.as_str()==pin.as_str()))).cloned().collect::<Vec<_>>()).unwrap_or_default();let report=json!({"actualOriginalLinkedDataRoleModelAvailable":model.is_some(),"actualReopenedExactRetainedCommonRoleMechanisms":reopened,"actualOriginalDataRoleModelAcquisitionBlocker":model_blocker,"actualMissingRetainedCommonRoleMechanismPins":missing_retained,"actualOriginalDataRoleSourceEvidence":model.as_ref().map(|m|&m.proof),"actualOriginalDataRoleModelDigest":model_pin,"actualDependencyOnlySourceRoleAcquisitionSupported":true,"actualCommonRequirementRoleConstructionRounds":rounds,"actualDistinctSourceTypedInterpretationsConstructed":synthesized,"actualSharedTypedMechanismInterpretationsReused":reused,"actualCommonRoleAcquisitionResourceSuspended":suspended,"actualCommonRequirementRoleConstructionAcquisitions":acquired,"actualCommonRoleMechanismAcquisitionBlockers":unresolved,"actualOriginalRemainingUnconstructedRequirementIds":nodes.iter().filter(|n|n.options.is_empty()).flat_map(|n|n.scope.iter().copied()).collect::<BTreeSet<_>>(),"actualOriginalMeaningIndependentlyEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false});b.memory(&report)?;Ok(report)
}
pub(super) fn expand(q:&Value,objective:&str,root:&str,graph:&Value,nodes:&mut[Node],catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 if (!nodes.iter().any(|n|n.options.is_empty())&&!q["nativeApplicationRoleAssignmentContinuation"]["body"]["actualCommonRoleMechanismPins"].as_array().is_some_and(|v|!v.is_empty()))||q["reviewedEffectProtocolContract"].is_object(){return Ok(Value::Null);}
 let mut child=b.investigation_slice(4)?;let result=acquire(q,objective,root,graph,nodes,catalog,&mut child,c);b.settle_investigation(&child)?;result
}
