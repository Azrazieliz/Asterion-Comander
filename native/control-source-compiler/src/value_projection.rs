//! Exact retained structural source input/output value contracts. Shared by
//! original language compiler projection and native execution admission.
//! No application behavior, source execution, or authority is granted.
use serde_json::Value;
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
            if !shape["additional"].is_boolean()||shape.as_object().unwrap().keys().any(|k|!matches!(k.as_str(),"kind"|"fields"|"additional"|"optionalFields")){return Err("E_TYPE: explicit source record extent".into());}
            if let Some(optional)=shape.get("optionalFields"){
                let mut seen=std::collections::BTreeSet::new();
                for name in optional.as_array().ok_or("E_TYPE: record optional source fields")?{
                    let name=name.as_str().ok_or("E_TYPE: optional source field identifier")?;
                    if !fields.contains_key(name)||!seen.insert(name){return Err("E_TYPE: unknown or duplicate optional source field".into());}
                }
            }
            for (name,field) in fields{if name.is_empty(){return Err("E_TYPE: nonempty source argument identity".into());}schema(field,depth+1)?;}
        },
        "array"=>{
            if shape.as_object().unwrap().keys().any(|k|!matches!(k.as_str(),"kind"|"items"|"length")){return Err("E_TYPE: source array projection fields".into());}if let Some(n)=shape.get("length"){if n.as_u64().is_none_or(|n|n==0||n>4096){return Err("E_TYPE: exact original fixed array extent".into());}}schema(&shape["items"],depth+1)?;
        },
        "union"=>{
            let options=shape["options"].as_array().filter(|v|!v.is_empty()).ok_or("E_TYPE: source projection alternatives")?;
            if shape.as_object().unwrap().len()!=2{return Err("E_TYPE: source union projection fields".into());}for option in options{schema(option,depth+1)?;}
        },_=>return Err("E_UNSUPPORTED: source input projection kind".into()),
    }Ok(())
}
pub fn record_field_optional(shape:&Value,name:&str)->bool{
    shape["optionalFields"].as_array().is_some_and(|v|v.iter().any(|n|n.as_str()==Some(name)))
}
fn matches_shape(shape:&Value,value:&Value,depth:usize)->Result<bool,String>{
    if depth>256{return Err("E_RESOURCE: source value projection stack admission".into());}
    Ok(match shape["kind"].as_str().unwrap_or(""){
        "string"=>value.is_string(),"boolean"=>value.is_boolean(),"null"=>value.is_null(),"number"=>value.is_number(),"any"=>true,
        "integer"=>value.as_i64().is_some_and(|n|shape["minimum"].as_i64().is_none_or(|m|n>=m)&&shape["maximum"].as_i64().is_none_or(|m|n<=m)),
        "unsignedInteger"=>value.as_u64().is_some_and(|n|shape["minimum"].as_u64().is_none_or(|m|n>=m)&&shape["maximum"].as_u64().is_none_or(|m|n<=m)),
        "record"=>{let Some(args)=value.as_object()else{return Ok(false);};let fields=shape["fields"].as_object().unwrap();
            if shape["additional"]==false&&args.keys().any(|key|!fields.contains_key(key)){return Ok(false);}
            for(name,field)in fields{let Some(value)=args.get(name)else{if record_field_optional(shape,name){continue;}return Ok(false);};if !matches_shape(field,value,depth+1)?{return Ok(false);}}true},
        "array"=>{let Some(items)=value.as_array()else{return Ok(false);};if shape.get("length").is_some_and(|n|n.as_u64()!=Some(items.len()as u64)){return Ok(false);}for item in items{if !matches_shape(&shape["items"],item,depth+1)?{return Ok(false);}}true},
        "union"=>{for option in shape["options"].as_array().unwrap(){if matches_shape(option,value,depth+1)?{return Ok(true);}}false},_=>false,
    })
}
pub fn validate(projection:&Value)->Result<(),String>{
    if projection["schema"]!="asterion.control.source-input-projection/1"||projection["sourceLanguage"].as_str().is_none_or(str::is_empty)||
        projection.as_object().is_none_or(|o|o.keys().any(|k|!matches!(k.as_str(),"schema"|"sourceLanguage"|"shape"))){return Err("E_TYPE: exact retained source input projection".into());}
    schema(&projection["shape"],0)
}
pub fn matches_value_shape(shape:&Value,value:&Value)->Result<bool,String>{schema(shape,0)?;matches_shape(shape,value,0)}
pub fn matches(projection:&Value,value:&Value)->Result<bool,String>{validate(projection)?;matches_shape(&projection["shape"],value,0)}

