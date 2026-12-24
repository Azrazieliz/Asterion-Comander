//! Evidence-derived reviewed action draft. The hybrid engine never invokes
//! the action. It fills an owner-specified argument template with exact
//! prior observed/native outputs, binds the original advertised signer
//! revision, and produces only an independently reviewable candidate.
use serde_json::{json,Value};
use std::collections::BTreeSet;
use super::{field,pin,parts,id};
fn template_refs(v:&Value,refs:&mut BTreeSet<String>,depth:usize)->Result<(),String>{
 if depth>64{return Err("E_RESOURCE: proposal template nesting exceeds representable workspace".into());}
 match v{Value::Object(o)=>{if let Some(source)=o.get("$observed"){if o.len()!=1||!source.is_object()||source.as_object().unwrap().len()!=2{return Err("E_TYPE: exact observed argument template reference".into());}let node=field(source,"node")?;if !id(node){return Err("E_TYPE: observed proposal source identity".into());}parts(source["path"].as_str().ok_or("E_TYPE: observed proposal source path")?)?;refs.insert(node.to_owned());}else{for child in o.values(){template_refs(child,refs,depth+1)?;}}},Value::Array(a)=>for child in a{template_refs(child,refs,depth+1)?;},_=>{}}Ok(())
}
pub(super) fn validate(node:&Value)->Result<(),String>{
 let d=&node["descriptor"];if d["access"]!="reviewed-action"||d["provider"]!="signed-android-partner"||d["externalEffectsAuthorized"]!=false||d["authorityRevision"].as_str().is_none_or(|v|v.len()!=64||!v.bytes().all(|b|b.is_ascii_hexdigit()))||d["id"]!=format!("partner:{}:{}",field(d,"partner")?,field(d,"action")?){return Err("E_SCOPE: exact currently advertised signed action descriptor required".into());}
 let mut refs=BTreeSet::new();if !node["payloadTemplate"].is_object(){return Err("E_TYPE: original owner action payload template".into());};template_refs(&node["payloadTemplate"],&mut refs,0)?;
 if refs.is_empty(){return Err("E_EVIDENCE: reviewed proposal requires actual prior workflow evidence".into());}
 let after=node["after"].as_array().ok_or("E_TYPE: explicit proposal source dependencies")?;if refs.iter().any(|r|!after.iter().any(|n|n==r)){return Err("E_SCOPE: reviewed action draft references non-preceding evidence".into());}Ok(())
}
fn render(v:&Value,outputs:&Value,path:&str,witnesses:&mut Vec<Value>)->Result<Value,String>{
 match v{Value::Object(o)=>{if let Some(source)=o.get("$observed"){let node=field(source,"node")?;let source_path=source["path"].as_str().ok_or("E_TYPE: actual original argument source path")?;let original=outputs.get(node).ok_or("E_EVIDENCE: proposal source result not actually completed")?;let value=original.pointer(source_path).ok_or("E_EVIDENCE: actual argument field not established")?;witnesses.push(json!({"sourceNode":node,"sourcePath":source_path,"proposalArgumentPath":path,"actualValueDigest":pin("control.hybrid-proposal.argument",value)?,"sourceOutputDigest":pin("control.hybrid-workflow.node-output",original)?}));return Ok(value.clone());}
 let mut result=serde_json::Map::new();for(key,child)in o{let escaped=key.replace('~',"~0").replace('/',"~1");result.insert(key.clone(),render(child,outputs,&format!("{path}/{escaped}"),witnesses)?);}Ok(Value::Object(result))},Value::Array(a)=>{let mut result=Vec::new();for(i,child)in a.iter().enumerate(){result.push(render(child,outputs,&format!("{path}/{i}"),witnesses)?);}Ok(json!(result))},_=>Ok(v.clone())}
}
pub(super) fn create(node:&Value,outputs:&Value)->Result<Value,String>{
 validate(node)?;let mut witnesses=Vec::new();let payload=render(&node["payloadTemplate"],outputs,"",&mut witnesses)?;if serde_json::to_string(&payload).map_err(|e|e.to_string())?.len()>4096{return Err("E_RESOURCE: existing signed action interface payload extent".into());}
 let d=&node["descriptor"];let body=json!({"schema":"asterion.control.hybrid-reviewed-action-draft/1","state":"owner-review-required","originalObjective":node["objective"],"sourceCapabilityRevision":d["revision"],"signedAction":{"partner":d["partner"],"action":d["action"],"payload":payload,"expected_authority_revision":d["authorityRevision"]},"originalPayloadTemplate":node["payloadTemplate"],"argumentWitnesses":witnesses,"actualEvidenceDerived":true,"ownerPayloadApprovalRequired":true,"separateSingleUseActionReviewRequired":true,"providerInvoked":false,"worldEffectsExecuted":false,"externalEffectsAuthorized":false});
 let digest=pin("control.hybrid-proposal.draft",&body)?;Ok(json!({"schema":"asterion.control.hybrid-reviewed-action-proposal/1","state":"owner-review-required","body":body,"digest":digest,"externalEffectsAuthorized":false}))
}
pub(super) fn verify_completed(node:&Value,outputs:&Value,actual:&Value)->Result<(),String>{if create(node,outputs)?!=*actual{return Err("E_INTEGRITY: exact evidence-derived action draft changed".into());}Ok(())}
