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
fn infer_fields(node:&Value,rows:&[Value],memory:u64,cancel:&AtomicBool)->Result<Option<Vec<Value>>,String>{
 let capsule=json!({"kind":"native","capsule":node["capsule"]});let mut chosen=Vec::new();let mut used=BTreeSet::new();
 for b in node["itemBindings"].as_array().ok_or("E_TYPE: original item bindings")?{let target=field(b,"toPath")?;let shape=target_shape(&capsule,target)?.ok_or("E_TYPE: native target item contract")?;
  if let Some(exact)=b["fromPath"].as_str(){parts(exact)?;if rows.iter().any(|row|row.pointer(exact).is_none_or(|value|!accepts(value,shape))){return Ok(None);}chosen.push(json!({"fromPath":exact,"toPath":target,"bindingOrigin":"exact-original-item-path"}));continue;}
  let original=field(b,"fieldMeaning")?;let norm=normalize(original);let mut paths:Option<BTreeSet<String>>=None;
  for row in rows{let candidates=fields(row,cancel)?.into_iter().filter(|(path,value)|accepts(value,shape)&&parts(path).ok().and_then(|p|p.last().cloned()).is_some_and(|key|normalize(&key)==norm)).map(|(p,_)|p).collect::<BTreeSet<_>>();paths=Some(match paths{None=>candidates,Some(old)=>old.intersection(&candidates).cloned().collect()});}
  let Some(paths)=paths else{return Ok(None);};if paths.len()>1{return Ok(None);}let (path,binding)=if let Some(path)=paths.into_iter().next(){let binding=json!({"fromPath":path,"toPath":target,"originalFieldMeaning":original,"bindingOrigin":"unique-observed-field-identity-and-native-type"});(path,binding)}else{
   let mut typed:Option<BTreeSet<String>>=None;for row in rows{let candidates=fields(row,cancel)?.into_iter().filter(|(path,value)|!path.is_empty()&&accepts(value,shape)).map(|(p,_)|p).collect::<BTreeSet<_>>();typed=Some(match typed{None=>candidates,Some(old)=>old.intersection(&candidates).cloned().collect()});}
   let common=typed.unwrap_or_default().into_iter().map(|p|(p,shape.clone())).collect::<BTreeMap<_,_>>();let Some(semantic)=super::hybrid_semantic_fields::select(original,&common,memory,cancel)?else{return Ok(None);};let path=field(&semantic,"path")?.to_owned();let binding=json!({"fromPath":path,"toPath":target,"originalFieldMeaning":original,"bindingOrigin":"native-semantic-common-field-hypothesis","semanticEvidence":semantic});(path,binding)
  };if !used.insert(path.clone()){return Ok(None);}chosen.push(binding);
 }Ok(Some(chosen))
}
pub(super) fn select(node:&Value,output:&Value,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
 let candidates=if let Some(path)=node["collectionPath"].as_str(){parts(path)?;vec![(path.to_owned(),output.pointer(path).and_then(Value::as_array).ok_or("E_EVIDENCE: original collection path does not hold an actual collection")?)]}else{collections(output,cancel)?};
 let mut matches=Vec::new();for(path,rows)in candidates{stop(cancel)?;if rows.is_empty()&&node["collectionPath"].is_null(){continue;}if let Some(bindings)=infer_fields(node,rows,memory,cancel)?{matches.push(json!({"path":path,"itemCount":rows.len(),"bindings":bindings,"collectionDigest":pin("control.hybrid-foreach.collection",&json!(rows))?,"sourceOutputDigest":pin("control.hybrid-workflow.node-output",output)?,"selectionBasis":if node["collectionPath"].is_null(){"unique-compatible-actual-collection"}else{"original-collection-path"}}));}}
 if matches.len()!=1{return Ok(json!({"state":"unresolved","reason":"no unique actual compatible source collection and field binding","compatibleCollectionCount":matches.len(),"candidatePaths":matches.iter().map(|m|m["path"].clone()).collect::<Vec<_>>(),"noInputValueInvented":true,"externalEffectsAuthorized":false}));}
 let result=matches.remove(0);Ok(json!({"state":"selected","witness":result,"externalEffectsAuthorized":false}))
}
/// Revalidate exact observed source and typed values without repeating the
/// expensive semantic hypothesis search on every native item quantum. The
/// retained interpretation remains a hypothesis, never independent truth.
pub(super) fn verify_witness(node:&Value,output:&Value,witness:&Value,cancel:&AtomicBool)->Result<(),String>{
 let path=witness["path"].as_str().ok_or("E_TYPE: retained actual collection path")?;let rows=output.pointer(path).and_then(Value::as_array).ok_or("E_EVIDENCE: exact retained collection path unavailable")?;
 if witness["sourceOutputDigest"]!=pin("control.hybrid-workflow.node-output",output)?||witness["collectionDigest"]!=pin("control.hybrid-foreach.collection",&json!(rows))?||witness["itemCount"]!=rows.len()||node["collectionPath"].is_string()&&node["collectionPath"]!=path{return Err("E_INTEGRITY: exact retained collection witness changed".into());}
 let expected=node["itemBindings"].as_array().ok_or("E_TYPE: original item bindings")?;let bindings=witness["bindings"].as_array().ok_or("E_TYPE: retained actual item bindings")?;if expected.len()!=bindings.len(){return Err("E_INTEGRITY: retained collection binding count changed".into());}
 let capsule=json!({"kind":"native","capsule":node["capsule"]});for (b,original) in bindings.iter().zip(expected){stop(cancel)?;let from=b["fromPath"].as_str().ok_or("E_TYPE: retained actual field path")?;let target=field(b,"toPath")?;if original["toPath"]!=target||original["fromPath"].is_string()&&original["fromPath"]!=from{return Err("E_INTEGRITY: retained actual item field/consumer changed".into());}let shape=target_shape(&capsule,target)?.ok_or("E_TYPE: retained native input shape")?;for row in rows{if row.pointer(from).is_none_or(|v|!accepts(v,shape)){return Err("E_TYPE: retained actual item value no longer matches typed input".into());}}
  if !original["fromPath"].is_string(){if b["originalFieldMeaning"]!=original["fieldMeaning"]{return Err("E_INTEGRITY: original item field meaning changed".into());}match b["bindingOrigin"].as_str(){Some("unique-observed-field-identity-and-native-type")=>{let terminal=parts(from)?.last().cloned().ok_or("E_TYPE: retained observed field identity")?;if normalize(&terminal)!=normalize(field(original,"fieldMeaning")?){return Err("E_INTEGRITY: original observed field identity changed".into());}},Some("native-semantic-common-field-hypothesis")=>{let semantic=&b["semanticEvidence"];if semantic["path"]!=from||semantic["originalMeaning"]!=original["fieldMeaning"]||semantic["independentSemanticEquivalenceEstablished"]!=false||semantic["inputValueFromActualObservationOnly"]!=true{return Err("E_INTEGRITY: native semantic field hypothesis changed".into());}},_=>return Err("E_INTEGRITY: unknown collection field binding origin".into())}}
 }Ok(())
}
