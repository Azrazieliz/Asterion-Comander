//! Lower exact observed source contracts into pure executable guards. A
//! reusable optional-record port must be called with a genuinely admitted
//! record, not a generic object accepted only because the current source
//! happens to ignore a wrong key. Presence and null are distinct, and original
//! key identity uses raw structural matching rather than text normalization.
use super::*;
fn constant(v:Value)->Value{json!({"op":"const","value":v})}
fn variable(n:&str)->Value{json!({"op":"var","name":n})}
fn get(v:Value,key:&str)->Value{json!({"op":"get","value":v,"path":format!("/{}",escape(key))})}
fn matched(value:Value,pattern:Value)->Value{get(json!({"op":"match","value":value,"pattern":pattern}),"matched")}
fn typ(value:Value,name:&str)->Value{matched(value,json!({"$var":"observed_type","$type":name}))}
fn conjunction(rows:Vec<Value>)->Value{if rows.is_empty(){constant(json!(true))}else{json!({"op":"and","items":rows})}}
fn disjunction(rows:Vec<Value>)->Value{if rows.is_empty(){constant(json!(false))}else{json!({"op":"or","items":rows})}}
fn choose(condition:Value,yes:Value,no:Value)->Value{json!({"op":"if","condition":condition,"then":yes,"else":no})}
fn binding(name:&str,value:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":name,"value":value}],"body":body})}
fn compare(operator:&str,a:Value,b:Value)->Value{json!({"op":"compare","operator":operator,"args":[a,b]})}
struct Lower{prefix:String,next:usize}
impl Lower{
 fn name(&mut self,role:&str)->String{let name=format!("{}_{}_{}",self.prefix,role,self.next);self.next+=1;name}
 fn fold(&mut self,values:Value,initial:bool,item:&str,acc:&str,body:Value)->Value{json!({"op":"fold","value":values,"initial":constant(json!(initial)),"itemName":item,"indexName":self.name("index"),"accumulatorName":acc,"body":body})}
 fn some_key(&mut self,keys:Value,key:&str)->Value{let item=self.name("key");let acc=self.name("seen");let body=disjunction(vec![variable(&acc),matched(variable(&item),json!(key))]);self.fold(keys,false,&item,&acc,body)}
 fn allowed_keys(&mut self,keys:Value,fields:&serde_json::Map<String,Value>)->Value{let item=self.name("key");let acc=self.name("valid");let valid=disjunction(fields.keys().map(|key|matched(variable(&item),json!(key))).collect());let body=conjunction(vec![variable(&acc),valid]);self.fold(keys,true,&item,&acc,body)}
 fn condition(&mut self,shape:&Value,value:Value,depth:usize)->Result<Value,String>{
  if depth>64{return Err("E_RESOURCE: native observed source contract guard nesting".into());}
  let false_value=constant(json!(false));
  Ok(match shape["kind"].as_str(){
   Some("any")=>constant(json!(true)),
   Some("null"|"boolean"|"string"|"number")=>typ(value,shape["kind"].as_str().unwrap()),
   Some("integer"|"unsignedInteger")=>{let unsigned=shape["kind"]=="unsignedInteger";
    let lower=if unsigned{json!(shape["minimum"].as_u64().unwrap_or(0))}else{json!(shape["minimum"].as_i64().unwrap_or(i64::MIN))};let upper=if unsigned{json!(shape["maximum"].as_u64().unwrap_or(u64::MAX))}else{json!(shape["maximum"].as_i64().unwrap_or(i64::MAX))};
    let checked=conjunction(vec![compare("ge",value.clone(),constant(lower)),compare("le",value.clone(),constant(upper))]);choose(typ(value,"integer"),checked,false_value)},
   Some("union")=>disjunction(shape["options"].as_array().ok_or("E_TYPE: observed source union contract")?.iter().map(|s|self.condition(s,value.clone(),depth+1)).collect::<Result<Vec<_>,_>>()?),
   Some("array")=>{let item=self.name("element");let acc=self.name("valid");let check=self.condition(&shape["items"],variable(&item),depth+1)?;let mut conditions=vec![];if let Some(length)=shape["length"].as_u64(){conditions.push(compare("eq",json!({"op":"length","value":value.clone()}),constant(json!(length))));}
    conditions.push(self.fold(value.clone(),true,&item,&acc,conjunction(vec![variable(&acc),check])));choose(typ(value,"array"),conjunction(conditions),false_value)},
   Some("record")=>{let fields=shape["fields"].as_object().ok_or("E_TYPE: observed source record contract")?;let keys=self.name("keys");let mut conditions=vec![];
    if shape["additional"]==false{conditions.push(self.allowed_keys(variable(&keys),fields));}
    for(key,field)in fields{let present=self.some_key(variable(&keys),key);let valid=self.condition(field,get(value.clone(),key),depth+1)?;conditions.push(choose(present,valid,constant(json!(source_projection::record_field_optional(shape,key)))));}
    let record=binding(&keys,json!({"op":"keys","value":value.clone()}),conjunction(conditions));choose(typ(value,"object"),record,false_value)},
   _=>return Err("E_TYPE: unsupported observed native source port contract".into())
  })
 }
}
/// Keep original callable identity and exact source program. The wrapper is
/// a value-free contract check in the composed proposal, not a new donor or
/// evidence that a different behavioral interface was independently proven.
/// Independent reusable Boolean representation of an exact typed source
/// contract. Unlike a checked invocation, it can decide whether a new
/// source mechanism is admissible while another original branch survives.
pub(in super::super) fn condition_for_shape(shape:&Value,value:Value,namespace:&str)->Result<Value,String>{
 let mut lower=Lower{prefix:format!("__observed_source_condition_{namespace}"),next:0};
 lower.condition(shape,value,0)
}
pub(super) fn guarded_call(program_pin:&str,entry:&str,in_shape:&Value,out_shape:&Value,input:Value)->Result<Value,String>{
 let prefix=program_pin.get(..16).ok_or("E_INTEGRITY: exact native source program pin")?;
 let mut lower=Lower{prefix:format!("__observed_source_{prefix}"),next:0};
 let argument=lower.name("argument");let output=lower.name("output");
 let in_check=lower.condition(in_shape,variable(&argument),0)?;let out_check=lower.condition(out_shape,variable(&output),0)?;
 let source_call=json!({"op":"call","name":entry,"args":[variable(&argument)]});
 let checked_output=binding(&output,source_call,json!({"op":"assert","condition":out_check,"code":"observed-native-source-output-contract-mismatch","value":variable(&output)}));
 Ok(binding(&argument,input,json!({"op":"assert","condition":in_check,"code":"observed-native-source-input-contract-mismatch","value":checked_output})))
}
pub(super) fn call(d:&Donor,input:Value)->Result<Value,String>{guarded_call(&d.pin,&d.entry,&donor_input_contract(d),&d.return_shape,input)}
/// Convert the existing native portable role shape to the same guard
/// vocabulary. Its record contract is open to unrelated extra keys exactly
/// as the original native skill executor is; omitted required roles remain
/// invalid and nullable/optional are not conflated.
pub(super) fn native_role_shape(shape:&Value,depth:usize)->Result<Value,String>{
 if depth>64{return Err("E_RESOURCE: native graph observed role shape nesting".into());}
 let mut out=match shape["kind"].as_str(){
  Some("integer"|"number"|"boolean"|"string"|"null")=>json!({"kind":shape["kind"]}),
  Some("unobserved")=>json!({"kind":"any"}),
  Some("array")=>json!({"kind":"array","items":native_role_shape(&shape["item"],depth+1)?}),
  Some("union")=>json!({"kind":"union","options":shape["variants"].as_array().ok_or("E_TYPE: native graph observed union variants")?.iter().map(|s|native_role_shape(s,depth+1)).collect::<Result<Vec<_>,_>>()?}),
  Some("record")=>{let mut fields=serde_json::Map::new();let mut optional=vec![];for(k,v)in shape["fields"].as_object().ok_or("E_TYPE: native graph original observed record")?{fields.insert(k.clone(),native_role_shape(v,depth+1)?);if v["optional"]==true{optional.push(k.clone());}}let mut projected=json!({"kind":"record","fields":fields,"additional":true});if !optional.is_empty(){projected["optionalFields"]=json!(optional);}projected},
  _=>return Err("E_TYPE: original native graph role contract unavailable".into())
 };
 if shape["nullable"]==true&&out["kind"]!="null"{out=json!({"kind":"union","options":[out,{"kind":"null"}]});}Ok(out)
}
