//! Acquire a missing executable application component over intermediate
//! concepts produced by actual original source, rather than forcing every
//! unknown mechanism to learn directly from the raw public input. Original
//! project examples provide only the desired output. The intermediate values
//! and their types are acquired independently from owned source behaviors at
//! those exact public inputs, before constructing the new mechanism.
use super::*;
#[path="requirement_graph_recursive_source_roles.rs"] mod reachable;

type R<T>=Result<T,String>;
#[derive(Clone)]struct Witness{
 node:usize,identity:String,root:String,entry:Value,closure:Value,shape:Value,
 arguments:Vec<Value>,outputs:Vec<Value>,receipts:Vec<Value>,lineage:BTreeMap<usize,String>,chain_plan:Value,
}
#[derive(Clone)]struct Projection{producer:usize,identity:String,path:String,shape:Value,role:String,values:Vec<Value>}
fn pinned(q:&Value,node:usize,owned:&Owned,fit:&[Example],b:&mut Budget,c:&AtomicBool)->R<Option<Witness>>{
 let port=&owned.port;let shape=&port.signature["inputProjection"]["shape"];
 let Some(fields)=root_input(shape)else{return Ok(None);};
 let mut args=vec![];let mut values=vec![];let mut receipts=vec![];let mut memo=BTreeMap::<String,(Value,Value)>::new();
 for row in fit{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source latent representation acquisition".into());}
  b.spend(1,1)?;let mut input=serde_json::Map::new();for(k,_)in fields{
   if let Some(value)=row.input.get(k){input.insert(k.clone(),value.clone());}else if !source_projection::record_field_optional(shape,k){return Ok(None);}
  }
  let input=Value::Object(input);if !source_projection::matches_value_shape(shape,&input)?{return Ok(None);}
  let key=input.to_string();let(result,receipt)=if let Some(row)=memo.get(&key){row.clone()}else{
   let observed=match b.run(&port.program,&input,c){Ok(v)=>v,Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>return Ok(None),Err(e)=>return Err(e)};
   let value=observed["output"].clone();if !source_projection::matches_value_shape(&port.signature["returnProjection"]["shape"],&value)?{return Err("E_INTEGRITY: original owned source result violates its declared representation".into());}
   let found=(value,observed["receipt"].clone());memo.insert(key,found.clone());found
  };
  args.push(input);values.push(result);receipts.push(receipt);
 }
 let result=Witness{node,identity:port.program_digest.clone(),root:owned.root.clone(),entry:port.declaration.entry.clone(),closure:port.actual_source_binding["actualSourceClosure"].clone(),shape:port.signature["returnProjection"]["shape"].clone(),arguments:args,outputs:values,receipts,lineage:BTreeMap::from([(node,port.program_digest.clone())]),chain_plan:Value::Null};
 b.memory(&json!({"root":result.root,"originalSourceEntry":result.entry,"arguments":result.arguments,"results":result.outputs,"actualSourceReceipts":result.receipts,"actualSourceRoot":q["sourceRoot"]}))?;Ok(Some(result))
}
fn projections(row:&Witness,fit:&[Example],out:&mut Vec<Projection>,b:&mut Budget,c:&AtomicBool)->R<()>{
 let mut shapes=vec![];let name=row.entry["symbol"].as_str().unwrap_or("source_result");shapes.push((name.to_owned(),String::new(),row.shape.clone()));projected(&row.shape,"","",&mut shapes);
 for(role,path,ty)in shapes{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source latent interface projection".into());}b.spend(1,1)?;
  if !shape_valid(&ty){continue;}
  let Some(values)=row.outputs.iter().map(|v|v.pointer(&path).cloned()).collect::<Option<Vec<_>>>()else{continue;};
  if values.iter().map(Value::to_string).collect::<BTreeSet<_>>().len()<2{continue;}
  if values.iter().any(|v|!source_projection::matches_value_shape(&ty,v).unwrap_or(false)){return Err("E_INTEGRITY: original source latent projection differs from its declared type".into());}
  // An unchanged public value is not a newly acquired computational role.
  if fit[0].input.as_object().into_iter().flatten().any(|(k,_)|fit.iter().zip(&values).all(|(r,v)|r.input.get(k)==Some(v))){continue;}
  out.push(Projection{producer:row.node,identity:row.identity.clone(),path,shape:ty,role,values});
 }
 Ok(())
}
fn report(row:&Witness)->Value{json!({"actualOriginalProducerNode":row.node,"actualOriginalProducerProgramDigest":row.identity,"actualOriginalSourceRoot":row.root,"actualOriginalSourceEntry":row.entry,"actualOriginalSourceClosure":row.closure,"actualOriginalSourceArguments":row.arguments,"actualOriginalSourceResults":row.outputs,"actualOriginalSourceReceipts":row.receipts,"actualExactSourceDependencyAssignments":row.lineage,"actualSourceDependencyChainPlan":row.chain_plan})}
fn key_for(p:&Projection,existing:&BTreeSet<String>)->R<String>{
 if !p.role.is_empty()&&!existing.contains(&p.role){return Ok(p.role.clone());}
 let pin=digest("control.requirement.source-latent-projection",&json!({"producer":p.producer,"identity":p.identity,"path":p.path}))?;let mut key=format!("source_role_{}_{}",p.producer,&pin[..16]);while existing.contains(&key){key.push('_');}Ok(key)
}
fn candidate(q:&Value,objective:&str,root:&str,node:&Node,fields:&BTreeMap<String,usize>,fit:&[Example],producers:&[&Witness],ports:&[(String,source_port_inventory::Port)],b:&mut Budget,c:&AtomicBool)->R<Option<(Mechanism,Value)>>{
 let mut available=Vec::<Projection>::new();for prior in producers{projections(prior,fit,&mut available,b,c)?;}
 if available.is_empty(){return Ok(None);}
 let mut used=fit.iter().flat_map(|r|r.input.as_object().into_iter().flatten().map(|(k,_)|k.clone())).collect::<BTreeSet<_>>();let mut latent=BTreeMap::<String,Projection>::new();
 for p in available{let key=key_for(&p,&used)?;used.insert(key.clone());latent.insert(key,p);}
 let rows=fit.iter().enumerate().map(|(i,row)|{
  let mut input=row.input.as_object().unwrap().clone();for(k,p)in &latent{input.insert(k.clone(),p.values[i].clone());}
  Example{input:Value::Object(input),output:Value::Object(fields.keys().map(|k|(k.clone(),row.output[k].clone())).collect()),span:row.span}
 }).collect::<Vec<_>>();
 let origin=latent.iter().map(|(key,p)|(key,json!({"producerNode":p.producer,"programDigest":p.identity,"outputPath":p.path,"outputShape":p.shape,"actualOriginalProjectedRole":p.role}))).collect::<BTreeMap<_,_>>();
 let exact=digest("control.requirement.original-source-latent-evidence",&json!({"originalObjectiveSha256":hash(objective),"requirement":node.id,"outputs":fields.keys().collect::<Vec<_>>(),"origins":origin,"producerSourceWitnesses":producers.iter().map(|w|report(w)).collect::<Vec<_>>(),"originalDevelopmentObservations":rows.iter().map(|r|json!({"input":r.input,"output":r.output,"span":r.span})).collect::<Vec<_>>() }))?;
 let source_root=format!("{root}:source-latent-role:{}:{}",node.id,&exact[..20]);let mut child=q.clone();child["sourceRoot"]=json!(source_root);child["grant"]["steps"]=json!(b.remaining_steps());child["grant"]["primitiveWork"]=json!(b.remaining_primitive());
 if let Some(o)=child.as_object_mut(){for key in ["nativeRepositorySharedSearchContinuation","crossSourceAbstractionCheckpoint","nativeApplicationRepresentationContinuation","independentEvaluationDocument","nativeApplicationRoleAssignmentContinuation"]{o.remove(key);}}
 let h=super::super::super::super::repository_system_invention::invent_repository_feature(&child,&rows,ports,b,c)?;
 if h["state"]!="native-original-repository-feature-mechanism-frozen"{return Ok(None);}
 let program=h["program"].clone();analysis::pure_closed(&program)?;
 let Some(actual_used)=used_fields(&program)else{return Ok(None);};let selected=actual_used.iter().filter_map(|k|origin.get(k).map(|p|(k.clone(),p.clone()))).collect::<BTreeMap<_,_>>();
 if selected.is_empty(){return Ok(None);}
 let mut input=h["derivedPublicInputInterface"].clone();let Some(in_fields)=input["fields"].as_object_mut()else{return Ok(None);};
 if actual_used.iter().any(|k|!in_fields.contains_key(k)){return Err("E_INTEGRITY: acquired mechanism uses a role outside its inferred interface".into());}
 in_fields.retain(|name,_|actual_used.contains(name));for(k,p)in &selected{in_fields.insert(k.clone(),p["outputShape"].clone());}
 if let Some(optional)=input["optionalFields"].as_array_mut(){optional.retain(|k|k.as_str().is_some_and(|s|actual_used.contains(s)&&!selected.contains_key(s)));}
 let output=h["derivedPublicOutputInterface"].clone();if output["kind"]!="record"||output["fields"].as_object().is_none_or(|f|f.len()!=fields.len()||fields.keys().any(|k|!f.contains_key(k)))||!shape_valid(&output){return Ok(None);}
 let mut actual_rows=Vec::new();for row in &rows{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source latent mechanism replay".into());}
  let typed=Value::Object(row.input.as_object().unwrap().iter().filter(|(k,_)|actual_used.contains(*k)).map(|(k,v)|(k.clone(),v.clone())).collect());
  if !source_projection::matches_value_shape(&input,&typed)?{return Ok(None);}
  let got=match b.run(&program,&typed,c){Ok(v)=>v,Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>return Ok(None),Err(e)=>return Err(e)};
  if got["output"]!=row.output{return Ok(None);}
  actual_rows.push(json!({"originalWholeObjectiveObservationSpan":row.span,"actualExactSourceDerivedComponentInput":typed,"actualOriginalProjectedOutput":row.output,"actualAcquiredComponentOutput":got["output"],"actualNativeReceipt":got["receipt"]}));
 }
 let active_producers=selected.values().filter_map(|v|v["producerNode"].as_u64()).collect::<BTreeSet<_>>();
 let actual_producers=producers.iter().filter(|p|active_producers.contains(&(p.node as u64))).copied().collect::<Vec<_>>();
 let Some(active_lineage)=reachable::joint_lineage(&actual_producers)else{return Ok(None);};let source_rows=actual_producers.iter().map(|p|report(p)).collect::<Vec<_>>();
 let identity=digest("control.requirement-constructed-mechanism",&program)?;let score=380+fields.values().copied().max().unwrap_or(0)+active_producers.len().saturating_mul(20);
 let evidence=json!({"actualOriginalRequirement":node.id,"actualOriginalSourceRange":node.span,"actualOriginalPublicOutputRoles":fields.keys().collect::<Vec<_>>(),"actualOriginalSourceDerivedLatentEvidenceDigest":exact,"actualInventedComponentProgramDigest":identity,"actualReachedOriginalSourceProducerEvidence":source_rows,"actualExactPinnedLatentInputOrigins":selected,"actualExactSourceDependencyAssignments":active_lineage,"actualSourceDerivedDevelopmentReplays":actual_rows,"actualNativeMechanismConstruction":h,"actualOriginalInputRoleHypothesis":input,"actualIndependentOriginalGroupSemanticsEstablished":false,"actualWholeOriginalObjectiveStillRequiresReplay":true});
 let source=json!({"actualSourceDerivedLatentRoleAcquisition":evidence,"actualOriginalSourceRoot":source_root,"nativeProgramDigest":identity,"actualPinnedJointRoleInputOrigins":selected,"actualInputScopeDerivedFromExecutedProgram":true});
 let mechanism=Mechanism{identity,root:source_root,program,input,output,source,score};b.memory(&json!({"actualAcquiredComponent":mechanism.source,"actualProgram":mechanism.program}))?;Ok(Some((mechanism,evidence)))
}
/// A source-root candidate can contribute any number of actual intermediate
/// typed values. The finite work grant schedules search over alternatives;
/// it does not restrict the number of source stages in an intended graph.
fn study(q:&Value,objective:&str,root:&str,graph:&Value,nodes:&[Node],fit:&[Example],catalog:&[Owned],owners:&BTreeMap<String,Vec<(usize,usize)>>,b:&mut Budget,c:&AtomicBool)->R<(Vec<(usize,Mechanism)>,Vec<Value>)>{
 let edges=graph_edges(graph);let mut targets=BTreeMap::<usize,BTreeMap<String,usize>>::new();for(field,owners)in owners{let mut ranked=owners.clone();ranked.sort_by_key(|(i,s)|(std::cmp::Reverse(*s),*i));if let Some((i,score))=ranked.first(){if !ranked.get(1).is_some_and(|r|r.1==*score){targets.entry(*i).or_default().insert(field.clone(),*score);}}}
 let missing=targets.keys().copied().collect::<BTreeSet<_>>();let mut chain_budget=b.investigation_slice(2)?;let discovered=reachable::discover(q,objective,root,graph,nodes,fit,catalog,&missing,&mut chain_budget,c);b.settle_investigation(&chain_budget)?;
 let (mut source_witnesses,chain_mechanisms,chain_report)=match discovered{Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>(vec![],vec![],json!({"actualOriginalSourceChainReachability":{"actualSearchPending":e,"actualSourceChainSearchComplete":false}})),Err(e)=>return Err(e)};
 let mut out=vec![chain_report];let mut additions=vec![];let mut seen=BTreeSet::new();let mut resident_candidates=0u64;
 // Preserve the established direct public-source acquisition whenever a
 // source-specific checked role wrapper could not be materialized. It is
 // still exact original source, not a result inferred from the same labels.
 let mut legacy_budget=b.investigation_slice(4)?;let legacy=(||->R<()>{let mut resident=0u64;'original:for(j,source)in nodes.iter().enumerate(){if !missing.iter().any(|i|*i!=j&&relation_possible(nodes,j,*i,&edges)){continue;}for option in &source.options{let Some(owned)=catalog.iter().find(|o|o.root==option.root&&o.port.program_digest==option.identity&&o.port.program==option.program)else{continue;};if source_witnesses.iter().any(|w|w.node==j&&w.root==owned.root&&(w.identity==owned.port.program_digest||w.lineage.len()==1&&w.chain_plan["actualOriginalReviewedSourceProgramDigest"]==owned.port.program_digest)){continue;}
  match pinned(q,j,owned,fit,&mut legacy_budget,c){Ok(Some(w))=>{let extent=super::super::super::super::resident_bytes(&report(&w))?.saturating_mul(2);if resident.saturating_add(extent)>legacy_budget.memory_limit()/8{out.push(json!({"actualDirectOriginalSourceWitnessFallbackMemoryPending":true}));break 'original;}resident=resident.saturating_add(extent);source_witnesses.push(w);},Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{out.push(json!({"actualDirectOriginalSourceWitnessFallbackPending":e}));break 'original;},Err(e)=>return Err(e)}
 }}Ok(())})();b.settle_investigation(&legacy_budget)?;legacy?;
 'targets:for(i,fields)in targets{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: source derived missing application mechanism".into());}
  let mut alternatives=BTreeMap::<usize,Vec<&Witness>>::new();for witness in &source_witnesses{let j=witness.node;if i!=j&&!witness.lineage.contains_key(&i)&&relation_possible(nodes,j,i,&edges){alternatives.entry(j).or_default().push(witness);}}
  let mut sources=alternatives.into_values().filter(|v|!v.is_empty()).collect::<Vec<_>>();for v in &mut sources{v.sort_by_key(|w|(std::cmp::Reverse(w.lineage.len()),w.identity.clone()));}if sources.is_empty(){continue;}
  let mut related=fields.keys().flat_map(|k|words(k)).collect::<BTreeSet<_>>();let req=graph["originalRequirementNodes"].as_array().into_iter().flatten().find(|r|r["sourceClauseId"]==nodes[i].id);if let Some(req)=req{related.extend(names(req,graph,objective));}
  let mut donors=catalog.iter().map(|o|(words(o.port.declaration.entry["symbol"].as_str().unwrap_or("")).intersection(&related).count(),o)).filter(|(score,_)|*score>0).collect::<Vec<_>>();donors.sort_by_key(|(s,o)|(std::cmp::Reverse(*s),o.root.clone(),o.port.declaration.name.clone()));let mut ports=vec![];let mut resident=0u64;for(_,o)in donors{let estimate=super::super::super::super::resident_bytes(&o.port.program)?.saturating_mul(2);if resident.saturating_add(estimate)>b.memory_limit()/8{break;}resident=resident.saturating_add(estimate);ports.push((o.root.clone(),o.port.clone()));}
  // Start with a joint set (one exact producer alternative from every
  // related original stage); enumerate alternative assignments lazily,
  // including smaller subsets. No arrangement imports held output labels.
  let mut positions=vec![1usize;sources.len()];let mut first=true;let mut tried=BTreeSet::new();
  loop{
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source-role acquisition alternatives".into());}
   if b.spend(1,1).is_err(){out.push(json!({"actualOriginalRequirement":nodes[i].id,"actualLatentRoleAcquisitionSearchPending":true,"actualSourceStageAlternativeCounts":sources.iter().map(Vec::len).collect::<Vec<_>>(),"actualRemainingMixedRadixAssignment":positions}));break 'targets;}
   let selected=positions.iter().enumerate().filter_map(|(n,j)|j.checked_sub(1).map(|j|sources[n][j])).collect::<Vec<_>>();
   if !selected.is_empty()&&reachable::joint_lineage(&selected).is_some()&&tried.insert(positions.clone()){
    match candidate(q,objective,root,&nodes[i],&fields,fit,&selected,&ports,b,c){
     Ok(Some((m,e)))=>{let identity=digest("control.requirement.latent-role-candidate-selection",&json!({"mechanism":m.identity,"sourcePins":m.source["actualPinnedJointRoleInputOrigins"]}))?;if seen.insert(identity){let extent=super::super::super::super::resident_bytes(&json!({"program":m.program,"source":m.source,"evidence":e}))?.saturating_mul(2);if resident_candidates.saturating_add(extent)>b.memory_limit()/8{out.push(json!({"actualOriginalRequirement":nodes[i].id,"actualLatentRoleCandidateMemoryPending":true,"actualRemainingMixedRadixAssignment":positions}));break 'targets;}resident_candidates=resident_candidates.saturating_add(extent);additions.push((i,m));out.push(e);}},
     Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{out.push(json!({"actualOriginalRequirement":nodes[i].id,"actualLatentRoleAcquisitionSearchPending":e,"actualRemainingMixedRadixAssignment":positions}));break 'targets;},Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")=>return Err(e),Err(e)=>out.push(json!({"actualOriginalRequirement":nodes[i].id,"actualOriginalSourceLatentRoleCandidateUnresolved":e}))
    }
   }
   if first{positions.fill(0);first=false;}
   let mut at=0;while at<positions.len(){positions[at]+=1;if positions[at]<=sources[at].len(){break;}positions[at]=0;at+=1;}if at==positions.len(){break;}
  }
 }
 // Publish only original source-chain alternatives actually bound by a
 // constructed missing-role component. All other reached chains remain
 // observations, not mandatory stages of the proposed application.
 let mut required=BTreeSet::<(usize,String)>::new();for (_,m) in &additions{if let Some(lineage)=m.source["actualSourceDerivedLatentRoleAcquisition"]["actualExactSourceDependencyAssignments"].as_object(){for(n,id)in lineage{let i=n.parse::<usize>().map_err(|_|"E_INTEGRITY: acquired source dependency index")?;let id=id.as_str().ok_or("E_INTEGRITY: acquired source dependency identity")?;required.insert((i,id.to_owned()));}}}
 let mut retained=chain_mechanisms.into_iter().filter(|(i,m)|required.contains(&(*i,m.identity.clone()))).collect::<Vec<_>>();retained.extend(additions);Ok((retained,out))
}
pub(super) fn discover(q:&Value,objective:&str,root:&str,graph:&Value,nodes:&mut[Node],fit:&[Example],catalog:&[Owned],owners:&BTreeMap<String,Vec<(usize,usize)>>,b:&mut Budget,c:&AtomicBool)->R<Vec<Value>>{
 if owners.is_empty(){return Ok(vec![]);}let mut child=b.investigation_slice(4)?;let actual=study(q,objective,root,graph,nodes,fit,catalog,owners,&mut child,c);b.settle_investigation(&child)?;
 let (additions,report)=actual?;for(i,m)in additions{nodes[i].options.push(m);}Ok(report)
}
