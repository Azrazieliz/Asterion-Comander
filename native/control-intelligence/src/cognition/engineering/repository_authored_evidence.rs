//! Static extraction of existing repository-authored Python test evidence.
//! Test source is original data, never executed by the native engine. Only
//! exact literal fixtures, direct resolved source calls and qualified
//! assertion/exception observations are admitted. Unknown setup, decorators,
//! fixtures, dynamic imports and arbitrary external object behavior abstain.
use super::{digest,python_source,python_syntax};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn k(v:&Value)->&str{v["_type"].as_str().unwrap_or("")}
fn literal(v:&Value,env:&BTreeMap<String,Value>)->Option<Value>{
 match k(v){
  "Name"=>env.get(v["id"].as_str()?).cloned(),
  "Constant"=>{let x=v.get("value")?;(!x.is_object()&&!x.is_array()).then(||x.clone())},
  "Tuple"|"List"=>Some(json!(v["elts"].as_array()?.iter().map(|n|literal(n,env)).collect::<Option<Vec<_>>>()?)),
  "UnaryOp" if k(&v["op"])=="USub"=>{let n=literal(&v["operand"],env)?;if let Some(i)=n.as_i64(){Some(json!(i.checked_neg()?))}else{Some(json!(-n.as_f64()?))}},
  "Dict"=>{let keys=v["keys"].as_array()?;let vals=v["values"].as_array()?.iter();let mut map=serde_json::Map::new();for(key,val)in keys.iter().zip(vals){let name=literal(key,env)?.as_str()?.to_owned();if map.insert(name,literal(val,env)?).is_some(){return None;}}Some(Value::Object(map))},
  _=>None,
 }
}
fn dotted(v:&Value)->Option<Vec<String>>{match k(v){"Name"=>Some(vec![v["id"].as_str()?.into()]),"Attribute"=>{let mut p=dotted(&v["value"])?;p.push(v["attr"].as_str()?.into());Some(p)},_=>None}}
fn imported_symbol(body:&[Value],module:&str,symbol:&str)->BTreeSet<String>{
 let mut names=BTreeSet::new();for row in body{if k(row)!="ImportFrom"||row["level"]!=0||row["module"]!=module{continue;}for alias in row["names"].as_array().into_iter().flatten(){if alias["name"]==symbol{if let Some(name)=alias["asname"].as_str().or_else(||alias["name"].as_str()){names.insert(name.into());}}}}names
}
fn import_conflicts(body:&[Value],aliases:&BTreeSet<String>,module:&str,symbol:&str,pytest:&BTreeSet<String>)->bool{
 for row in body{if !matches!(k(row),"ImportFrom"|"Import"){continue;}for alias in row["names"].as_array().into_iter().flatten(){
  let Some(local)=alias["asname"].as_str().or_else(||alias["name"].as_str()).map(|n|n.split('.').next().unwrap_or(n))else{continue;};
  if aliases.contains(local)&&!(k(row)=="ImportFrom"&&row["level"]==0&&row["module"]==module&&alias["name"]==symbol){return true;}
  if pytest.contains(local)&&!(k(row)=="Import"&&alias["name"]=="pytest"){return true;}
 }}false
}
fn pytest_aliases(body:&[Value])->BTreeSet<String>{
 let mut names=BTreeSet::new();for row in body{if k(row)!="Import"{continue;}for alias in row["names"].as_array().into_iter().flatten(){if alias["name"]=="pytest"{if let Some(name)=alias["asname"].as_str().or_else(||alias["name"].as_str()){names.insert(name.into());}}}}names
}
fn pytest_call(v:&Value,aliases:&BTreeSet<String>,suffix:&[&str])->bool{
 if k(v)!="Call"{return false;}dotted(&v["func"]).is_some_and(|p|p.len()==suffix.len()+1&&aliases.contains(&p[0])&&p[1..].iter().map(String::as_str).eq(suffix.iter().copied()))
}
fn test_fixtures(function:&Value,pytest:&BTreeSet<String>)->Option<Vec<BTreeMap<String,Value>>>{
 let args=&function["args"];if !args["vararg"].is_null()||!args["kwarg"].is_null()||!args["defaults"].as_array()?.is_empty()||!args["kwonlyargs"].as_array()?.is_empty(){return None;}
 let formal=args["posonlyargs"].as_array()?.iter().chain(args["args"].as_array()?).map(|v|v["arg"].as_str().map(str::to_owned)).collect::<Option<BTreeSet<_>>>()?;
 let decorators=function["decorator_list"].as_array()?;
 if decorators.is_empty(){return formal.is_empty().then(||vec![BTreeMap::new()]);}
 if decorators.len()!=1||!pytest_call(&decorators[0],pytest,&["mark","parametrize"]){return None;}
 let d=&decorators[0];let args=d["args"].as_array()?.as_slice();if args.len()!=2||!d["keywords"].as_array()?.is_empty(){return None;}
 let names=literal(&args[0],&BTreeMap::new())?;let names=names.as_str()?.split(',').map(str::trim).map(str::to_owned).collect::<Vec<_>>();
 if names.is_empty()||names.iter().any(String::is_empty)||names.iter().cloned().collect::<BTreeSet<_>>()!=formal||names.len()!=formal.len(){return None;}
 let rows=literal(&args[1],&BTreeMap::new())?;let mut result=vec![];
 for row in rows.as_array()?{
  let mut values=BTreeMap::new();
  if names.len()==1{values.insert(names[0].clone(),row.clone());}
  else{let data=row.as_array()?.as_slice();if data.len()!=names.len(){return None;}values.extend(names.iter().cloned().zip(data.iter().cloned()));}
  result.push(values);
 }Some(result)
}
fn input_call(call:&Value,aliases:&BTreeSet<String>,fixture:&BTreeMap<String,Value>,signature:&Value)->Option<Value>{
 if k(call)!="Call"||k(&call["func"])!="Name"||!aliases.contains(call["func"]["id"].as_str()?)||!signature["vararg"].is_null()||!signature["kwarg"].is_null(){return None;}
 let position=signature["positional"].as_array()?;let keyword=signature["keywordOnly"].as_array()?;let pos_only=signature["positionalOnly"].as_u64().unwrap_or(0)as usize;
 let mut args=vec![];for node in call["args"].as_array()?{if k(node)=="Starred"{args.extend(literal(&node["value"],fixture)?.as_array()?.iter().cloned());}else{args.push(literal(node,fixture)?);}}
 if args.len()>position.len(){return None;}
 let mut input=serde_json::Map::new();for (i,value)in args.into_iter().enumerate(){input.insert(position[i].as_str()?.into(),value);}
 for kw in call["keywords"].as_array()?{let name=kw["arg"].as_str()?;if position.iter().take(pos_only).any(|p|p==name)||!position.iter().chain(keyword).any(|p|p==name){return None;}if input.insert(name.into(),literal(&kw["value"],fixture)?).is_some(){return None;}}
 // No manufactured omitted-default or dynamic keyword behavior.
 if input.len()!=position.len()+keyword.len(){return None;}Some(Value::Object(input))
}
fn assertion_parts(assert:&Value)->Option<(&Value,&Value,&str)>{
 if k(assert)!="Assert"{return None;}let test=&assert["test"];
 if k(test)!="Compare"||test["ops"].as_array()?.len()!=1||test["comparators"].as_array()?.len()!=1{return None;}
 let op=k(&test["ops"][0]);if !matches!(op,"Eq"|"Is"){return None;}Some((&test["left"],&test["comparators"][0],op))
}
fn exception_path(v:&Value,alias:&str)->Option<Vec<String>>{
 if k(v)=="Name"&&v["id"]==alias{return Some(vec![]);}
 if k(v)=="Attribute"{let mut p=exception_path(&v["value"],alias)?;p.push(v["attr"].as_str()?.into());return Some(p);}
 if k(v)=="Subscript"&&k(&v["slice"])=="Constant"{let mut p=exception_path(&v["value"],alias)?;p.push(v["slice"]["value"].as_str()?.into());return Some(p);}None
}
fn statement_profile(body:&[Value])->bool{
 body.iter().all(|row|matches!(k(row),"ImportFrom"|"Assert"|"With"|"Pass")||(k(row)=="Expr"&&k(&row["value"])=="Constant"&&row["value"]["value"].is_string()))
}
fn local_rebinding(node:&Value,names:&BTreeSet<String>)->bool{
 if k(node)=="Name"&&matches!(node["ctx"]["_type"].as_str(),Some("Store"|"Del"))&&node["id"].as_str().is_some_and(|n|names.contains(n)){return true;}
 if k(node)=="arg"&&node["arg"].as_str().is_some_and(|n|names.contains(n)){return true;}
 match node{Value::Array(v)=>v.iter().any(|n|local_rebinding(n,names)),Value::Object(v)=>v.values().any(|n|local_rebinding(n,names)),_=>false}
}
fn source_case(file:&Value,function:&Value,statement:&Value,entry:&Value,input:Value,expectation:Value,fixture:&BTreeMap<String,Value>,evidence_lines:Vec<Value>)->Result<Value,String>{
 let source=file["source"].as_str().ok_or("E_SOURCE: exact authored test bytes")?;
 let body=json!({"sourcePath":file["path"],"sourceSha256":python_source::raw_digest(source),"testSymbol":function["name"],"testLine":function["lineno"],"assertionLine":statement["lineno"],"expectationEvidenceLines":evidence_lines,"targetModule":entry["module"],"targetSymbol":entry["symbol"],"literalFixtureBindings":fixture,"input":input,"expected":expectation,"originalRepositoryAuthoredEvidence":true,"independentOfCurrentNativeObjectiveGeneration":true,"authorIdentityVerified":false,"actualOriginalHostTestExecutedByNativeInference":false});
 Ok(json!({"id":digest("control.source.repository.authored-evidence",&body)?,"evidence":body}))
}
pub(super) fn discover(snapshot:&Value,entry:&Value,binding:&Value,memory:u64,c:&AtomicBool)->Result<(Vec<Value>,Value),String>{
 if entry["language"]=="cpp"{return control_source_compiler::c_values::discover_authored(&crate::reasoning::source::c_values::NativeSourceHost,snapshot,entry,binding,memory,c);}
 if entry["language"]=="rust"{return super::repository_rust_authored_evidence::discover(snapshot,entry,binding,memory,c);}
 if entry["language"]=="typescript"{return super::repository_typescript_authored_evidence::discover(snapshot,entry,binding,memory,c);}
 if entry["language"]!="python"{return Ok((vec![],json!({"state":"source-authored-profile-not-supported-for-language"})));}
 let Some(module)=entry["module"].as_str()else{return Ok((vec![],json!({"state":"original-target-module-unavailable"})));};let Some(symbol)=entry["symbol"].as_str()else{return Ok((vec![],json!({"state":"original-target-symbol-unavailable"})));};
 let mut results=vec![];let signature=&binding["signature"];let mut source_files=0usize;let mut parsed_files=0usize;let mut tests_seen=0usize;let mut admitted_tests=0usize;
 for file in snapshot["files"].as_array().into_iter().flatten(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: authored test source extraction".into());}
  let Some(path)=file["path"].as_str()else{continue;};let Some(source)=file["source"].as_str()else{continue;};
  let test_path=path.ends_with(".py")&&(path.starts_with("tests/")||path.rsplit('/').next().is_some_and(|n|n.starts_with("test_")||n.ends_with("_test.py")));
  if !test_path{continue;}source_files+=1;
  let syntax=match python_syntax::module(source,memory.min(64<<20)){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Err(e),Err(_)=>continue};
  let Some(body)=syntax["body"].as_array()else{continue;};parsed_files+=1;let pytest=pytest_aliases(body);let global_aliases=imported_symbol(body,module,symbol);
  for function in body{
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: authored test source extraction".into());}
   if k(function)!="FunctionDef"||!function["name"].as_str().is_some_and(|n|n.starts_with("test_")){continue;}tests_seen+=1;
   let Some(statements)=function["body"].as_array()else{continue;};if !statement_profile(statements){continue;}
   if statements.iter().filter(|v|k(v)=="ImportFrom").any(|row|row["level"]!=0||row["module"]!=module||row["names"].as_array().is_none_or(|names|names.iter().any(|a|a["name"]!=symbol))){continue;}
   let mut aliases=global_aliases.clone();aliases.extend(imported_symbol(statements,module,symbol));if aliases.is_empty(){continue;}
   let mut shadow=aliases.clone();shadow.extend(pytest.iter().cloned());
   if local_rebinding(function,&shadow)||import_conflicts(body,&aliases,module,symbol,&pytest)||import_conflicts(statements,&aliases,module,symbol,&pytest){continue;}
   if body.iter().filter(|row|!matches!(k(row),"FunctionDef"|"AsyncFunctionDef"|"ClassDef")).any(|row|local_rebinding(row,&shadow)){continue;}
   let Some(fixtures)=test_fixtures(function,&pytest)else{continue;};admitted_tests+=1;
   for fixture in &fixtures{for (at,statement)in statements.iter().enumerate(){
    if let Some((lhs,rhs,op))=assertion_parts(statement){
     if let (Some(input),Some(expected))=(input_call(lhs,&aliases,fixture,signature),literal(rhs,fixture)){
      if op=="Is"&&!expected.is_null()&&!expected.is_boolean(){continue;}
      results.push(source_case(file,function,statement,entry,input,json!({"kind":"return-literal","operator":op,"value":expected}),fixture,vec![statement["lineno"].clone()])?);
     }
    }
    if k(statement)!="With"{continue;}
    let Some(items)=statement["items"].as_array().filter(|v|v.len()==1)else{continue;};let item=&items[0];
    let raises=&item["context_expr"];if !pytest_call(raises,&pytest,&["raises"]){continue;}
    let Some(args)=raises["args"].as_array().filter(|v|v.len()==1)else{continue;};
    if k(&args[0])!="Name"||!raises["keywords"].as_array().is_some_and(Vec::is_empty){continue;}
    let Some(constructor)=args[0]["id"].as_str()else{continue;};
    let Some(inside)=statement["body"].as_array().filter(|v|v.len()==1&&k(&v[0])=="Expr")else{continue;};
    let Some(input)=input_call(&inside[0]["value"],&aliases,fixture,signature)else{continue;};
    let mut fields=vec![];let mut lines=vec![statement["lineno"].clone()];
    if k(&item["optional_vars"])=="Name"{
     let Some(alias)=item["optional_vars"]["id"].as_str()else{continue;};
     for next in &statements[at+1..]{
      if k(next)!="Assert"{break;}let Some((lhs,rhs,op))=assertion_parts(next)else{break;};
      let Some(mut path)=exception_path(lhs,alias)else{break;};if path.first().is_none_or(|v|v!="value"){break;}path.remove(0);
      if !matches!(path.first().map(String::as_str),Some("status_code"|"detail")){break;}
      if path[0]=="status_code"&&path.len()!=1{break;}
      let Some(expected)=literal(rhs,fixture)else{break;};if op=="Is"&&!expected.is_boolean()&&!expected.is_null(){break;}
      fields.push(json!({"path":path,"operator":op,"value":expected}));lines.push(next["lineno"].clone());
     }
    }
    results.push(source_case(file,function,statement,entry,input,json!({"kind":"source-declared-exception","constructor":constructor,"qualifiedFields":fields}),fixture,lines)?);
   }}
  }
  if super::resident_bytes(&json!(results))?.saturating_mul(4)>memory{return Err("E_RESOURCE: authored source evidence memory grant".into());}
 }
 let report=json!({"state":"original-source-literal-evidence-extracted","testSourceFilesSeen":source_files,"syntacticallyParsedTestSourceFiles":parsed_files,"sourceParseUnavailable":source_files.saturating_sub(parsed_files),"testFunctionsSeen":tests_seen,"strictStaticTargetTestProfilesAdmitted":admitted_tests,"otherTestFunctionsNotQualified":tests_seen.saturating_sub(admitted_tests),"originalLiteralAssertionRows":results.len(),"completeOriginalTestSuiteCoverageEstablished":false,"actualOriginalHostTestExecutedByNativeInference":false});
 Ok((results,report))
}
fn typescript_strict_equal(actual:&Value,expected:&Value,deep:bool)->Option<bool>{match(actual,expected){
 (Value::Number(a),Value::Number(b))=>Some(a.as_f64()?.to_bits()==b.as_f64()?.to_bits()),
 (Value::Array(a),Value::Array(b)) if deep=>{if a.len()!=b.len(){return Some(false)}for (x,y)in a.iter().zip(b){if !typescript_strict_equal(x,y,deep)?{return Some(false)}}Some(true)},
 (Value::Object(a),Value::Object(b)) if deep=>{if a.len()!=b.len()||a.keys().ne(b.keys()){return Some(false)}for (key,x)in a{if !typescript_strict_equal(x,&b[key],deep)?{return Some(false)}}Some(true)},
 (Value::Array(_),_)|(Value::Object(_),_)|(_,Value::Array(_))|(_,Value::Object(_)) if !deep=>None,
 _=>Some(actual==expected),}}
