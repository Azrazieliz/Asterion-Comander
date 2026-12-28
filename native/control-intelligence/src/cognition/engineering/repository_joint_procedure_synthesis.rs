//! Independently discover an interacting computational graph from original
//! repository fit trajectories. Generated intermediate values are executable
//! source calls or previously synthesized procedures, never hidden expected
//! values at runtime. Final whole-program replay is the construction boundary;
//! independently authored target evaluation remains in the outer project.
use super::*;
#[path="repository_producer_derivation_portfolio.rs"]mod derivation_portfolio;
#[path="repository_producer_continuation.rs"]mod producer_continuation;
#[derive(Clone)]
struct Stage{role:String,expression:Value,values:Vec<Value>,sources:BTreeSet<usize>,evidence:Value}
fn input_path(path:&str)->Value{json!({"op":"input","path":path})}
fn variable(name:&str)->Value{json!({"op":"var","name":name})}
fn path_inventory(v:&Value,path:&str,rows:&mut Vec<String>){rows.push(path.into());if let Some(o)=v.as_object(){for(k,value)in o{path_inventory(value,&format!("{path}/{}",escape(k)),rows);}}}
fn terminal_name(path:&str)->String{path.rsplit('/').next().unwrap_or("").replace("~1","/").replace("~0","~")}
fn linked_functions(sources:&BTreeSet<usize>,donors:&[Donor])->Result<BTreeMap<String,Value>,String>{let mut defs=BTreeMap::new();for i in sources{for(k,v)in &donors[*i].link{if defs.insert(k.clone(),v.clone()).is_some_and(|old|old!=*v){return Err("E_INTEGRITY: joint procedure source callable namespace collision".into());}}}Ok(defs)}
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]
struct ProducerPort{stage:Option<usize>,path:String,name:String}
impl ProducerPort{
 fn read<'a>(&self,row:usize,input:&'a[Value],stages:&'a[Stage])->Option<&'a Value>{(match self.stage{None=>input.get(row)?,Some(i)=>stages.get(i)?.values.get(row)?}).pointer(&self.path)}
 fn expression(&self,stages:&[Stage])->Value{match self.stage{None=>input_path(&self.path),Some(i)=>{let root=variable(&stages[i].role);if self.path.is_empty(){root}else{json!({"op":"get","value":root,"path":self.path})}}}}
 fn evidence(&self,stages:&[Stage])->Value{json!({"actualOriginalInput":self.stage.is_none(),"actualOriginalProducerRole":self.stage.map(|i|stages[i].role.clone()),"actualOriginalValueProjection":self.path,"actualSourcePortName":self.name})}
}
struct BindingFrontier{donor:usize,domains:Vec<Vec<ProducerPort>>,indices:Vec<usize>,exhausted:bool}
impl BindingFrontier{
 fn next(&mut self)->Option<Vec<ProducerPort>>{if self.exhausted{return None;}let choice=self.domains.iter().zip(&self.indices).map(|(p,j)|p[*j].clone()).collect::<Vec<_>>();let mut carry=true;for(d,i)in self.domains.iter().zip(self.indices.iter_mut()).rev(){*i+=1;if *i<d.len(){carry=false;break;}*i=0;}if carry{self.exhausted=true;}Some(choice)}
}
/// Discover a closure of executable producers from original observations;
/// an unseen mechanism can take the outputs of previously discovered ones,
/// not just original public input. Search actual typed argument-role
/// alternatives fairly across source owners rather than selecting the first
/// similarly named source function. No expected output enters this closure.
fn source_stages(inputs:&[Value],donors:&[Donor],q:&Value,b:&mut Budget,c:&AtomicBool)->Result<(Vec<Stage>,Value),String>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20)/8;let native_limit=q["grant"]["steps"].as_u64().unwrap_or(100000)/2;let primitive_limit=q["grant"]["primitiveWork"].as_u64().unwrap_or(10_000_000)/2;
 let mut rows:Vec<Stage>=vec![];let mut resident=0u64;let mut tried=BTreeSet::<(usize,Vec<ProducerPort>)>::new();let mut equivalent=BTreeMap::<usize,Vec<Value>>::new();let mut exact_observations=BTreeMap::<(usize,String),(Vec<Value>,Vec<Value>)>::new();let mut reused_observations=0u64;let mut observation_cache_bytes=0u64;let mut typed_cache=BTreeMap::<(String,ProducerPort),bool>::new();let mut round=0u64;let mut reason="complete";let mut open=0usize;let mut old_extent=0usize;let mut attempted=0u64;
 let mut resumed=false;let mut resume_evidence=Value::Null;if let Some(restored)=producer_continuation::restore(inputs,donors,q,memory,b,c)?{resumed=true;resume_evidence=restored.evidence;rows=restored.stages;resident=restored.resident;tried=restored.tried;if restored.pending{return Ok((rows,json!({"actualNativeSourceProcedureClosureRounds":0,"actualSourceProcedureBindingFrontierComplete":false,"actualSourceProcedureBindingFrontierPendingReason":"renewed-grant-needed-to-reobserve-original-structural-stages","actualOriginalStructuralResumeEvidence":resume_evidence,"actualSourceStageReobservationPending":true,"nativeRepositoryJointSearchContinuation":restored.original_cursor,"actualFitExpectedOutputsUsedDuringProducerDiscovery":false})));}}
 let mut input_paths=vec![];path_inventory(&inputs[0],"",&mut input_paths);let initial_ports=input_paths.iter().map(|p|ProducerPort{stage:None,path:p.clone(),name:terminal_name(p)}).collect::<Vec<_>>();
 'rounds:loop{
  let receipt=b.receipt();if receipt["nativeSteps"].as_u64().unwrap_or(0)>=native_limit||receipt["nativePrimitiveWork"].as_u64().unwrap_or(0)>=primitive_limit{reason="renewable-source-execution-work-grant";break;}
  let stage_extent=rows.len();let mut ports=initial_ports.clone();
  for(i,s)in rows.iter().enumerate(){let mut paths=vec![];path_inventory(&s.values[0],"",&mut paths);for p in paths{let name=if p.is_empty(){s.evidence["actualOriginalSourceProcedure"].as_str().unwrap_or(&s.role).to_owned()}else{terminal_name(&p)};ports.push(ProducerPort{stage:Some(i),path:p,name});}}
  let mut queues=vec![];
  for(i,d)in donors.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source producer closure".into());}let mut domains=vec![];
   for(name,ty)in &d.names{let shape_key=ty.to_string();let mut choices=vec![];for p in &ports{let key=(shape_key.clone(),p.clone());let admissible=if let Some(v)=typed_cache.get(&key){*v}else{
      let work=inputs.len()as u64;let spent=b.receipt();if spent["nativePrimitiveWork"].as_u64().unwrap_or(0).saturating_add(work)>primitive_limit||spent["nativeSteps"].as_u64().unwrap_or(0)>=native_limit{reason="renewable-producer-domain-screening-grant";open=donors.len().saturating_sub(i);break 'rounds;}
      let bytes=(key.0.len()+p.name.len()+p.path.len()+96)as u64;if resident.saturating_add(bytes)>memory{reason="renewable-producer-domain-cache-memory-grant";open=donors.len().saturating_sub(i);break 'rounds;}resident+=bytes;b.spend(1,work)?;
      let known=inputs.iter().enumerate().all(|(j,_)|p.read(j,inputs,&rows).is_some_and(|v|source_projection::matches_value_shape(ty,v).unwrap_or(false)));typed_cache.insert(key,known);known};if admissible{choices.push(p.clone());}}

    choices.sort_by_key(|p|(p.name!=*name,p.stage.is_some(),p.path.len(),p.stage,p.path.clone()));if choices.is_empty(){break;}domains.push(choices);}
   if domains.len()==d.names.len(){queues.push(BindingFrontier{donor:i,indices:vec![0;domains.len()],domains,exhausted:false});}
  }
  let queue_bytes=queues.iter().flat_map(|f|f.domains.iter()).flat_map(|v|v.iter()).map(|p|(p.name.len()+p.path.len()+96)as u64).sum::<u64>();
  if resident.saturating_add(queue_bytes)>memory{reason="renewable-producer-domain-memory-grant";open=queues.len();break;}
  let mut novel=false;let queue_extent=queues.len();
  loop{
   let mut progressed=false;
   for frontier in &mut queues{
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: joint source producer frontier".into());}
    let spent=b.receipt();if spent["nativeSteps"].as_u64().unwrap_or(0)>=native_limit||spent["nativePrimitiveWork"].as_u64().unwrap_or(0)>=primitive_limit{reason="renewable-source-execution-work-grant";open=queue_extent;break 'rounds;}
    let Some(choice)=frontier.next()else{continue;};progressed=true;b.spend(1,1)?;let i=frontier.donor;let d=&donors[i];if round>0&&!choice.iter().any(|p|p.stage.is_some_and(|j|j>=old_extent)){continue;}
    if !tried.insert((i,choice.clone())){continue;}
    attempted+=1;
    let choice_bytes=choice.iter().map(|p|(p.path.len()+p.name.len()+96)as u64).sum::<u64>();resident=resident.saturating_add(choice_bytes+64);if resident.saturating_add(queue_bytes)>memory{tried.remove(&(i,choice.clone()));reason="renewable-producer-binding-memory-grant";open=queue_extent;break 'rounds;}
    let operands=d.names.iter().zip(&choice).map(|((name,_),p)|(name.clone(),p.expression(&rows))).collect::<BTreeMap<_,_>>();
    let expression=json!({"op":"call","name":d.entry,"args":[{"op":"record","fields":operands}]});
    // Execute the exact original called procedure on realized argument values.
    // Runtime candidates retain producer references, not these fit row values.
    let actual_args=inputs.iter().enumerate().map(|(j,_)|Some(Value::Object(d.names.iter().zip(&choice).map(|((k,_),p)|Some((k.clone(),p.read(j,inputs,&rows)?.clone()))).collect::<Option<serde_json::Map<String,Value>>>()?))).collect::<Option<Vec<_>>>();let Some(actual_args)=actual_args else{continue;};let key=(i,json!(actual_args).to_string());let mut reused=false;
    let (values,receipts)=if let Some((values,receipts))=exact_observations.get(&key){reused=true;reused_observations=reused_observations.saturating_add(inputs.len()as u64);(values.clone(),receipts.clone())}else{let direct=program(json!({"op":"call","name":d.entry,"args":[{"op":"input","path":""}]}),&d.link);let mut values=vec![];let mut receipts=vec![];
     for args in &actual_args{match b.run(&direct,args,c){Ok(actual)=>{if !source_projection::matches_value_shape(&d.return_shape,&actual["output"]).unwrap_or(false){break;}values.push(actual["output"].clone());receipts.push(actual["receipt"].clone());},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)if e.starts_with("E_RESOURCE")=>{tried.remove(&(i,choice.clone()));reason="renewable-source-execution-work-grant";open=queue_extent;break 'rounds;},Err(_)=>break}}
     if values.len()!=inputs.len(){continue;}let size=key.1.len()as u64+json!(values).to_string().len()as u64+json!(receipts).to_string().len()as u64+128;if observation_cache_bytes.saturating_add(size)<=memory/4&&resident.saturating_add(queue_bytes).saturating_add(size)<=memory{observation_cache_bytes+=size;resident+=size;exact_observations.insert(key,(values.clone(),receipts.clone()));}(values,receipts)};
    if values.len()!=inputs.len(){continue;}
    let argument_paths=d.names.iter().zip(&choice).map(|((name,_),p)|(name.clone(),p.evidence(&rows))).collect::<BTreeMap<_,_>>();
    let mut sources=BTreeSet::from([i]);let dependencies=choice.iter().filter_map(|p|p.stage).collect::<BTreeSet<_>>();for j in &dependencies{sources.extend(rows[*j].sources.iter().copied());}
    if dependencies.iter().any(|j|rows[*j].values==values){continue;}
    if let Some((j,prior))=rows.iter().enumerate().find(|(_,r)|r.values==values&&r.sources==sources){
      // A repeated observed trace is not proof of semantic equivalence.
      // Keep exact alternative derivation evidence without allowing it to
      // exhaust the expanding representation closure with identity cycles.
      if prior.expression!=expression{let item=json!({"actualCompetingProducerExpression":expression,"actualOriginalSourceProgramDigest":d.pin,"actualOriginalTypedArgumentBindings":argument_paths,"observedTraceEqualOnFitOnly":true,"actualOriginalSourceExecutionReceipts":receipts,"actualExactOriginalArgumentTrajectoryObservationReused":reused,"actualOriginalProducerStructuralBinding":producer_continuation::structural_binding(i,&choice,d)});let bytes=item.to_string().len()as u64;if resident.saturating_add(bytes).saturating_add(queue_bytes)<=memory{resident+=bytes;equivalent.entry(j).or_default().push(item);}else{tried.remove(&(i,choice.clone()));reason="renewable-producer-competing-derivation-memory-grant";open=queue_extent;break 'rounds;}}
      continue;
    }
    let evidence=json!({"actualOriginalSourceRoot":d.root,"actualOriginalSourceProcedure":d.symbol,"actualOriginalProgramDigest":d.pin,"actualSourceArgumentRoleBindings":argument_paths,"actualDependentProducerRoles":dependencies.iter().map(|j|rows[*j].role.clone()).collect::<Vec<_>>(),"actualOriginalSourceExecutionReceipts":receipts,"actualExactOriginalArgumentTrajectoryObservationReused":reused,"actualOriginalProducerStructuralBinding":producer_continuation::structural_binding(i,&choice,d),"actualIntermediateValuesObservedFromNativeSourceExecution":true,"actualOriginalRequiredRoleMeaningEstablished":false});
    let size=serde_json::to_vec(&values).map_err(|e|e.to_string())?.len()as u64+expression.to_string().len()as u64+evidence.to_string().len()as u64;
    if resident.saturating_add(size).saturating_add(queue_bytes)>memory{tried.remove(&(i,choice.clone()));reason="renewable-producer-trace-memory-grant";open=queue_extent;break 'rounds;}
    resident+=size;let serial=rows.len();rows.push(Stage{role:format!("original_source_stage_{serial}"),expression,values,sources,evidence});novel=true;
   }
   if !progressed{break;}
  }
  if !novel{break;}old_extent=stage_extent;round+=1;
 }
 for(i,alternatives)in equivalent{let slot=&mut rows[i].evidence["actualOriginalObservedTraceCompetingDerivations"];if slot.is_null(){*slot=json!([]);}slot.as_array_mut().ok_or("E_INVARIANT: original source competing derivations")?.extend(alternatives);}
 let cursor=if reason=="complete"{Value::Null}else{producer_continuation::encode(&rows,&tried,inputs,donors,q)?};
 Ok((rows,json!({"actualNativeSourceProcedureClosureRounds":round+1,"actualDistinctOriginalSourceArgumentBindingsAttempted":attempted,"actualSourceProcedureBindingFrontierComplete":reason=="complete"&&!resumed,"actualRetainedStructuralFrontierExhausted":reason=="complete","actualSourceProcedureBindingFrontierPendingReason":reason,"actualOriginalStructuralResumeEvidence":resume_evidence,"nativeRepositoryJointSearchContinuation":cursor,"actualOpenSourceProducerDomainCount":open,"actualProducerClosureResidentEstimateBytes":resident,"actualCachedTypedProducerPortQualifications":typed_cache.len(),"actualExactOriginalArgumentTrajectoryObservationsReused":reused_observations,"actualExactObservationCacheResidentBytes":observation_cache_bytes,"actualFitExpectedOutputsUsedDuringProducerDiscovery":false})))
}
fn augmented(inputs:&[Value],stages:&[Stage])->Vec<Value>{inputs.iter().enumerate().map(|(i,input)|json!({"originalInput":input,"derivedRoles":stages.iter().map(|s|(s.role.clone(),s.values[i].clone())).collect::<BTreeMap<_,_>>() })).collect()}
fn used_roles(node:&Value,out:&mut BTreeSet<String>){if node["op"]=="const"{return;}if node["op"]=="input"{if let Some(p)=node["path"].as_str(){if p.is_empty()||p=="/derivedRoles"{out.insert("*".into());}else if let Some(t)=p.strip_prefix("/derivedRoles/"){out.insert(t.split('/').next().unwrap_or("").replace("~1","/").replace("~0","~"));}}}match node{Value::Object(o)=>for v in o.values(){used_roles(v,out)},Value::Array(a)=>for v in a{used_roles(v,out)},_=>{}}}
fn rebase(node:&Value,allowed:&BTreeSet<String>)->Result<Value,String>{if node["op"]=="const"{return Ok(node.clone());}if node["op"]=="input"{let path=node["path"].as_str().unwrap_or("");if path=="/originalInput"{return Ok(input_path(""));}if let Some(t)=path.strip_prefix("/originalInput/"){return Ok(input_path(&format!("/{t}")));}if let Some(t)=path.strip_prefix("/derivedRoles/"){let (head,rest)=t.split_once('/').map_or((t,None),|(a,b)|(a,Some(b)));let name=head.replace("~1","/").replace("~0","~");if !allowed.contains(&name){return Err("E_INTEGRITY: invented procedure dependency was not produced".into());}let v=variable(&name);return Ok(if let Some(p)=rest{json!({"op":"get","value":v,"path":format!("/{p}")})}else{v});}let role_record=json!({"op":"record","fields":allowed.iter().map(|n|(n.clone(),variable(n))).collect::<BTreeMap<_,_>>()});if path=="/derivedRoles"{return Ok(role_record);}if path.is_empty(){return Ok(json!({"op":"record","fields":{"originalInput":input_path(""),"derivedRoles":role_record}}));}return Err("E_INTEGRITY: invented procedure input projection unknown".into());}Ok(match node{Value::Object(o)=>Value::Object(o.iter().map(|(k,v)|Ok((k.clone(),rebase(v,allowed)?))).collect::<Result<serde_json::Map<String,Value>,String>>()?),Value::Array(a)=>Value::Array(a.iter().map(|x|rebase(x,allowed)).collect::<Result<Vec<_>,_>>()?),_=>node.clone()})}
pub(super) fn discover(inputs:&[Value],outputs:&[Value],donors:&[Donor],q:&Value,objective:&str,b:&mut Budget,c:&AtomicBool,report:&mut Value)->Result<Option<Term>,String>{
 let Some(fields)=shape(outputs)["fields"].as_object().cloned()else{return Ok(None);};if fields.len()<2||inputs.is_empty()||inputs.len()!=outputs.len(){return Ok(None);}
 let total_steps=q["grant"]["steps"].as_u64().unwrap_or(100000);let total_work=q["grant"]["primitiveWork"].as_u64().unwrap_or(10000000);let start=b.receipt();let steps=total_steps.saturating_sub(start["nativeSteps"].as_u64().unwrap_or(0))/3;let primitive=total_work.saturating_sub(start["nativePrimitiveWork"].as_u64().unwrap_or(0))/3;if steps<512||primitive<16384{return Ok(None);}
 let mut task=q.clone();task["grant"]["steps"]=json!(steps);task["grant"]["primitiveWork"]=json!(primitive);let mut child=Budget::new(&task)?;let result=(||->Result<Option<Term>,String>{
 let (mut stages,closure_evidence)=source_stages(inputs,donors,&task,&mut child,c)?;*report=closure_evidence.clone();if closure_evidence["actualSourceStageReobservationPending"]==true{return Ok(None);}let mut pending=fields.keys().cloned().collect::<BTreeSet<_>>();let mut output_bindings=BTreeMap::new();let mut role_serial=0usize;let mut edges=Vec::new();while !pending.is_empty(){let mut progressed=false;let mut ordered=pending.iter().cloned().collect::<Vec<_>>();ordered.sort_by_key(|name|(std::cmp::Reverse(stages.iter().filter(|s|s.values.iter().zip(outputs).all(|(v,o)|v==&o[name])).count()),name.clone()));for name in ordered{
  let local_input=augmented(inputs,&stages);let expected=outputs.iter().map(|r|r[&name].clone()).collect::<Vec<_>>();let role=format!("invented_output_stage_{role_serial}");let allowed=stages.iter().map(|s|s.role.clone()).collect::<BTreeSet<_>>();let exact=stages.iter().filter(|s|s.values==expected).collect::<Vec<_>>();
  let term=if exact.len()==1{let predecessor=exact[0];Some(Term{code:input_path(&format!("/derivedRoles/{}",escape(&predecessor.role))),values:expected.clone(),cost:1,sources:BTreeSet::new(),description:json!({"actualExistingComputedRole":predecessor.role}),ambiguous:false,alternatives:vec![]})}else{let mut local=task.clone();let current=child.receipt();let left=steps.saturating_sub(current["nativeSteps"].as_u64().unwrap_or(0));local["grant"]["maxSharedTypedSynthesisSteps"]=json!((left/((pending.len()as u64).max(1)*4)).max(128));super::search_direct(&local_input,&expected,donors,&local,&format!("{objective}\nCompute the original output role {name} from the original input and previously constructed executable roles."),&mut child,c)?};
  let Some(term)=term.filter(|t|!t.ambiguous)else{continue;};let mut dependencies=BTreeSet::new();used_roles(&term.code,&mut dependencies);if dependencies.remove("*"){dependencies.extend(allowed.iter().cloned());}if !dependencies.is_subset(&allowed){return Err("E_INTEGRITY: invented output dependency outside constructed graph".into());}let expression=rebase(&term.code,&allowed)?;edges.push(json!({"actualProducedRole":role,"actualOriginalOutputRole":name,"actualConsumedProducerRoles":dependencies,"actualNativeProcedureDerivation":term.description}));output_bindings.insert(name.clone(),role.clone());stages.push(Stage{role,expression,values:expected,sources:term.sources,evidence:term.description});role_serial+=1;pending.remove(&name);progressed=true;}
  if !progressed{return Ok(None);}
 }
 // Eliminate unused observed donor traces; retain only the executable
 // transitive graph selected by independently synthesized role expressions.
 let mut required=output_bindings.values().cloned().collect::<BTreeSet<_>>();for stage in stages.iter().rev(){if required.contains(&stage.role){fn vars(v:&Value,out:&mut BTreeSet<String>){if v["op"]=="const"{return;}if v["op"]=="var"{if let Some(n)=v["name"].as_str(){out.insert(n.into());}}match v{Value::Object(o)=>for x in o.values(){vars(x,out)},Value::Array(a)=>for x in a{vars(x,out)},_=>{}}}vars(&stage.expression,&mut required);}}
 let selected=stages.iter().filter(|s|required.contains(&s.role)).collect::<Vec<_>>();let sources=selected.iter().flat_map(|s|s.sources.iter().copied()).collect::<BTreeSet<_>>();let expression=json!({"op":"let","bindings":selected.iter().map(|s|json!({"name":s.role,"value":s.expression})).collect::<Vec<_>>(),"body":{"op":"record","fields":output_bindings.iter().map(|(k,r)|(k.clone(),variable(r))).collect::<BTreeMap<_,_>>()}});let p=program(expression.clone(),&linked_functions(&sources,donors)?);analysis::pure_closed(&p)?;let mut receipts=vec![];for(input,expected)in inputs.iter().zip(outputs){let actual=child.run(&p,input,c)?;if &actual["output"]!=expected{return Ok(None);}receipts.push(actual["receipt"].clone());}let portfolio=derivation_portfolio::acquire(&stages,&output_bindings,&expression,donors,q,&mut child,c)?;let mut sources=sources;sources.extend(portfolio.sources);let ambiguous=portfolio.unresolved||!portfolio.alternatives.is_empty();Ok(Some(Term{code:expression,values:outputs.to_vec(),cost:selected.len()+edges.len(),sources,description:json!({"inventedIntrinsicMechanism":"joint native executable source-procedure dependency discovery","actualNativeSourceProcedureClosureDiscovery":closure_evidence,"actualChosenProcedureRoles":selected.iter().map(|s|json!({"role":s.role,"candidateProgram":s.expression,"actualOriginalEvidence":s.evidence})).collect::<Vec<_>>(),"actualOriginalOutputDependencyEdges":edges,"actualWholeComposedOriginalFitReplay":receipts,"actualOriginalExecutableDerivationPortfolio":portfolio.evidence,"actualRuntimeUsesExpectedOutputValues":false,"actualIndependentOriginalTargetEvidenceStillRequired":true}),ambiguous,alternatives:portfolio.alternatives}))
 })();let consumed=child.receipt();b.spend(consumed["nativeSteps"].as_u64().unwrap_or(0),consumed["nativePrimitiveWork"].as_u64().unwrap_or(0))?;match result{Err(e)if e.starts_with("E_RESOURCE")=>Ok(None),other=>other}
}
