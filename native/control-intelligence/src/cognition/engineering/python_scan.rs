//! Source-wide semantic discovery for the admitted Python constructor profile.
//! Generic host syntax is inspected function by function. Conditional alias
//! constraints are hypotheses for behavioral testing, never fabricated errors.
use super::{digest,encode,nonempty,python_source,required,resident_bytes};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};

#[derive(Default,Clone)]
struct Shape{fields:BTreeMap<String,Value>,uncertain:BTreeSet<String>,open:bool}
fn substitute(node:&Value,scope:&BTreeMap<String,Value>)->Value{
    if node["op"]=="const"{return node.clone();}
    if node["op"]=="var"{if let Some(value)=node["name"].as_str().and_then(|n|scope.get(n)){return value.clone();}}
    match node{Value::Array(v)=>Value::Array(v.iter().map(|n|substitute(n,scope)).collect()),
        Value::Object(v)=>Value::Object(v.iter().map(|(k,n)|(k.clone(),substitute(n,scope))).collect()),_=>node.clone()}
}
fn shape(node:&Value,functions:&Value,scope:&BTreeMap<String,Value>,active:&mut BTreeSet<String>,depth:usize)->Result<Shape,String>{
    if depth>256{return Err("E_RESOURCE: native source shape inspection stack admission".into());}
    Ok(match node["op"].as_str().unwrap_or(""){
        "record"=>Shape{fields:node["fields"].as_object().ok_or("E_TYPE: constructor record fields")?.iter()
            .map(|(k,v)|(k.clone(),substitute(v,scope))).collect(),..Default::default()},
        "const" if node["value"].is_object()=>Shape{fields:node["value"].as_object().unwrap().iter()
            .map(|(k,v)|(k.clone(),json!({"op":"const","value":v}))).collect(),..Default::default()},
        "merge"=>{
            let mut result=Shape::default();
            for part in node["args"].as_array().ok_or("E_TYPE: constructor dictionary composition")?{
                let part=shape(part,functions,scope,active,depth+1)?;
                if part.open{result.uncertain.extend(result.fields.keys().cloned());result.fields.clear();result.open=true;}
                for key in part.uncertain{result.fields.remove(&key);result.uncertain.insert(key);}
                for(key,value)in part.fields{result.uncertain.remove(&key);result.fields.insert(key,value);}
            }result
        },
        "if"=>{
            let left=shape(&node["then"],functions,scope,active,depth+1)?;
            let right=shape(&node["else"],functions,scope,active,depth+1)?;
            let mut uncertain=left.uncertain.union(&right.uncertain).cloned().collect::<BTreeSet<_>>();
            let mut fields=BTreeMap::new();
            for key in left.fields.keys().chain(right.fields.keys()){
                if left.fields.get(key)==right.fields.get(key){if let Some(value)=left.fields.get(key){fields.insert(key.clone(),value.clone());}}
                else{uncertain.insert(key.clone());}
            }
            Shape{fields,uncertain,open:left.open||right.open}
        },
        "call"=>{
            let name=nonempty(node,"name")?;
            if !active.insert(name.clone()){return Ok(Shape{open:true,..Default::default()});}
            let function=functions.get(&name).ok_or("E_DEPENDENCY: source constructor summary")?;
            let parameters=function["parameters"].as_array().ok_or("E_TYPE: summary function signature")?;
            let args=node["args"].as_array().filter(|v|v.len()==parameters.len()).ok_or("E_TYPE: summary function arity")?;
            let mut local=BTreeMap::new();for(p,a)in parameters.iter().zip(args){local.insert(p.as_str().ok_or("E_TYPE: summary parameter")?.into(),substitute(a,scope));}
            let result=shape(&function["body"],functions,&local,active,depth+1)?;active.remove(&name);result
        },
        _=>Shape{open:true,..Default::default()},
    })
}
fn known_text(value:&Value)->Option<&str>{(value["op"]=="const").then(||value["value"].as_str()).flatten()}
fn binding(summary:&Shape,name:&str,default:&str)->Option<Value>{
    if summary.uncertain.contains(name){return None;}
    match summary.fields.get(name){
        Some(value) if value["op"]=="const"&&!value["value"].is_string()=>Some(json!({"op":"const","value":default})),
        Some(value)=>Some(value.clone()),None if !summary.open=>Some(json!({"op":"const","value":default})),None=>None,
    }
}
fn constructor_summary(program:&Value)->Result<Value,String>{
    let summary=shape(&program["body"],&program["functions"],&BTreeMap::new(),&mut BTreeSet::new(),0)?;
    let operation=summary.fields.get("op").and_then(known_text);
    let mut hazards=Vec::new();
    if let Some(operation)=operation.filter(|v|matches!(*v,"map"|"filter"|"fold"|"group")){
        let item=binding(&summary,"itemName","item");let index=binding(&summary,"indexName","index");
        let acc=if operation=="fold"{binding(&summary,"accumulatorName","acc")}else{None};
        for(left_role,right_role,left,right)in [("collection-element","enumeration-ordinal",item.clone(),index.clone()),
            ("collection-element","carried-accumulator",item,acc.clone()),("enumeration-ordinal","carried-accumulator",index,acc)]{
            let(Some(left),Some(right))=(left,right)else{continue;};
            if let(Some(a),Some(b))=(known_text(&left),known_text(&right)){if a!=b{continue;}}
            let mut constraints=Vec::new();
            for(input,value)in [(&left,&right),(&right,&left)]{
                if input["op"]=="input"{if let(Some(path),Some(text))=(input["path"].as_str(),known_text(value)){
                    constraints.push(json!({"inputPath":path,"equals":text,"valueType":"string"}));
                }}
            }
            hazards.push(json!({"kind":"potential-generated-binding-collision","roles":[left_role,right_role],
                "condition":{"op":"compare","operator":"eq","args":[left,right]},"triggerInputConstraints":constraints,
                "consequence":if operation=="group"{"native program rejects aliased group roles"}else{"later role shadows an earlier generated program binding"},
                "status":"inferred-unexecuted","behavioralEvidenceRequired":true}));
        }
    }
    let inputs:BTreeMap<_,_>=summary.fields.iter().filter_map(|(field,value)|{
        (value["op"]=="input").then(||value["path"].as_str().map(|path|(field.clone(),path.to_owned()))).flatten()
    }).collect();
    Ok(json!({"generatedOperation":operation,"directParameterRoles":inputs,"bindingHazards":hazards,
        "conditionalFields":summary.uncertain,"unresolvedObjectShape":summary.open,"hazardDiscoveryComplete":false}))
}

