//! Retained typed source argument boundaries. They belong to the acquired
//! mechanism, not the current caller's words or a particular training case.
//! The same shape is checked during source execution, acquisition and every
//! subsequent composition. No new evaluator or external authority is granted.
use serde_json::{json,Value};
pub use control_source_compiler::value_projection::{validate,matches,matches_value_shape};
#[path="source_inferred_python.rs"]mod source_inferred_python;
pub fn python_inferred_signature(definition:&Value,memory:u64,cancel:&std::sync::atomic::AtomicBool)->Result<Option<Value>,String>{source_inferred_python::infer(definition,memory,cancel)}
pub(super) use control_source_compiler::value_projection::record_field_optional;
pub fn java(binding:&Value)->Result<Value,String>{
    let params=binding["parameters"].as_array().ok_or("E_TYPE: exact Java source parameter profile")?;let mut fields=serde_json::Map::new();
    for p in params{let name=super::nonempty(p,"name")?;let shape=match p["type"].as_str(){Some("String")=>json!({"kind":"string"}),Some("boolean")=>json!({"kind":"boolean"}),Some("int")=>json!({"kind":"integer","minimum":i32::MIN,"maximum":i32::MAX}),_=>return Err("E_TYPE: unsupported original Java value projection".into())};
        if fields.insert(name,shape).is_some(){return Err("E_TYPE: duplicate named original argument".into());}}
    let profile=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"java","shape":{"kind":"record","fields":fields,"additional":false}});validate(&profile)?;Ok(profile)
}

