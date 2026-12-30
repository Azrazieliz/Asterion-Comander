//! Resumable control flow for the existing WP09 `asterion.program/1` language.
//!
//! This is an execution adapter, not a second file format. Strict primitive
//! semantics are executed by WP09. The adapter retains the exact expression,
//! lexical bindings and collection/iteration cursor between physical grants.
//! Checkpoint digests detect corruption; authorization/authentication belong to
//! the existing encrypted host task store. A checkpoint is not a proof.
use crate::{native_program, operative::{Budget, Limits}};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
#[path="native_source_mutable_vm.rs"]mod source_mutable_vm;
#[path="native_source_async_vm.rs"]mod source_async_vm;
use std::{collections::BTreeMap, sync::{Arc, atomic::{AtomicBool, Ordering}}, time::Instant};

// Version 3 retains logical depth and uses an exact streaming seal; version 2
// tagged-null checkpoints migrate without replaying committed computation.
const SCHEMA: &str = "asterion.control.program-continuation/3";
const LEGACY_SCHEMA:&str="asterion.control.program-continuation/2";
type Scope = Arc<ScopeData>;
#[derive(Clone,Debug)]
struct ResidentValue{value:Arc<Value>,bytes:u64}
#[derive(Clone,Debug,Default)]
struct ScopeData{values:BTreeMap<String,ResidentValue>,bytes:u64}
impl ScopeData{
    fn get(&self,key:&str)->Option<&Arc<Value>>{self.values.get(key).map(|v|&v.value)}
    fn insert(&mut self,key:String,value:Arc<Value>){
        // The value is immutable for its whole binding lifetime. Count it once
        // when inserted, then preserve the exact conservative count through
        // shared frames and copy-on-write lexical maps.
        let bytes=128u64.saturating_add(key.len()as u64).saturating_add(value_bytes(&value));
        let prior=self.values.insert(key,ResidentValue{value,bytes}).map_or(0,|v|v.bytes);
        self.bytes=self.bytes.saturating_sub(prior).saturating_add(bytes);
    }
}
impl Serialize for ScopeData{
    fn serialize<S:serde::Serializer>(&self,serializer:S)->Result<S::Ok,S::Error>{
        use serde::ser::SerializeMap;
        let mut map=serializer.serialize_map(Some(self.values.len()))?;
        for(key,value)in &self.values{map.serialize_entry(key,&value.value)?;}
        map.end()
    }
}
impl<'de> Deserialize<'de> for ScopeData{
    fn deserialize<D:serde::Deserializer<'de>>(deserializer:D)->Result<Self,D::Error>{
        let values=BTreeMap::<String,Arc<Value>>::deserialize(deserializer)?;
        let mut scope=Self::default();for(key,value)in values{scope.insert(key,value);}Ok(scope)
    }
}
fn zero_u32(value:&u32)->bool{*value==0}
fn zero_u64(value:&u64)->bool{*value==0}
fn zero_usize(value:&usize)->bool{*value==0}

/// Optional host observations are deliberately outside the computational seal.
/// They affect neither the state transition nor any correctness/proof receipt.
#[derive(Default)]
struct Profile{enabled:bool,phases:BTreeMap<&'static str,u64>}
impl Profile{
    fn new(grant:&Value)->Self{Self{enabled:grant["profile"]==true,..Default::default()}}
    fn start(&self)->Option<Instant>{self.enabled.then(Instant::now)}
    fn record(&mut self,phase:&'static str,start:Option<Instant>){
        if let Some(start)=start{self.phases.insert(phase,u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX));}
    }
}

