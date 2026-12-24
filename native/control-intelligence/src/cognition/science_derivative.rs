//! Derive executable symbolic sensitivities from an exact original numeric
//! source program, including owned callable/lexical composition. Structural
//! calculus rules preserve explicit differential domains; independent finite
//! differences corroborate numerical evaluation, not a proof of all real inputs.
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn c(v:Value)->Value{json!({"op":"const","value":v})}fn zero()->Value{c(json!(0.0))}fn one()->Value{c(json!(1.0))}
fn ar(op:&str,args:Vec<Value>)->Value{json!({"op":"arithmetic","operator":op,"args":args})}
fn cmp(op:&str,a:Value,b:Value)->Value{json!({"op":"compare","operator":op,"args":[a,b]})}
fn iff(condition:Value,a:Value,b:Value)->Value{json!({"op":"if","condition":condition,"then":a,"else":b})}
fn literal(v:&Value)->Option<f64>{if v["op"]=="const"{v["value"].as_f64()}else{None}}
fn sum(mut v:Vec<Value>)->Value{v.retain(|x|literal(x)!=Some(0.));if v.is_empty(){zero()}else if v.len()==1{v.remove(0)}else{ar("add",v)}}
fn product(mut v:Vec<Value>)->Value{if v.iter().any(|x|literal(x)==Some(0.)){return zero();}v.retain(|x|literal(x)!=Some(1.));if v.is_empty(){one()}else if v.len()==1{v.remove(0)}else{ar("mul",v)}}
fn sub(a:Value,b:Value)->Value{if a==b{zero()}else if literal(&b)==Some(0.){a}else{ar("sub",vec![a,b])}}
fn divide(a:Value,b:Value)->Value{if literal(&a)==Some(0.){zero()}else if literal(&b)==Some(1.){a}else{ar("div",vec![a,b])}}
fn pow(a:Value,b:Value)->Value{if literal(&b)==Some(0.){one()}else if literal(&b)==Some(1.){a}else{ar("pow",vec![a,b])}}
fn truth()->Value{c(json!(true))}
fn and(mut xs:Vec<Value>)->Value{xs.retain(|x|x!=&truth());if xs.is_empty(){truth()}else if xs.len()==1{xs.remove(0)}else{json!({"op":"and","items":xs})}}
fn nonzero(x:Value)->Value{cmp("ne",x,zero())}fn positive(x:Value)->Value{cmp("gt",x,zero())}
fn pointer(s:&str)->bool{(s.is_empty()||s.starts_with('/'))&&s.len()<=256}
fn unptr(s:&str)->String{s.replace("~1","/").replace("~0","~")}
fn select(mut base:Value,path:&str)->Result<Value,String>{
 if path.is_empty(){return Ok(base);}if !pointer(path){return Err("E_TYPE: symbolic numerical source pointer".into());}
 if base["op"]=="input"{let origin=base["path"].as_str().unwrap_or("");return Ok(json!({"op":"input","path":format!("{origin}{path}")}));}
 for key in path.trim_start_matches('/').split('/'){let k=unptr(key);base=match base["op"].as_str(){Some("record")=>base["fields"].get(&k).cloned().ok_or("E_SOURCE: symbolic record field missing")?,Some("array")=>base["items"].as_array().and_then(|a|k.parse::<usize>().ok().and_then(|i|a.get(i))).cloned().ok_or("E_SOURCE: symbolic array field missing")?,Some("const")=>c(base["value"].pointer(&format!("/{key}")).cloned().ok_or("E_SOURCE: original constant field missing")?),_=>return Err("E_UNSUPPORTED: symbolic differentiation of dynamically selected numeric field".into())};}
 Ok(base)
}
fn normalize(node:&Value,env:&BTreeMap<String,Value>,functions:&Value,stack:&mut BTreeSet<String>,fuel:&mut usize,depth:usize,cancel:&AtomicBool)->Result<Value,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: symbolic differentiation".into());}if depth>128||*fuel==0{return Err("E_RESOURCE: symbolic owned source expansion".into());}*fuel-=1;
 let op=node["op"].as_str().ok_or("E_TYPE: numeric source node")?;
 match op{
 "input"|"const"=>Ok(node.clone()),
 "var"=>env.get(node["name"].as_str().ok_or("E_TYPE: source variable")?).cloned().ok_or("E_SCOPE: original lexical symbol".into()),
 "get"=>select(normalize(&node["value"],env,functions,stack,fuel,depth+1,cancel)?,node["path"].as_str().ok_or("E_TYPE: exact source get pointer")?),
 "let"=>{let mut local=env.clone();for b in node["bindings"].as_array().ok_or("E_TYPE: source lexical bindings")?{let name=b["name"].as_str().ok_or("E_TYPE: binding name")?;let value=normalize(&b["value"],&local,functions,stack,fuel,depth+1,cancel)?;local.insert(name.into(),value);}normalize(&node["body"],&local,functions,stack,fuel,depth+1,cancel)},
 "call"=>{let name=node["name"].as_str().ok_or("E_TYPE: source callable")?;let f=&functions[name];let params=f["parameters"].as_array().ok_or("E_SOURCE: owned source callable missing")?;let args=node["args"].as_array().ok_or("E_TYPE: source callable args")?;if params.len()!=args.len(){return Err("E_TYPE: source callable arity".into());}
  // Normalize actual caller arguments before entering callee to preserve
  // lexical identity; no global variable guesses.
  let mut local=BTreeMap::new();for(p,a)in params.iter().zip(args){local.insert(p.as_str().ok_or("E_TYPE: source callable parameter")?.to_owned(),normalize(a,env,functions,stack,fuel,depth+1,cancel)?);}if !stack.insert(name.into()){return Err("E_UNSUPPORTED: recursive source differentiation requires a separate recurrence proof".into());}let result=normalize(&f["body"],&local,functions,stack,fuel,depth+1,cancel);stack.remove(name);result},
 "arithmetic"|"compare"|"and"|"or"|"not"|"if"|"assert"|"record"|"array"=>{let mut result=node.clone();for(key,value)in node.as_object().unwrap(){match key.as_str(){
  "args"|"items"=>result[key]=json!(value.as_array().ok_or("E_TYPE: original operand list")?.iter().map(|x|normalize(x,env,functions,stack,fuel,depth+1,cancel)).collect::<Result<Vec<_>,_>>()?),
  "fields"=>result[key]=json!(value.as_object().ok_or("E_TYPE: source record fields")?.iter().map(|(k,x)|Ok((k.clone(),normalize(x,env,functions,stack,fuel,depth+1,cancel)?))).collect::<Result<BTreeMap<_,_>,String>>()?),
  "condition"|"then"|"else"|"value"=>result[key]=normalize(value,env,functions,stack,fuel,depth+1,cancel)?,_=>{}
 }}Ok(result)},
 _=>Err(format!("E_UNSUPPORTED: calculus of source operation {op} requires a new differentiation law")),
 }
}
fn depends(node:&Value,wrt:&str)->bool{match node{Value::Object(m)=>if node["op"]=="input"{{let p=node["path"].as_str().unwrap_or("");p==wrt||wrt.starts_with(&(p.to_owned()+"/"))||p.starts_with(&(wrt.to_owned()+"/"))}}else if node["op"]=="const"{false}else{m.values().any(|v|depends(v,wrt))},Value::Array(a)=>a.iter().any(|v|depends(v,wrt)),_=>false}}
fn constant_derivative(value:&Value)->Result<Value,String>{match value{Value::Number(_)=>Ok(zero()),Value::Object(m)=>Ok(json!({"op":"record","fields":m.iter().map(|(k,v)|Ok((k.clone(),constant_derivative(v)?))).collect::<Result<BTreeMap<_,_>,String>>()?})),Value::Array(a)=>Ok(json!({"op":"array","items":a.iter().map(constant_derivative).collect::<Result<Vec<_>,_>>()?})),_=>Err("E_TYPE: differentiation requires numeric source result".into())}}
struct Derived{value:Value,guard:Value}
fn diff(node:&Value,wrt:&str,rules:&mut BTreeMap<String,usize>,fuel:&mut usize,depth:usize)->Result<Derived,String>{
 if depth>128||*fuel==0{return Err("E_RESOURCE: symbolic derivative expansion".into());}*fuel-=1;
 let op=node["op"].as_str().ok_or("E_TYPE: normalized numeric source")?;
 match op{
 "const"=>Ok(Derived{value:constant_derivative(&node["value"])?,guard:truth()}),
 "input"=>Ok(Derived{value:if node["path"].as_str().unwrap_or("")==wrt{one()}else{zero()},guard:truth()}),
 "record"=>{let mut fields=BTreeMap::new();let mut checks=vec![];for(k,x)in node["fields"].as_object().ok_or("E_TYPE: numeric source record")?{let d=diff(x,wrt,rules,fuel,depth+1)?;fields.insert(k.clone(),d.value);checks.push(d.guard);}Ok(Derived{value:json!({"op":"record","fields":fields}),guard:and(checks)})},
 "array"=>{let mut items=vec![];let mut checks=vec![];for x in node["items"].as_array().ok_or("E_TYPE: numeric source array")?{let d=diff(x,wrt,rules,fuel,depth+1)?;items.push(d.value);checks.push(d.guard);}Ok(Derived{value:json!({"op":"array","items":items}),guard:and(checks)})},
 "if"=>{if depends(&node["condition"],wrt){return Err("E_UNSUPPORTED: variable-dependent branch boundary requires piecewise differential proof".into());}let a=diff(&node["then"],wrt,rules,fuel,depth+1)?;let b=diff(&node["else"],wrt,rules,fuel,depth+1)?;*rules.entry("independent-piecewise-condition".into()).or_default()+=1;Ok(Derived{value:iff(node["condition"].clone(),a.value,b.value),guard:iff(node["condition"].clone(),a.guard,b.guard)})},
 "assert"=>{if depends(&node["condition"],wrt){return Err("E_UNSUPPORTED: variable-dependent source assertion requires differential domain proof".into());}let mut d=diff(&node["value"],wrt,rules,fuel,depth+1)?;d.guard=and(vec![node["condition"].clone(),d.guard]);Ok(d)},
 "arithmetic"=>{
  let args=node["args"].as_array().ok_or("E_TYPE: normalized arithmetic operands")?;let operator=node["operator"].as_str().ok_or("E_TYPE: arithmetic operator")?;
  let derivatives=args.iter().map(|x|diff(x,wrt,rules,fuel,depth+1)).collect::<Result<Vec<_>,_>>()?;let mut guards=derivatives.iter().map(|d|d.guard.clone()).collect::<Vec<_>>();let d=derivatives.iter().map(|d|d.value.clone()).collect::<Vec<_>>();
  let unary=||if args.len()==1{Ok((args[0].clone(),d[0].clone()))}else{Err("E_TYPE: unary calculus arity")};let binary=||if args.len()==2{Ok((args[0].clone(),args[1].clone(),d[0].clone(),d[1].clone()))}else{Err("E_TYPE: binary calculus arity")};
  let value=match operator{
   "add"=>sum(d),"sub"=>{let(_,_,a,b)=binary()?;sub(a,b)},
   "mul"=>{let mut terms=vec![];for(i,derivative)in d.iter().enumerate(){if literal(derivative)==Some(0.){continue;}let mut factors=args.clone();factors[i]=derivative.clone();terms.push(product(factors));}sum(terms)},
   "div"=>{let(a,b,da,db)=binary()?;guards.push(nonzero(b.clone()));divide(sub(product(vec![da,b.clone()]),product(vec![a,db])),pow(b,c(json!(2.))))},
   "neg"=>{let(_,da)=unary()?;product(vec![c(json!(-1.)),da])},
   "pow"=>{let(a,b,da,db)=binary()?;if let Some(n)=literal(&b){if n.fract()!=0.{guards.push(positive(a.clone()));}else if n<0.{guards.push(nonzero(a.clone()));}if n==0.{zero()}else{product(vec![c(json!(n)),pow(a,c(json!(n-1.))),da])}}
    else{guards.push(positive(a.clone()));product(vec![pow(a.clone(),b.clone()),sum(vec![product(vec![db,ar("log",vec![a.clone()])]),divide(product(vec![b,da]),a)])])}},
   "exp"=>{let(a,da)=unary()?;product(vec![ar("exp",vec![a]),da])},
   "log"=>{let(a,da)=unary()?;guards.push(positive(a.clone()));divide(da,a)},
   "sqrt"=>{let(a,da)=unary()?;guards.push(positive(a.clone()));divide(da,product(vec![c(json!(2.)),ar("sqrt",vec![a])]))},
   "sin"=>{let(a,da)=unary()?;product(vec![ar("cos",vec![a]),da])},
   "cos"=>{let(a,da)=unary()?;product(vec![c(json!(-1.)),ar("sin",vec![a]),da])},
   "abs"=>{let(a,da)=unary()?;guards.push(nonzero(a.clone()));iff(positive(a),da.clone(),product(vec![c(json!(-1.)),da]))},
   "acos"=>{let(a,da)=unary()?;guards.push(cmp("gt",a.clone(),c(json!(-1.))));guards.push(cmp("lt",a.clone(),one()));divide(product(vec![c(json!(-1.)),da]),ar("sqrt",vec![sub(one(),pow(a,c(json!(2.))))]))},
   "atan2"=>{let(y,x,dy,dx)=binary()?;let norm=sum(vec![pow(x.clone(),c(json!(2.))),pow(y.clone(),c(json!(2.)))]);guards.push(positive(norm.clone()));guards.push(json!({"op":"or","items":[nonzero(y.clone()),positive(x.clone())]}));divide(sub(product(vec![x,dy]),product(vec![y,dx])),norm)},
   "floor"|"ceil"=>{let(a,_)=unary()?;guards.push(cmp("ne",a.clone(),ar("floor",vec![a])));zero()},
   _=>return Err(format!("E_UNSUPPORTED: symbolic derivative law for {operator}")),
  };*rules.entry(operator.into()).or_default()+=1;Ok(Derived{value,guard:and(guards)})
 },_=>Err(format!("E_UNSUPPORTED: derivative of {op}"))
 }
}
fn wrap_entry(source:&Value,entry:&Value)->Result<Value,String>{
 if entry.is_null(){return Ok(source.clone());}let name=entry["function"].as_str().ok_or("E_TYPE: source callable entry")?;let f=&source["functions"][name];let params=f["parameters"].as_array().ok_or("E_SOURCE: source callable entry missing")?;let mapping=entry["parameterInputPaths"].as_object().ok_or("E_TYPE: source callable input binding")?;
 if params.len()!=mapping.len(){return Err("E_TYPE: exact callable parameter mapping".into());}let arguments=params.iter().map(|p|{let path=mapping.get(p.as_str().ok_or("E_TYPE: parameter name")?).and_then(Value::as_str).filter(|s|pointer(s)).ok_or("E_TYPE: explicit original input pointer")?;Ok(json!({"op":"input","path":path}))}).collect::<Result<Vec<_>,String>>()?;
 let mut program=source.clone();program["body"]=json!({"op":"call","name":name,"args":arguments});Ok(program)
}
fn numeric_diff(a:&Value,b:&Value,den:f64)->Option<Value>{match(a,b){(Value::Number(x),Value::Number(y))=>{let v=(x.as_f64()?-y.as_f64()?)/den;v.is_finite().then(||json!(v))},(Value::Object(x),Value::Object(y)) if x.len()==y.len()=>Some(json!(x.iter().map(|(k,v)|numeric_diff(v,y.get(k)?,den).map(|d|(k.clone(),d))).collect::<Option<BTreeMap<_,_>>>()?)),(Value::Array(x),Value::Array(y))if x.len()==y.len()=>Some(json!(x.iter().zip(y).map(|(a,b)|numeric_diff(a,b,den)).collect::<Option<Vec<_>>>()?)),_=>None}}
fn close(symbolic:&Value,fine:&Value,coarse:&Value)->Option<f64>{match(symbolic,fine,coarse){(Value::Number(x),Value::Number(y),Value::Number(z))=>{let(x,y,z)=(x.as_f64()?,y.as_f64()?,z.as_f64()?);let error=(x-y).abs();(error<=1e-6*(1.+x.abs())+5.*(y-z).abs()).then_some(error)},
 (Value::Object(x),Value::Object(y),Value::Object(z))if x.len()==y.len()&&x.len()==z.len()=>x.iter().map(|(k,v)|close(v,y.get(k)?,z.get(k)?)).try_fold(0.0f64,|a,b|Some(a.max(b?))),
 (Value::Array(x),Value::Array(y),Value::Array(z))if x.len()==y.len()&&x.len()==z.len()=>x.iter().zip(y).zip(z).map(|((x,y),z)|close(x,y,z)).try_fold(0.0f64,|a,b|Some(a.max(b?))),_=>None}}
