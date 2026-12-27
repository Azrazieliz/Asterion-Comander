//! Incremental source construction and repair. Every grammar alternative,
//! search node, case cursor and unfinished execution survives a yield.
use super::{analysis, digest, encode, grammar, observations, program, required, resident_bytes, Grammar, Observation};
use crate::cognition::continuation;
#[path="semantic_constraint_frontier.rs"] mod semantic_constraint_frontier;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet, VecDeque}, sync::atomic::{AtomicBool, Ordering}};

const SCHEMA: &str = "asterion.control.program-search/1";
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct SearchNode {
    body: Value,
    derivation: Vec<String>,
    cost: u64,
    repair_path: Option<String>,
    #[serde(default)]
    input_correspondences: BTreeMap<String, String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Expansion { node: SearchNode, hole: String, kind: String, scope: BTreeMap<String, String>, next_production: usize, #[serde(default,skip_serializing_if="Option::is_none")] order:Option<Vec<usize>> }
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct ExpandedChoice{hole:String,kind:String,scope:BTreeMap<String,String>}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Trial { node: SearchNode, next_case: usize, vm: Option<Value>, outputs: Vec<Value>, baseline: bool,
    #[serde(default)] generated: Option<Value>, #[serde(default)] construction_receipt: Option<Value>, #[serde(default)] generated_semantics: Option<Value> }
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Search {
    schema: String,
    grammar: Grammar,
    observations: Vec<Observation>,
    source: Option<Value>,
    baseline: Option<Value>,
    frontier: BTreeMap<u64, VecDeque<SearchNode>>,
    expanding: Option<Expansion>,
    expanded_nodes: Vec<SearchNode>,
    #[serde(default)] expanded_choices:BTreeMap<String,ExpandedChoice>,
    reconsider: VecDeque<Expansion>,
    trial: Option<Trial>,
    retest: VecDeque<Trial>,
    seen: BTreeSet<String>,
    candidates: Vec<Value>,
    deferred: Vec<Value>,
    expanded: u64,
    executed: u64,
    rejected: u64,
    invalid: u64,
    native_steps: u64,
    #[serde(default)] native_primitive_work:u64,
    revisions: u64,
    #[serde(default)] absolute_tolerances: BTreeMap<String,f64>,
    #[serde(default)] structural_refutations:u64,
    #[serde(default)] semantic_refutations:u64,
    #[serde(default)] propagated_hole_constraints:u64,
    #[serde(default)] semantic_native_probe_steps:u64,
    #[serde(default)] priority_profile:u8,
    #[serde(default)] emission_profile:u8,
}

fn seal(state: &Search) -> Result<Value, String> {
    let value = encode(state)?;
    Ok(json!({"state":value,"digest":digest("control.engineering.search-checkpoint",&value)?}))
}
fn open(value: &Value) -> Result<Search, String> {
    if value["digest"] != digest("control.engineering.search-checkpoint", &value["state"])? {
        return Err("E_INTEGRITY: engineering continuation digest".into());
    }
    let mut state: Search = serde_json::from_value(value["state"].clone()).map_err(|e| format!("E_CHECKPOINT: engineering search: {e}"))?;
    if state.schema != SCHEMA { return Err("E_SCHEMA: engineering search version".into()); }
    state.grammar.validate()?;
    let valid_expansion=|e:&Expansion|{if let Some(order)=&e.order{e.next_production<=order.len()&&order.iter().all(|i|*i<state.grammar.productions.len())&&order.iter().copied().collect::<BTreeSet<_>>().len()==order.len()}else{e.next_production<=state.grammar.productions.len()}};
    if state.expanding.as_ref().is_some_and(|e|!valid_expansion(e))||state.reconsider.iter().any(|e|!valid_expansion(e)) ||
        state.trial.as_ref().is_some_and(|t|t.next_case > state.observations.len() || t.outputs.len() != t.next_case) {
        return Err("E_CHECKPOINT: engineering search cursor".into());
    }
    if state.emission_profile>2{return Err("E_REVISION: unsupported engineering emission profile".into());}
    if state.priority_profile>1{return Err("E_REVISION: unsupported engineering frontier priority profile".into());}
    if state.priority_profile==0{
        // Legacy cursors retain every candidate, trial, observation and seen
        // term. Only scheduling changes; no previous execution is replayed.
        for (_,mut nodes) in std::mem::take(&mut state.frontier){
            while let Some(node)=nodes.pop_front(){state.frontier.entry(completion_priority(&node)?).or_default().push_back(node);}
        }
        state.priority_profile=1;
    }
    Ok(state)
}
fn completion_priority(node:&SearchNode)->Result<u64,String>{
    let mut holes=BTreeMap::new();grammar::holes(&node.body,&mut holes)?;
    // One production is required for every distinct unresolved hole. Shared
    // holes are counted once. This lower bound never discards a term and uses
    // neither fitting outputs nor a desired complete source program.
    node.cost.checked_add(holes.len() as u64).ok_or_else(||"E_RESOURCE: engineering completion priority".into())
}
fn first_hole(value: &Value) -> Result<Option<(String, String, BTreeMap<String, String>)>, String> {
    if let Some((id, kind)) = grammar::hole(value) {
        let scope = value.get("scope").map(|v|serde_json::from_value(v.clone())).transpose()
            .map_err(|e|format!("E_TYPE: construction lexical scope: {e}"))?.unwrap_or_default();
        return Ok(Some((id.into(),kind.into(),scope)));
    }
    if value["op"] == "const" { return Ok(None); }
    match value {
        Value::Array(values) => for v in values { if let Some(h) = first_hole(v)? { return Ok(Some(h)); } },
        Value::Object(values) => for(k,v)in values { if value["op"]!="match"||k!="pattern" { if let Some(h) = first_hole(v)? { return Ok(Some(h)); } } },
        _ => {},
    }
    Ok(None)
}
fn normalize_holes(value: &mut Value, names: &mut BTreeMap<String, String>) {
    if let Some((id,_)) = grammar::hole(value) {
        let key = id.to_owned(); let next = format!("h{}",names.len());
        value["$hole"] = json!(names.entry(key).or_insert(next)); return;
    }
    if value["op"] == "const" { return; }
    let matching=value["op"]=="match";
    match value {
        Value::Array(values) => for v in values { normalize_holes(v,names); },
        Value::Object(values) => for(k,v)in values { if !matching||k!="pattern"{normalize_holes(v,names);} },
        _ => {},
    }
}
fn instantiate(value: &Value, scope: &BTreeMap<String, String>) -> Result<Value, String> {
    if let Some((id,kind)) = grammar::hole(value) {
        let mut local = scope.clone();
        if let Some(bind) = value.get("bind") {
            let additions:BTreeMap<String,String> = serde_json::from_value(bind.clone()).map_err(|e|format!("E_TYPE: acquired lexical binding: {e}"))?;
            local.extend(additions);
        }
        return Ok(json!({"$hole":format!("insert.{id}"),"type":kind,"scope":local}));
    }
    if value["op"] == "const" { return Ok(value.clone()); }
    Ok(match value {
        Value::Array(v) => Value::Array(v.iter().map(|x|instantiate(x,scope)).collect::<Result<_,_>>()?),
        Value::Object(v) => Value::Object(v.iter().map(|(k,x)|Ok((k.clone(),if value["op"]=="match"&&k=="pattern"{x.clone()}else{instantiate(x,scope)?}))).collect::<Result<_,String>>()?),
        _ => value.clone(),
    })
}
fn substitute(value: &mut Value, id: &str, replacement: &Value) {
    if grammar::hole(value).is_some_and(|(key,_)|key==id) { *value=replacement.clone(); return; }
    if value["op"] == "const" { return; }
    let matching=value["op"]=="match";
    match value {
        Value::Array(values)=>for v in values{substitute(v,id,replacement);},
        Value::Object(values)=>for(k,v)in values{if !matching||k!="pattern"{substitute(v,id,replacement);}},
        _=>{},
    }
}
fn insert(state:&mut Search,mut node:SearchNode)->Result<bool,String>{
    normalize_holes(&mut node.body,&mut BTreeMap::new());
    let identity=digest("control.engineering.partial-program",&node.body)?;
    if !state.seen.insert(identity){return Ok(false);}
    state.frontier.entry(completion_priority(&node)?).or_default().push_back(node);Ok(true)
}
/// Conservative, fit-only constraint propagation through constructors and
/// selected branches. An unresolved hole, variable, call, unhandled operator
/// or exhausted proof grant is *unknown*, never grounds for discarding a term.
/// A refutation remains valid under any later hole filling or grammar growth.
fn structural_mismatch(expression:&Value,input:&Value,expected:&Value,tolerance:Option<f64>,fuel:&mut u64,depth:usize,cancel:&AtomicBool)->bool{
    if cancel.load(Ordering::Acquire)||*fuel==0||depth>=256||grammar::hole(expression).is_some(){return false;}
    *fuel-=1;
    fn known_mismatch(actual:&Value,expected:&Value,tolerance:Option<f64>,fuel:&mut u64,depth:usize,cancel:&AtomicBool)->bool{
        if cancel.load(Ordering::Acquire)||*fuel==0||depth>=256{return false;}*fuel-=1;
        match (actual,expected){
            (Value::Object(a),Value::Object(b))=>{
                if a.len()!=b.len(){return true;}
                for (key,value) in a{if *fuel==0{return false;}
                    let Some(other)=b.get(key)else{return true;};
                    if known_mismatch(value,other,None,fuel,depth+1,cancel){return true;}
                }false
            },
            (Value::Array(a),Value::Array(b))=>{
                if a.len()!=b.len(){return true;}
                for (value,other) in a.iter().zip(b){if *fuel==0{return false;}
                    if known_mismatch(value,other,None,fuel,depth+1,cancel){return true;}
                }false
            },
            (Value::Object(_)|Value::Array(_),_)|(_,Value::Object(_)|Value::Array(_))=>true,
            _=>!crate::cognition::induction::observed_matches(actual,expected,tolerance),
        }
    }
    fn direct<'a>(expression:&'a Value,input:&'a Value)->Option<&'a Value>{
        if grammar::hole(expression).is_some(){return None;}
        match expression["op"].as_str()?{
            "const"=>expression.get("value"),
            "input"=>match expression.get("path"){
                None=>Some(input),Some(path)=>path.as_str().and_then(|path|input.pointer(path)),
            },_=>None,
        }
    }
    if let Some(value)=direct(expression,input){return known_mismatch(value,expected,tolerance,fuel,depth+1,cancel);}
    match expression["op"].as_str(){
        Some("record")=>{
            let Some(fields)=expression.get("fields").filter(|f|grammar::hole(f).is_none()).and_then(Value::as_object)else{return false;};
            let Some(output)=expected.as_object()else{return true;};
            if fields.len()!=output.len(){return true;}
            for (key,value) in fields{if *fuel==0{return false;}
                let Some(other)=output.get(key)else{return true;};
                if structural_mismatch(value,input,other,None,fuel,depth+1,cancel){return true;}
            }false
        },
        Some("array")=>{
            let Some(items)=expression["items"].as_array()else{return false;};let Some(output)=expected.as_array()else{return true;};
            if items.len()!=output.len(){return true;}
            for (value,out) in items.iter().zip(output){if *fuel==0{return false;}
                if structural_mismatch(value,input,out,None,fuel,depth+1,cancel){return true;}
            }false
        },
        Some("if")=>{
            if let Some(condition)=direct(&expression["condition"],input).and_then(Value::as_bool){
                structural_mismatch(&expression[if condition{"then"}else{"else"}],input,expected,tolerance,fuel,depth+1,cancel)
            }else{
                structural_mismatch(&expression["then"],input,expected,tolerance,fuel,depth+1,cancel)&&
                    structural_mismatch(&expression["else"],input,expected,tolerance,fuel,depth+1,cancel)
            }
        },
        Some("let")=>structural_mismatch(&expression["body"],input,expected,tolerance,fuel,depth+1,cancel),
        _=>false,
    }
}
fn structural_refuted(state:&Search,node:&SearchNode,mut fuel:u64,cancel:&AtomicBool)->bool{
    if grammar::hole(&node.body).is_some()||!matches!(node.body["op"].as_str(),Some("const"|"input"|"record"|"array"|"if"|"let")){return false;}
    for observation in &state.observations{
        if cancel.load(Ordering::Acquire)||fuel==0{break;}fuel-=1;
        // A constructor's returned AST is not the final observed value;
        // only its actual independently executed generated program can fit.
        if observation.execution_input.is_some(){continue;}
        if structural_mismatch(&node.body,&observation.input,&observation.output,
            state.absolute_tolerances.get(&observation.id).copied(),&mut fuel,0,cancel){return true;}
    }false
}
fn take_frontier(state:&mut Search)->Option<SearchNode>{
    let key=*state.frontier.first_key_value()?.0;
    let node=state.frontier.get_mut(&key)?.pop_front();
    if state.frontier.get(&key).is_some_and(VecDeque::is_empty){state.frontier.remove(&key);}
    node
}
fn emitted_program(state:&Search,body:Value)->Value{
    let mut emitted=state.source.clone().unwrap_or_else(||if state.emission_profile==2{program(Value::Null,&BTreeMap::new())}else{program(Value::Null,&state.grammar.functions)});
    if state.emission_profile==0||state.source.is_none()&&state.emission_profile<2{emitted["body"]=body;if emitted.get("functions").is_some()||!state.grammar.functions.is_empty(){emitted["functions"]=json!(state.grammar.functions);}return emitted;}
    // An acquired source grammar is evidence and a search vocabulary, not
    // ownership of every helper it contains. Preserve all original helpers
    // verbatim; include only new dependencies the proposed body actually calls.
    // Source-free synthesis owns only the exact reachable callable closure
    // of the proposed program, not every unrelated acquired helper.
    // Profile v2 uses this same source for actual fit VM and candidate
    // output; old construction cursors and original-source repairs retain
    // their previous emission recipe and exact original declarations.
    let mut functions=if state.source.is_none(){serde_json::Map::new()}else{emitted["functions"].as_object().cloned().unwrap_or_default()};
    let mut reached=BTreeSet::new();let mut pending=vec![&body];
    while let Some(node)=pending.pop(){
        if node["op"]=="const"{continue;}
        if node["op"]=="call"{
            if let Some(name)=node["name"].as_str(){
                if reached.insert(name.to_owned()){
                    if let Some(helper)=state.grammar.functions.get(name){
                        functions.entry(name.to_owned()).or_insert_with(||helper.clone());pending.push(&helper["body"]);
                    }
                }
            }
        }
        match node{Value::Array(items)=>pending.extend(items),Value::Object(fields)=>for(key,value)in fields{if node["op"]!="match"||key!="pattern"{pending.push(value);}},_=>{}}
    }
    emitted["body"]=body;
    if emitted.get("functions").is_some()||!functions.is_empty(){emitted["functions"]=Value::Object(functions);}
    emitted
}

/// Analogical transfer of a source-acquired production into a structurally
/// corresponding original subtree. Operand holes retain the actual original
/// expressions; literal syntax and binding declarations come from the acquired
/// source. No named defect, target path, new identifier, or desired program is
/// baked into this mechanism. Behavioral evidence selects among alternatives.
fn transfer(template:&Value,original:&Value,bindings:&mut BTreeMap<String,Value>)->Option<Value>{
    if let Some((id,_))=grammar::hole(template){
        if let Some(prior)=bindings.get(id){if prior!=original{return None;}}
        else{bindings.insert(id.into(),original.clone());}
        return Some(original.clone());
    }
    if template["op"]=="const"{return Some(template.clone());}
    match(template,original){
        (Value::Object(left),Value::Object(right))=>{
            if left.get("op").is_some()&&left.get("op")!=right.get("op"){return None;}
            let mut result=right.clone();
            for(key,value)in left{
                if template["op"]=="match"&&key=="pattern"{result.insert(key.clone(),value.clone());continue;}
                let replacement=match right.get(key){
                    Some(prior)=>transfer(value,prior,bindings)?,
                    None if !value.is_object()&&!value.is_array()=>value.clone(),
                    None=>return None,
                };
                result.insert(key.clone(),replacement);
            }
            Some(Value::Object(result))
        },
        (Value::Array(left),Value::Array(right)) if left.len()==right.len()=>{
            Some(Value::Array(left.iter().zip(right).map(|(a,b)|transfer(a,b,bindings)).collect::<Option<_>>()?))
        },
        (Value::Object(_),_)|(Value::Array(_),_)=>None,
        _=>Some(template.clone()),
    }
}

/// Infer interface alpha-renaming from common record-field data flow. This is
/// useful when acquired source and a target constructor use different local
/// parameter names for the same output role. Only direct, unambiguous flows
/// are admitted; neither names nor a desired corrected expression are given
/// to the searcher. The resulting hypothesis is still checked behaviorally.
fn input_correspondences(template:&Value,original:&Value)->BTreeMap<String,String>{
    fn flows(node:&Value,prefix:&str,out:&mut BTreeMap<String,BTreeSet<String>>){
        match node["op"].as_str().unwrap_or(""){
            "record"=>if let Some(fields)=node["fields"].as_object(){for(key,value)in fields{
                let path=format!("{prefix}/{}",analysis::escape(key));
                if value["op"]=="input"{if let Some(input)=value["path"].as_str(){out.entry(path).or_default().insert(input.into());}}
                else{flows(value,&path,out);}
            }},
            "merge"=>if let Some(parts)=node["args"].as_array(){for part in parts{flows(part,prefix,out);}},
            _=>{},
        }
    }
    let(mut left,mut right)=(BTreeMap::new(),BTreeMap::new());
    flows(template,"",&mut left);flows(original,"",&mut right);
    let mut alternatives:BTreeMap<String,BTreeSet<String>>=BTreeMap::new();
    for(role,inputs)in left{if inputs.len()==1{if let Some(targets)=right.get(&role).filter(|v|v.len()==1){
        alternatives.entry(inputs.into_iter().next().unwrap()).or_default().extend(targets.iter().cloned());
    }}}
    alternatives.into_iter().filter_map(|(source,targets)|if targets.len()==1{
        let target=targets.into_iter().next().unwrap();(source!=target).then_some((source,target))
    }else{None}).collect()
}
fn rename_inputs(node:&mut Value,correspondences:&BTreeMap<String,String>){
    if node["op"]=="const"{return;}
    if node["op"]=="input"{if let Some(replacement)=node["path"].as_str().and_then(|path|correspondences.get(path)){node["path"]=json!(replacement);}return;}
    let matching=node["op"]=="match";
    match node{Value::Array(items)=>for value in items{rename_inputs(value,correspondences);},
        Value::Object(fields)=>for(key,value)in fields{if !matching||key!="pattern"{rename_inputs(value,correspondences);}},_=>{}}
}

pub fn start_search(request:&Value,repair:bool)->Result<Value,String>{
    let grammar=Grammar::read(required(request,"grammar")?)?;
    let observations=observations(required(request,"observations")?,true)?;
    let absolute_tolerances=crate::cognition::induction::tolerances(request,&observations)?;
    let mut state=Search{schema:SCHEMA.into(),grammar,observations,source:None,baseline:None,frontier:BTreeMap::new(),expanding:None,
        expanded_nodes:vec![],expanded_choices:BTreeMap::new(),reconsider:VecDeque::new(),trial:None,retest:VecDeque::new(),
        seen:BTreeSet::new(),candidates:vec![],deferred:vec![],expanded:0,executed:0,rejected:0,invalid:0,native_steps:0,native_primitive_work:0,revisions:0,absolute_tolerances,structural_refutations:0,semantic_refutations:0,propagated_hole_constraints:0,semantic_native_probe_steps:0,priority_profile:1,emission_profile:if repair{1}else{2}};
    if repair {
        let source=required(request,"program")?.clone();
        analysis::pure_closed(&source)?;
        let (nodes,semantics)=analysis::inspect_nodes(&source,request.get("inputTypes"))?;
        // Candidate construction retains exact original functions; a grammar
        // cannot silently change dependencies while replacing an expression.
        if let Some(functions)=source["functions"].as_object(){for(k,v)in functions{
            if state.grammar.functions.insert(k.clone(),v.clone()).is_some_and(|prior|prior!=*v){return Err("E_DEPENDENCY: repair grammar changed an exact original function".into());}
        }}
        for node in nodes.iter().filter(|n|n.path.starts_with("/body")) {
            if let Some(scope)=request.get("repairScope").and_then(Value::as_array){
                if !scope.iter().filter_map(Value::as_str).any(|p|node.path==p||node.path.strip_prefix(p).is_some_and(|tail|tail.starts_with('/'))){continue;}
            }
            let mut body=source["body"].clone();let local=&node.path[5..];
            let target=body.pointer_mut(local).ok_or("E_INVARIANT: repair source subtree")?;
            let original_target=target.clone();
            let repair_hole=json!({"$hole":"h0","type":node.result_type,"scope":node.lexical_scope});
            let replaced=resident_bytes(target)?.div_ceil(1024).max(1);*target=repair_hole;
            insert(&mut state,SearchNode{body,derivation:vec![],cost:replaced,repair_path:Some(node.path.clone()),input_correspondences:BTreeMap::new()})?;
            let priority=if semantics["diagnostics"].as_array().is_some_and(|rows|rows.iter().any(|d|d["path"]==node.path&&d["kind"]=="binding-collision")){0}else{1};
            let productions=state.grammar.productions.clone();
            for production in &productions{
                if production.requires.iter().any(|(name,kind)|
                    node.lexical_scope.get(name).is_none_or(|bound|!analysis::compatible(kind,bound))){continue;}
                let mut holes=BTreeMap::new();grammar::holes(&production.template,&mut holes)?;
                let mut replacement=if holes.is_empty()&&analysis::compatible(&node.result_type,&production.result_type){production.template.clone()}
                    else if production.template["op"]==original_target["op"]{
                        let Some(value)=transfer(&production.template,&original_target,&mut BTreeMap::new())else{continue;};value
                    }else{continue;};
                let input_correspondences=input_correspondences(&replacement,&original_target);
                rename_inputs(&mut replacement,&input_correspondences);
                if replacement==original_target{continue;}
                let mut body=source["body"].clone();*body.pointer_mut(local).ok_or("E_INVARIANT: transferred original source")?=replacement;
                insert(&mut state,SearchNode{body,derivation:vec![production.id.clone()],cost:priority,repair_path:Some(node.path.clone()),input_correspondences})?;
            }
        }
        state.trial=Some(Trial{node:SearchNode{body:source["body"].clone(),derivation:vec![],cost:0,repair_path:None,input_correspondences:BTreeMap::new()},next_case:0,vm:None,outputs:vec![],baseline:true,generated:None,construction_receipt:None,generated_semantics:None});
        state.source=Some(source);
    }else{
        let body=json!({"$hole":"h0","type":state.grammar.start,"scope":{}});
        insert(&mut state,SearchNode{body,derivation:vec![],cost:0,repair_path:None,input_correspondences:BTreeMap::new()})?;
    }
    seal(&state)
}

/// The compact typed fit scheduler supplies an internal priority trial.
/// Replay its full expression with the existing original fit evaluator;
/// keep the normal grammar frontier available if the trial fails.
pub(super) fn verify_original_search_scope(checkpoint:&Value,grammar_value:&Value,fit_value:&Value)->Result<(),String>{
    let state=open(checkpoint)?;let grammar=Grammar::read(grammar_value)?;let fit=observations(fit_value,true)?;
    if encode(&state.grammar)?!=encode(&grammar)?||encode(&state.observations)?!=encode(&fit)?{
        return Err("E_REVISION: acquired subplan priority inputs differ from the original complete search".into());
    }Ok(())
}
pub(super) fn prioritize_primitive_seed(checkpoint:&Value,seed:&Value)->Result<Value,String>{
    let mut state=open(checkpoint)?;if state.source.is_some(){return Err("E_SCOPE: primitive priority trial requires a construction cursor".into());}
    let body=required(seed,"body")?.clone();let derivation:Vec<String>=serde_json::from_value(required(seed,"derivation")?.clone()).map_err(|e|format!("E_TYPE: primitive derivation: {e}"))?;
    if derivation.is_empty()||derivation.iter().any(|id|!state.grammar.productions.iter().any(|p|&p.id==id)){return Err("E_EVIDENCE: primitive priority trial lacks acquired source productions".into());}
    let mut holes=BTreeMap::new();grammar::holes(&body,&mut holes)?;if !holes.is_empty(){return Err("E_SCOPE: primitive priority trial has unresolved operands".into());}
    analysis::pure_closed(&program(body.clone(),&state.grammar.functions))?;
    let identity=digest("control.engineering.partial-program",&body)?;
    let node=if state.seen.insert(identity){
        SearchNode{body,derivation,cost:seed["cost"].as_u64().ok_or("E_TYPE: seed cost")?,repair_path:None,input_correspondences:BTreeMap::new()}
    }else{
        // A complete source term can already be in the regular frontier,
        // waiting behind thousands of equivalent-cost alternatives. Move
        // that exact original node into the priority trial, preserving its
        // actual provenance and avoiding needless duplicate execution. If
        // it was already trialled or is not queued, leave it untouched.
        let queued=state.frontier.iter().find_map(|(&k,nodes)|nodes.iter().position(|node|node.body==body).map(|i|(k,i)));
        let Some((key,index))=queued else{return seal(&state);};
        let node=state.frontier.get_mut(&key).and_then(|nodes|nodes.remove(index)).ok_or("E_INVARIANT: queued source priority term")?;
        if state.frontier.get(&key).is_some_and(VecDeque::is_empty){state.frontier.remove(&key);}
        node
    };
    // Preserve a previously suspended reviewed-source trial exactly, including
    // its executed observations and VM continuation, while trying the new
    // primitive proposal. No earlier rejected term is replayed.
    if let Some(trial)=state.trial.take(){state.retest.push_front(trial);}
    state.trial=Some(Trial{node,next_case:0,vm:None,outputs:vec![],baseline:false,generated:None,construction_receipt:None,generated_semantics:None});
    seal(&state)
}

fn candidate(state:&Search,trial:&Trial)->Result<Value,String>{
    let emitted=emitted_program(state,trial.node.body.clone());
    // Dependencies may be retained even when a particular body production is
    // unused. Preserve the conservative acquisition closure, including prior
    // roots inherited by natively generated source, for evaluator isolation.
    let training_roots:BTreeSet<_>=state.observations.iter().map(|o|o.source_root.clone()).chain(
        state.grammar.productions.iter().flat_map(|p|p.source_roots.clone())).chain(state.grammar.source_digests.keys().cloned()).collect();
    let mut result=json!({"schema":"asterion.control.constructed-procedure/1","program":emitted,
        "programDigest":digest("control.engineering.source",&emitted)?,"constructedBy":"native-typed-production-search",
        "constructionMechanisms":["source-acquired structural correspondence","typed executable composition"],
        "inputCorrespondences":trial.node.input_correspondences,
        "productionDerivation":trial.node.derivation,"trainingRoots":training_roots,
        "trainingRootScope":"conservative complete acquired-grammar dependency closure and fit observations",
        "fit":{"observations":state.observations.iter().map(|o|o.id.clone()).collect::<Vec<_>>(),"outputs":trial.outputs,
            "allObservedCasesMatched":true,"absoluteTolerances":state.absolute_tolerances,
            "criterion":"exact values unless explicit original measurement tolerances supplied"},"acquisitionScope":"observational fit within acquired source grammar",
        "attribution":{"external":"generic algorithms, supplied originals/measurements and independent evaluation",
            "native":"typed scoped composition and observed execution","programNoveltyQualified":false,"noveltyRequiresOriginalArtifactComparison":true},
        "independentQualification":false,"activationAuthorized":false,"generalEngineeringQualified":false});
    if state.source.is_none()&&state.emission_profile==2{
        let selected=trial.node.derivation.iter().map(String::as_str).collect::<BTreeSet<_>>();
        let mut production_witnesses=Vec::new();for production in &state.grammar.productions{if selected.contains(production.id.as_str()){production_witnesses.push(json!({"productionId":production.id,"originalSourceRoots":production.source_roots,"exactProductionTemplateDigest":digest("control.engineering.production", &json!({"type":production.result_type,"template":production.template,"requires":production.requires}))?}));}}
        let functions=emitted["functions"].as_object();let mut reached=Vec::new();for(name,definition)in functions.into_iter().flatten(){reached.push(json!({"callable":name,"exactOriginalCallableDefinitionDigest":digest("control.engineering.retained-callable",definition)?}));}
        result["actualSelectedAcquiredSourceMechanismClosure"]=json!({"schema":"asterion.control.selected-native-construction-closure/1","actualEmittedProgramDigest":result["programDigest"],"actualSelectedSourceProductionWitnesses":production_witnesses,"actualReachedCallableDefinitionWitnesses":reached,
            "actualOriginalAcquiredGrammarCallableCount":state.grammar.functions.len(),"actualReachableEmittedCallableCount":functions.map_or(0,serde_json::Map::len),"actualUnreachableAcquiredCallableDefinitionsNotRetained":true,"actualConservativeFullSourceExposurePreservedForIndependentAssessment":true,"actualSourceFreeFitAndCandidateUseSameEmissionRecipe":true});
    }
    if let Some(source)=&state.source{
        let path=trial.node.repair_path.as_deref().ok_or("E_INVARIANT: source candidate repair point")?;
        let body_patch=json!({"operation":"replace","path":path,"before":source.pointer(path),"after":emitted.pointer(path)});
        let mut patches=vec![body_patch.clone()];
        if source.get("functions")!=emitted.get("functions"){
            patches.push(json!({"operation":if source.get("functions").is_some(){"replace"}else{"add"},"path":"/functions",
                "before":source.get("functions"),"after":emitted.get("functions")}));
        }
        result["sourceProposal"]=json!({"sourceProfile":"asterion.program/1","beforeDigest":digest("control.engineering.source",source)?,
            "afterDigest":digest("control.engineering.source",&emitted)?,"replacementProgram":emitted,
            "patch":body_patch,"patches":patches,"dependencyChangesExplicit":true,
            "baselineObservation":state.baseline,"publicationAuthorized":false,"nativeAuthoredReplacement":true,
            "scope":"one inferred expression replacement in exact native program source"});
    }
    Ok(result)
}

pub fn resume_search(checkpoint:&Value,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut state=open(checkpoint)?;
    let steps=grant["steps"].as_u64().unwrap_or(4096);
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let vm_steps=grant["executionSteps"].as_u64().unwrap_or(512);
    let primitive_work=grant["primitiveWork"].as_u64().unwrap_or(1_000_000);let total_primitive=grant["totalPrimitiveWork"].as_u64().unwrap_or(u64::MAX);let total_native_steps=grant["totalNativeSteps"].as_u64().unwrap_or(u64::MAX);
    if steps==0||memory==0||vm_steps==0||primitive_work==0{return Err("E_RESOURCE: positive renewable engineering grants required".into());}
    let before=state.expanded;let before_native=state.native_steps;let before_primitive=state.native_primitive_work;let before_tested=state.executed;
    let mut used=0;let mut status="suspended";let mut reason=json!({"kind":"work-grant"});let mut found=None;
    let mut resident=resident_bytes(&encode(&state)?)?.saturating_mul(2);
    let mut semantic_meter=semantic_constraint_frontier::Meter::new(primitive_work.min(total_primitive),total_native_steps);
    loop{
        if cancel.load(Ordering::Acquire){reason=json!({"kind":"interrupted"});break;}
        if used>=steps{break;}
        let remaining_primitive=total_primitive.saturating_sub(state.native_primitive_work-before_primitive).saturating_sub(semantic_meter.probe_work);if remaining_primitive==0{reason=json!({"kind":"shared-primitive-work-grant"});break;}let remaining_native=total_native_steps.saturating_sub(state.native_steps-before_native).saturating_sub(semantic_meter.probe_steps);if remaining_native==0{reason=json!({"kind":"shared-native-step-grant"});break;}semantic_meter.constrain_grant(remaining_primitive,remaining_native);
        if resident>memory{reason=json!({"kind":"memory","minimumMemoryBytes":resident});break;}
        used+=1;
        if let Some(mut trial)=state.trial.take(){
            if trial.next_case==state.observations.len(){
                if trial.baseline{
                    state.executed=state.executed.checked_add(1).ok_or("E_RESOURCE: engineering execution counter")?;
                    let passed=trial.outputs.iter().all(|v|v["matched"]==true);
                    state.baseline=Some(json!({"outputs":trial.outputs,"allObservedCasesMatched":passed,
                        "sourceDigest":digest("control.engineering.source",state.source.as_ref().ok_or("E_INVARIANT: original source")?)?}));
                    if passed{status="already-satisfies-evidence";reason=Value::Null;break;}
                    continue;
                }
                let produced=candidate(&state,&trial)?;
                let needed=resident_bytes(&encode(&state)?)?.saturating_mul(2)
                    .saturating_add(resident_bytes(&encode(&trial)?)?.saturating_mul(2))
                    .saturating_add(resident_bytes(&produced)?.saturating_mul(2));
                if needed>memory{state.trial=Some(trial);reason=json!({"kind":"memory","minimumMemoryBytes":needed});break;}
                state.executed=state.executed.checked_add(1).ok_or("E_RESOURCE: engineering execution counter")?;
                state.candidates.push(produced.clone());found=Some(produced);
                status="candidate";reason=Value::Null;break;
            }
            let observation=&state.observations[trial.next_case];
            let source=trial.generated.clone().unwrap_or_else(||emitted_program(&state,trial.node.body.clone()));
            if trial.vm.is_none(){
                match analysis::pure_closed(&source){
                    Ok(())=>{},
                    Err(error)=>{state.invalid+=1;if trial.baseline{return Err(error);}continue;}
                }
                let input=if trial.generated.is_some(){observation.execution_input.as_ref().ok_or("E_CHECKPOINT: constructed program context")?}else{&observation.input};
                trial.vm=Some(continuation::start(&source,input)?);
            }
            // Trial outputs, generated programs and deferred/candidate records
            // can grow independently of frontier insertions. Account for the
            // actual retained trial before granting its next native execution.
            resident=resident_bytes(&encode(&state)?)?.saturating_mul(2)
                .saturating_add(resident_bytes(&encode(&trial)?)?.saturating_mul(2))
                .saturating_add(resident_bytes(&source)?);
            if resident>memory{state.trial=Some(trial);reason=json!({"kind":"memory","minimumMemoryBytes":resident});break;}
            let vm_grant=json!({"steps":vm_steps.min(remaining_native),"memoryBytes":memory.saturating_sub(resident/2).max(memory/4),"primitiveWork":primitive_work.min(remaining_primitive)});
            let result=continuation::resume(trial.vm.as_ref().unwrap(),&vm_grant,cancel)?;
            state.native_steps=state.native_steps.checked_add(result["receipt"]["stepsThisGrant"].as_u64().unwrap_or(0)).ok_or("E_RESOURCE: engineering execution steps")?;state.native_primitive_work=state.native_primitive_work.checked_add(result["receipt"]["nativeWorkThisGrant"].as_u64().unwrap_or(0)).ok_or("E_RESOURCE: engineering primitive work")?;
            trial.vm=Some(result["checkpoint"].clone());
            match result["state"].as_str().unwrap_or(""){
                "suspended"=>{
                    let mut detail=result["blocker"].clone();
                    for field in ["minimumMemoryBytes","requestedMemoryBytes"]{if let Some(n)=detail[field].as_u64(){detail[field]=json!(n.saturating_add(resident/2));}}
                    reason=json!({"kind":"execution-grant","program":digest("control.engineering.source",&source)?,"case":observation.id,"detail":detail});state.trial=Some(trial);break;
                },
                "blocked"=>{
                    let detail=result["blocker"]["detail"].as_str().unwrap_or("");
                    if detail.starts_with("E_UNSUPPORTED"){
                        state.deferred.push(json!({"trial":trial,"blocker":result["blocker"]}));
                        if state.source.is_some()&&state.baseline.is_none(){status="blocked";reason=result["blocker"].clone();break;}
                        continue;
                    }
                    if trial.baseline{
                        trial.outputs.push(json!({"observation":observation.id,"matched":false,"executionError":result["blocker"]}));
                        trial.next_case+=1;trial.vm=None;trial.generated=None;trial.construction_receipt=None;trial.generated_semantics=None;state.trial=Some(trial);
                    }else{state.rejected+=1;state.executed+=1;}
                },
                "completed"=>{
                    if observation.execution_input.is_some()&&trial.generated.is_none(){
                        let constructed=super::generated_program(&result["result"],observation)?;
                        match analysis::pure_closed(&constructed){
                            Ok(())=>{
                                trial.generated_semantics=Some(analysis::analyze_program(&constructed,None)?);
                                trial.generated=Some(constructed);trial.construction_receipt=Some(result["receipt"].clone());trial.vm=None;state.trial=Some(trial);continue;
                            },
                            Err(error)=>{
                                if trial.baseline{trial.outputs.push(json!({"observation":observation.id,"matched":false,"constructionError":error}));trial.next_case+=1;trial.vm=None;state.trial=Some(trial);}
                                else{state.rejected+=1;state.executed+=1;}
                                continue;
                            }
                        }
                    }
                    let matched=crate::cognition::induction::observed_matches(&result["result"],&observation.output,state.absolute_tolerances.get(&observation.id).copied());
                    trial.outputs.push(json!({"observation":observation.id,"actual":result["result"],"matched":matched,
                        "executionReceipt":result["receipt"],"constructionReceipt":trial.construction_receipt,
                        "constructedProgramSemantics":trial.generated_semantics}));
                    trial.next_case+=1;trial.vm=None;trial.generated=None;trial.construction_receipt=None;trial.generated_semantics=None;
                    if matched||trial.baseline{state.trial=Some(trial);}else{state.rejected+=1;state.executed+=1;}
                },
                _=>return Err("E_INVARIANT: unknown native execution state".into()),
            }
            continue;
        }
        if let Some(mut expansion)=state.expanding.take(){
            if expansion.next_production==expansion.order.as_ref().map_or(state.grammar.productions.len(),Vec::len){
                state.expanded+=1;
                let pin=digest("control.engineering.partial-program",&expansion.node.body)?;state.expanded_choices.insert(pin,ExpandedChoice{hole:expansion.hole.clone(),kind:expansion.kind.clone(),scope:expansion.scope.clone()});
                if !state.expanded_nodes.iter().any(|n|n.body==expansion.node.body){state.expanded_nodes.push(expansion.node);}
                resident=resident_bytes(&encode(&state)?)?.saturating_mul(2);continue;
            }
            let index=expansion.order.as_ref().map_or(expansion.next_production,|order|order[expansion.next_production]);let production=&state.grammar.productions[index];
            if !analysis::compatible(&expansion.kind,&production.result_type)||production.requires.iter().any(|(name,kind)|
                expansion.scope.get(name).is_none_or(|bound|!analysis::compatible(kind,bound))){
                expansion.next_production+=1;state.expanding=Some(expansion);continue;
            }
            let replacement=instantiate(&production.template,&expansion.scope)?;
            let mut node=expansion.node.clone();substitute(&mut node.body,&expansion.hole,&replacement);
            node.derivation.push(production.id.clone());node.cost=node.cost.checked_add(1).ok_or("E_RESOURCE: construction complexity")?;
            let bytes=resident_bytes(&encode(&node)?)?.saturating_mul(2).saturating_add(512);
            if resident.saturating_add(bytes)>memory{
                state.expanding=Some(expansion);reason=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(bytes)});break;
            }
            if insert(&mut state,node)?{resident=resident.saturating_add(bytes);}
            expansion.next_production+=1;state.expanding=Some(expansion);continue;
        }
        if let Some(trial)=state.retest.pop_front(){state.trial=Some(trial);continue;}
        if let Some(expansion)=state.reconsider.pop_front(){state.expanding=Some(expansion);continue;}
        let Some(node)=take_frontier(&mut state)else{
            status=if state.deferred.is_empty(){"grammar-exhausted"}else{"blocked"};
            reason=json!({"kind":if state.deferred.is_empty(){"no-further-candidates-in-current-grammar"}else{"runtime-capability-gap"},
                "objectiveSolved":false,"requires":"additional source productions, evidence, or execution capability"});break;
        };
        if structural_refuted(&state,&node,primitive_work,cancel){
            state.structural_refutations=state.structural_refutations.checked_add(1).ok_or("E_RESOURCE: structural refutation counter")?;
            continue;
        }
        let strict=state.source.as_ref().is_none_or(|p|p["numericPolicy"]=="strict-reference-v1"||p["numericPolicy"].is_null());
        let constraints=if strict{semantic_constraint_frontier::analyze(&node.body,&state.observations,&state.absolute_tolerances,&state.grammar.functions,&mut semantic_meter,cancel)}else{semantic_constraint_frontier::Constraints::default()};
        state.propagated_hole_constraints=state.propagated_hole_constraints.saturating_add(constraints.propagated);
        if constraints.refuted{state.semantic_refutations=state.semantic_refutations.saturating_add(1);continue;}
        if let Some((id,kind,scope,order))=semantic_constraint_frontier::select(&node.body,&state.grammar,&constraints,&state.observations,&mut semantic_meter,cancel)?{
            state.expanding=Some(Expansion{node,hole:id,kind,scope,next_production:0,order:Some(order)});
        }else{
            state.trial=Some(Trial{node,next_case:0,vm:None,outputs:vec![],baseline:false,generated:None,construction_receipt:None,generated_semantics:None});
        }
    }
    state.semantic_native_probe_steps=state.semantic_native_probe_steps.saturating_add(semantic_meter.probe_steps);
    state.revisions=state.revisions.checked_add(1).ok_or("E_RESOURCE: engineering checkpoint revision")?;
    let count=state.frontier.values().map(VecDeque::len).sum::<usize>();
    let mut result=json!({"state":status,"checkpoint":seal(&state)?,"reason":reason,
        "receipt":{"schedulingStepsThisGrant":used,"expandedThisGrant":state.expanded-before,"expandedTotal":state.expanded,
            "executedThisGrant":state.executed-before_tested,"executedTotal":state.executed,"rejected":state.rejected,"invalid":state.invalid,
            "structurallyRefutedTerms":state.structural_refutations,"semanticConstraintRefutedTerms":state.semantic_refutations,"actualPropagatedTypedHoleConstraints":state.propagated_hole_constraints,"actualNativeSemanticProbeStepsTotal":state.semantic_native_probe_steps,"actualNativeSemanticProbesThisGrant":semantic_meter.probes,"actualNativeSemanticProbeStepsThisGrant":semantic_meter.probe_steps,"actualNativeSemanticProbePrimitiveWorkThisGrant":semantic_meter.probe_work,"actualSemanticProbeCacheHitsThisGrant":semantic_meter.hits,
            "nativeStepsThisGrant":state.native_steps-before_native,"nativeStepsTotal":state.native_steps,"nativePrimitiveWorkThisGrant":state.native_primitive_work-before_primitive,"nativePrimitiveWorkTotal":state.native_primitive_work,"actualSharedPrimitiveWorkThisGrant":(state.native_primitive_work-before_primitive).saturating_add(semantic_meter.probe_work),"frontierSize":count,
            "deferred":state.deferred.len(),"revision":state.revisions,"lifetimeAllowance":Value::Null},
        "objectiveComplete":false,"independentQualification":false,"canonicalWrite":false});
    result["searchOrdering"]=json!({"profile":"production-cost-plus-unfilled-holes/1","admissibleCompletionLowerBound":true,"frontierPrunedByHeuristic":false,"exactFitConstraintPropagation":"typed lexical def-use, actual source callable parameters, exact primitive inverse constraints, known higher-order collection element obligations and branch contradiction; unknown remains searchable","actualHoleScheduling":"most constrained original fit role then type/scope-admissible production count; all compatible productions remain queued","structuralRefutationsUseFitOnly":true});
    if let Some(candidate)=found{result["candidate"]=candidate;}
    Ok(result)
}

/// New evidence strengthens the fitting problem. Already disproven programs
/// stay disproven; previous fits are replayed only against the newly added
/// cases. Existing search and interpreter cursors are not reset.
pub(crate) fn refine(request:&Value)->Result<Value,String>{
    let mut state=open(required(request,"checkpoint")?)?;
    let added=match request.get("observations"){
        None=>vec![],Some(Value::Array(rows)) if rows.is_empty()=>vec![],Some(rows)=>observations(rows,true)?
    };
    let mut ids:BTreeSet<_>=state.observations.iter().map(|v|v.id.clone()).collect();
    let old_len=state.observations.len();
    for row in &added{if !ids.insert(row.id.clone()){return Err("E_EVIDENCE: refinement must add distinct actual observations".into());}}
    state.absolute_tolerances.extend(crate::cognition::induction::tolerances(request,&added)?);
    state.observations.extend(added);
    let evidence_added=state.observations.len()>old_len;
    let mut source_extended=false;
    if let Some(grammar)=request.get("grammar"){
        let next=Grammar::read(grammar)?;
        if next.start!=state.grammar.start||state.grammar.functions.iter().any(|(name,body)|next.functions.get(name)!=Some(body))||next.productions.len()<state.grammar.productions.len()||
            state.grammar.source_digests.iter().any(|(id,pin)|next.source_digests.get(id)!=Some(pin))||
            state.grammar.productions.iter().zip(&next.productions).any(|(p,n)|n.id!=p.id||n.template!=p.template||n.result_type!=p.result_type||n.requires!=p.requires||p.source_roots.iter().any(|root|!n.source_roots.contains(root))){
            return Err("E_REVISION: refinement can append productions; source semantics cannot change under a saved search".into());
        }
        source_extended=next.productions.len()>state.grammar.productions.len()||next.functions.len()>state.grammar.functions.len()||
            next.source_digests.len()>state.grammar.source_digests.len()||state.grammar.productions.iter().zip(&next.productions).any(|(p,n)|n.source_roots.iter().any(|root|!p.source_roots.contains(root)));
        // Previously exhausted partial terms try only appended productions;
        // their old branches and completed trials are never replayed.
        let old_productions=state.grammar.productions.len();
        for node in &state.expanded_nodes{
            let pin=digest("control.engineering.partial-program",&node.body)?;
            let selection=state.expanded_choices.get(&pin).map(|h|(h.hole.clone(),h.kind.clone(),h.scope.clone()));
            if let Some((id,kind,scope))=selection.or(first_hole(&node.body)?){
                let order=semantic_constraint_frontier::extension_order(&next,&kind,&scope,old_productions);
                if !order.is_empty(){state.reconsider.push_back(Expansion{node:node.clone(),hole:id,kind,scope,next_production:0,order:Some(order)});}
            }
        }
        // A live/reconsidered cursor with an explicit order retains all old
        // remaining operands and appends every newly admitted production.
        for expansion in state.expanding.iter_mut().chain(state.reconsider.iter_mut()){
            if let Some(order)=&mut expansion.order{let added=semantic_constraint_frontier::extension_order(&next,&expansion.kind,&expansion.scope,old_productions);for index in added{if !order.contains(&index){order.push(index);}}}
        }
        state.grammar=next;
        // Newly acquired complete procedures are directly testable. Existing
        // function identities are immutable; appended dependencies cannot
        // silently alter the behavior of a retained earlier candidate.
        let proposals=state.grammar.productions[old_productions..].to_vec();
        for production in proposals{
            let mut holes=BTreeMap::new();grammar::holes(&production.template,&mut holes)?;
            if holes.is_empty()&&production.requires.is_empty()&&analysis::compatible(&state.grammar.start,&production.result_type){
                let path=state.source.as_ref().map(|_|"/body".to_owned());
                insert(&mut state,SearchNode{body:production.template,derivation:vec![production.id],cost:0,repair_path:path,input_correspondences:BTreeMap::new()})?;
            }
        }
    }
    if !source_extended&&!evidence_added{return Err("E_EVIDENCE: refinement requires actual source extension or new observations".into());}
    let previous_fits=state.candidates.len();
    // Grammar growth does not require executing any unchanged fitting row.
    // Existing frozen candidates keep their original program and provenance;
    // new candidates use the extended dependency closure.
    let retest=if evidence_added{std::mem::take(&mut state.candidates)}else{vec![]};
    for candidate in retest{
        let body=candidate["program"]["body"].clone();
        let derivation=serde_json::from_value(candidate["productionDerivation"].clone()).map_err(|e|e.to_string())?;
        let node=SearchNode{body,derivation,cost:0,repair_path:candidate["sourceProposal"]["patch"]["path"].as_str().map(str::to_owned),
            input_correspondences:serde_json::from_value(candidate.get("inputCorrespondences").cloned().unwrap_or_else(||json!({}))).map_err(|e|format!("E_TYPE: retained input correspondence: {e}"))?};
        let outputs=candidate["fit"]["outputs"].as_array().filter(|v|v.len()==old_len).ok_or("E_CHECKPOINT: retained fit observations")?.clone();
        state.retest.push_back(Trial{node,next_case:old_len,vm:None,outputs,baseline:false,generated:None,construction_receipt:None,generated_semantics:None});
    }
    if request["retryBlocked"]==true{
        for deferred in state.deferred.drain(..){
            let trial:Trial=serde_json::from_value(deferred["trial"].clone()).map_err(|e|e.to_string())?;
            if state.trial.is_none(){state.trial=Some(trial);}else{state.frontier.entry(completion_priority(&trial.node)?).or_default().push_back(trial.node);}
        }
    }
    Ok(json!({"state":"suspended","checkpoint":seal(&state)?,"oldObservations":old_len,"observations":state.observations.len(),
        "previousFitsRequireNewEvidence":evidence_added,"previousFitsRetainedWithoutExecution":if evidence_added{0}else{previous_fits},
        "previousFitObservationsReplayed":0,"sourceExtended":source_extended,
        "previousRejectedTrialsRevisited":false,"independentQualification":false}))
}
