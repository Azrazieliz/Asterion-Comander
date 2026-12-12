//! Resumable control flow for the existing WP09 `asterion.program/1` language.
//!
//! This is an execution adapter, not a second file format. Strict primitive
//! semantics are executed by WP09. The adapter retains the exact expression,
//! lexical bindings and collection/iteration cursor between physical grants.
//! Checkpoint digests detect corruption; authorization/authentication belong to
//! the existing encrypted host task store. A checkpoint is not a proof.
use asterion_store::{native_program, operative::{Budget, Limits}};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::BTreeMap, sync::atomic::{AtomicBool, Ordering}};

// Version 2 distinguishes an absent slot from an actual JSON null result.
const SCHEMA: &str = "asterion.control.program-continuation/2";
type Scope = BTreeMap<String, Value>;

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
    scope: Scope,
    phase: String,
    #[serde(default)] index: usize,
    #[serde(default)] paths: Vec<String>,
    #[serde(default)] values: Vec<Value>,
    #[serde(default)] collection: Option<u64>,
    #[serde(default)] accumulator: Value,
    #[serde(default)] maximum: u64,
    #[serde(default)] iterations: u64,
}
impl Frame {
    fn new(path: String, scope: Scope) -> Self {
        Self { path, scope, phase: "enter".into(), index: 0, paths: vec![], values: vec![],
            collection:None, accumulator: Value::Null, maximum: 0, iterations: 0 }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Machine {
    schema: String,
    program: Value,
    input: Value,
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
    base_bytes:u64,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Collection{items:Vec<Value>,output:Vec<Value>,resident_bytes:u64}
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
        .saturating_add(f.scope.iter().map(|(k,v)|128+k.len()as u64+value_bytes(v)).sum::<u64>())
        .saturating_add(f.values.iter().map(value_bytes).sum::<u64>()).saturating_add(value_bytes(&f.accumulator)));
    m.base_bytes.saturating_add(frames).saturating_add(m.collections.values().map(|c|c.resident_bytes).sum::<u64>())
        .saturating_add(m.pending.as_ref().map(value_bytes).unwrap_or(0)).saturating_add(m.result.as_ref().map(value_bytes).unwrap_or(0))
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

fn digest(domain: &str, value: &Value) -> Result<String, String> {
    asterion_store::operative::digest(domain, value).map_err(|e| e.to_string())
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
fn source_frame(machine:&Machine,path:String,scope:Scope)->Result<Frame,String>{
    // Missing syntax is a source program error. Never persist an unresolvable
    // expression reference and then misreport it as corrupted continuation.
    if machine.program.pointer(&path).is_none(){return Err("E_TYPE: expected op".into());}
    Ok(Frame::new(path,scope))
}
fn push_child(machine: &mut Machine, frame: Frame, path: String, scope: Scope)->Result<(),String> {
    let child=source_frame(machine,path,scope)?;
    machine.frames.push(frame);machine.frames.push(child);Ok(())
}
fn tail_child(machine:&mut Machine,path:String,scope:Scope)->Result<(),String>{
    let child=source_frame(machine,path,scope)?;machine.frames.push(child);Ok(())
}

pub fn start(program: &Value, input: &Value) -> Result<Value, String> {
    if program["schema"] != "asterion.program/1" || program["numericPolicy"] != "strict-reference-v1" {
        return Err("E_UNSUPPORTED: existing WP09 program and strict numeric policy required".into());
    }
    if !program["body"].is_object() { return Err("E_TYPE: native program body".into()); }
    let m = Machine {schema:SCHEMA.into(), program:program.clone(), input:input.clone(),
        program_digest:digest("control.continuation.program",program)?, input_digest:digest("control.continuation.input",input)?,
        frames:vec![Frame::new("/body".into(), Scope::new())], pending:None, result:None,
        total_steps:0, native_work:0, revision:0,collections:BTreeMap::new(),next_collection:0,
        base_bytes:value_bytes(program).saturating_add(value_bytes(input)).saturating_add(2048)};
    seal(&m)
}
fn seal(m: &Machine) -> Result<Value, String> {
    let state=enc(m)?;
    Ok(json!({"state":state,"digest":digest("control.continuation.state",&state)?}))
}
fn open(checkpoint: &Value) -> Result<Machine, String> {
    if checkpoint["digest"] != digest("control.continuation.state",&checkpoint["state"])? {
        return Err("E_INTEGRITY: computational continuation digest".into());
    }
    let mut m:Machine=serde_json::from_value(checkpoint["state"].clone()).map_err(|e|format!("E_CONTINUATION: {e}"))?;
    if m.schema != SCHEMA || m.program_digest!=digest("control.continuation.program",&m.program)? ||
        m.input_digest!=digest("control.continuation.input",&m.input)? {
        return Err("E_REVISION: computational continuation source identity".into());
    }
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
    Ok(m)
}
fn resource_error(error: &str) -> bool {
    error.starts_with("E_RESOURCE") || error.starts_with("E_LIMIT") || error.starts_with("E_CANCELLED")
}
/// Each call's steps and primitive work are renewable physical grants. There is
/// no cumulative task allowance. Completed children are never evaluated again.
pub fn resume(checkpoint:&Value, grant:&Value, cancel:&AtomicBool)->Result<Value,String> {
    let steps=grant.get("steps").map(|v|v.as_u64().ok_or("E_TYPE: positive step grant")).transpose()?.unwrap_or(4096);
    let memory=grant.get("memoryBytes").map(|v|v.as_u64().ok_or("E_TYPE: memory grant")).transpose()?.unwrap_or(64<<20);
    let primitive_work=grant.get("primitiveWork").map(|v|v.as_u64().ok_or("E_TYPE: primitive work grant")).transpose()?.unwrap_or(1_000_000);
    if steps==0 || memory==0 || primitive_work==0 {return Err("E_RESOURCE: positive renewable grants required".into());}
    let mut machine=open(checkpoint)?;
    let before=machine.total_steps;let before_work=machine.native_work;
    let mut reason=Value::Null;let mut outcome="suspended";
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
            let result=step(&mut machine, primitive_work, memory/2, cancel);
            match result {
                Ok(())=>{
                    machine.total_steps=machine.total_steps.checked_add(1).ok_or("E_RESOURCE: exact continuation counter")?;
                    // This is a transfer/admission check at the exact completed
                    // step, not abandonment or rollback of established results.
                    let size=live_bytes(&machine);
                    if size.saturating_mul(4)>memory {
                        reason=json!({"kind":"memory", "minimumMemoryBytes":size.saturating_mul(4),"completedStepRetained":true});break;
                    }
                },
                Err(error)=>{
                    machine.frames.truncate(stack_len.saturating_sub(1));
                    if let Some(frame)=frame {machine.frames.push(frame);}
                    machine.pending=pending;machine.native_work=prior_work;
                    // A step can allocate a collection before discovering a
                    // missing child expression. Roll back only new handles;
                    // established collections are never cloned or replayed.
                    machine.collections.retain(|id,_|*id<prior_collection);
                    machine.next_collection=prior_collection;
                    if resource_error(&error) {
                        reason=json!({"kind":"primitive-grant", "detail":error,"requestedPrimitiveWork":primitive_work.saturating_mul(2),
                            "minimumMemoryBytes":memory.saturating_mul(2),"replayScope":"unfinished indivisible primitive only"});
                    } else {outcome="blocked";reason=json!({"kind":"program", "detail":error});}
                    break;
                }
            }
        }
    }
    if machine.result.is_some(){outcome="completed";reason=Value::Null;}
    if outcome=="suspended" && reason.is_null(){reason=json!({"kind":"renewable-step-grant"});}
    machine.revision=machine.revision.checked_add(1).ok_or("E_RESOURCE: exact continuation revision")?;
    let receipt=json!({"stepsThisGrant":machine.total_steps-before,"totalSteps":machine.total_steps,
        "nativeWorkThisGrant":machine.native_work-before_work,"totalNativeWork":machine.native_work,
        "nativeWorkAccounting":"completed native primitives; unsuccessful indivisible attempts can consume additional work",
        "revision":machine.revision,"wp09Revision":crate::foundation::WP09_REVISION,
        "sourceProgramDigest":machine.program_digest,"inputDigest":machine.input_digest,
        "scope":"resumable WP09 control flow; atomic pure primitives use exact native runtime",
        "independentProof":false,"remainingFrames":machine.frames.len(),"lifetimeAllowance":Value::Null});
    let bounded_incomplete=machine.result.as_ref().is_some_and(|v|v.get("complete")==Some(&Value::Bool(false)));
    let mut result=json!({"state":outcome,"checkpoint":seal(&machine)?,"receipt":receipt,
        "computationComplete":outcome=="completed","objectiveComplete":outcome=="completed"&&!bounded_incomplete,
        "boundedResultIncomplete":bounded_incomplete,"suspended":outcome=="suspended","blocker":reason});
    if let Some(value)=machine.result {result["result"]=value;}
    Ok(result)
}

fn atomic(expression:&Value,input:&Value,work:u64,memory:u64,cancel:&AtomicBool)->Result<(Value,u64),String>{
    let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":expression});
    let limits=Limits{work,memory_bytes:memory,output_bytes:memory,read_bytes:memory,..Default::default()};
    let mut budget=Budget::new(limits,cancel);
    let mut reject=|_:u32,_:&Value,_:u64,_:u64|->asterion_store::Result<(Value,u64)>{Err("E_PERMISSION: continuation has no ambient effect capability".into())};
    let value=native_program::execute(&program,input,&mut budget,&mut reject).map_err(|e|e.to_string())?;
    Ok((value,budget.work))
}
fn finish(machine:&mut Machine,value:Value){
    if machine.frames.is_empty(){
        machine.result=Some(if machine.program["returnTrace"]==true{json!({"result":value,"rewrites":[]})}else{value});
        machine.pending=None;
    }else{machine.pending=Some(value);}
}

/// Static operand metadata belongs to the existing programming language, not
/// an intent router. Unsupported native forms remain explicitly unsupported.
fn operand_paths(e:&Value)->Result<Vec<String>,String>{
    let op=string(e,"op")?;
    let fields:&[&str]=match op {
        "entries"|"length"|"keys"|"normalize"|"digest"|"not"|"text.chars"|"text.byte-length"|"match"=>&["value"],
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
        "compare"|"integer"|"arithmetic"|"concat"|"merge"=>return Ok(e["args"].as_array().ok_or("E_TYPE: primitive args")?.iter().enumerate().map(|(i,_)|format!("/args/{i}")).collect()),
        "array"=>return Ok(e["items"].as_array().ok_or("E_TYPE: array items")?.iter().enumerate().map(|(i,_)|format!("/items/{i}")).collect()),
        "record"=>return Ok(e["fields"].as_object().ok_or("E_TYPE: record fields")?.keys().map(|k|format!("/fields/{}",pointer_key(k))).collect()),
        "get"=>{let mut p=vec!["/value".into()];if !e["path"].is_string(){p.push("/path".into());}return Ok(p);},
        _=>return Err(format!("E_UNSUPPORTED: continuation operand semantics for {op}")),
    };
    Ok(fields.iter().filter(|k|e.get(**k).is_some()).map(|k|format!("/{k}")).collect())
}

fn step(machine:&mut Machine, work:u64, memory:u64, cancel:&AtomicBool)->Result<(),String>{
    let Some(mut f)=machine.frames.pop() else {
        if let Some(value)=machine.pending.take(){machine.result=Some(value);return Ok(());}
        return Err("E_CONTINUATION: empty unresolved execution".into());
    };
    let e=machine.program.pointer(&f.path).ok_or("E_CONTINUATION: source expression")?.clone();
    let op=string(&e,"op")?;
    match (op,f.phase.as_str()) {
        ("const","enter")=>finish(machine,e.get("value").ok_or("E_TYPE: constant body")?.clone()),
        ("input","enter")=>finish(machine,machine.input.pointer(e["path"].as_str().unwrap_or("")).ok_or("E_PATH: native input selection")?.clone()),
        ("var","enter")=>finish(machine,f.scope.get(string(&e,"name")?).ok_or("E_SCOPE: unbound native variable")?.clone()),
        ("if","enter")|("assert","enter")=>{f.phase="condition".into();let p=child(&f.path,"condition");let scope=f.scope.clone();push_child(machine,f,p,scope)?;},
        ("if","condition")=>{
            let truth=take_value(machine)?.as_bool().ok_or("E_TYPE: exact conditional boolean")?;
            let path=child(&f.path,if truth{"then"}else{"else"});tail_child(machine,path,f.scope)?;
        },
        ("assert","condition")=>{
            if !take_value(machine)?.as_bool().ok_or("E_TYPE: exact assertion boolean")?{
                let code=match e.get("code"){None=>"required owned constraint",Some(v)=>v.as_str().ok_or("E_TYPE: owned predicate identifier")?};
                return Err(format!("E_PREDICATE: {code}"));
            }
            tail_child(machine,child(&f.path,"value"),f.scope)?;
        },
        ("let","enter")|("let","binding")=>{
            let bindings=e["bindings"].as_array().ok_or("E_TYPE: lexical bindings")?;
            if f.phase=="binding" {
                let name=string(&bindings[f.index],"name")?;f.scope.insert(name.into(),take_value(machine)?);f.index+=1;
            }
            if f.index==bindings.len(){tail_child(machine,child(&f.path,"body"),f.scope)?;}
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
                let mut scope=Scope::new();for(p,v)in parameters.iter().zip(f.values){scope.insert(p.as_str().ok_or("E_TYPE: parameter name")?.into(),v);}
                tail_child(machine,format!("/functions/{}/body",pointer_key(name)),scope)?;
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
                }f.index+=1;f.phase="loop".into();machine.frames.push(f);return Ok(());
            }
            if f.index==collection(machine,&f)?.items.len(){
                match op{
                    "fold"=>{consume_collection(machine,&f)?;finish(machine,f.accumulator);},
                    "group"|"sort"|"unique"=>{
                        let key=json!({"op":"get","value":{"op":"var","name":"item"},"path":"/key"});
                        let mut call=json!({"op":op,"value":literal(json!(collection(machine,&f)?.output)),"key":key});
                        if let Some(order)=e.get("order"){call["order"]=order.clone();}
                        let(value,spent)=atomic(&call,&Value::Null,work,memory,cancel)?;machine.native_work=machine.native_work.saturating_add(spent);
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
                if matches!(op,"sort"|"unique"){scope.insert("item".into(),item.clone());}
                else{scope.insert(item_name.into(),item.clone());scope.insert(index_name.into(),json!(f.index));}
                if op=="fold"{scope.insert(e["accumulatorName"].as_str().unwrap_or("acc").into(),f.accumulator.clone());}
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
            let mut scope=f.scope.clone();scope.insert(state_name.into(),f.accumulator.clone());scope.insert(index_name.into(),json!(f.iterations));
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
                let mut expression=e.clone();
                for(path,value)in f.paths.iter().zip(f.values){*expression.pointer_mut(path).ok_or("E_CONTINUATION: primitive operand path")?=literal(value);}
                if op=="get"{
                    let source=&expression["value"]["value"];
                    let path=if e["path"].is_string(){e["path"].as_str()}else{expression["path"]["value"].as_str()}.ok_or("E_TYPE: computed JSON pointer")?;
                    if !path.is_empty()&&!path.starts_with('/'){return Err("E_PATH: JSON pointer must be empty or begin with slash".into());}
                    if source.pointer(path).is_none() && e.get("default").is_some(){tail_child(machine,child(&f.path,"default"),f.scope)?;return Ok(());}
                    expression.as_object_mut().ok_or("E_TYPE")?.remove("default");
                }
                let(value,spent)=atomic(&expression,&Value::Null,work,memory,cancel)?;
                machine.native_work=machine.native_work.saturating_add(spent);finish(machine,value);
            }
        },
        _=>return Err(format!("E_CONTINUATION: invalid phase {} for {op}",f.phase)),
    }
    Ok(())
}

pub fn execute_cancelable(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    match q["operation"].as_str().unwrap_or("") {
        "cognition.program.start"=>Ok(json!({"checkpoint":start(&q["program"],&q["input"])?,"state":"suspended","objectiveComplete":false})),
        "cognition.program.resume"=>resume(&q["checkpoint"],&q["grant"],cancel),
        "cognition.program.run"=>resume(&start(&q["program"],&q["input"] )?,&q["grant"],cancel),
        _=>Err("E_UNSUPPORTED: computational continuation operation".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn program(body:Value)->Value{json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":body})}
    fn finish_all(p:&Value,input:&Value,steps:u64)->Value{
        let cancel=AtomicBool::new(false);let mut state=start(p,input).unwrap();let mut last=0;
        loop{let result=resume(&state,&json!({"steps":steps}),&cancel).unwrap();
            assert_ne!(result["state"],"blocked","{result}");
            assert!(result["receipt"]["totalSteps"].as_u64().unwrap()>=last);last=result["receipt"]["totalSteps"].as_u64().unwrap();
            if result["state"]=="completed"{return result;}
            state=serde_json::from_str(&result["checkpoint"].to_string()).unwrap();
        }
    }
    #[test]fn nested_collections_resume_without_repeating_completed_bodies(){
        let p=program(json!({"op":"fold","value":{"op":"input"},"initial":literal(0.into()),
            "body":{"op":"integer","operator":"add","args":[{"op":"var","name":"acc"},{"op":"var","name":"item"}]}}));
        let input=json!([7,-4,13,28,5]);let resumed=finish_all(&p,&input,1);let single=finish_all(&p,&input,10000);
        assert_eq!(resumed["result"],49);assert_eq!(resumed["result"],single["result"]);
        assert_eq!(resumed["receipt"]["totalSteps"],single["receipt"]["totalSteps"]);
        assert_eq!(atomic(&p["body"],&input,1_000_000,64<<20,&AtomicBool::new(false)).unwrap().0,resumed["result"]);
    }
    #[test]fn recursion_lexical_scope_and_short_circuit_survive_each_step(){
        let mut p=program(json!({"op":"call","name":"sum","args":[literal(8.into())]}));
        p["functions"]=json!({"sum":{"parameters":["n"],"body":{"op":"if","condition":{"op":"compare","operator":"eq","args":[{"op":"var","name":"n"},literal(0.into())]},
            "then":literal(0.into()),"else":{"op":"integer","operator":"add","args":[{"op":"var","name":"n"},{"op":"call","name":"sum","args":[{"op":"integer","operator":"sub","args":[{"op":"var","name":"n"},literal(1.into())]}]}]}}}});
        assert_eq!(finish_all(&p,&Value::Null,1)["result"],36);
        let short=program(json!({"op":"and","items":[literal(false.into()),{"op":"var","name":"not-bound"}]}));
        assert_eq!(finish_all(&short,&Value::Null,1)["result"],false);
    }
    #[test]fn corruption_cancellation_and_dynamic_grants_preserve_state(){
        let p=program(json!({"op":"range","start":literal(3.into()),"end":literal(14.into())}));
        let mut cp=start(&p,&Value::Null).unwrap();let cancel=AtomicBool::new(true);
        let stopped=resume(&cp,&json!({"steps":1}),&cancel).unwrap();assert_eq!(stopped["state"],"suspended");assert_eq!(stopped["receipt"]["totalSteps"],0);
        cp["state"]["input"]=json!(9);assert!(resume(&cp,&json!({"steps":1}),&AtomicBool::new(false)).is_err());
        let all=finish_all(&p,&Value::Null,2);assert_eq!(all["result"],json!((3..14).collect::<Vec<_>>()));
    }
    #[test]fn iterate_source_maximum_is_not_a_lifetime_reasoning_limit(){
        let p=program(json!({"op":"iterate","initial":literal(0.into()),"maximum":literal(20.into()),
            "condition":{"op":"compare","operator":"lt","args":[{"op":"var","name":"state"},literal(10.into())]},
            "body":{"op":"integer","operator":"add","args":[{"op":"var","name":"state"},literal(1.into())]}}));
        assert_eq!(finish_all(&p,&Value::Null,1)["result"],json!({"state":10,"iterations":10,"complete":true}));
    }
}