pub fn rust(profile:&Value)->Result<Value,String>{
    let params=profile["parameters"].as_object().ok_or("E_TYPE: original Rust parameter profile")?;let mut fields=serde_json::Map::new();
    for(name,ty)in params{let shape=match ty.as_str(){
        Some("Value"|"BorrowedValue")=>serde_json::json!({"kind":"any"}),Some("ValueSlice"|"ValueVector")=>serde_json::json!({"kind":"array","items":{"kind":"any"}}),Some("Str"|"String")=>serde_json::json!({"kind":"string"}),Some("Bool")=>serde_json::json!({"kind":"boolean"}),
        Some("I64")=>serde_json::json!({"kind":"integer"}),Some("I32")=>serde_json::json!({"kind":"integer","minimum":i32::MIN,"maximum":i32::MAX}),
        Some("U64")=>serde_json::json!({"kind":"unsignedInteger"}),Some("U32")=>serde_json::json!({"kind":"unsignedInteger","maximum":u32::MAX}),
        Some("Usize")=>match profile["usizeBits"].as_u64(){Some(32)=>serde_json::json!({"kind":"unsignedInteger","maximum":u32::MAX}),Some(64)=>serde_json::json!({"kind":"unsignedInteger"}),_=>return Err("E_TYPE: original Rust usize representation".into())},
        _=>return Err("E_TYPE: original Rust value projection".into())};fields.insert(name.clone(),shape);}
    let projection=serde_json::json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"rust","shape":{"kind":"record","fields":fields,"additional":true}});validate(&projection)?;Ok(projection)
}

/// A total, conservative interface implication: every value admitted by
/// the original producer must also be admitted by the original consumer.
/// This is not a claim that same-typed roles have the same meaning.
pub fn implies(producer:&Value,consumer:&Value)->Result<bool,String>{
    schema(producer,0)?;schema(consumer,0)?;
    fn bounds(s:&Value)->Option<(i128,i128)>{match s["kind"].as_str()?{
        "integer"=>Some((s["minimum"].as_i64().unwrap_or(i64::MIN)as i128,s["maximum"].as_i64().unwrap_or(i64::MAX)as i128)),
        "unsignedInteger"=>Some((s["minimum"].as_u64().unwrap_or(0)as i128,s["maximum"].as_u64().unwrap_or(u64::MAX)as i128)),_=>None}}
    fn proof(a:&Value,b:&Value)->bool{
        if a==b||b["kind"]=="any"{return true;}
        if a["kind"]=="union"{return a["options"].as_array().unwrap().iter().all(|v|proof(v,b));}
        if b["kind"]=="union"{let options=b["options"].as_array().unwrap();if options.iter().any(|v|proof(a,v)){return true;}
            // Integer ranges can be covered jointly by disjoint/overlapping
            // alternatives without changing the value representation.
            if let Some((lo,hi))=bounds(a){let mut interval=vec![];fn gather(v:&Value,out:&mut Vec<(i128,i128)>){if let Some(r)=bounds(v){out.push(r);}else if v["kind"]=="union"{for x in v["options"].as_array().unwrap(){gather(x,out);}}}for v in options{gather(v,&mut interval);}interval.sort_unstable();let mut remaining=lo;for (l,h)in interval{if h<remaining{continue;}if l>remaining{return false;}if h>=hi{return true;}remaining=h+1;}}
            return false;}
        if let (Some((al,ah)),Some((bl,bh)))=(bounds(a),bounds(b)){return al>=bl&&ah<=bh;}
        if b["kind"]=="number"&&bounds(a).is_some(){return true;}
        if a["kind"]!=b["kind"]{return false;}
        match a["kind"].as_str(){Some("array")=>b.get("length").is_none_or(|v|a.get("length")==Some(v))&&proof(&a["items"],&b["items"]),
            Some("record")=>{let af=a["fields"].as_object().unwrap();let bf=b["fields"].as_object().unwrap();
                if b["additional"]==false&&(a["additional"]==true||af.keys().any(|k|!bf.contains_key(k))){return false;}
                for(k,t)in bf{match af.get(k){
                    Some(s)=>{if record_field_optional(a,k)&&!record_field_optional(b,k)||!proof(s,t){return false;}},
                    None=>{if !record_field_optional(b,k)||a["additional"]==true&&t["kind"]!="any"{return false;}}
                }}true},_=>false}
    }Ok(proof(producer,consumer))
}
/// Exact field projections which exist on every admitted value. A union of
/// records exposes only shared mandatory fields, preserving branch-specific
/// value domains rather than guessing a common scalar type.
pub fn guaranteed_fields(shape:&Value)->Result<std::collections::BTreeMap<String,Value>,String>{
    schema(shape,0)?;
    fn known(s:&Value)->std::collections::BTreeMap<String,Value>{
        if s["kind"]=="record"{return s["fields"].as_object().unwrap().iter().filter(|(k,_)|!record_field_optional(s,k)).map(|(k,v)|(k.clone(),v.clone())).collect();}
        if s["kind"]!="union"{return Default::default();}
        let mut rows=s["options"].as_array().unwrap().iter().map(known);let Some(first)=rows.next()else{return Default::default();};let mut common=first.into_iter().map(|(k,v)|(k,vec![v])).collect::<std::collections::BTreeMap<_,_>>();
        for row in rows{common.retain(|k,options|{if let Some(t)=row.get(k){if !options.contains(t){options.push(t.clone());}true}else{false}});}
        common.into_iter().map(|(k,mut options)|(k,if options.len()==1{options.pop().unwrap()}else{serde_json::json!({"kind":"union","options":options})})).collect()
    }Ok(known(shape))
}
