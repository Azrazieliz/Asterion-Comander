//! Preserve actual optional source role absence when transferring a native
//! procedure to a new source schema. The original source path may be present
//! or absent; inspect exact raw record keys under pure execution and include
//! a destination record field only when its original current input exists.
//! Explicit null supplied at an existing raw key remains a value.
use super::{esc,sha,R,Port,native_skill,grammar_type};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

fn record_keys(shape:&Value,out:&mut BTreeSet<String>){
 if let Some(fields)=shape["fields"].as_object().filter(|_|shape["kind"]=="record"){out.extend(fields.keys().cloned());}
 if shape["kind"]=="union"{for variant in shape["variants"].as_array().into_iter().flatten(){record_keys(variant,out);}}
}
/// A role is optional whenever any observed original parent branch may
/// omit it. Descend actual record alternatives only; never infer a child
/// path from a scalar/array or an unobserved shape.
pub(super) fn ports(shape:&Value,path:&str,out:&mut Vec<Port>,depth:usize)->R<()>{
 if depth>64{return Err("E_RESOURCE: original optional graph role nesting".into());}
 if shape["kind"]=="supplied-by-upstream"{return Ok(());}
 if !path.is_empty()&&grammar_type(shape).is_some(){out.push(Port{path:path.to_owned(),shape:shape.clone()});}
 let mut keys=BTreeSet::new();record_keys(shape,&mut keys);
 for key in keys{
  let Some(mut child)=native_skill::observed_port_shape(shape,&[key.clone()])else{continue;};
  if native_skill::total_port_shape(shape,&[key.clone()]).is_none()||shape["optional"]==true||shape["nullable"]==true{child["optional"]=json!(true);}
  ports(&child,&format!("{path}/{}",esc(&key)),out,depth+1)?;
 }
 Ok(())
}
fn parts(path:&str)->R<Vec<String>>{
 if path.is_empty(){return Ok(vec![]);}
 let raw=path.strip_prefix('/').ok_or("E_INTEGRITY: exact optional source role pointer")?;
 raw.split('/').map(|part|{let mut result=String::new();let mut chars=part.chars();while let Some(ch)=chars.next(){if ch!='~'{result.push(ch);}else{match chars.next(){Some('0')=>result.push('~'),Some('1')=>result.push('/'),_=>return Err("E_INTEGRITY: original optional graph role pointer escape".into())}}}Ok(result)}).collect()
}
/// Host identity materialization mirrors the pure predicate's record-only
/// raw traversal, including explicit null at the final existing key.
pub(super) fn raw_record_value<'a>(input:&'a Value,path:&str)->R<Option<&'a Value>>{
 let mut value=input;for key in parts(path)?{let Some(next)=value.as_object().and_then(|record|record.get(&key))else{return Ok(None);};value=next;}Ok(Some(value))
}
fn var(n:&str)->Value{json!({"op":"var","name":n})}
fn constant(v:Value)->Value{json!({"op":"const","value":v})}
fn choose(condition:Value,yes:Value,no:Value)->Value{json!({"op":"if","condition":condition,"then":yes,"else":no})}
fn get(value:Value,key:&str)->Value{json!({"op":"get","value":value,"path":format!("/{}",esc(key))})}
fn matched(value:Value,pattern:Value)->Value{get(json!({"op":"match","value":value,"pattern":pattern}),"matched")}
fn has_key(value:Value,key:&str,prefix:&str,depth:usize)->Value{
 let item=format!("{prefix}_key_{depth}");let index=format!("{prefix}_index_{depth}");let acc=format!("{prefix}_present_{depth}");
 json!({"op":"fold","value":{"op":"keys","value":value},"initial":constant(json!(false)),"itemName":item,"indexName":index,"accumulatorName":acc,"body":{"op":"or","items":[var(&acc),matched(var(&item),json!(key))]}})
}
fn present(value:Value,parts:&[String],prefix:&str,depth:usize)->R<Value>{
 let Some((head,tail))=parts.split_first()else{return Ok(constant(json!(true)));};
 if depth>64{return Err("E_RESOURCE: optional source raw role nesting".into());}
 let name=format!("{prefix}_object_{depth}");let candidate=var(&name);
 let deeper=present(get(candidate.clone(),head),tail,prefix,depth+1)?;
 let body=choose(matched(candidate.clone(),json!({"$var":"optional_graph_raw_object","$type":"object"})),choose(has_key(candidate,head,prefix,depth),deeper,constant(json!(false))),constant(json!(false)));
 Ok(json!({"op":"let","bindings":[{"name":name,"value":value}],"body":body}))
}
/// Emit a singleton original record iff the mapped current raw path exists.
/// Guarded input read is lazy; absent/null parent can never trigger get.
pub(super) fn fragment(key:&str,path:&str,original_role:&str)->R<Value>{
 let pin=sha(&json!([original_role,path]).to_string());let prefix=format!("graph_optional_{}",&pin[..16]);
 let parts=parts(path)?;if parts.is_empty(){return Err("E_INTEGRITY: optional mapped graph role requires exact current nested input path".into());}
 let test=present(json!({"op":"input","path":""}),&parts,&prefix,0)?;
 let fields=BTreeMap::from([(key.to_owned(),json!({"op":"input","path":path}))]);
 Ok(choose(test,json!({"op":"record","fields":fields}),constant(json!({}))))
}
pub(super) fn merge_fields(fields:BTreeMap<String,Value>,mut dynamic:Vec<Value>)->Value{
 let base=json!({"op":"record","fields":fields});if dynamic.is_empty(){return base;}dynamic.insert(0,base);
 json!({"op":"merge","replace":true,"args":dynamic})
}