mod value_slot {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use serde_json::Value;
    #[derive(Serialize,Deserialize)]
    #[serde(tag="state",content="value",rename_all="camelCase")]
    enum Slot<T>{Empty,Value(T)}
    pub fn serialize<S:Serializer>(value:&Option<Value>,serializer:S)->Result<S::Ok,S::Error>{
        match value{None=>Slot::<&Value>::Empty.serialize(serializer),Some(value)=>Slot::Value(value).serialize(serializer)}
    }
    pub fn deserialize<'de,D:Deserializer<'de>>(deserializer:D)->Result<Option<Value>,D::Error>{
        Ok(match Slot::<Value>::deserialize(deserializer)?{Slot::Empty=>None,Slot::Value(value)=>Some(value)})
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Frame {
    path: String,
    #[serde(default,skip_serializing_if="zero_u32")] depth: u32,
    scope: Scope,
    phase: String,
    #[serde(default,skip_serializing_if="zero_usize")] index: usize,
    #[serde(default,skip_serializing_if="Vec::is_empty")] paths: Vec<String>,
    #[serde(default,skip_serializing_if="Vec::is_empty")] values: Vec<Value>,
    #[serde(default,skip_serializing_if="Option::is_none")] collection: Option<u64>,
    #[serde(default,skip_serializing_if="Value::is_null")] accumulator: Value,
    #[serde(default,skip_serializing_if="zero_u64")] maximum: u64,
    #[serde(default,skip_serializing_if="zero_u64")] iterations: u64,
}
impl Frame {
    fn new(path: String, scope: Scope, depth:u32) -> Self {
        Self { path, scope, depth, phase: "enter".into(), index: 0, paths: vec![], values: vec![],
            collection:None, accumulator: Value::Null, maximum: 0, iterations: 0 }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Machine {
    schema: String,
    program: Arc<Value>,
    input: Arc<Value>,
    program_digest: String,
    input_digest: String,
    frames: Vec<Frame>,
    #[serde(with="value_slot")]
    pending: Option<Value>,
    #[serde(with="value_slot")]
    result: Option<Value>,
    total_steps: u64,
    native_work: u64,
    revision: u64,
    collections:BTreeMap<u64,Collection>,
    next_collection:u64,
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")] source_cells:BTreeMap<u64,SourceCell>,
    #[serde(default,skip_serializing_if="zero_u64")] next_source_cell:u64,
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")] source_defaults:BTreeMap<String,Value>,
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")] source_module_values:BTreeMap<String,Value>,
    #[serde(default,skip_serializing_if="source_async_vm::Runtime::idle")] source_async:source_async_vm::Runtime,
    base_bytes:u64,
    // Explicit evaluator-owned observer: only canonical call input pins
    // and multiplicity, never operands or a source-visible side channel.
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")] observed_calls:BTreeMap<String,BTreeMap<String,u64>>,
    #[serde(skip)] failed_native_work:u64,
    #[serde(skip)] source_internal_work:u64,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Collection{items:Vec<Value>,output:Vec<Value>,resident_bytes:u64}
/// A source lexical cell belongs only to one sealed execution, including
/// a resumed execution. It has no host address, file identity, or provider
/// authority. Distinct closures can share this exact cell, including cycles.
#[derive(Clone,Debug,Serialize,Deserialize)]
struct SourceCell{initialized:bool,value:Value,#[serde(default,skip_serializing_if="zero_bool")]container:bool,#[serde(default,skip_serializing_if="zero_bool")]container_set:bool,#[serde(default,skip_serializing_if="Option::is_none")]container_order:Option<Vec<String>>,#[serde(default,skip_serializing_if="zero_u64")]container_version:u64}
fn zero_bool(v:&bool)->bool{!*v}
const CELL_SCHEMA:&str="asterion.native.source-cell/1";
fn cell_ref(id:u64)->Value{json!({"$asterion-source-cell":id,"schema":CELL_SCHEMA})}
fn cell_id(value:&Value)->Option<u64>{if value.as_object().is_some_and(|o|o.len()==2)&&value["schema"]==CELL_SCHEMA{value["$asterion-source-cell"].as_u64()}else{None}}
fn cell_bytes(cell:&SourceCell)->u64{192u64.saturating_add(value_bytes(&cell.value)).saturating_add(cell.container_order.as_ref().map_or(0,|keys|keys.iter().map(|k|64+k.len()as u64).sum()))}
fn source_cell_error(class:&str,message:&str)->String{native_program::source_exception::domain(class,message).to_string()}
fn cell_primitive(m:&mut Machine,expression:&Value,memory:u64)->Result<Value,String>{
 let op=expression["op"].as_str().ok_or("E_CONTINUATION: source cell operation")?;let operand=&expression["value"]["value"];
 if matches!(op,"source.cell.module-read"|"source.cell.module-write"|"source.cell.module-delete"){
  let identity=expression["identity"].as_str().filter(|n|!n.is_empty()).ok_or("E_TYPE: original source module binding identity")?;
  return match op{
   "source.cell.module-read"=>{let value=m.source_module_values.get(identity).ok_or_else(||source_cell_error("NameError","original module name has not been initialized"))?;if live_bytes(m).saturating_add(value_bytes(value))>memory{return Err("E_RESOURCE: source module value read needs memory".into());}Ok(value.clone())},
   "source.cell.module-write"=>{let prior=m.source_module_values.get(identity).map_or(0,value_bytes);let extra=if m.source_module_values.contains_key(identity){0}else{128+identity.len()as u64};if live_bytes(m).saturating_sub(prior).saturating_add(value_bytes(operand)).saturating_add(extra)>memory{return Err("E_RESOURCE: source module binding replacement needs memory".into());}m.source_module_values.insert(identity.into(),operand.clone());Ok(Value::Null)},
   "source.cell.module-delete"=>{if m.source_module_values.remove(identity).is_none(){return Err(source_cell_error("NameError","original module name is not defined"));}Ok(Value::Null)},_=>unreachable!(),
  };
 }
 if op=="source.cell.new"{
  let initialized=expression["initialized"].as_bool().ok_or("E_TYPE: source cell initialization flag")?;let value=if initialized{operand.clone()}else{Value::Null};let cell=SourceCell{initialized,value,container:false,container_set:false,container_order:None,container_version:0};
  if live_bytes(m).saturating_add(cell_bytes(&cell)).saturating_add(256)>memory{return Err("E_RESOURCE: source lexical cell needs larger memory grant".into());}
  let id=m.next_source_cell;let next=id.checked_add(1).ok_or("E_RESOURCE: source lexical cell identity")?;m.source_cells.insert(id,cell);m.next_source_cell=next;return Ok(cell_ref(id));
 }
 let id=cell_id(operand).ok_or("E_TYPE: original source lexical cell reference")?;let cell=m.source_cells.get(&id).filter(|c|!c.container).ok_or("E_INTEGRITY: original lexical cell is unavailable in this execution")?;
 match op{
  "source.cell.read"|"source.cell.take"=>{if !cell.initialized{return Err(source_cell_error(if op=="source.cell.take"{"RuntimeError"}else{"UnboundLocalError"},if op=="source.cell.take"{"original coroutine has already been consumed"}else{"source lexical variable is unbound"}));}
   if live_bytes(m).saturating_add(value_bytes(&cell.value))>memory{return Err("E_RESOURCE: original lexical value read requires memory".into());}let value=cell.value.clone();if op=="source.cell.take"{let cell=m.source_cells.get_mut(&id).ok_or("E_INTEGRITY: source cell disappeared")?;cell.initialized=false;cell.value=Value::Null;}Ok(value)
  },
  "source.cell.write"=>{let replacement=expression["replacement"]["value"].clone();let incoming=cell_bytes(&SourceCell{initialized:true,value:replacement.clone(),container:false,container_set:false,container_order:None,container_version:0});if live_bytes(m).saturating_sub(cell_bytes(cell)).saturating_add(incoming)>memory{return Err("E_RESOURCE: source lexical cell assignment requires memory".into());}let cell=m.source_cells.get_mut(&id).ok_or("E_INTEGRITY: source cell disappeared")?;cell.initialized=true;cell.value=replacement;Ok(Value::Null)},
  "source.cell.clear"=>{let cell=m.source_cells.get_mut(&id).ok_or("E_INTEGRITY: source cell disappeared")?;cell.initialized=false;cell.value=Value::Null;Ok(Value::Null)},
  _=>Err("E_CONTINUATION: unknown source lexical cell operation".into()),
 }
}
/// Mark the single execution-local graph of lexical cells, mutable
/// containers and native source tasks. Cross-table cycles are reclaimed
/// without ever changing a reachable source reference identity.
fn collect_source_cells(m:&mut Machine){
 if m.source_cells.is_empty()&&m.source_async.idle(){return;}
 fn visit(value:&Value,cells:&mut std::collections::BTreeSet<u64>,tasks:&mut std::collections::BTreeSet<u64>){if let Some(id)=cell_id(value){cells.insert(id);return;}source_async_vm::referenced_tasks(value,tasks);match value{Value::Array(a)=>for v in a{visit(v,cells,tasks)},Value::Object(o)=>for v in o.values(){visit(v,cells,tasks)},_=>{}}}
 let mut cells=std::collections::BTreeSet::new();let mut tasks=std::collections::BTreeSet::new();
 for frame in &m.frames{for v in frame.scope.values.values(){visit(&v.value,&mut cells,&mut tasks);}for v in &frame.values{visit(v,&mut cells,&mut tasks);}visit(&frame.accumulator,&mut cells,&mut tasks);}for collection in m.collections.values(){for v in collection.items.iter().chain(&collection.output){visit(v,&mut cells,&mut tasks);}}if let Some(v)=&m.pending{visit(v,&mut cells,&mut tasks);}if let Some(v)=&m.result{visit(v,&mut cells,&mut tasks);}for value in m.source_defaults.values().chain(m.source_module_values.values()){visit(value,&mut cells,&mut tasks);}
 let mut root_cells=std::collections::BTreeSet::new();let mut root_tasks=std::collections::BTreeSet::new();m.source_async.initial_task_roots(&mut tasks,&mut |value|visit(value,&mut root_cells,&mut root_tasks));cells.extend(root_cells);tasks.extend(root_tasks);
 let mut scanned_cells=std::collections::BTreeSet::new();let mut scanned_tasks=std::collections::BTreeSet::new();loop{let new_cells=cells.iter().filter(|id|!scanned_cells.contains(*id)).copied().collect::<Vec<_>>();let new_tasks=tasks.iter().filter(|id|!scanned_tasks.contains(*id)).copied().collect::<Vec<_>>();if new_cells.is_empty()&&new_tasks.is_empty(){break;}
  for id in new_cells{scanned_cells.insert(id);if let Some(cell)=m.source_cells.get(&id){if cell.initialized{visit(&cell.value,&mut cells,&mut tasks);}}}
  for id in new_tasks{scanned_tasks.insert(id);let mut reachable_cells=std::collections::BTreeSet::new();let mut reachable_tasks=std::collections::BTreeSet::new();m.source_async.task_roots(id,&mut tasks,&mut |value|visit(value,&mut reachable_cells,&mut reachable_tasks));cells.extend(reachable_cells);tasks.extend(reachable_tasks);}
 }
 m.source_cells.retain(|id,_|cells.contains(id));m.source_async.retain_reachable_tasks(&tasks);
}
fn value_bytes(v:&Value)->u64{
    match v{
        Value::String(s)=>64u64.saturating_add(s.len()as u64),
        Value::Array(a)=>a.iter().fold(64u64.saturating_add(a.capacity()as u64*64),|n,v|n.saturating_add(value_bytes(v))),
        Value::Object(o)=>o.iter().fold(128u64,|n,(k,v)|n.saturating_add(128+k.len()as u64).saturating_add(value_bytes(v))),
        _=>64,
    }
}
fn live_bytes(m:&Machine)->u64{
    let frames=m.frames.iter().fold(0u64,|n,f|n.saturating_add(512+f.path.len()as u64)
        .saturating_add(f.scope.bytes)
        .saturating_add(f.values.iter().map(value_bytes).sum::<u64>()).saturating_add(value_bytes(&f.accumulator)));
    m.base_bytes.saturating_add(frames).saturating_add(m.source_async.resident_bytes()).saturating_add(m.collections.values().map(|c|c.resident_bytes).sum::<u64>()).saturating_add(m.source_cells.values().map(cell_bytes).sum::<u64>()).saturating_add(m.source_defaults.iter().chain(m.source_module_values.iter()).map(|(key,value)|128+(key.len()as u64)+value_bytes(value)).sum::<u64>())
        .saturating_add(m.pending.as_ref().map(value_bytes).unwrap_or(0)).saturating_add(m.result.as_ref().map(value_bytes).unwrap_or(0)).saturating_add(m.observed_calls.iter().map(|(name,pins)|128+name.len()as u64+(pins.len()as u64).saturating_mul(192)).sum::<u64>())
}
fn new_collection(m:&mut Machine,items:Vec<Value>)->Result<u64,String>{
    let id=m.next_collection;m.next_collection=m.next_collection.checked_add(1).ok_or("E_RESOURCE: collection identity")?;
    let bytes=256+items.iter().map(value_bytes).sum::<u64>()+items.capacity()as u64*64;
    m.collections.insert(id,Collection{items,output:vec![],resident_bytes:bytes});Ok(id)
}
fn collection<'a>(m:&'a Machine,f:&Frame)->Result<&'a Collection,String>{m.collections.get(&f.collection.ok_or("E_CONTINUATION: collection handle")?).ok_or_else(||"E_CONTINUATION: missing collection".into())}
fn append(m:&mut Machine,f:&Frame,value:Value,memory:u64)->Result<(),String>{
    let bytes=value_bytes(&value).saturating_add(128);
    if live_bytes(m).saturating_add(bytes)>memory{return Err("E_RESOURCE: retained collection needs larger memory grant".into());}
    let c=m.collections.get_mut(&f.collection.ok_or("E_CONTINUATION: collection handle")?).ok_or("E_CONTINUATION: missing collection")?;
    c.output.push(value);c.resident_bytes=c.resident_bytes.saturating_add(bytes);Ok(())
}
fn consume_collection(m:&mut Machine,f:&Frame)->Result<Collection,String>{m.collections.remove(&f.collection.ok_or("E_CONTINUATION: collection handle")?).ok_or_else(||"E_CONTINUATION: missing collection".into())}
fn release_consumed_item(m:&mut Machine,f:&Frame){
    // The cursor has committed this item. Any required output/accumulator was
    // retained above; no future transition reads the consumed source slot.
    // Keep its position so exact indices and old checkpoint cursors retain
    // their meaning, but release the owned payload before the next snapshot.
    if let Some(c)=f.collection.and_then(|id|m.collections.get_mut(&id)){
        if let Some(item)=c.items.get_mut(f.index){
            let released=value_bytes(item).saturating_sub(value_bytes(&Value::Null));
            *item=Value::Null;c.resident_bytes=c.resident_bytes.saturating_sub(released);
        }
    }
}

fn digest(domain: &str, value: &Value) -> Result<String, String> {
    crate::operative::digest(domain, value).map_err(|e| e.to_string())
}
fn enc<T: Serialize>(v: &T) -> Result<Value, String> { serde_json::to_value(v).map_err(|e|e.to_string()) }
fn string<'a>(v: &'a Value, key: &str) -> Result<&'a str, String> {
    v[key].as_str().ok_or_else(||format!("E_TYPE: program {key}"))
}
fn pointer_key(s: &str) -> String { s.replace('~',"~0").replace('/',"~1") }
fn child(path: &str, key: &str) -> String {format!("{path}/{}", pointer_key(key))}
fn literal(v: Value) -> Value { json!({"op":"const", "value":v}) }
fn take_value(machine: &mut Machine) -> Result<Value, String> {
    machine.pending.take().ok_or_else(||"E_CONTINUATION: missing child result".into())
}
fn source_frame(machine:&Machine,path:String,scope:Scope,depth:u32)->Result<Frame,String>{
    // Missing syntax is a source program error. Never persist an unresolvable
    // expression reference and then misreport it as corrupted continuation.
    if machine.program.pointer(&path).is_none(){return Err("E_TYPE: expected op".into());}
    Ok(Frame::new(path,scope,depth))
}
fn push_child(machine: &mut Machine, frame: Frame, path: String, scope: Scope)->Result<(),String> {
    let child=source_frame(machine,path,scope,frame.depth.checked_add(1).ok_or("E_RESOURCE: expression depth")?)?;
    machine.frames.push(frame);machine.frames.push(child);Ok(())
}
fn tail_child(machine:&mut Machine,path:String,scope:Scope,depth:u32)->Result<(),String>{
    let child=source_frame(machine,path,scope,depth.checked_add(1).ok_or("E_RESOURCE: expression depth")?)?;machine.frames.push(child);Ok(())
}

fn fresh(program: &Value, input: &Value) -> Result<Machine, String> {
    if program["schema"] != "asterion.program/1" || program["numericPolicy"] != "strict-reference-v1" {
        return Err("E_UNSUPPORTED: existing WP09 program and strict numeric policy required".into());
    }
    if !program["body"].is_object() { return Err("E_TYPE: native program body".into()); }
    let m = Machine {schema:SCHEMA.into(), program:Arc::new(program.clone()), input:Arc::new(input.clone()),
        program_digest:digest("control.continuation.program",program)?, input_digest:digest("control.continuation.input",input)?,
        frames:vec![Frame::new("/body".into(), Arc::new(ScopeData::default()),0)], pending:None, result:None,
        total_steps:0, native_work:0, revision:0,collections:BTreeMap::new(),next_collection:0,source_cells:BTreeMap::new(),next_source_cell:0,source_defaults:BTreeMap::new(),source_module_values:BTreeMap::new(),source_async:source_async_vm::Runtime::default(),
        base_bytes:value_bytes(program).saturating_add(value_bytes(input)).saturating_add(2048),observed_calls:BTreeMap::new(),failed_native_work:0,source_internal_work:0};
    Ok(m)
}
pub fn start(program:&Value,input:&Value)->Result<Value,String>{seal(&fresh(program,input)?)}
/// The exact source evaluator may opt into observing particular owned
/// one-argument functions. The source program cannot request or see this
/// observer, and ordinary start/serialization remains byte-compatible.
pub fn start_observed(program:&Value,input:&Value,functions:&std::collections::BTreeSet<String>)->Result<Value,String>{
 let mut m=fresh(program,input)?;
 for name in functions{
  if program["functions"].get(name).and_then(|f|f["parameters"].as_array()).is_none_or(|a|a.len()!=1){return Err("E_TYPE: selected native call observation requires a known one-argument function".into());}
  m.observed_calls.insert(name.clone(),BTreeMap::new());
 }
 seal(&m)
}

const SEAL_ENCODING:&str="ordered-json-sha256/1";
fn raw_digest(state:&Value)->Result<String,String>{
    use sha2::{Digest,Sha256};
    struct Writer(Sha256);
    impl std::io::Write for Writer {
        fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}
        fn flush(&mut self)->std::io::Result<()>{Ok(())}
    }
    let mut hash=Sha256::new();hash.update(b"ASTERION/control.continuation.exact-json/1\0");
    let mut writer=Writer(hash);serde_json::to_writer(&mut writer,state).map_err(|e|e.to_string())?;
    Ok(format!("{:x}",writer.0.finalize()))
}
fn seal(m: &Machine) -> Result<Value, String> {
    seal_profiled(m,&mut Profile::default())
}
fn seal_profiled(m:&Machine,profile:&mut Profile)->Result<Value,String>{
    let clock=profile.start();
    let state=enc(m)?;
    profile.record("stateEncoding",clock);
    let clock=profile.start();
    let hash=raw_digest(&state)?;
    profile.record("stateSealing",clock);
    // Move the tree instead of json! cloning the complete retained computation.
    let mut envelope=serde_json::Map::new();
    envelope.insert("state".into(),state);envelope.insert("digest".into(),hash.into());
    envelope.insert("digestEncoding".into(),SEAL_ENCODING.into());
    Ok(Value::Object(envelope))
}
fn open(checkpoint:&Value,profile:&mut Profile)->Result<Machine,String>{
    let clock=profile.start();
    let actual=match checkpoint.get("digestEncoding") {
        None=>digest("control.continuation.state",&checkpoint["state"])?,
        Some(value)if value==SEAL_ENCODING=>raw_digest(&checkpoint["state"])?,
        _=>return Err("E_REVISION: computational continuation digest encoding".into()),
    };
    if checkpoint["digest"] != actual {
        return Err("E_INTEGRITY: computational continuation digest".into());
    }
    profile.record("checkpointVerification",clock);
    let clock=profile.start();
    let mut m:Machine=Machine::deserialize(&checkpoint["state"]).map_err(|e|format!("E_CONTINUATION: {e}"))?;
    profile.record("stateDecoding",clock);
    let clock=profile.start();
    if (m.schema != SCHEMA && m.schema != LEGACY_SCHEMA) || m.program_digest!=digest("control.continuation.program",&m.program)? ||
        m.input_digest!=digest("control.continuation.input",&m.input)? {
        return Err("E_REVISION: computational continuation source identity".into());
    }
    profile.record("sourceVerification",clock);
    let clock=profile.start();
    m.schema=SCHEMA.into();
    if m.result.is_some() && (!m.frames.is_empty() || m.pending.is_some()) {
        return Err("E_CONTINUATION: completed state has outstanding work".into());
    }
    if m.frames.iter().any(|f|m.program.pointer(&f.path).is_none()) {
        return Err("E_CONTINUATION: expression reference outside exact program".into());
    }
    m.base_bytes=value_bytes(&m.program).saturating_add(value_bytes(&m.input)).saturating_add(2048);
    for c in m.collections.values_mut(){c.resident_bytes=256+c.items.iter().chain(&c.output).map(value_bytes).sum::<u64>()+(c.items.capacity()+c.output.capacity())as u64*64;}
    if m.frames.iter().filter_map(|f|f.collection).any(|id|!m.collections.contains_key(&id)){
        return Err("E_CONTINUATION: collection reference unavailable".into());
    }
    if m.source_cells.keys().any(|id|*id>=m.next_source_cell)||m.source_cells.values().any(|cell|!cell.initialized&&!cell.value.is_null()||cell.container&&(!cell.initialized||!cell.value.is_array()&&!cell.value.is_object())||cell.container_set&&(!cell.container||!cell.value.is_array()||cell.container_order.is_some())||cell.container_order.as_ref().is_some_and(|keys|cell.value.as_object().is_none_or(|o|keys.len()!=o.len()||keys.iter().any(|k|!o.contains_key(k))||keys.iter().collect::<std::collections::BTreeSet<_>>().len()!=keys.len()))){return Err("E_CONTINUATION: malformed source lexical cell state".into());}
    if m.observed_calls.iter().any(|(name,pins)|m.program["functions"].get(name).and_then(|f|f["parameters"].as_array()).is_none_or(|a|a.len()!=1)||pins.iter().any(|(id,count)|id.len()!=64||!id.bytes().all(|b|b.is_ascii_hexdigit())||*count==0)){return Err("E_CONTINUATION: malformed exact owned call observation state".into());}
    m.source_async.validate(&m)?;
    profile.record("restoredStateValidation",clock);
    Ok(m)
}
fn resource_error(error:&str)->bool{
    error.starts_with("E_RESOURCE")||error.starts_with("E_LIMIT")||error.starts_with("E_CANCELLED")
}
/// Admission follows actual native error contracts. A fixed extent, overflow,
/// lexical depth or unknown bound cannot be repaired by doubling work/memory.
fn resource_admission(error:&str,work:u64,memory:u64)->Value{
    let profile=||json!({"kind":"native-profile","detail":error,
        "policyBoundary":{"kind":"native-runtime-bound","renewableByPrimitiveGrant":false,
            "detail":error,"resolution":"a compatible mechanism/profile change or additional diagnosis is required"}});
    if error.starts_with("E_CANCELLED"){
        return json!({"kind":"interrupted","detail":error,"renewableByResourceGrant":false});
    }
    if error.starts_with("E_LIMIT")||error.contains("depth")||error.contains("nesting")||error=="E_RESOURCE_EXHAUSTED: branches"{
        return profile();
    }
    fn requested(text:&str,marker:&str)->Option<(u64,u64,u64)>{
        let tail=text.split_once(marker)?.1;
        let(used,tail)=tail.split_once(", requested ")?;
        let(needed,tail)=tail.split_once(", limit ")?;
        let limit=tail.split([';',')']).next()?;
        Some((used.trim().parse().ok()?,needed.trim().parse().ok()?,limit.trim().parse().ok()?))
    }
    if error.starts_with("E_RESOURCE_EXHAUSTED: native query budget ("){
        let Some((used,needed,limit))=requested(error,"work: used ")else{return profile();};
        let Some((read,bytes,read_limit))=requested(error,"read bytes: used ")else{return profile();};
        let Some(required_work)=used.checked_add(needed)else{return profile();};
        let Some(required_read)=read.checked_add(bytes)else{return profile();};
        let mut result=json!({"kind":"primitive-grant","detail":error,"resourceClass":"observed-native-admission",
            "requestBasis":"exact consumed plus rejected native request","replayScope":"unfinished indivisible primitive only"});
        let mut renewable=false;
        if required_work>limit{result["requestedPrimitiveWork"]=json!(required_work.max(work.saturating_add(1)));renewable=true;}
        if required_read>read_limit{
            let Some(minimum)=required_read.checked_mul(2)else{return profile();};
            result["minimumMemoryBytes"]=json!(minimum.max(memory.saturating_add(1)));renewable=true;
        }
        return if renewable{result}else{profile()};
    }
    if matches!(error,"E_RESOURCE_EXHAUSTED: symbolic allocation/copy work"|"E_RESOURCE_EXHAUSTED: aggregate symbolic allocation and execution work"){
        let Some(next)=work.checked_mul(2).filter(|n|*n>work)else{return profile();};
        return json!({"kind":"primitive-grant","detail":error,"resourceClass":"work","requestedPrimitiveWork":next,
            "requestBasis":"adaptive growth; native error does not expose a complete-work lower bound","replayScope":"unfinished indivisible primitive only"});
    }
    if error.starts_with("E_RESOURCE")&&(error.contains("memory")||error.contains("output bytes")||error=="E_RESOURCE_EXHAUSTED: canonical value extent"){
        let Some(next)=memory.checked_mul(2).filter(|n|*n>memory)else{return profile();};
        return json!({"kind":"memory","detail":error,"resourceClass":"memory","requestedMemoryBytes":next,
            "requestBasis":"adaptive growth; native error does not expose a complete-residency lower bound","replayScope":"unfinished indivisible primitive only"});
    }
    profile()
}
/// Each call's steps and primitive work are renewable physical grants. There is
/// no cumulative task allowance. Completed children are never evaluated again.
pub fn resume(checkpoint:&Value,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut profile=Profile::new(grant);let machine=open(checkpoint,&mut profile)?;
    resume_machine(machine,grant,cancel,profile)
}
pub fn run(program:&Value,input:&Value,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut profile=Profile::new(grant);let clock=profile.start();let machine=fresh(program,input)?;
    profile.record("newState",clock);resume_machine(machine,grant,cancel,profile)
}
fn resume_machine(mut machine:Machine,grant:&Value,cancel:&AtomicBool,mut profile:Profile)->Result<Value,String>{
    let steps=grant.get("steps").map(|v|v.as_u64().ok_or("E_TYPE: positive step grant")).transpose()?.unwrap_or(4096);
    let memory=grant.get("memoryBytes").map(|v|v.as_u64().ok_or("E_TYPE: memory grant")).transpose()?.unwrap_or(64<<20);
    let primitive_work=grant.get("primitiveWork").map(|v|v.as_u64().ok_or("E_TYPE: primitive work grant")).transpose()?.unwrap_or(1_000_000);
    if steps==0 || memory==0 || primitive_work==0 {return Err("E_RESOURCE: positive renewable grants required".into());}
    let before=machine.total_steps;let before_work=machine.native_work;
    let mut reason=Value::Null;let mut outcome="suspended";
    let execution_clock=profile.start();
    // Admission counts retained JSON representation, conservatively including
    // serialization and rollback working copies; it is not an allocator peak
    // measurement. Native primitive allocation remains governed by WP09.
    let admitted=live_bytes(&machine);
    if admitted.saturating_mul(4)>memory {
        reason=json!({"kind":"memory", "minimumMemoryBytes":admitted.saturating_mul(4)});
    } else {
        for _ in 0..steps {
            if cancel.load(Ordering::Acquire) {reason=json!({"kind":"interrupted"});break;}
            if machine.result.is_some() {outcome="completed";break;}
            // Snapshot only the active frame and child result, not historical
            // evaluations. On a failed indivisible primitive the exact point
            // remains available for a larger grant.
            let frame=machine.frames.last().cloned();
            let pending=machine.pending.clone();let stack_len=machine.frames.len();
            let prior_work=machine.native_work;
            let prior_collection=machine.next_collection;
            machine.failed_native_work=0;machine.source_internal_work=0;
            let result=step(&mut machine, primitive_work, memory/2, cancel);
            match result {
                Ok(())=>{
                    machine.total_steps=machine.total_steps.checked_add(1).ok_or("E_RESOURCE: exact continuation counter")?;
                    if let Err(error)=source_async_vm::after_success(&mut machine){outcome="blocked";reason=json!({"kind":"program","detail":error});break;}
                    if machine.total_steps%128==0||live_bytes(&machine).saturating_mul(4)>memory{collect_source_cells(&mut machine);}
                    // This is a transfer/admission check at the exact completed
                    // step, not abandonment or rollback of established results.
                    let size=live_bytes(&machine);
                    if size.saturating_mul(4)>memory {
                        reason=json!({"kind":"memory", "minimumMemoryBytes":size.saturating_mul(4),"completedStepRetained":true});break;
                    }
                },
                Err(error)=>{
                    // A completed source-domain rejection is a real
                    // exceptional transition, not a failed execution grant.
                    // Restore the active frame first so abandoned collection
                    // ownership is unwound exactly once.
                    if native_program::source_exception::from_continuation(&error).is_some(){
                        machine.frames.truncate(stack_len.saturating_sub(1));
                        if let Some(frame)=frame.clone(){machine.frames.push(frame);}
                        if catch_source(&mut machine,&error){
                            machine.native_work=prior_work.saturating_add(machine.failed_native_work);
                            machine.total_steps=machine.total_steps.checked_add(1).ok_or("E_RESOURCE: exact continuation counter")?;
                            if let Err(error)=source_async_vm::after_success(&mut machine){outcome="blocked";reason=json!({"kind":"program","detail":error});break;}continue;
                        }
                        match source_async_vm::unhandled(&mut machine,&error){Ok(true)=>{machine.native_work=prior_work.saturating_add(machine.failed_native_work);machine.total_steps=machine.total_steps.checked_add(1).ok_or("E_RESOURCE: exact continuation counter")?;continue;},Ok(false)=>{},Err(error)=>{outcome="blocked";reason=json!({"kind":"program","detail":error});break;}}
                    }
                    machine.frames.truncate(stack_len.saturating_sub(1));
                    if let Some(frame)=frame {machine.frames.push(frame);}
                    machine.pending=pending;machine.native_work=prior_work;
                    // A step can allocate a collection before discovering a
                    // missing child expression. Roll back only new handles;
                    // established collections are never cloned or replayed.
                    machine.collections.retain(|id,_|*id<prior_collection);
                    machine.next_collection=prior_collection;
                    if resource_error(&error) {
                        reason=resource_admission(&error,primitive_work,memory);
                    } else {outcome="blocked";reason=json!({"kind":"program", "detail":error});}
                    break;
                }
            }
        }
    }
    if let Some(error)=machine.source_async.terminal_error(){outcome="blocked";reason=json!({"kind":"program","detail":format!("E_SOURCE_EXCEPTION:{error}")});}
    else if machine.result.is_some(){outcome="completed";reason=Value::Null;}
    profile.record("execution",execution_clock);
    if outcome=="suspended" && reason.is_null(){reason=json!({"kind":"renewable-step-grant"});}
    machine.revision=machine.revision.checked_add(1).ok_or("E_RESOURCE: exact continuation revision")?;
    let mut receipt=json!({"stepsThisGrant":machine.total_steps-before,"totalSteps":machine.total_steps,
        "nativeWorkThisGrant":machine.native_work-before_work,"totalNativeWork":machine.native_work,
        "nativeWorkAccounting":"completed native primitives; unsuccessful indivisible attempts can consume additional work",
        "revision":machine.revision,"wp09Revision":"0fdb60ae13975f1c1f4b2d9d5e711a82123082fe",
        "sourceProgramDigest":machine.program_digest,"inputDigest":machine.input_digest,
        "scope":"resumable WP09 control flow; atomic pure primitives use exact native runtime",
        "independentProof":false,"remainingFrames":machine.frames.len(),"actualSourceVirtualAsyncClockNanoseconds":machine.source_async.virtual_clock(),"lifetimeAllowance":Value::Null});
    if !machine.observed_calls.is_empty(){receipt["actualOwnedCallArgumentObservation"]=json!({"actualCanonicalInputDigestDomain":"control.native-skill.stage-input","actualSelectedOwnedFunctionArgumentPins":machine.observed_calls,"actualCompleteExecutionObservation":outcome=="completed","actualRawArgumentValuesRetained":false,"actualProgramHasObserverAccess":false});}
    let bounded_incomplete=machine.result.as_ref().is_some_and(|v|v.get("complete")==Some(&Value::Bool(false)));
    let checkpoint=seal_profiled(&machine,&mut profile)?;
    let mut result=json!({"state":outcome,"receipt":receipt,
        "computationComplete":outcome=="completed","objectiveComplete":outcome=="completed"&&!bounded_incomplete,
        "boundedResultIncomplete":bounded_incomplete,"suspended":outcome=="suspended","blocker":reason});
    result["checkpoint"]=checkpoint;
    if outcome=="completed"{if let Some(value)=machine.result {result["result"]=value;}}
    if profile.enabled{result["profiling"]=json!({"schema":"asterion.control.continuation-profile/1",
        "clock":"host monotonic elapsed nanoseconds","phaseNanos":profile.phases,
        "outsideComputationalSeal":true,"independentProof":false});}
    Ok(result)
}

fn atomic(expression:&Value,input:&Value,work:u64,memory:u64,cancel:&AtomicBool)->(Result<Value,String>,u64){
    let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":expression});
    let limits=Limits{work,memory_bytes:memory,output_bytes:memory,read_bytes:memory,..Default::default()};
    let mut budget=Budget::new(limits,cancel);
    let mut reject=|_:u32,_:&Value,_:u64,_:u64|->crate::Result<(Value,u64)>{Err("E_PERMISSION: continuation has no ambient effect capability".into())};
    let value=native_program::execute(&program,input,&mut budget,&mut reject).map_err(|e|e.to_string());
    (value,budget.work)
}
/// A protected source expression retains its exact parent lexical frame
/// while ordinary children execute resumably. Only typed source-language
/// exceptional completion unwinds to it; resource/cancellation and malformed
/// machine state remain blocked or renewable, never suppressed.
fn catch_source(machine:&mut Machine,error:&str)->bool{
    let Some(exception)=native_program::source_exception::from_continuation(error)else{return false;};
    let Some(index)=machine.frames.iter().rposition(|frame|frame.phase=="source-catch"&&machine.program.pointer(&frame.path).is_some_and(|e|e["op"]=="source.try"))else{return false;};
    let abandoned=machine.frames.split_off(index);
    for f in abandoned{if let Some(id)=f.collection{machine.collections.remove(&id);}}
    machine.pending=None;
    finish(machine,json!({"accepted":false,"value":Value::Null,"exception":exception}));
    true
}
fn finish(machine:&mut Machine,value:Value){
    if machine.frames.is_empty(){
        machine.result=Some(if machine.program["returnTrace"]==true&&machine.source_async.root_active(){json!({"result":value,"rewrites":[]})}else{value});
        machine.pending=None;
    }else{machine.pending=Some(value);}
}

/// Static operand metadata belongs to the existing programming language, not
/// an intent router. Unsupported native forms remain explicitly unsupported.
fn operand_paths(e:&Value)->Result<Vec<String>,String>{
    let op=string(e,"op")?;
    let fields:&[&str]=match op {
        "entries"|"length"|"keys"|"normalize"|"digest"|"not"|"text.chars"|"text.byte-length"|"match"|"source.raise"|"source.exception-type"|"source.exception-text"=>&["value"],
        "source.exception-matches"=>&["value","classes"],
        "source.cell.new"|"source.cell.read"|"source.cell.take"|"source.cell.clear"=>&["value"],
        "source.cell.write"=>&["value","replacement"],
        "source.cell.module-write"=>&["value"],
        "source.cell.module-read"|"source.cell.module-delete"=>&[],
        "source.container.new"|"source.container.dictionary"|"source.container.construct_dict"|"source.container.default"|"source.container.import"|"source.container.read"|"source.container.project"|"source.container.iterable"|"source.container.iterator"|"source.container.kind"=>&["value"],
        "source.container.binary"|"source.container.augment"|"source.container.next"|"source.container.same"|"source.container.compare"=>&["value","replacement"],
        "source.container.method"|"source.container.slice"=>&["value","arguments"],
        "source.async.await"|"source.async.group_join"|"source.async.generator_new"|"source.async.generator_yield"=>&["value"],
        "source.async.generator_request"=>&["value","argument"],
        "source.async.spawn"=>&["value","name"],
        "source.async.task_method"=>&["value","argument"],
        "source.async.gather"=>&["value","returnExceptions"],
        "source.async.sleep"=>&["value","result"],
        "source.async.current"|"source.async.enter"|"source.async.close"=>&[],
        "identity"=>&["namespace","seed"],
        "object"=>&["entries"], "at"=>&["value","key"],
        "rational"=>&["value","phasePeriod","scale","offset"],
        "text.slice"=>&["value","start","end"],
        "linear.solve"=>&["matrix","right"],
        "chunk.digest"|"bytes.length"|"bytes.sha256"=>{
            let operand=match(e.get("bytes"),e.get("value")){
                (Some(_),None)=>"bytes",(None,Some(_)) if op!="chunk.digest"=>"value",
                _=>return Err("E_TYPE: exactly one byte operand required".into()),
            };
            let mut paths=vec![format!("/{operand}")];if op=="chunk.digest"{paths.push("/kind".into());}return Ok(paths);
        },
        "bytes.concat"=>{
            if e.get("parts").is_some(){
                if e.get("args").is_some(){return Err("E_TYPE: choose fixed native byte arguments or one ordered page collection".into());}
                return Ok(vec!["/parts".into()]);
            }
            return Ok(e["args"].as_array().ok_or("E_TYPE: primitive args")?.iter().enumerate().map(|(i,_)|format!("/args/{i}")).collect());
        },
        "source.resource"|"source.value"|"compare"|"integer"|"arithmetic"|"concat"|"merge"=>return Ok(e["args"].as_array().ok_or("E_TYPE: primitive args")?.iter().enumerate().map(|(i,_)|format!("/args/{i}")).collect()),
        "array"=>return Ok(e["items"].as_array().ok_or("E_TYPE: array items")?.iter().enumerate().map(|(i,_)|format!("/items/{i}")).collect()),
        "record"=>return Ok(e["fields"].as_object().ok_or("E_TYPE: record fields")?.keys().map(|k|format!("/fields/{}",pointer_key(k))).collect()),
        "get"=>{let mut p=vec!["/value".into()];if !e["path"].is_string(){p.push("/path".into());}return Ok(p);},
        _=>return Err(format!("E_UNSUPPORTED: continuation operand semantics for {op}")),
    };
    Ok(fields.iter().filter(|k|e.get(**k).is_some()).map(|k|format!("/{k}")).collect())
}

fn step(machine:&mut Machine, work:u64, memory:u64, cancel:&AtomicBool)->Result<(),String>{
    step_with(machine,work,memory,cancel,&mut atomic)
}
fn step_with<F>(machine:&mut Machine,work:u64,memory:u64,cancel:&AtomicBool,evaluate:&mut F)->Result<(),String>
where F:FnMut(&Value,&Value,u64,u64,&AtomicBool)->(Result<Value,String>,u64){
    let Some(mut f)=machine.frames.pop() else {
        if let Some(value)=machine.pending.take(){machine.result=Some(value);return Ok(());}
        return Err("E_CONTINUATION: empty unresolved execution".into());
    };
    let program=Arc::clone(&machine.program);
    let e=program.pointer(&f.path).ok_or("E_CONTINUATION: source expression")?;
    let op=string(&e,"op")?;
    match (op,f.phase.as_str()) {
        (op,"async-resume") if op.starts_with("source.async.")=>{let value=source_async_vm::resume(machine,op,memory)?;finish(machine,value);},
        ("source.cell.memo-read","enter")=>{
            let identity=e["identity"].as_str().ok_or("E_TYPE: original definition callable identity")?;
            let value=machine.source_defaults.get(identity).ok_or_else(||source_cell_error("NameError","source decorated binding not initialized at original declaration site"))?;
            if live_bytes(machine).saturating_add(value_bytes(value))>memory{return Err("E_RESOURCE: source definition callable read needs memory".into());}let value=value.clone();finish(machine,value);
        },
        ("source.cell.memo","enter")=>{
            let identity=e["identity"].as_str().ok_or("E_TYPE: original definition callable identity")?;
            if let Some(value)=machine.source_defaults.get(identity){if live_bytes(machine).saturating_add(value_bytes(value))>memory{return Err("E_RESOURCE: source definition callable memo needs memory".into());}let value=value.clone();finish(machine,value);}
            else{if machine.frames.iter().any(|frame|frame.phase=="source-memo"&&machine.program.pointer(&frame.path).is_some_and(|node|node["identity"]==identity))||source_async_vm::memo_pending(&machine.source_async,&machine.program,identity){return Err(source_cell_error("NameError","source decorated binding is still being initialized"));}
            f.phase="source-memo".into();let path=child(&f.path,"value");let scope=f.scope.clone();push_child(machine,f,path,scope)?;}
        },
        ("source.cell.memo","source-memo")=>{
            let identity=e["identity"].as_str().ok_or("E_TYPE: original definition callable identity")?;let value=take_value(machine)?;
            if live_bytes(machine).saturating_add(value_bytes(&value).saturating_mul(2)).saturating_add(identity.len()as u64+128)>memory{return Err("E_RESOURCE: source decorated binding retention requires memory".into());}
            machine.source_defaults.insert(identity.into(),value.clone());finish(machine,value);
        },
        ("source.container.default","enter") if e["identity"].as_str().is_some_and(|id|machine.source_defaults.contains_key(id))=>{let value=machine.source_defaults[e["identity"].as_str().ok_or("E_TYPE: source default identity")?].clone();finish(machine,value);},
        ("source.try","enter")=>{f.phase="source-catch".into();let path=child(&f.path,"value");let scope=f.scope.clone();push_child(machine,f,path,scope)?;},
        ("source.try","source-catch")=>{let value=take_value(machine)?;finish(machine,json!({"accepted":true,"value":value,"exception":Value::Null}));},
        ("const","enter")=>finish(machine,e.get("value").ok_or("E_TYPE: constant body")?.clone()),
        ("input","enter")=>finish(machine,machine.input.pointer(e["path"].as_str().unwrap_or("")).ok_or("E_PATH: native input selection")?.clone()),
        ("var","enter")=>finish(machine,f.scope.get(string(&e,"name")?).ok_or("E_TYPE: unbound native variable")?.as_ref().clone()),
        ("if","enter")|("assert","enter")=>{f.phase="condition".into();let p=child(&f.path,"condition");let scope=f.scope.clone();push_child(machine,f,p,scope)?;},
        ("if","condition")=>{
            let truth=take_value(machine)?.as_bool().ok_or("E_TYPE: exact conditional boolean")?;
            let path=child(&f.path,if truth{"then"}else{"else"});tail_child(machine,path,f.scope,f.depth)?;
        },
        ("assert","condition")=>{
            if !take_value(machine)?.as_bool().ok_or("E_TYPE: exact assertion boolean")?{
                let code=match e.get("code"){None=>"required owned constraint",Some(v)=>v.as_str().ok_or("E_TYPE: owned predicate identifier")?};
                return Err(format!("E_PREDICATE: {code}"));
            }
            tail_child(machine,child(&f.path,"value"),f.scope,f.depth)?;
        },
        ("let","enter")|("let","binding")=>{
            let bindings=e["bindings"].as_array().ok_or("E_TYPE: lexical bindings")?;
            if f.phase=="binding" {
                let name=string(&bindings[f.index],"name")?;Arc::make_mut(&mut f.scope).insert(name.into(),Arc::new(take_value(machine)?));f.index+=1;
            }
            if f.index==bindings.len(){tail_child(machine,child(&f.path,"body"),f.scope,f.depth)?;}
            else{f.phase="binding".into();let path=format!("{}/bindings/{}/value",f.path,f.index);let scope=f.scope.clone();push_child(machine,f,path,scope)?;}
        },
        ("and","enter")|("or","enter")|("and","boolean")|("or","boolean")=>{
            let items=e["items"].as_array().ok_or("E_TYPE: boolean terms")?;let conjunction=op=="and";
            if f.phase=="boolean" {
                let value=take_value(machine)?.as_bool().ok_or("E_TYPE: exact logical boolean")?;
                if value!=conjunction{finish(machine,json!(value));return Ok(());}f.index+=1;
            }
            if f.index==items.len(){finish(machine,json!(conjunction));}
            else{f.phase="boolean".into();let path=format!("{}/items/{}",f.path,f.index);let scope=f.scope.clone();push_child(machine,f,path,scope)?;}
        },
        ("call","enter")|("call","argument")=>{
            let args=e["args"].as_array().ok_or("E_TYPE: call arguments")?;
            if f.phase=="argument"{f.values.push(take_value(machine)?);f.index+=1;}
            let name=string(&e,"name")?;let function=machine.program["functions"].get(name).ok_or("E_TYPE: owned function unavailable")?;
            let parameters=function["parameters"].as_array().ok_or("E_TYPE: function parameters")?;
            if f.index==args.len(){
                if parameters.len()!=f.values.len(){return Err("E_TYPE: owned function arity".into());}
                let observation=if machine.observed_calls.contains_key(name){
                    let arg=f.values.first().ok_or("E_TYPE: selected owned call input")?;
                    if f.values.len()!=1{return Err("E_TYPE: selected owned call arity changed".into());}
                    // Meter canonical identity work under the same renewable
                    // physical primitive allocation. Commit the receipt only
                    // after the exact native call frame was successfully made.
                    let mut used=0u64;let mut charge=|n:u64|->crate::Result<()>{
                        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native call observation".into());}
                        used=used.checked_add(n.div_ceil(32).saturating_add(1)).filter(|n|*n<=work).ok_or("E_RESOURCE_EXHAUSTED: symbolic allocation/copy work")?;Ok(())};
                    let scratch=crate::operative::canonical_scratch(arg,&mut charge).map_err(|e|e.to_string())?;
                    if live_bytes(machine).saturating_add(value_bytes(arg)).saturating_add(scratch).saturating_add(256)>memory{return Err("E_RESOURCE: native call observation memory".into());}
                    let id=crate::operative::digest_metered("control.native-skill.stage-input",arg,&mut charge).map_err(|e|e.to_string())?;
                    let count=machine.observed_calls[name].get(&id).copied().unwrap_or(0).checked_add(1).ok_or("E_RESOURCE: exact native call observation counter")?;
                    Some((id,count,used))
                }else{None};
                let mut scope=Arc::new(ScopeData::default());for(p,v)in parameters.iter().zip(f.values){Arc::make_mut(&mut scope).insert(p.as_str().ok_or("E_TYPE: parameter name")?.into(),Arc::new(v));}
                tail_child(machine,format!("/functions/{}/body",pointer_key(name)),scope,f.depth)?;
                if let Some((id,count,used))=observation{machine.observed_calls.get_mut(name).ok_or("E_CONTINUATION: selected native call observer disappeared")?.insert(id,count);machine.native_work=machine.native_work.saturating_add(used);}

            }else{f.phase="argument".into();let path=format!("{}/args/{}",f.path,f.index);let scope=f.scope.clone();push_child(machine,f,path,scope)?;}
        },
        ("map"|"filter"|"fold"|"group"|"sort"|"unique","enter")=>{
            if matches!(op,"sort"|"unique")&&!matches!(e["order"].as_str(),Some("canonical"|"numeric"))&&!e["order"].is_null(){
                return Err("E_TYPE: native sort order must be canonical or numeric".into());
            }
            f.phase="collection".into();let path=child(&f.path,"value");let scope=f.scope.clone();push_child(machine,f,path,scope)?;
        },
        ("map"|"filter"|"fold"|"group"|"sort"|"unique","collection")=>{
            let Value::Array(items)=take_value(machine)? else{return Err("E_TYPE: native collection".into())};
            if op=="group"&&e["itemName"].as_str().unwrap_or("item")==e["indexName"].as_str().unwrap_or("index"){
                return Err("E_TYPE: group item/index bindings must differ".into());
            }
            f.collection=Some(new_collection(machine,items)?);
            if op=="fold"{f.phase="initial".into();let path=child(&f.path,"initial");let scope=f.scope.clone();push_child(machine,f,path,scope)?;}
            else {f.phase="loop".into();machine.frames.push(f);}
        },
        ("fold","initial")=>{f.accumulator=take_value(machine)?;f.phase="loop".into();machine.frames.push(f);},
        ("map"|"filter"|"fold"|"group"|"sort"|"unique","loop"|"item")=>{
            if f.phase=="item" {
                let value=take_value(machine)?;
                match op{
                    "fold"=>f.accumulator=value,
                    "filter"=>{if value.as_bool().ok_or("E_TYPE: exact filter predicate")?{let item=collection(machine,&f)?.items.get(f.index).ok_or("E_CONTINUATION: collection cursor")?.clone();append(machine,&f,item,memory)?;}},
                    "group"|"sort"|"unique"=>{let item=collection(machine,&f)?.items.get(f.index).ok_or("E_CONTINUATION: collection cursor")?.clone();append(machine,&f,json!({"key":value,"value":item}),memory)?;},
                    _=>append(machine,&f,value,memory)?,
                }release_consumed_item(machine,&f);f.index+=1;f.phase="loop".into();machine.frames.push(f);return Ok(());
            }
            if f.index==collection(machine,&f)?.items.len(){
                match op{
                    "fold"=>{consume_collection(machine,&f)?;finish(machine,f.accumulator);},
                    "group"|"sort"|"unique"=>{
                        let key=json!({"op":"get","value":{"op":"var","name":"item"},"path":"/key"});
                        let mut call=json!({"op":op,"value":literal(json!(collection(machine,&f)?.output)),"key":key});
                        if let Some(order)=e.get("order"){call["order"]=order.clone();}
                        let(outcome,spent)=evaluate(&call,&Value::Null,work,memory,cancel);
                        let value=match outcome{Ok(v)=>v,Err(error)=>{machine.failed_native_work=spent;return Err(error);}};machine.native_work=machine.native_work.saturating_add(spent);
                        let rows=value.as_array().ok_or("E_NATIVE: grouped or sorted result")?;
                        let output=if op=="group"{rows.iter().map(|g|json!({"key":g["key"],"items":g["items"].as_array().map(|a|a.iter().map(|r|r["value"].clone()).collect::<Vec<_>>()).unwrap_or_default()})).collect()}
                            else{rows.iter().map(|r|r["value"].clone()).collect()};
                        consume_collection(machine,&f)?;finish(machine,Value::Array(output));
                    },
                    _=>{let collection=consume_collection(machine,&f)?;finish(machine,Value::Array(collection.output));},
                }
            }else{
                let mut scope=f.scope.clone();let item_name=e["itemName"].as_str().unwrap_or("item");let index_name=e["indexName"].as_str().unwrap_or("index");
                if op=="group"&&item_name==index_name{return Err("E_TYPE: group item/index bindings must differ".into());}
                // Exact WP09 insertion precedence: item, index, then fold acc.
                let item=collection(machine,&f)?.items.get(f.index).ok_or("E_CONTINUATION: collection cursor")?.clone();
                if matches!(op,"sort"|"unique"){Arc::make_mut(&mut scope).insert("item".into(),Arc::new(item.clone()));}
                else{Arc::make_mut(&mut scope).insert(item_name.into(),Arc::new(item.clone()));Arc::make_mut(&mut scope).insert(index_name.into(),Arc::new(json!(f.index)));}
                if op=="fold"{Arc::make_mut(&mut scope).insert(e["accumulatorName"].as_str().unwrap_or("acc").into(),Arc::new(f.accumulator.clone()));}
                f.phase="item".into();
                if matches!(op,"sort"|"unique")&&e.get("key").is_none(){machine.pending=Some(item);machine.frames.push(f);}
                else{let path=child(&f.path,if matches!(op,"group"|"sort"|"unique"){"key"}else{"body"});push_child(machine,f,path,scope)?;}
            }
        },
        ("iterate","enter")=>{
            let state_name=e["stateName"].as_str().unwrap_or("state");let index_name=e["indexName"].as_str().unwrap_or("iteration");
            if state_name.is_empty()||index_name.is_empty()||state_name==index_name{return Err("E_TYPE: distinct iterate state/index bindings".into());}
            f.phase="iterate-initial".into();let path=child(&f.path,"initial");let scope=f.scope.clone();push_child(machine,f,path,scope)?;
        },
        ("iterate","iterate-initial")=>{
            f.accumulator=take_value(machine)?;f.phase="iterate-maximum".into();let path=child(&f.path,"maximum");let scope=f.scope.clone();push_child(machine,f,path,scope)?;
        },
        ("iterate","iterate-maximum")=>{
            f.maximum=take_value(machine)?.as_u64().ok_or("E_TYPE: exact source iterate maximum")?;f.phase="iterate-test".into();machine.frames.push(f);
        },
        ("iterate","iterate-test"|"iterate-condition"|"iterate-body")=>{
            let state_name=e["stateName"].as_str().unwrap_or("state");let index_name=e["indexName"].as_str().unwrap_or("iteration");
            if state_name.is_empty()||index_name.is_empty()||state_name==index_name{return Err("E_TYPE: distinct iterate state/index bindings".into());}
            if f.phase=="iterate-body"{f.accumulator=take_value(machine)?;f.iterations=f.iterations.checked_add(1).ok_or("E_RESOURCE: exact iteration count")?;f.phase="iterate-test".into();}
            let mut scope=f.scope.clone();Arc::make_mut(&mut scope).insert(state_name.into(),Arc::new(f.accumulator.clone()));Arc::make_mut(&mut scope).insert(index_name.into(),Arc::new(json!(f.iterations)));
            if f.phase=="iterate-condition"{
                let active=take_value(machine)?.as_bool().ok_or("E_TYPE: exact iterate condition")?;
                if !active||f.iterations==f.maximum{finish(machine,json!({"state":f.accumulator,"iterations":f.iterations,"complete":!active}));}
                else{f.phase="iterate-body".into();let path=child(&f.path,"body");push_child(machine,f,path,scope)?;}
            }else{f.phase="iterate-condition".into();let path=child(&f.path,"condition");push_child(machine,f,path,scope)?;}
        },
        ("range","enter")=>{f.phase="range-start".into();let path=child(&f.path,"start");let scope=f.scope.clone();push_child(machine,f,path,scope)?;},
        ("range","range-start")=>{f.values.push(take_value(machine)?);f.phase="range-end".into();let path=child(&f.path,"end");let scope=f.scope.clone();push_child(machine,f,path,scope)?;},
        ("range","range-end"|"range-item")=>{
            if f.phase=="range-end"{f.values.push(take_value(machine)?);f.phase="range-item".into();f.collection=Some(new_collection(machine,vec![])?);machine.frames.push(f);return Ok(());}
            let start=f.values[0].as_i64().ok_or("E_TYPE: range start")?;let end=f.values[1].as_i64().ok_or("E_TYPE: range end")?;
            let extent=end.checked_sub(start).filter(|n|*n>=0).ok_or("E_RANGE: native range")? as u64;
            if f.index as u64==extent{let c=consume_collection(machine,&f)?;finish(machine,Value::Array(c.output));}
            else{append(machine,&f,json!(start.checked_add(f.index as i64).ok_or("E_RANGE: range cursor")?),memory)?;f.index+=1;machine.frames.push(f);}
        },
        (_,"enter"|"operand")=>{
            if f.phase=="enter"{f.paths=operand_paths(&e)?;}else{f.values.push(take_value(machine)?);f.index+=1;}
            if f.index<f.paths.len(){f.phase="operand".into();let path=format!("{}{}",f.path,f.paths[f.index]);let scope=f.scope.clone();push_child(machine,f,path,scope)?;}
            else{
                let mut expression=(*e).clone();
                for(path,value)in f.paths.iter().zip(std::mem::take(&mut f.values)){*expression.pointer_mut(path).ok_or("E_CONTINUATION: primitive operand path")?=literal(value);}
                if op.starts_with("source.async."){
                    let spent=source_async_vm::operation_work(machine,&expression);if spent>work{return Err("E_RESOURCE: native source scheduling work".into());}machine.source_internal_work=spent;
                    let action=match source_async_vm::primitive(machine,&expression,memory,work){Ok(action)=>action,Err(error)=>{machine.failed_native_work=spent;return Err(error);}};machine.native_work=machine.native_work.saturating_add(spent);
                    match action{source_async_vm::Action::Finish(value)=>finish(machine,value),source_async_vm::Action::Suspend(wait)=>{f.phase="async-resume".into();f.paths.clear();f.index=0;machine.frames.push(f);machine.source_async.wait=Some(wait);},source_async_vm::Action::Yield(value)=>{f.phase="async-resume".into();f.paths.clear();f.index=0;machine.frames.push(f);source_async_vm::defer_yield(machine,value);}}return Ok(());
                }
                if op.starts_with("source.container."){
                    let(outcome,spent)=source_mutable_vm::execute(machine,&expression,work,memory,cancel);machine.source_internal_work=spent;
                    let value=match outcome{Ok(v)=>v,Err(error)=>{machine.failed_native_work=spent;return Err(error);}};machine.native_work=machine.native_work.saturating_add(spent);finish(machine,value);return Ok(());
                }
                if op.starts_with("source.cell."){
                    let value=cell_primitive(machine,&expression,memory)?;finish(machine,value);return Ok(());
                }
                if op=="get"{
                    let source=&expression["value"]["value"];
                    let path=if e["path"].is_string(){e["path"].as_str()}else{expression["path"]["value"].as_str()}.ok_or("E_TYPE: computed JSON pointer")?;
                    if !path.is_empty()&&!path.starts_with('/'){return Err("E_PATH: JSON pointer must be empty or begin with slash".into());}
                    if source.pointer(path).is_none() && e.get("default").is_some(){tail_child(machine,child(&f.path,"default"),f.scope,f.depth)?;return Ok(());}
                    expression.as_object_mut().ok_or("E_TYPE")?.remove("default");
                }
                let(outcome,spent)=evaluate(&expression,&Value::Null,work,memory,cancel);
                let value=match outcome{Ok(v)=>v,Err(error)=>{machine.failed_native_work=spent;return Err(error);}};
                machine.native_work=machine.native_work.saturating_add(spent);finish(machine,value);
            }
        },
        _=>return Err(format!("E_CONTINUATION: invalid phase {} for {op}",f.phase)),
    }
    Ok(())
}

/// Select the iterative engine before any execution, never after an error.
/// File effects, attempts and extension-specific control stay on their original
/// explicitly scoped implementation. Constants and match patterns are opaque.
pub(crate) fn supports_function_program(program:&Value)->bool{
    let Some(functions)=program["functions"].as_object()else{return false;};
    if functions.is_empty(){fn stateful(n:&Value)->bool{if n["op"].as_str().is_some_and(|op|op.starts_with("source.container.")||op.starts_with("source.cell.")||op.starts_with("source.async.")){return true;}if n["op"]=="const"{return false;}match n{Value::Array(a)=>a.iter().any(stateful),Value::Object(o)=>o.values().any(stateful),_=>false}}if !stateful(&program["body"]){return false;}}
    let mut pending=vec![&program["body"]];
    pending.extend(functions.values().map(|f|&f["body"]));
    while let Some(e)=pending.pop(){
        let Some(op)=e["op"].as_str()else{return false;};
        let mut add=|key:&str|{if let Some(v)=e.get(key){pending.push(v);}};
        match op{
            "const"|"input"|"var"=>{},
            "source.try"=>{add("value");},
            "if"=>{add("condition");add("then");add("else");},
            "assert"=>{add("condition");add("value");},
            "let"=>{add("body");let Some(bindings)=e["bindings"].as_array()else{return false;};for b in bindings{pending.push(&b["value"]);}},
            "and"|"or"=>{let Some(items)=e["items"].as_array()else{return false;};pending.extend(items);},
            "call"=>{let Some(args)=e["args"].as_array()else{return false;};pending.extend(args);},
            "map"|"filter"|"fold"=>{add("value");add("body");if op=="fold"{add("initial");}},
            "group"|"sort"|"unique"=>{add("value");add("key");},
            "iterate"=>{add("initial");add("maximum");add("condition");add("body");},
            "range"=>{add("start");add("end");},
            _=>{let Ok(paths)=operand_paths(e)else{return false;};for path in paths{let Some(value)=e.pointer(&path)else{return false;};pending.push(value);}if op=="get"{if let Some(default)=e.get("default"){pending.push(default);}}},
        }
    }
    true
}

/// The ordinary WP09 public entry constructs its own fresh state. It accepts
/// no continuation from a file and confers no host continuation authority.
/// Each transition and native primitive settles against the enclosing budget;
/// recursion depth is a logical grant, independent of the Rust call stack.
pub(crate) fn execute_bounded(program:&Value,input:&Value,budget:&mut Budget<'_>)->crate::Result<Value>{
    budget.check()?;
    let memory=budget.limits.memory_bytes;
    // Reject oversized source before cloning it into the iterative state.
    let source_bytes=native_program::value_bytes(program,memory,0)?.checked_add(native_program::value_bytes(input,memory,0)?).ok_or("E_RESOURCE_EXHAUSTED: source memory")?;
    if source_bytes.saturating_mul(2)>memory{return Err("E_RESOURCE_EXHAUSTED: retained iterative source memory".into());}
    let mut machine=fresh(program,input).map_err(|e|->Box<dyn std::error::Error>{e.into()})?;
    while machine.result.is_none(){
        budget.check()?;
        if machine.frames.last().is_some_and(|f|f.depth>budget.limits.depth){return Err("E_RESOURCE_EXHAUSTED: native program depth".into());}
        if machine.total_steps%128==0||live_bytes(&machine).saturating_mul(4)>memory{collect_source_cells(&mut machine);}
        let resident=live_bytes(&machine);
        if resident.saturating_mul(4)>memory{return Err("E_RESOURCE_EXHAUSTED: explicit frame memory".into());}
        budget.charge(1,0)?;
        // Existing branch admission remains active for actually visited loops.
        if machine.frames.last().is_some_and(|f|matches!(f.phase.as_str(),"iterate-test"|"iterate-body")){budget.branch()?;}
        let available=budget.limits.work.saturating_sub(budget.work);
        machine.failed_native_work=0;machine.source_internal_work=0;
        let cancellation=budget.cancellation();
        let result=step_with(&mut machine,available,memory/2,cancellation,&mut |expression,input,_work,cap,_cancel|{
            let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":expression});
            let before=budget.work;let public_output=budget.output_bytes;
            let mut reject=|_:u32,_:&Value,_:u64,_:u64|->crate::Result<(Value,u64)>{Err("E_PERMISSION: pure iterative computation".into())};
            // Reuse the actual enclosing ledger, including any parent watchdog.
            // An intermediate primitive value is not a second public output.
            let outcome=budget.with_memory_cap(cap,|b|native_program::execute(&program,input,b,&mut reject)).map_err(|e|e.to_string());
            budget.output_bytes=public_output;
            (outcome,budget.work.saturating_sub(before))
        });
        if machine.source_internal_work>0{budget.charge(machine.source_internal_work,0)?;}
        if let Err(error)=result{
            if catch_source(&mut machine,&error){
                machine.native_work=machine.native_work.saturating_add(machine.failed_native_work);
                machine.total_steps=machine.total_steps.checked_add(1).ok_or("E_RESOURCE_EXHAUSTED: exact transition count")?;
                source_async_vm::after_success(&mut machine).map_err(|e|->Box<dyn std::error::Error>{e.into()})?;continue;
            }
            if source_async_vm::unhandled(&mut machine,&error).map_err(|e|->Box<dyn std::error::Error>{e.into()})?{machine.native_work=machine.native_work.saturating_add(machine.failed_native_work);machine.total_steps=machine.total_steps.checked_add(1).ok_or("E_RESOURCE_EXHAUSTED: exact transition count")?;continue;}
            if let Some(message)=error.strip_prefix("E_PREDICATE: "){return Err(native_program::retained_owned_predicate(message.into()));}
            if let Some(descriptor)=native_program::source_exception::from_continuation(&error){return Err(Box::new(native_program::source_exception::declared(descriptor)?));}
            return Err(error.into());
        }
        machine.total_steps=machine.total_steps.checked_add(1).ok_or("E_RESOURCE_EXHAUSTED: exact transition count")?;
        source_async_vm::after_success(&mut machine).map_err(|e|->Box<dyn std::error::Error>{e.into()})?;
    }
    if let Some(error)=machine.source_async.terminal_error(){return Err(Box::new(native_program::source_exception::declared(error.clone())?));}
    let retained=live_bytes(&machine);
    let result=machine.result.take().ok_or("E_CONTINUATION: missing completed result")?;
    let scratch=crate::operative::canonical_scratch(&result,&mut |work|budget.charge(work,0))?;
    if retained.saturating_add(scratch)>memory{return Err("E_RESOURCE_EXHAUSTED: canonical result scratch".into());}
    struct Count<'a>{bytes:&'a mut u64,maximum:u64}
    impl std::io::Write for Count<'_>{
        fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{
            *self.bytes=self.bytes.checked_add(bytes.len()as u64).filter(|n|*n<=self.maximum).ok_or_else(||std::io::Error::other("E_RESOURCE_EXHAUSTED: complete symbolic output bytes"))?;
            Ok(bytes.len())
        }
        fn flush(&mut self)->std::io::Result<()>{Ok(())}
    }
    let mut encoded=0;
    crate::operative::canonical_write_metered(&result,Count{bytes:&mut encoded,maximum:budget.limits.output_bytes.saturating_sub(budget.output_bytes)},&mut |work|budget.charge(work,0))?;
    budget.output_bytes=budget.output_bytes.checked_add(encoded).ok_or("E_RESOURCE_EXHAUSTED: complete symbolic output bytes")?;
    budget.check()?;Ok(result)
}
