//! Native declarative service-interface abstraction. Resolve only original
//! local schema references; derive structural guarantees across intersections
//! and alternatives. A declaration is never a response observation, network
//! authorization, authentication method, or proof of service behavior.
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[path="contract_schema_value.rs"]mod source_value;
pub(super) fn matches_declared_value(document:&Value,schema:&Value,value:&Value,work:&mut u64,c:&AtomicBool)->Result<Option<bool>,String>{source_value::validate(document,schema,value,work,c)}
type R<T>=Result<T,String>;
#[derive(Clone,Default)]struct Shape{
 kind:Option<String>,nullable:bool,fields:BTreeMap<String,Shape>,required:BTreeSet<String>,items:Option<Box<Shape>>,
 refs:BTreeSet<String>,complete:bool,contradictory:bool,alternatives:Vec<String>,constraints:BTreeMap<String,BTreeSet<String>>,unresolved:BTreeSet<String>,recursive_refs:BTreeSet<String>,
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
 a.refs.extend(b.refs);a.alternatives.extend(b.alternatives);for(k,v)in b.constraints{a.constraints.entry(k).or_default().extend(v);}a.unresolved.extend(b.unresolved);a.recursive_refs.extend(b.recursive_refs);a
}
fn common(mut a:Shape,b:Shape)->Shape{
 a.kind=match (a.kind.take(),b.kind.clone()){(Some(x),Some(y))=>common_kind(&x,&y),_=>None};
 a.complete&=b.complete;a.contradictory&=b.contradictory;a.nullable|=b.nullable;
 a.required=a.required.intersection(&b.required).cloned().collect();
 a.fields.retain(|name,child|if let Some(other)=b.fields.get(name){*child=common(child.clone(),other.clone());true}else{false});
 a.items=match (a.items.take(),b.items){(Some(x),Some(y))=>Some(Box::new(common(*x,*y))),_=>None};
 a.refs.extend(b.refs);a.alternatives.extend(b.alternatives);a.constraints.retain(|k,v|if let Some(other)=b.constraints.get(k){*v=v.intersection(other).cloned().collect();!v.is_empty()}else{false});a.unresolved.extend(b.unresolved);a.recursive_refs.extend(b.recursive_refs);a
}
struct SchemaBudget{work:u64,memory:u64,used:u64,retained:u64,deferred:u64,memo:BTreeMap<String,Shape>}
impl SchemaBudget{
 fn new(grant:&Value)->Self{Self{work:grant["work"].as_u64().unwrap_or(10000),memory:grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4,used:0,retained:0,deferred:0,memo:BTreeMap::new()}}
 fn reserve(&mut self,work:u64,bytes:u64)->bool{if self.used.saturating_add(work)>self.work||self.retained.saturating_add(bytes)>self.memory{self.deferred+=1;return false;}self.used+=work;self.retained+=bytes;true}
}
fn shape_extent(s:&Shape)->u64{let mut stack=vec![s];let mut bytes=0u64;while let Some(n)=stack.pop(){bytes=bytes.saturating_add(256+n.kind.as_ref().map_or(0,|v|v.len()as u64));for(k,v)in &n.fields{bytes=bytes.saturating_add(k.len()as u64+64);stack.push(v);}if let Some(v)=&n.items{stack.push(v);}for r in n.refs.iter().chain(n.required.iter()).chain(n.alternatives.iter()).chain(n.unresolved.iter()).chain(n.recursive_refs.iter()){bytes=bytes.saturating_add(r.len()as u64+48);}for(k,vs)in &n.constraints{bytes=bytes.saturating_add(k.len()as u64+64);for v in vs{bytes=bytes.saturating_add(v.len()as u64+48);}}}bytes}
fn unresolved(label:&str)->Shape{let mut s=Shape::default();s.unresolved.insert(label.into());s}
fn shallow(v:&Value,budget:&mut SchemaBudget)->Shape{
 if let Some(b)=v.as_bool(){return Shape{complete:true,nullable:b,contradictory:!b,..Shape::default()};}
 if !v.is_object(){return unresolved("unrecognized-original-declaration");}
 let mut base=Shape{complete:true,nullable:true,..Shape::default()};
 if let Some(t)=v["type"].as_str().filter(|x|known_kind(x)){base.kind=Some(t.into());base.nullable=v["nullable"]==true||t=="null";}
 else if let Some(ts)=v["type"].as_array(){let kinds=ts.iter().filter_map(Value::as_str).filter(|x|known_kind(x)).collect::<BTreeSet<_>>();base.nullable=v["nullable"]==true||kinds.contains("null");let nonnull=kinds.into_iter().filter(|x|*x!="null").collect::<Vec<_>>();base.kind=nonnull.first().map(|x|x.to_string());for t in nonnull.iter().skip(1){base.kind=base.kind.as_deref().and_then(|k|common_kind(k,t));}base.alternatives=nonnull.into_iter().map(str::to_owned).collect();if base.kind.is_none(){base.complete=false;}}
 else if v["properties"].is_object()||v["items"].is_object(){base.complete=false;base.unresolved.insert("schema-keywords-without-unconditional-type".into());}
 base.required=v["required"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
 for k in ["enum","const","minimum","maximum","exclusiveMinimum","exclusiveMaximum","multipleOf","minLength","maxLength","pattern","format","minItems","maxItems","uniqueItems","minProperties","maxProperties","additionalProperties","readOnly","writeOnly","default","description","title"]{if let Some(value)=v.get(k){let bytes=super::engineering::resident_bytes(value).unwrap_or(u64::MAX).saturating_mul(2);if budget.reserve(1,bytes){base.constraints.entry(k.into()).or_default().insert(value.to_string());}else{base.complete=false;base.unresolved.insert(format!("resource-deferred-original-constraint:{k}"));}}}
 for k in ["not","if","else","then","patternProperties","unevaluatedProperties","dependentSchemas","prefixItems","contains","propertyNames","dependentRequired"]{if let Some(original)=v.get(k){base.complete=false;base.unresolved.insert(format!("original-constraint-not-reduced:{k}"));let bytes=super::engineering::resident_bytes(original).unwrap_or(u64::MAX).saturating_mul(2);if budget.reserve(1,bytes){base.constraints.entry(k.into()).or_default().insert(original.to_string());}else{base.unresolved.insert(format!("resource-deferred-original-constraint:{k}"));}}}
 base
}
#[derive(Clone)]enum Child{Field(String),Item,Reference{literal:String,sole:bool},All,Alternative(String)}
enum Task<'a>{Enter(&'a Value,Option<String>),Finish(Shape,Vec<Child>,Option<String>)}
fn derive(doc:&Value,v:&Value,budget:&mut SchemaBudget,c:&AtomicBool)->R<Shape>{
 let mut tasks=vec![Task::Enter(v,None)];let mut values=Vec::<Shape>::new();let mut active=BTreeSet::<String>::new();
 while let Some(task)=tasks.pop(){cancel(c)?;match task{
  Task::Enter(node,key)=>{
   if let Some(p)=&key{
    if active.contains(p){let mut shape=unresolved("recursive-original-schema-reference");shape.recursive_refs.insert(p.clone());shape.refs.insert(format!("#{p}"));values.push(shape);continue;}
    if let Some(size)=budget.memo.get(p).map(shape_extent){if budget.reserve(1,size){values.push(budget.memo[p].clone());}else{let mut x=unresolved("resource-deferred-original-reference");x.refs.insert(format!("#{p}"));values.push(x);}continue;}
    active.insert(p.clone());
   }
   let shallow_bytes=node.as_object().map_or(64u64,|m|m.keys().map(|k|k.len()as u64+48).sum::<u64>().saturating_add(128));
   if !budget.reserve(1,shallow_bytes){if let Some(p)=key{active.remove(&p);}values.push(unresolved("resource-deferred-original-schema-node"));continue;}
   let mut base=shallow(node,budget);let mut children=Vec::<(Child,&Value,Option<String>)>::new();
   for(name,child)in node["properties"].as_object().into_iter().flatten(){children.push((Child::Field(name.clone()),child,None));}
   if let Some(item)=node.get("items"){children.push((Child::Item,item,None));}
   if let Some(link)=node["$ref"].as_str(){base.refs.insert(link.into());if let Some(pointer)=link.strip_prefix('#').filter(|p|p.starts_with('/')){if let Some(original)=doc.pointer(pointer){children.push((Child::Reference{literal:link.into(),sole:node.as_object().is_some_and(|o|o.len()==1)},original,Some(pointer.into())));}else{base.complete=false;base.unresolved.insert("missing-original-local-schema-reference".into());}}else{base.complete=false;base.unresolved.insert("external-schema-reference-not-fetched".into());}}
   if let Some(rows)=node["allOf"].as_array(){if rows.is_empty(){base.complete=false;}for row in rows{children.push((Child::All,row,None));}}
   for group in ["oneOf","anyOf"]{if let Some(rows)=node[group].as_array(){if rows.is_empty(){base.complete=false;}for row in rows{children.push((Child::Alternative(group.into()),row,None));}}}
   let mut admitted=Vec::new();for (kind,child,reference)in children{let cost=match &kind{Child::Field(n)=>n.len()as u64+80,Child::Reference{literal,..}=>literal.len()as u64+80,_=>80};if budget.reserve(1,cost){admitted.push((kind,child,reference));}else{base.complete=false;base.unresolved.insert("resource-deferred-original-schema-children".into());}}
   let kinds=admitted.iter().map(|r|r.0.clone()).collect::<Vec<_>>();tasks.push(Task::Finish(base,kinds,key));
   for(_,child,reference)in admitted.into_iter().rev(){tasks.push(Task::Enter(child,reference));}
  }
  Task::Finish(mut base,kinds,key)=>{
   let count=kinds.len();let at=values.len().checked_sub(count).ok_or("E_INTEGRITY: original schema derivation stack")?;let children=values.split_off(at);let mut grouped=BTreeMap::<String,Shape>::new();
   for(kind,mut child)in kinds.into_iter().zip(children){match kind{
    Child::Field(name)=>{base.complete&=child.complete;base.fields.insert(name,child);},
    Child::Item=>{base.complete&=child.complete;base.items=Some(Box::new(child));},
    Child::Reference{literal,sole}=>{child.refs.insert(literal);if sole{base=child;}else{base=intersect(base,child);}},
    Child::All=>{if base.kind.is_none()&&!base.contradictory&&base.fields.is_empty()&&base.required.is_empty()&&base.items.is_none()&&base.refs.is_empty()&&base.constraints.is_empty(){let complete=base.complete;base=child;base.complete&=complete;}else{base=intersect(base,child);}},
    Child::Alternative(group)=>{base.alternatives.push(child.kind.clone().unwrap_or_else(||"unresolved".into()));if let Some(prior)=grouped.remove(&group){grouped.insert(group,common(prior,child));}else{grouped.insert(group,child);}},
   }}
   for(_,alternative)in grouped{if base.kind.is_none()&&base.fields.is_empty()&&base.items.is_none()&&!base.contradictory&&base.constraints.is_empty(){let complete=base.complete;let alternatives=base.alternatives;base=alternative;base.complete&=complete;base.alternatives.extend(alternatives);}else{base=intersect(base,alternative);}}
   if let Some(pointer)=key{active.remove(&pointer);if base.complete&&base.recursive_refs.is_empty(){let bytes=shape_extent(&base);if budget.used<budget.work&&budget.retained.saturating_add(bytes)<=budget.memory&&budget.reserve(1,bytes){budget.memo.insert(pointer,base.clone());}}}
   values.push(base);
  }
 }}
 if values.len()!=1{return Err("E_INTEGRITY: original schema derivation did not close".into());}Ok(values.pop().unwrap())
}
fn view(s:&Shape,_depth:usize)->Value{
 enum ViewTask<'a>{Enter(&'a Shape),Finish(&'a Shape,Vec<&'a str>,bool)}
 let mut tasks=vec![ViewTask::Enter(s)];let mut output=Vec::<Value>::new();
 while let Some(task)=tasks.pop(){match task{
  ViewTask::Enter(node)=>{let names=node.fields.keys().map(String::as_str).collect::<Vec<_>>();tasks.push(ViewTask::Finish(node,names,node.items.is_some()));if let Some(item)=&node.items{tasks.push(ViewTask::Enter(item));}for child in node.fields.values().rev(){tasks.push(ViewTask::Enter(child));}},
  ViewTask::Finish(node,names,has_item)=>{let count=names.len()+usize::from(has_item);let mut values=output.split_off(output.len()-count);let item=if has_item{values.pop().unwrap_or_default()}else{Value::Null};let fields=names.into_iter().map(str::to_owned).zip(values).collect::<BTreeMap<_,_>>();
   let constraints=node.constraints.iter().map(|(k,vs)|(k,vs.iter().filter_map(|v|serde_json::from_str::<Value>(v).ok()).collect::<Vec<_>>())).collect::<BTreeMap<_,_>>();
   output.push(json!({"kind":node.kind.as_deref().unwrap_or("unresolved"),"nullableOrNullAlternative":node.nullable,"requiredOriginalFields":node.required,"originalDeclaredFields":fields,"originalDeclaredArrayItem":item,"actualInternalSchemaReferences":node.refs,"declaredTypeAlternatives":node.alternatives,"actualConjunctiveDeclaredConstraints":constraints,"actualUnresolvedOriginalSchemaConstraints":node.unresolved,"actualRecursiveOriginalReferenceBoundaries":node.recursive_refs,"boundedStructuralCoverageComplete":node.complete,"contradictoryDeclaredStructure":node.contradictory}));
  }
 }}output.pop().unwrap_or_default()
}
#[derive(Clone)]pub(super) struct Projection{pub path:String,pub input_kind:String,pub output_kind:String,pub body:Value,pub refs:BTreeSet<String>,pub declared_shape:Value}
fn scalar(kind:&str)->bool{matches!(kind,"string"|"integer"|"number"|"boolean")}
fn array_items(s:&Shape,path:&str,out:&mut Vec<(String,Shape)>,budget:&mut SchemaBudget,c:&AtomicBool)->R<()>{
 let mut stack=vec![(s,path.to_owned())];while let Some((node,path))=stack.pop(){cancel(c)?;if !budget.reserve(1,path.len()as u64+32){return Err("E_RESOURCE: original declared array item projection continuation required".into());}if node.nullable||node.contradictory{continue;}if let Some(k)=node.kind.as_deref(){if scalar(k)&&!path.is_empty(){if !budget.reserve(1,shape_extent(node)){return Err("E_RESOURCE: original declared array field retention".into());}out.push((path,node.clone()));}else if k=="object"{for(name,child)in node.fields.iter().rev(){if node.required.contains(name){stack.push((child,format!("{path}/{}",escape(name))));}}}}}Ok(())
}
fn projections(s:&Shape,path:&str,out:&mut Vec<Projection>,budget:&mut SchemaBudget,c:&AtomicBool)->R<()>{
 let mut stack=vec![(s,path.to_owned(),BTreeSet::<String>::new())];while let Some((node,path,mut inherited))=stack.pop(){cancel(c)?;if !budget.reserve(1,path.len()as u64+48){return Err("E_RESOURCE: original declared source projection continuation required".into());}if node.nullable||node.contradictory{continue;}let Some(kind)=node.kind.as_deref()else{continue;};inherited.extend(node.refs.iter().cloned());
 if !path.is_empty()&&matches!(kind,"integer"|"number"|"string"|"boolean"|"object"|"array"){
  if !budget.reserve(1,shape_extent(node).saturating_mul(2)){return Err("E_RESOURCE: exact declared source projection extent".into());}
  out.push(Projection{path:path.clone(),input_kind:kind.into(),output_kind:kind.into(),body:json!({"op":"input","path":path}),refs:inherited.clone(),declared_shape:view(node,0)});
 }
 if kind=="object"{for(name,child)in node.fields.iter().rev(){if node.required.contains(name){stack.push((child,format!("{path}/{}",escape(name)),inherited.clone()));}}}
 else if kind=="array"{if let Some(item)=&node.items{let mut fields=vec![];array_items(item,"",&mut fields,budget,c)?;for(field,child)in fields{if !budget.reserve(1,shape_extent(&child).saturating_mul(2)){return Err("E_RESOURCE: exact declared array projection extent".into());}let mut refs=inherited.clone();refs.extend(child.refs.iter().cloned());out.push(Projection{path:path.clone(),input_kind:"array".into(),output_kind:"array".into(),body:json!({"op":"map","value":{"op":"input","path":path},"itemName":"declared_item","indexName":"declared_index","body":{"op":"get","value":{"op":"var","name":"declared_item"},"path":field}}),refs,declared_shape:json!({"kind":"array","items":view(&child,0),"actualItemProjectionPath":field})});}}}
 }Ok(())
}
pub(super) fn declared_response_projections(doc:&Value,schema:&Value,grant:&Value,c:&AtomicBool)->R<(Vec<Projection>,u64,u64)>{let mut budget=SchemaBudget::new(grant);let s=derive(doc,schema,&mut budget,c)?;if budget.deferred>0{return Err("E_RESOURCE: original response schema acquisition incomplete under current grant".into());}let mut out=vec![];projections(&s,"",&mut out,&mut budget,c)?;Ok((out,budget.used,budget.retained))}
/// The exact reviewed service response itself can be a declared structured
/// role, including an array at the root of a composed original schema.
/// Existing projection consumers retain their original nonempty-path API;
/// the connector explicitly requests this additional original root role.
pub(super) fn declared_response_projections_with_root(doc:&Value,schema:&Value,grant:&Value,c:&AtomicBool)->R<(Vec<Projection>,u64,u64)>{
 let mut budget=SchemaBudget::new(grant);let s=derive(doc,schema,&mut budget,c)?;if budget.deferred>0{return Err("E_RESOURCE: original response schema acquisition incomplete under current grant".into());}
 let mut out=vec![];
 if !s.nullable&&!s.contradictory&&s.complete{if let Some(kind)=s.kind.as_deref().filter(|v|matches!(*v,"object"|"array")){
    if !budget.reserve(1,shape_extent(&s).saturating_mul(2)){return Err("E_RESOURCE: exact declared original root projection extent".into());}
    out.push(Projection{path:String::new(),input_kind:kind.into(),output_kind:kind.into(),body:json!({"op":"input","path":""}),refs:s.refs.clone(),declared_shape:view(&s,0)});
 }}projections(&s,"",&mut out,&mut budget,c)?;Ok((out,budget.used,budget.retained))
}
/// Obtain a scalar parameter kind from all admitted original conjunctive
/// and alternative declarations, not the first literal type token.
pub(super) fn declared_scalar_kind(doc:&Value,schema:&Value,grant:&Value,c:&AtomicBool)->R<(Option<String>,u64,u64)>{
 let mut budget=SchemaBudget::new(grant);let shape=derive(doc,schema,&mut budget,c)?;
 if budget.deferred>0{return Err("E_RESOURCE: original declared parameter type unresolved under current grant".into());}
 let kind=if !shape.nullable&&!shape.contradictory&&shape.complete{shape.kind.filter(|k|scalar(k))}else{None};
 Ok((kind,budget.used,budget.retained))
}
fn declaration<'a>(doc:&'a Value,mut node:&'a Value,budget:&mut SchemaBudget,c:&AtomicBool)->R<Option<&'a Value>>{let mut seen=BTreeSet::new();while let Some(reference)=node["$ref"].as_str(){cancel(c)?;if !budget.reserve(1,reference.len()as u64+32){return Ok(None);}let Some(p)=reference.strip_prefix('#').filter(|p|p.starts_with('/'))else{return Ok(None);};if !seen.insert(p){return Ok(None);}let Some(next)=doc.pointer(p)else{return Ok(None);};node=next;}Ok(Some(node))}
pub(super) fn inspect(q:&Value,c:&AtomicBool)->R<Value>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let raw=q["originalContractJson"].as_str().filter(|v|!v.is_empty()).ok_or("E_INPUT: exact original service contract JSON")?;
 if (raw.len()as u64).saturating_mul(6)>memory{return Err("E_RESOURCE: original service contract bytes exceed current memory grant".into());}
 if q["originalContractSha256"].as_str()!=Some(hash(raw).as_str()){return Err("E_PROVENANCE: current original service contract bytes changed".into());}
 let doc:Value=serde_json::from_str(raw).map_err(|_|"E_INPUT: original contract JSON")?;if !doc["openapi"].is_string(){return Err("E_INPUT: original OpenAPI declaration required".into());}
 let mut budget=SchemaBudget::new(&q["grant"]);let mut rows=vec![];let mut pending=Vec::new();let mut ordinal=0usize;
 let allowed=|method:&str|matches!(method,"get"|"head"|"post"|"put"|"patch"|"delete"|"options"|"trace");
 let original_count=doc["paths"].as_object().into_iter().flatten().map(|(_,item)|item.as_object().into_iter().flatten().filter(|(method,_)|allowed(method)).count()).sum::<usize>();
 let continuation=&q["sourceContinuation"];let start=if continuation.is_null(){0}else{if continuation["originalContractSha256"].as_str()!=Some(hash(raw).as_str()){return Err("E_REVISION: original service inspection continuation source changed".into());}let n=usize::try_from(continuation["nextOriginalOperationOrdinal"].as_u64().ok_or("E_TYPE: original service source continuation")?).map_err(|_|"E_TYPE: original service continuation ordinal extent")?;if n>original_count{return Err("E_INTEGRITY: original service source continuation ordinal".into());}n};
 let mut next=None;
 'ops:for(path,item)in doc["paths"].as_object().into_iter().flatten(){for(method,operation)in item.as_object().into_iter().flatten(){cancel(c)?;if !allowed(method){continue;}let current=ordinal;ordinal+=1;if current<start{continue;}
 if !budget.reserve(1,path.len()as u64+256){pending.push(json!({"originalPath":path,"method":method,"operationId":operation["operationId"],"actualOriginalOperationResourceDeferred":true}));next=Some(current);break 'ops;}
 let before_deferred=budget.deferred;
 let mut response_shapes=vec![];for(status,response)in operation["responses"].as_object().into_iter().flatten(){let Some(node)=declaration(&doc,response,&mut budget,c)?else{response_shapes.push(json!({"status":status,"actualOriginalResponseReferenceUnresolved":true,"actualResponseObserved":false}));continue;};for(content,declared)in node["content"].as_object().into_iter().flatten(){let shape=derive(&doc,&declared["schema"],&mut budget,c)?;response_shapes.push(json!({"status":status,"mediaType":content,"actualDeclaredResponseShape":view(&shape,0),"actualResponseObserved":false}));}}
 let mut parameters=vec![];let mut param_index=BTreeMap::<(String,String),Value>::new();
 for owner in [item,operation]{for p in owner["parameters"].as_array().into_iter().flatten(){let Some(node)=declaration(&doc,p,&mut budget,c)?else{parameters.push(json!({"actualOriginalParameterReferenceUnresolved":true}));continue;};let shape=derive(&doc,&node["schema"],&mut budget,c)?;let row=json!({"originalDeclaredName":node["name"],"originalDeclaredLocation":node["in"],"originalRequired":node["required"],"actualDeclaredShape":view(&shape,0)});
 if let(Some(name),Some(location))=(node["name"].as_str(),node["in"].as_str()){param_index.insert((name.into(),location.into()),row);}else{parameters.push(row);}
 }}parameters.extend(param_index.into_values());
 let mut body_shapes=vec![];if let Some(body)=operation.get("requestBody"){if let Some(body)=declaration(&doc,body,&mut budget,c)?{for(content,declared)in body["content"].as_object().into_iter().flatten(){let shape=derive(&doc,&declared["schema"],&mut budget,c)?;body_shapes.push(json!({"mediaType":content,"originalRequired":body["required"],"actualDeclaredShape":view(&shape,0)}));}}else{body_shapes.push(json!({"actualOriginalRequestBodyReferenceUnresolved":true}));}}
 let row=json!({"originalPath":path,"method":method,"operationId":operation["operationId"],"parameters":parameters,"requestBodyDeclarations":body_shapes,"responseDeclarations":response_shapes,"originalSecurityDeclaration":operation.get("security").or_else(||doc.get("security")),"actualOriginalOperationOrdinal":current,"actualOriginalOperationResourceComplete":budget.deferred==before_deferred,"declaredOnly":true,"networkOrConnectorExecutionAuthorized":false});
 let bytes=super::engineering::resident_bytes(&row)?.saturating_mul(2);if budget.reserve(1,bytes){rows.push(row);}else{pending.push(json!({"originalPath":path,"method":method,"operationId":operation["operationId"],"actualOriginalOperationResourceDeferred":true}));next=Some(current);break 'ops;}if budget.deferred>before_deferred{next=Some(current);break 'ops;}
 }}
 Ok(json!({"schema":"asterion.control.original-service-schema-graph/1","originalContractSha256":hash(raw),"actualDeclaredOperations":rows,"originalOperationCount":original_count,"actualResourceDeferredOriginalOperations":pending,"actualResourceDeferredSchemaNodes":budget.deferred,"actualOriginalSchemaWork":budget.used,"actualOriginalSchemaRetainedBytes":budget.retained,"actualReusableOriginalLocalSchemaReferenceCount":budget.memo.len(),"actualCompleteOriginalServiceScopeRepresented":start==0&&next.is_none()&&budget.deferred==0,"allDeclaredSchemaMeaningsEstablished":false,"actualSourceOperationWindowStart":start,"actualSourceOperationWindowComplete":next.is_none(),"actualResourceDeferredOriginalOperationCount":next.map_or(0,|n|original_count.saturating_sub(n)),"sourceContinuation":next.map(|n|json!({"originalContractSha256":hash(raw),"nextOriginalOperationOrdinal":n})),"externalSchemaFetchAuthorized":false,"actualNetworkReadAuthorized":false,"actualServiceBehaviorEstablished":false,"externalEffectsAuthorized":false}))
}