/// Python's annotation syntax is source evidence of an intended value domain,
/// not a proof of runtime enforcement. Admit only finite JSON-valued shapes
/// expressed explicitly using ordinary builtin/typing syntax. Unknown aliases,
/// arbitrary class annotations, call expressions and mutable ambient types never
/// become a manufactured typed objective domain.
pub(super) fn python_annotation(node:&Value,depth:usize)->Option<Value>{
    if depth>64{return None;}
    let next=|n:&Value|python_annotation(n,depth+1);
    fn named(n:&Value)->Option<&str>{
        if n["_type"]=="Name"{n["id"].as_str()}else if n["_type"]=="Attribute"&&n["value"]["_type"]=="Name"&&n["value"]["id"]=="typing"{n["attr"].as_str()}else{None}
    }
    if let Some(name)=named(node){return match name{
        "str"=>Some(json!({"kind":"string"})),"bool"=>Some(json!({"kind":"boolean"})),
        "int"=>Some(json!({"kind":"integer"})),"float"=>Some(json!({"kind":"number"})),
        "dict"|"Dict"=>Some(json!({"kind":"record","fields":{},"additional":true})),
        _=>None,
    };}
    if node["_type"]=="Constant"&&node.get("value").is_some_and(Value::is_null){return Some(json!({"kind":"null"}));}
    let union=|mut variants:Vec<Value>|->Option<Value>{
        let mut unique=Vec::new();for v in variants.drain(..){if !unique.contains(&v){unique.push(v);}}
        if unique.is_empty(){None}else if unique.len()==1{unique.pop()}else{Some(json!({"kind":"union","options":unique}))}
    };
    if node["_type"]=="BinOp"&&node["op"]["_type"]=="BitOr"{return union(vec![next(&node["left"])?,next(&node["right"])?]);}
    if node["_type"]=="Subscript"{let base=named(&node["value"])?;let arg=&node["slice"];
        return match base{
            "list"|"List"=>Some(json!({"kind":"array","items":next(arg)?})),
            "Optional"=>union(vec![next(arg)?,json!({"kind":"null"})]),
            "Union" if arg["_type"]=="Tuple"=>union(arg["elts"].as_array()?.iter().map(next).collect::<Option<Vec<_>>>()?),
            _=>None,
        };
    }None
}
/// Extract original string-key accesses from lexical mapping parameters,
/// keeping a *separate* witness projection. A bare dict annotation does not
/// promise any key or value type. Access observations constrain only the
/// prospective input generator, never admission of arbitrary original inputs.
fn map_access_path(node:&Value,aliases:&std::collections::BTreeMap<String,Vec<String>>)->Option<Vec<String>>{
    if node["_type"]=="Name"{return aliases.get(node["id"].as_str()?).cloned();}
    let (parent,key)=if node["_type"]=="Subscript"&&node["slice"]["_type"]=="Constant"{
        (&node["value"],node["slice"]["value"].as_str()?)
    }else if node["_type"]=="Call"&&node["func"]["_type"]=="Attribute"&&node["func"]["attr"]=="get"&&node["args"][0]["_type"]=="Constant"{
        (&node["func"]["value"],node["args"][0]["value"].as_str()?)
    }else{return None;};
    if key.is_empty(){return None;}let mut path=map_access_path(parent,aliases)?;path.push(key.into());Some(path)
}
fn map_accesses(node:&Value,aliases:&std::collections::BTreeMap<String,Vec<String>>,subscripts:&mut std::collections::BTreeSet<Vec<String>>,lookups:&mut std::collections::BTreeSet<Vec<String>>,depth:usize){
    if depth>64{return;}
    if matches!(node["_type"].as_str(),Some("FunctionDef"|"AsyncFunctionDef"|"Lambda"|"ClassDef")){return;}
    if let Some(path)=map_access_path(node,aliases){if path.len()>1{
        if node["_type"]=="Subscript"{subscripts.insert(path);}
        else if node["_type"]=="Call"{lookups.insert(path);}
    }}
    match node{Value::Array(v)=>for n in v{map_accesses(n,aliases,subscripts,lookups,depth+1)},Value::Object(v)=>for n in v.values(){map_accesses(n,aliases,subscripts,lookups,depth+1)},_=>{}}
}
fn add_map_witness(shape:&mut Value,path:&[String]){
    if path.is_empty(){return;}
    if shape["kind"]=="any"{*shape=json!({"kind":"record","fields":{},"additional":true});}
    if shape["kind"]!="record"{return;}
    let Some(fields)=shape["fields"].as_object_mut()else{return;};
    if path.len()==1{fields.entry(path[0].clone()).or_insert_with(||json!({"kind":"any"}));}
    else{let child=fields.entry(path[0].clone()).or_insert_with(||json!({"kind":"record","fields":{},"additional":true}));add_map_witness(child,&path[1..]);}
}
fn mark_map_witness_optional(shape:&mut Value,path:&[String]){
    if shape["kind"]!="record"||path.is_empty(){return;}
    if path.len()==1{
        if !shape["fields"].as_object().is_some_and(|f|f.contains_key(&path[0])){return;}
        if shape["optionalFields"].is_null(){shape["optionalFields"]=json!([]);}
        if let Some(fields)=shape["optionalFields"].as_array_mut(){if !fields.iter().any(|v|v.as_str()==Some(path[0].as_str())){fields.push(json!(path[0]));}}
    }else if let Some(child)=shape["fields"].as_object_mut().and_then(|f|f.get_mut(&path[0])){mark_map_witness_optional(child,&path[1..]);}
}
fn map_witness_projection(definition:&Value,projection:&Value)->Option<(Value,Value,Value,Value)>{
    let fields=projection["shape"]["fields"].as_object()?;let mut aliases=std::collections::BTreeMap::new();let mut subscripts=std::collections::BTreeSet::new();let mut lookups=std::collections::BTreeSet::new();
    for(name,shape)in fields{if shape["kind"]=="record"&&shape["additional"]==true{aliases.insert(name.clone(),vec![name.clone()]);}}
    if aliases.is_empty(){return None;}
    for statement in definition["body"].as_array()?{
        map_accesses(statement,&aliases,&mut subscripts,&mut lookups,0);
        // Only direct sequential single-name aliases are propagated; we
        // never guess bindings across branch, loop or nested lexical scope.
        if statement["_type"]=="Assign"&&statement["targets"].as_array().is_some_and(|v|v.len()==1)&&statement["targets"][0]["_type"]=="Name"{
            if let Some(name)=statement["targets"][0]["id"].as_str(){
                let path=map_access_path(&statement["value"],&aliases);
                aliases.remove(name);if let Some(path)=path{aliases.insert(name.into(),path);}
            }
        }
    }
    let paths=subscripts.union(&lookups).cloned().collect::<std::collections::BTreeSet<_>>();
    if paths.is_empty(){return None;}let mut witness=projection.clone();
    for path in &paths{add_map_witness(&mut witness["shape"],path);}
    let optional=lookups.difference(&subscripts).cloned().collect::<std::collections::BTreeSet<_>>();
    for path in &optional{mark_map_witness_optional(&mut witness["shape"],path);}
    validate(&witness).ok()?;Some((witness,json!(paths),json!(subscripts),json!(optional)))
}
/// Prefer the original source-access witness shape only where available.
/// The nominal declared value shape remains the general runtime boundary.
pub(super) fn python_witness_projection(signature:&Value)->Value{
    signature.get("sourceAccessWitnessProjection").filter(|p|validate(p).is_ok()).unwrap_or(&signature["inputProjection"]).clone()
}
/// Retain the current exact original source's independently inferred input
/// domain as a prospective probe projection, never as an authored annotation.
/// A retained entry's inference is revalidated against the actual re-linked
/// original source before any native execution or repair uses it.
pub(super) fn python_linked_witness_projection(binding:&Value,entry:&Value)->Result<Value,String>{
 let declared=python_witness_projection(&binding["originalDeclaredValueSignature"]);if validate(&declared).is_ok(){return Ok(declared);}
 let current=&binding["actualOriginalSourceInferredValueSignature"];let inferred=python_witness_projection(current);
 if current["schema"]!="asterion.control.python-source-inferred-value-signature/1"||current["actualOriginalStaticSourceOperationRolesComplete"]!=true||validate(&inferred).is_err(){return Ok(Value::Null);}
 if let Some(retained)=entry.get("sourceInferredValueSignature"){if retained["schema"]!=current["schema"]||retained["inputProjection"]!=current["inputProjection"]||entry["sourceInferredSignatureOriginalSourceSha256"]!=binding["sourceSha256"]{return Err("E_INTEGRITY: original inferred Python role projection changed at exact source linkage".into());}}
 Ok(inferred)
}
/// Exact AST declaration metadata used by both compact discovery and the
/// independently linked executable input boundary. A candidate is admitted
/// only when every formal has an explicit supported annotation and capture
/// conventions do not require a separate vararg/ellipsis adapter.
/// A coroutine's declared return annotation describes its awaited result,
/// not the transient coroutine descriptor. An async generator instead has a
/// consumer-owned yield/termination protocol, so it is not admitted as a
/// directly returned value procedure. Nested callable yields do not change
/// the enclosing source declaration's execution kind.
pub(super) fn python_awaited_value_declaration(definition:&Value)->bool{
    fn yield_here(v:&Value)->bool{
        match v["_type"].as_str(){Some("Yield"|"YieldFrom")=>return true,Some("FunctionDef"|"AsyncFunctionDef"|"Lambda"|"ClassDef")=>return false,_=>{}}
        match v{Value::Object(o)=>o.values().any(yield_here),Value::Array(a)=>a.iter().any(yield_here),_=>false}
    }
    definition["_type"]=="AsyncFunctionDef"&&!yield_here(&definition["body"])
}
pub fn python_declared_signature(definition:&Value)->Option<Value>{
    if (definition["_type"]!="FunctionDef"&&!python_awaited_value_declaration(definition))||definition["decorator_list"].as_array().is_none_or(|v|!v.is_empty())||
        definition["type_params"].as_array().is_some_and(|v|!v.is_empty()){return None;}
    let args=&definition["args"];
    if !args["vararg"].is_null()||!args["kwarg"].is_null(){return None;}
    if ["defaults","kw_defaults"].iter().any(|k|args[*k].as_array().into_iter().flatten().any(|v|v["_type"]=="Constant"&&v["value"]["_unsupportedPythonConstant"]=="ellipsis")){return None;}
    // Keys come from formal declarations; no inferred sibling names or input
    // values are needed. All parameters are explicit in the native execution
    // input record, including Python formals that have ordinary defaults.
    let mut fields=serde_json::Map::new();let mut parameters=Vec::new();
    for key in ["posonlyargs","args","kwonlyargs"]{for formal in args[key].as_array()?{
        let name=formal["arg"].as_str()?;let shape=python_annotation(&formal["annotation"],0)?;
        if fields.insert(name.to_owned(),shape.clone()).is_some(){return None;}
        parameters.push(json!({"name":name,"shape":shape,"annotation":formal["annotation"]}));
    }}
    let projection=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"python","shape":{"kind":"record","fields":fields,"additional":false}});
    validate(&projection).ok()?;
    let returns=python_annotation(&definition["returns"],0).map(|shape|json!({"shape":shape,"annotation":definition["returns"]}));
    let mut signature=json!({"schema":"asterion.control.python-declared-value-signature/1","parameters":parameters,"inputProjection":projection,"returnProjection":returns,"actualOriginalAwaitedCoroutineResult":python_awaited_value_declaration(definition),"annotationAuthority":"original source declaration, not runtime type enforcement or a proof of behavior"});
    if let Some((witness,paths,subscripts,optional))=map_witness_projection(definition,&signature["inputProjection"]){
        signature["sourceAccessWitnessProjection"]=witness;signature["sourceObservedStringKeyAccessPaths"]=paths;
        signature["sourceObservedSubscriptKeyPaths"]=subscripts;signature["sourceObservedOptionalLookupKeyPaths"]=optional;
        signature["sourceAccessWitnessAuthority"]=json!("original static string-key reads distinguish direct subscripts from optional dictionary lookups; prospective samples only, no guaranteed original data field or inferred runtime contract");
    }
    Some(signature)
}

