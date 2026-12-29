//! A retained representation is an executable hypothesis rather than a
//! fixed relation name. Restore a current source's query coordinate binding
//! from its exact original rows and owner references even after the original
//! predecessor conversational profile is no longer present.
use super::{Interaction,Source,Step,hash,search,computed_relation};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
#[path="archive_carrier.rs"] mod archive_carrier;
use std::sync::atomic::{AtomicBool,Ordering};
use super::super::{cell,leaf,words,exact_value};
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: current source archived representation binding".into())}else{Ok(())}}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn overlap(a:&str,b:&str)->bool{a==b||a.strip_prefix(b).is_some_and(|p|p.starts_with('/'))||b.strip_prefix(a).is_some_and(|p|p.starts_with('/'))}
fn disjoint(src:&Source,p:&Value)->bool{!strings(&p["actualOriginalSourceRoots"]).contains(&src.id)&&strings(&p["actualCompleteOriginalSourceContentPins"]).is_disjoint(&src.pins)}
fn value_requested(s:&Interaction,v:&Value)->bool{exact_value(&s.text,v)||s.meaning["act"]=="query"&&s.meaning["atoms"].as_array().into_iter().flatten().flat_map(|a|a["arguments"].as_array().into_iter().flatten()).any(|x|x==v)}
fn outcome_requested(owner_words:&BTreeSet<String>,predicates:&BTreeSet<BTreeSet<String>>,path:&str)->bool{let requested=words(&leaf(path));!requested.is_empty()&&(requested.is_subset(owner_words)||predicates.contains(&requested))}
fn field_paths(v:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();let mut stack=vec![(String::new(),v)];while let Some((p,node))=stack.pop(){if !p.is_empty()&&!node.is_null(){out.insert(p.clone());}if let Some(row)=node.as_object(){for(k,v)in row{stack.push((format!("{p}/{}",esc(k)),v));}}}out}
#[derive(serde::Serialize,serde::Deserialize)]struct Plan{source:usize,proof:usize,target:usize,outcome:String,roles:Vec<String>,base:usize,width:usize,#[serde(default)] computed:bool,#[serde(default)] original_key_reference:bool}
struct Inventory{sources:Vec<Source>,axes:Vec<Option<archive_carrier::Axis>>,origins:Vec<usize>,containers:BTreeMap<(usize,String),Value>,plans:Vec<Plan>,identity:String,extent:u64}
fn source_tables(s:&Interaction,observations:&Value,proofs:&[Value],memory:u64,c:&AtomicBool)->Result<Inventory,String>{
 let mut sources=Vec::new();let mut axes=Vec::new();let mut origins=Vec::new();let mut containers=BTreeMap::new();let mut plans=Vec::new();let mut bytes=0u64;
 let owner_words=words(&s.text);let predicates=if s.meaning["act"]=="query"{s.meaning["atoms"].as_array().into_iter().flatten().filter_map(|a|a["predicate"].as_str()).map(words).collect::<BTreeSet<_>>()}else{BTreeSet::new()};
 for(original_at,original)in observations.as_array().into_iter().flatten().enumerate(){stop(c)?;
  if original["originalSourceSelected"]!=true||original["externalEffectsAuthorized"]!=false||original["providerReportedOnly"]==true{continue;}
  let(Some(id),Some(raw),Some(pin),Some(scope))=(original["sourceId"].as_str(),original["sourceJson"].as_str(),original["sourceSha256"].as_str(),original["sourceScopeDigest"].as_str())else{continue;};if hash(raw)!=pin{continue;}let mut pins=strings(&original["originalIndependentWitnessSha256s"]);pins.insert(pin.to_owned());let Ok(doc)=serde_json::from_str::<Value>(raw)else{continue;};
  let selection=original["selectedPointers"].as_array();let mut stack=vec![(String::new(),&doc)];
  while let Some((path,node))=stack.pop(){stop(c)?;
   if selection.is_none_or(|a|a.iter().filter_map(Value::as_str).any(|p|path==p||path.strip_prefix(p).is_some_and(|x|x.starts_with('/')))){
    let relevant_row=|row:&Value|field_paths(row).iter().any(|p|outcome_requested(&owner_words,&predicates,p));
    let record_relevant=node.as_array().is_some_and(|rows|rows.iter().any(|row|relevant_row(row)))||node.as_object().is_some_and(|rows|rows.values().any(|row|relevant_row(row)));
    let column_relevant=node.as_object().is_some_and(|columns|columns.iter().any(|(name,values)|{
     let prefix=format!("/{}",esc(name));outcome_requested(&owner_words,&predicates,&prefix)||values.as_object().is_some_and(|rows|rows.values().any(|cell|field_paths(cell).iter().any(|role|outcome_requested(&owner_words,&predicates,&format!("{prefix}{role}")))))
    }));
    for view in archive_carrier::views(node,record_relevant,column_relevant,memory.saturating_sub(bytes),c)?{
     let axis=view.axis;let rows=view.rows;if rows.is_empty(){continue;}
     let key=if let Some(axis)=&axis{json!([id,pin,path,axis.identity()]).to_string()}else{json!([id,pin,path]).to_string()};
     let source=Source{key,domain:format!("{}:{}",original["sourceKind"].as_str().unwrap_or("original"),doc["schema"].as_str().unwrap_or("structured")),pins:pins.clone(),scope:json!(scope),id:id.into(),path:path.clone(),rows};
     let available=proofs.iter().enumerate().filter(|(_,p)|disjoint(&source,p)).collect::<Vec<_>>();if available.is_empty(){continue;}
     let fields=source.rows.iter().flat_map(field_paths).collect::<BTreeSet<_>>();let outcomes=fields.iter().filter(|p|outcome_requested(&owner_words,&predicates,p)).collect::<Vec<_>>();let at=sources.len();let prior_plans=plans.len();
     for outcome in outcomes{for (target,row)in source.rows.iter().enumerate().filter(|(_,r)|cell(r,outcome).is_none()){
      let original_key_reference=axis.as_ref().and_then(|a|a.key(target)).is_some_and(|key|super::super::original_axis_key_requested(s,key));
      // A genuine owner reference to the original row key identifies its
      // current record without requiring every context value to be named.
      // All input-only role layouts still compete; no outcome selects one.
      let roles=field_paths(row).into_iter().filter(|p|!overlap(p,outcome)&&cell(row,p).is_some_and(|v|original_key_reference||value_requested(s,v))).collect::<Vec<_>>();if roles.is_empty(){continue;}
      for (proof,p)in &available{let q=&p["actualIndependentQualification"];let Some(base)=q["actualOriginalBaseCoordinateCount"].as_u64().map(|n|n as usize)else{continue;};let computed=p["actualCurrentLiveComputedPeerProof"]==true;let width=base.saturating_add(q["actualInventedRepresentation"][if computed{"actualAnonymousInputRoleDescriptors"}else{"contextCoordinateDescriptors"}].as_array().map_or(0,Vec::len));if base==0||width<=base||roles.len()<width{continue;}
       let plan=Plan{source:at,proof:*proof,target,outcome:(*outcome).clone(),roles:roles.clone(),base,width,computed,original_key_reference};bytes=bytes.saturating_add(super::super::super::serialized_extent(&plan)?.saturating_mul(2));if bytes>memory{return Err("E_RESOURCE: archived representation current role inventory physical memory".into());}plans.push(plan);
      }
     }}
     if plans.len()>prior_plans{
      bytes=bytes.saturating_add(super::super::super::serialized_extent(&source.rows)?.saturating_mul(2)).saturating_add(super::super::super::serialized_extent(&axis)?.saturating_mul(2));
      if axis.is_some()&&!containers.contains_key(&(original_at,path.clone())){bytes=bytes.saturating_add(super::super::super::serialized_extent(node)?.saturating_mul(2));containers.insert((original_at,path.clone()),node.clone());}
      if bytes>memory{return Err("E_RESOURCE: archived representation current source inventory physical memory".into());}
      sources.push(source);axes.push(axis);origins.push(original_at);
     }
    }
   }
   if let Some(rows)=node.as_array(){for(i,v)in rows.iter().enumerate().rev(){if v.is_array()||v.is_object(){stack.push((format!("{path}/{i}"),v));}}}else if let Some(rows)=node.as_object(){for(k,v)in rows{if v.is_array()||v.is_object(){stack.push((format!("{path}/{}",esc(k)),v));}}}
  }
 }
 let identity=hash(&json!([s.source,hash(&s.text),s.meaning,proofs.iter().map(|p|&p["actualOriginalRepresentationWitnessDigest"]).collect::<Vec<_>>(),sources.iter().map(|src|json!([src.key,src.scope,src.pins])).collect::<Vec<_>>(),axes,plans]).to_string());Ok(Inventory{sources,axes,origins,containers,plans,identity,extent:bytes})
}
#[derive(Clone,serde::Serialize,serde::Deserialize)]struct Node{coordinates:Vec<usize>,coordinate_at:usize,base:Vec<usize>,base_at:usize}
#[derive(Clone,serde::Serialize,serde::Deserialize)]struct PendingComputed{at:usize,coordinates:Vec<usize>,base:Vec<usize>,matcher:Value}
#[derive(serde::Serialize,serde::Deserialize)]struct Cursor{scope:String,basis:String,at:usize,stack:Vec<Node>,reports:Vec<Value>,compared:u64,#[serde(default)] prepared:u64,#[serde(default)] pending_computed:Option<PendingComputed>,complete:bool}
fn next(cursor:&mut Cursor,plans:&[Plan])->Option<(usize,Vec<usize>,Vec<usize>)>{if cursor.at>=plans.len(){cursor.complete=true;return None;}let p=&plans[cursor.at];if cursor.stack.is_empty(){cursor.stack.push(Node{coordinates:vec![],coordinate_at:0,base:vec![],base_at:0});}let node=cursor.stack.pop().unwrap();let mut result=None;
 if node.coordinates.len()<p.width{for i in (node.coordinate_at..p.roles.len()).rev(){if p.roles.len()-i<p.width-node.coordinates.len()||node.coordinates.iter().any(|j|overlap(&p.roles[*j],&p.roles[i])){continue;}let mut next=node.clone();next.coordinates.push(i);next.coordinate_at=i+1;cursor.stack.push(next);}}
 else if node.base.len()<p.base{for i in (node.base_at..p.width).rev(){if p.width-i<p.base-node.base.len(){continue;}let mut next=node.clone();next.base.push(i);next.base_at=i+1;cursor.stack.push(next);}}
 else{result=Some((cursor.at,node.coordinates,node.base));}if cursor.stack.is_empty(){cursor.at+=1;}result}
