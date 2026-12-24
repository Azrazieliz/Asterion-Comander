//! Link arbitrary acquired owned pure programs as new typed mechanisms.
//! Source semantics are not enumerated in the consumer's operation vocabulary.
//! Global inputs become explicitly passed lexical values, and every function
//! gets a private deterministic namespace.
use super::{analysis,digest};use serde_json::{json,Value};use std::collections::BTreeMap;
fn var(name:&str)->Value{json!({"op":"var","name":name})}
fn bind_input(path:&str,name:&str)->Result<Value,String>{
 if path.is_empty(){return Ok(var(name));}
 if !path.starts_with('/'){return Err("E_TYPE: linked original input path".into());}
 Ok(json!({"op":"get","value":var(name),"path":path}))
}
/// Return actual linked owned source functions and a callable new root.
/// The caller supplies the original complete input object as one argument.
pub(super) fn link(program:&Value,consumer_namespace:&str)->Result<(BTreeMap<String,Value>,String),String>{
 analysis::pure_closed(program)?;
 let (nodes,_)=analysis::inspect_nodes(program,None)?;
 let fingerprint=digest("control.mechanism.linked-program",&json!({"program":program,"consumerNamespace":consumer_namespace}))?;
 let mut prefix=format!("linked_{}",&fingerprint[..16]);
 let original=program.to_string();while original.contains(&prefix){prefix.push('_');}
 let input_name=format!("{prefix}_input");let root_name=format!("{prefix}_root");
 let mut copy=program.clone();
 let original_functions=program["functions"].as_object().cloned().unwrap_or_default();
 let names=original_functions.keys().enumerate().map(|(i,name)|(name.clone(),format!("{prefix}_f{i}"))).collect::<BTreeMap<_,_>>();
 // Node paths originate in actual lexical analysis, never in constant JSON
 // material that merely resembles an instruction.
 for node in nodes{
  if !matches!(node.operation.as_str(),"input"|"call"){continue;}
  let target=copy.pointer_mut(&node.path).ok_or("E_INVARIANT: linked native source node path")?;
  if node.operation=="input"{
   let path=target["path"].as_str().unwrap_or("");
   *target=bind_input(path,&input_name)?;
  }else{
   let original=target["name"].as_str().ok_or("E_SOURCE: linked callable identity")?;
   target["name"]=json!(names.get(original).ok_or("E_DEPENDENCY: linked native callable not owned")?);
   target["args"].as_array_mut().ok_or("E_TYPE: linked callable arguments")?.push(var(&input_name));
  }
 }
 let mut functions=BTreeMap::new();
 for(original,name)in &names{
  let mut function=copy["functions"][original].clone();
  function["parameters"].as_array_mut().ok_or("E_TYPE: linked callable parameters")?.push(json!(input_name));
  functions.insert(name.clone(),function);
 }
 functions.insert(root_name.clone(),json!({"parameters":[input_name],"body":copy["body"]}));
 let linked=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,
  "body":{"op":"call","name":root_name,"args":[{"op":"input"}]}});
 analysis::pure_closed(&linked)?;
 Ok((functions,root_name))
}