fn run(p:&Value,input:&Value,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{let r=super::continuation::run(p,input,grant,cancel)?;Ok((r["state"]=="completed").then(||r["result"].clone()))}
pub(super) fn differentiate(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let root=q["sourceRoot"].as_str().filter(|s|!s.is_empty()).ok_or("E_EVIDENCE: original calculus source")?;let source=&q["program"];
 let pin=asterion_store::operative::digest("control.target-source-program",source).map_err(|e|e.to_string())?;
 if q.get("programDigest").is_some_and(|p|p!=&json!(pin)){return Err("E_EVIDENCE: original numerical source identity changed".into());}
 crate::cognition::engineering::validate_owned_execution(source)?;let entry=wrap_entry(source,&q["entry"])?;let mut fuel=16384;
 let normalized=normalize(&entry["body"],&BTreeMap::new(),&entry["functions"],&mut BTreeSet::new(),&mut fuel,0,cancel)?;
 let paths=q["differentiateWithRespectTo"].as_array().ok_or("E_TYPE: original numerical variable pointers")?.iter().map(|p|p.as_str().filter(|s|pointer(s)).map(str::to_owned).ok_or("E_TYPE: original differentiable input pointer")).collect::<Result<Vec<_>,_>>()?;
 if paths.is_empty()||paths.len()>8||paths.iter().collect::<BTreeSet<_>>().len()!=paths.len(){return Err("E_TYPE: 1–8 distinct numerical derivative variables required".into());}
 let mut rules=BTreeMap::new();let mut outputs=vec![];let mut domains=vec![];for path in &paths{let mut fuel=16384;let d=diff(&normalized,path,&mut rules,&mut fuel,0)?;domains.push(json!({"inputPath":path,"differentialDomain":d.guard}));outputs.push(json!({"op":"record","fields":{"inputPath":c(json!(path)),"value":{"op":"assert","condition":d.guard,"code":"E_DIFFERENTIAL_DOMAIN","value":d.value}}}));}
 let original_body=entry["body"].clone();let original_text=entry.to_string();let mut name="original_numeric_value".to_owned();while original_text.contains(&name){name.push('_');}
 let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":entry["functions"].as_object().cloned().unwrap_or_default(),"body":{"op":"let","bindings":[{"name":name,"value":original_body}],"body":{"op":"record","fields":{"value":{"op":"var","name":name},"derivatives":{"op":"array","items":outputs}}}}});
 crate::cognition::engineering::validate_owned_execution(&program)?;
 let inputs=q["qualificationInputs"].as_array().ok_or("E_EVIDENCE: independent numerical differentiation inputs")?;if !(2..=64).contains(&inputs.len()){return Err("E_EVIDENCE: 2–64 independent qualification inputs required".into());}
 let mut grant=q.get("grant").cloned().unwrap_or(json!({}));if !grant.is_object(){return Err("E_TYPE: differentiation grant".into());}if grant["steps"].is_null(){grant["steps"]=json!(3000000);}if grant["memoryBytes"].is_null(){grant["memoryBytes"]=json!(128<<20);}
 let mut evidence=vec![];let mut matched=0;let mut domain_reject=0;
 for original in inputs{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: symbolic derivative qualification".into());}let Some(primal)=run(&entry,original,&grant,cancel)?else{continue;};
  let native=super::continuation::run(&program,original,&grant,cancel)?;if native["state"]!="completed"{if native["state"]=="blocked"&&native["blocker"]["detail"].as_str().is_some_and(|s|s.contains("E_DIFFERENTIAL_DOMAIN")){domain_reject+=1;evidence.push(json!({"input":original,"actualOriginal":primal,"differentialDomainRejected":true}));continue;}return Err(format!("E_EVIDENCE: actual symbolic derivative execution incomplete: {}",native["blocker"]));}let candidate=native["result"].clone();
  if candidate["value"]!=primal{return Err("E_EVIDENCE: symbolic derivative program changed original numerical result".into());}
  let mut comparisons=vec![];for (i,path)in paths.iter().enumerate(){let x=original.pointer(path).and_then(Value::as_f64).ok_or("E_TYPE: independent derivative input not a numeric scalar")?;let h=1e-5*(1.+x.abs());
   let estimate=|scale:f64|->Result<Option<Value>,String>{let delta=h*scale;let mut plus=original.clone();let mut minus=original.clone();*plus.pointer_mut(path).ok_or("E_TYPE: original derivative pointer")?=json!(x+delta);*minus.pointer_mut(path).ok_or("E_TYPE: original derivative pointer")?=json!(x-delta);
    let(a,b)=(run(&entry,&plus,&grant,cancel)?,run(&entry,&minus,&grant,cancel)?);Ok(a.zip(b).and_then(|(a,b)|numeric_diff(&a,&b,2.*delta)))};
   let(Some(fine),Some(coarse))=(estimate(1.)?,estimate(2.)?)else{continue;};let symbolic=&candidate["derivatives"][i]["value"];let Some(error)=close(symbolic,&fine,&coarse)else{return Err("E_EVIDENCE: actual symbolic derivative differs from independent numerical source perturbation".into());};
   comparisons.push(json!({"inputPath":path,"actualSymbolicDerivative":symbolic,"independentFineCentralDifference":fine,"independentCoarseCentralDifference":coarse,"maximumAbsoluteDifference":error}));matched+=1;
  }
  evidence.push(json!({"input":original,"actualOriginal":primal,"actualSymbolicOutput":candidate,"independentDerivativeChecks":comparisons}));
 }
 if matched<paths.len()*2{return Err("E_EVIDENCE: insufficient independent interior derivative qualification".into());}
 Ok(json!({"schema":"asterion.control.native-symbolic-differentiation/1","state":"native-symbolic-derivative-source-proposed","sourceRoot":root,"originalProgramDigest":pin,"originalSourcePreserved":true,"entry":q["entry"],"program":program,"mechanismDigest":asterion_store::operative::digest("control.target-source-program",&program).map_err(|e|e.to_string())?,"differentialDomains":domains,"structuralCalculusRulesApplied":rules,"actualIndependentDerivativeChecks":matched,"actualDifferentialDomainRejections":domain_reject,"qualificationEvidence":evidence,"exactSymbolicRulesUnderAdmittedDomains":true,"floatingNumericalQualificationIsNotGlobalProof":true,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
}

/// Normalize pure source to an explicit numerical expression, preserving the
/// same admitted calculus-domain restrictions and original callable semantics.
pub(super) fn normalized_numeric_body(program:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let mut fuel=16384;
 normalize(&program["body"],&BTreeMap::new(),&program["functions"],&mut BTreeSet::new(),&mut fuel,0,cancel)
}
