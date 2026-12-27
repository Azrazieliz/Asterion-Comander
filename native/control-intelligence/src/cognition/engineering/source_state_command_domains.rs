//! Learn joint typed command-argument domains from actual source trajectories.
//! A dynamic command may carry arbitrarily many values from a selected source
//! record and other named state-role projections. No Cartesian product of
//! unrelated records or invented argument values is admitted.
use super::*;
use control_source_compiler::value_projection::{guaranteed_fields,implies};

#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct Projection{row:bool,path:String}
#[derive(Clone)]
struct Candidate{projection:Projection,shape:Value}
#[derive(Clone)]
pub(super) struct JointDomain{pub operation:String,pub row_slot:Option<String>,bindings:BTreeMap<String,Projection>,pub evidence:Value}
impl JointDomain {
 pub(super) fn manifest(&self)->Value{json!({"actualSourceCommand":self.operation,"actualSourceRecordCollection":self.row_slot,"actualJointArgumentProjections":self.bindings.iter().map(|(arg,p)|json!({"argument":arg,"source":if p.row{"selected-record"}else{"whole-state"},"path":p.path})).collect::<Vec<_>>(),"actualOriginalSourceBehaviorEvidence":self.evidence,"actualGlobalArgumentDomainEstablished":false})}
 pub(super) fn expression(&self,state:Value,index:usize)->Value{
  let row=format!("joint_source_record_{index}");
  let mut fields=serde_json::Map::new();for(arg,p)in &self.bindings{fields.insert(arg.clone(),g(if p.row{v(&row)}else{state.clone()},&p.path));}
  let action=event(&self.operation,json!({"op":"record","fields":fields}));
  match &self.row_slot{Some(slot)=>map(field(state,slot),&row,action),None=>arr(vec![action])}
 }
 pub(super) fn values(&self,state:&Value)->Vec<Value>{
  let rows:Vec<Option<&Value>>=match &self.row_slot{None=>vec![None],Some(slot)=>state.get(slot).and_then(Value::as_array).into_iter().flatten().map(Some).collect()};
  rows.into_iter().filter_map(|row|{let args=self.bindings.iter().map(|(a,p)|Some((a.clone(),(if p.row{row?.pointer(&p.path)?}else{state.pointer(&p.path)?}).clone()))).collect::<Option<serde_json::Map<String,Value>>>()?;Some(json!({"operation":self.operation,"arguments":args}))}).collect()
 }
}
#[derive(Clone)]
struct Observation{state:Value,event:Value,next:Value}
fn observations(histories:&Value,op:&str)->Vec<Observation>{let mut out=vec![];let mut seen=BTreeSet::new();let mut add=|state:&Value,event:&Value,next:&Value|{if state.is_object()&&event["operation"]==op&&event["arguments"].is_object()&&next.is_object()&&seen.insert(json!([state,event]).to_string()){out.push(Observation{state:state.clone(),event:event.clone(),next:next.clone()});}};
 for row in histories.as_array().into_iter().flatten(){add(&row["actualOriginalPreState"],&row["actualPublicEvent"],&row["actualComposedSourceStateAndResult"]["state"]);for item in row["actualComposedSourceStateTrajectory"].as_array().into_iter().flatten(){add(&item["input"]["state"],&item["input"]["event"],&item["actualNativeComposedOutput"]["state"]);}}out
}
fn named_role(op:&Value,slot:&str)->bool{if let Some(r)=op["actualOriginalStateSlotReads"].as_object(){return r.values().any(|v|v==slot);}slot=="value"&&op["actualOriginalStateFormal"].is_string()}
fn path_candidates(shape:&Value,path:&str,row:bool,out:&mut Vec<Candidate>)->R<()>{out.push(Candidate{projection:Projection{row,path:path.into()},shape:shape.clone()});for(k,s)in guaranteed_fields(shape)?{path_candidates(&s,&format!("{path}/{}",esc(&k)),row,out)?;}Ok(())}
fn row_values<'a>(obs:&'a Observation,slot:Option<&str>)->Vec<Option<&'a Value>>{match slot{None=>vec![None],Some(s)=>obs.state[s].as_array().into_iter().flatten().map(Some).collect()}}
fn project<'a>(obs:&'a Observation,row:Option<&'a Value>,p:&Projection)->Option<&'a Value>{if p.row{row?.pointer(&p.path)}else{obs.state.pointer(&p.path)}}
#[derive(Clone)]
struct OptionMask{projection:Projection,masks:Vec<BTreeSet<usize>>}
/// One coherent original record must explain all arguments in each
/// development observation. Candidate projections are intersected before
/// recursion, so incompatible typed roles cannot grow an arbitrary product.
fn solve_masks(args:&[(String,Vec<OptionMask>)],masks:&[BTreeSet<usize>],chosen:&mut BTreeMap<String,Projection>,out:&mut Vec<BTreeMap<String,Projection>>,need_row:bool,b:&mut Budget,c:&AtomicBool)->R<()>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: joint source command role discovery".into());}b.spend(1,1)?;
 if out.len()>1{return Ok(());}
 if chosen.len()==args.len(){if (!need_row||chosen.values().any(|p|p.row))&&masks.iter().all(|m|m.len()==1){out.push(chosen.clone());}return Ok(());}
 let(name,opts)=&args[chosen.len()];for option in opts{b.spend(1,masks.iter().map(|x|x.len()as u64).sum::<u64>().saturating_add(1))?;let next=masks.iter().zip(&option.masks).map(|(a,z)|a.intersection(z).copied().collect::<BTreeSet<_>>()).collect::<Vec<_>>();if next.iter().any(BTreeSet::is_empty){continue;}chosen.insert(name.clone(),option.projection.clone());solve_masks(args,&next,chosen,out,need_row,b,c)?;chosen.remove(name);if out.len()>1{break;}}
 Ok(())
}
fn learn_candidate(op:&Value,shape:&Value,development:&[Observation],slot:Option<&str>,b:&mut Budget,c:&AtomicBool)->R<Vec<BTreeMap<String,Projection>>>{
 let fields=op["actualOriginalTypedArguments"]["fields"].as_object().ok_or("E_TYPE: original source command fields")?;let mut projections=vec![];
 for(k,t)in guaranteed_fields(shape)?{if named_role(op,&k){path_candidates(&t,&format!("/{}",esc(&k)),false,&mut projections)?;}}
 if let Some(slot)=slot{path_candidates(&shape["fields"][slot]["items"],"",true,&mut projections)?;}
 let rows=development.iter().map(|obs|row_values(obs,slot)).collect::<Vec<_>>();if rows.iter().any(Vec::is_empty){return Ok(vec![]);}
 let initial=rows.iter().map(|r|(0..r.len()).collect::<BTreeSet<_>>()).collect::<Vec<_>>();
 let mut domains:Vec<(String,Vec<OptionMask>)>=vec![];for(arg,ty)in fields{
  let mut candidates=vec![];for p in &projections{b.spend(1,1)?;if !implies(&p.shape,ty)?{continue;}let mut masks=vec![];
   for(obs,choices)in development.iter().zip(&rows){b.spend(1,choices.len()as u64+1)?;masks.push(choices.iter().enumerate().filter(|(_,r)|project(obs,**r,&p.projection)==obs.event["arguments"].get(arg)).map(|(i,_)|i).collect::<BTreeSet<_>>());}
   if masks.iter().all(|r|!r.is_empty()){candidates.push(OptionMask{projection:p.projection.clone(),masks});}
  }
  if candidates.is_empty(){return Ok(vec![]);}domains.push((arg.clone(),candidates));b.memory(&json!(domains.iter().map(|(arg,opts)|json!({"arg":arg,"options":opts.iter().map(|p|json!({"row":p.projection.row,"path":p.projection.path,"masks":p.masks})).collect::<Vec<_>>()})).collect::<Vec<_>>()))?;
 }
 domains.sort_by_key(|(name,choices)|(choices.len(),name.clone()));let mut found=vec![];solve_masks(&domains,&initial,&mut BTreeMap::new(),&mut found,slot.is_some(),b,c)?;Ok(found)
}
fn independent_match(domain:&JointDomain,obs:&Observation)->bool{
 domain.values(&obs.state).iter().filter(|a|*a==&obs.event).count()==1
}
pub(super) fn derive(architecture:&Value,source:&Value,histories:&Value,b:&mut Budget,c:&AtomicBool)->R<(Vec<JointDomain>,Value)>{
 let shape=&architecture["stateShape"];let mut accepted=vec![];let mut reports=vec![];
 for op in architecture["actualOriginalCommandInterfaces"].as_array().into_iter().flatten(){
  let Some(id)=op["actualCommandIdentity"].as_str()else{continue;};let contract=&op["actualOriginalTypedArguments"];let Some(fields)=contract["fields"].as_object()else{continue;};if fields.is_empty()||contract["additional"]!=false||fields.keys().any(|k|source_projection::record_field_optional(contract,k)){continue;}
  let obs=observations(histories,id);if obs.len()<3||obs.iter().map(|r|r.state.to_string()).collect::<BTreeSet<_>>().len()<3||obs.iter().map(|r|r.event["arguments"].to_string()).collect::<BTreeSet<_>>().len()<2{continue;}
  // Reserve the last distinct state before projection search; disjoint
  // source states prevent a repeated invocation from becoming validation.
  let held_state=&obs.last().unwrap().state;let development=obs.iter().filter(|r|&r.state!=held_state).cloned().collect::<Vec<_>>();let independent=obs.iter().filter(|r|&r.state==held_state).collect::<Vec<_>>();if development.len()<2{continue;}
  let mut context=vec![None];for(k,s)in guaranteed_fields(shape)?{if named_role(op,&k)&&s["kind"]=="array"&&s["items"]["kind"]=="record"{context.push(Some(k));}}
  let mut found=vec![];let mut pending=false;for slot in context{let alternatives=match learn_candidate(op,shape,&development,slot.as_deref(),b,c){Ok(x)=>x,Err(e)if e.starts_with("E_RESOURCE")=>{pending=true;break;},Err(e)=>return Err(e)};for bindings in alternatives{found.push(JointDomain{operation:id.into(),row_slot:slot.clone(),bindings,evidence:Value::Null});}if found.len()>1{break;}}
  if pending||found.len()!=1{reports.push(json!({"actualSourceCommand":id,"observedPotentialJointBindings":found.len(),"actualSearchResourcePending":pending,"actualJointArgumentDomainResolved":false}));if pending{break;}continue;}
  let mut candidate=found.pop().unwrap();let frozen=candidate.manifest();let independent_ok=independent.iter().all(|r|independent_match(&candidate,r));
  if !independent_ok{reports.push(json!({"actualSourceCommand":id,"actualFrozenCandidate":frozen,"actualIndependentSourceProjectionContradiction":true}));continue;}
  let mut receipts=vec![];let mut valid=true;for row in independent{let actual=match b.run(source,&json!({"state":row.state,"event":row.event}),c){Ok(x)=>x,Err(e)if e.starts_with("E_RESOURCE")=>{valid=false;break;},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{valid=false;break;}};if actual["output"]["state"]!=row.next{valid=false;break;}receipts.push(json!({"actualOriginalInvocationDigest":digest("control.source-command-role-independent-input",&json!([row.state,row.event]))?,"actualOriginalOutputStateDigest":digest("control.source-command-role-independent-output",&row.next)?,"actualFreshOriginalReducerExecutionReceipt":actual["receipt"]}));}
  if !valid||receipts.is_empty(){reports.push(json!({"actualSourceCommand":id,"actualFrozenCandidate":frozen,"actualIndependentSourceReducerReplayUnavailableOrContradicted":true}));continue;}
  candidate.evidence=json!({"actualFrozenProjectionDigest":digest("control.source-command-role-binding",&frozen)?,"actualSourceDevelopmentObservationCount":development.len(),"actualHeldDistinctStateReplayReceipts":receipts,"actualSourceObservedJointArgumentBinding":true,"actualOriginalOwnerCompleteActionDomainEstablished":false,"actualExternalEffectsAuthorized":false});
  reports.push(candidate.manifest());accepted.push(candidate);
 }
 Ok((accepted,json!({"actualJointArgumentDomainStudies":reports,"actualIncompleteOrCompetingRelationsRemainUnresolved":true,"actualNoArgumentValuesInvented":true})))
}