/// Native Rust declaration index and semantic compiler share the exact
/// original admitted primitive/JSON signature projection rather than
/// manufacturing eligible Rust entries by lexical resemblance.
pub fn rust_declaration_profiles(parsed:&syn::File,cancel:&std::sync::atomic::AtomicBool)->Result<std::collections::BTreeMap<String,Value>,String>{
    super::rust_source::declaration_profiles(parsed,cancel)
}
pub use control_source_compiler::value_projection::rust;
/// Bind a pool of owner-supplied values to an exact source projection.
/// Every value is consumed once. An alternating-path matching finds a
/// complete assignment; a distinct alternative is explicitly ambiguous.
/// Identical repeated values do not create spurious ambiguity.
pub enum ValueBinding { Unique(Value), Ambiguous, Incompatible, Memory(u64) }
pub fn bind_value_pool(projection:&Value,values:&[Value],memory:u64,cancel:&std::sync::atomic::AtomicBool)->Result<ValueBinding,String>{
    use std::{collections::VecDeque,sync::atomic::Ordering};
    validate(projection)?;
    let check=||if cancel.load(Ordering::Acquire){Err("E_CANCELLED: source argument matching".to_owned())}else{Ok(())};
    let n=values.len();let bytes=(n as u64).saturating_mul(n as u64).saturating_mul(16).saturating_add(super::resident_bytes(&json!(values))?.saturating_mul(8)).saturating_add(super::resident_bytes(projection)?.saturating_mul(8)).saturating_add((n as u64).saturating_mul(1024));
    if bytes>memory{return Ok(ValueBinding::Memory(bytes));}
    fn leaves<'a>(shape:&'a Value,out:&mut Vec<&'a Value>){if shape["kind"]=="record"{for field in shape["fields"].as_object().unwrap().values(){leaves(field,out);}}else{out.push(shape);}}
    fn materialize(shape:&Value,slots:&mut impl Iterator<Item=Value>)->Result<Value,String>{if shape["kind"]=="record"{let mut fields=serde_json::Map::new();for(key,field)in shape["fields"].as_object().unwrap(){fields.insert(key.clone(),materialize(field,slots)?);}Ok(Value::Object(fields))}else{slots.next().ok_or("E_INTEGRITY: source argument matching exhausted".into())}}
    // Nothing outside the admitted domain is executed during matching.
    fn matching(domains:&[Vec<usize>],fixed:Option<(usize,usize)>,cancel:&std::sync::atomic::AtomicBool)->Result<Option<Vec<usize>>,String>{
        use std::{collections::VecDeque,sync::atomic::Ordering};
        let n=domains.len();let mut forward=vec![None;n];let mut reverse=vec![None;n];
        if let Some((slot,value))=fixed{forward[slot]=Some(value);reverse[value]=Some(slot);}
        for root in 0..n{if forward[root].is_some(){continue;}
            if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: source argument matching".into());}
            let mut queue=VecDeque::from([root]);let mut seen=vec![false;n];let mut prev=vec![None;n];seen[root]=true;let mut free=None;
            while let Some(slot)=queue.pop_front(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: source argument matching".into());}
                for &value in &domains[slot]{if prev[value].is_some()||fixed.is_some_and(|(_,v)|v==value){continue;}prev[value]=Some(slot);
                    if let Some(other)=reverse[value]{if !seen[other]{seen[other]=true;queue.push_back(other);}}else{free=Some(value);break;}}
                if free.is_some(){break;}
            }
            let Some(mut value)=free else{return Ok(None);};loop{let slot=prev[value].ok_or("E_INTEGRITY: missing source argument matching predecessor")?;let old=forward[slot];forward[slot]=Some(value);reverse[value]=Some(slot);if let Some(previous)=old{value=previous;}else{break;}}
        }Ok(Some(forward.into_iter().collect::<Option<Vec<_>>>().ok_or("E_INTEGRITY: incomplete source argument matching")?))
    }
    let mut alternatives=VecDeque::from([&projection["shape"]]);let mut chosen=None;
    while let Some(shape)=alternatives.pop_front(){check()?;
        if shape["kind"]=="union"{alternatives.extend(shape["options"].as_array().unwrap());continue;}
        let mut slots=vec![];leaves(shape,&mut slots);if slots.len()!=n{continue;}
        let mut domains=Vec::with_capacity(n);
        for slot in slots{check()?;let mut allowed=vec![];for(i,value)in values.iter().enumerate(){check()?;if matches_value_shape(slot,value)?{allowed.push(i);}}domains.push(allowed);}
        let Some(first)=matching(&domains,None,cancel)?else{continue;};
        let build=|assignment:&[usize]|materialize(shape,&mut assignment.iter().map(|&i|values[i].clone()));
        let input=build(&first)?;if !matches(projection,&input)?{return Err("E_INTEGRITY: matched source projection changed".into());}
        if chosen.as_ref().is_some_and(|other|other!=&input){return Ok(ValueBinding::Ambiguous);}
        for(slot,allowed)in domains.iter().enumerate(){for &value in allowed{check()?;if values[value]==values[first[slot]]{continue;}
            if let Some(other)=matching(&domains,Some((slot,value)),cancel)?{let alternate=build(&other)?;if alternate!=input&&matches(projection,&alternate)?{return Ok(ValueBinding::Ambiguous);}}
        }}
        chosen=Some(input);
    }Ok(chosen.map_or(ValueBinding::Incompatible,ValueBinding::Unique))
}