fn represented_equal(actual:&Value,expected:&Value,op:&str)->Option<bool>{
 if matches!(op,"TypeScriptStrict"|"TypeScriptDeepStrict"){return typescript_strict_equal(actual,expected,op=="TypeScriptDeepStrict");}
 if op=="Is"||op=="RustExact"{return Some(actual==expected);}
 if actual==expected{return Some(true);}
 // Python numeric equality is broader than JSON lexical equality. Rather
 // than treating a type/rounding difference as a failed authored test,
 // assert only the finite safely represented numerical cases.
 let numeric=|v:&Value|if v.is_boolean(){v.as_bool().map(|b|if b{1.0}else{0.0})}else if let Some(n)=v.as_i64(){(n.unsigned_abs()<=9_007_199_254_740_992u64).then_some(n as f64)}else if let Some(n)=v.as_u64(){(n<=9_007_199_254_740_992u64).then_some(n as f64)}else{v.as_f64().filter(|n|n.abs()<=9_007_199_254_740_992.0)};
 if let Some((a,b))=numeric(actual).zip(numeric(expected)){return Some(a==b);}
 match(actual,expected){
  (Value::Array(a),Value::Array(b))=>{if a.len()!=b.len(){return Some(false);}for(x,y)in a.iter().zip(b){if !represented_equal(x,y,op)?{return Some(false);}}Some(true)},
  (Value::Object(a),Value::Object(b))=>{if a.len()!=b.len()||a.keys().ne(b.keys()){return Some(false);}for(k,x)in a{if !represented_equal(x,&b[k],op)?{return Some(false);}}Some(true)},
  _=>if (actual.is_number()||actual.is_boolean())&&(expected.is_number()||expected.is_boolean()){None}else{Some(false)},
 }
}
pub(super) fn assess(evidence:&Value,row:&Value)->Value{
 let expected=&evidence["expected"];let outcome=if expected["kind"]=="cpp-original-observation-clauses"{
  if row["state"]!="observed-completion"{None}else{control_source_compiler::c_values::assess_authored_cpp(expected,&row["output"])}
 }else if expected["kind"]=="return-literal"{
  if row["state"]!="observed-completion"{super::repository_probe_objective::source_declared_exception(row).map(|_|false)}else{represented_equal(&row["output"],&expected["value"],expected["operator"].as_str().unwrap_or("Eq"))}
 }else if expected["kind"]=="source-declared-exception"{
  if let Some(actual)=super::repository_probe_objective::source_declared_exception(row){
   if actual["constructor"]!=expected["constructor"]{None}else{
    let mut matched=Some(true);for field in expected["qualifiedFields"].as_array().into_iter().flatten(){
     let path=field["path"].as_array().unwrap();let key=path[0].as_str().unwrap();
     let base=if key=="status_code"{actual["arguments"].get(0).or_else(||actual["keywords"].get("status_code"))}else{actual["keywords"].get("detail")};
     let actual_value=base.and_then(|mut v|{for p in &path[1..]{v=v.get(p.as_str()?)?;}Some(v)});
     let compare=actual_value.and_then(|v|represented_equal(v,&field["value"],field["operator"].as_str().unwrap_or("Eq")));
     if compare==Some(false){matched=Some(false);break;}if compare.is_none(){matched=None;}
    }matched
   }
  }else if row["state"]=="observed-completion"{Some(false)}else{None}
 }else{None};
 json!({"expectedOriginalSourceAssertion":expected,"matched":outcome,"status":match outcome{Some(true)=>"matched-static-original-assertion",Some(false)=>"contradiction-to-static-original-assertion",None=>"native-observation-insufficient-for-original-assertion"},"actualOriginalHostTestExecuted":false,"runtimeExceptionIdentityEstablished":false,"qualifiedOriginalAssertionOnly":true,"independentOfCurrentNativeObjectiveGeneration":true})
}
