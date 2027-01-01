//! Factor a fixed observed output record into independently constructed
//! expression roles. This is general schema-driven mechanism invention,
//! not separate per-task generators: every field uses the same acquired
//! language search and actual original construction observations. The
//! assembled program is assessed only as a whole on separately held-out
//! original outcomes. No held-out label enters a field search.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
use super::engineering;
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn seal(v:&Value)->Value{json!({"body":v,"digest":sha(&v.to_string())})}
fn unseal(v:&Value)->R<Value>{if v["digest"].as_str()!=Some(sha(&v["body"].to_string()).as_str()){return Err("E_INTEGRITY: structured source construction cursor".into());}Ok(v["body"].clone())}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: structured original mechanism synthesis".into())}else{Ok(())}}
fn escape(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn leaves(shape:&Value,out:&mut Vec<Value>)->bool{
 // A record's original structure determines the number and depth of roles.
 // Use an explicit traversal rather than a fixed depth/role ceiling or a
 // recursive call stack. Unsupported optional/nullable structure still
 // goes to the existing whole-program search rather than being misclaimed.
 let mut pending=vec![(shape,String::new())];while let Some((shape,path))=pending.pop(){
  if shape["optional"]==true||shape["nullable"]==true{return false;}
  if shape["kind"]=="record"{let Some(fields)=shape["fields"].as_object()else{return false;};if fields.is_empty(){return false;}for(k,s)in fields.iter().rev(){pending.push((s,format!("{path}/{}",escape(k))));}continue;}
  let kind=match shape["kind"].as_str(){Some("integer")=>"integer",Some("number")=>"number",Some("boolean")=>"boolean",Some("string")=>"string",Some("array")=>"array",_=>return false};out.push(json!({"outputRolePath":path,"resultType":kind,"originalObservedOutputShape":shape}));
 }true
}
pub fn start(grammar:&Value,fit:&Value,shape:&Value)->R<Option<Value>>{
 if shape["kind"]!="record"{return Ok(None);}
 let mut roles=Vec::new();if !leaves(shape,&mut roles)||roles.len()<2{return Ok(None);}
 let rows=fit.as_array().ok_or("E_TYPE: actual original structured construction observations")?;
 if rows.is_empty()||rows.iter().any(|r|r["partition"]!="fit"||roles.iter().any(|p|p["outputRolePath"].as_str().is_none_or(|path|r["output"].pointer(path).is_none()))){
  return Err("E_EVIDENCE: exact original structured fit output roles unavailable".into());
 }
 let body=json!({"schema":"asterion.control.structured-source-mechanism-construction/1","originalFitDigest":sha(&fit.to_string()),
  "originalGrammarDigest":sha(&grammar.to_string()),"originalRequiredOutputShape":shape,"outputRoles":roles,"at":0,"child":null,"actualFieldCandidates":[]});
 Ok(Some(seal(&body)))
}
fn projected(fit:&Value,path:&str)->R<Vec<Value>>{
 let mut rows=Vec::new();
 for r in fit.as_array().ok_or("E_TYPE: original fit cases")?{
  if r["partition"]!="fit"{return Err("E_SCOPE: independent outcome cannot enter structured field construction".into());}
  let value=r["output"].pointer(path).ok_or("E_EVIDENCE: original observed field outcome unavailable")?.clone();
  let mut row=r.clone();row["output"]=value;rows.push(row);
 }Ok(rows)
}
fn leaf_grammar(grammar:&Value,kind:&str,path:&str,fit:&[Value])->R<Value>{
 let mut out=grammar.clone();out["start"]=json!(kind);
 // Invariance may be learned from actual varying construction inputs.
 // This is a general observed relation (constant output on the fit
 // extent), not a built-in answer. Whole original holdout still determines
 // whether it transfers to new cases.
 let values=fit.iter().map(|r|r["output"].to_string()).collect::<BTreeSet<_>>();
 let inputs=fit.iter().map(|r|r["input"].to_string()).collect::<BTreeSet<_>>();
 if values.len()==1&&inputs.len()>=2{
  let field_source=format!("observed-fit-invariant:{}",sha(&json!([path,fit.iter().map(|r|r["id"].clone()).collect::<Vec<_>>(),fit[0]["output"]]).to_string()));
  let roots=fit.iter().filter_map(|r|r["sourceRoot"].as_str()).collect::<BTreeSet<_>>();
  let mut provenance=roots.iter().map(|s|(*s).to_owned()).collect::<Vec<_>>();provenance.push(field_source.clone());
  out["productions"].as_array_mut().ok_or("E_TYPE: actual acquired grammar productions")?.push(json!({
   "id":format!("observed-invariant-{}",&sha(&field_source)[..24]),"resultType":kind,
   "template":{"op":"const","value":fit[0]["output"]},"requires":{},"sourceRoots":provenance}));
  out["sourceDigests"][field_source.as_str()]=json!(sha(&fit[0]["output"].to_string()));
 }
 Ok(out)
}
fn assemble(shape:&Value,path:&str,bodies:&BTreeMap<String,Value>)->R<Value>{
 // Postorder construction uses a renewable search's already-admitted role
 // inventory; nested original results are assembled without recursive depth
 // assumptions. Every child is consumed once and its original key retained.
 let mut pending=vec![(shape,path.to_owned(),false)];let mut built=BTreeMap::<String,Value>::new();while let Some((shape,path,ready))=pending.pop(){
  if shape["kind"]!="record"{built.insert(path.clone(),bodies.get(&path).cloned().ok_or("E_EVIDENCE: independently constructed original output role missing")?);continue;}
  let fields=shape["fields"].as_object().ok_or("E_TYPE: original observed record structure")?;
  if !ready{pending.push((shape,path.clone(),true));for(k,v)in fields.iter().rev(){pending.push((v,format!("{path}/{}",escape(k)),false));}continue;}
  let mut output=BTreeMap::new();for k in fields.keys(){let child=format!("{path}/{}",escape(k));output.insert(k.clone(),built.remove(&child).ok_or("E_EVIDENCE: independently constructed original nested output role missing")?);}built.insert(path,json!({"op":"record","fields":output}));
 }built.remove(path).ok_or("E_EVIDENCE: assembled original output unavailable".into())
}
fn composed(state:&Value,fit:&Value)->R<Value>{
 let roles=state["outputRoles"].as_array().ok_or("E_INTEGRITY: original structured output roles")?;
 let candidates=state["actualFieldCandidates"].as_array().ok_or("E_INTEGRITY: structured field candidates")?;
 if roles.len()!=candidates.len(){return Err("E_INVARIANT: all original output roles must be constructed".into());}
 let mut bodies=BTreeMap::new();let mut functions=BTreeMap::new();let mut training=BTreeSet::new();let mut receipts=Vec::new();
 let mut repeated=BTreeMap::<String,Vec<String>>::new();
 for(role,row)in roles.iter().zip(candidates){
  let path=role["outputRolePath"].as_str().ok_or("E_TYPE: original output path")?;
  let candidate=&row["candidate"];let program=&candidate["program"];
  if row["outputRolePath"]!=path||candidate["fit"]["allObservedCasesMatched"]!=true||
   candidate["programDigest"]!=json!(engineering::digest("control.engineering.source",program)?){return Err("E_EVIDENCE: actual original field construction did not fit".into());}
  engineering::validate_owned_execution(program)?;
  for(name,definition)in program["functions"].as_object().into_iter().flatten(){
   if functions.insert(name.clone(),definition.clone()).is_some_and(|prior|prior!=*definition){return Err("E_DEPENDENCY: independently constructed field programs disagree on exact source function identity".into());}
  }
  training.extend(candidate["trainingRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
  bodies.insert(path.to_owned(),program["body"].clone());
  repeated.entry(sha(&program["body"].to_string())).or_default().push(path.to_owned());
  receipts.push(json!({"originalOutputRolePath":path,"actualFieldProgramDigest":candidate["programDigest"],
   "actualFitObservationIds":candidate["fit"]["observations"],"actualOriginalFieldFitMatched":true,"independentOutcomeEvidenceEstablished":false,
   "actualSourceProductionDerivation":candidate["productionDerivation"]}));
 }
 // Every leaf expression is eagerly evaluated to form the final record.
 // Identical complete pure leaf programs can therefore share one binding;
 // no lazy inner branches are hoisted or assumed total.
 let mut bindings=Vec::new();
 for(pin,paths)in repeated{
  if paths.len()<2{continue;}
  let name=format!("shared_structured_result_{}",&pin[..24]);let value=bodies[&paths[0]].clone();
  bindings.push(json!({"name":name,"value":value}));
  for path in paths{bodies.insert(path,json!({"op":"var","name":name}));}
 }
 let body=assemble(&state["originalRequiredOutputShape"],"",&bodies)?;
 let body=if bindings.is_empty(){body}else{json!({"op":"let","bindings":bindings,"body":body})};
 let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,"body":body});
 engineering::validate_owned_execution(&program)?;
 training.extend(fit.as_array().into_iter().flatten().filter_map(|r|r["sourceRoot"].as_str()).map(str::to_owned));
 Ok(json!({"schema":"asterion.control.constructed-procedure/1","program":program,"programDigest":engineering::digest("control.engineering.source",&program)?,
  "constructedBy":"native-factorized-structured-source-production-search","constructionMechanisms":["observed output shape decomposition","source-acquired typed field program composition","exact pure whole record assembly"],
  "actualFieldFitConstructionReceipts":receipts,"trainingRoots":training,"fit":{"observations":fit.as_array().into_iter().flatten().map(|r|r["id"].clone()).collect::<Vec<_>>(),
   "allObservedFieldCasesMatched":true,"wholeProgramFitReplayEstablished":false,"actualWholeProgramQualificationPending":true},
  "independentQualification":false,"activationAuthorized":false,"generalEngineeringQualified":false}))
}
pub fn resume(cursor:&Value,grammar:&Value,fit:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 stop(c)?;let mut v=unseal(cursor)?;
 if v["schema"]!="asterion.control.structured-source-mechanism-construction/1"||v["originalFitDigest"]!=sha(&fit.to_string())||v["originalGrammarDigest"]!=sha(&grammar.to_string()){
  return Err("E_SCOPE: exact structured construction evidence or vocabulary changed".into());
 }
 let roles=v["outputRoles"].as_array().ok_or("E_INTEGRITY: original output role decomposition")?;
 let at=v["at"].as_u64().unwrap_or(u64::MAX)as usize;
 if at>roles.len()||v["actualFieldCandidates"].as_array().is_none_or(|a|a.len()!=at){return Err("E_INTEGRITY: structured construction role continuation".into());}
 if at==roles.len(){return Ok(json!({"state":"candidate","candidate":composed(&v,fit)?,"candidateWholeOriginalOutputAssessmentRequired":true}));}
 let role=roles[at].clone();let path=role["outputRolePath"].as_str().ok_or("E_TYPE: original output role path")?;
 let observations=projected(fit,path)?;
 let kind=role["resultType"].as_str().ok_or("E_TYPE: original output role type")?;
 let local=leaf_grammar(grammar,kind,path,&observations)?;
 if v["child"].is_null(){
  v["child"]=engineering::start_search(&json!({"grammar":local,"observations":observations}),false)?;
  super::goal_competence_acquisition::reset_acquired_fit_priority(&mut v);
 }
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let held=(v.to_string().len()as u64).saturating_mul(4).saturating_add(65536);
 let available=memory.checked_sub(held).filter(|m|*m>0).ok_or("E_RESOURCE: actual independently derived field candidate memory")?;
 let mut quantum=grant.clone();quantum["memoryBytes"]=json!(available);
 let result=super::goal_competence_acquisition::resume_acquired_fit_search(&mut v,&local,&json!(observations),&quantum,c)?;
 if result["state"]=="suspended"{
  v["child"]=result["checkpoint"].clone();
 }else if result["state"]=="candidate"{
  v["actualFieldCandidates"].as_array_mut().unwrap().push(json!({"outputRolePath":path,"candidate":result["candidate"]}));
  v["at"]=json!(at+1);v["child"]=Value::Null;super::goal_competence_acquisition::reset_acquired_fit_priority(&mut v);
 }else{return Ok(json!({"state":"structured-field-construction-unresolved","unresolvedOriginalOutputRole":role,
   "actualOriginalFieldSearchDisposition":result,"noIndependentLabelsConsulted":true}));}
 Ok(json!({"state":"suspended","checkpoint":seal(&v),"actualCompletedOutputRoleCount":v["at"],
   "originalOutputRoleCount":v["outputRoles"].as_array().map(Vec::len).unwrap_or(0),"noIndependentLabelsConsulted":true}))
}
