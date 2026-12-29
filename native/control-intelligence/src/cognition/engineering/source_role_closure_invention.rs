//! Discover new interconnected mechanisms by closing missing named typed
//! consumer demands over the actual reviewed source operator corpus. This is
//! an AND/OR computation graph: an operation is available only when ALL its
//! original typed argument demands have concrete producer derivations. The
//! result is a new executable consumer implementation, not a guessed alias
//! or another application-domain generator. Exact source-only execution
//! evidence qualifies the composition machinery, not the owner's intent.
use super::*;
use std::sync::Arc;

type R<T>=Result<T,String>;
#[derive(Clone)]struct Term{role:String,shape:Value,cost:u64,identity:String,body:Body}
#[derive(Clone)]enum Body{Formal{path:String,producer:usize,identity:String},Call{operator:usize,path:String,arguments:BTreeMap<String,Arc<Term>>}}
#[derive(Clone)]struct Operator{catalog:usize,identity:String,input:Value,projections:Vec<(String,String,Value)>}
fn pin(v:&Value)->R<String>{digest("control.source-role-closure.term",v)}
fn compatible(a:&Value,z:&Value)->bool{a["kind"]!="any"&&z["kind"]!="any"&&control_source_compiler::value_projection::implies(a,z).unwrap_or(false)}
fn projection(s:&Value,p:&str,name:&str,out:&mut Vec<(String,String,Value)>,b:&mut Budget,c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source role closure inventory".into());}b.spend(1,1)?;if !name.is_empty()&&s["kind"]!="any"{out.push((name.into(),p.into(),s.clone()));}for(k,t)in control_source_compiler::value_projection::guaranteed_fields(s)?{projection(&t,&format!("{p}/{}",esc(&k)),&k,out,b,c)?;}Ok(())}
fn inventory(catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->R<Vec<Operator>>{let mut result=vec![];for(i,o)in catalog.iter().enumerate(){let p=&o.port;let input=&p.signature["inputProjection"]["shape"];let output=&p.signature["returnProjection"]["shape"];let Some(fields)=root_input(input)else{continue;};if fields.is_empty()||fields.keys().any(|k|source_projection::record_field_optional(input,k))||!shape_valid(output)||analysis::pure_closed(&p.program).is_err(){continue;}let mut rows=vec![];let name=p.declaration.entry["symbol"].as_str().unwrap_or("");projection(output,"",name,&mut rows,b,c)?;if rows.is_empty(){continue;}result.push(Operator{catalog:i,identity:p.program_digest.clone(),input:input.clone(),projections:rows});}Ok(result)}
#[derive(Default)]struct Table{rows:BTreeMap<String,BTreeMap<String,Vec<Arc<Term>>>>,resident:u64}
impl Table{
 fn insert(&mut self,t:Term,memory:u64)->R<bool>{let shape=t.shape.to_string();let choices=self.rows.entry(t.role.clone()).or_default().entry(shape).or_default();if choices.first().is_some_and(|x|x.cost<t.cost)||choices.iter().any(|x|x.identity==t.identity){return Ok(false);}if choices.first().is_some_and(|x|x.cost>t.cost){choices.clear();}let t=Arc::new(t);let size=estimate(&t);if self.resident.saturating_add(size)>memory{return Err("E_RESOURCE: native source role closure frontier memory".into());}self.resident+=size;choices.push(t);choices.sort_by(|a,z|a.identity.cmp(&z.identity));Ok(true)}
 fn demand(&self,name:&str,shape:&Value)->Vec<Arc<Term>>{let mut candidates=self.rows.get(name).into_iter().flat_map(|x|x.values()).flatten().filter(|x|compatible(&x.shape,shape)).cloned().collect::<Vec<_>>();let min=candidates.iter().map(|t|t.cost).min();candidates.retain(|t|Some(t.cost)==min);candidates.sort_by(|a,z|a.identity.cmp(&z.identity));candidates}
}
fn estimate(t:&Arc<Term>)->u64{(t.shape.to_string().len()+t.role.len()+t.identity.len()+256)as u64+match &t.body{Body::Formal{path,identity,..}=>(path.len()+identity.len())as u64,Body::Call{arguments,..}=>arguments.keys().map(|k|k.len()as u64+16).sum::<u64>()}}
fn combinations(options:&[(String,Vec<Arc<Term>>)],at:usize,current:&mut BTreeMap<String,Arc<Term>>,work:&mut Vec<BTreeMap<String,Arc<Term>>>,memory:u64,b:&mut Budget,c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source role dependency conjunction".into());}b.spend(1,1)?;if at==options.len(){let extent=(work.len()as u64+1).saturating_mul(128+current.len()as u64*128);if extent>memory{return Err("E_RESOURCE: source role conjunction frontier extent".into());}work.push(current.clone());return Ok(());}let(k,terms)=&options[at];for t in terms{current.insert(k.clone(),t.clone());combinations(options,at+1,current,work,memory,b,c)?;}current.remove(k);Ok(())}
fn terminals(producers:&[(usize,&Mechanism)],b:&mut Budget,c:&AtomicBool,memory:u64)->R<Table>{
 let mut table=Table::default();
 for (index,p) in producers{
  let mut projected=vec![];projection(&p.output,"","",&mut projected,b,c)?;
  for(name,path,shape)in projected{
   let identity=pin(&json!({"role":name,"shape":shape,"actualOriginalProducer":p.identity,"actualOriginalProducerNode":index,"path":path}))?;
   table.insert(Term{role:name,shape,cost:0,identity,body:Body::Formal{path,producer:*index,identity:p.identity.clone()}},memory)?;
  }
 }
 Ok(table)
}
fn relevant(operators:&[Operator],goals:&[(String,Value)],table:&Table,b:&mut Budget,c:&AtomicBool,memory:u64)->R<BTreeSet<usize>>{let mut index=BTreeMap::<&str,Vec<(&Operator,&Value)>>::new();for op in operators{for(name,_,shape)in &op.projections{index.entry(name).or_default().push((op,shape));}}let mut queue=std::collections::VecDeque::from(goals.to_vec());let mut examined=BTreeSet::new();let mut result=BTreeSet::new();while let Some((name,shape))=queue.pop_front(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: backwards original source role demands".into());}b.spend(1,1)?;if !examined.insert((name.clone(),shape.to_string()))||!table.demand(&name,&shape).is_empty(){continue;}if (examined.len()as u64+queue.len()as u64).saturating_mul(512)>memory{return Err("E_RESOURCE: native backwards role demand frontier".into());}for(op,out)in index.get(name.as_str()).into_iter().flatten(){b.spend(1,1)?;if compatible(out,&shape)&&result.insert(op.catalog){queue.extend(root_input(&op.input).into_iter().flatten().map(|(k,t)|(k.clone(),t.clone())));}}}Ok(result)}
fn closure(producers:&[(usize,&Mechanism)],consumer:&Mechanism,operators:&[Operator],goals:&[(String,Value)],b:&mut Budget,c:&AtomicBool,memory:u64)->R<(Table,bool,u64)>{let mut table=terminals(producers,b,c,memory)?;let relevant=relevant(operators,goals,&table,b,c,memory/4)?;let mut applied=BTreeSet::<String>::new();let mut expanded=0;loop{let mut changed=false;for op in operators.iter().filter(|o|relevant.contains(&o.catalog)&&(producers.len()>1||!producers.iter().any(|(_,p)|o.identity==p.identity))&&o.identity!=consumer.identity){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source mechanism closure".into());}if b.spend(1,1).is_err(){return Ok((table,true,expanded));}let fs=root_input(&op.input).unwrap();let options=fs.iter().map(|(k,t)|(k.clone(),table.demand(k,t))).collect::<Vec<_>>();if options.iter().any(|(_,v)|v.is_empty()){continue;}let mut choices=vec![];match combinations(&options,0,&mut BTreeMap::new(),&mut choices,memory/4,b,c){Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")=>return Ok((table,true,expanded)),Err(e)=>return Err(e)}
  for args in choices{let call_id=pin(&json!({"actualSourceOperator":op.identity,"arguments":args.iter().map(|(k,t)|(k,&t.identity)).collect::<BTreeMap<_,_>>() }))?;if applied.contains(&call_id){continue;}if (applied.len()as u64+1).saturating_mul(192)>memory/4{return Ok((table,true,expanded));}applied.insert(call_id.clone());expanded+=1;let cost=args.values().fold(1u64,|sum,t|sum.saturating_add(t.cost));for(name,path,shape)in &op.projections{if b.spend(1,1).is_err(){return Ok((table,true,expanded));}let identity=pin(&json!({"call":call_id,"path":path,"role":name,"shape":shape}))?;let candidate=Term{role:name.clone(),shape:shape.clone(),cost,identity,body:Body::Call{operator:op.catalog,path:path.clone(),arguments:args.clone()}};match table.insert(candidate,memory/2){Ok(v)=>changed|=v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok((table,true,expanded)),Err(e)=>return Err(e)}}}
 }if !changed{return Ok((table,false,expanded));}}}
#[derive(Clone,PartialEq)]
struct FormalOrigin{path:String,shape:Value,producer:usize,identity:String}
fn inputs(t:&Term,out:&mut BTreeMap<String,FormalOrigin>)->bool{
 match &t.body{
  Body::Formal{path,producer,identity}=>{
   let origin=FormalOrigin{path:path.clone(),shape:t.shape.clone(),producer:*producer,identity:identity.clone()};
   match out.get(&t.role){Some(previous)=>previous==&origin,None=>{out.insert(t.role.clone(),origin);true}}
  }
  Body::Call{arguments,..}=>arguments.values().all(|t|inputs(t,out))
 }
}
fn inv(t:&Term,out:&mut BTreeSet<usize>){if let Body::Call{operator,arguments,..}=&t.body{out.insert(*operator);for a in arguments.values(){inv(a,out);}}}
fn describe(t:&Term,catalog:&[Owned])->Value{match &t.body{Body::Formal{path,producer,identity}=>json!({"actualOriginalProducerOutputPath":path,"actualOriginalProducerNode":producer,"actualOriginalProducerProgramDigest":identity,"publicCompositionRole":t.role,"actualSourceType":t.shape}),Body::Call{operator,path,arguments}=>{let p=&catalog[*operator];json!({"actualOriginalOperatorSourceRoot":p.root,"actualOriginalOperatorProgramDigest":p.port.program_digest,"actualOriginalOperatorEntry":p.port.declaration.entry,"actualOriginalOutputRolePath":path,"actualArgumentProducerMechanisms":arguments.iter().map(|(k,a)|(k,describe(a,catalog))).collect::<BTreeMap<_,_>>() })}}}
fn get(base:Value,p:&str)->Value{if p.is_empty(){base}else{json!({"op":"get","value":base,"path":p})}}
fn expr(t:&Term,entries:&BTreeMap<usize,String>,memo:&mut BTreeMap<String,String>,bindings:&mut Vec<Value>)->R<Value>{let value=match &t.body{Body::Formal{..}=>json!({"op":"input","path":format!("/{}",esc(&t.role))}),Body::Call{operator,path,arguments}=>{let args=arguments.iter().map(|(k,a)|Ok((k.clone(),expr(a,entries,memo,bindings)?))).collect::<R<BTreeMap<_,_>>>()?;let key=pin(&json!({"operator":operator,"arguments":arguments.iter().map(|(k,t)|(k,&t.identity)).collect::<BTreeMap<_,_>>() }))?;let name=if let Some(n)=memo.get(&key){n.clone()}else{let n=format!("source_role_call_{}",memo.len());bindings.push(json!({"name":n,"value":{"op":"call","name":entries[operator],"args":[{"op":"record","fields":args}]}}));memo.insert(key,n.clone());n};get(json!({"op":"var","name":name}),path)}};Ok(value)}
fn independent(t:&Term,catalog:&[Owned],input:&Value,cache:&mut BTreeMap<String,Value>,b:&mut Budget,c:&AtomicBool)->R<Value>{match &t.body{Body::Formal{..}=>input.get(&t.role).cloned().ok_or("E_SCOPE: original role input missing".into()),Body::Call{operator,path,arguments}=>{let key=pin(&json!({"operator":operator,"arguments":arguments.iter().map(|(k,t)|(k,&t.identity)).collect::<BTreeMap<_,_>>() }))?;let actual=if let Some(x)=cache.get(&key){x.clone()}else{let args=arguments.iter().map(|(k,a)|Ok((k.clone(),independent(a,catalog,input,cache,b,c)?))).collect::<R<serde_json::Map<String,Value>>>()?;let p=&catalog[*operator].port;if !source_projection::matches_value_shape(&p.signature["inputProjection"]["shape"],&Value::Object(args.clone()))?{return Err("E_EVIDENCE: original auxiliary source role argument incompatible".into());}let actual=b.run(&p.program,&Value::Object(args),c)?["output"].clone();if !source_projection::matches_value_shape(&p.signature["returnProjection"]["shape"],&actual)?{return Err("E_EVIDENCE: original auxiliary source role output incompatible".into());}cache.insert(key,actual.clone());actual};actual.pointer(path).cloned().ok_or("E_EVIDENCE: original auxiliary source projection absent".into())}}}
fn candidate(q:&Value,objective:&str,producers:&[(usize,&Mechanism)],require_joint:bool,consumer:&Mechanism,replacements:&BTreeMap<String,Arc<Term>>,catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->R<Option<(Mechanism,Value)>>{let Some(original)=root_input(&consumer.input)else{return Ok(None);};if original.keys().any(|k|source_projection::record_field_optional(&consumer.input,k)){return Ok(None);}let mut formals=BTreeMap::new();if !replacements.values().all(|term|inputs(term,&mut formals))||formals.is_empty(){return Ok(None);}let mut required_origins=BTreeMap::<usize,String>::new();
 for origin in formals.values(){
  if required_origins.get(&origin.producer).is_some_and(|id|id!=&origin.identity){return Ok(None);}
  required_origins.insert(origin.producer,origin.identity.clone());
 }
 if require_joint&&required_origins.len()<2{return Ok(None);}let mut fields=original.iter().filter(|(k,_)|!replacements.contains_key(*k)).map(|(k,t)|(k.clone(),t.clone())).collect::<BTreeMap<_,_>>();for(k,origin)in &formals{if fields.get(k).is_some_and(|t|!compatible(&origin.shape,t)){return Ok(None);}fields.insert(k.clone(),origin.shape.clone());}let in_shape=json!({"kind":"record","additional":false,"fields":fields});let mut used=BTreeSet::new();for term in replacements.values(){inv(term,&mut used);}if used.is_empty(){return Ok(None);}let replacement_pin=pin(&json!(replacements.iter().map(|(k,t)|(k,&t.identity)).collect::<BTreeMap<_,_>>()))?;let(mut functions,entry)=mechanism_linker::link(&consumer.program,&format!("source-role-closure-consumer:{}:{}",consumer.identity,replacement_pin))?;let mut entries=BTreeMap::new();let mut sources=vec![];let mut closure=consumer.source["actualSourceClosure"].as_array().cloned().unwrap_or_default();for i in used{let o=&catalog[i];let (fs,n)=mechanism_linker::link(&o.port.program,&format!("source-role-closure-auxiliary:{}:{}",o.root,o.port.program_digest))?;for(k,v)in fs{if functions.insert(k,v).is_some(){return Err("E_INTEGRITY: original role closure namespace collision".into());}}entries.insert(i,n);let source=&o.port.actual_source_binding["actualSourceClosure"];closure.extend(source.as_array().into_iter().flatten().cloned());sources.push(json!({"actualSourceRoot":o.root,"actualSourceEntry":o.port.declaration.entry,"actualSourceProgramDigest":o.port.program_digest,"actualSourceClosure":source}));}closure.sort_by_key(Value::to_string);closure.dedup();let mut binds=vec![];let mut memo=BTreeMap::new();let mut inferred=BTreeMap::new();for(k,t)in replacements{inferred.insert(k.clone(),expr(t,&entries,&mut memo,&mut binds)?);}let body=json!({"op":"call","name":entry,"args":[{"op":"record","fields":original.keys().map(|k|(k.clone(),inferred.get(k).cloned().unwrap_or_else(||json!({"op":"input","path":format!("/{}",esc(k))})))).collect::<BTreeMap<_,_>>() }]});let p=program(if binds.is_empty(){body}else{json!({"op":"let","bindings":binds,"body":body})},&functions);analysis::pure_closed(&p)?;b.memory(&p)?;let identity=digest("control.requirement-constructed-mechanism",&p)?;
 let mut replay=vec![];let mut seen=BTreeSet::new();let mut distinct=BTreeSet::new();let steps=q["grant"]["maxOriginalRoleClosureDevelopmentProbes"].as_u64().unwrap_or(12);for seed in 0..steps{if c.load(Ordering::Acquire){return Err("E_CANCELLED: independent source role closure replay".into());}let Some(mut composite)=boundary_value(&in_shape,seed as usize,0)else{continue;};
  let mut original_outputs=BTreeMap::new();let mut original_inputs=BTreeMap::new();let mut valid=true;
  for (position,(index,producer)) in producers.iter().enumerate(){
   if required_origins.get(index)!=Some(&producer.identity)||original_outputs.contains_key(index){continue;}
   // Stagger boundary inputs independently rather than always pairing the
   // same ordinal. Distinct upstream computations contribute jointly.
   let ordinal=(seed as usize).wrapping_add(if require_joint{position.wrapping_mul(3)}else{0});
   let Some(producer_input)=boundary_value(&producer.input,ordinal,0)else{valid=false;break;};
   let produced=match b.run(&producer.program,&producer_input,c){Ok(v)=>v["output"].clone(),Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(_)=>{valid=false;break;}};
   original_inputs.insert(*index,producer_input);original_outputs.insert(*index,produced);
  }
  if !valid{continue;}
  for(k,origin)in &formals{
   let Some(x)=original_outputs.get(&origin.producer).and_then(|v|v.pointer(&origin.path))else{valid=false;break;};
   if !source_projection::matches_value_shape(&origin.shape,x)?{valid=false;break;}
   composite[k]=x.clone();
  }
  if !valid||!seen.insert(composite.to_string()){continue;}let mut values=BTreeMap::new();let mut cache=BTreeMap::new();let mut complete=true;for(k,t)in replacements{match independent(t,catalog,&composite,&mut cache,b,c){Ok(v)=>{values.insert(k.clone(),v);},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{complete=false;break;}}}if !complete{continue;}let mut original_input=serde_json::Map::new();for k in original.keys(){original_input.insert(k.clone(),values.get(k).cloned().unwrap_or_else(||composite[k].clone()));}let original_input=Value::Object(original_input);if !source_projection::matches_value_shape(&consumer.input,&original_input)?{continue;}let expected=match b.run(&consumer.program,&original_input,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>continue};let actual=b.run(&p,&composite,c)?;if actual["output"]!=expected["output"]{return Err("E_INTEGRITY: invented mechanism differs from independent original source operation replay".into());}distinct.insert(json!(values).to_string());replay.push(json!({"actualOriginalProducerInput":if require_joint{Value::Null}else{original_inputs.values().next().cloned().unwrap_or(Value::Null)},"actualOriginalProducerOutput":if require_joint{Value::Null}else{original_outputs.values().next().cloned().unwrap_or(Value::Null)},"actualOriginalProducerInputsByNode":original_inputs,"actualOriginalProducerOutputsByNode":original_outputs,"actualNewMechanismPublicInput":composite,"actualDirectOriginalAuxiliaryValues":values,"actualDirectOriginalConsumerInput":original_input,"actualDirectOriginalConsumerResult":expected["output"],"actualCompositeNativeReceipt":actual["receipt"],"actualOriginalConsumerNativeReceipt":expected["receipt"]}));if replay.len()>=2&&distinct.len()>=2{break;}}
 if replay.len()<2||distinct.len()<2{return Ok(None);}let report=json!({"actualOriginalObjectiveSha256":hash(objective),"actualOriginalProducerProgramDigest":if require_joint{Value::Null}else{json!(required_origins.values().next())},"actualOriginalProducerProgramDigests":required_origins,"actualOriginalConsumerProgramDigest":consumer.identity,"actualJointProducerDependencyCount":required_origins.len(),"actualMissingConsumerFormals":replacements.keys().collect::<Vec<_>>(),"actualInventedClosedOperatorDependencyGraph":replacements.iter().map(|(k,t)|(k,describe(t,catalog))).collect::<BTreeMap<_,_>>(),"actualOriginalAuxiliarySourceMechanisms":sources,"actualIndependentlyReplayedOriginalSourceComponents":replay,"actualNativeCompositeProgramDigest":identity,"actualOriginalOwnerIntendedFlowEstablished":false,"actualWholeObjectiveIndependentAssessmentRequired":true});let mut binding=consumer.source.clone();binding["actualSourceClosure"]=json!(closure);binding["actualNewSourceRoleClosureMechanism"]=report.clone();binding["actualOriginalConsumerProgramDigest"]=json!(consumer.identity);
 if require_joint{
  binding["actualPinnedJointRoleInputOrigins"]=json!(formals.iter().map(|(role,origin)|(role,json!({"producerNode":origin.producer,"programDigest":origin.identity,"outputPath":origin.path,"outputShape":origin.shape}))).collect::<BTreeMap<_,_>>());
 }binding["programDigest"]=json!(identity);let result=Mechanism{identity,root:consumer.root.clone(),program:p,input:in_shape,output:consumer.output.clone(),source:binding,score:consumer.score.saturating_sub(replacements.values().fold(0usize,|sum,t|sum.saturating_add(t.cost as usize)))};Ok(Some((result,report)))}
/// Expand only original unresolved consumer demands between genuinely
/// related source requirement roles. Additional mechanisms are competitors,
/// never replacements for original source implementations. All original
/// requirements and independently authored final evaluation remain intact.
pub(super) fn expand(q:&Value,objective:&str,nodes:&mut[Node],relations:&BTreeSet<(u64,u64)>,catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->R<Value>{let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20)/8;let mut child=b.investigation_slice(4)?;let mut additions=Vec::<(usize,Mechanism)>::new();let result=(||->R<Value>{let operators=inventory(catalog,&mut child,c)?;let original_lengths=nodes.iter().map(|n|n.options.iter().take_while(|m|m.source["actualPinnedJointRoleInputOrigins"].is_null()).count()).collect::<Vec<_>>();let mut report=vec![];let mut pending=vec![];let mut generated=BTreeSet::new();let mut expanded=0u64;let mut resident_candidates=0u64;for i in 0..nodes.len(){for j in 0..nodes.len(){if i==j||!relation_possible(nodes,j,i,relations){continue;}for consumer in &nodes[i].options[..original_lengths[i]]{let Some(fields)=root_input(&consumer.input)else{continue;};for producer in &nodes[j].options[..original_lengths[j]]{let missing=fields.iter().filter(|(k,t)|!source_projection::record_field_optional(&consumer.input,k)&&matches!(structural_adapter::resolve(&[(j,&producer.output)],k,t),structural_adapter::Resolution::None)).map(|(k,t)|(k.clone(),t.clone())).collect::<Vec<_>>();if missing.is_empty(){continue;}let (table,is_pending,work)=match closure(&[(j,producer)],consumer,&operators,&missing,&mut child,c,memory){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{pending.push(json!({"actualProducerRequirement":nodes[j].id,"actualConsumerRequirement":nodes[i].id,"actualResourcePendingReason":e}));return Ok(json!({"actualNativeRoleClosureInventions":report,"actualPendingOriginalSourceRoleClosure":pending,"actualSourceOperatorCount":operators.len(),"actualExpandedSourceCallGraphNodes":expanded}));},Err(e)=>return Err(e)};expanded+=work;if is_pending{pending.push(json!({"actualOriginalProducerRequirement":nodes[j].id,"actualOriginalConsumerRequirement":nodes[i].id,"actualProducerProgramDigest":producer.identity,"actualConsumerProgramDigest":consumer.identity,"actualSourceClosureSearchPending":true}));}
 let demand_options=missing.iter().map(|(role,target)|(role.clone(),table.demand(role,target).into_iter().filter(|t|t.cost>0).collect::<Vec<_>>())).filter(|(_,terms)|!terms.is_empty()).collect::<Vec<_>>();let mut plans=vec![];if !demand_options.is_empty(){match combinations(&demand_options,0,&mut BTreeMap::new(),&mut plans,memory/4,&mut child,c){Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")=>{pending.push(json!({"actualOriginalProducerRequirement":nodes[j].id,"actualOriginalConsumerRequirement":nodes[i].id,"actualJointRoleCompositionFrontierPending":e}));},Err(e)=>return Err(e)}}let alternative_count=plans.len();for replacements in plans{match candidate(q,objective,&[(j,producer)],false,consumer,&replacements,catalog,&mut child,c){Ok(Some((m,r)))=>{if generated.insert(m.identity.clone()){let estimate=m.program.to_string().len()as u64*4+m.source.to_string().len()as u64*4;if resident_candidates.saturating_add(estimate)>memory{pending.push(json!({"actualOriginalProducerRequirement":nodes[j].id,"actualOriginalConsumerRequirement":nodes[i].id,"actualSourceRoleCandidateMaterializationPending":m.identity}));return Ok(json!({"actualNativeRoleClosureInventions":report,"actualPendingOriginalSourceRoleClosure":pending,"actualSourceOperatorCount":operators.len(),"actualExpandedSourceCallGraphNodes":expanded}));}resident_candidates+=estimate;additions.push((i,m));report.push(json!({"actualOriginalProducerRequirement":nodes[j].id,"actualOriginalConsumerRequirement":nodes[i].id,"actualNativeSourceRoleClosure":r,"actualCompetingTypedMinimalDerivations":alternative_count,"actualRoleClosureSearchIncomplete":is_pending}));child.memory(&json!(report))?;}},Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{pending.push(json!({"actualOriginalProducerRequirement":nodes[j].id,"actualOriginalConsumerRequirement":nodes[i].id,"actualResourcePendingReason":e,"actualUnresolvedConsumerFormals":replacements.keys().collect::<Vec<_>>() }));return Ok(json!({"actualNativeRoleClosureInventions":report,"actualPendingOriginalSourceRoleClosure":pending,"actualSourceOperatorCount":operators.len(),"actualExpandedSourceCallGraphNodes":expanded}));},Err(e)=>return Err(e)}}
 if is_pending{return Ok(json!({"actualNativeRoleClosureInventions":report,"actualPendingOriginalSourceRoleClosure":pending,"actualSourceOperatorCount":operators.len(),"actualExpandedSourceCallGraphNodes":expanded}));}
 }}}}Ok(json!({"actualNativeRoleClosureInventions":report,"actualPendingOriginalSourceRoleClosure":pending,"actualSourceOperatorCount":operators.len(),"actualExpandedSourceCallGraphNodes":expanded,"actualExactSourceTermSearchDominatesOnlyHigherCostSameNamedTypedRole":true,"actualOriginalFinalMeaningIndependentlyEstablished":false}))})();b.settle_investigation(&child)?;if result.is_ok(){for(i,m)in additions{nodes[i].options.push(m);}}result}

/// Resolve multi-component conjunctions as one AND/OR computation graph, not
/// isolated pairwise joins. Every producer alternative is represented by its
/// source identity and stage. A synthesized program may take information
/// from arbitrarily many independent original stages. A derivation mixing
/// mutually exclusive options of one stage is rejected before materializing
/// code. No search slot count defines the complexity of the graph.
pub(super) fn expand_joint(
 q:&Value,objective:&str,nodes:&mut[Node],relations:&BTreeSet<(u64,u64)>,catalog:&[Owned],b:&mut Budget,c:&AtomicBool
)->R<Value>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20)/8;
 let mut child=b.investigation_slice(8)?;
 let mut additions=Vec::<(usize,Mechanism)>::new();
 let result=(||->R<Value>{
  let operators=inventory(catalog,&mut child,c)?;
  let mut reports=vec![];
  let mut pending=vec![];
  let mut generated=BTreeSet::new();
  let mut resident=0u64;
  let mut expanded=0u64;
  'consumers: for i in 0..nodes.len(){
   let sources=nodes.iter().enumerate()
    .filter(|(j,_)|*j!=i&&relation_possible(nodes,*j,i,relations))
    .flat_map(|(j,node)|node.options.iter().map(move|m|(j,m)))
    .collect::<Vec<_>>();
   if sources.iter().map(|(j,_)|*j).collect::<BTreeSet<_>>().len()<2{continue;}
   for consumer in nodes[i].options.iter().filter(|m|m.source["actualPinnedJointRoleInputOrigins"].is_null()){
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: joint source mechanism invention".into());}
    let Some(fields)=root_input(&consumer.input)else{continue;};
    if fields.keys().any(|k|source_projection::record_field_optional(&consumer.input,k)){continue;}
    let goals=fields.iter().filter(|(k,t)|{
     // Existing direct role transfer remains available in the regular graph;
     // closure searches only absent computational roles.
     !sources.iter().any(|(j,p)|matches!(structural_adapter::resolve(&[(*j,&p.output)],k,t),structural_adapter::Resolution::Unique(_)))
    }).map(|(k,t)|(k.clone(),t.clone())).collect::<Vec<_>>();
    if goals.is_empty(){continue;}
    let (table,incomplete,work)=match closure(&sources,consumer,&operators,&goals,&mut child,c,memory){
     Ok(r)=>r,
     Err(e) if e.starts_with("E_RESOURCE")=>{pending.push(json!({"consumerRequirement":nodes[i].id,"sourceMechanism":consumer.identity,"reason":e}));break 'consumers;},
     Err(e)=>return Err(e)
    };
    expanded=expanded.saturating_add(work);
    let options=goals.iter().map(|(name,shape)|(name.clone(),table.demand(name,shape).into_iter().filter(|term|term.cost>0).collect::<Vec<_>>()))
     .filter(|(_,r)|!r.is_empty()).collect::<Vec<_>>();
    if options.is_empty(){if incomplete{pending.push(json!({"consumerRequirement":nodes[i].id,"sourceMechanism":consumer.identity,"reason":"joint closure frontier pending"}));break 'consumers;}continue;}
    let mut plans=vec![];
    match combinations(&options,0,&mut BTreeMap::new(),&mut plans,memory/4,&mut child,c){
     Ok(())=>{},
     Err(e)if e.starts_with("E_RESOURCE")=>pending.push(json!({"consumerRequirement":nodes[i].id,"sourceMechanism":consumer.identity,"reason":e})),
     Err(e)=>return Err(e)
    }
    for replacements in plans{
     match candidate(q,objective,&sources,true,consumer,&replacements,catalog,&mut child,c){
      Ok(Some((mechanism,report)))=>{
       // Distinct exact producer source assignments can produce identical
       // native code while representing genuinely distinct dataflow graphs.
       let identity=pin(&json!({"program":mechanism.identity,"origins":mechanism.source["actualPinnedJointRoleInputOrigins"]}))?;
       if !generated.insert(identity){continue;}
       let estimate=(mechanism.program.to_string().len()+mechanism.source.to_string().len())as u64*4;
       if resident.saturating_add(estimate)>memory{
        pending.push(json!({"consumerRequirement":nodes[i].id,"sourceMechanism":consumer.identity,"reason":"joint candidate materialization requires renewed memory grant"}));break 'consumers;
       }
       resident=resident.saturating_add(estimate);
       reports.push(json!({"actualConsumerRequirement":nodes[i].id,"actualJointSourceRoleInvention":report,"actualJointSearchIncomplete":incomplete}));
       additions.push((i,mechanism));
      },
      Ok(None)=>{},
      Err(e)if e.starts_with("E_RESOURCE")=>{pending.push(json!({"consumerRequirement":nodes[i].id,"sourceMechanism":consumer.identity,"reason":e}));break 'consumers;},
      Err(e)=>return Err(e)
     }
    }
    if incomplete{pending.push(json!({"consumerRequirement":nodes[i].id,"sourceMechanism":consumer.identity,"reason":"joint closure frontier pending"}));break 'consumers;}
   }
  }
  Ok(json!({"actualJointSourceClosureInventions":reports,"actualJointSourceClosurePending":pending,"actualExpandedJointOperatorApplications":expanded,"actualJointSourceIdentityPreserved":true,"actualOriginalWholeObjectiveFulfillmentEstablished":false}))
 })();
 b.settle_investigation(&child)?;
 if result.is_ok(){for(i,m) in additions{nodes[i].options.push(m);}}
 result
}

/// A joint derivation is not an alias by compatible shape. The exact
/// producer, its shape, and its original projection were used to construct
/// and replay the missing mechanism. This link is part of the executable
/// architecture and cannot silently turn into a public argument.
pub(super) fn pinned_binding(
 nodes:&[Node],selected:&Selection,relations:&BTreeSet<(u64,u64)>,
 consumer:usize,name:&str,shape:&Value,source_order:bool,
)->R<Option<(usize,Value,Value)>>{
 let Some(mechanism)=selected.choices[consumer].as_ref()else{return Ok(None);};
 let Some(pin)=mechanism.source["actualPinnedJointRoleInputOrigins"].get(name)else{return Ok(None);};
 let index=pin["producerNode"].as_u64().ok_or("E_INTEGRITY: joint producer origin index")? as usize;
 let path=pin["outputPath"].as_str().ok_or("E_INTEGRITY: joint producer output path")?;
 let digest=pin["programDigest"].as_str().ok_or("E_INTEGRITY: joint producer source digest")?;
 if index==consumer||index>=nodes.len()||source_order&&index>=consumer||!relation_possible(nodes,index,consumer,relations){
  return Err("Joint source invention requires a related original producer stage".into());
 }
 let producer=selected.choices.get(index).and_then(Option::as_ref).ok_or("Joint source invention is missing its original producer")?;
 if producer.identity!=digest||pin["actualOriginalProducerRoot"].as_str().is_some_and(|root|root!=producer.root.as_str())||!compatible(&pin["outputShape"],shape){return Err("Joint source invention has a competing producer identity or incompatible argument".into());}
 let mut value=producer.output.clone();
 if !path.is_empty(){for part in path.strip_prefix('/').ok_or("E_INTEGRITY: exact joint source projection path")?.split('/'){
  let key=part.replace("~1","/").replace("~0","~");let mut fields=control_source_compiler::value_projection::guaranteed_fields(&value).map_err(|_|"Joint source invention selected an unavailable original projection")?;value=fields.remove(&key).ok_or("Joint source invention selected an unavailable original projection")?;
 }}
 if value!=pin["outputShape"]{return Err("Joint source invention projection changed from its original source type".into());}
 let expression=get(json!({"op":"var","name":format!("graph_stage_{index}")}),path);
 Ok(Some((index,expression,pin.clone())))
}
