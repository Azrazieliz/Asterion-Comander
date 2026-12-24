//! Prospective source-derived JSON probes. Lexical provenance identifies
//! concrete input accesses in the original closed IR, not assumed requirements.
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
enum ElementSegment{Field(String),Each}
#[derive(Clone,Debug,PartialEq)]
enum Origin{Path(Vec<String>),Dynamic(Vec<String>,Vec<String>),Item(Vec<String>,Vec<ElementSegment>),Keys(Vec<String>),Tuple(Vec<Origin>),Literal(Value),Unknown}
#[derive(Default)]
struct Evidence{paths:BTreeMap<Vec<String>,BTreeSet<String>>,array_fields:BTreeMap<(Vec<String>,Vec<ElementSegment>),BTreeSet<String>>,dynamic_keys:BTreeMap<(Vec<String>,Vec<String>),BTreeSet<String>>,owned_call:bool,recursive:bool,active:BTreeSet<String>}
fn merge(a:Origin,b:Origin)->Origin{
 if a==b{return a;}match(a,b){
  (Origin::Tuple(a),Origin::Tuple(b))if a.len()==b.len()=>Origin::Tuple(a.into_iter().zip(b).map(|(x,y)|merge(x,y)).collect()),
  (Origin::Tuple(a),Origin::Literal(Value::Array(b)))|(Origin::Literal(Value::Array(b)),Origin::Tuple(a))if a.len()==b.len()=>Origin::Tuple(a.into_iter().zip(b).map(|(x,y)|merge(x,Origin::Literal(y))).collect()),
  (Origin::Path(p),Origin::Literal(Value::Null))|(Origin::Literal(Value::Null),Origin::Path(p))=>Origin::Path(p),
  (Origin::Dynamic(p,k),Origin::Literal(Value::Null))|(Origin::Literal(Value::Null),Origin::Dynamic(p,k))=>Origin::Dynamic(p,k),
  (Origin::Item(p,k),Origin::Literal(Value::Null))|(Origin::Literal(Value::Null),Origin::Item(p,k))=>Origin::Item(p,k),
  (Origin::Item(p,k),Origin::Literal(Value::Array(a)))|(Origin::Literal(Value::Array(a)),Origin::Item(p,k))if a.is_empty()=>Origin::Item(p,k),
  _=>Origin::Unknown
 }
}
fn ptr(s:&str)->Vec<String>{s.split('/').skip(1).map(|p|p.replace("~1","/").replace("~0","~")).collect()}
fn trace(node:&Value,env:&BTreeMap<String,Origin>,functions:&Value,e:&mut Evidence,c:&AtomicBool,depth:usize)->Result<Origin,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: source structural provenance".into())}
 if depth>256{return Err("E_RESOURCE: source structural provenance depth".into())}
 let walk=|v:&Value,e:&mut Evidence|trace(v,env,functions,e,c,depth+1);
 let unknown=Origin::Unknown;
 Ok(match node["op"].as_str(){
  Some("input")=>Origin::Path(ptr(node["path"].as_str().unwrap_or(""))),
  Some("const")=>Origin::Literal(node["value"].clone()),
  Some("var")=>env.get(node["name"].as_str().unwrap_or("")).cloned().unwrap_or(unknown),
  Some("let")=>{let mut nested=env.clone();for b in node["bindings"].as_array().into_iter().flatten(){let o=trace(&b["value"],&nested,functions,e,c,depth+1)?;if let Some(n)=b["name"].as_str(){nested.insert(n.into(),o);}}trace(&node["body"],&nested,functions,e,c,depth+1)?},
  Some("at"|"get")=>{let value=walk(&node["value"],e)?;let key=if node["op"]=="get"{Origin::Literal(json!(ptr(node["path"].as_str().unwrap_or(""))))}else{walk(&node["key"],e)?};
   if let (Origin::Literal(Value::Array(items)),Origin::Literal(k))=(&value,&key){if let Some(i)=k.as_u64().and_then(|v|usize::try_from(v).ok()){return Ok(items.get(i).cloned().map(Origin::Literal).unwrap_or(unknown));}}
   if let Origin::Tuple(items)=&value{if let Origin::Literal(k)=&key{if let Some(i)=k.as_u64().and_then(|v|usize::try_from(v).ok()){return Ok(items.get(i).cloned().unwrap_or(unknown));}}}
   if let Origin::Item(root,mut suffix)=value.clone(){
    let keys=match &key{Origin::Literal(Value::String(s))=>vec![s.clone()],Origin::Literal(Value::Array(a))=>a.iter().filter_map(|x|x.as_str().map(str::to_owned)).collect(),_=>vec![]};
    if keys.is_empty(){return Ok(unknown);}
    for k in keys{suffix.push(ElementSegment::Field(k));e.array_fields.entry((root.clone(),suffix.clone())).or_default().insert("element-field-access".into());}
    return Ok(Origin::Item(root,suffix));
   }
   if let Origin::Path(mut p)=value{if let Origin::Path(k)=key{e.dynamic_keys.entry((p.clone(),k.clone())).or_default().insert("dynamic-field-access".into());e.paths.entry(p.clone()).or_default().insert("object-access".into());return Ok(Origin::Dynamic(p,k));}let keys=match key{Origin::Literal(Value::String(s))=>vec![s],Origin::Literal(Value::Array(a))=>a.into_iter().filter_map(|x|x.as_str().map(str::to_owned)).collect(),_=>vec![]};
    for k in keys{e.paths.entry(p.clone()).or_default().insert("object-access".into());p.push(k);e.paths.entry(p.clone()).or_default().insert("field-access".into());}Origin::Path(p)
   }else{unknown}},
  Some("match")=>{let o=walk(&node["value"],e)?;if let Some(t)=node["pattern"]["$type"].as_str(){match o{Origin::Path(p)=>{e.paths.entry(p).or_default().insert(format!("type:{t}"));},Origin::Dynamic(p,k)=>{e.dynamic_keys.entry((p,k)).or_default().insert(format!("type:{t}"));},Origin::Item(p,k)=>{e.array_fields.entry((p,k)).or_default().insert(format!("type:{t}"));},_=>{}}}unknown},
  Some("compare")=>{let args=node["args"].as_array().map(|a|a.iter().map(|v|walk(v,e)).collect::<Result<Vec<_>,_>>()).transpose()?.unwrap_or_default();
   for (i,arg) in args.iter().enumerate(){for (j,other) in args.iter().enumerate(){if i!=j{if let Origin::Literal(v)=other{match arg{Origin::Path(p)=>{e.paths.entry(p.clone()).or_default().insert(format!("literal:{v}"));},Origin::Dynamic(p,k)=>{e.dynamic_keys.entry((p.clone(),k.clone())).or_default().insert(format!("literal:{v}"));},Origin::Item(p,k)=>{e.array_fields.entry((p.clone(),k.clone())).or_default().insert(format!("literal:{v}"));},_=>{}}}}}}
   if node["operator"]=="in"&&args.len()==2{if let (Origin::Literal(Value::String(key)),Origin::Keys(p))=(&args[0],&args[1]){
    let mut field=p.clone();field.push(key.clone());e.paths.entry(field).or_default().insert("membership-presence".into());
   }else if let (Origin::Path(k),Origin::Keys(p))=(&args[0],&args[1]){e.dynamic_keys.entry((p.clone(),k.clone())).or_default().insert("dynamic-membership-presence".into());}}unknown},
  Some("array")=>{let values=node["items"].as_array().into_iter().flatten().map(|item|walk(item,e)).collect::<Result<Vec<_>,_>>()?;if values.iter().all(|v|matches!(v,Origin::Literal(_))){Origin::Literal(json!(values.into_iter().filter_map(|v|if let Origin::Literal(x)=v{Some(x)}else{None}).collect::<Vec<_>>()))}else{Origin::Tuple(values)}},
  Some("if")=>{walk(&node["condition"],e)?;let a=walk(&node["then"],e)?;let b=walk(&node["else"],e)?;merge(a,b)},
  Some("keys"|"entries")=>{if let Origin::Path(p)=walk(&node["value"],e)?{e.paths.entry(p.clone()).or_default().insert("object-iteration".into());if node["op"]=="keys"{Origin::Keys(p)}else{unknown}}else{unknown}},
  Some("fold"|"map"|"filter")=>{
   let sequence=walk(&node["value"],e)?;if let Some(initial)=node.get("initial"){walk(initial,e)?;}
   let item=match sequence{Origin::Path(p)=>{e.paths.entry(p.clone()).or_default().insert("array-iteration".into());Origin::Item(p,vec![])},Origin::Item(p,mut suffix)=>{e.array_fields.entry((p.clone(),suffix.clone())).or_default().insert("array-iteration".into());suffix.push(ElementSegment::Each);Origin::Item(p,suffix)},_=>unknown.clone()};
   let mut nested=env.clone();if let Some(name)=node["itemName"].as_str(){nested.insert(name.into(),item);}
   if let Some(name)=node["indexName"].as_str(){nested.insert(name.into(),Origin::Unknown);}if let Some(name)=node["accumulatorName"].as_str(){nested.insert(name.into(),Origin::Unknown);}
   trace(&node["body"],&nested,functions,e,c,depth+1)?;unknown
  },
  Some("call")=>{e.owned_call=true;let name=node["name"].as_str().unwrap_or("");let args=node["args"].as_array().into_iter().flatten().map(|a|walk(a,e)).collect::<Result<Vec<_>,_>>()?;
   if e.active.contains(name){e.recursive=true;unknown}else if let Some(f)=functions.get(name){e.active.insert(name.into());let nested=f["parameters"].as_array().into_iter().flatten().filter_map(Value::as_str).zip(args).map(|(n,o)|(n.to_owned(),o)).collect();let result=trace(&f["body"],&nested,functions,e,c,depth+1)?;e.active.remove(name);result}else{unknown}
  },
  _=>{if let Some(fields)=node.as_object(){for v in fields.values(){if v["op"].is_string(){walk(v,e)?;}else if let Some(a)=v.as_array(){for x in a{if x["op"].is_string(){walk(x,e)?;}}}}}unknown}
 })
}
fn assign(root:&mut Value,path:&[String],value:Value){if path.is_empty(){*root=value;return;}if !root.is_object(){*root=json!({});}assign(&mut root.as_object_mut().unwrap().entry(path[0].clone()).or_insert(Value::Null),&path[1..],value);}
fn remove(root:&mut Value,path:&[String]){if let Some((last,parent))=path.split_last(){let mut n=root;for k in parent{let Some(v)=n.get_mut(k)else{return;};n=v;}if let Some(o)=n.as_object_mut(){o.remove(last);}}}
fn assign_element(root:&mut Value,path:&[ElementSegment],value:Value){
 if path.is_empty(){*root=value;return;}match &path[0]{
  ElementSegment::Field(key)=>{if !root.is_object(){*root=json!({});}assign_element(root.as_object_mut().unwrap().entry(key.clone()).or_insert(Value::Null),&path[1..],value);},
  ElementSegment::Each=>{if !root.is_array(){*root=json!([]);}let a=root.as_array_mut().unwrap();if a.is_empty(){a.push(Value::Null);}assign_element(&mut a[0],&path[1..],value);}
 }
}
fn element_path(path:&[ElementSegment])->Value{json!(path.iter().map(|p|match p{ElementSegment::Field(k)=>json!({"field":k}),ElementSegment::Each=>json!({"each":true})}).collect::<Vec<_>>())}
fn element_seed(tags:&BTreeSet<String>,identity:&str)->Value{
 if tags.contains("type:string"){json!(identity)}else if tags.contains("type:array"){json!([])}else if tags.contains("type:object"){json!({})}else if tags.contains("type:boolean"){json!(true)}else{Value::Null}
}
fn domain(tags:&BTreeSet<String>)->Vec<Value>{
 let mut a=vec![Value::Null,json!(false),json!(true),json!(0),json!(""),json!("value"),json!("αβ"),json!({}),json!({"probeValue":true}),json!([]),json!([true])];
 for t in tags{if let Some(s)=t.strip_prefix("literal:"){if let Ok(v)=serde_json::from_str::<Value>(s){if let Some(items)=v.as_array(){a.extend(items.iter().cloned());}else{a.push(v);}}}}
 let mut seen=BTreeSet::new();a.retain(|v|seen.insert(v.to_string()));a
}
pub(super) fn construct(program:&Value,projection:&Value,default:&Value,memory:u64,c:&AtomicBool)->Result<(Vec<Value>,Value),String>{
 let mut e=Evidence::default();trace(&program["body"],&BTreeMap::new(),&program["functions"],&mut e,c,0)?;
 let leaves=e.paths.iter().filter(|(p,_)|p.len()>1&&!e.paths.keys().any(|q|q.len()>p.len()&&q.starts_with(p))).map(|(p,t)|(p.clone(),domain(t))).collect::<Vec<_>>();
 let mut base=default.clone();for (p,_) in &leaves{assign(&mut base,p,json!({}));}
 let mut out=vec![];let mut seen=BTreeSet::new();let mut held=0u64;let mut limited=false;
 let mut add=|value:Value|->Result<(),String>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: source structural witnesses".into());}if !super::source_projection::matches(projection,&value)?{return Ok(());}let key=value.to_string();if seen.contains(&key){return Ok(());}let cost=super::resident_bytes(&value)?.saturating_mul(4).saturating_add(key.len()as u64);if held.saturating_add(cost)>memory/4{limited=true;return Ok(());}held+=cost;seen.insert(key);out.push(value);Ok(())};
 add(base.clone())?;
 for (p,values)in &leaves{let mut omitted=base.clone();remove(&mut omitted,p);add(omitted)?;for v in values{let mut row=base.clone();assign(&mut row,p,v.clone());add(row)?;}}
 for (i,(p,values))in leaves.iter().enumerate(){for (q,other)in leaves.iter().skip(i+1){for v in values{for w in other{let mut row=base.clone();assign(&mut row,p,v.clone());assign(&mut row,q,w.clone());add(row)?;}}}}
 // Preserve exact iterator element access provenance rather than
 // mistaking a source array's runtime element field for a top-level key.
 // Generate two distinct synthetic identities across all typed string
 // fields as independent relation probes. No graph/domain vocabulary.
 let mut collections=BTreeMap::<Vec<String>,Vec<(Vec<ElementSegment>,BTreeSet<String>)>>::new();
 for ((root,path),tags)in &e.array_fields{if !path.is_empty()&&!e.array_fields.keys().any(|(r,p)|r==root&&p.len()>path.len()&&p.starts_with(path)){collections.entry(root.clone()).or_default().push((path.clone(),tags.clone()));}}
 let make=|fields:&[(Vec<ElementSegment>,BTreeSet<String>)],identity:&str|{let mut result=Value::Null;for (path,tags)in fields{if let Some(i)=path.iter().position(|p|matches!(p,ElementSegment::Each)){assign_element(&mut result,&path[..i],json!([]));}else{assign_element(&mut result,path,element_seed(tags,identity));}}result};
 let mut across=base.clone();for (root,fields)in &collections{assign(&mut across,root,json!([make(fields,"sourceA"),make(fields,"sourceB")]));}
 add(across.clone())?;
 for (root,fields)in &collections{
  let first=make(fields,"sourceA");let second=make(fields,"sourceB");
  for items in [json!([]),json!([first.clone()]),json!([first.clone(),first.clone()]),json!([second.clone(),first.clone()])]{let mut row=across.clone();assign(&mut row,root,items);add(row)?;}
  for (path,tags)in fields{for value in domain(tags).into_iter().chain([json!("sourceA"),json!("sourceB")]){
   let mut item=first.clone();assign_element(&mut item,path,value);
   for items in [json!([item.clone()]),json!([item.clone(),second.clone()])]{let mut row=across.clone();assign(&mut row,root,items);add(row)?;}
  }}
  // A single populated companion collection against other two-record
  // collections exposes cross-array shared identity and absent cases.
  for (path,_)in fields.iter().filter(|(_,t)|t.contains("type:string")){let mut item=first.clone();assign_element(&mut item,path,json!("sourceB"));let mut row=across.clone();assign(&mut row,root,json!([item]));add(row)?;}
 }
 // Source-derived dynamic field relation: the key is another exact input
 // path, not a hardcoded field name. Construct matching and missing cases
 // jointly. Synthetic keys are explicitly test data, not intended schema.
 for ((container,selector),tags)in &e.dynamic_keys{
  if container.is_empty()||selector.is_empty()||container.starts_with(selector)||selector.starts_with(container){continue;}
  for key in ["","value","αβ","$probe"]{
   let mut missing=base.clone();assign(&mut missing,selector,json!(key));assign(&mut missing,container,json!({}));add(missing)?;
   let mut decoy=base.clone();assign(&mut decoy,selector,json!(key));let other=if key=="other"{"different"}else{"other"};let mut map=serde_json::Map::new();map.insert(other.into(),json!("value"));assign(&mut decoy,container,Value::Object(map));add(decoy)?;
   for value in domain(tags){let mut row=base.clone();assign(&mut row,selector,json!(key));let mut map=serde_json::Map::new();map.insert(key.into(),value);assign(&mut row,container,Value::Object(map));add(row)?;}
  }
  // An admitted numeric selector may index an array rather than a map.
  // Nominal source validation decides admissibility; out-of-range and
  // present-null are deliberately separate cases.
  for index in 0..3usize{
   let mut missing=base.clone();assign(&mut missing,selector,json!(index));assign(&mut missing,container,json!(vec![Value::Null;index]));add(missing)?;
   for value in domain(tags){let mut row=base.clone();assign(&mut row,selector,json!(index));let mut values=vec![Value::Null;index];values.push(value);assign(&mut row,container,json!(values));add(row)?;}
  }
 }
 // Calls may cross owned lexical functions, including self-recursion. Only
 // the existence of calls is established here; wrapping is a prospective
 // structural variation, not proof of recursion or a required field.
 drop(add);
 if e.recursive{
  let original=out.clone();for p in e.paths.keys().filter(|p|p.len()==1){for item in &original{if c.load(Ordering::Acquire){return Err("E_CANCELLED: recursive structural witnesses".into());}if let Some(v)=item.pointer(&format!("/{}",p[0].replace('~',"~0").replace('/',"~1"))){for wrapped in [json!([v]),json!({"probeChild":v})]{let mut row=default.clone();assign(&mut row,p,wrapped);if !super::source_projection::matches(projection,&row)?{continue;}let key=row.to_string();if seen.contains(&key){continue;}let cost=super::resident_bytes(&row)?.saturating_mul(4).saturating_add(key.len()as u64);if held.saturating_add(cost)>memory/4{limited=true;continue;}held+=cost;seen.insert(key);out.push(row);}}}}
 }
 let evidence=json!({"sourceObservedAccesses":e.paths.iter().map(|(p,t)|json!({"path":p,"observations":t})).collect::<Vec<_>>(),"sourceObservedArrayElementAccesses":e.array_fields.iter().map(|((v,p),t)|json!({"arrayPath":v,"elementPath":element_path(p),"observations":t})).collect::<Vec<_>>(),"sourceObservedDynamicAccesses":e.dynamic_keys.iter().map(|((v,k),t)|json!({"containerPath":v,"keyInputPath":k,"observations":t})).collect::<Vec<_>>(),"ownedCallObserved":e.owned_call,"recursiveCallObserved":e.recursive,"generatedWitnessCount":out.len(),"memoryLimited":limited,"sourceStructureDoesNotEstablishIntendedRequirements":true,"syntheticContainerFieldsAreNotSourceRequirements":true});
 Ok((out,evidence))
}
