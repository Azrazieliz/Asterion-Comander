//! Data-dependent read choice. Both alternatives are existing exact live
//! read contracts; the selected one is decided from the actual original
//! source output at execution. No mutation, public URL expansion, or
//! capability authorization is inferred by a condition.
use serde_json::{json,Value};
use super::{field,find,pin,parts,validate_descriptor,planned_read,valid_read};
fn numeric(v:&Value)->Option<f64>{v.as_f64().filter(|n|n.is_finite())}
fn compare(a:&Value,b:&Value,op:&str)->Result<bool,String>{
 let int=|v:&Value|v.as_i64().map(|n|n as i128).or_else(||v.as_u64().map(|n|n as i128));
 if let (Some(a),Some(b))=(int(a),int(b)){return Ok(match op{"eq"=>a==b,"ne"=>a!=b,"gt"=>a>b,"ge"=>a>=b,"lt"=>a<b,"le"=>a<=b,_=>return Err("E_TYPE: unrecognized workflow decision predicate".into())});}
 if matches!(op,"eq"|"ne"){return Ok(if op=="eq"{a==b}else{a!=b});}
 let(a,b)=(numeric(a).ok_or("E_TYPE: actual condition value is not numeric")?,numeric(b).ok_or("E_TYPE: comparison operand is not numeric")?);
 Ok(match op{"gt"=>a>b,"ge"=>a>=b,"lt"=>a<b,"le"=>a<=b,_=>return Err("E_TYPE: unrecognized workflow decision predicate".into())})
}

pub(super) fn validate(body:&Value,node:&Value)->Result<(),String>{
 let c=&node["condition"];let source=field(c,"sourceNode")?;let path=c["sourcePath"].as_str().ok_or("E_TYPE: condition source path")?;parts(path)?;
 let source_node=find(body,source)?;if !matches!(source_node["kind"].as_str(),Some("read"|"native"|"conditional-read")){return Err("E_SCOPE: condition requires an actual earlier data producer".into());}
 let after=node["after"].as_array().ok_or("E_TYPE: condition dependency list")?;
 if !after.iter().any(|v|v==source){return Err("E_SCOPE: condition source is not an explicit graph dependency".into());}
 let op=field(c,"operator")?;if !matches!(op,"eq"|"ne"|"gt"|"ge"|"lt"|"le"){return Err("E_TYPE: unsupported condition operator".into());}
 if let Some(other)=c.get("compareSourceNode"){let n=other.as_str().ok_or("E_TYPE: condition comparison source")?;if !after.iter().any(|v|v==n)||!matches!(find(body,n)?["kind"].as_str(),Some("read"|"native"|"conditional-read")){return Err("E_SCOPE: comparison source is not a dependency".into());}parts(c["compareSourcePath"].as_str().ok_or("E_TYPE: comparison source path")?)?;}
 else if c.get("value").is_none(){return Err("E_INPUT: condition comparison value must be explicit or actual observed input".into());}
 for label in ["then","otherwise"]{let b=&node["branches"][label];validate_descriptor(b)?;
  if !b["inputs"].is_object(){return Err("E_TYPE: conditional read branch requires explicit inputs".into());}
 }
 if node["branches"].as_object().is_none_or(|m|m.len()!=2){return Err("E_SCOPE: exact two read alternatives required".into());}Ok(())
}
pub(super) fn decide(node:&Value,outputs:&Value)->Result<(Value,Value),String>{
 let c=&node["condition"];let source=field(c,"sourceNode")?;let path=c["sourcePath"].as_str().ok_or("E_TYPE: condition source path")?;
 let actual=outputs.get(source).and_then(|v|v.pointer(path)).ok_or("E_EVIDENCE: actual condition source field unavailable")?;
 let other=if let Some(source)=c["compareSourceNode"].as_str(){let path=c["compareSourcePath"].as_str().ok_or("E_TYPE: comparison source path")?;outputs.get(source).and_then(|v|v.pointer(path)).ok_or("E_EVIDENCE: actual condition comparison field unavailable")?}else{&c["value"]};
 let result=compare(actual,other,field(c,"operator")?)?;let selected=if result{"then"}else{"otherwise"};let branch=node["branches"][selected].clone();
 let evidence=json!({"condition":c,"actualLeftValue":actual,"actualRightValue":other,"conditionEstablishedFromObservedOutputs":true,"decision":result,"selectedBranch":selected,"selectedCapability":branch["descriptor"]["id"],"selectedCapabilityRevision":branch["descriptor"]["revision"],"producerOutputDigest":pin("control.hybrid-workflow.node-output",&outputs[source])?,"externalEffectsAuthorized":false});
 Ok((branch,evidence))
}
pub(super) fn request(run:&str,node:&Value,outputs:&Value)->Result<(Value,Value),String>{
 let (mut branch,decision)=decide(node,outputs)?;branch["id"]=node["id"].clone();let mut plan=planned_read(run,&branch,branch["inputs"].clone())?;
 plan["request_id"]=json!(format!("hybrid-{}",&pin("control.hybrid-workflow.conditional-request",&json!({"run":run,"node":node["id"],"decision":decision,"inputs":plan["inputs"]}))?[..40]));
 Ok((plan,decision))
}
pub(super) fn verify_completed(run:&str,node:&Value,outputs:&Value,evidence:&Value,output:&Value)->Result<(),String>{
 let (plan,decision)=request(run,node,outputs)?;if evidence["decisionEvidence"]!=decision||valid_read(&plan,&evidence["observation"])?!=*output{return Err("E_INTEGRITY: conditional read decision/receipt lineage changed".into());}field(evidence,"sourceRoot")?;Ok(())
}
