//! Deterministic cooperative scheduling for original source-owned coroutines.
//! Each task retains its actual continuation frames and shares the same
//! isolated lexical/mutable value heap. Virtual timers never consult a clock,
//! perform host IO, or obtain a provider. Suspension occurs only at actual
//! source await/yield boundaries, not at arbitrary implementation steps.
use super::*;
use std::collections::{BTreeSet,VecDeque};
const TASK_SCHEMA:&str="asterion.native.source-task/1";
const GROUP_SCHEMA:&str="asterion.native.source-task-group/1";
const GENERATOR_SCHEMA:&str="asterion.native.source-async-generator/1";
const SYNC_GENERATOR_SCHEMA:&str="asterion.native.source-generator/1";
const GROUP_INPUT:&str="asterion.native.source-task-group-input/1";
const COROUTINE_SCHEMA:&str="asterion.native.source-coroutine/1";
fn task_ref(id:u64)->Value{json!({"schema":TASK_SCHEMA,"id":id})}
fn task_id(value:&Value)->Option<u64>{if value.as_object().is_some_and(|o|o.len()==2)&&matches!(value["schema"].as_str(),Some(TASK_SCHEMA|GROUP_SCHEMA)){value["id"].as_u64()}else{None}}
fn generator_id(value:&Value)->Option<u64>{if value.as_object().is_some_and(|o|o.len()==2)&&matches!(value["schema"].as_str(),Some(GENERATOR_SCHEMA|SYNC_GENERATOR_SCHEMA)){value["id"].as_u64()}else{None}}
fn generator_ref(id:u64,synchronous:bool)->Value{json!({"schema":if synchronous{SYNC_GENERATOR_SCHEMA}else{GENERATOR_SCHEMA},"id":id})}
fn group_ref(id:u64)->Value{json!({"schema":GROUP_SCHEMA,"id":id})}
fn exception(class:&str,message:&str)->Value{native_program::source_exception::domain(class,message).descriptor}
fn iteration_stop(synchronous:bool,value:Value)->Value{if synchronous{let mut result=exception("StopIteration","source generator exhausted");result["arguments"]=if value.is_null(){json!([])}else{json!([value.clone()])};result["sourceIteratorReturnValue"]=value;result}else{exception("StopAsyncIteration","async generator exhausted")}}
fn error_string(value:&Value)->String{format!("E_SOURCE_EXCEPTION:{value}")}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(tag="kind",content="value",rename_all="camelCase")]
pub(super) enum Reply{Value(Value),Error(Value)}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(tag="kind",rename_all="camelCase")]
pub(super) enum Wait{Sleep{until:u64,result:Value},Tasks{ids:Vec<u64>,group:bool,return_exceptions:bool},CloseLoop{ids:Vec<u64>},Generator{id:u64,closing:bool}}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(tag="kind",content="value",rename_all="camelCase")]
enum Status{Ready,Waiting(Wait),Paused(Option<Reply>),Done(Reply)}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Task{
 frames:Vec<Frame>,#[serde(with="value_slot")]pending:Option<Value>,status:Status,
 #[serde(default,skip_serializing_if="Option::is_none")]reply:Option<Reply>,
 #[serde(default)]started:bool,#[serde(default)]cancelled:bool,#[serde(default)]completed:u64,#[serde(default)]name:String,
 #[serde(default)]generator:bool,#[serde(default)]synchronous_generator:bool,#[serde(default)]closing:bool,
 #[serde(default,skip_serializing_if="Vec::is_empty")]group_children:Vec<u64>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct Runtime{
 #[serde(default)]active:u64, next:u64, tasks:BTreeMap<u64,Task>, ready:VecDeque<u64>,
 #[serde(default,skip_serializing_if="Option::is_none")]pub(super) wait:Option<Wait>,
 #[serde(default,skip_serializing_if="Option::is_none")]reply:Option<Reply>,
 #[serde(default)]cancelled:bool,#[serde(default)]started:bool,#[serde(default)]active_name:String,#[serde(default)]loop_active:bool,
 #[serde(default)]active_generator:bool,#[serde(default)]active_synchronous_generator:bool,#[serde(default)]active_closing:bool,
 #[serde(default,with="value_slot")]yielded:Option<Value>,
 #[serde(default,skip_serializing_if="BTreeMap::is_empty")]generator_consumers:BTreeMap<u64,u64>,
 #[serde(default)]clock:u64,#[serde(default)]completion:u64,
 #[serde(default,skip_serializing_if="BTreeMap::is_empty")] waiters:BTreeMap<u64,BTreeSet<u64>>,
 #[serde(default,skip_serializing_if="BTreeMap::is_empty")] timers:BTreeMap<u64,BTreeSet<u64>>,
 #[serde(default,skip_serializing_if="BTreeSet::is_empty")] wake_candidates:BTreeSet<u64>,
 #[serde(default,skip_serializing_if="BTreeMap::is_empty")]group_pending:BTreeMap<u64,BTreeSet<u64>>,
 #[serde(default,skip_serializing_if="Option::is_none")]main:Option<Reply>,
 #[serde(default,skip_serializing_if="Option::is_none")]terminal_error:Option<Value>,
}
impl Default for Runtime{fn default()->Self{Self{active:0,next:1,tasks:BTreeMap::new(),ready:VecDeque::new(),wait:None,reply:None,cancelled:false,started:true,active_name:"Task-0".into(),loop_active:false,active_generator:false,active_synchronous_generator:false,active_closing:false,yielded:None,generator_consumers:BTreeMap::new(),clock:0,completion:0,waiters:BTreeMap::new(),timers:BTreeMap::new(),wake_candidates:BTreeSet::new(),group_pending:BTreeMap::new(),main:None,terminal_error:None}}}
impl Runtime{
 pub(super) fn idle(&self)->bool{self.active==0&&self.next==1&&self.tasks.is_empty()&&self.ready.is_empty()&&self.wait.is_none()&&self.reply.is_none()&&!self.cancelled&&self.main.is_none()&&self.terminal_error.is_none()&&self.clock==0&&!self.loop_active}
 pub(super) fn active_exists(&self,id:u64)->bool{id==self.active||self.tasks.contains_key(&id)}
 pub(super) fn terminal_error(&self)->Option<&Value>{self.terminal_error.as_ref()}
 pub(super) fn virtual_clock(&self)->u64{self.clock}
 pub(super) fn root_active(&self)->bool{self.active==0}
 pub(super) fn resident_bytes(&self)->u64{
  let frame_bytes=|f:&Frame|512u64.saturating_add(f.path.len()as u64).saturating_add(f.scope.bytes).saturating_add(f.values.iter().map(value_bytes).sum::<u64>()).saturating_add(value_bytes(&f.accumulator));
  let reply_bytes=|r:&Reply|match r{Reply::Value(v)|Reply::Error(v)=>value_bytes(v)};
  let wait_bytes=|w:&Wait|match w{Wait::Sleep{result,..}=>value_bytes(result)+128,Wait::Tasks{ids,..}|Wait::CloseLoop{ids}=>128+(ids.len()as u64)*32,Wait::Generator{..}=>128};
  let task_bytes=self.tasks.values().map(|t|512u64.saturating_add((t.group_children.len()as u64)*32).saturating_add(t.name.len()as u64).saturating_add(t.frames.iter().map(frame_bytes).sum::<u64>()).saturating_add(t.pending.as_ref().map(value_bytes).unwrap_or(0)).saturating_add(t.reply.as_ref().map(reply_bytes).unwrap_or(0)).saturating_add(match &t.status{Status::Waiting(w)=>wait_bytes(w),Status::Done(r)=>reply_bytes(r),Status::Paused(v)=>v.as_ref().map(reply_bytes).unwrap_or(0),Status::Ready=>0})).sum::<u64>();
  task_bytes.saturating_add(self.group_pending.values().map(|ids|128+(ids.len()as u64)*32).sum::<u64>()).saturating_add((self.generator_consumers.len()as u64)*64).saturating_add(self.yielded.as_ref().map(value_bytes).unwrap_or(0)).saturating_add(self.active_name.len()as u64).saturating_add((self.ready.len()as u64)*32).saturating_add(self.waiters.values().map(|ids|128+(ids.len()as u64)*32).sum::<u64>()).saturating_add(self.timers.values().map(|ids|128+(ids.len()as u64)*32).sum::<u64>()).saturating_add((self.wake_candidates.len()as u64)*32).saturating_add(self.wait.as_ref().map(wait_bytes).unwrap_or(0)).saturating_add(self.reply.as_ref().map(reply_bytes).unwrap_or(0)).saturating_add(self.main.as_ref().map(reply_bytes).unwrap_or(0)).saturating_add(self.terminal_error.as_ref().map(value_bytes).unwrap_or(0))
 }
 pub(super) fn validate(&self,m:&Machine)->Result<(),String>{
  if self.active>=self.next||self.tasks.keys().any(|id|*id>=self.next)||self.ready.iter().any(|id|!self.tasks.get(id).is_some_and(|t|matches!(&t.status,Status::Ready))){return Err("E_CONTINUATION: source task identity/ready queue".into());}
  if self.ready.iter().collect::<BTreeSet<_>>().len()!=self.ready.len(){return Err("E_CONTINUATION: duplicate source ready task".into());}
  for (dependency,ids) in &self.waiters{for id in ids{let Some(task)=self.tasks.get(id)else{return Err("E_CONTINUATION: source scheduler dependency index target missing".into());};if !matches!(&task.status,Status::Waiting(Wait::Tasks{ids,..}|Wait::CloseLoop{ids}) if ids.contains(dependency))&&!matches!(&task.status,Status::Waiting(Wait::Generator{id,..}) if id==dependency){return Err("E_CONTINUATION: source scheduler dependency index mismatch".into());}}}
  for (until,ids) in &self.timers{for id in ids{let Some(task)=self.tasks.get(id)else{return Err("E_CONTINUATION: source scheduler timer index target missing".into());};if !matches!(&task.status,Status::Waiting(Wait::Sleep{until:actual,..}) if actual==until){return Err("E_CONTINUATION: source scheduler timer index mismatch".into());}}}
  for task in self.tasks.values(){if task.frames.iter().any(|f|m.program.pointer(&f.path).is_none()||f.collection.is_some_and(|id|!m.collections.contains_key(&id))){return Err("E_CONTINUATION: task frame is outside original source computation".into());}if matches!(&task.status,Status::Done(_))&&(!task.frames.is_empty()||task.pending.is_some()){return Err("E_CONTINUATION: completed task retains execution frames".into());}}
  for (waiter,remaining) in &self.group_pending{if !self.tasks.get(waiter).is_some_and(|t|matches!(&t.status,Status::Waiting(Wait::Tasks{ids,group:true,..})if remaining.iter().all(|id|ids.contains(id)&&self.done(*id).is_none()))){return Err("E_CONTINUATION: source group dependency residual mismatch".into());}}
  for (generator,consumer) in &self.generator_consumers{if !self.active_exists(*generator)||!self.active_exists(*consumer){return Err("E_CONTINUATION: generator consumer identity".into());}}
  for task in self.tasks.values(){if task.synchronous_generator&&!task.generator{return Err("E_CONTINUATION: synchronous source generator identity mismatch".into());}if matches!(&task.status,Status::Paused(_))&&!task.generator{return Err("E_CONTINUATION: source pause outside generator".into());}}
  Ok(())
 }
 fn done(&self,id:u64)->Option<(&Reply,u64)>{self.tasks.get(&id).and_then(|task|if let Status::Done(reply)=&task.status{Some((reply,task.completed))}else{None})}
 fn wait_reply(&self,wait:&Wait)->Option<Reply>{match wait{
  Wait::Sleep{until,result}=>if *until<=self.clock{Some(Reply::Value(result.clone()))}else{None},
  Wait::CloseLoop{ids}=>if ids.iter().all(|id|self.done(*id).is_some()){Some(Reply::Value(Value::Null))}else{None},
  Wait::Generator{id,closing}=>{let task=self.tasks.get(id)?;match &task.status{
   Status::Paused(Some(reply))=>Some(if *closing{Reply::Error(exception("RuntimeError","async generator ignored GeneratorExit"))}else{reply.clone()}),
   Status::Done(Reply::Value(value))=>Some(if *closing{Reply::Value(Value::Null)}else{Reply::Error(iteration_stop(task.synchronous_generator,value.clone()))}),
   Status::Done(Reply::Error(error))=>Some(if *closing&&matches!(error["constructor"].as_str(),Some("GeneratorExit"|"StopAsyncIteration"|"StopIteration")){Reply::Value(Value::Null)}else{Reply::Error(error.clone())}),_=>None}},
  Wait::Tasks{ids,group,return_exceptions}=>{
   if !*group{return ids.first().and_then(|id|self.done(*id)).map(|(r,_)|r.clone());}
   if !*return_exceptions{if let Some((failure,_))=ids.iter().filter_map(|id|self.done(*id)).filter(|(reply,_)|matches!(reply,Reply::Error(_))).min_by_key(|(_,order)|*order){return Some(failure.clone());}}
   let mut values=vec![];for id in ids{let (reply,_)=self.done(*id)?;values.push(match reply{Reply::Value(v)=>v.clone(),Reply::Error(e)=>json!({"$python-projected-exception-value":e})});}Some(Reply::Value(json!(values)))
  }
 }}
 fn register_wait(&mut self,id:u64,wait:&Wait){if let Wait::Tasks{ids,group:true,..}=wait{let remaining=ids.iter().copied().filter(|dependency|self.done(*dependency).is_none()).collect();self.group_pending.insert(id,remaining);}match wait{Wait::Sleep{until,..}=>{self.timers.entry(*until).or_default().insert(id);},Wait::Tasks{ids,..}|Wait::CloseLoop{ids}=>for dependency in ids{self.waiters.entry(*dependency).or_default().insert(id);},Wait::Generator{id:dependency,..}=>{self.waiters.entry(*dependency).or_default().insert(id);}}self.wake_candidates.insert(id);}
 fn unregister_wait(&mut self,id:u64,wait:&Wait){self.group_pending.remove(&id);match wait{Wait::Sleep{until,..}=>{if let Some(ids)=self.timers.get_mut(until){ids.remove(&id);if ids.is_empty(){self.timers.remove(until);}}},Wait::Tasks{ids,..}|Wait::CloseLoop{ids}=>for dependency in ids{if let Some(waiters)=self.waiters.get_mut(dependency){waiters.remove(&id);if waiters.is_empty(){self.waiters.remove(dependency);}}},Wait::Generator{id:dependency,..}=>{if let Some(waiters)=self.waiters.get_mut(dependency){waiters.remove(&id);if waiters.is_empty(){self.waiters.remove(dependency);}}}}}
 fn notify_complete(&mut self,id:u64){if let Some(waiters)=self.waiters.remove(&id){let failed=self.done(id).is_some_and(|(r,_)|matches!(r,Reply::Error(_)));for waiter in waiters{let Some(pending)=self.group_pending.get_mut(&waiter)else{self.wake_candidates.insert(waiter);continue;};pending.remove(&id);let fail_fast=failed&&self.tasks.get(&waiter).is_some_and(|t|matches!(&t.status,Status::Waiting(Wait::Tasks{group:true,return_exceptions:false,..})));if pending.is_empty()||fail_fast{self.wake_candidates.insert(waiter);}}}}
 fn refresh(&mut self){
  let candidates=std::mem::take(&mut self.wake_candidates);for id in candidates{let ready=self.tasks.get(&id).and_then(|task|if let Status::Waiting(wait)=&task.status{let reply=if task.cancelled{Some(Reply::Error(exception("CancelledError","original source task cancelled")))}else{self.wait_reply(wait)};reply.map(|reply|(wait.clone(),reply))}else{None});if let Some((wait,reply))=ready{let synchronous=matches!(&wait,Wait::Generator{id:generator,..}if self.tasks.get(generator).is_some_and(|t|t.synchronous_generator));self.unregister_wait(id,&wait);if let Wait::Generator{id:generator,..}=&wait{self.generator_consumers.remove(generator);if let Some(t)=self.tasks.get_mut(generator){if matches!(&t.status,Status::Paused(Some(_))){t.status=Status::Paused(None);}}}if let Some(t)=self.tasks.get_mut(&id){t.status=Status::Ready;t.reply=Some(reply);if synchronous{self.ready.push_front(id);}else{self.ready.push_back(id);}}}}
 }
 fn request_cancel(&mut self,id:u64,seen:&mut BTreeSet<u64>)->bool{let mut pending=vec![id];let mut changed=false;while let Some(current)=pending.pop(){if !seen.insert(current){continue;}if current==self.active{self.cancelled=true;if current==id{changed=true;}continue;}let Some(task)=self.tasks.get_mut(&current)else{continue;};if matches!(&task.status,Status::Done(_)){continue;}if task.generator&&matches!(&task.status,Status::Paused(_)){
   if !task.started{task.status=Status::Done(Reply::Value(Value::Null));task.frames.clear();task.pending=None;task.reply=None;self.notify_complete(current);}else{task.status=Status::Ready;task.closing=true;task.reply=Some(Reply::Error(exception("GeneratorExit","async generator closed")));self.ready.push_back(current);}if current==id{changed=true;}continue;
  }pending.extend(task.group_children.iter().copied());task.cancelled=true;if current==id{changed=true;}self.wake_candidates.insert(current);if let Status::Waiting(Wait::Tasks{ids,..}|Wait::CloseLoop{ids})=&task.status{pending.extend(ids.iter().copied());}else if let Status::Waiting(Wait::Generator{id,..})=&task.status{pending.push(*id);}}changed}
}
fn complete_active(m:&mut Machine,reply:Reply)->Result<(),String>{
 let active=m.source_async.active;for f in m.frames.drain(..){if let Some(id)=f.collection{m.collections.remove(&id);}}m.pending=None;m.result=None;
 let rt=&mut m.source_async;rt.completion=rt.completion.checked_add(1).ok_or("E_RESOURCE: source task completion sequence")?;
 let reply=if rt.active_generator&&matches!(&reply,Reply::Error(e)if e.get("sourceAsyncContextExceptionToken").is_none()&&(e["constructor"]=="StopAsyncIteration"||e["constructor"]=="StopIteration")){Reply::Error(exception("RuntimeError",if rt.active_synchronous_generator{"generator raised an explicit iteration stop"}else{"async generator raised an explicit iteration stop"}))}else{reply};
 rt.tasks.insert(active,Task{frames:vec![],pending:None,status:Status::Done(reply.clone()),reply:None,started:true,cancelled:false,completed:rt.completion,name:rt.active_name.clone(),generator:rt.active_generator,synchronous_generator:rt.active_synchronous_generator,closing:rt.active_closing,group_children:vec![]});rt.notify_complete(active);rt.wait=None;rt.reply=None;rt.cancelled=false;
 if active==0{rt.main=Some(reply);let ids=rt.tasks.iter().filter(|(id,t)|**id!=0&&!matches!(&t.status,Status::Done(_))).map(|(id,_)|*id).collect::<Vec<_>>();for id in ids{rt.request_cancel(id,&mut BTreeSet::new());}}
 schedule(m)
}
fn save_wait(m:&mut Machine,wait:Wait){let rt=&mut m.source_async;let active=rt.active;let children=if rt.cancelled{match &wait{Wait::Tasks{ids,..}|Wait::CloseLoop{ids}=>ids.clone(),Wait::Generator{id,..}=>vec![*id],_=>vec![]}}else{vec![]};rt.register_wait(active,&wait);rt.tasks.insert(active,Task{frames:std::mem::take(&mut m.frames),pending:m.pending.take(),status:Status::Waiting(wait),reply:None,started:rt.started,cancelled:rt.cancelled,completed:0,name:rt.active_name.clone(),generator:rt.active_generator,synchronous_generator:rt.active_synchronous_generator,closing:rt.active_closing,group_children:vec![]});for id in children{if id!=active{rt.request_cancel(id,&mut BTreeSet::new());}}rt.reply=None;rt.cancelled=false;}
fn save_yield(m:&mut Machine,value:Value)->Result<(),String>{let rt=&mut m.source_async;let id=rt.active;if !rt.active_generator||rt.active_closing{return Err("E_INTEGRITY: source generator yielded outside admitted active lifecycle".into());}rt.tasks.insert(id,Task{frames:std::mem::take(&mut m.frames),pending:m.pending.take(),status:Status::Paused(Some(Reply::Value(value))),reply:None,started:true,cancelled:false,completed:0,name:rt.active_name.clone(),generator:true,synchronous_generator:rt.active_synchronous_generator,closing:false,group_children:vec![]});rt.notify_complete(id);rt.reply=None;rt.cancelled=false;schedule(m)}
fn schedule(m:&mut Machine)->Result<(),String>{
 loop{
  m.source_async.refresh();
  while let Some(id)=m.source_async.ready.pop_front(){
   let Some(mut task)=m.source_async.tasks.remove(&id)else{continue;};if !matches!(&task.status,Status::Ready){m.source_async.tasks.insert(id,task);continue;}
   if task.cancelled&&!task.started{m.source_async.completion=m.source_async.completion.checked_add(1).ok_or("E_RESOURCE: source task completion sequence")?;task.status=Status::Done(Reply::Error(exception("CancelledError","original source task cancelled before start")));task.frames.clear();task.pending=None;task.reply=None;task.completed=m.source_async.completion;m.source_async.tasks.insert(id,task);m.source_async.notify_complete(id);m.source_async.refresh();continue;}
   if task.cancelled&&task.started&&task.reply.is_some(){task.reply=Some(Reply::Error(exception("CancelledError","original source task cancelled")));}m.source_async.active=id;m.source_async.active_name=task.name;m.source_async.active_generator=task.generator;m.source_async.active_synchronous_generator=task.synchronous_generator;m.source_async.active_closing=task.closing;m.source_async.started=true;m.source_async.cancelled=task.cancelled;m.source_async.reply=task.reply.take();m.frames=task.frames;m.pending=task.pending;return Ok(());
  }
  if let Some(main)=m.source_async.main.clone(){if m.source_async.tasks.values().all(|t|matches!(&t.status,Status::Done(_))){match main{Reply::Value(value)=>m.result=Some(value),Reply::Error(error)=>{m.source_async.terminal_error=Some(error);m.result=Some(Value::Null);}}return Ok(());}}
  if let Some(next)=m.source_async.timers.keys().next().copied(){m.source_async.clock=m.source_async.clock.max(next);let due=m.source_async.timers.keys().copied().take_while(|until|*until<=m.source_async.clock).collect::<Vec<_>>();for until in due{if let Some(tasks)=m.source_async.timers.remove(&until){m.source_async.wake_candidates.extend(tasks);}}continue;}
  // No native source task can advance: deliver a source-level exceptional
  // completion to the original awaiting root instead of hanging the VM.
  if let Some(wait)=m.source_async.tasks.get(&0).and_then(|main|if let Status::Waiting(wait)=&main.status{Some(wait.clone())}else{None}){m.source_async.unregister_wait(0,&wait);if let Wait::Generator{id,..}=&wait{m.source_async.generator_consumers.remove(id);m.source_async.request_cancel(*id,&mut BTreeSet::new());}if let Some(main)=m.source_async.tasks.get_mut(&0){main.status=Status::Ready;main.reply=Some(Reply::Error(exception("RuntimeError","source coroutine dependency deadlock")));m.source_async.ready.push_back(0);continue;}}
  return Err("E_CONTINUATION: source scheduler has unresolved work without a ready or waiting root".into());
 }
}
/// Combined source-graph traversal hooks. A completed task and a mutable
/// cell may reference one another, so neither table may be swept in
/// isolation. Pending/scheduled tasks are always scheduler-owned roots.
pub(super) fn memo_pending(rt:&Runtime,program:&Value,identity:&str)->bool{rt.tasks.values().filter(|task|!matches!(&task.status,Status::Done(_))).flat_map(|task|&task.frames).any(|frame|frame.phase=="source-memo"&&program.pointer(&frame.path).is_some_and(|node|node["identity"]==identity))}
pub(super) fn referenced_tasks(value:&Value,found:&mut BTreeSet<u64>){if let Some(id)=task_id(value).or_else(||generator_id(value)){found.insert(id);}else if value["schema"]==GROUP_INPUT{found.extend(value["tasks"].as_array().into_iter().flatten().filter_map(Value::as_u64));}}
fn wait_roots(wait:&Wait,found:&mut BTreeSet<u64>,visit:&mut impl FnMut(&Value)){match wait{Wait::Tasks{ids,..}|Wait::CloseLoop{ids}=>found.extend(ids.iter().copied()),Wait::Sleep{result,..}=>visit(result),Wait::Generator{id,..}=>{found.insert(*id);}}}
fn reply_root(reply:&Reply,visit:&mut impl FnMut(&Value)){match reply{Reply::Value(v)|Reply::Error(v)=>visit(v)}}
impl Runtime{
 pub(super) fn initial_task_roots(&self,found:&mut BTreeSet<u64>,visit:&mut impl FnMut(&Value)){found.insert(0);found.insert(self.active);for(id,task)in &self.tasks{if !matches!(&task.status,Status::Done(_))&&!(task.generator&&!task.started&&matches!(&task.status,Status::Paused(None))){found.insert(*id);}}found.extend(self.generator_consumers.keys().copied());found.extend(self.generator_consumers.values().copied());if let Some(v)=&self.yielded{visit(v);}if let Some(w)=&self.wait{wait_roots(w,found,visit);}if let Some(r)=&self.reply{reply_root(r,visit);}if let Some(r)=&self.main{reply_root(r,visit);}if let Some(v)=&self.terminal_error{visit(v);}}
 pub(super) fn task_roots(&self,id:u64,found:&mut BTreeSet<u64>,visit:&mut impl FnMut(&Value)){if let Some(task)=self.tasks.get(&id){for frame in &task.frames{for v in frame.scope.values.values(){visit(&v.value);}for v in &frame.values{visit(v);}visit(&frame.accumulator);}if let Some(v)=&task.pending{visit(v);}if let Some(r)=&task.reply{reply_root(r,visit);}match &task.status{Status::Waiting(w)=>wait_roots(w,found,visit),Status::Done(r)=>reply_root(r,visit),Status::Paused(v)=>{if let Some(value)=v{reply_root(value,visit);}},Status::Ready=>{}}}}
 pub(super) fn retain_reachable_tasks(&mut self,found:&BTreeSet<u64>){self.tasks.retain(|id,t|found.contains(id)||(!matches!(&t.status,Status::Done(_))&&!(t.generator&&!t.started&&matches!(&t.status,Status::Paused(None)))));}
}
pub(super) fn operation_work(m:&Machine,expression:&Value)->u64{let op=expression["op"].as_str().unwrap_or("");match op{"source.async.gather"=>expression["value"]["value"].as_array().map_or(0,Vec::len)as u64*8+8,"source.async.group_join"=>expression["value"]["value"]["tasks"].as_array().map_or(0,Vec::len)as u64*4+1,"source.async.generator_request"|"source.async.generator_new"|"source.async.generator_yield"=>4,"source.async.await"=>expression["value"]["value"]["tasks"].as_array().map_or(1,Vec::len)as u64+1,"source.async.close"=>m.source_async.tasks.len()as u64+1,"source.async.task_method" if expression["method"]=="cancel"=>m.source_async.tasks.len()as u64+1,"source.async.spawn"=>8,_=>1}}
pub(super) fn defer_yield(m:&mut Machine,value:Value){m.source_async.yielded=Some(value);}
pub(super) fn after_success(m:&mut Machine)->Result<(),String>{
 if m.source_async.idle(){return Ok(());}
 if m.source_async.main.is_some()&&m.result.is_some()&&m.source_async.tasks.values().all(|t|matches!(&t.status,Status::Done(_))){return Ok(());}
 if let Some(value)=m.result.take(){return complete_active(m,Reply::Value(value));}
 if let Some(value)=m.source_async.yielded.take(){return save_yield(m,value);}if let Some(wait)=m.source_async.wait.take(){save_wait(m,wait);return schedule(m);}Ok(())
}
pub(super) fn unhandled(m:&mut Machine,error:&str)->Result<bool,String>{
 if m.source_async.idle(){return Ok(false);}let Some(error)=native_program::source_exception::from_continuation(error)else{return Ok(false);};complete_active(m,Reply::Error(error))?;Ok(true)
}
pub(super) fn resume(m:&mut Machine,operation:&str,memory:u64)->Result<Value,String>{let reply=m.source_async.reply.take().ok_or("E_CONTINUATION: source task resumed without actual completion")?;match reply{Reply::Value(value)=>{if operation=="source.async.close"{m.source_async.loop_active=false;}if operation=="source.async.group_join"{return source_mutable_vm::allocate(m,value,None,memory);}Ok(value)},Reply::Error(error)=>{if error["constructor"]=="CancelledError"{m.source_async.cancelled=false;}Err(error_string(&error))}}}
fn coroutine(m:&Machine,value:&Value)->Result<(u64,Value),String>{
 if value["schema"]!=COROUTINE_SCHEMA{return Err(source_cell_error("TypeError","source task requires an admitted coroutine"));}
 let id=cell_id(&value["cell"]).ok_or("E_TYPE: original coroutine cell identity")?;let cell=m.source_cells.get(&id).filter(|c|!c.container).ok_or("E_INTEGRITY: original coroutine is not in this execution")?;
 if !cell.initialized{return Err(source_cell_error("RuntimeError","cannot reuse already awaited source coroutine"));}Ok((id,cell.value.clone()))
}
fn dispatcher(m:&Machine)->Result<String,String>{let name="$python-source-runtime-await-dispatch/1";if m.program["functions"].get(name).is_none_or(|f|f["parameters"]!=json!(["task"])){return Err("E_SCOPE: original async dispatcher is not part of this source program".into());}Ok(format!("/functions/{}/body",pointer_key(name)))}
fn spawn_many(m:&mut Machine,values:&[Value],allow_existing:bool,memory:u64,work:u64,name:Option<String>)->Result<Vec<u64>,String>{
 if values.len()as u64>work{return Err("E_RESOURCE: source task allocation work".into());}let path=dispatcher(m)?;let mut staged=BTreeMap::<u64,(u64,Value)>::new();let mut result=vec![];let mut next=m.source_async.next;
 for value in values{if let Some(id)=task_id(value){if !allow_existing||!m.source_async.active_exists(id){return Err(source_cell_error("TypeError","source task is not an admitted coroutine or current task"));}result.push(id);continue;}
  let (cell,payload)=coroutine(m,value)?;if let Some((id,_))=staged.get(&cell){result.push(*id);continue;}let id=next;next=next.checked_add(1).ok_or("E_RESOURCE: source task identities")?;staged.insert(cell,(id,payload));result.push(id);
 }
 let added=staged.values().map(|(_,value)|1024+path.len()as u64+value_bytes(value)+name.as_ref().map_or(0,|n|n.len()as u64)).sum::<u64>();if live_bytes(m).saturating_add(added)>memory{return Err("E_RESOURCE: source task continuation memory".into());}
 // Every coroutine has been admitted before any is consumed. The original
 // declaration and argument/capture values now belong to the child stack.
 let mut ordered=staged.into_iter().collect::<Vec<_>>();ordered.sort_by_key(|(_, (id,_))|*id);
 for (cell,(id,payload)) in ordered{let slot=m.source_cells.get_mut(&cell).ok_or("E_INTEGRITY: original coroutine disappeared")?;slot.initialized=false;slot.value=Value::Null;let mut scope=ScopeData::default();scope.insert("task".into(),Arc::new(payload));let task=Task{frames:vec![Frame::new(path.clone(),Arc::new(scope),0)],pending:None,status:Status::Ready,reply:None,started:false,cancelled:false,completed:0,name:name.clone().unwrap_or_else(||format!("Task-{id}")),generator:false,synchronous_generator:false,closing:false,group_children:vec![]};m.source_async.tasks.insert(id,task);m.source_async.ready.push_back(id);}
 m.source_async.next=next;Ok(result)
}
pub(super) enum Action{Finish(Value),Suspend(Wait),Yield(Value)}
fn await_wait(m:&Machine,wait:Wait)->Result<Action,String>{if m.source_async.cancelled{return Ok(Action::Suspend(wait));}if let Some(reply)=m.source_async.wait_reply(&wait){match reply{Reply::Value(value)=>Ok(Action::Finish(value)),Reply::Error(error)=>Err(error_string(&error))}}else{Ok(Action::Suspend(wait))}}
fn install_frame(m:&mut Machine,path:String,parameter:&str,payload:Value,generator:bool,synchronous_generator:bool,memory:u64)->Result<u64,String>{
 if live_bytes(m).saturating_add(value_bytes(&payload)).saturating_add(1024+path.len()as u64)>memory{return Err("E_RESOURCE: source deferred continuation memory".into());}
 let id=m.source_async.next;let next=id.checked_add(1).ok_or("E_RESOURCE: source deferred task identities")?;let group_children=if payload["schema"]==GROUP_INPUT{payload["tasks"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect()}else{vec![]};let mut scope=ScopeData::default();scope.insert(parameter.into(),Arc::new(payload));
 let task=Task{frames:vec![Frame::new(path,Arc::new(scope),0)],pending:None,status:if generator{Status::Paused(None)}else{Status::Ready},reply:None,started:false,cancelled:false,completed:0,name:format!("{}-{id}",if synchronous_generator{"Generator"}else if generator{"AsyncGenerator"}else{"Task"}),generator,synchronous_generator,closing:false,group_children};
 m.source_async.next=next;m.source_async.tasks.insert(id,task);if !generator{m.source_async.ready.push_back(id);}Ok(id)
}
fn generator_request(m:&mut Machine,value:&Value,argument:&Value,mode:&str,memory:u64)->Result<Action,String>{
 if live_bytes(m).saturating_add(value_bytes(argument)).saturating_add(256)>memory{return Err("E_RESOURCE: source generator input continuation memory".into());}
 let id=generator_id(value).ok_or_else(||source_cell_error("TypeError","source object is not an admitted generator"))?;let synchronous=value["schema"]==SYNC_GENERATOR_SCHEMA;if !synchronous&&!m.source_async.loop_active{return Err(source_cell_error("RuntimeError","no original isolated async event loop is running"));}
 if id==m.source_async.active||m.source_async.generator_consumers.contains_key(&id){return Err(source_cell_error("RuntimeError","async generator is already running"));}
 let task=m.source_async.tasks.get_mut(&id).filter(|t|t.generator&&t.synchronous_generator==synchronous).ok_or("E_INTEGRITY: generator does not belong to this execution")?;
 if !matches!(mode,"next"|"send"|"close"|"throw"){return Err("E_TYPE: source async generator request mode".into());}if mode=="throw"&&(!argument.is_object()||argument["constructor"].as_str().is_none()){return Err(source_cell_error("TypeError","athrow needs an exact source exception value"));}let closing=mode=="close";match &task.status{
  Status::Done(_)=>return if closing{Ok(Action::Finish(Value::Null))}else if mode=="throw"{Err(error_string(argument))}else{Err(error_string(&iteration_stop(synchronous,Value::Null)))},
  Status::Paused(_)=>{},_=>return Err(source_cell_error("RuntimeError","async generator is already running")),
 }
 if !task.started{
  if closing{task.status=Status::Done(Reply::Value(Value::Null));task.frames.clear();task.pending=None;return Ok(Action::Finish(Value::Null));}
  if mode=="throw"{task.status=Status::Done(Reply::Error(argument.clone()));task.frames.clear();task.pending=None;return Err(error_string(argument));}
  if !argument.is_null(){return Err(source_cell_error("TypeError","cannot send a non-None value to a just-started async generator"));}
 }else{task.reply=Some(if closing{Reply::Error(exception("GeneratorExit","async generator closed"))}else if mode=="throw"{Reply::Error(argument.clone())}else{Reply::Value(argument.clone())});}
 task.status=Status::Ready;task.closing=closing;if synchronous{m.source_async.ready.push_front(id);}else{m.source_async.ready.push_back(id);}m.source_async.generator_consumers.insert(id,m.source_async.active);
 Ok(Action::Suspend(Wait::Generator{id,closing}))
}
fn validate_ids(m:&Machine,ids:&[u64])->Result<(),String>{if ids.iter().any(|id|!m.source_async.active_exists(*id)){return Err("E_INTEGRITY: source task reference does not belong to this execution".into());}Ok(())}
pub(super) fn primitive(m:&mut Machine,expression:&Value,memory:u64,work:u64)->Result<Action,String>{
 let op=expression["op"].as_str().ok_or("E_TYPE: native source async operation")?;let value=&expression["value"]["value"];
 if matches!(op,"source.async.spawn"|"source.async.gather"|"source.async.await"|"source.async.sleep"|"source.async.current"|"source.async.group_join")&&!m.source_async.loop_active{return Err(source_cell_error("RuntimeError","no original isolated async event loop is running"));}
 match op{
  "source.async.enter"=>{if m.source_async.loop_active{return Err(source_cell_error("RuntimeError","asyncio.run() cannot be called from a running source event loop"));}m.source_async.loop_active=true;Ok(Action::Finish(Value::Null))},
  "source.async.close"=>{if !m.source_async.loop_active{return Err("E_INTEGRITY: original async loop is not open".into());}let ids=m.source_async.tasks.iter().filter(|(id,t)|**id!=m.source_async.active&&!t.synchronous_generator&&!matches!(&t.status,Status::Done(_))).map(|(id,_)|*id).collect::<Vec<_>>();for id in &ids{m.source_async.request_cancel(*id,&mut BTreeSet::new());}if ids.is_empty(){m.source_async.loop_active=false;Ok(Action::Finish(Value::Null))}else{await_wait(m,Wait::CloseLoop{ids})}},
  "source.async.spawn"=>{let requested=&expression["name"]["value"];let name=if requested.is_null(){None}else{Some(requested.as_str().ok_or_else(||source_cell_error("TypeError","source task name must be represented text"))?.to_owned())};if expression["reuse"]==true{if let Some(id)=task_id(value){validate_ids(m,&[id])?;return Ok(Action::Finish(value.clone()));}}let ids=spawn_many(m,&[value.clone()],expression["reuse"]==true,memory,work,name)?;Ok(Action::Finish(task_ref(ids[0])))},
  "source.async.gather"=>{let values=value.as_array().ok_or("E_TYPE: original gather awaitable sequence")?;let return_exceptions=expression["returnExceptions"]["value"].as_bool().ok_or("E_TYPE: source gather return_exceptions flag")?;
   let name="$python-native-source-group-join/1";if m.program["functions"].get(name).is_none_or(|f|f["parameters"]!=json!(["group"])){return Err("E_SCOPE: original group completion function absent".into());}let path=format!("/functions/{}/body",pointer_key(name));
   let reserve=1536u64.saturating_add(path.len()as u64).saturating_add((values.len()as u64).saturating_mul(64));let ids=spawn_many(m,values,true,memory.checked_sub(reserve).ok_or("E_RESOURCE: source group retention")?,work,None)?;
   let payload=json!({"schema":GROUP_INPUT,"tasks":ids,"returnExceptions":return_exceptions});let group=install_frame(m,path,"group",payload,false,false,memory)?;Ok(Action::Finish(group_ref(group)))},
  "source.async.group_join"=>{if value["schema"]!=GROUP_INPUT{return Err("E_INTEGRITY: source group input identity".into());}let ids=value["tasks"].as_array().ok_or("E_TYPE: source gather task identifiers")?.iter().map(|id|id.as_u64().ok_or("E_TYPE: source gather task identifier")).collect::<Result<Vec<_>,_>>()?;validate_ids(m,&ids)?;let action=await_wait(m,Wait::Tasks{ids,group:true,return_exceptions:value["returnExceptions"].as_bool().ok_or("E_TYPE: source gather exception mode")?})?;match action{Action::Finish(value)=>Ok(Action::Finish(source_mutable_vm::allocate(m,value,None,memory)?)),other=>Ok(other)}},
  "source.async.await"=>{let id=task_id(value).ok_or_else(||source_cell_error("TypeError","source object is not an admitted task or gather future"))?;validate_ids(m,&[id])?;await_wait(m,Wait::Tasks{ids:vec![id],group:false,return_exceptions:false})},
  "source.async.generator_new"=>{let path=dispatcher(m)?;let synchronous=expression["synchronous"]==true;let id=install_frame(m,path,"task",value.clone(),true,synchronous,memory)?;Ok(Action::Finish(generator_ref(id,synchronous)))},
  "source.async.generator_request"=>generator_request(m,value,&expression["argument"]["value"],expression["mode"].as_str().ok_or("E_TYPE: source generator pull mode")?,memory),
  "source.async.generator_yield"=>{if !m.source_async.active_generator{return Err(source_cell_error("RuntimeError","yield is outside admitted generator"));}if !m.source_async.active_synchronous_generator&&!m.source_async.loop_active{return Err(source_cell_error("RuntimeError","no async event loop is running for original async generator"));}if m.source_async.active_closing{return Err(source_cell_error("RuntimeError","async generator ignored GeneratorExit"));}Ok(Action::Yield(value.clone()))},
  "source.async.sleep"=>{let seconds=value.as_f64().filter(|v|v.is_finite()).ok_or_else(||source_cell_error("TypeError","source virtual sleep requires finite seconds"))?;let ticks=(seconds.max(0.0)*1_000_000_000.0).ceil();if ticks>=u64::MAX as f64{return Err("E_RESOURCE: source virtual timer range".into());}let until=m.source_async.clock.checked_add(ticks as u64).ok_or("E_RESOURCE: source virtual timer extent")?;Ok(Action::Suspend(Wait::Sleep{until,result:expression["result"]["value"].clone()}))},
  "source.async.current"=>{let mut id=m.source_async.active;let mut seen=BTreeSet::new();while seen.insert(id){if let Some(parent)=m.source_async.generator_consumers.get(&id){id=*parent;}else{break;}}Ok(Action::Finish(task_ref(id)))},
  "source.async.task_method"=>{let id=task_id(value).ok_or_else(||source_cell_error("AttributeError","source value is not a native task"))?;validate_ids(m,&[id])?;let method=expression["method"].as_str().ok_or("E_TYPE: source task method selector")?;
   if method=="cancel"{let changed=m.source_async.request_cancel(id,&mut BTreeSet::new());return Ok(Action::Finish(json!(changed)));}
   if matches!(method,"get_name"|"set_name"){if value["schema"]!=TASK_SCHEMA{return Err(source_cell_error("AttributeError","source Future has no task name"));}if method=="set_name"{let name=expression["argument"]["value"].as_str().ok_or_else(||source_cell_error("TypeError","source task name must be represented text"))?.to_owned();if live_bytes(m).saturating_add(name.len()as u64)>memory{return Err("E_RESOURCE: source task name retention".into());}if id==m.source_async.active{m.source_async.active_name=name;}else{m.source_async.tasks.get_mut(&id).ok_or("E_INTEGRITY: source task name receiver")?.name=name;}return Ok(Action::Finish(Value::Null));}return Ok(Action::Finish(json!(if id==m.source_async.active{&m.source_async.active_name}else{&m.source_async.tasks.get(&id).ok_or("E_INTEGRITY: source task name receiver")?.name})));}
   let outcome=m.source_async.done(id).map(|(reply,_)|reply);match method{
    "done"=>Ok(Action::Finish(json!(outcome.is_some()))),"cancelled"=>Ok(Action::Finish(json!(outcome.is_some_and(|r|matches!(r,Reply::Error(e)if e["constructor"]=="CancelledError"))))),
    "result"|"exception"=>match outcome{None=>Err(source_cell_error("InvalidStateError","original source task is not done")),Some(Reply::Value(v))=>Ok(Action::Finish(if method=="result"{v.clone()}else{Value::Null})),Some(Reply::Error(e))=>if method=="result"||e["constructor"]=="CancelledError"{Err(error_string(e))}else{Ok(Action::Finish(json!({"$python-projected-exception-value":e})))}},_=>Err("E_TYPE: source task method selector".into())}
  },
  _=>Err("E_CONTINUATION: unknown original source asynchronous operation".into())
 }
}
