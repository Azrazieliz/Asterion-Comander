//! A qualified whole program may contain a transferable calculation
//! inside its original result record even though its surrounding outputs
//! serve an entirely unrelated task. Reopen exact total result roles;
//! only the original full program's actual cross-family execution and the
//! original recorded projected fit outputs can support a new abstraction.
use super::{engineering,native_skill,R,esc,sha,possible,stop};
use serde_json::{json,Value};
use std::collections::BTreeSet;
use std::sync::atomic::AtomicBool;

fn parts(path:&str)->Option<Vec<String>>{
 let path=path.strip_prefix('/')?;let mut out=Vec::new();
 for part in path.split('/'){let mut decoded=String::new();let mut chars=part.chars();while let Some(c)=chars.next(){if c!='~'{decoded.push(c);continue;}match chars.next(){Some('0')=>decoded.push('~'),Some('1')=>decoded.push('/'),_=>return None,}}out.push(decoded);}
 (!out.is_empty()).then_some(out)
}
fn total(shape:&Value,path:&str)->Option<Value>{
 let result=native_skill::total_port_shape(shape,&parts(path)?)?;
 if result["optional"]==true||result["kind"]=="unobserved"{return None;}Some(result)
}
fn sealed(v:&Value)->bool{v["digest"]==sha(&v["body"].to_string())}
fn seal(body:Value)->Value{json!({"body":body,"digest":sha(&body.to_string())})}
/// Every retained donor here has a genuinely independent whole native
/// outcome. We do not infer a verified inner operation from an observed
/// output shape or a stage's own claimed success.
pub(super) fn qualified_stage(cap:&Value)->Option<&Value>{
 let [stage]=cap["body"]["stages"].as_array()?.as_slice()else{return None;};
 let evidence=&stage["actualIndependentObservedInterfaceExpansion"];let interface=&evidence["body"];
 if !super::inverse_lift::complete_forward_qualified(cap)||stage["sourceExamples"].as_array()?.len()<2||
    super::assessment_pins(stage).is_empty()||interface["schema"]!="asterion.control.independently-observed-goal-skill-interface/1"||
    interface["actualFrozenWrappedProgramDigest"]!=stage["programDigest"]||
    interface["heldLabelsUsedToConstructProgram"]!=false||
    interface["historicalHeldValuesRetained"]!=false||
    interface["actualIndependentRowWitnesses"].as_array().is_none_or(|rows|rows.len()<2)||
    evidence["digest"]!=asterion_store::operative::digest("control.native-skill.goal-evaluator-observed-interface",interface).ok()?{return None;}
 Some(stage)
}
/// Enumerate every immutable, total, typed path through the original
/// whole result. Union fields are admitted only when all variants expose
/// that path. Nullable/optional ancestors cannot be traversed as if
/// merely observing a few non-null outputs makes them total.
pub(super) fn available(stage:&Value,target:&Value)->bool{
 let root=&stage["outputShape"];let Some(fields)=root["fields"].as_object()else{return false;};let mut pending=fields.keys().map(|name|format!("/{}",esc(name))).collect::<Vec<_>>();
 while let Some(path)=pending.pop(){let Some(shape)=total(root,&path)else{continue;};if (parts(&path).is_some_and(|p|p.len()>1)||fields.len()>1)&&possible(&shape,target){return true;}if shape["nullable"]==true{continue;}if let Some(fields)=shape["fields"].as_object(){for name in fields.keys(){pending.push(format!("{path}/{}",esc(name)));}}else if shape["kind"]=="union"{for name in native_skill::common_record_keys(&shape){pending.push(format!("{path}/{}",esc(&name)));}}}false
}
pub(super) fn candidates(stage:&Value,target:&Value,c:&AtomicBool)->R<Vec<Value>>{candidates_version(stage,target,c,false)}
/// Dependency closure may remove irrelevant source inputs even for an
/// originally scalar whole result, so the latest inventory also admits
/// the established total singleton output role.
pub(super) fn candidates_for_slice(stage:&Value,target:&Value,c:&AtomicBool)->R<Vec<Value>>{candidates_version(stage,target,c,true)}
fn candidates_version(stage:&Value,target:&Value,c:&AtomicBool,include_whole:bool)->R<Vec<Value>>{
 let root=&stage["outputShape"];let Some(fields)=root["fields"].as_object()else{return Ok(vec![]);};
 let whole_shape_digest=sha(&root.to_string());let original_examples_digest=sha(&stage["sourceExamples"].to_string());
 let mut pending=fields.keys().map(|name|format!("/{}",esc(name))).collect::<Vec<_>>();let mut out=Vec::new();let mut seen=BTreeSet::new();
 while let Some(path)=pending.pop(){stop(c)?;if !seen.insert(path.clone()){continue;}
  let Some(shape)=total(root,&path)else{continue;};
  let members=parts(&path).unwrap_or_default();
  // Preserve the established legacy singleton whole-output route. This
  // additional inventory contains genuinely different result projections.
  if (include_whole||members.len()>1||fields.len()>1)&&possible(&shape,target){
   let body=json!({"schema":"asterion.control.original-qualified-carrier-result-role/1","actualOriginalOutputRolePath":path,"actualProjectedOutputShape":shape,"actualOriginalWholeOutputShape":root,"actualOriginalWholeOutputShapeDigest":whole_shape_digest,"actualOriginalWrappedProgramDigest":stage["programDigest"],"actualOriginalWholeIndependentInterfaceDigest":stage["actualIndependentObservedInterfaceExpansion"]["digest"],"actualOriginalWholeIndependentResultDigest":stage["actualIndependentObservedInterfaceExpansion"]["body"]["actualIndependentAssessmentResultDigest"],"actualOriginalWholeIndependentEvidenceDigest":stage["actualIndependentObservedInterfaceExpansion"]["body"]["actualIndependentEvidenceDigest"],"actualOriginalConstructionExampleDigest":original_examples_digest,"actualOutputRoleTotalInOriginalContract":true,"actualPriorWholeResultOnlyIndependentlyQualified":true,"actualProjectedOperationSeparatelyQualified":false,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
   out.push(seal(body));
  }
  if shape["nullable"]==true{continue;}
  if let Some(fields)=shape["fields"].as_object(){for name in fields.keys(){pending.push(format!("{path}/{}",esc(name)));}}
  else if shape["kind"]=="union"{for name in native_skill::common_record_keys(&shape){pending.push(format!("{path}/{}",esc(&name)));}}
 }
 out.sort_by_key(|r|r["body"]["actualOriginalOutputRolePath"].as_str().unwrap_or("").to_owned());Ok(out)
}
/// The frozen manifest carries the exact previously qualified whole
/// result and a total, immutable path, not a guessed destination role.
pub(super) fn validate_basis(proof:&Value,basis:&Value)->R<()>{
 let b=&proof["body"];let shape=&b["actualOriginalWholeOutputShape"];
 let path=b["actualOriginalOutputRolePath"].as_str().ok_or("E_INTEGRITY: original qualified result role path")?;
 let projected=total(shape,path).ok_or("E_INTEGRITY: original independently qualified result path is not total")?;
 let top=parts(path).and_then(|p|p.into_iter().next()).ok_or("E_INTEGRITY: original result role path")?;
 if !sealed(proof)||b["schema"]!="asterion.control.original-qualified-carrier-result-role/1"||
    b["actualOriginalWholeOutputShapeDigest"]!=sha(&shape.to_string())||b["actualProjectedOutputShape"]!=projected||
    b["actualOriginalWrappedProgramDigest"]!=basis["stageProgramDigest"]||b["actualOriginalConstructionExampleDigest"]!=basis["originalSourceExampleDigest"]||basis["originalOutputRole"]!=top||
    b["actualOutputRoleTotalInOriginalContract"]!=true||b["actualPriorWholeResultOnlyIndependentlyQualified"]!=true||b["actualProjectedOperationSeparatelyQualified"]!=false||
    b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||
    ["actualOriginalWholeIndependentInterfaceDigest","actualOriginalWholeIndependentResultDigest","actualOriginalWholeIndependentEvidenceDigest"].iter().any(|key|b[*key].as_str().is_none_or(|p|p.len()!=64||!p.bytes().all(|c|c.is_ascii_hexdigit()))){
  return Err("E_INTEGRITY: exact original whole-program result projection changed".into());
 }
 Ok(())
}
pub(super) fn reopen<'a>(stage:&Value,proof:&'a Value,basis:&Value)->R<&'a str>{
 validate_basis(proof,basis)?;let b=&proof["body"];let interface=&stage["actualIndependentObservedInterfaceExpansion"];
 if b["actualOriginalWholeOutputShape"]!=stage["outputShape"]||b["actualOriginalWrappedProgramDigest"]!=stage["programDigest"]||b["actualOriginalWholeIndependentInterfaceDigest"]!=interface["digest"]||
    b["actualOriginalWholeIndependentResultDigest"]!=interface["body"]["actualIndependentAssessmentResultDigest"]||
    b["actualOriginalWholeIndependentEvidenceDigest"]!=interface["body"]["actualIndependentEvidenceDigest"]||
    b["actualOriginalConstructionExampleDigest"]!=sha(&stage["sourceExamples"].to_string()){
  return Err("E_INTEGRITY: original carrier qualification/whole output no longer matches projection".into());
 }
 Ok(b["actualOriginalOutputRolePath"].as_str().unwrap())
}
/// Apply GET to the *actual full source program*. This is not a new
/// guessed subalgorithm nor a replacement expression. All original
/// control and function declarations remain reachable and exact.
pub(super) fn project_program(program:&Value,path:&str)->R<Value>{
 let identity=sha(&json!([program,path]).to_string());let (functions,entry)=engineering::link_pure_mechanism(program,&format!("whole-source-output-transport:{identity}"))?;
 let projected=engineering::program(json!({"op":"get","value":{"op":"call","name":entry,"args":[{"op":"input","path":""}]},"path":path}),&functions);
 engineering::validate_owned_execution(&projected)?;Ok(projected)
}
pub(super) fn top_role(proof:&Value)->Option<String>{parts(proof["body"]["actualOriginalOutputRolePath"].as_str()?)?.into_iter().next()}