#[cfg(test)]
mod value_pool_tests{
    use super::*;
    #[test]
    fn exact_source_arguments_consume_all_values_and_reject_true_ambiguity(){
        let cancel=std::sync::atomic::AtomicBool::new(false);
        let projection=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"kotlin","shape":{"kind":"record","additional":false,"fields":{"name":{"kind":"string"},"nested":{"kind":"record","additional":false,"fields":{"enabled":{"kind":"boolean"},"count":{"kind":"integer"}}}}}});
        let values=vec![json!(true),json!("sample"),json!(13)];
        match bind_value_pool(&projection,&values,1<<20,&cancel).unwrap(){ValueBinding::Unique(input)=>assert_eq!(input,json!({"name":"sample","nested":{"enabled":true,"count":13}})),_=>panic!("unique assignment not found")}
        let mut excess=values.clone();excess.push(json!("extra"));assert!(matches!(bind_value_pool(&projection,&excess,1<<20,&cancel).unwrap(),ValueBinding::Incompatible));
        let pair=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"java","shape":{"kind":"record","additional":false,"fields":{"left":{"kind":"string"},"right":{"kind":"string"}}}});
        assert!(matches!(bind_value_pool(&pair,&[json!("x"),json!("y")],1<<20,&cancel).unwrap(),ValueBinding::Ambiguous));
        assert!(matches!(bind_value_pool(&pair,&[json!("x"),json!("x")],1<<20,&cancel).unwrap(),ValueBinding::Unique(_)));
        assert!(matches!(bind_value_pool(&projection,&values,1,&cancel).unwrap(),ValueBinding::Memory(_)));
        // A broad field must not greedily consume the only Boolean value.
        let overlap=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"rust","shape":{"kind":"record","additional":false,"fields":{"a":{"kind":"any"},"b":{"kind":"boolean"}}}});
        match bind_value_pool(&overlap,&[json!(false),json!("data")],1<<20,&cancel).unwrap(){ValueBinding::Unique(v)=>assert_eq!(v,json!({"a":"data","b":false})),_=>panic!("augmenting path did not find actual assignment")}
    }
}
