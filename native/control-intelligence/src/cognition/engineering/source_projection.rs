//! Retained typed source argument boundaries. They belong to the acquired
//! mechanism, not the current caller's words or a particular training case.
//! The same shape is checked during source execution, acquisition and every
//! subsequent composition. No new evaluator or external authority is granted.
use serde_json::{json,Value};
fn schema(shape:&Value,depth:usize)->Result<(),String>{
    if depth>256{return Err("E_RESOURCE: source projection stack admission".into());}
    let kind=shape["kind"].as_str().ok_or("E_TYPE: source projection kind")?;
    match kind{
        "string"|"boolean"|"null"|"number"|"any"=>{if shape.as_object().map_or(0,|v|v.len())!=1{return Err("E_TYPE: scalar source projection fields".into());}},
        "integer"=>{
            let min=shape.get("minimum").map(|v|v.as_i64().ok_or("E_TYPE: integer projection minimum")).transpose()?;
            let max=shape.get("maximum").map(|v|v.as_i64().ok_or("E_TYPE: integer projection maximum")).transpose()?;
            if min.zip(max).is_some_and(|(a,b)|a>b)||shape.as_object().unwrap().keys().any(|k|!matches!(k.as_str(),"kind"|"minimum"|"maximum")){return Err("E_TYPE: integer source projection range".into());}
        },
        "unsignedInteger"=>{
            let min=shape.get("minimum").map(|v|v.as_u64().ok_or("E_TYPE: unsigned projection minimum")).transpose()?;
            let max=shape.get("maximum").map(|v|v.as_u64().ok_or("E_TYPE: unsigned projection maximum")).transpose()?;
            if min.zip(max).is_some_and(|(a,b)|a>b)||shape.as_object().unwrap().keys().any(|k|!matches!(k.as_str(),"kind"|"minimum"|"maximum")){return Err("E_TYPE: unsigned source projection range".into());}
        },
        "record"=>{
            let fields=shape["fields"].as_object().ok_or("E_TYPE: named source projection fields")?;
            if !shape["additional"].is_boolean()||shape.as_object().unwrap().keys().any(|k|!matches!(k.as_str(),"kind"|"fields"|"additional")){return Err("E_TYPE: explicit source record extent".into());}
            for (name,field) in fields{if name.is_empty(){return Err("E_TYPE: nonempty source argument identity".into());}schema(field,depth+1)?;}
        },
        "array"=>{
            if shape.as_object().unwrap().keys().any(|k|!matches!(k.as_str(),"kind"|"items")){return Err("E_TYPE: source array projection fields".into());}schema(&shape["items"],depth+1)?;
        },
        "union"=>{
            let options=shape["options"].as_array().filter(|v|!v.is_empty()).ok_or("E_TYPE: source projection alternatives")?;
            if shape.as_object().unwrap().len()!=2{return Err("E_TYPE: source union projection fields".into());}for option in options{schema(option,depth+1)?;}
        },_=>return Err("E_UNSUPPORTED: source input projection kind".into()),
    }Ok(())
}
fn matches_shape(shape:&Value,value:&Value,depth:usize)->Result<bool,String>{
    if depth>256{return Err("E_RESOURCE: source value projection stack admission".into());}
    Ok(match shape["kind"].as_str().unwrap_or(""){
        "string"=>value.is_string(),"boolean"=>value.is_boolean(),"null"=>value.is_null(),"number"=>value.is_number(),"any"=>true,
        "integer"=>value.as_i64().is_some_and(|n|shape["minimum"].as_i64().is_none_or(|m|n>=m)&&shape["maximum"].as_i64().is_none_or(|m|n<=m)),
        "unsignedInteger"=>value.as_u64().is_some_and(|n|shape["minimum"].as_u64().is_none_or(|m|n>=m)&&shape["maximum"].as_u64().is_none_or(|m|n<=m)),
        "record"=>{let Some(args)=value.as_object()else{return Ok(false);};let fields=shape["fields"].as_object().unwrap();
            if shape["additional"]==false&&args.len()!=fields.len(){return Ok(false);}for(name,field)in fields{let Some(value)=args.get(name)else{return Ok(false);};if !matches_shape(field,value,depth+1)?{return Ok(false);}}true},
        "array"=>{let Some(items)=value.as_array()else{return Ok(false);};for item in items{if !matches_shape(&shape["items"],item,depth+1)?{return Ok(false);}}true},
        "union"=>{for option in shape["options"].as_array().unwrap(){if matches_shape(option,value,depth+1)?{return Ok(true);}}false},_=>false,
    })
}
pub(crate) fn validate(projection:&Value)->Result<(),String>{
    if projection["schema"]!="asterion.control.source-input-projection/1"||projection["sourceLanguage"].as_str().is_none_or(str::is_empty)||
        projection.as_object().is_none_or(|o|o.keys().any(|k|!matches!(k.as_str(),"schema"|"sourceLanguage"|"shape"))){return Err("E_TYPE: exact retained source input projection".into());}
    schema(&projection["shape"],0)
}
pub(crate) fn matches_value_shape(shape:&Value,value:&Value)->Result<bool,String>{schema(shape,0)?;matches_shape(shape,value,0)}
pub(crate) fn matches(projection:&Value,value:&Value)->Result<bool,String>{validate(projection)?;matches_shape(&projection["shape"],value,0)}
pub(crate) fn java(binding:&Value)->Result<Value,String>{
    let params=binding["parameters"].as_array().ok_or("E_TYPE: exact Java source parameter profile")?;let mut fields=serde_json::Map::new();
    for p in params{let name=super::nonempty(p,"name")?;let kind=match p["type"].as_str(){Some("String")=>"string",Some("boolean")=>"boolean",_=>return Err("E_TYPE: unsupported original Java value projection".into())};
        if fields.insert(name,json!({"kind":kind})).is_some(){return Err("E_TYPE: duplicate named original argument".into());}}
    let profile=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"java","shape":{"kind":"record","fields":fields,"additional":false}});validate(&profile)?;Ok(profile)
}

pub(crate) fn rust(profile:&Value)->Result<Value,String>{
    let params=profile["parameters"].as_object().ok_or("E_TYPE: original Rust parameter profile")?;let mut fields=serde_json::Map::new();
    for(name,ty)in params{let shape=match ty.as_str(){
        Some("Value"|"BorrowedValue")=>json!({"kind":"any"}),Some("Str"|"String")=>json!({"kind":"string"}),Some("Bool")=>json!({"kind":"boolean"}),
        Some("I64")=>json!({"kind":"integer"}),Some("I32")=>json!({"kind":"integer","minimum":i32::MIN,"maximum":i32::MAX}),
        Some("U64")=>json!({"kind":"unsignedInteger"}),Some("U32")=>json!({"kind":"unsignedInteger","maximum":u32::MAX}),
        Some("Usize")=>match profile["usizeBits"].as_u64(){Some(32)=>json!({"kind":"unsignedInteger","maximum":u32::MAX}),Some(64)=>json!({"kind":"unsignedInteger"}),_=>return Err("E_TYPE: original Rust usize representation".into())},
        _=>return Err("E_TYPE: original Rust value projection".into())};fields.insert(name.clone(),shape);}
    let projection=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"rust","shape":{"kind":"record","fields":fields,"additional":true}});validate(&projection)?;Ok(projection)
}
