//! Source-bound effect and asynchronous lifecycle architecture for invented
//! applications. Exact independently reviewed OpenAPI bytes establish a
//! read-only operation and typed dataflow; independent original workflows
//! qualify the frozen plan without fetching any external URL. Runtime
//! network execution remains an explicit application-user action.
use super::{digest,nonempty,program,source_projection,transfer_learning::Budget};
#[path="source_service_graph.rs"] mod service_graph;
#[path="source_external_intent_contract.rs"] mod external_intent_contract;
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::AtomicBool};
fn ptr(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn fields(shape:&Value,path:&str,out:&mut BTreeMap<String,Value>){if path!=""{out.insert(path.into(),shape.clone());}if let Some(m)=shape["fields"].as_object(){for(k,v)in m{fields(v,&format!("{path}/{}",ptr(k)),out);}}}
// A response path is a producer only when every admitted branch contains
// it. Preserve branch-dependent domains as a union; do not identify an
// optional observation as a guaranteed input to the next service.
fn guaranteed_field_paths(shape:&Value,path:&str,out:&mut BTreeMap<String,Value>){
 if !path.is_empty(){out.insert(path.into(),shape.clone());}
 if let Ok(fields)=control_source_compiler::value_projection::guaranteed_fields(shape){
  for(k,v)in fields{guaranteed_field_paths(&v,&format!("{path}/{}",ptr(&k)),out);}
 }
}
pub(super) fn origin(url:&str)->Option<&str>{let rest=url.strip_prefix("https://")?;let authority=rest.split('/').next()?;if authority.is_empty()||authority.contains('@')||authority.contains('?')||authority.contains('#')||authority.contains('%')||!authority.chars().all(|c|c.is_ascii_alphanumeric()||".-:".contains(c)){return None;}if let Some((_,port))=authority.rsplit_once(':'){if port!="443"{return None;}}if url.contains('?')||url.contains('#')||url.contains("..")||url.contains('{'){return None;}Some(authority)}
fn shape_union(mut options:Vec<Value>)->Option<Value>{options.sort_by_key(Value::to_string);options.dedup();match options.len(){0=>None,1=>options.pop(),_=>Some(json!({"kind":"union","options":options}))}}
fn shape_disjoint(a:&Value,b:&Value,depth:usize,remaining:&mut u64)->bool{
 if depth>256||*remaining==0{return false;}*remaining-=1;if a["kind"]=="union"{return a["options"].as_array().is_some_and(|v|v.iter().all(|x|shape_disjoint(x,b,depth+1,remaining)));}if b["kind"]=="union"{return b["options"].as_array().is_some_and(|v|v.iter().all(|x|shape_disjoint(a,x,depth+1,remaining)));}
 let(Some(ak),Some(bk))=(a["kind"].as_str(),b["kind"].as_str())else{return false;};if ak=="any"||bk=="any"{return false;}
 let numeric=|s:&str|matches!(s,"integer"|"unsignedInteger"|"number");
 if numeric(ak)&&numeric(bk){let bounds=|s:&Value|match s["kind"].as_str()?{"integer"=>Some((s["minimum"].as_i64().unwrap_or(i64::MIN)as i128,s["maximum"].as_i64().unwrap_or(i64::MAX)as i128)),"unsignedInteger"=>Some((s["minimum"].as_u64().unwrap_or(0)as i128,s["maximum"].as_u64().unwrap_or(u64::MAX)as i128)),_=>None};return bounds(a).zip(bounds(b)).is_some_and(|((x,y),(z,w))|y<z||w<x);}
 if ak!=bk{return true;}
 match ak{
  "record"=>{let(Some(af),Some(bf))=(a["fields"].as_object(),b["fields"].as_object())else{return false;};af.iter().any(|(k,x)|!source_projection::record_field_optional(a,k)&&((b["additional"]==false&&!bf.contains_key(k))||bf.get(k).is_some_and(|y|!source_projection::record_field_optional(b,k)&&shape_disjoint(x,y,depth+1,remaining))))||bf.keys().any(|k|!source_projection::record_field_optional(b,k)&&a["additional"]==false&&!af.contains_key(k))},
  "array"=>match(a["length"].as_u64(),b["length"].as_u64()){(Some(x),Some(y))=>x!=y||x>0&&shape_disjoint(&a["items"],&b["items"],depth+1,remaining),_=>false},
  _=>false
 }
}
/// Intersect exact representable source domains; no allOf member or
/// optional property can silently disappear into an invented contract.
fn shape_intersection(a:&Value,b:&Value,depth:usize,remaining:&mut u64)->Option<Value>{
 if depth>256||*remaining==0{return None;}*remaining-=1;
 let implication=control_source_compiler::value_projection::implies;
 if implication(a,b).ok()?{return Some(a.clone());}if implication(b,a).ok()?{return Some(b.clone());}
 if a["kind"]=="union"||b["kind"]=="union"{let left=if a["kind"]=="union"{a["options"].as_array()?.clone()}else{vec![a.clone()]};let right=if b["kind"]=="union"{b["options"].as_array()?.clone()}else{vec![b.clone()]};let mut options=vec![];for l in &left{for r in &right{if shape_disjoint(l,r,depth+1,remaining){continue;}options.push(shape_intersection(l,r,depth+1,remaining)?);}}return shape_union(options);}
 if a["kind"]=="integer"&&b["kind"]=="integer"{let lo=a["minimum"].as_i64().unwrap_or(i64::MIN).max(b["minimum"].as_i64().unwrap_or(i64::MIN));let hi=a["maximum"].as_i64().unwrap_or(i64::MAX).min(b["maximum"].as_i64().unwrap_or(i64::MAX));return (lo<=hi).then(||json!({"kind":"integer","minimum":lo,"maximum":hi}));}
 if a["kind"]=="record"&&b["kind"]=="record"{let af=a["fields"].as_object()?;let bf=b["fields"].as_object()?;let additional=a["additional"]==true&&b["additional"]==true;let mut fields=BTreeMap::new();let mut optional=Vec::new();let keys=af.keys().chain(bf.keys()).cloned().collect::<BTreeSet<_>>();
  for key in keys{let ar=af.get(&key);let br=bf.get(&key);let required=ar.is_some()&&!source_projection::record_field_optional(a,&key)||br.is_some()&&!source_projection::record_field_optional(b,&key);
   if ar.is_none()&&a["additional"]==false||br.is_none()&&b["additional"]==false{if required{return None;}continue;}
   let shape=match(ar,br){(Some(x),Some(y))=>{if shape_disjoint(x,y,depth+1,remaining){if required||additional{return None;}continue;}shape_intersection(x,y,depth+1,remaining)?},(Some(x),None)|(None,Some(x))=>x.clone(),_=>return None};
   if !required{optional.push(key.clone());}fields.insert(key,shape);
  }let mut result=json!({"kind":"record","fields":fields,"additional":additional});if !optional.is_empty(){result["optionalFields"]=json!(optional);}return Some(result);
 }
 if a["kind"]=="array"&&b["kind"]=="array"{let length=match(a["length"].as_u64(),b["length"].as_u64()){(Some(x),Some(y))if x!=y=>return None,(Some(n),_)|(_,Some(n))=>Some(n),_=>None};let items=shape_intersection(&a["items"],&b["items"],depth+1,remaining)?;let mut out=json!({"kind":"array","items":items});if let Some(n)=length{out["length"]=json!(n);}return Some(out);}
 None
}
pub(super) fn schema(raw:&Value,root:&Value,depth:usize)->Option<Value>{
 // Local reviewed references are resolved under the same structural
 // source contract. Cyclic or unrepresentable effects remain unresolved;
 // the native parser never accesses a remote reference or grants authority.
 fn resolve(raw:&Value,root:&Value,depth:usize,active:&mut BTreeSet<String>,remaining:&mut u64)->Option<Value>{
  if depth>256||*remaining==0{return None;}*remaining-=1;
  let fields=raw.as_object()?;
  let annotation=|k:&str|matches!(k,"title"|"description"|"summary"|"example"|"examples"|"default"|"deprecated"|"externalDocs"|"xml"|"format");
  // Unknown schema assertions are not dropped into a broader source
  // contract. The original interface remains unresolved for them.
  if fields.keys().any(|k|!annotation(k)&&!matches!(k.as_str(),"$ref"|"type"|"oneOf"|"anyOf"|"allOf"|"nullable"|"properties"|"required"|"additionalProperties"|"items"|"minimum"|"maximum"|"exclusiveMinimum"|"exclusiveMaximum"|"multipleOf"|"enum"|"const"|"minItems"|"maxItems"|"uniqueItems"|"minLength"|"maxLength"|"pattern"|"minProperties"|"maxProperties"|"patternProperties"|"dependentRequired")){return None;}
  if let Some(r)=raw["$ref"].as_str(){if fields.keys().any(|k|k!="$ref"&&!annotation(k)){return None;}let p=r.strip_prefix('#')?;if !p.starts_with("/components/schemas/")||!active.insert(p.into()){return None;}let resolved=resolve(root.pointer(p)?,root,depth+1,active,remaining);active.remove(p);return resolved;}
  let mut composition=None;
  for key in ["oneOf","anyOf","allOf"]{if let Some(rows)=raw.get(key){if composition.is_some(){return None;}let rows=rows.as_array().filter(|v|!v.is_empty())?;let mut values=rows.iter().map(|r|resolve(r,root,depth+1,active,remaining)).collect::<Option<Vec<_>>>()?;
   if key=="allOf"{let mut candidate=values.remove(0);for value in values{candidate=shape_intersection(&candidate,&value,depth+1,remaining)?;}composition=Some(candidate);}
   else{if key=="oneOf"&&(0..values.len()).any(|i|values.iter().skip(i+1).any(|b|!shape_disjoint(&values[i],b,0,remaining))){return None;}composition=Some(shape_union(values)?);}
  }}
  if raw.get("type").is_none()&&fields.keys().any(|k|!annotation(k)&&!matches!(k.as_str(),"oneOf"|"anyOf"|"allOf")){return None;}
  let body=if let Some(kind)=raw["type"].as_str(){let accepted=|k:&str|annotation(k)||matches!(k,"type"|"oneOf"|"anyOf"|"allOf"|"nullable")||match kind{"string"=>matches!(k,"enum"|"const"|"pattern"|"minLength"|"maxLength"),"boolean"=>matches!(k,"enum"|"const"),"null"=>false,"integer"|"number"=>matches!(k,"minimum"|"maximum"|"exclusiveMinimum"|"exclusiveMaximum"|"multipleOf"|"enum"|"const"),"array"=>matches!(k,"items"|"minItems"|"maxItems"|"uniqueItems"|"enum"|"const"),"object"=>matches!(k,"properties"|"required"|"additionalProperties"|"minProperties"|"maxProperties"|"patternProperties"|"dependentRequired"|"enum"|"const"),_=>false};
   if fields.keys().any(|k|!accepted(k)){return None;}Some(match kind{
   "string"=>{if raw.get("enum").is_some()||raw.get("const").is_some()||raw.get("pattern").is_some()||raw.get("minLength").is_some()||raw.get("maxLength").is_some(){return None;}json!({"kind":"string"})},
   "boolean"=>{if raw.get("enum").is_some()||raw.get("const").is_some(){return None;}json!({"kind":"boolean"})},
   "null"=>json!({"kind":"null"}),
   "integer"=>{let(lo,hi)=if raw["format"]=="int32"{(i32::MIN as i64,i32::MAX as i64)}else{(i64::MIN,i64::MAX)};let mut lo=match raw.get("minimum"){Some(v)=>v.as_i64()?.max(lo),None=>lo};let mut hi=match raw.get("maximum"){Some(v)=>v.as_i64()?.min(hi),None=>hi};
    if raw["exclusiveMinimum"]==true{lo=lo.max(raw.get("minimum")?.as_i64()?.checked_add(1)?);}else if let Some(n)=raw["exclusiveMinimum"].as_i64(){lo=lo.max(n.checked_add(1)?);}else if raw.get("exclusiveMinimum").is_some()&&raw["exclusiveMinimum"]!=false{return None;}
    if raw["exclusiveMaximum"]==true{hi=hi.min(raw.get("maximum")?.as_i64()?.checked_sub(1)?);}else if let Some(n)=raw["exclusiveMaximum"].as_i64(){hi=hi.min(n.checked_sub(1)?);}else if raw.get("exclusiveMaximum").is_some()&&raw["exclusiveMaximum"]!=false{return None;}
    if lo>hi||raw.get("multipleOf").is_some(){return None;}if let Some(values)=raw.get("enum"){let options=values.as_array()?.iter().map(|v|{let n=v.as_i64()?;(n>=lo&&n<=hi).then(||json!({"kind":"integer","minimum":n,"maximum":n}))}).collect::<Option<Vec<_>>>()?;shape_union(options)?}else if let Some(value)=raw.get("const"){let n=value.as_i64()?;if n<lo||n>hi{return None;}json!({"kind":"integer","minimum":n,"maximum":n})}else{let mut shape=json!({"kind":"integer"});if lo!=i64::MIN{shape["minimum"]=json!(lo);}if hi!=i64::MAX{shape["maximum"]=json!(hi);}shape}},
   "number"=>{if ["minimum","maximum","exclusiveMinimum","exclusiveMaximum","multipleOf","enum","const"].iter().any(|k|raw.get(*k).is_some()){return None;}json!({"kind":"number"})},
   "array"=>{let items=resolve(raw.get("items")?,root,depth+1,active,remaining)?;let mut out=json!({"kind":"array","items":items});if raw.get("minItems").is_some()||raw.get("maxItems").is_some(){let min=raw["minItems"].as_u64().unwrap_or(0);let max=raw["maxItems"].as_u64();if let Some(n)=max.filter(|n|*n==min&&*n>0){out["length"]=json!(n);}else{return None;}}if raw["uniqueItems"]==true||raw.get("enum").is_some()||raw.get("const").is_some(){return None;}out},
   "object"=>{let props=raw["properties"].as_object();let required=raw["required"].as_array().map(Vec::as_slice).unwrap_or(&[]);let required=required.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>();if raw.get("required").is_some()&&required.len()!=raw["required"].as_array()?.len(){return None;}if required.iter().any(|k|props.is_none_or(|p|!p.contains_key(*k))){return None;}
    let additional=match raw.get("additionalProperties"){None=>true,Some(Value::Bool(v))=>*v,_=>return None};if ["minProperties","maxProperties","patternProperties","dependentRequired","enum","const"].iter().any(|k|raw.get(*k).is_some()){return None;}
    let mut fields=BTreeMap::new();let mut optional=Vec::new();for(k,v)in props.into_iter().flatten(){fields.insert(k.clone(),resolve(v,root,depth+1,active,remaining)?);if !required.contains(k.as_str()){optional.push(k.clone());}}
    let mut out=json!({"kind":"record","fields":fields,"additional":additional});if !optional.is_empty(){out["optionalFields"]=json!(optional);}out
   },_=>return None
  })}else if let Some(types)=raw["type"].as_array(){let mut alternatives=vec![];for kind in types{let mut nested=raw.clone();let object=nested.as_object_mut()?;object.remove("oneOf");object.remove("anyOf");object.remove("allOf");object.insert("type".into(),kind.clone());alternatives.push(resolve(&nested,root,depth+1,active,remaining)?);}Some(shape_union(alternatives)?)}else{None};
  let body=match(body,composition){(Some(a),Some(b))=>shape_intersection(&a,&b,depth+1,remaining)?,(Some(a),None)|(None,Some(a))=>a,(None,None)=>return None};
  if raw["nullable"]==true{shape_union(vec![json!({"kind":"null"}),body])}else{Some(body)}
 }
 let mut active=BTreeSet::new();let mut remaining=(root.to_string().len()as u64).saturating_mul(2).max(64);let value=resolve(raw,root,depth,&mut active,&mut remaining)?;
 source_projection::matches_value_shape(&value,&Value::Null).is_ok().then_some(value)
}
/// Total projection compatibility: extra source fields can be deliberately
/// omitted, but an absent/optional required input or fixed array mismatch
/// cannot be manufactured by the executor.
pub(super) fn compatible(response:&Value,target:&Value)->bool{
 if control_source_compiler::value_projection::implies(response,target).unwrap_or(false){return true;}
 if response["kind"]=="union"{return response["options"].as_array().is_some_and(|v|v.iter().all(|s|compatible(s,target)));}
 if target["kind"]=="union"{return target["options"].as_array().is_some_and(|v|v.iter().any(|s|compatible(response,s)));}
 if response["kind"]!=target["kind"]{return false;}
 match response["kind"].as_str().unwrap_or(""){
  "record"=>{let(Some(r),Some(t))=(response["fields"].as_object(),target["fields"].as_object())else{return false;};t.iter().all(|(k,v)|match r.get(k){Some(x)=>(source_projection::record_field_optional(target,k)||!source_projection::record_field_optional(response,k))&&compatible(x,v),None=>source_projection::record_field_optional(target,k)&&(response["additional"]==false||v["kind"]=="any")})},
  "array"=>target.get("length").is_none_or(|n|response.get("length")==Some(n))&&compatible(&response["items"],&target["items"]),
  _=>false
 }
}
pub(super) fn project(value:&Value,shape:&Value)->Option<Value>{let result=match shape["kind"].as_str()?{
 "record"=>{let mut map=serde_json::Map::new();for(k,v)in shape["fields"].as_object()?{if let Some(source)=value.get(k){map.insert(k.clone(),project(source,v)?);}else if !source_projection::record_field_optional(shape,k){return None;}}Value::Object(map)},
 "array"=>json!(value.as_array()?.iter().map(|x|project(x,&shape["items"])).collect::<Option<Vec<_>>>()?),
 "union"=>{let mut rows=shape["options"].as_array()?.iter().filter_map(|s|project(value,s)).collect::<Vec<_>>();rows.sort_by_key(Value::to_string);rows.dedup();if rows.len()!=1{return None;}rows.pop()?},
 _=>value.clone()};source_projection::matches_value_shape(shape,&result).ok()?.then_some(result)}
pub(super) fn set(input:&mut Value,path:&str,value:Value)->Option<()>{let parts=path.strip_prefix('/')?.split('/').map(|x|x.replace("~1","/").replace("~0","~")).collect::<Vec<_>>();let (last,parents)=parts.split_last()?;let mut current=input;for k in parents{current=current.as_object_mut()?.entry(k.clone()).or_insert_with(||json!({}));}if current.as_object_mut()?.insert(last.clone(),value).is_some(){return None;}Some(())}
pub(super) fn exact_document(doc:&Value)->Result<(String,String,String),String>{let root=nonempty(doc,"sourceRoot")?;let text=nonempty(doc,"text")?;let hash=asterion_store::persistence::hash(text.as_bytes());if doc["sha256"]!=hash{return Err("E_INTEGRITY: original reviewed effect document changed".into());}Ok((root,text,hash))}
fn candidate_contracts(api:&Value,input:&Value,state:Option<&str>,objective:&str)->Result<Vec<(usize,Value)>,String>{let servers=api["servers"].as_array().filter(|a|a.len()==1).ok_or("E_SCOPE: exactly one reviewed original service base URL required")?;let url=servers[0]["url"].as_str().ok_or("E_SCOPE: original service base URL")?;let host=origin(url).ok_or("E_SCOPE: exact HTTPS service origin required")?;if servers[0].get("variables").is_some(){return Err("E_SCOPE: unresolved original server variables".into());}
 let mut inputs=BTreeMap::new();fields(input,"",&mut inputs);if let Some(name)=state{let p=format!("/{}",ptr(name));inputs.retain(|k,_|k!=&p&&!k.starts_with(&format!("{p}/")));}
 let objective_terms=super::repository_autodiscovery::words(objective.split('{').next().unwrap_or(objective));let mut out=vec![];
 for(path,method)in api["paths"].as_object().ok_or("E_SOURCE: original OpenAPI paths")?{if !path.starts_with('/')||path.contains("..")||path.contains('?')||path.contains('#'){continue;}let op=&method["get"];if !op.is_object()||op.get("servers").is_some()||op.get("requestBody").is_some(){continue;}if op["security"].as_array().is_some_and(|a|!a.is_empty())||op.get("security").is_none()&&api["security"].as_array().is_some_and(|a|!a.is_empty()){continue;}
 let response=&op["responses"]["200"]["content"]["application/json"]["schema"];let Some(response_shape)=schema(response,api,0)else{continue;};let mut response_paths=BTreeMap::new();response_paths.insert("".into(),response_shape.clone());guaranteed_field_paths(&response_shape,"",&mut response_paths);
 let words=super::repository_autodiscovery::words(&format!("{} {} {}",path,op["operationId"].as_str().unwrap_or(""),op["summary"].as_str().unwrap_or("")));
 for(target,target_shape)in &inputs{for(response_path,shape)in &response_paths{if !compatible(shape,target_shape){continue;}let target_words=super::repository_autodiscovery::words(target);let path_words=super::repository_autodiscovery::words(response_path);let semantic=target_words.intersection(&words).count()+target_words.intersection(&path_words).count();if semantic==0{continue;}let mut params=vec![];let mut param_names=BTreeSet::new();let mut ok=true;
 for p in method["parameters"].as_array().into_iter().flatten().chain(op["parameters"].as_array().into_iter().flatten()){let Some(name)=p["name"].as_str()else{ok=false;break;};let Some(location)=p["in"].as_str()else{ok=false;break;};if !matches!(location,"path"|"query")||!param_names.insert((location,name))||p.get("$ref").is_some(){ok=false;break;}
 let Some(s)=schema(&p["schema"],api,0)else{ok=false;break;};if !matches!(s["kind"].as_str(),Some("string"|"integer"|"boolean")){ok=false;break;}
 let names=super::repository_autodiscovery::words(name);let possible=inputs.iter().filter(|(k,v)|!k.starts_with(&format!("{target}/"))&&*k!=target&&compatible(v,&s)&&super::repository_autodiscovery::words(k.rsplit('/').next().unwrap_or(""))==names).collect::<Vec<_>>();
 if possible.len()!=1{if p["required"]==true||location=="path"{ok=false;break;}continue;}params.push(json!({"name":name,"location":location,"originalInputField":possible[0].0,"required":p["required"]==true||location=="path","schema":s}));}
 if !ok{continue;}let mut probe=path.clone();for r in &params{if r["location"]=="path"{probe=probe.replace(&format!("{{{}}}",r["name"].as_str().unwrap()),"bound");}}if probe.contains('{')||probe.contains('}'){continue;}
 let rank=semantic*100+objective_terms.intersection(&words).count();out.push((rank,json!({"method":"GET","originalServiceBaseUrl":url,"approvedOrigin":host,"originalPathTemplate":path,"operationId":op["operationId"],"requestParameterBindings":params,"responseSchema":response_shape,"responseValuePath":response_path,"targetOriginalInputField":target,"targetInputProjection":target_shape,"readOnlyContractMethod":true,"networkAuthorityAcquired":false})));}}
 }Ok(out)}
fn percent(raw:&str)->String{let mut encoded=String::new();for b in raw.bytes(){if b.is_ascii_alphanumeric()||b"-._~".contains(&b){encoded.push(b as char);}else{encoded.push_str(&format!("%{b:02X}"));}}encoded}
pub(super) fn bound_request(network:&Value,input:&Value)->Result<Value,String>{let mut path=nonempty(network,"originalPathTemplate")?;let mut query=vec![];for row in network["requestParameterBindings"].as_array().ok_or("E_SCOPE: original typed request bindings")?{let value=input.pointer(row["originalInputField"].as_str().ok_or("E_SCOPE: original request input field")?).ok_or("E_SCOPE: original source request parameter missing")?;if !source_projection::matches_value_shape(&row["schema"],value)?{return Err("E_TYPE: original request parameter violates declared type".into());}let text=if let Some(s)=value.as_str(){s.to_owned()}else if value.is_boolean()||value.is_number(){value.to_string()}else{return Err("E_TYPE: original scalar request parameter required".into());};let name=nonempty(row,"name")?;if row["location"]=="path"{path=path.replace(&format!("{{{name}}}"),&percent(&text));}else{query.push(format!("{}={}",percent(&name),percent(&text)));}}
 if path.contains("..")||path.contains('{')||path.contains('}'){return Err("E_SCOPE: original request path binding unresolved".into());}let base=nonempty(network,"originalServiceBaseUrl")?;let url=format!("{}{}{}",base.trim_end_matches('/'),path,if query.is_empty(){String::new()}else{format!("?{}",query.join("&"))});Ok(json!({"method":"GET","url":url}))}
fn reducer(retry:bool,cancel:bool)->Value{let mut edges=vec![("idle","enqueue","pending"),("pending","start","running"),("running","response","ready"),("ready","commit","completed"),("running","permanent-error","failed"),("running","transient-error",if retry{"retry-wait"}else{"failed"}),("running","interrupted",if retry{"retry-wait"}else{"failed"}),("ready","conflict","failed")];if retry{edges.extend([("retry-wait","retry","pending"),("retry-wait","retry-limit","failed")]);}if cancel{edges.extend([("pending","cancel","cancelled"),("running","cancel","cancelled"),("retry-wait","cancel","cancelled"),("ready","cancel","cancelled")]);}
 let mut body=json!({"op":"input","path":"/state"});for(a,e,z)in edges.iter().rev(){let cond=json!({"op":"and","items":[{"op":"compare","operator":"eq","args":[{"op":"input","path":"/state"},{"op":"const","value":a}]},{"op":"compare","operator":"eq","args":[{"op":"input","path":"/event"},{"op":"const","value":e}]}]});body=json!({"op":"if","condition":cond,"then":{"op":"const","value":z},"else":body});}
 json!({"transitionGraph":edges.iter().map(|(a,e,z)|json!({"state":a,"event":e,"nextState":z})).collect::<Vec<_>>(),"program":program(body,&BTreeMap::new()),"retryLimit":if retry{3}else{0},"explicitUserCancellation":cancel,"actualExternalExecutionAuthorized":false})}
pub(super) fn qualify(q:&Value,objective:&str,input:&Value,state:Option<&str>,p:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{let Some(contract)=q.get("reviewedServiceContractDocument")else{return Ok(None);};let(root,text,sha)=exact_document(contract)?;let api:Value=serde_json::from_str(&text).map_err(|_|"E_SOURCE: exact original OpenAPI JSON")?;if let Some(intent)=external_intent_contract::derive(q,objective,input,state,p,&api,&root,&sha,c)?{return Ok(Some(intent));}if let Some(graph)=service_graph::qualify(q,objective,input,state,p,b,c,&api,&root,&sha)?{return Ok(Some(graph));}let mut candidates=candidate_contracts(&api,input,state,objective)?;candidates.sort_by(|a,b|b.0.cmp(&a.0));
 if candidates.is_empty()||candidates.get(1).is_some_and(|x|x.0==candidates[0].0){return Ok(Some(json!({"schema":"asterion.control.source-bound-effect-architecture/1","state":"native-original-service-role-or-typed-dataflow-unresolved","serviceContractSourceRoot":root,"serviceContractSha256":sha,"candidateCount":candidates.len(),"complete":false,"networkExecutionAuthorized":false})));}let (_,network)=candidates.remove(0);
 let prose=objective.split('{').next().unwrap_or(objective).to_ascii_lowercase();let retry=prose.contains("retry")||prose.contains("resume")||prose.contains("recover");let cancel=prose.contains("cancel");let background=prose.contains("background")||prose.contains("asynchronous")||prose.contains("job")||prose.contains("queue");let lifecycle=reducer(retry,true);
 let pin=digest("control.source.effect-architecture.frozen",&json!({"network":network,"lifecycle":lifecycle,"service":sha,"sourceProgram":digest("control.target-source-program",p)?}))?;
 let mut result=json!({"schema":"asterion.control.source-bound-effect-architecture/1","state":"native-source-effect-architecture-needs-independent-evaluation","serviceContractSourceRoot":root,"serviceContractSha256":sha,"frozenEffectArchitectureDigest":pin,"network":network,"lifecycle":lifecycle,"backgroundLifecycleRequested":background,"networkExecutionAuthorized":false,"nativeExternalNetworkExecuted":false,"complete":false});
 let Some(doc)=q.get("independentEffectWorkflowDocument")else{return Ok(Some(result));};let(s,t,h)=exact_document(doc)?;if s==root||h==sha||q["independentEvaluationDocument"]["sourceRoot"]==s||q["independentEvaluationDocument"]["sha256"]==h||q["reviewedSourceRepositories"].as_array().into_iter().flatten().any(|r|r["sourceRoot"]==s){return Err("E_PROVENANCE: separately sourced original effect workflows required".into());}
 let d:Value=serde_json::from_str(&t).map_err(|_|"E_EVIDENCE: independently authored original effect workflow scenarios")?;if d["schema"]!="asterion.control.independent-effect-workflows/1"||d["originalObjective"]!=objective{return Err("E_EVIDENCE: effect evaluation does not identify exact original objective".into());}
 let mut dataflow=vec![];let mut events=vec![];let mut all=true;
 for row in d["cases"].as_array().filter(|x|(2..=64).contains(&x.len())).ok_or("E_EVIDENCE: independent source effect response workflows")?{let response=&row["serviceResponse"];let path=result["network"]["responseValuePath"].as_str().unwrap();let value=response.pointer(path).and_then(|v|project(v,&result["network"]["targetInputProjection"])).ok_or("E_EVIDENCE: independent service response does not satisfy inferred dataflow")?;
 let mut input_value=row["requestInput"].clone();let target=result["network"]["targetOriginalInputField"].as_str().unwrap();set(&mut input_value,target,value).ok_or("E_SCOPE: independent request must not override source-bound response field")?;if !source_projection::matches_value_shape(input,&input_value)?{return Err("E_EVIDENCE: source-bound effect result does not satisfy original system interface".into());}
 let request=bound_request(&result["network"],&row["requestInput"])?;let expected_request=row.get("expectedRequest").ok_or("E_EVIDENCE: independently authored original service request binding required")?;let actual=b.run(p,&input_value,c)?["output"].clone();let matched=actual==row["expectedOutput"]&&request==*expected_request;all&=matched;dataflow.push(json!({"requestInput":row["requestInput"],"actualConstructedReadRequest":request,"independentExpectedRequest":expected_request,"originalServiceResponse":response,"boundInput":input_value,"expected":row["expectedOutput"],"actual":actual,"matched":matched}));}
 let graph=&result["lifecycle"]["program"];let mut exercised=BTreeSet::new();for row in d["lifecycleScenarios"].as_array().filter(|x|(2..=32).contains(&x.len())).ok_or("E_EVIDENCE: independent original lifecycle scenarios")?{let input=row["events"].as_array().filter(|x|(2..=64).contains(&x.len())).ok_or("E_EVIDENCE: original lifecycle event history")?;let want=row["expectedStates"].as_array().filter(|x|x.len()==input.len()).ok_or("E_EVIDENCE: independently authored lifecycle states")?;let mut current=json!("idle");let mut observed=vec![];for (e,w)in input.iter().zip(want){let next=b.run(graph,&json!({"state":current,"event":e}),c)?["output"].clone();all&=next==*w;exercised.insert(e.to_string());observed.push(next.clone());current=next;}events.push(json!({"events":input,"expected":want,"actual":observed}));}
 if retry&&!exercised.contains(&json!("transient-error").to_string())||cancel&&!exercised.contains(&json!("cancel").to_string())||!exercised.contains(&json!("commit").to_string())||!exercised.contains(&json!("permanent-error").to_string()){all=false;}
 let histories=super::source_effect_history::qualify(&d,&result["network"],state,input,p,b,c)?;
 if let Some(h)=&histories{all&=h["allOriginalBackgroundHistoryObservationsMatched"]==true;}
 result["actualIndependentBackgroundStateHistoryEvaluation"]=json!(histories);
 result["actualIndependentSourceEffectDataflowEvaluation"]=json!(dataflow);result["actualIndependentLifecycleNativeEvaluation"]=json!(events);result["independentEffectWorkflowSourceSha256"]=json!(h);result["complete"]=json!(all);result["state"]=json!(if all{"native-independently-qualified-source-effect-architecture"}else{"native-frozen-source-effect-architecture-failed-independent-evaluation"});Ok(Some(result))
}
