//! Explicit owner disambiguation of an actual already-observed collection.
//! It cannot authorize another read or replace any source receipt. The
//! original task, source output digest and owner clarification source remain
//! independently pinned and are revalidated when execution resumes.
use serde_json::{json,Value};
use super::{field,pin,parts};
pub(super) fn select(original:&Value,output:&Value,choice:&Value)->Result<Value,String>{
 if choice["schema"]!="asterion.control.hybrid-collection-clarification/1"||choice["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: explicit owner collection clarification required".into());}
 let owner=field(choice,"ownerSource")?;if !owner.starts_with("utterance:"){return Err("E_SCOPE: original owner clarification source required".into());}
 let original_digest=pin("control.hybrid-foreach.node",original)?;let source_digest=pin("control.hybrid-workflow.node-output",output)?;
 if choice["nodeDigest"]!=original_digest||choice["sourceOutputDigest"]!=source_digest{return Err("E_INTEGRITY: collection clarification bound to different original task or observed source".into());}
 let path=choice["collectionPath"].as_str().ok_or("E_TYPE: explicit owner collection path")?;parts(path)?;if output.pointer(path).and_then(Value::as_array).is_none(){return Err("E_EVIDENCE: clarified original field is not an actual retained collection".into());}
 if original["collectionPath"].is_string()&&original["collectionPath"]!=path{return Err("E_SCOPE: clarification cannot replace an explicit original collection path".into());}
 let fields=choice["fieldChoices"].as_object().ok_or("E_TYPE: optional exact owner field path choices")?;let mut result=original.clone();result["collectionPath"]=json!(path);let bindings=result["itemBindings"].as_array_mut().ok_or("E_TYPE: original item bindings")?;
 for (target,source) in fields{let source=source.as_str().ok_or("E_TYPE: clarified actual item field path")?;parts(target)?;parts(source)?;let binding=bindings.iter_mut().find(|r|r["toPath"]==target.as_str()).ok_or("E_SCOPE: clarification cannot add a new native consumer")?;if binding["fromPath"].is_string()&&binding["fromPath"]!=source{return Err("E_SCOPE: clarification cannot replace an explicit original item field".into());}binding["fromPath"]=json!(source);}
 Ok(json!({"node":result,"ownerClarificationEvidence":{"ownerSource":owner,"nodeDigest":original_digest,"sourceOutputDigest":source_digest,"collectionPath":path,"fieldChoices":fields,"additionalConnectorInvocationAuthorized":false,"originalAuthorityUnchanged":true}}))
}
/// Prepare only a pure dataflow clarification from the exact retained native
/// cursor and a later original owner utterance. This is not a new task,
/// definition, connector invocation or external authority.
pub(super) fn from_owner(checkpoint:&Value,utterance_source:&str,collection:&str,field_choices:Value)->Result<Value,String>{
 if !utterance_source.starts_with("utterance:"){return Err("E_SCOPE: original owner clarification source identity".into());}parts(collection)?;
 let body=&checkpoint["body"];if checkpoint["digest"]!=pin("control.hybrid-workflow.cursor",body)?{return Err("E_INTEGRITY: retained workflow checkpoint changed".into());}
 let blocked=&body["awaitingCollectionChoice"];if blocked["kind"]!="owner-collection-clarification"{return Err("E_SCOPE: no actual source collection ambiguity awaits clarification".into());}
 let position=body["next"].as_u64().ok_or("E_TYPE: retained workflow stage")?as usize;let nodes=body["definition"]["body"]["nodes"].as_array().ok_or("E_TYPE: retained original task graph")?;let node=nodes.get(position).filter(|n|n["kind"]=="foreach").ok_or("E_SCOPE: exact retained collection task not active")?;
 let output=body["outputs"].get(field(node,"sourceNode")?).ok_or("E_EVIDENCE: exact retained observed collection source unavailable")?;
 let choice=json!({"schema":"asterion.control.hybrid-collection-clarification/1","ownerSource":utterance_source,"nodeDigest":pin("control.hybrid-foreach.node",node)?,"sourceOutputDigest":pin("control.hybrid-workflow.node-output",output)?,"collectionPath":collection,"fieldChoices":field_choices,"externalEffectsAuthorized":false});select(node,output,&choice)?;Ok(choice)
}
