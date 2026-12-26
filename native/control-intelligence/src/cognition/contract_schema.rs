//! Native declarative service-interface abstraction. Resolve only original
//! local schema references; derive structural guarantees across intersections
//! and alternatives. A declaration is never a response observation, network
//! authorization, authentication method, or proof of service behavior.
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
type R<T>=Result<T,String>;
const MAX_NODES:usize=2048;
#[derive(Clone,Default)]struct Shape{
 kind:Option<String>,nullable:bool,fields:BTreeMap<String,Shape>,required:BTreeSet<String>,items:Option<Box<Shape>>,
 refs:BTreeSet<String>,complete:bool,contradictory:bool,alternatives:Vec<String>,
}
fn escape(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn cancel(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native original schema graph".into())}else{Ok(())}}
fn known_kind(v:&str)->bool{matches!(v,"object"|"array"|"string"|"integer"|"number"|"boolean"|"null")}
fn type_compatible(a:&str,b:&str)->Option<String>{if a==b{Some(a.into())}else if (a=="integer"&&b=="number")||(a=="number"&&b=="integer"){Some("integer".into())}else{None}}
fn common_kind(a:&str,b:&str)->Option<String>{if a==b{Some(a.into())}else if (a=="integer"&&b=="number")||(a=="number"&&b=="integer"){Some("number".into())}else{None}}
fn intersect(mut a:Shape,b:Shape)->Shape{
 let original=a.kind.clone();
 a.kind=match (a.kind.take(),b.kind.clone()){(Some(x),Some(y))=>type_compatible(&x,&y),(Some(x),None)=>Some(x),(None,Some(y))=>Some(y),(None,None)=>None};
 a.contradictory|=b.contradictory||original.is_some()&&b.kind.is_some()&&a.kind.is_none();a.complete&=b.complete&&!a.contradictory;
 a.nullable&=b.nullable;
 for (name,child) in b.fields{if let Some(prior)=a.fields.remove(&name){a.fields.insert(name,intersect(prior,child));}else{a.fields.insert(name,child);}}
 a.required.extend(b.required);
 if let Some(item)=b.items{a.items=Some(Box::new(if let Some(prior)=a.items.take(){intersect(*prior,*item)}else{*item}));}
 a.refs.extend(b.refs);a.alternatives.extend(b.alternatives);a
}
fn common(mut a:Shape,b:Shape)->Shape{
 a.kind=match (a.kind.take(),b.kind.clone()){(Some(x),Some(y))=>common_kind(&x,&y),_=>None};
 a.complete&=b.complete;a.contradictory&=b.contradictory;a.nullable|=b.nullable;
 a.required=a.required.intersection(&b.required).cloned().collect();
 a.fields.retain(|name,child|if let Some(other)=b.fields.get(name){*child=common(child.clone(),other.clone());true}else{false});
 a.items=match (a.items.take(),b.items){(Some(x),Some(y))=>Some(Box::new(common(*x,*y))),_=>None};
 a.refs.extend(b.refs);a.alternatives.extend(b.alternatives);a
}
fn derive(doc:&Value,v:&Value,active:&mut BTreeSet<String>,nodes:&mut usize,depth:u8,c:&AtomicBool)->R<Shape>{
 cancel(c)?;*nodes+=1;if *nodes>MAX_NODES||depth>12{return Ok(Shape::default());}
 if !v.is_object(){return Ok(Shape::default());}
 let mut base=Shape{complete:true,nullable:true,..Shape::default()};
 let mut alternatives=vec![];
 if let Some(t)=v["type"].as_str().filter(|x|known_kind(x)){base.kind=Some(t.into());base.nullable=v["nullable"]==true||t=="null";}
 else if let Some(ts)=v["type"].as_array(){let kinds=ts.iter().filter_map(Value::as_str).filter(|x|known_kind(x)).collect::<BTreeSet<_>>();base.nullable=v["nullable"]==true||kinds.contains("null");let nonnull=kinds.into_iter().filter(|x|*x!="null").collect::<Vec<_>>();base.kind=nonnull.first().map(|x|x.to_string());for t in nonnull.iter().skip(1){base.kind=base.kind.as_deref().and_then(|a|common_kind(a,t));}if base.kind.is_none(){base.complete=false;}alternatives.extend(nonnull.into_iter().map(str::to_owned));}
 else if v["properties"].is_object()||v["items"].is_object(){base.complete=false;}
 if let Some(props)=v["properties"].as_object(){if props.len()>128{base.complete=false;}for (name,child) in props.iter().take(128){if name.len()>256{base.complete=false;continue;}base.fields.insert(name.clone(),derive(doc,child,active,nodes,depth+1,c)?);}}
 base.required=v["required"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|x|base.fields.contains_key(*x)||x.len()<=256).map(str::to_owned).collect();
 if let Some(item)=v.get("items"){base.items=Some(Box::new(derive(doc,item,active,nodes,depth+1,c)?));}
 if ["not","if","else","then","patternProperties","unevaluatedProperties","dependentSchemas","prefixItems"].iter().any(|k|v.get(*k).is_some()){base.complete=false;}
 if let Some(link)=v["$ref"].as_str(){
  if let Some(pointer)=link.strip_prefix('#').filter(|p|p.starts_with('/')&&p.len()<=1024){if active.insert(pointer.into()){
    if let Some(original)=doc.pointer(pointer){let mut referred=derive(doc,original,active,nodes,depth+1,c)?;referred.refs.insert(link.into());
      // An otherwise empty local reference has no independent nonnullable
      // assertion. Explicit sibling constraints intersect where supported.
      if v.as_object().is_some_and(|o|o.len()==1){base=referred;}else{base=intersect(base,referred);}
    }else{base.complete=false;}active.remove(pointer);
  }else{base.complete=false;}}else{base.complete=false;}
 }
 if let Some(rows)=v["allOf"].as_array(){if rows.is_empty()||rows.len()>16{base.complete=false;}else{for row in rows{let alternative=derive(doc,row,active,nodes,depth+1,c)?;if base.kind.is_none()&&!base.contradictory&&base.fields.is_empty()&&base.required.is_empty()&&base.items.is_none()&&base.refs.is_empty(){let old_complete=base.complete;base=alternative;base.complete&=old_complete;}else{base=intersect(base,alternative);}}}}
 for group in ["oneOf","anyOf"]{if let Some(rows)=v[group].as_array(){if rows.is_empty()||rows.len()>16{base.complete=false;continue;}let mut selected=None;for row in rows{let alternative=derive(doc,row,active,nodes,depth+1,c)?;alternatives.push(alternative.kind.clone().unwrap_or_else(||"unresolved".into()));selected=Some(if let Some(prior)=selected{common(prior,alternative)}else{alternative});}if let Some(union)=selected{if base.kind.is_none()&&!base.contradictory&&base.fields.is_empty()&&base.required.is_empty()&&base.items.is_none()&&base.refs.is_empty(){let old_complete=base.complete;base=union;base.complete&=old_complete;}else{base=intersect(base,union);}}}}
 base.alternatives.extend(alternatives);Ok(base)
}
fn view(s:&Shape,depth:u8)->Value{if depth>10{return json!({"kind":"unresolved","complete":false});}json!({"kind":s.kind.as_deref().unwrap_or("unresolved"),"nullableOrNullAlternative":s.nullable,"requiredOriginalFields":s.required,"originalDeclaredFields":s.fields.iter().map(|(name,child)|(name,view(child,depth+1))).collect::<BTreeMap<_,_>>(),"originalDeclaredArrayItem":s.items.as_ref().map(|x|view(x,depth+1)),"actualInternalSchemaReferences":s.refs,"declaredTypeAlternatives":s.alternatives,"boundedStructuralCoverageComplete":s.complete,"contradictoryDeclaredStructure":s.contradictory})}
#[derive(Clone)]pub(super) struct Projection{pub path:String,pub input_kind:String,pub output_kind:String,pub body:Value,pub refs:BTreeSet<String>,pub declared_shape:Value}
fn scalar(kind:&str)->bool{matches!(kind,"string"|"integer"|"number"|"boolean")}
fn array_items(s:&Shape,path:&str,out:&mut Vec<(String,Shape)>,depth:u8){if depth>6||out.len()>=32||s.nullable||s.contradictory{return;}if let Some(k)=s.kind.as_deref(){if scalar(k)&&!path.is_empty(){out.push((path.into(),s.clone()));}else if k=="object"{for (name,child) in &s.fields{if s.required.contains(name){array_items(child,&format!("{path}/{}",escape(name)),out,depth+1);}}}}}
fn projections(s:&Shape,path:&str,out:&mut Vec<Projection>,depth:u8){
 if depth>8||out.len()>=96||s.nullable||s.contradictory{return;}let Some(kind)=s.kind.as_deref()else{return;};
 if !path.is_empty()&&matches!(kind,"integer"|"number"|"string"|"boolean"|"object"|"array"){
  out.push(Projection{path:path.into(),input_kind:kind.into(),output_kind:kind.into(),body:json!({"op":"input","path":path}),refs:s.refs.clone(),declared_shape:view(s,0)});
 }
 if kind=="object"{for(name,child)in &s.fields{if s.required.contains(name){projections(child,&format!("{path}/{}",escape(name)),out,depth+1);}}}
 else if kind=="array"{if let Some(item)=&s.items{let mut fields=vec![];array_items(item,"",&mut fields,0);for(field,child)in fields{if out.len()>=96{break;}let mut refs=s.refs.clone();refs.extend(child.refs.iter().cloned());out.push(Projection{path:path.into(),input_kind:"array".into(),output_kind:"array".into(),body:json!({"op":"map","value":{"op":"input","path":path},"itemName":"declared_item","indexName":"declared_index","body":{"op":"get","value":{"op":"var","name":"declared_item"},"path":field}}),refs,declared_shape:json!({"kind":"array","items":view(&child,0),"actualItemProjectionPath":field})});}}}
}
pub(super) fn declared_response_projections(doc:&Value,schema:&Value,c:&AtomicBool)->R<Vec<Projection>>{let s=derive(doc,schema,&mut BTreeSet::new(),&mut 0,0,c)?;let mut out=vec![];projections(&s,"",&mut out,0);Ok(out)}
pub(super) fn inspect(q:&Value,c:&AtomicBool)->R<Value>{
 let raw=q["originalContractJson"].as_str().filter(|v|!v.is_empty()&&v.len()<=384*1024).ok_or("E_INPUT: exact original service contract JSON")?;
 if q["originalContractSha256"].as_str()!=Some(hash(raw).as_str()){return Err("E_PROVENANCE: current original service contract bytes changed".into());}
 let doc:Value=serde_json::from_str(raw).map_err(|_|"E_INPUT: original contract JSON")?;
 if !doc["openapi"].is_string(){return Err("E_INPUT: original OpenAPI declaration required".into());}
 let mut rows=vec![];for (path,item) in doc["paths"].as_object().into_iter().flatten(){for(method,operation)in item.as_object().into_iter().flatten(){cancel(c)?;if !matches!(method.as_str(),"get"|"head"|"post"|"put"|"patch"|"delete"|"options"|"trace"){continue;}if rows.len()>=128{return Err("E_RESOURCE: original service operation inventory".into());}
 let mut response_shapes=vec![];for (status,response) in operation["responses"].as_object().into_iter().flatten().take(16){let mut active=BTreeSet::new();let mut node=response;for _ in 0..8{if let Some(p)=node["$ref"].as_str().and_then(|x|x.strip_prefix('#')){if !p.starts_with('/')||!active.insert(p){break;}let Some(next)=doc.pointer(p)else{break;};node=next;}else{break;}}for (content,declared) in node["content"].as_object().into_iter().flatten().take(8){let s=derive(&doc,&declared["schema"],&mut BTreeSet::new(),&mut 0,0,c)?;response_shapes.push(json!({"status":status,"mediaType":content,"actualDeclaredResponseShape":view(&s,0),"actualResponseObserved":false}));}}
 let mut parameters=vec![];for owner in [item,operation]{for p in owner["parameters"].as_array().into_iter().flatten().take(64){let mut node=p;if let Some(link)=p["$ref"].as_str().and_then(|x|x.strip_prefix('#')).filter(|x|x.starts_with('/')){if let Some(original)=doc.pointer(link){node=original;}}let s=derive(&doc,&node["schema"],&mut BTreeSet::new(),&mut 0,0,c)?;parameters.push(json!({"originalDeclaredName":node["name"],"originalDeclaredLocation":node["in"],"originalRequired":node["required"],"actualDeclaredShape":view(&s,0)}));}}
 let mut body_shapes=vec![];let body=&operation["requestBody"];for (content,declared) in body["content"].as_object().into_iter().flatten().take(8){let s=derive(&doc,&declared["schema"],&mut BTreeSet::new(),&mut 0,0,c)?;body_shapes.push(json!({"mediaType":content,"originalRequired":body["required"],"actualDeclaredShape":view(&s,0)}));}
 rows.push(json!({"originalPath":path,"method":method,"operationId":operation["operationId"],"parameters":parameters,"requestBodyDeclarations":body_shapes,"responseDeclarations":response_shapes,"originalSecurityDeclaration":operation.get("security").or_else(||doc.get("security")),"declaredOnly":true,"networkOrConnectorExecutionAuthorized":false}));
 }}
 Ok(json!({"schema":"asterion.control.original-service-schema-graph/1","originalContractSha256":hash(raw),"actualDeclaredOperations":rows,"originalOperationCount":rows.len(),"externalSchemaFetchAuthorized":false,"actualNetworkReadAuthorized":false,"actualServiceBehaviorEstablished":false,"externalEffectsAuthorized":false}))
}
