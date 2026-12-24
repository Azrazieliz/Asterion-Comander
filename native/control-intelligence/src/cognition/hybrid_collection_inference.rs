//! Runtime inference over actual source collection structure rather than a
//! fixed catalog response schema. Select one evidence-compatible collection
//! and field path only when unique and retain exact structural witnesses.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::AtomicBool;
use super::{field,pin,parts,target_shape,accepts,stop};
fn escape(v:&str)->String{v.replace('~',"~0").replace('/',"~1")}
fn normalize(v:&str)->String{v.chars().filter(|v|v.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn fields<'a>(root:&'a Value,cancel:&AtomicBool)->Result<BTreeMap<String,&'a Value>,String>{
 let mut stack=vec![(String::new(),root)];let mut result=BTreeMap::new();while let Some((path,node))=stack.pop(){stop(cancel)?;result.insert(path.clone(),node);if let Value::Object(map)=node{for(key,value)in map{stack.push((format!("{path}/{}",escape(key)),value));}}}Ok(result)
}
fn collections<'a>(root:&'a Value,cancel:&AtomicBool)->Result<Vec<(String,&'a Vec<Value>)>,String>{
 let mut stack=vec![(String::new(),root)];let mut result=Vec::new();while let Some((path,node))=stack.pop(){stop(cancel)?;match node{Value::Object(o)=>for(key,value)in o{stack.push((format!("{path}/{}",escape(key)),value));},Value::Array(a)=>{result.push((path,a));/* Do not traverse per-item nested arrays; selecting a nested collection would discard parent identity. */},_=>{}}}Ok(result)
}
fn infer_fields(node:&Value,rows:&[Value],cancel:&AtomicBool)->Result<Option<Vec<Value>>,String>{
 let capsule=json!({"kind":"native","capsule":node["capsule"]});let mut chosen=Vec::new();let mut used=BTreeSet::new();
 for b in node["itemBindings"].as_array().ok_or("E_TYPE: original item bindings")?{let target=field(b,"toPath")?;let shape=target_shape(&capsule,target)?.ok_or("E_TYPE: native target item contract")?;
  if let Some(exact)=b["fromPath"].as_str(){parts(exact)?;if rows.iter().any(|row|row.pointer(exact).is_none_or(|value|!accepts(value,shape))){return Ok(None);}chosen.push(json!({"fromPath":exact,"toPath":target,"bindingOrigin":"exact-original-item-path"}));continue;}
  let original=field(b,"fieldMeaning")?;let norm=normalize(original);let mut paths:Option<BTreeSet<String>>=None;
  for row in rows{let candidates=fields(row,cancel)?.into_iter().filter(|(path,value)|accepts(value,shape)&&parts(path).ok().and_then(|p|p.last().cloned()).is_some_and(|key|normalize(&key)==norm)).map(|(p,_)|p).collect::<BTreeSet<_>>();paths=Some(match paths{None=>candidates,Some(old)=>old.intersection(&candidates).cloned().collect()});}
  let Some(paths)=paths else{return Ok(None);};if paths.len()!=1{return Ok(None);}let path=paths.into_iter().next().unwrap();if !used.insert(path.clone()){return Ok(None);}chosen.push(json!({"fromPath":path,"toPath":target,"originalFieldMeaning":original,"bindingOrigin":"unique-observed-field-identity-and-native-type"}));
 }Ok(Some(chosen))
}
pub(super) fn select(node:&Value,output:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let candidates=if let Some(path)=node["collectionPath"].as_str(){parts(path)?;vec![(path.to_owned(),output.pointer(path).and_then(Value::as_array).ok_or("E_EVIDENCE: original collection path does not hold an actual collection")?)]}else{collections(output,cancel)?};
 let mut matches=Vec::new();for(path,rows)in candidates{stop(cancel)?;if rows.is_empty()&&node["collectionPath"].is_null(){continue;}if let Some(bindings)=infer_fields(node,rows,cancel)?{matches.push(json!({"path":path,"itemCount":rows.len(),"bindings":bindings,"collectionDigest":pin("control.hybrid-foreach.collection",&json!(rows))?,"sourceOutputDigest":pin("control.hybrid-workflow.node-output",output)?,"selectionBasis":if node["collectionPath"].is_null(){"unique-compatible-actual-collection"}else{"original-collection-path"}}));}}
 if matches.len()!=1{return Ok(json!({"state":"unresolved","reason":"no unique actual compatible source collection and field binding","compatibleCollectionCount":matches.len(),"candidatePaths":matches.iter().map(|m|m["path"].clone()).collect::<Vec<_>>(),"noInputValueInvented":true,"externalEffectsAuthorized":false}));}
 let result=matches.remove(0);Ok(json!({"state":"selected","witness":result,"externalEffectsAuthorized":false}))
}
