//! Formal ports described by the source mechanism itself are stronger than
//! sample-derived guesses, particularly for sparse and empty outputs. A
//! generic structural validator independently qualifies every actual example.
use serde_json::{json,Value};use std::collections::BTreeMap;
pub(in super::super) fn scalar(kind:&str)->Value{json!({"kind":kind,"optional":false,"nullable":false})}
pub(in super::super) fn record(fields:BTreeMap<String,Value>)->Value{json!({"kind":"record","fields":fields,"optional":false,"nullable":false})}
pub(in super::super) fn array(item:Value)->Value{json!({"kind":"array","item":item,"optional":false,"nullable":false})}
pub(in super::super) fn contract(input:Value,output:Value)->Value{json!({"schema":"asterion.control.source-typed-ports/1","input":input,"output":output,"basis":"exact original field declarations and source-defined generated output semantics"})}
pub(in super::super) fn valid_shape(shape:&Value,depth:usize)->bool{
 if depth>20||!shape["optional"].is_boolean()||!shape["nullable"].is_boolean(){return false;}
 match shape["kind"].as_str(){Some("record")=>shape["fields"].as_object().is_some_and(|fields|!fields.is_empty()&&fields.len()<=128&&fields.values().all(|v|valid_shape(v,depth+1))),
 Some("array")=>valid_shape(&shape["item"],depth+1),Some("string"|"boolean"|"integer"|"number"|"null")=>true,_=>false}
}
fn matches(shape:&Value,v:&Value,depth:usize)->bool{
 if depth>40{return false;}if v.is_null(){return shape["nullable"]==true||shape["kind"]=="null";}
 match shape["kind"].as_str(){Some("record")=>shape["fields"].as_object().zip(v.as_object()).is_some_and(|(fields,row)|row.keys().all(|k|fields.contains_key(k))&&fields.iter().all(|(k,f)|row.get(k).map(|v|matches(f,v,depth+1)).unwrap_or(f["optional"]==true))),
 Some("array")=>v.as_array().is_some_and(|rows|rows.iter().all(|v|matches(&shape["item"],v,depth+1))),
 Some("string")=>v.is_string(),Some("boolean")=>v.is_boolean(),Some("integer")=>v.as_i64().is_some(),Some("number")=>v.is_number(),_=>false}
}
pub(in super::super) fn qualify(c:&Value,examples:&[&Value],outputs:&[&Value])->Result<Option<(Value,Value)>,String>{
 let ports=if c["typedPorts"].is_object(){&c["typedPorts"]}else{&c["contract"]["typedPorts"]};if ports.is_null(){return Ok(None);}
 if ports["schema"]!="asterion.control.source-typed-ports/1"||!valid_shape(&ports["input"],0)||!valid_shape(&ports["output"],0){return Err("E_TYPE: malformed formal source port declaration".into());}
 if examples.is_empty()||outputs.is_empty()||!examples.iter().all(|v|matches(&ports["input"],v,0))||!outputs.iter().all(|v|matches(&ports["output"],v,0)){return Err("E_EVIDENCE: actual execution contradicts formal source port declaration".into());}
 Ok(Some((ports["input"].clone(),ports["output"].clone())))
}
