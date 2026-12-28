//! Shared source object heap metadata. Original instance handles remain
//! positions of their original class rows. Namespace and mutable container
//! rows occupy explicit, disjoint reserved identities; no external file or
//! dynamic host object is attached to these values.
use super::*;
const RESOURCE:&str="$asterion-source-resource-namespace";
const ARRAY:&str="$asterion-source-array-identity";
const RECORD:&str="$asterion-source-record-identity";
const REF:&str="$asterion-source-container-reference";
const REF_SCHEMA:&str="$asterion-source-container-schema";
const SCHEMA:&str="asterion.original-container-identity/1";
const STORE:&str="$asterion-original-virtual-source-store";
fn rows(heap:&Value)->Result<&Vec<Value>>{heap.as_array().ok_or_else(||"E_INTEGRITY: original identity heap is not a sequence".into())}
fn row_mut(heap:&mut Value,id:usize)->Result<&mut Value>{heap.as_array_mut().and_then(|a|a.get_mut(id)).ok_or_else(||"E_INTEGRITY: original heap identity outside actual allocation".into())}
fn handle(v:&Value)->Result<usize>{Ok(usize::try_from(v.as_u64().ok_or("E_INTEGRITY: original heap handle identity")?)?)}
fn ref_id(v:&Value)->Option<usize>{if v.as_object().is_some_and(|o|o.len()==2)&&v[REF_SCHEMA]==SCHEMA{v[REF].as_u64().and_then(|n|usize::try_from(n).ok())}else{None}}
fn container_ref(id:usize)->Value{json!({REF:id,REF_SCHEMA:SCHEMA})}
fn container_row(v:&Value)->bool{matches!(v["class"].as_str(),Some(ARRAY|RECORD))}
fn read<'a>(heap:&'a Value,value:&'a Value)->Result<&'a Value>{
 let Some(id)=ref_id(value)else{return Ok(value);};
 let row=rows(heap)?.get(id).ok_or("E_INTEGRITY: original container identity absent")?;
 if !container_row(row){return Err("E_INTEGRITY: original container identity has incompatible heap role".into());}
 let value=&row["fields"]["value"];
 if row["class"]==ARRAY&&!value.is_array()||row["class"]==RECORD&&!value.is_object(){return Err("E_INTEGRITY: original mutable container representation changed class".into());}
 Ok(value)
}
fn resource_index(heap:&Value)->Result<Option<usize>>{
 let mut matches=rows(heap)?.iter().enumerate().filter(|(_,r)|r["class"]==RESOURCE).map(|(i,_)|i);
 let first=matches.next();if matches.next().is_some(){return Err("E_INTEGRITY: duplicate source-owned resource namespace identity".into());}Ok(first)
}
fn resource_store(heap:&Value)->Result<Value>{Ok(resource_index(heap)?.map(|i|heap[i]["fields"]["store"].clone()).unwrap_or(Value::Null))}
fn put_resource(mut heap:Value,store:Value)->Result<Value>{
 if let Some(i)=resource_index(&heap)?{row_mut(&mut heap,i)?["fields"]["store"]=store;}
 else{heap.as_array_mut().ok_or("E_INTEGRITY: original heap rows")?.push(json!({"class":RESOURCE,"fields":{"store":store}}));}
 Ok(heap)
}
fn allocate(mut heap:Value,value:Value)->Result<Value>{
 if ref_id(&value).is_some(){read(&heap,&value)?;return Ok(json!({"heap":heap,"reference":value}));}
 let class=if value.is_array(){ARRAY}else if value.is_object(){RECORD}else{return domain("TypeError","mutable collection alias requires a list or dictionary");};
 let rows=heap.as_array_mut().ok_or("E_INTEGRITY: original heap rows")?;
 let id=rows.len();rows.push(json!({"class":class,"fields":{"value":value}}));Ok(json!({"heap":heap,"reference":container_ref(id)}))
}
fn field_alias(heap:Value,id:usize,field:&str,required:bool)->Result<Value>{
 let value=rows(&heap)?.get(id).and_then(|row|row["fields"].get(field)).cloned().ok_or_else(||Box::new(super::super::source_exception::domain("AttributeError","original collection member is not initialized"))as Box<dyn std::error::Error>)?;
 if !required&&!value.is_array()&&!value.is_object(){return Ok(json!({"heap":heap,"reference":value}));}
 let mut allocation=allocate(heap,value)?;let mut heap=allocation["heap"].take();let reference=allocation["reference"].take();
 row_mut(&mut heap,id)?["fields"][field]=reference.clone();Ok(json!({"heap":heap,"reference":reference}))
}
fn index_alias(heap:Value,outer:Value,index:Value)->Result<Value>{
 let mut data=read(&heap,&outer)?.clone();let selected=if let Some(items)=data.as_array_mut(){let i=index_position(&index,items.len())?;&mut items[i]}else if let Some(fields)=data.as_object_mut(){let key=text(&index,"source dictionary key must be text")?;fields.get_mut(key).ok_or_else(||Box::new(super::super::source_exception::domain("KeyError",key))as Box<dyn std::error::Error>)?}else{let selected=super::index(&data,&index)?;return Ok(json!({"heap":heap,"reference":selected}));};
 if !selected.is_array()&&!selected.is_object(){return Ok(json!({"heap":heap,"reference":selected}));}
 // Preserve the actual nested container identity in its original outer
 // collection, instead of allocating an independent copy of the value.
 let mut captured=allocate(heap,selected.clone())?;let heap=captured["heap"].take();let reference=captured["reference"].take();*selected=reference.clone();let heap=replace(heap,&outer,data)?;Ok(json!({"heap":heap,"reference":reference}))
}
fn replace(mut heap:Value,reference:&Value,value:Value)->Result<Value>{
 let id=ref_id(reference).ok_or("E_INTEGRITY: original mutable collection reference required")?;
 let row=row_mut(&mut heap,id)?;
 if row["class"]==ARRAY&&!value.is_array()||row["class"]==RECORD&&!value.is_object()||!container_row(row){return Err("E_INTEGRITY: original mutable container update changes identity class".into());}
 row["fields"]["value"]=value;Ok(heap)
}
fn field_replace(mut heap:Value,id:usize,field:&str,value:Value)->Result<Value>{
 let current=rows(&heap)?.get(id).and_then(|r|r["fields"].get(field)).cloned().ok_or_else(||Box::new(super::super::source_exception::domain("AttributeError","original mutable member is not initialized"))as Box<dyn std::error::Error>)?;
 if ref_id(&current).is_some(){replace(heap,&current,value)}else{row_mut(&mut heap,id)?["fields"][field]=value;Ok(heap)}
}
fn project(value:&Value,heap:&Value,active:&mut std::collections::BTreeSet<usize>,depth:usize,b:&mut Budget,c:&AtomicBool)->Result<Value>{
 b.charge(1,c)?;if depth>128{return projection("source collection graph exceeds JSON nesting");}
 if let Some(id)=ref_id(value){
  if !active.insert(id){return projection("cyclic source collection identity has no JSON value projection");}
  let actual=read(heap,value)?;
  let out=project(actual,heap,active,depth+1,b,c);active.remove(&id);return out;
 }
 match value{
  Value::Array(a)=>Ok(Value::Array(a.iter().map(|v|project(v,heap,active,depth+1,b,c)).collect::<Result<Vec<_>>>()?)),
  Value::Object(o)=>Ok(Value::Object(o.iter().map(|(k,v)|Ok((k.clone(),project(v,heap,active,depth+1,b,c)?))).collect::<Result<serde_json::Map<_,_>>>()?)),
  _=>Ok(value.clone()),
 }
}
fn state(heap:&Value,id:usize,b:&mut Budget,c:&AtomicBool)->Result<Value>{
 let row=rows(heap)?.get(id).ok_or("E_INTEGRITY: source receiver allocation missing")?;
 if row["class"]==RESOURCE||container_row(row){return Err("E_INTEGRITY: reserved heap metadata is not an original source instance".into());}
 let mut fields=project(&row["fields"],heap,&mut std::collections::BTreeSet::new(),0,b,c)?;
 let store=resource_store(heap)?;if !store.is_null(){fields[STORE]=store;}Ok(fields)
}
fn completion(mut args:Vec<Value>,failed:bool,b:&mut Budget,c:&AtomicBool)->Result<Value>{
 arity(&args,5)?;
 let heap=args.remove(0);let trace=args.remove(0);let result=args.remove(0);let provenance=args.remove(0);let mut entry=args.remove(0);
 let mut trace=trace.as_array().cloned().ok_or("E_INTEGRITY: original source invocation trace")?;
 if !entry.is_null(){
  let receiver=handle(&entry["receiver"])?;entry["after"]=state(&heap,receiver,b,c)?;
  if failed{entry["exception"]=result.clone();entry["result"]=Value::Null;}
  else{entry["result"]=project(&result,&heap,&mut std::collections::BTreeSet::new(),0,b,c)?;}
  trace.push(entry);
 }
 let mut out=json!({"heap":heap,"trace":trace,"result":if failed{Value::Null}else{result.clone()},"returnProvenance":provenance});
 if failed{out["exception"]=result;}
 Ok(out)
}
fn mutable_operation(mut data:Value,action:&str,arguments:&[Value],heap:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value>{
 let mut result=Value::Null;
 if let Some(values)=data.as_array_mut(){
  match action{
   "append"=>{arity(arguments,1)?;values.push(arguments[0].clone());},
   "extend"=>{arity(arguments,1)?;values.extend(sequence(&arguments[0],false,b,c)?);},
   "remove"=>{arity(arguments,1)?;let mut index=None;let expected=project(&arguments[0],heap,&mut std::collections::BTreeSet::new(),0,b,c)?;for(i,v)in values.iter().enumerate(){let actual=project(v,heap,&mut std::collections::BTreeSet::new(),0,b,c)?;if eq(&actual,&expected,b,c)?{index=Some(i);break;}}let Some(i)=index else{return domain("ValueError","list.remove(x): x not in list");};values.remove(i);},
   "insert"=>{arity(arguments,2)?;let n=values.len()as i128;let mut i=integer(&arguments[0],"list index must be integer")?;if i<0{i+=n;}let i=i.clamp(0,n)as usize;values.insert(i,arguments[1].clone());},
   "pop"=>{if arguments.len()>1{return domain("TypeError","list.pop takes at most one argument");}let i=index_position(arguments.first().unwrap_or(&json!(-1)),values.len())?;result=values.remove(i);},
   "clear"=>{arity(arguments,0)?;values.clear();},
   "set"=>{arity(arguments,2)?;let i=index_position(&arguments[0],values.len())?;values[i]=arguments[1].clone();},
   "delete"=>{arity(arguments,1)?;let i=index_position(&arguments[0],values.len())?;values.remove(i);},
   _=>return domain("AttributeError","original list has no admitted mutable operation"),
  }
 }else if let Some(values)=data.as_object_mut(){
  match action{
   "clear"=>{arity(arguments,0)?;values.clear();},
   "get"|"pop"|"setdefault"=>{if !(1..=2).contains(&arguments.len()){return domain("TypeError","dictionary method argument count");}
    let key=text(&arguments[0],"represented mutable dictionary key must be text")?;
    let default=arguments.get(1).cloned().unwrap_or(Value::Null);
    result=match action{
     "get"=>values.get(key).cloned().unwrap_or(default),
     "pop"=>match values.remove(key){Some(value)=>value,None if arguments.len()==2=>default,None=>return domain("KeyError",key)},
     _=>values.entry(key.to_owned()).or_insert(default).clone(),
    };
   },
   "update"=>{arity(arguments,1)?;let other=to_dict(&arguments[0],b,c)?;values.extend(other.as_object().ok_or("E_INTEGRITY: source mapping conversion")?.clone());},
   "set"=>{arity(arguments,2)?;values.insert(text(&arguments[0],"represented mutable dictionary key must be text")?.into(),arguments[1].clone());},
   "delete"=>{arity(arguments,1)?;let key=text(&arguments[0],"represented mutable dictionary key must be text")?;if values.remove(key).is_none(){return domain("KeyError",key);}},
   _=>return domain("AttributeError","original dictionary has no admitted mutable operation"),
  }
 }else{return domain("TypeError","source mutable collection operation requires a list or dictionary");}
 Ok(json!({"value":data,"result":result}))
}
pub(super) fn execute(op:&str,mut args:Vec<Value>,b:&mut Budget,c:&AtomicBool)->Result<Value>{
 match op{
  "shared_resource_get"=>{arity(&args,1)?;resource_store(&args[0])},
  "shared_resource_put"=>{arity(&args,2)?;let heap=args.remove(0);put_resource(heap,args.remove(0))},
  "shared_collection_read"=>{arity(&args,2)?;Ok(read(&args[0],&args[1])?.clone())},
  "shared_collection_project"=>{arity(&args,2)?;project(&args[1],&args[0],&mut std::collections::BTreeSet::new(),0,b,c)},
  "shared_collection_alias"=>{arity(&args,2)?;let heap=args.remove(0);allocate(heap,args.remove(0))},
  "shared_maybe_alias"=>{arity(&args,2)?;let heap=args.remove(0);let value=args.remove(0);if value.is_array()||value.is_object(){allocate(heap,value)}else{Ok(json!({"heap":heap,"reference":value}))}},

  "shared_field_alias"|"shared_field_maybe_alias"=>{arity(&args,3)?;let id=handle(&args[1])?;let field=text(&args[2],"source field name")?.to_owned();field_alias(args.remove(0),id,&field,op=="shared_field_alias")},
  "shared_index_alias"=>{arity(&args,3)?;let heap=args.remove(0);let outer=args.remove(0);let index=args.remove(0);index_alias(heap,outer,index)},
  "shared_collection_replace"=>{arity(&args,3)?;let heap=args.remove(0);let reference=args.remove(0);replace(heap,&reference,args.remove(0))},
  "shared_augmented"=>{arity(&args,3)?;let heap=args.remove(0);let reference=args.remove(0);let value=args.remove(0);if ref_id(&reference).is_some(){Ok(json!({"heap":replace(heap,&reference,value)?,"reference":reference}))}else{Ok(json!({"heap":heap,"reference":value}))}},

  "shared_field_replace"=>{arity(&args,4)?;let id=handle(&args[1])?;let field=text(&args[2],"source field name")?.to_owned();let heap=args.remove(0);field_replace(heap,id,&field,args.remove(2))},
  "shared_collection_apply"=>{arity(&args,4)?;let heap=args.remove(0);let action=text(&args[1],"collection mutation selector")?.to_owned();let arguments=args[2].as_array().cloned().ok_or("E_TYPE: source collection argument sequence")?;mutable_operation(args.remove(0),&action,&arguments,&heap,b,c)},
  "shared_state"=>{arity(&args,2)?;state(&args[0],handle(&args[1])?,b,c)},
  "shared_return"|"shared_failure"=>completion(args,op=="shared_failure",b,c),
  _=>Err("E_TYPE: unknown source shared heap operation".into()),
 }
}
