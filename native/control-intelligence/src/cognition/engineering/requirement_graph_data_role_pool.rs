//! Original declared and inferred value roles are shared by the common
//! requirement executive, not confined to the special typed-project route.
//! Derive missing source programs from exact original requirement segments,
//! then use their genuinely acquired output roles to construct further
//! components. Every latent dependency retains its exact producer identity;
//! neither unresolved owner intent nor public inputs are manufactured.
use super::*;

struct PoolRole { row:Value, producer:Option<(usize,String,String)> }
fn valid(s:&Value)->bool{shape_valid(s)&&s["kind"]!="any"}
fn relations(body:&Value)->BTreeSet<(u64,u64)>{graph_edges(body)}
fn role_for<'a>(roles:&'a[Value],name:&str)->Option<&'a Value>{
 let found=roles.iter().filter(|r|r["role"]==name).collect::<Vec<_>>();
 let [role]=found.as_slice()else{return None;};Some(*role)
}
fn available(model:&super::super::requirement_original_data_model::Model,nodes:&[Node],consumer:usize,edges:&BTreeSet<(u64,u64)>)->BTreeMap<String,PoolRole>{
 let mut pool=BTreeMap::new();for(name,ty)in &model.public{if valid(ty){if let Some(role)=role_for(&model.source_roles,name).filter(|r|r["shape"]==*ty){pool.insert(name.clone(),PoolRole{row:role.clone(),producer:None});}}}
 // A competing producer is never resolved by declaration order. Only
 // exact guaranteed result fields from a unique source candidate can enter.
 let mut candidates=BTreeMap::<String,Vec<PoolRole>>::new();
 for (i,node) in nodes.iter().enumerate(){if i==consumer||!relation_possible(nodes,i,consumer,edges){continue;}
  let distinct=node.options.iter().map(|m|(&m.identity,&m.output)).collect::<Vec<_>>();
  let Some((identity,shape))=distinct.first().copied()else{continue;};
  if distinct.iter().any(|(id,ty)|*id!=identity||*ty!=shape){continue;}
  let Ok(fields)=control_source_compiler::value_projection::guaranteed_fields(shape)else{continue;};
  for(name,ty)in fields{if !valid(&ty)||pool.contains_key(&name){continue;}let path=format!("/{}",esc(&name));
   candidates.entry(name.clone()).or_default().push(PoolRole{row:json!({"role":name,"shape":ty,"actualOriginalDerivedRequirementResultRole":{"producerRequirement":node.id,"actualProducerProgramDigest":identity,"actualOriginalProducerSourceSpan":node.span,"actualGuaranteedResultProjection":path},"actualIndependentOwnerMeaningEstablished":false}),producer:Some((i,identity.clone(),path))});
  }
 }
 for(name,mut rows)in candidates{if rows.len()==1{pool.insert(name,rows.remove(0));}}pool
}
fn owner_segment(host:&super::super::application_computation_project::HostPlan,parts:&[(usize,usize)],model:&super::super::requirement_original_data_model::Model,body:&Value,node:&Node,objective:&str)->Option<(usize,usize)>{
 let req=body["originalRequirementNodes"].as_array()?.iter().find(|r|r["sourceClauseId"]==node.id)?;
 if req["negativeDirectiveSignal"]!=false{return None;}let p=span(&req["predicateSpan"],objective)?;
 let choices=parts.iter().copied().filter(|(a,z)|{if model.consumed.iter().any(|(x,y)|x<=a&&z<=y){return false;}let(a,z)=host.span((*a,*z));a<=p.0&&p.1<=z}).collect::<Vec<_>>();
 let [part]=choices.as_slice()else{return None;};let (a,z)=host.span(*part);if objective.get(a..z)!=host.core.get(part.0..part.1){return None;}
 // Preserve every compound action rather than assign one entire sentence
 // to an arbitrary clause. Alternative semantic readings of the same
 // predicate retain their single source identity.
 let owners=body["originalRequirementNodes"].as_array()?.iter().filter(|r|r["negativeDirectiveSignal"]==false&&r["actionHypotheses"].as_array().into_iter().flatten().any(|x|x=="original-predicted-action"||x=="coordinated-original-action-alternative")).filter_map(|r|{let s=span(&r["predicateSpan"],objective)?;(a<=s.0&&s.1<=z).then_some(r["sourceClauseId"].as_u64()?) }).collect::<BTreeSet<_>>();
 (owners.len()==1&&owners.contains(&node.id)).then_some(*part)
}
fn acquire(q:&Value,objective:&str,root:&str,graph:&Value,nodes:&mut[Node],catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let host=super::super::application_computation_project::split(objective);let parts=super::super::requirement_graph_ordinary_intent::segments(&host,graph);let model=match super::super::requirement_original_data_model::acquire(&host.core,b,c)?{Some(m)=>Some(m),None=>super::super::requirement_graph_ordinary_intent::infer(&host,objective,graph,catalog,&parts,b,c)?};
 let Some(model)=model else{return Ok(json!({"actualOriginalLinkedDataRoleModelAvailable":false}));};
 let model_pin=digest("control.original-common-requirement-data-model",&model.proof)?;let body=&graph["body"];let edges=relations(body);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 let prototype=model.records.values().chain(model.outputs.values()).cloned().collect::<Vec<_>>();let mut prior=BTreeSet::<(usize,String)>::new();let mut acquired=Vec::new();let mut unresolved=Vec::new();let mut rounds=0usize;let mut suspended=false;
 loop{let mut additions=Vec::new();for i in 0..nodes.len(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native common objective role-driven construction".into());}if !nodes[i].options.is_empty(){continue;}
  let Some(part)=owner_segment(&host,&parts,&model,body,&nodes[i],objective)else{continue;};let pool=available(&model,nodes,i,&edges);if pool.is_empty(){continue;}
  let roles=pool.values().map(|p|p.row.clone()).collect::<Vec<_>>();let role_pin=digest("control.original-common-requirement-role-pool",&json!(roles))?;
  if !prior.insert((i,role_pin.clone())){continue;}
  let segment=host.span(part);let text=&objective[segment.0..segment.1];let alias=super::super::requirement_graph_ordinary_intent::action_alias(&host,graph,part);let source_root=format!("{root}:common-objective-source-role:{}:{}:{}",nodes[i].id,segment.0,segment.1);
  let result=intrinsic_documentary::acquire_with_role_alias(text,objective,segment,&source_root,&[],&roles,&prototype,alias.as_ref().map(|(n,e)|(n.as_str(),e)),memory,b,c);
  let (mut mechanism,evidence)=match result{Ok(Some(v))=>v,Ok(None)=>continue,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_PROVENANCE")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>{let resource=e.starts_with("E_RESOURCE");unresolved.push(json!({"actualOriginalRequirement":nodes[i].id,"actualOriginalSourceSpan":segment,"actualRolePoolDigest":role_pin,"actualRoleMechanismAcquisitionBlocker":e}));if resource{suspended=true;break;}continue;}};
  let Some(fields)=root_input(&mechanism.input)else{continue;};let mut public=BTreeMap::new();let mut derived=BTreeMap::new();let mut eligible=true;
  for (name,shape) in fields{let Some(role)=pool.get(name).filter(|r|r.row["shape"]==*shape)else{eligible=false;break;};if let Some((producer,identity,path))=&role.producer{derived.insert(name.clone(),json!({"producerNode":producer,"programDigest":identity,"outputPath":path,"outputShape":shape}));}else{public.insert(name.clone(),json!({"publicRole":name,"originalDeclaredShape":shape,"actualOriginalSourceRoleHypothesis":role.row,"originalRequirementGraphDigest":graph["digest"],"originalObjectiveSha256":hash(objective)}));}}
  if !eligible{continue;}
  if !derived.is_empty(){mechanism.source["actualPinnedJointRoleInputOrigins"]=json!(derived);}
  if !public.is_empty(){mechanism.source["actualPinnedObjectiveSourceRolePublicInputs"]=json!(public);}
  mechanism.source["actualCommonOriginalObjectiveRoleAcquisition"]=json!({"actualRolePoolDigest":role_pin,"actualRequirementGraphDigest":graph["digest"],"actualOriginalRequirementIdentity":nodes[i].id,"actualExactOriginalRequirementSpan":segment,"actualOriginalDataRoleModelDigest":model_pin,"actualRoleComputationEvidenceSha256":hash(&evidence.to_string()),"actualIndependentOriginalMeaningEstablished":false});
  let row=json!({"actualOriginalRequirement":nodes[i].id,"actualOriginalSourceSpan":segment,"actualAcquiredNativeProgramDigest":mechanism.identity,"actualComputationSourceEvidenceSha256":hash(&evidence.to_string()),"actualPinnedOriginalProducerRoles":derived,"actualPinnedOriginalPublicRoles":public});
  let identity=digest("control.original-common-requirement-role-construction",&json!({"program":mechanism.identity,"public":public,"derived":derived,"originalGraph":graph["digest"]}))?;
  mechanism.identity=identity;additions.push((i,mechanism,row));
 }
 if additions.is_empty(){break;}rounds+=1;for(i,mechanism,row)in additions{b.memory(&row)?;nodes[i].options.push(mechanism);acquired.push(row);}if suspended{break;} }
 let report=json!({"actualOriginalLinkedDataRoleModelAvailable":true,"actualOriginalDataRoleSourceEvidence":model.proof,"actualOriginalDataRoleModelDigest":model_pin,"actualCommonRequirementRoleConstructionRounds":rounds,"actualCommonRoleAcquisitionResourceSuspended":suspended,"actualCommonRequirementRoleConstructionAcquisitions":acquired,"actualCommonRoleMechanismAcquisitionBlockers":unresolved,"actualOriginalRemainingUnconstructedRequirementIds":nodes.iter().filter(|n|n.options.is_empty()).map(|n|n.id).collect::<Vec<_>>(),"actualOriginalMeaningIndependentlyEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false});
 b.memory(&report)?;Ok(report)
}
pub(super) fn expand(q:&Value,objective:&str,root:&str,graph:&Value,nodes:&mut[Node],catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 if !nodes.iter().any(|n|n.options.is_empty())||q["reviewedEffectProtocolContract"].is_object(){return Ok(Value::Null);}
 let mut child=b.investigation_slice(4)?;let result=acquire(q,objective,root,graph,nodes,catalog,&mut child,c);b.settle_investigation(&child)?;result
}
