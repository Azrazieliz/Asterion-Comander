//! Renewable backward architecture search over original, exact source
//! interfaces. A stack of unfinished typed requirements replaces recursive
//! fixed depth, partial-plan beam and permanent architecture limits. Every
//! restored frontier is reconciled with current source roles and dependency
//! invariants; no checkpoint grants execution or publication authority.
use super::*;
use serde::{Deserialize,Serialize};

#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd,Serialize,Deserialize)]
enum Need{Output(String),Argument(usize,String)}
#[derive(Clone,PartialEq,Serialize,Deserialize)]
struct State{plan:Plan,pending:Vec<Need>,choice:usize}
pub(super) struct ResultSet{pub plans:Vec<Plan>,pub work:u64,pub prior_work:u64,pub suspended:bool,pub ambiguous:bool,pub continuation:Value,pub retry_lowering:Value,pub reason:Value}
const SCHEMA:&str="asterion.control.original-source-architecture-search-frontier/1";
const DOMAIN:&str="control.original-source-architecture-search-frontier";
fn source_fields(port:&Port)->Option<&serde_json::Map<String,Value>>{
 let shape=&port.signature["inputProjection"]["shape"];let fields=shape["fields"].as_object()?;(shape["kind"]=="record"&&fields.keys().all(|n|!source_projection::record_field_optional(shape,n))).then_some(fields)
}
fn source_field<'a>(ports:&[&'a Port],i:usize,key:&str)->Option<&'a Value>{
 let port=*ports.get(i)?;let shape=&port.signature["returnProjection"]["shape"];
 if key.is_empty(){Some(shape)}else{if shape["kind"]!="record"||source_projection::record_field_optional(shape,key){return None;}shape["fields"].get(key)}
}
fn type_relation(source:&Value,target:&Value,strict:bool)->bool{source==target||!strict&&control_source_compiler::value_projection::implies(source,target).unwrap_or(false)}
fn narrowed(a:&Value,z:&Value,strict:bool)->Option<Value>{
 if type_relation(a,z,strict){return Some(a.clone());}if type_relation(z,a,strict){return Some(z.clone());}
 if strict{return None;}crate::cognition::engineering::repository_system_invention::source_shape_intersection(a,z,0)
}
fn spec<'a>(need:&'a Need,ports:&'a[&'a Port])->Option<(&'a str,Option<&'a Value>,bool)>{
 match need{Need::Output(name)=>Some((name,None,true)),Need::Argument(i,name)=>Some((name,Some(source_fields(ports.get(*i)?)?.get(name)?),false))}
}
fn choices(need:&Need,ports:&[&Port],intent:&Intent,strict:bool)->Vec<From>{
 let Some((key,want,force))=spec(need,ports)else{return vec![];};let matching=|n:&str|n==key||same_role(n,key);
 if !force{let names=intent.inputs.keys().filter(|n|matching(n)).cloned().map(From::Public).collect::<Vec<_>>();if !names.is_empty(){return names;}}
 let mut rows=Vec::new();for(i,p)in ports.iter().enumerate(){if source_fields(p).is_none(){continue;}let out=&p.signature["returnProjection"]["shape"];
  if out["kind"]=="record"{for(field,shape)in out["fields"].as_object().into_iter().flatten(){if matching(field)&&!source_projection::record_field_optional(out,field)&&want.is_none_or(|v|type_relation(shape,v,strict)){rows.push(From::Source(i,field.clone()));}}if !strict&&p.declaration.entry["symbol"].as_str().is_some_and(matching)&&want.is_none_or(|v|type_relation(out,v,strict)){rows.push(From::Source(i,String::new()));}}
  else if p.declaration.entry["symbol"].as_str().is_some_and(matching)&&want.is_none_or(|v|type_relation(out,v,strict)){rows.push(From::Source(i,String::new()));}
 }
 // Required physical source mechanisms rank first, but they no longer
 // erase competing compatible architecture choices.
 rows.sort_by_key(|from|match from{From::Source(i,_)=>!intent.required.contains(i),From::Public(_)=>false});rows
}
fn reaches(plan:&Plan,from:usize,target:usize)->bool{
 let mut visited=BTreeSet::new();let mut queue=vec![from];while let Some(i)=queue.pop(){if i==target{return true;}if !visited.insert(i){continue;}
  queue.extend(plan.nodes.get(&i).into_iter().flat_map(|m|m.values().filter_map(|v|if let From::Source(j,_)=v{Some(*j)}else{None})));
 }false
}
fn apply(state:&State,need:&Need,binding:&From,ports:&[&Port],strict:bool)->Option<State>{
 let mut child=state.clone();child.pending.pop()?;child.choice=0;
 let(_,want,_)=spec(need,ports)?;
 match binding{
  From::Public(name)=>{let want=want?;let shape=if let Some(current)=child.plan.public.get(name){narrowed(current,want,strict)?}else{want.clone()};child.plan.public.insert(name.clone(),shape);}
  From::Source(producer,_)=>{
   if let Need::Argument(consumer,_)=need{if reaches(&child.plan,*producer,*consumer){return None;}}
   if !child.plan.nodes.contains_key(producer){let fields=source_fields(ports.get(*producer)?)?;child.plan.nodes.insert(*producer,BTreeMap::new());child.pending.extend(fields.keys().rev().map(|name|Need::Argument(*producer,name.clone())));}
  }
 }
 match need{Need::Output(name)=>{if child.plan.outputs.insert(name.clone(),binding.clone()).is_some(){return None;}},Need::Argument(i,name)=>{if child.plan.nodes.get_mut(i)?.insert(name.clone(),binding.clone()).is_some(){return None;}}}
 Some(child)
}
fn scope(q:&Value,objective:&str,ports:&[&Port],intent:&Intent,strict:bool)->Result<String,String>{
 digest("control.original-source-architecture-search-scope",&json!({"originalObjectiveSha256":hash(objective),"originalSourceRoot":q["sourceRoot"],"actualTargetLanguage":q["targetLanguage"],"actualOpaqueSourceAbiRestriction":strict,"actualOriginalInputRoles":intent.inputs,"actualOriginalOutputRoles":intent.outputs,"actualOriginalRequiredSourceRoles":intent.required,"actualOriginalPhysicalSourcePorts":ports.iter().map(|p|json!({"entry":p.declaration.entry,"sourceLanguage":p.declaration.language,"signature":p.signature,"programDigest":p.program_digest,"actualSourceBindingSha256":hash(&p.actual_source_binding.to_string())})).collect::<Vec<_>>() }))
}
fn validate(state:&State,ports:&[&Port],intent:&Intent,strict:bool)->Result<(),String>{
 let mut needed=BTreeSet::new();let mut public_uses=BTreeMap::<String,Vec<&Value>>::new();for output in intent.outputs.keys(){if !state.plan.outputs.contains_key(output){needed.insert(Need::Output(output.clone()));}}
 if state.plan.outputs.keys().any(|k|!intent.outputs.contains_key(k)){return Err("E_INTEGRITY: restored source architecture output not original".into());}
 for (name,from)in &state.plan.outputs{if !choices(&Need::Output(name.clone()),ports,intent,strict).contains(from){return Err("E_INTEGRITY: restored original source output producer is inadmissible".into());}}
 for(i,rows)in &state.plan.nodes{let port=ports.get(*i).ok_or("E_INTEGRITY: restored original source architecture node absent")?;let fields=source_fields(port).ok_or("E_INTEGRITY: restored source architecture formal shape changed")?;
  if rows.keys().any(|k|!fields.contains_key(k)){return Err("E_INTEGRITY: restored original source formal role absent".into());}
  for(name,shape)in fields{let task=Need::Argument(*i,name.clone());if let Some(from)=rows.get(name){
    if !choices(&task,ports,intent,strict).contains(from){return Err("E_INTEGRITY: restored source architecture binding is inadmissible".into());}
    match from{From::Public(key)=>{public_uses.entry(key.clone()).or_default().push(shape);},From::Source(j,key)=>{if !state.plan.nodes.contains_key(j)||reaches(&state.plan,*j,*i)||source_field(ports,*j,key).is_none_or(|actual|!type_relation(actual,shape,strict)){return Err("E_INTEGRITY: restored architecture producer or dependency cycle".into());}}}
   }else{needed.insert(task);}
  }
 }
 if needed!=state.pending.iter().cloned().collect::<BTreeSet<_>>()||needed.len()!=state.pending.len(){return Err("E_INTEGRITY: restored source architecture pending obligations differ".into());}
 if public_uses.len()!=state.plan.public.len(){return Err("E_INTEGRITY: restored source architecture public role extent differs".into());}
 for(name,shapes)in public_uses{let actual=state.plan.public.get(&name).ok_or("E_INTEGRITY: restored original public role absent")?;let mut expected=(**shapes.first().ok_or("E_INTEGRITY: empty original public role constraint")?).clone();for shape in &shapes[1..]{expected=narrowed(&expected,shape,strict).ok_or("E_INTEGRITY: restored public role constraints conflict")?;}
  if !type_relation(actual,&expected,strict)||!type_relation(&expected,actual,strict){return Err("E_INTEGRITY: restored public value role constraint changed".into());}}
 let mut reachable=BTreeSet::new();let mut stack=state.plan.outputs.values().filter_map(|f|if let From::Source(i,_)=f{Some(*i)}else{None}).collect::<Vec<_>>();while let Some(i)=stack.pop(){if !reachable.insert(i){continue;}let rows=state.plan.nodes.get(&i).ok_or("E_INTEGRITY: restored original output source has no node")?;stack.extend(rows.values().filter_map(|f|if let From::Source(j,_)=f{Some(*j)}else{None}));}
 if reachable.len()!=state.plan.nodes.len(){return Err("E_INTEGRITY: restored source architecture has unrelated components".into());}
 if let Some(task)=state.pending.last(){if state.choice>choices(task,ports,intent,strict).len(){return Err("E_INTEGRITY: restored original architecture alternative ordinal".into());}}else if state.choice!=0{return Err("E_INTEGRITY: restored completed architecture has pending alternative".into());}
 Ok(())
}
fn state_pin(state:&State)->Result<String,String>{digest("control.original-source-architecture-state",&serde_json::to_value(state).map_err(|e|e.to_string())?)}
fn bytes(state:&State)->Result<u64,String>{Ok((serde_json::to_vec(state).map_err(|e|e.to_string())?.len()as u64).saturating_mul(3).saturating_add(384))}
pub(super) fn search(q:&Value,objective:&str,ports:&[&Port],intent:&Intent,strict:bool,b:&mut Budget,c:&AtomicBool)->Result<ResultSet,String>{
 let identity=scope(q,objective,ports,intent,strict)?;let mode=if strict{"opaque"}else{"linked"};let retained=&q["nativeOriginalSourceArchitectureSearchContinuation"];let mut work=0u64;let mut previous=0u64;let mut complete=BTreeMap::<String,Plan>::new();let mut stack=Vec::<State>::new();
 if retained.is_null(){stack.push(State{plan:Plan::default(),pending:intent.outputs.keys().rev().map(|name|Need::Output(name.clone())).collect(),choice:0});}
 else{let body=&retained["body"];if body["schema"]!=SCHEMA||retained["digest"]!=digest(DOMAIN,body)?||body["scope"]!=identity||body["mode"]!=mode||body["externalEffectsAuthorized"]!=false{return Err("E_PROVENANCE: exact original source architecture frontier scope changed".into());}
  previous=body["work"].as_u64().ok_or("E_INTEGRITY: original native source architecture work count")?;
  let trail=body["stackTrail"].as_array().ok_or("E_INTEGRITY: restored source architecture exact stack trail")?;
  let completed=body["completed"].as_array().ok_or("E_INTEGRITY: restored completed original architecture set")?;
  let restore_work=trail.len() as u64+completed.iter().map(|r|r["nodes"].as_object().into_iter().flatten().map(|(_,m)|m.as_object().map_or(1,|a|a.len()as u64+1)).sum::<u64>()+r["outputs"].as_object().map_or(0,|m|m.len()as u64)).sum::<u64>();
  let restore_primitive=restore_work.saturating_mul(ports.len()as u64+1);
  if restore_work>b.remaining_steps()||restore_primitive>b.remaining_primitive(){return Ok(ResultSet{plans:vec![],work:0,prior_work:previous,suspended:true,ambiguous:false,continuation:retained.clone(),retry_lowering:Value::Null,reason:json!("renewed-architecture-frontier-reopening-grant")});}
  b.spend(restore_work,restore_primitive)?;
  for row in completed{let plan:Plan=serde_json::from_value(row.clone()).map_err(|e|e.to_string())?;let state=State{plan:plan.clone(),pending:vec![],choice:0};validate(&state,ports,intent,strict)?;if !intent.required.iter().all(|i|plan.nodes.contains_key(i))||!intent.inputs.keys().all(|k|plan.public.contains_key(k)){return Err("E_INTEGRITY: restored architecture lacks original requested source obligations".into());}complete.insert(plan_value(&plan).to_string(),plan);}
  // Reconstruct the unfinished typed path from compact exact alternative
  // ordinals. Check every source state identity, not merely its cursor hash.
  for row in trail{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source architecture restoration".into());}
   let mut state=if let Some(parent)=stack.last(){let task=parent.pending.last().ok_or("E_INTEGRITY: completed architecture frontier ancestor")?;let options=choices(task,ports,intent,strict);let chosen=parent.choice.checked_sub(1).and_then(|i|options.get(i)).ok_or("E_INTEGRITY: restored source architecture ancestry alternative")?;apply(parent,task,chosen,ports,strict).ok_or("E_INTEGRITY: restored source architecture ancestry invalid")?}else{State{plan:Plan::default(),pending:intent.outputs.keys().rev().map(|name|Need::Output(name.clone())).collect(),choice:0}};
   state.choice=row["choice"].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("E_INTEGRITY: restored architecture alternative position")?;
   if row["stateDigest"]!=state_pin(&state)?||state.pending.last().map_or(state.choice!=0,|task|state.choice>choices(task,ports,intent,strict).len()){return Err("E_INTEGRITY: reconstructed exact original architecture state changed".into());}
   stack.push(state);
  }
 }
 let mut occupied=0u64;for s in &stack{occupied=occupied.saturating_add(bytes(s)?);}for plan in complete.values(){occupied=occupied.saturating_add(bytes(&State{plan:plan.clone(),pending:vec![],choice:0})?);}let memory=b.memory_limit()/4;let limit=q["grant"]["maxArchitectureSearchSteps"].as_u64().unwrap_or(b.remaining_steps()/2).min(b.remaining_steps());let mut reason=Value::Null;let mut cache=BTreeMap::<Need,Vec<From>>::new();let mut cache_bytes=0u64;
 while !stack.is_empty()&&complete.len()<2{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source architecture alternative search".into());}
  if work>=limit||b.remaining_steps()==0||b.remaining_primitive()==0{reason=json!("renewed-native-architecture-work-grant");break;}
  let at=stack.len()-1;let state=&stack[at];if let Some(need)=state.pending.last(){
   if !cache.contains_key(need){let primitive=ports.len()as u64+1;if b.remaining_primitive()<primitive{reason=json!("renewed-source-port-investigation-grant");break;}b.spend(1,primitive)?;work+=1;let options=choices(need,ports,intent,strict);let extent=(serde_json::to_vec(&options).map_err(|e|e.to_string())?.len()as u64).saturating_mul(2);if occupied.saturating_add(cache_bytes).saturating_add(extent)>memory{cache.clear();cache_bytes=0;}if occupied.saturating_add(extent)>memory{reason=json!("renewed-source-alternative-memory-grant");break;}cache_bytes=cache_bytes.saturating_add(extent);cache.insert(need.clone(),options);continue;}
   let options=&cache[need];if state.choice>=options.len(){occupied=occupied.saturating_sub(bytes(state)?);stack.pop();continue;}
   b.spend(1,1)?;work+=1;let mut child=apply(state,need,&options[state.choice],ports,strict);
   if let Some(child)=child.as_ref(){let size=bytes(child)?;if occupied.saturating_add(size)>memory{reason=json!("renewed-architecture-frontier-memory-grant");break;}if occupied.saturating_add(cache_bytes).saturating_add(size)>memory{cache.clear();cache_bytes=0;}occupied=occupied.saturating_add(size);}
   stack[at].choice+=1;if let Some(child)=child.take(){stack.push(child);}
  }else{let state=stack.pop().unwrap();occupied=occupied.saturating_sub(bytes(&state)?);if intent.required.iter().all(|i|state.plan.nodes.contains_key(i))&&intent.inputs.keys().all(|k|state.plan.public.contains_key(k)){let key=plan_value(&state.plan).to_string();if !complete.contains_key(&key){occupied=occupied.saturating_add(bytes(&state)?);complete.insert(key,state.plan);}}}
 }
 let ambiguous=complete.len()>1;let suspended=!stack.is_empty()&&!ambiguous;let plans=complete.into_values().collect::<Vec<_>>();
 let sealed=if suspended||!ambiguous&&plans.len()==1{let trail=stack.iter().map(|state|Ok(json!({"choice":state.choice,"stateDigest":state_pin(state)?}))).collect::<Result<Vec<_>,String>>()?;let body=json!({"schema":SCHEMA,"scope":identity,"mode":mode,"work":previous.saturating_add(work),"stackTrail":trail,"completed":plans,"actualExactFrontierReconstructableFromOriginalTypedSourceRoles":true,"externalEffectsAuthorized":false});let cursor=json!({"body":body,"digest":digest(DOMAIN,&body)?});b.memory(&cursor)?;cursor}else{Value::Null};
 let (continuation,retry_lowering)=if suspended{(sealed,Value::Null)}else{(Value::Null,sealed)};
 Ok(ResultSet{plans,work,prior_work:previous,suspended,ambiguous,continuation,retry_lowering,reason})
}
