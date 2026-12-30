//! Execution-local source mutable list and dictionary identities. The same
//! sealed native cell heap carries closure captures and collection identity,
//! but distinct container markers never become lexical-variable addresses.
use super::*;
use std::collections::BTreeSet;
use crate::owned_inference::Budget as LocalBudget;
#[path="native_source_set_algebra.rs"]mod set_algebra;
const SCHEMA:&str="asterion.native.source-container/1";
fn reference(id:u64)->Value{json!({"schema":SCHEMA,"reference":cell_ref(id)})}
fn container_id(value:&Value)->Option<u64>{if value.as_object().is_some_and(|o|o.len()==2)&&value["schema"]==SCHEMA{cell_id(&value["reference"])}else{None}}
fn cell<'a>(m:&'a Machine,value:&Value)->Option<&'a SourceCell>{let id=container_id(value)?;m.source_cells.get(&id).filter(|c|c.container&&c.initialized)}
fn read<'a>(m:&'a Machine,value:&'a Value)->Result<&'a Value,String>{if container_id(value).is_some(){Ok(&cell(m,value).ok_or("E_INTEGRITY: original mutable container is unavailable")?.value)}else{Ok(value)}}
fn reserve(b:&mut LocalBudget,value:&Value,c:&AtomicBool)->Result<(),String>{let bytes=value_bytes(value);b.reserve(bytes).map_err(|e|e.to_string())?;b.charge(bytes.div_ceil(32).max(1),c).map_err(|e|e.to_string())}
pub(super) fn allocate(m:&mut Machine,value:Value,order:Option<Vec<String>>,memory:u64)->Result<Value,String>{
 if !value.is_array()&&!value.is_object(){return Err(source_cell_error("TypeError","source mutable identity requires list or dictionary"));}
 let cell=SourceCell{initialized:true,value,container:true,container_set:false,container_order:order,container_version:0};if live_bytes(m).saturating_add(cell_bytes(&cell)).saturating_add(256)>memory{return Err("E_RESOURCE: native source mutable collection requires memory".into());}
 let id=m.next_source_cell;m.next_source_cell=id.checked_add(1).ok_or("E_RESOURCE: source mutable identity counter")?;m.source_cells.insert(id,cell);Ok(reference(id))
}
fn project(m:&Machine,value:&Value,active:&mut BTreeSet<u64>,b:&mut LocalBudget,c:&AtomicBool,depth:usize)->Result<Value,String>{
 if depth>128{return Err("E_RESOURCE: source mutable projection nesting".into());}b.charge(1,c).map_err(|e|e.to_string())?;
 if let Some(id)=container_id(value){if cell(m,value).is_some_and(|v|v.container_set){return Err("E_UNSUPPORTED: Python set requires a distinct external source value projection".into());}if !active.insert(id){return Err(source_cell_error("ValueError","circular source value cannot be projected as JSON"));}let projected=project(m,read(m,value)?,active,b,c,depth+1);active.remove(&id);return projected;}
 if value["schema"].as_str().is_some_and(|schema|matches!(schema,"asterion.native.source-cell/1"|"asterion.native.source-closure/1"|"asterion.native.source-coroutine/1"|"asterion.native.source-task/1"|"asterion.native.source-task-group/1"|"asterion.native.source-generator/1"|"asterion.native.source-async-generator/1"|"asterion.native.source-sync-iterator/1"|"asterion.native.source-context/1"|"asterion.native.source-async-context/1")){return Err("E_UNSUPPORTED: a live source callable/iterator/task cannot be serialized outside its owning execution; an original consuming source call is required".into());}
 match value{Value::Array(a)=>{b.reserve((a.len()as u64).saturating_mul(64)).map_err(|e|e.to_string())?;Ok(Value::Array(a.iter().map(|v|project(m,v,active,b,c,depth+1)).collect::<Result<Vec<_>,_>>()?))},Value::Object(o)=>{b.reserve(o.keys().map(|k|128u64.saturating_add(k.len()as u64)).sum()).map_err(|e|e.to_string())?;Ok(Value::Object(o.iter().map(|(k,v)|Ok((k.clone(),project(m,v,active,b,c,depth+1)?))).collect::<Result<serde_json::Map<_,_>,String>>()?))},_=>{reserve(b,value,c)?;Ok(value.clone())}}
}
fn import(m:&mut Machine,value:&Value,memory:u64,b:&mut LocalBudget,c:&AtomicBool,depth:usize)->Result<Value,String>{
 if depth>128{return Err("E_RESOURCE: imported source mutable nesting".into());}b.charge(1,c).map_err(|e|e.to_string())?;if cell(m,value).is_some(){return Ok(value.clone());}
 match value{Value::Array(a)=>{let mut items=vec![];for v in a{items.push(import(m,v,memory,b,c,depth+1)?);}allocate(m,Value::Array(items),None,memory)},Value::Object(o)=>{let mut fields=serde_json::Map::new();for(k,v)in o{fields.insert(k.clone(),import(m,v,memory,b,c,depth+1)?);}allocate(m,Value::Object(fields),None,memory)},_=>{reserve(b,value,c)?;Ok(value.clone())}}
}
fn set_rows<'a>(m:&'a Machine,target:&'a Value)->Result<&'a[Value],String>{let x=cell(m,target).filter(|c|c.container_set).ok_or_else(||source_cell_error("TypeError","source set operand required"))?;x.value.as_array().map(Vec::as_slice).ok_or_else(||"E_INTEGRITY: native set storage".into())}
fn is_set(m:&Machine,target:&Value)->bool{cell(m,target).is_some_and(|c|c.container_set)}
fn allocate_set(m:&mut Machine,rows:Vec<Value>,memory:u64)->Result<Value,String>{let value=allocate(m,Value::Array(rows),None,memory)?;let id=container_id(&value).ok_or("E_INTEGRITY: new native set identity")?;m.source_cells.get_mut(&id).ok_or("E_INTEGRITY: native set allocation")?.container_set=true;Ok(value)}
fn construct_set(m:&mut Machine,target:&Value,memory:u64,b:&mut LocalBudget,c:&AtomicBool)->Result<Value,String>{let sequence=iterable(m,target,true,b,c)?;let rows=set_algebra::normalize(sequence.as_array().ok_or("E_INTEGRITY: native set iterable")?,b,c)?;allocate_set(m,rows,memory)}
fn set_method(m:&mut Machine,target:&Value,action:&str,args:&[Value],memory:u64,b:&mut LocalBudget,c:&AtomicBool)->Result<Value,String>{
 let mut rows=set_rows(m,target)?.to_vec();let id=container_id(target).ok_or("E_INTEGRITY: set identity")?;
 let mut changed=false;let mut retval=Value::Null;
 match action{
  "copy"=>{if !args.is_empty(){return Err(source_cell_error("TypeError","set.copy takes no arguments"));}return allocate_set(m,rows,memory)},
  "add"|"discard"|"remove"=>{let [value]=args else{return Err(source_cell_error("TypeError","set element method requires one argument"))};let exists=set_algebra::contains(&rows,value,b,c)?;if action=="add"&&!exists{rows.push(value.clone());changed=true;}else if action!="add"&&exists{rows=set_algebra::algebra(&rows,&[value.clone()],"Sub",b,c)?;changed=true;}else if action=="remove"&&!exists{return Err(source_cell_error("KeyError","set element not present"));}},
  "clear"=>{if !args.is_empty(){return Err(source_cell_error("TypeError","set.clear takes no arguments"));}rows.clear();changed=true;},
  "pop"=>{if !args.is_empty(){return Err(source_cell_error("TypeError","set.pop takes no arguments"));}retval=rows.pop().ok_or_else(||source_cell_error("KeyError","pop from an empty set"))?;changed=true;},
  "issubset"|"issuperset"|"isdisjoint"=>{let [other]=args else{return Err(source_cell_error("TypeError","set relation requires one iterable"))};let seq=iterable(m,other,true,b,c)?;let rows_other=set_algebra::normalize(seq.as_array().ok_or("E_INTEGRITY: set relation iterable")?,b,c)?;return Ok(json!(set_algebra::relation(&rows,&rows_other,match action{"issubset"=>"LtE","issuperset"=>"GtE",_=>"Disjoint"},b,c)?));},
  "union"|"intersection"|"difference"|"symmetric_difference"|"update"|"intersection_update"|"difference_update"|"symmetric_difference_update"=>{
   if action.starts_with("symmetric")&&args.len()!=1{return Err(source_cell_error("TypeError","symmetric difference requires one iterable"));}
   let operator=if action.starts_with("intersection"){"BitAnd"}else if action.starts_with("symmetric"){"BitXor"}else if action.starts_with("difference"){"Sub"}else{"BitOr"};
   for other in args{let seq=iterable(m,other,true,b,c)?;let values=set_algebra::normalize(seq.as_array().ok_or("E_INTEGRITY: set algebra iterable")?,b,c)?;rows=set_algebra::algebra(&rows,&values,operator,b,c)?;}
   if action=="update"||action.ends_with("_update"){changed=true;}else{return allocate_set(m,rows,memory)}
  },
  _=>return Err(source_cell_error("AttributeError","set has no admitted requested method")),
 }
 if changed{replace(m,id,Value::Array(rows),None,memory)?;}Ok(retval)
}
fn dict_parts(m:&Machine,value:&Value)->Result<(serde_json::Map<String,Value>,Option<Vec<String>>),String>{let data=read(m,value)?.as_object().ok_or_else(||source_cell_error("TypeError","dictionary expansion requires a mapping"))?.clone();let order=cell(m,value).and_then(|c|c.container_order.clone());Ok((data,order))}
fn dictionary(m:&mut Machine,items:&Value,memory:u64,b:&mut LocalBudget,c:&AtomicBool)->Result<Value,String>{
 let mut data=serde_json::Map::new();let mut order=Some(vec![]);
 for item in items.as_array().ok_or("E_TYPE: source dictionary ordered operands")?{b.charge(1,c).map_err(|e|e.to_string())?;
  if let Some(spread)=item.get("spread"){let(fields,keys)=dict_parts(m,spread)?;if let (Some(prior),Some(keys))=(&mut order,keys){for key in keys{if !data.contains_key(&key){prior.push(key);}}}else{order=None;}data.extend(fields);}
  else{let key=item["key"].as_str().ok_or_else(||source_cell_error("TypeError","represented dictionary key must be text"))?.to_owned();if !data.contains_key(&key){if let Some(order)=order.as_mut(){order.push(key.clone());}}data.insert(key,item["value"].clone());}
 }
 allocate(m,Value::Object(data),order,memory)
}
fn actual_order(m:&Machine,target:&Value)->Result<Vec<String>,String>{let data=read(m,target)?;if !data.is_object(){return Err(source_cell_error("TypeError","source dictionary view requires mapping"));}cell(m,target).and_then(|c|c.container_order.clone()).ok_or("E_UNSUPPORTED: dictionary insertion order was not established by original source data".into())}
fn iterable(m:&Machine,target:&Value,unordered:bool,b:&mut LocalBudget,c:&AtomicBool)->Result<Value,String>{let value=read(m,target)?;if is_set(m,target){reserve(b,value,c)?;return Ok(value.clone());}if value.is_object()&&!unordered{return Ok(json!(actual_order(m,target)?));}native_program::source_values::execute("sequence",vec![value.clone(),json!(unordered)],b,c).map_err(|e|e.to_string())}
fn replace(m:&mut Machine,id:u64,value:Value,order:Option<Vec<String>>,memory:u64)->Result<(),String>{
 let prior=m.source_cells.get(&id).ok_or("E_INTEGRITY: source mutable container missing")?;
 if !prior.container||prior.value.is_array()!=value.is_array()||prior.value.is_object()!=value.is_object(){return Err("E_INTEGRITY: source mutable container identity kind changed".into());}
 let changed=prior.container_set&&prior.value!=value||prior.value.as_object().zip(value.as_object()).is_some_and(|(a,z)|a.keys().ne(z.keys()))||prior.container_order!=order;
 let version=if changed{prior.container_version.checked_add(1).ok_or("E_RESOURCE: source collection structural revision")?}else{prior.container_version};
 let replacement=SourceCell{initialized:true,value,container:true,container_set:prior.container_set,container_order:order,container_version:version};if live_bytes(m).saturating_sub(cell_bytes(prior)).saturating_add(cell_bytes(&replacement))>memory{return Err("E_RESOURCE: source mutable replacement requires memory".into());}m.source_cells.insert(id,replacement);Ok(())
}
fn updated_order(prior:&SourceCell,next:&Value,action:&str,added_order:Option<Vec<String>>)->Option<Vec<String>>{
 let old=prior.value.as_object()?;let new=next.as_object()?;if action=="clear"||new.is_empty(){return Some(vec![]);}let mut order=prior.container_order.clone()?;order.retain(|key|new.contains_key(key));let added=new.keys().filter(|k|!old.contains_key(*k)).cloned().collect::<BTreeSet<_>>();
 if added.len()<=1{order.extend(added);return Some(order);}let actual=added_order?;for key in actual{if added.contains(&key)&&!order.contains(&key){order.push(key);}}if order.len()!=new.len(){return None;}Some(order)
}
fn mutate(m:&mut Machine,target:&Value,action:&str,arguments:&[Value],memory:u64,b:&mut LocalBudget,c:&AtomicBool)->Result<Value,String>{
 let id=container_id(target).ok_or_else(||source_cell_error("TypeError","source mutable operation requires original list or dictionary identity"))?;let prior=cell(m,target).ok_or("E_INTEGRITY: source mutable receiver unavailable")?.clone();let mut args=arguments.to_vec();let mut order_input=None;
 if matches!(action,"extend"|"update")&&args.len()==1{order_input=cell(m,&args[0]).and_then(|c|c.container_order.clone());let mut input=read(m,&args[0])?.clone();if action=="update"&&input.is_array(){let rows=input.as_array().unwrap().iter().map(|row|read(m,row).map(Value::clone)).collect::<Result<Vec<_>,_>>()?;order_input=Some(rows.iter().filter_map(|row|row[0].as_str().map(str::to_owned)).collect());input=Value::Array(rows);}args[0]=input;}
 if action=="slice_set"&&args.len()==4{args[3]=iterable(m,&args[3],false,b,c)?;}
 let (projected,projected_args)=if matches!(action,"remove"|"sort"){(project(m,&prior.value,&mut BTreeSet::new(),b,c,0)?,args.iter().map(|v|project(m,v,&mut BTreeSet::new(),b,c,0)).collect::<Result<Vec<_>,_>>()?)}else{(Value::Null,vec![])};
 reserve(b,&prior.value,c)?;let transition=native_program::source_values::mutable_transition(prior.value.clone(),action,&args,&projected,&projected_args,b,c).map_err(|e|e.to_string())?;
 let value=transition["value"].clone();let order=updated_order(&prior,&value,action,order_input);if action!="get"{replace(m,id,value,order,memory)?;}Ok(transition["result"].clone())
}
fn binary(m:&mut Machine,left:&Value,right:&Value,operator:&str,inplace:bool,memory:u64,b:&mut LocalBudget,c:&AtomicBool)->Result<Value,String>{
 if is_set(m,left)||is_set(m,right){if !is_set(m,left)||!is_set(m,right){return Err(source_cell_error("TypeError","set binary operators require two set operands"));}let rows=set_algebra::algebra(set_rows(m,left)?,set_rows(m,right)?,operator,b,c)?;if inplace{let id=container_id(left).ok_or("E_INTEGRITY: in-place set identity")?;replace(m,id,Value::Array(rows),None,memory)?;return Ok(left.clone());}return allocate_set(m,rows,memory);}
 let a=read(m,left)?.clone();let z=read(m,right)?.clone();let left_cell=cell(m,left).cloned();let right_cell=cell(m,right).cloned();
 if inplace{if let Some(prior)=left_cell.as_ref(){
  if prior.value.is_array()&&operator=="Add"{let values=iterable(m,right,false,b,c)?;mutate(m,left,"extend",&[values],memory,b,c)?;return Ok(left.clone());}
  if prior.value.is_object()&&operator=="BitOr"{mutate(m,left,"update",&[right.clone()],memory,b,c)?;return Ok(left.clone());}
  if prior.value.is_array()&&operator=="Mult"{let result=native_program::source_values::execute("binary.Mult",vec![a,z],b,c).map_err(|e|e.to_string())?;let id=container_id(left).ok_or("E_INTEGRITY: source in-place list identity")?;replace(m,id,result,None,memory)?;return Ok(left.clone());}
 }}
 if operator=="Add"&&a.is_array()&&z.is_array()&&left_cell.is_some()!=right_cell.is_some(){return Err(source_cell_error("TypeError","cannot concatenate list and tuple or another sequence type"));}
 let result=native_program::source_values::execute(&format!("binary.{operator}"),vec![a,z],b,c).map_err(|e|e.to_string())?;
 if result.is_array()&&(left_cell.is_some()||right_cell.is_some()){return allocate(m,result,None,memory);}
 if result.is_object()&&(left_cell.is_some()||right_cell.is_some()){
  let order=left_cell.as_ref().and_then(|a|a.container_order.clone()).zip(right_cell.as_ref().and_then(|z|z.container_order.clone())).map(|(mut a,z)|{for k in z{if !a.contains(&k){a.push(k);}}a});return allocate(m,result,order,memory);
 }Ok(result)
}
/// Equality respects internal source type/identity even when a nested value
/// is not externally serializable. In particular a list and a tuple are not
/// equal, and distinct sets can occur inside mutable sequences or mappings.
fn source_equal(m:&Machine,a:&Value,z:&Value,active:&mut BTreeSet<(u64,u64)>,b:&mut LocalBudget,c:&AtomicBool,depth:usize)->Result<bool,String>{
 if depth>128{return Err("E_RESOURCE: native source equality nesting".into());}b.charge(1,c).map_err(|e|e.to_string())?;
 let aid=container_id(a);let zid=container_id(z);if aid.is_some()&&aid==zid{return Ok(true)}
 // A native retained callable/task descriptor is not an ordinary dictionary
 // and cannot acquire equality merely from matching serialized fields.
 let opaque=|v:&Value,id:Option<u64>|id.is_none()&&v["schema"].as_str().is_some_and(|s|matches!(s,"asterion.native.source-cell/1"|"asterion.native.source-closure/1"|"asterion.native.source-coroutine/1"|"asterion.native.source-task/1"|"asterion.native.source-task-group/1"|"asterion.native.source-container-iterator/1"));
 if opaque(a,aid)||opaque(z,zid){return Err("E_UNSUPPORTED: opaque source callable or task equality requires original identity evidence".into());}
 let pair=aid.zip(zid);
 if pair.is_some_and(|p|!active.insert(p)){return Err("E_UNSUPPORTED: distinct cyclic source equality is not represented".into())}
 let result=(||->Result<bool,String>{
  if is_set(m,a)||is_set(m,z){return if is_set(m,a)&&is_set(m,z){set_algebra::relation(set_rows(m,a)?,set_rows(m,z)?,"Eq",b,c)}else{Ok(false)}}
  let av=read(m,a)?;let zv=read(m,z)?;
  match(av,zv){
   (Value::Array(a),Value::Array(z))=>{if aid.is_some()!=zid.is_some()||a.len()!=z.len(){return Ok(false)}for(v,w)in a.iter().zip(z){if !source_equal(m,v,w,active,b,c,depth+1)?{return Ok(false)}}Ok(true)},
   (Value::Object(a),Value::Object(z))=>{if a.len()!=z.len(){return Ok(false)}for(k,v)in a{let Some(w)=z.get(k)else{return Ok(false)};if !source_equal(m,v,w,active,b,c,depth+1)?{return Ok(false)}}Ok(true)},
   _=>Ok(native_program::source_values::execute("compare.Eq",vec![av.clone(),zv.clone()],b,c).map_err(|e|e.to_string())?==true),
  }
 })();if let Some(pair)=pair{active.remove(&pair);}result
}
fn method(m:&mut Machine,target:&Value,action:&str,args:&[Value],memory:u64,b:&mut LocalBudget,c:&AtomicBool)->Result<Value,String>{
 if action=="__source_update"{let [positional,named,has_keywords]=args else{return Err("E_TYPE: internal source update operand shape".into())};let positional=positional.as_array().ok_or("E_TYPE: source update positional operands")?;
  if is_set(m,target){if has_keywords==true{return Err(source_cell_error("TypeError","set.update does not accept keyword arguments"));}return set_method(m,target,"update",positional,memory,b,c);}
  if positional.len()>1{return Err(source_cell_error("TypeError","dictionary update accepts at most one positional argument"));}if let Some(value)=positional.first(){mutate(m,target,"update",&[value.clone()],memory,b,c)?;}return mutate(m,target,"update",&[named.clone()],memory,b,c);
 }
 if action=="__source_set_construct"{if !args.is_empty(){return Err("E_TYPE: internal source set constructor operands".into())}return construct_set(m,target,memory,b,c);}
 if action=="__source_length"{if !args.is_empty(){return Err("E_TYPE: internal source length operands".into())}return native_program::source_values::execute("length",vec![read(m,target)?.clone()],b,c).map_err(|e|e.to_string());}
 if action=="__source_truth"{if !args.is_empty(){return Err("E_TYPE: internal source truth operands".into())}let v=read(m,target)?;return Ok(json!(match v{Value::Null=>false,Value::Bool(v)=>*v,Value::Number(n)=>n.as_f64().is_some_and(|v|v!=0.),Value::String(v)=>!v.is_empty(),Value::Array(v)=>!v.is_empty(),Value::Object(v)=>!v.is_empty()}));}
 if action=="__source_index"{if is_set(m,target){return Err(source_cell_error("TypeError","set object is not subscriptable"));}let [key]=args else{return Err("E_TYPE: internal source index operands".into())};return native_program::source_values::execute("index",vec![read(m,target)?.clone(),key.clone()],b,c).map_err(|e|e.to_string());}
 if is_set(m,target){return set_method(m,target,action,args,memory,b,c);}
 if action=="replace_all"{let id=container_id(target).ok_or_else(||source_cell_error("TypeError","source list replacement requires original list identity"))?;let value=args.first().ok_or("E_TYPE: source list replacement values")?;let data=read(m,value)?.clone();if !data.is_array(){return Err(source_cell_error("TypeError","source list replacement requires sequence"));}replace(m,id,data,None,memory)?;return Ok(Value::Null);}
 if matches!(action,"append"|"extend"|"insert"|"pop"|"remove"|"reverse"|"sort"|"clear"|"setdefault"|"update"|"set"|"delete"|"slice_set"|"slice_delete"){return mutate(m,target,action,args,memory,b,c);}
 let data=read(m,target)?.clone();
 if action=="copy"&&cell(m,target).is_some(){let order=cell(m,target).and_then(|c|c.container_order.clone());return allocate(m,data,order,memory);}
 if matches!(action,"keys"|"values"|"items"){let order=actual_order(m,target)?;let mut result=vec![];for key in order{b.charge(1,c).map_err(|e|e.to_string())?;let value=data.get(&key).ok_or("E_INTEGRITY: source dictionary view key")?;result.push(match action{"keys"=>json!(key),"values"=>value.clone(),_=>json!([key,value])});}return Ok(json!(result));}
 if action=="popitem"{let order=actual_order(m,target)?;let Some(key)=order.last()else{return Err(source_cell_error("KeyError","popitem(): dictionary is empty"));};let value=mutate(m,target,"pop",&[json!(key)],memory,b,c)?;return Ok(json!([key,value]));}
 if matches!(action,"count"|"index")&&data.is_array(){let actual=project(m,&data,&mut BTreeSet::new(),b,c,0)?;let args=args.iter().map(|v|project(m,v,&mut BTreeSet::new(),b,c,0)).collect::<Result<Vec<_>,_>>()?;let mut values=vec![actual];values.extend(args);return native_program::source_values::execute(&format!("method.{action}"),values,b,c).map_err(|e|e.to_string());}
 let mut values=vec![data];values.extend_from_slice(args);native_program::source_values::execute(&format!("method.{action}"),values,b,c).map_err(|e|e.to_string())
}
const ITERATOR:&str="asterion.native.source-container-iterator/1";
fn iterator(m:&Machine,target:&Value,b:&mut LocalBudget,c:&AtomicBool)->Result<Value,String>{
 if let Some(cell)=cell(m,target){if cell.container_set{return Ok(json!({"schema":ITERATOR,"kind":"set","source":target,"version":cell.container_version}));}if cell.value.is_array(){return Ok(json!({"schema":ITERATOR,"kind":"list","source":target}));}return Ok(json!({"schema":ITERATOR,"kind":"dictionary","source":target,"version":cell.container_version,"keys":actual_order(m,target)?}));}
 Ok(json!({"schema":ITERATOR,"kind":"snapshot","items":iterable(m,target,false,b,c)?}))
}
fn next(m:&Machine,iterator:&Value,index:&Value)->Result<Value,String>{
 if iterator["schema"]!=ITERATOR{return Err("E_INTEGRITY: source collection iterator identity".into());}let i=usize::try_from(index.as_u64().ok_or("E_TYPE: source collection iterator cursor")?).map_err(|_|"E_LIMIT: source iterator cursor")?;
 let item=match iterator["kind"].as_str(){Some("list")=>read(m,&iterator["source"])?.as_array().and_then(|a|a.get(i)),Some("set")=>{let cell=cell(m,&iterator["source"]).filter(|v|v.container_set).ok_or("E_INTEGRITY: native set iterator receiver")?;if iterator["version"]!=cell.container_version{return Err(source_cell_error("RuntimeError","set changed during iteration"));}cell.value.as_array().and_then(|a|a.get(i))},Some("dictionary")=>{let cell=cell(m,&iterator["source"]).ok_or("E_INTEGRITY: source dictionary iterator receiver")?;if iterator["version"].as_u64()!=Some(cell.container_version){return Err(source_cell_error("RuntimeError","dictionary changed during iteration"));}iterator["keys"].as_array().and_then(|a|a.get(i))},Some("snapshot")=>iterator["items"].as_array().and_then(|a|a.get(i)),_=>return Err("E_INTEGRITY: source iterator kind".into())};Ok(match item{Some(value)=>json!({"done":false,"item":value}),None=>json!({"done":true,"item":Value::Null})})
}
pub(super) fn execute(m:&mut Machine,expression:&Value,work:u64,memory:u64,c:&AtomicBool)->(Result<Value,String>,u64){
 let mut b=LocalBudget::new(memory.saturating_sub(live_bytes(m)).max(1024),work);let first=m.next_source_cell;
 let result=(||->Result<Value,String>{
  let op=expression["op"].as_str().ok_or("E_TYPE: native source mutable operation")?;let operand=&expression["value"]["value"];let replacement=&expression["replacement"]["value"];b.charge(1,c).map_err(|e|e.to_string())?;
  match op{
   "source.container.new"=>{reserve(&mut b,operand,c)?;allocate(m,operand.clone(),None,memory)},
   "source.container.dictionary"=>dictionary(m,operand,memory,&mut b,c),
   "source.container.construct_dict"=>{let mut input=read(m,operand)?.clone();if let Some(rows)=input.as_array(){input=Value::Array(rows.iter().map(|row|read(m,row).map(Value::clone)).collect::<Result<Vec<_>,_>>()?);}let order=if let Some(source)=cell(m,operand){if source.value.is_object(){source.container_order.clone()}else{input.as_array().map(|rows|{let mut out=vec![];for row in rows{if let Some(key)=row[0].as_str(){if !out.iter().any(|k|k==key){out.push(key.to_owned());}}}out})}}else{input.as_array().map(|rows|{let mut out=vec![];for row in rows{if let Some(key)=row[0].as_str(){if !out.iter().any(|k|k==key){out.push(key.to_owned());}}}out})};let result=native_program::source_values::execute("dict",vec![input],&mut b,c).map_err(|e|e.to_string())?;allocate(m,result,order,memory)},
   "source.container.default"=>{let identity=expression["identity"].as_str().ok_or("E_TYPE: original source definition-time default identity")?;if let Some(value)=m.source_defaults.get(identity){return Ok(value.clone());}let value=import(m,operand,memory,&mut b,c,0)?;if live_bytes(m).saturating_add(value_bytes(&value)).saturating_add(identity.len()as u64+128)>memory{return Err("E_RESOURCE: source definition-time default retention".into());}m.source_defaults.insert(identity.into(),value.clone());Ok(value)},
   "source.container.import"=>import(m,operand,memory,&mut b,c,0),
   "source.container.read"=>{if is_set(m,operand){return Err("E_UNSUPPORTED: set must retain its typed source identity, not a projected JSON list".into());}let value=read(m,operand)?;reserve(&mut b,value,c)?;Ok(value.clone())},
   "source.container.project"=>project(m,operand,&mut BTreeSet::new(),&mut b,c,0),
   "source.container.binary"|"source.container.augment"=>binary(m,operand,replacement,expression["operator"].as_str().ok_or("E_TYPE: source container binary selector")?,op=="source.container.augment",memory,&mut b,c),
   "source.container.method"=>method(m,operand,expression["method"].as_str().ok_or("E_TYPE: source container method selector")?,expression["arguments"]["value"].as_array().ok_or("E_TYPE: source container method operands")?,memory,&mut b,c),
   "source.container.iterable"=>iterable(m,operand,expression["unordered"]==true,&mut b,c),
   "source.container.iterator"=>iterator(m,operand,&mut b,c),
   "source.container.next"=>next(m,operand,replacement),
   "source.container.kind"=>{let kind=if let Some(cell)=cell(m,operand){if cell.container_set{"set"}else if cell.value.is_array(){"list"}else{"dict"}}else{match operand{Value::Array(_)=>"tuple",Value::Null=>"NoneType",Value::Bool(_)=>"bool",Value::String(_)=>"str",Value::Number(n)=>if n.is_i64()||n.is_u64(){"int"}else{"float"},Value::Object(o)=>match o.get("schema").and_then(Value::as_str){Some("asterion.native.source-closure/1")=>"function",Some("asterion.native.source-coroutine/1")=>"coroutine",Some("asterion.native.source-async-generator/1")=>"async_generator",Some("asterion.native.source-generator/1")=>"generator",Some("asterion.native.source-sync-iterator/1")=>"iterator",Some("asterion.native.source-task/1")=>"Task",Some("asterion.native.source-task-group/1")=>"Future",_=>"dict"}}};Ok(json!(kind))},
   "source.container.compare"=>{
    let operator=expression["operator"].as_str().ok_or("E_TYPE: source container comparison selector")?;
    if matches!(operator,"Eq"|"NotEq"){let yes=source_equal(m,operand,replacement,&mut BTreeSet::new(),&mut b,c,0)?;return Ok(json!(if operator=="Eq"{yes}else{!yes}));}
    if matches!(operator,"In"|"NotIn")&&!is_set(m,replacement){if let Some(values)=read(m,replacement)?.as_array(){let mut found=false;for value in values{if source_equal(m,operand,value,&mut BTreeSet::new(),&mut b,c,0)?{found=true;break;}}return Ok(json!(if operator=="In"{found}else{!found}));}}
    if is_set(m,replacement)&&matches!(operator,"In"|"NotIn"){let yes=set_algebra::contains(set_rows(m,replacement)?,operand,&mut b,c)?;return Ok(json!(if operator=="In"{yes}else{!yes}));}
    if is_set(m,operand)||is_set(m,replacement){if matches!(operator,"In"|"NotIn"){return Err(source_cell_error("TypeError","set containment operand is outside the hashable source profile"));}if is_set(m,operand)&&is_set(m,replacement){return Ok(json!(set_algebra::relation(set_rows(m,operand)?,set_rows(m,replacement)?,operator,&mut b,c)?));}return match operator{"Eq"=>Ok(json!(false)),"NotEq"=>Ok(json!(true)),_=>Err(source_cell_error("TypeError","set ordering requires another set"))};}
    let same=container_id(operand).is_some()&&container_id(operand)==container_id(replacement);
    if same&&matches!(operator,"Eq"|"NotEq"){Ok(json!(operator=="Eq"))}else if matches!(operator,"In"|"NotIn")&&cell(m,replacement).is_some_and(|c|c.value.is_array()){
     let values=read(m,replacement)?.as_array().ok_or("E_INTEGRITY: source containment sequence")?;let mut found=false;for value in values{b.charge(1,c).map_err(|e|e.to_string())?;if container_id(operand).is_some()&&container_id(operand)==container_id(value){found=true;break;}let a=project(m,operand,&mut BTreeSet::new(),&mut b,c,0)?;let z=project(m,value,&mut BTreeSet::new(),&mut b,c,0)?;if native_program::source_values::execute("compare.Eq",vec![a,z],&mut b,c).map_err(|e|e.to_string())?==true{found=true;break;}}Ok(json!(if operator=="In"{found}else{!found}))
    }else{let a=project(m,operand,&mut BTreeSet::new(),&mut b,c,0)?;let z=project(m,replacement,&mut BTreeSet::new(),&mut b,c,0)?;native_program::source_values::execute(&format!("compare.{operator}"),vec![a,z],&mut b,c).map_err(|e|e.to_string())}
   },
   "source.container.same"=>{let a=container_id(operand);let z=container_id(replacement);let task_a=if matches!(operand["schema"].as_str(),Some("asterion.native.source-task/1"|"asterion.native.source-task-group/1"|"asterion.native.source-async-generator/1"|"asterion.native.source-generator/1")){operand["id"].as_u64()}else{None};let task_z=if matches!(replacement["schema"].as_str(),Some("asterion.native.source-task/1"|"asterion.native.source-task-group/1"|"asterion.native.source-async-generator/1"|"asterion.native.source-generator/1")){replacement["id"].as_u64()}else{None};let iterator_a=if operand["schema"]=="asterion.native.source-sync-iterator/1"{cell_id(&operand["cell"])}else{None};let iterator_z=if replacement["schema"]=="asterion.native.source-sync-iterator/1"{cell_id(&replacement["cell"])}else{None};if task_a.is_some()||task_z.is_some(){Ok(json!(task_a.is_some()&&task_a==task_z))}else if iterator_a.is_some()||iterator_z.is_some(){Ok(json!(iterator_a.is_some()&&iterator_a==iterator_z))}else if a.is_some()||z.is_some(){Ok(json!(a.is_some()&&a==z))}else if operand.is_null()||replacement.is_null(){Ok(json!(operand.is_null()&&replacement.is_null()))}else{Err("E_UNSUPPORTED: identity of immutable scalar/tuple is not represented".into())}},
   "source.container.slice"=>{if is_set(m,operand){return Err(source_cell_error("TypeError","set object is not subscriptable"));}let mut args=vec![read(m,operand)?.clone()];args.extend(expression["arguments"]["value"].as_array().ok_or("E_TYPE: source slice operands")?.clone());let result=native_program::source_values::execute("slice",args,&mut b,c).map_err(|e|e.to_string())?;if cell(m,operand).is_some()&&result.is_array(){allocate(m,result,None,memory)}else{Ok(result)}},
   _=>Err("E_CONTINUATION: unknown native source mutable operation".into())
  }
 })();if result.is_err(){m.source_cells.retain(|id,_|*id<first);m.next_source_cell=first;}(result,b.work)
}