/// A current missing result needs at least two observed possible peers
/// sharing the proposed base coordinates. This is purely input-side
/// elimination of impossible reference partitions, not a learned answer
/// or a comparison with an unavailable target value.
fn possible_current_peer_context(src:&Source,step:&Step,target:usize,extra:&[String],spec:&Value)->bool{
 let Some(row)=src.rows.get(target)else{return false;};let Some(base)=step.input.iter().map(|p|cell(row,p)).collect::<Option<Vec<_>>>()else{return false;};
 if cell(row,&step.output).is_some(){return false;}
 let mut kinds=extra.iter().filter_map(|p|cell(row,p)).map(|v|match v{Value::Bool(_)=>"boolean",Value::String(_)=>"string",Value::Number(n)if n.is_i64()||n.is_u64()=>"integer",Value::Number(_)=>"number",Value::Array(_)=>"array",_=>"unsupported"}).collect::<Vec<_>>();
 let mut required=spec["actualAnonymousInputRoleDescriptors"].as_array().into_iter().flatten().filter_map(|r|r["actualAnonymousValueKind"].as_str()).collect::<Vec<_>>();
 if kinds.len()!=required.len(){return false;}
 // Exact integral current data may still inhabit a generally numerical
 // role; the full independent current-source type inventory decides that.
 required.sort_by_key(|k|*k=="number");for kind in required{let Some(at)=kinds.iter().position(|k|*k==kind||kind=="number"&&*k=="integer")else{return false;};kinds.swap_remove(at);}
 src.rows.iter().enumerate().filter(|(i,r)|*i!=target&&cell(r,&step.output).is_some()&&step.input.iter().zip(&base).all(|(p,v)|cell(r,p)==Some(*v))).take(2).count()==2
}
pub(super) struct Batch{pub reports:Vec<Value>,pub receipt:Value,pub cursor:Value,pub complete:bool}
/// All currently possible bindings are considered before a conditional
/// conclusion is delivered; no observed target outcome selects coordinates.
/// One archive's current peer computation is never a new qualification.
pub(super) fn evaluate(s:&Interaction,obs:&Value,proofs:&[Value],prior:&Value,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Batch,String>{
 if proofs.is_empty(){return Ok(Batch{reports:vec![],receipt:json!({"actualArchivedRepresentationSearchComplete":true}),cursor:Value::Null,complete:true});}
 let scope=hash(&json!(["productive-current-role-binding/3",s.source,hash(&s.text),s.meaning,proofs.iter().map(|p|&p["actualOriginalRepresentationWitnessDigest"]).collect::<Vec<_>>(),obs.as_array().into_iter().flatten().map(|r|json!([r["sourceId"],r["sourceSha256"],r["sourceScopeDigest"],r["originalIndependentWitnessSha256s"],r["selectedPointers"]])).collect::<Vec<_>>()]).to_string());
 let empty=Value::Null;let prior=if prior["scope"]==scope{prior}else{&empty};
 if prior["complete"]==true{let cursor:Cursor=serde_json::from_value(prior.clone()).map_err(|_|"E_INTEGRITY: completed archived representation current role frontier")?;return Ok(Batch{reports:cursor.reports,receipt:json!({"actualArchivedRepresentationSearchComplete":true,"actualCurrentSourceRoleBindingsCompared":cursor.compared,"actualCurrentSourceRoleBindingsPrepared":cursor.prepared,"actualExactCompletedCurrentArchiveSearchReused":true}),cursor:prior.clone(),complete:true});}
 let inventory=match source_tables(s,obs,proofs,memory/2,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(Batch{reports:vec![],receipt:json!({"actualArchivedRepresentationSearchComplete":false,"actualResourceBlocker":e}),cursor:prior.clone(),complete:false}),Err(e)=>return Err(e)};
 let mut cursor=if prior.is_null(){Cursor{scope:scope.clone(),basis:inventory.identity.clone(),at:0,stack:vec![],reports:vec![],compared:0,prepared:0,pending_computed:None,complete:false}}else{serde_json::from_value(prior.clone()).map_err(|_|"E_INTEGRITY: archived representation current role frontier")?};if cursor.basis!=inventory.identity{return Err("E_SCOPE: original archived representation request/source inventory changed".into());}
 if inventory.plans.is_empty(){cursor.complete=true;}
 let mut blocker=Value::Null;
 while !cursor.complete&&*work>0{
  stop(c)?;let before=json!(&cursor);
  let pending=cursor.pending_computed.clone();let resumed=pending.is_some();
  let item=if let Some(p)=&pending{Some((p.at,p.coordinates.clone(),p.base.clone()))}else{*work-=1;next(&mut cursor,&inventory.plans)};
  let occupied=super::super::super::serialized_extent(&cursor)?.saturating_mul(2).saturating_add(inventory.extent);
  if occupied>memory{cursor=serde_json::from_value(before).map_err(|e|e.to_string())?;blocker=json!({"kind":"memory","actualCurrentArchiveRoleSearchRetained":true});break;}
  let Some((at,coordinates,base))=item else{continue;};let plan=&inventory.plans[at];let src=&inventory.sources[plan.source];let proof=&proofs[plan.proof];let q=&proof["actualIndependentQualification"];
  let base_paths=base.iter().map(|i|plan.roles[coordinates[*i]].clone()).collect::<Vec<_>>();let extra=coordinates.iter().enumerate().filter(|(i,_)|!base.contains(i)).map(|(_,i)|plan.roles[*i].clone()).collect::<Vec<_>>();
  let step=Step{rule:q["recoverablePredecessorRuleDigest"].as_str().unwrap_or("").into(),profile:proof["actualOriginalRepresentationWitnessDigest"].as_str().unwrap_or("").into(),relation:"minimal-joint-context-determines-role".into(),input:base_paths,output:plan.outcome.clone(),roots:strings(&proof["actualOriginalSourceRoots"]),history:strings(&proof["actualCompleteOriginalSourceContentPins"]),ordinary_scope_admitted:false};
  let mut current=if plan.computed{
   // Native VM and all alternative input-only role assignments continue
   // under the next real resource grant. Never restart a long computation
   // simply because the owner-visible binding search has yielded.
   if !resumed{let cost=(src.rows.len()as u64).saturating_mul(step.input.len()as u64).div_ceil(16).max(1);if cost>*work{cursor=serde_json::from_value(before).map_err(|e|e.to_string())?;blocker=json!({"kind":"work-grant","minimumNextWork":cost});break;}*work-=cost;cursor.prepared+=1;if !possible_current_peer_context(src,&step,plan.target,&extra,&q["actualInventedRepresentation"]){continue;}}
   let matcher=pending.map(|p|p.matcher).unwrap_or(Value::Null);let remaining=memory.saturating_sub(occupied);
   let(found,next,done)=computed_relation::conditional_binding(src,&step,&extra,&q["actualInventedRepresentation"],&matcher,work,remaining,c)?;
   if !done{cursor.pending_computed=Some(PendingComputed{at,coordinates,base,matcher:next});blocker=json!({"kind":"work-or-memory-grant","actualCurrentComputedRoleBindingRetained":true});break;}
   cursor.pending_computed=None;cursor.compared+=1;let Some(value)=found else{continue;};value
  }else{
   let known=src.rows.iter().filter(|r|cell(r,&plan.outcome).is_some()).collect::<Vec<_>>();let cost=(known.len()as u64).saturating_mul((plan.width as u64).saturating_pow(2).saturating_add(1));
   if cost>*work{cursor=serde_json::from_value(before).map_err(|e|e.to_string())?;blocker=json!({"kind":"work-grant","minimumNextWork":cost.saturating_add(1)});break;}*work-=cost;cursor.prepared+=1;
   let Some(spec)=crate::cognition::goal_competence_acquisition::native_context_coordinate_spec(&known,&step.input,&extra)else{continue;};if spec!=q["actualInventedRepresentation"]{continue;}
   let problem=match search::problem(src,&step,work,memory/4,false,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{cursor=serde_json::from_value(before).map_err(|e|e.to_string())?;blocker=json!({"kind":"work-grant","actualCurrentArchiveSourceRoleAnalysisDeferred":e});break;},Err(e)=>return Err(e)};
   let selected=extra.iter().map(|p|problem.columns.iter().position(|v|v.path==*p)).collect::<Option<BTreeSet<_>>>();let Some(selected)=selected else{continue;};
   let cost=(src.rows.len()as u64).saturating_mul((plan.width as u64).saturating_add(1)).saturating_mul(4).saturating_add((src.rows.len()as u64).saturating_pow(2));if cost>*work{cursor=serde_json::from_value(before).map_err(|e|e.to_string())?;blocker=json!({"kind":"work-grant","minimumNextWork":cost.saturating_add(1)});break;}*work-=cost;cursor.compared+=1;
   search::assessment(src,&step,&problem,&selected,None)
  };
  if current["actualCurrentConditionalSourceRowsCompletelySupported"]!=true{continue;}
  let target=plan.target as u64;let Some(rows)=current["currentConditionalRepairedInferences"].as_array_mut()else{continue;};rows.retain(|r|r["targetOriginalRowOrdinal"].as_u64()==Some(target));if rows.is_empty(){continue;}
  if let Some(axis)=&inventory.axes[plan.source]{
   let original_at=inventory.origins[plan.source];let Some(original)=obs.get(original_at)else{continue;};let Some(container)=inventory.containers.get(&(original_at,src.path.clone()))else{continue;};
   let mut grounded=Vec::new();for mut row in std::mem::take(rows){if let Some(proof)=archive_carrier::receipt(axis,src,&row,original,container)?{row["actualLosslessCurrentSourceCarrierReceipt"]=proof;if plan.original_key_reference{row["actualOwnerReferencedOriginalAxisKey"]=json!(axis.key(plan.target));}grounded.push(row);}}
   *rows=grounded;if rows.is_empty(){continue;}
  }
  let mut qualification=q.clone();qualification[if plan.computed{"actualLiveComputedSourceWitnessDigest"}else{"actualArchiveSourceWitnessDigest"}]=proof["actualOriginalRepresentationWitnessDigest"].clone();qualification["actualCurrentArchivedRepresentationConditionalTransferOnly"]=json!(!plan.computed);qualification["actualCurrentLiveComputedConditionalTransferOnly"]=json!(plan.computed);qualification["actualNewIndependentQualificationClaimed"]=json!(false);
  let report=json!({"sourceId":src.id,"sourceScopeDigest":src.scope,"currentSourceCollectionPointer":src.path,"originalCurrentSourcePins":src.pins,"candidateQualification":qualification,"currentCandidateComparison":current,"uniquelyPreferredOnFitEvidence":true,"actualInventedMultiCoordinateRepresentation":true,"actualCurrentSourceExcludedFromPriorQualification":true,"actualCurrentArchiveRoleBindingUsesOriginalOwnerReferences":!plan.computed,"actualCurrentLiveComputedRoleBindingUsesOriginalOwnerReferences":plan.computed,"actualComputedContextPeerRelation":plan.computed,"actualOriginalPredecessorProfileRequired":false,"actualCurrentOutputLabelsUsedToSelectRoleCoordinates":false,"actualOriginalKnownOutcomesUsedToAdmitCurrentConditionalHypothesis":true,"actualAllCurrentRoleHypothesesRequireAgreementBeforeDelivery":true});
  if !cursor.reports.contains(&report){cursor.reports.push(report);}
 }
 if !cursor.complete&&blocker.is_null(){blocker=json!({"kind":"work-grant"});}let receipt=json!({"actualArchivedRepresentationSearchComplete":cursor.complete,"actualCurrentSourceRoleBindingCandidateCount":inventory.plans.len(),"actualCurrentSourceRoleBindingsCompared":cursor.compared,"actualCurrentSourceRoleBindingsPrepared":cursor.prepared,"actualCurrentLiveComputedRoleBindingPending":cursor.pending_computed.is_some(),"actualResourceBlocker":blocker,"actualCurrentArchiveSourceProofOnly":true,"actualIndependentCompetenceQualificationClaimed":false,"externalEffectsAuthorized":false});Ok(Batch{reports:cursor.reports.clone(),receipt,cursor:json!(cursor),complete:cursor.complete})
}
