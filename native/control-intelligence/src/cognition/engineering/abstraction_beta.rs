//! Exact beta reduction for generalized native shared-source abstractions.
//! Permit only already-bound immutable scalar variable references and inert
//! scalar constants as actual arguments. The helper is an expression with
//! no local binders, ambient inputs, indirect calls or eager effectful nodes.
//! This is an exact structural restoration proof, not sample-based equality.
use super::{analysis,digest,nonempty};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn scalar_literal(v:&Value)->bool{v.as_object().is_some_and(|o|o.len()==2)&&v["op"]=="const"&&(v["value"].is_boolean()||v["value"].is_string()||v["value"].as_i64().is_some()||v["value"].as_u64().is_some())}
fn substitute(node:&Value,env:&BTreeMap<String,Value>,cancel:&AtomicBool,depth:usize)->Result<Value,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native generalized abstraction beta proof".into());}if depth>256{return Err("E_RESOURCE: generalized abstraction expression depth".into());}let op=nonempty(node,"op")?;let mut output=node.clone();
 match op.as_str(){
  "const"=>if scalar_literal(node){return Ok(output);}else{return Err("E_UNSUPPORTED: generalized abstraction inert scalar expression required".into());},
  "var"=>{let name=nonempty(node,"name")?;return env.get(&name).cloned().ok_or("E_SCOPE: generalized abstraction expression contains an unbound value".into());},
  "if"=>for k in ["condition","then","else"]{output[k]=substitute(&node[k],env,cancel,depth+1)?;},
  "not"=>output["value"]=substitute(&node["value"],env,cancel,depth+1)?,
  "and"|"or"|"compare"|"array"=>{let key=if op=="compare"{"args"}else{"items"};let args=node[key].as_array().ok_or("E_SCOPE: generalized abstraction expression operand extent")?;output[key]=json!(args.iter().map(|arg|substitute(arg,env,cancel,depth+1)).collect::<Result<Vec<_>,_>>()?);},
  _=>return Err(format!("E_UNSUPPORTED: generalized abstraction helper expression {op}")),
 }Ok(output)
}
fn restore_internal(program:&Value,native:&str,root_formals:Option<&BTreeSet<String>>,cancel:&AtomicBool)->Result<(Value,Value),String>{
 analysis::pure_closed(program)?;let function=program["functions"].get(native).ok_or("E_SCOPE: generalized shared native declaration absent")?;let params=function["parameters"].as_array().ok_or("E_SCOPE: generalized abstraction formal extent")?;let (nodes,_)=analysis::inspect_nodes(program,None)?;let helper=format!("/functions/{}/body",analysis::escape(native));let mut calls=vec![];let mut restored=program.clone();
 for n in nodes.iter().filter(|n|n.operation=="call"){let call=program.pointer(&n.path).ok_or("E_INVARIANT: generalized shared callable site")?;if call["name"]!=native{continue;}if n.path==helper||n.path.strip_prefix(&helper).is_some_and(|v|v.starts_with('/')){return Err("E_UNSUPPORTED: recursive generalized abstraction".into());}
  let args=call["args"].as_array().filter(|a|a.len()==params.len()).ok_or("E_SCOPE: generalized abstraction argument extent")?;let mut map=BTreeMap::new();let mut bound=vec![];
  for (param,arg) in params.iter().zip(args){let parameter=param.as_str().ok_or("E_SCOPE: generalized abstraction original formal identity")?;let evidence=if arg["op"]=="var"&&arg.as_object().is_some_and(|o|o.len()==2){let caller=nonempty(arg,"name")?;json!({"inventedParameter":parameter,"originalCallerVariable":caller,"actualLexicalDefinition":n.lexical_definitions.get(&caller).ok_or("E_SCOPE: generalized abstraction caller capture not lexically bound")?})}else if scalar_literal(arg){json!({"inventedParameter":parameter,"originalInertScalarLiteral":arg["value"],"noEagerComputation":true})}else if arg["op"]=="input"&&arg.as_object().is_some_and(|o|o.len()==2)&&(n.path=="/body"||n.path.starts_with("/body/")){
      let formal=arg["path"].as_str().and_then(|v|v.strip_prefix('/')).filter(|v|!v.contains('/')&&!v.contains('~')).ok_or("E_SCOPE: original directly entered root requires one exact named formal input")?;
      if root_formals.is_none_or(|names|!names.contains(formal)){return Err("E_EVIDENCE: directly entered root input not in exact original mandatory typed formal signature".into());}
      json!({"inventedParameter":parameter,"originalDirectRootFormal":formal,"exactOriginalMandatoryInputProjection":true})
     }else{return Err("E_UNSUPPORTED: generalized abstraction would eagerly evaluate nonliteral caller computation".into());};if map.insert(parameter.to_owned(),arg.clone()).is_some(){return Err("E_SCOPE: generalized abstraction duplicate formal identity".into());}bound.push(evidence);}
  let body=substitute(&function["body"],&map,cancel,0)?;*restored.pointer_mut(&n.path).ok_or("E_INVARIANT: generalized abstraction call replacement")?=body;calls.push(json!({"actualCallPath":n.path,"arguments":bound}));
 }
 if calls.is_empty(){return Err("E_EVIDENCE: generalized abstraction has no actual call use".into());}restored["functions"].as_object_mut().ok_or("E_SCOPE: generalized abstraction function table")?.remove(native);analysis::pure_closed(&restored)?;Ok((restored.clone(),json!({"schema":"asterion.control.generalized-shared-source-beta-proof/1","state":"native-shared-abstraction-exact-beta-restored","originalProgramDigest":digest("control.engineering.source",program)?,"restoredProgramDigest":digest("control.engineering.source",&restored)?,"actualOriginalCallerCaptures":calls,"inertScalarLiteralArgumentsAdmitted":true,"exactOriginalMandatoryRootFormalsAdmitted":root_formals.is_some(),"nontrivialEagerArgumentEvaluationAdmitted":false,"captureAvoidingSubstitution":true,"activationAuthorized":false})))
}

pub(super) fn restore(program:&Value,native:&str,cancel:&AtomicBool)->Result<(Value,Value),String>{restore_internal(program,native,None,cancel)}
pub(super) fn restore_with_root_inputs(program:&Value,native:&str,original_formals:&Value,cancel:&AtomicBool)->Result<(Value,Value),String>{let formals=original_formals.as_array().ok_or("E_SCOPE: exact original directly entered source root formal signature")?;let names=formals.iter().map(|n|n.as_str().map(str::to_owned).ok_or("E_SCOPE: original named root formal identity".into())).collect::<Result<BTreeSet<String>,String>>()?;if names.len()!=formals.len(){return Err("E_SCOPE: original directly entered source root duplicate formal".into());}restore_internal(program,native,Some(&names),cancel)}