#[derive(Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Scan{schema:String,source:String,source_path:Value,definitions:Value,entries:Vec<String>,next:usize,admitted:Vec<Value>,unresolved:Vec<Value>}
pub(crate) fn scan(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut state:Scan=if let Some(checkpoint)=request.get("checkpoint"){
        if checkpoint["digest"]!=digest("control.engineering.python-scan",&checkpoint["state"])?{return Err("E_INTEGRITY: original source scan checkpoint".into());}
        serde_json::from_value(checkpoint["state"].clone()).map_err(|e|format!("E_CHECKPOINT: source scan: {e}"))?
    }else{
        let definitions=match request.get("definitions"){Some(v)=>v.clone(),None=>super::python_syntax::definitions(required(request,"source")?.as_str().ok_or("E_TYPE: original Python source")?,request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20))?};let entries=definitions.as_object().ok_or("E_TYPE: original Python definitions")?.keys().cloned().collect();
        Scan{schema:"asterion.control.python-source-scan/1".into(),source:required(request,"source")?.as_str().ok_or("E_TYPE: original Python source")?.into(),
            source_path:request["sourcePath"].clone(),definitions,entries,next:0,admitted:vec![],unresolved:vec![]}
    };
    if state.schema!="asterion.control.python-source-scan/1"||state.next>state.entries.len(){return Err("E_CHECKPOINT: original source scan cursor".into());}
    let steps=request["grant"]["steps"].as_u64().unwrap_or(32);let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    if steps==0||memory==0{return Err("E_RESOURCE: positive renewable source scan grants required".into());}
    let mut used=0;let mut blocker=Value::Null;
    while state.next<state.entries.len()&&used<steps{
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
        let required=resident_bytes(&encode(&state)?)?.saturating_mul(4);
        if required>memory{blocker=json!({"kind":"memory","minimumMemoryBytes":required});break;}
        let entry=&state.entries[state.next];
        let imported=python_source::import(&json!({"source":state.source,"sourcePath":state.source_path,"definitions":state.definitions,"entry":entry}));
        match imported{
            Ok(imported)=>{
                let summary=constructor_summary(&imported["program"])?;
                state.admitted.push(json!({"entry":entry,"binding":imported["binding"],"summary":summary}));
            },
            Err(error) if error.starts_with("E_RESOURCE")=>{blocker=json!({"kind":"atomic-function-admission","entry":entry,"detail":error});break;},
            Err(error)=>state.unresolved.push(json!({"entry":entry,"status":"outside-admitted-source-profile","detail":error})),
        }
        state.next+=1;used+=1;
    }
    let complete=state.next==state.entries.len();if !complete&&blocker.is_null(){blocker=json!({"kind":"renewable-function-grant"});}
    let checkpoint=encode(&state)?;
    Ok(json!({"state":if complete{"scanned"}else{"suspended"},"complete":complete,"admitted":state.admitted,"unresolved":state.unresolved,
        "checkpoint":{"digest":digest("control.engineering.python-scan",&checkpoint)?,"state":checkpoint},"blocker":blocker,
        "receipt":{"functionsThisGrant":used,"functionsInspected":state.next,"functionsProvided":state.entries.len(),
            "resumabilityScope":"exact completed function boundaries; semantic lowering of one function is an indivisible admitted operation"},
        "discoveryStatus":"native source-derived conditional hypotheses; independent behavioral confirmation required",
        "sourceSelectionAuthority":"caller supplied original source and generic parser AST; no function entry supplied to scan",
        "generalRepositoryComprehension":false,"publicationAuthorized":false}))
}
