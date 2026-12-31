//! Autonomous source-only repository diagnosis from production behavioral
//! contracts. Existing callers can contain actual postconditions even when
//! the owner supplied no examples and the repository contains no tests.
//! Resolve an original invocation and its independently computed expected
//! value; slice and link the exact production expression as an isolated
//! oracle. Diagnose the original implementation on its declared inputs,
//! synthesize a source repair, and independently reopen its actual source.
//! No application templates, test-source labels, ambient code execution,
//! or repository modification are needed.
use super::*;
use super::super::{nonempty,python_source,python_syntax,source_projection,transfer_learning::Budget};
type R<T>=Result<T,String>;
#[path="repository_production_documentary_oracle.rs"]mod documentary;
#[path="repository_production_joint_transaction.rs"]mod joint_transaction;
#[path="repository_rust_production_contract.rs"]mod rust_production;
#[path="repository_production_predicate_witness.rs"]mod predicate_witness;
fn k(v:&Value)->&str{v["_type"].as_str().unwrap_or("")}
fn production(path:&str)->bool{
 if !path.ends_with(".py"){return false;}
 !path.split('/').any(|p|matches!(p,"test"|"tests"|"__pycache__")||p.starts_with("test_")||p.ends_with("_test.py")||p=="conftest.py")
}
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn span(source:&str,node:&Value)->Option<(usize,usize)>{
 let a=python_source::offset(source,&node["lineno"],&node["col_offset"]).ok()?;
 let z=python_source::offset(source,&node["end_lineno"],&node["end_col_offset"]).ok()?;
 (a<z&&source.get(a..z).is_some()).then_some((a,z))
}
fn text<'a>(source:&'a str,node:&Value)->Option<&'a str>{let(a,z)=span(source,node)?;source.get(a..z)}
fn dotted(v:&Value)->Option<Vec<String>>{match k(v){
 "Name"=>Some(vec![v["id"].as_str()?.into()]),
 "Attribute"=>{let mut p=dotted(&v["value"])?;p.push(v["attr"].as_str()?.into());Some(p)},
 _=>None
}}
fn names(v:&Value,out:&mut BTreeSet<String>){
 if k(v)=="Name"{if let Some(n)=v["id"].as_str(){out.insert(n.into());}}
 match v{Value::Object(o)=>for x in o.values(){names(x,out)},Value::Array(a)=>for x in a{names(x,out)},_=>{}}
}
fn formals(v:&Value)->Option<Vec<String>>{
 let a=&v["args"];if !a["vararg"].is_null()||!a["kwarg"].is_null()||v["decorator_list"].as_array().is_none_or(|x|!x.is_empty()){return None;}
 let mut r=vec![];for field in ["posonlyargs","args","kwonlyargs"]{for a in a[field].as_array()?{r.push(a["arg"].as_str()?.into());}}
 Some(r)
}
struct Module{path:String,module_name:Option<String>,source:String,body:Vec<Value>,definitions:BTreeMap<String,Value>}
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]struct Site{module:usize,symbol:String}
fn entry(modules:&[Module],site:&Site)->Value{json!({"language":"python","path":modules[site.module].path,"module":modules[site.module].module_name,"symbol":site.symbol})}
fn module_for(modules:&[Module],name:&str,absolute:bool)->Option<usize>{
 // The shared repository linker already preserves explicitly declared
 // module identity and package-relative names. Use that identity here,
 // rather than choosing an arbitrary suffix match in another package.
 let exact=modules.iter().enumerate().filter(|(_,m)|m.module_name.as_deref()==Some(name)).map(|(i,_)|i).collect::<Vec<_>>();
 match exact.as_slice(){[i]=>return Some(*i),[] if absolute=>{},_=>return None}
 // Preserve the established absolute-source fallback; the reached program
 // still has to resolve the exact original path and independently execute.
 // A relative import, however, may never escape its canonical package.
 let base=name.replace('.',"/");let file=format!("{base}.py");let package=format!("{base}/__init__.py");
 let matches=modules.iter().enumerate().filter(|(_,m)|m.path==file||m.path==package||m.path.ends_with(&format!("/{file}"))||m.path.ends_with(&format!("/{package}"))).map(|(i,_)|i).collect::<Vec<_>>();
 match matches.as_slice(){[i]=>Some(*i),_=>None}
}

/// Exact local or imported source declaration only. Ambiguous source modules,
/// aliases shadowed by caller variables, dynamically loaded names, methods
/// and external services cannot be made into an invented contract.
fn resolve(modules:&[Module],current:usize,callee:&Value,shadowed:&BTreeSet<String>)->Option<Site>{
 let parts=dotted(callee)?;let first=parts.first()?;
 if shadowed.contains(first){return None;}
 let m=&modules[current];
 let mut found=BTreeSet::<Site>::new();
 if parts.len()==1&&m.definitions.contains_key(first){found.insert(Site{module:current,symbol:first.clone()});}
 for row in &m.body{
  match k(row){
   "ImportFrom"=>{
    let level=row["level"].as_u64().unwrap_or(0);
    let original=row["module"].as_str().unwrap_or("");
    let qualified=if level==0{original.to_owned()}else{
     let Some(current_name)=m.module_name.as_deref()else{continue;};
     let Ok(name)=super::super::repository::resolve_module(current_name,&m.path,original,level)else{continue;};name
    };
    for alias in row["names"].as_array().into_iter().flatten(){
     let Some(symbol)=alias["name"].as_str().filter(|n|*n!="*")else{continue;};
     if alias["asname"].as_str().unwrap_or(symbol)!=first.as_str(){continue;}
     if parts.len()==1{if let Some(base)=module_for(modules,&qualified,level==0){if modules[base].definitions.contains_key(symbol){found.insert(Site{module:base,symbol:symbol.into()});}}}
     else if parts.len()==2{let child=if qualified.is_empty(){symbol.to_owned()}else{format!("{qualified}.{symbol}")};if let Some(base)=module_for(modules,&child,level==0){if modules[base].definitions.contains_key(&parts[1]){found.insert(Site{module:base,symbol:parts[1].clone()});}}}
    }
   },
   "Import"=>for a in row["names"].as_array().into_iter().flatten(){
    let Some(name)=a["name"].as_str()else{continue;};
    let prefix=if let Some(alias)=a["asname"].as_str(){vec![alias]}else{name.split('.').collect::<Vec<_>>()};
    if parts.len()!=prefix.len()+1||!parts.iter().zip(prefix).all(|(x,z)|x.as_str()==z){continue;}
    let Some(base)=module_for(modules,name,true)else{continue;};let symbol=parts.last()?;
    if modules[base].definitions.contains_key(symbol){found.insert(Site{module:base,symbol:symbol.clone()});}
   },
   _=>{}
  }
 }
 if found.len()==1{found.pop_first()}else{None}
}

#[derive(Clone)]struct Assignment{name:String,value:Value,order:usize}
struct Contract{caller:Site,target:Site,assertion_span:(usize,usize),rhs_span:(usize,usize),call_span:(usize,usize),mapped:BTreeMap<String,String>,source_slice:Vec<Assignment>,expected_expression:Value,projected_arguments:Vec<SourceArgumentExpression>,extrema_names_unshadowed:bool,shadow_source:String,opposite:Option<Site>}
fn assignment(v:&Value,order:usize)->Option<Assignment>{
 let target=match k(v){"Assign"=>{let a=v["targets"].as_array()?;if a.len()!=1{return None;}&a[0]},"AnnAssign"=>&v["target"],_=>return None};
 if k(target)!="Name"||v["value"].is_null(){return None;}
 Some(Assignment{name:target["id"].as_str()?.into(),value:v["value"].clone(),order})
}
fn deref_call<'a>(mut operand:&'a Value,assignments:&'a BTreeMap<String,Assignment>,mut before:usize)->Option<(&'a Value,usize)>{
 let mut seen=BTreeSet::new();
 loop{
  match k(operand){
   "Call"=>return Some((operand,before)),
   "Name"=>{let name=operand["id"].as_str()?;if !seen.insert(name){return None;}
    let a=assignments.get(name)?;if a.order>=before{return None;}before=a.order;operand=&a.value;},
   _=>return None,
  }
 }
}
fn comparison(v:&Value)->Option<(&Value,&Value)>{
 let (test,operator)=match k(v){
  "Assert"=>(&v["test"],"Eq"),
  "If" if v["orelse"].as_array().is_some_and(Vec::is_empty)&&v["body"].as_array().is_some_and(|b|b.len()==1&&k(&b[0])=="Raise")=>(&v["test"],"NotEq"),
  _=>return None,
 };
 if k(test)!="Compare"||test["ops"].as_array()?.len()!=1||k(&test["ops"][0])!=operator||test["comparators"].as_array()?.len()!=1{return None;}
 Some((&test["left"],&test["comparators"][0]))
}
#[derive(Clone)]struct SourceArgumentExpression{alias:String,formal:String,expression:Value,identity:String}
struct ArgumentBindings{mapped:BTreeMap<String,String>,expressions:Vec<SourceArgumentExpression>}
/// Exact structural source expression identity excludes only parser byte
/// coordinates. Do not collapse distinct operations or lexical bindings.
fn expression_identity(v:&Value)->String{
 fn normalize(v:&Value)->Value{match v{Value::Object(o)=>Value::Object(o.iter().filter(|(k,_)|!matches!(k.as_str(),"lineno"|"col_offset"|"end_lineno"|"end_col_offset")).map(|(k,v)|(k.clone(),normalize(v))).collect()),Value::Array(a)=>Value::Array(a.iter().map(normalize).collect()),_=>v.clone()}}
 sha(&normalize(v).to_string())
}
/// Prospective original source operand candidates must be pure expression
/// forms. The actual original and reopened reference are independently
/// linked and validated; opaque calls, assignment, await and mutation are
/// never silently abstracted into a stable single value.
fn operand_expression(v:&Value,depth:usize)->bool{if depth>128{return false;}match k(v){
 "Name"=>k(&v["ctx"])=="Load"||v["ctx"].is_null(),
 "Constant"=>v["value"].is_string()||v["value"].is_number()||v["value"].is_boolean()||v["value"].is_null(),
 "Attribute"=>operand_expression(&v["value"],depth+1)&&k(&v["ctx"])=="Load",
 "Subscript"=>operand_expression(&v["value"],depth+1)&&operand_expression(&v["slice"],depth+1)&&k(&v["ctx"])=="Load",
 "BinOp"=>matches!(k(&v["op"]),"Add"|"Sub"|"Mult"|"Div"|"FloorDiv"|"Mod"|"BitAnd"|"BitOr"|"BitXor"|"LShift"|"RShift")&&operand_expression(&v["left"],depth+1)&&operand_expression(&v["right"],depth+1),
 "UnaryOp"=>matches!(k(&v["op"]),"UAdd"|"USub"|"Not"|"Invert")&&operand_expression(&v["operand"],depth+1),
 "BoolOp"=>v["values"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(|n|operand_expression(n,depth+1))),
 _=>false,
}}
fn projected_argument<'a>(v:&Value,expressions:&'a[SourceArgumentExpression])->Option<&'a SourceArgumentExpression>{
 if expressions.is_empty()||!operand_expression(v,0){return None;}let pin=expression_identity(v);expressions.iter().find(|r|r.identity==pin)
}
fn projected_refs(v:&Value,expressions:&[SourceArgumentExpression],out:&mut BTreeSet<String>){
 if let Some(binding)=projected_argument(v,expressions){out.insert(binding.alias.clone());return;}
 if k(v)=="Name"{if let Some(n)=v["id"].as_str(){out.insert(n.into());}}
 match v{Value::Object(o)=>for x in o.values(){projected_refs(x,expressions,out)},Value::Array(a)=>for x in a{projected_refs(x,expressions,out)},_=>{}}
}
fn projected_text(source:&str,node:&Value,expressions:&[SourceArgumentExpression])->Option<String>{
 let(a,z)=span(source,node)?;let mut replacement=source.get(a..z)?.to_owned();if expressions.is_empty(){return Some(replacement);}
 let mut edits=Vec::<(usize,usize,String)>::new();let mut queue=vec![node];while let Some(v)=queue.pop(){if let Some(binding)=projected_argument(v,expressions){let(x,y)=span(source,v)?;if x<a||y>z{return None;}edits.push((x-a,y-a,binding.alias.clone()));continue;}
  match v{Value::Object(o)=>queue.extend(o.values()),Value::Array(a)=>queue.extend(a),_=>{}}
 }
 edits.sort_by_key(|r|(r.0,r.1));if edits.windows(2).any(|p|p[0].1>p[1].0){return None;}for(x,y,text)in edits.into_iter().rev(){replacement.replace_range(x..y,&text);}Some(replacement)
}
fn map_arguments(call:&Value,definition:&Value,module:&Module)->Option<ArgumentBindings>{
 let all=formals(definition)?;let args=&definition["args"];
 let positional=args["posonlyargs"].as_array()?.len()+args["args"].as_array()?.len();let positional_only=args["posonlyargs"].as_array()?.len();
 let values=call["args"].as_array()?;if values.len()>positional{return None;}
 let mut result=ArgumentBindings{mapped:BTreeMap::new(),expressions:vec![]};let mut identity=BTreeSet::<String>::new();
 let mut add=|node:&Value,formal:&str|->Option<()>{
  if !operand_expression(node,0){return None;}let pin=expression_identity(node);if !identity.insert(pin.clone()){return None;}
  let alias=if k(node)=="Name"{node["id"].as_str()?.to_owned()}else{
   // A constant actual argument restricts the target input domain. The
   // existing full-domain source contract cannot infer its missing cases.
   if k(node)=="Constant"{return None;}let alias=fresh(module,&format!("production_argument_expression_{}",result.expressions.len()));
   result.expressions.push(SourceArgumentExpression{alias:alias.clone(),formal:formal.into(),expression:node.clone(),identity:pin});alias
  };
  if result.mapped.insert(alias,formal.into()).is_some(){None}else{Some(())}
 };
 for(i,node)in values.iter().enumerate(){add(node,&all[i])?;}
 let mut assigned=all[..values.len()].iter().cloned().collect::<BTreeSet<_>>();
 for keyword in call["keywords"].as_array()?{let formal=keyword["arg"].as_str()?;if !all[positional_only..].iter().any(|n|n.as_str()==formal)||!assigned.insert(formal.into()){return None;}add(&keyword["value"],formal)?;}
 drop(add);if result.mapped.len()!=all.len(){return None;}Some(result)
}
/// Original lexical data dependencies, not all preceding statements. A
/// caller parameter not supplied to the target, target-specific result
/// data, or references whose exact definition is not established prevent
/// contraction into a new target implementation.
fn slice_rhs(
 rhs:&Value,at:usize,assignments:&BTreeMap<String,Assignment>,caller_params:&BTreeSet<String>,
 mapped:&BTreeMap<String,String>,projected:&[SourceArgumentExpression],forbidden:&BTreeSet<String>
)->Option<Vec<Assignment>>{
 fn visit(v:&Value,at:usize,assignments:&BTreeMap<String,Assignment>,caller_params:&BTreeSet<String>,mapped:&BTreeMap<String,String>,projected:&[SourceArgumentExpression],forbidden:&BTreeSet<String>,out:&mut BTreeMap<usize,Assignment>)->Option<()>{
  let mut refs=BTreeSet::new();projected_refs(v,projected,&mut refs);
  for n in refs{
   if forbidden.contains(&n){return None;}
   if mapped.contains_key(&n){continue;}
   if caller_params.contains(&n){return None;}
   if let Some(a)=assignments.get(&n){
    if a.order>=at{return None;}
    if !out.contains_key(&a.order){visit(&a.value,a.order,assignments,caller_params,mapped,projected,forbidden,out)?;out.insert(a.order,a.clone());}
   }
   // Nonlocal references are only admitted if the ordinary exact native
   // source linker subsequently resolves their definitions and effects.
  }
  Some(())
 }
 let mut out=BTreeMap::new();visit(rhs,at,assignments,caller_params,mapped,projected,forbidden,&mut out)?;Some(out.into_values().collect())
}
fn fresh(module:&Module,label:&str)->String{let mut s=format!("__asterion_inferred_{label}");while module.source.contains(&s){s.push('_');}s}
fn contract(
 modules:&[Module],caller:&Site,definition:&Value,statement:&Value,at:usize,assignments:&BTreeMap<String,Assignment>,
 actual:&Value,wanted:&Value
)->Option<Contract>{
 let (call,call_order)=deref_call(actual,assignments,at)?;
 let caller_params=formals(definition)?.into_iter().collect::<BTreeSet<_>>();
 let shadowed=caller_params.iter().cloned().chain(assignments.values().filter(|r|r.order<call_order).map(|r|r.name.clone())).collect();
 let target=resolve(modules,caller.module,&call["func"],&shadowed)?;
 if target==*caller{return None;}
 let target_definition=modules[target.module].definitions.get(&target.symbol)?;
 let m=&modules[caller.module];let bindings=map_arguments(call,target_definition,m)?;let mapped=bindings.mapped;let projected=bindings.expressions;
 // A repeated sub-expression passed by value must be an independently
 // declared immutable scalar in the target. An object getter or mutable
 // collection can otherwise have different meaning after the original
 // call. Keep such source-dependent cases for alternative investigation.
 if !projected.is_empty(){let signature=source_projection::python_declared_signature(target_definition)?;for argument in &projected{let shape=&signature["inputProjection"]["shape"]["fields"][&argument.formal];if !matches!(shape["kind"].as_str(),Some("integer"|"unsignedInteger"|"number"|"boolean"|"string"|"null")){return None;}}}

 let mut original_arguments=mapped.keys().filter(|n|!projected.iter().any(|v|&v.alias==*n)).cloned().collect::<BTreeSet<_>>();
 for expression in &projected{names(&expression.expression,&mut original_arguments);}
 if original_arguments.iter().any(|n|!caller_params.contains(n)&&!assignments.get(n).is_some_and(|a|a.order<call_order)){return None;}
 if original_arguments.iter().any(|n|assignments.get(n).is_some_and(|a|a.order>=call_order)){return None;}
 let mut forbidden=BTreeSet::new();if k(actual)=="Name"{forbidden.insert(actual["id"].as_str()?.into());}
 let source_slice=slice_rhs(wanted,at,assignments,&caller_params,&mapped,&projected,&forbidden)?;
 let target_formals=formals(target_definition)?;
 // Formal names may differ from original caller aliases. Do not accidentally
 // shadow a source-owned global function or constant in the derived body.
 let mut references=BTreeSet::new();projected_refs(wanted,&projected,&mut references);
 for a in &source_slice{projected_refs(&a.value,&projected,&mut references);}
 if target_formals.iter().any(|n|references.contains(n)&&!mapped.contains_key(n)&&!source_slice.iter().any(|a|&a.name==n)){return None;}
 // Construct a closed shadow callable from the exact source-owned
 // expectation and its dependency slice. Copy formal values into fresh
 // lexical names before translating original call-site role aliases.
 let shadow=fresh(m,"production_contract");
 let formal_declaration=["posonlyargs","args","kwonlyargs"].iter().flat_map(|key|target_definition["args"][*key].as_array().into_iter().flatten()).map(|arg|{
  let name=arg["arg"].as_str()?;
  if arg["annotation"].is_null(){Some(name.to_owned())}else{Some(format!("{name}: {}",text(&modules[target.module].source,&arg["annotation"])?))}
 }).collect::<Option<Vec<_>>>()?;
 // Predicate witnesses may expand min/max only when the original module
 // has no name binding for them. The real oracle remains authoritative.
 let extrema_names_unshadowed=!m.body.iter().any(|row|{
  if matches!(k(row),"FunctionDef"|"AsyncFunctionDef"|"ClassDef"){return matches!(row["name"].as_str(),Some("min"|"max"));}
  if matches!(k(row),"Import"|"ImportFrom"){return row["names"].as_array().into_iter().flatten().any(|alias|matches!(alias["asname"].as_str().or_else(||alias["name"].as_str()),Some("min"|"max"|"*")));}
  let mut refs=BTreeSet::new();names(row,&mut refs);refs.contains("min")||refs.contains("max")
 })&&!caller_params.contains("min")&&!caller_params.contains("max")&&!assignments.contains_key("min")&&!assignments.contains_key("max");
 let mut src=format!("\n\ndef {shadow}({}):\n",formal_declaration.join(", "));
 let mut locals=BTreeMap::new();
 for (i,n) in target_formals.iter().enumerate(){let local=fresh(m,&format!("production_formal_{i}"));src.push_str(&format!("    {local} = {n}\n"));locals.insert(n,local);}
 for (caller_name,target_name) in &mapped{src.push_str(&format!("    {caller_name} = {}\n",locals.get(target_name)?));}
 for a in &source_slice{src.push_str(&format!("    {} = ({})\n",a.name,projected_text(&m.source,&a.value,&projected)?));}
 src.push_str(&format!("    return ({})\n",projected_text(&m.source,wanted,&projected)?));
 Some(Contract{caller:caller.clone(),target,assertion_span:span(&m.source,statement)?,rhs_span:span(&m.source,wanted)?,call_span:span(&m.source,call)?,mapped,source_slice,expected_expression:wanted.clone(),projected_arguments:projected,extrema_names_unshadowed,shadow_source:src,opposite:None})
}
fn discover(modules:&[Module],b:&mut Budget,c:&AtomicBool)->R<Vec<Contract>>{
 let mut out=vec![];
 for (i,module) in modules.iter().enumerate(){for(symbol,definition)in &module.definitions{
  if symbol.starts_with("test_"){continue;}
  let caller=Site{module:i,symbol:symbol.clone()};
  let Some(parameters)=formals(definition)else{continue;};
  let mut assignments=BTreeMap::<String,Assignment>::new();
  for(at,row)in definition["body"].as_array().into_iter().flatten().enumerate(){
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: production source contract discovery".into());}b.spend(1,1)?;
   if let Some(a)=assignment(row,at){
    if parameters.contains(&a.name)||assignments.contains_key(&a.name){break;}
    assignments.insert(a.name.clone(),a);continue;
   }
   if k(row)=="Expr"&&k(&row["value"])=="Constant"&&row["value"]["value"].is_string(){continue;}
   if let Some((a,z))=comparison(row){
    let left=contract(modules,&caller,definition,row,at,&assignments,a,z);
    let right=contract(modules,&caller,definition,row,at,&assignments,z,a);
    // An equality can involve two distinct implementation calls. Retain
    // both exact orientations as competing contracts rather than decree
    // either one authoritative by source order.
    match (left,right){
     (Some(mut l),Some(mut r))=>{l.opposite=Some(r.target.clone());r.opposite=Some(l.target.clone());out.push(l);out.push(r);}
     (Some(c),None)|(None,Some(c))=>out.push(c),
     _=>{}
    }
   }
   // Do not assume a later assertion is reached after an arbitrary
   // branching, exception, unknown effect, or previous assertion.
   break;
  }
 }}
 Ok(out)
}

fn shadow_snapshot(snapshot:&Value,module:&Module,contract:&Contract)->R<(Value,Value)>{
 let shadow=fresh(module,"production_contract");
 let mut revised=snapshot.clone();
 let row=revised["files"].as_array_mut().ok_or("E_SOURCE: original source files")?.iter_mut().find(|r|r["path"]==module.path).ok_or("E_INTEGRITY: production caller source missing")?;
 let source=format!("{}{}",module.source,contract.shadow_source);
 row["source"]=json!(source);if row.get("sha256").is_some(){row["sha256"]=json!(sha(&source));}
 // Exclude stale explicitly supplied syntax; the exact source text must be
 // parsed anew for the constructed observation.
 if let Some(object)=row.as_object_mut(){object.remove("syntax");object.remove("ast");}
 revised["revision"]=json!(format!("isolated-production-contract:{}",sha(&source)));
 Ok((revised,json!({"language":"python","path":module.path,"module":module.module_name,"symbol":shadow})))
}
struct OracleCache{rows:BTreeMap<String,(Value,u64,u64)>,retained:u64,clock:u64,allowance:u64,hits:u64,executions:u64}
impl OracleCache{fn new()->Self{Self{rows:BTreeMap::new(),retained:0,clock:0,allowance:0,hits:0,executions:0}}fn tick(&mut self)->u64{self.clock=self.clock.saturating_add(1);self.clock}fn store(&mut self,key:String,value:Value,bytes:u64){if bytes>self.allowance{return;}while self.retained.saturating_add(bytes)>self.allowance{let Some(old)=self.rows.iter().min_by_key(|(_,(_,_,last))|*last).map(|(k,_)|k.clone())else{break;};if let Some((_,size,_))=self.rows.remove(&old){self.retained=self.retained.saturating_sub(size);}}let clock=self.tick();if self.retained.saturating_add(bytes)<=self.allowance{self.retained=self.retained.saturating_add(bytes);self.rows.insert(key,(value,bytes,clock));}}}
struct Oracle{contract:Value,program:Value,memo:std::cell::RefCell<OracleCache>}
impl Oracle{
 fn new(contract:Value,program:Value)->Self{Self{contract,program,memo:std::cell::RefCell::new(OracleCache::new())}}
 fn observe(&self,input:&Value,b:&mut Budget,c:&AtomicBool)->R<(Value,bool)>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source contract observation".into());}let key=input.to_string();{let mut memo=self.memo.borrow_mut();let clock=memo.tick();if let Some((value,_,last))=memo.rows.get_mut(&key){*last=clock;let value=value.clone();memo.hits=memo.hits.saturating_add(1);b.spend(1,1)?;return Ok((value,true));}}
  let got=b.run(&self.program,input,c)?;let retained=json!({"output":got["output"],"receipt":got["receipt"]});let bytes=resident_bytes(&retained).ok().map(|n|n.saturating_add(key.len()as u64).saturating_add(128));let mut memo=self.memo.borrow_mut();memo.executions=memo.executions.saturating_add(1);if let Some(bytes)=bytes{memo.store(key,retained.clone(),bytes);}Ok((retained,false))
 }
 fn cache_receipt(&self)->Value{let memo=self.memo.borrow();json!({"originalContractIdentity":self.contract["actualShadowProgramDigest"],"actualNativeOriginalOracleExecutions":memo.executions,"actualExactOriginalOracleObservationsReused":memo.hits,"actualRetainedOriginalObservationBytes":memo.retained,"actualOracleObservationStorageAllowance":memo.allowance})}
}
fn prepare_cache(oracles:&[Oracle],memory:u64){let allowance=memory.checked_div(oracles.len().max(1)as u64).unwrap_or(0);for oracle in oracles{oracle.memo.borrow_mut().allowance=allowance;}}

fn oracle(snapshot:&Value,modules:&[Module],ct:&Contract,memory:u64,c:&AtomicBool)->R<Option<Oracle>>{
 let module=&modules[ct.caller.module];let (revised,shadow_entry)=shadow_snapshot(snapshot,module,ct)?;
 let linked=match repository::import(&json!({"snapshot":revised,"entry":shadow_entry,"grant":{"memoryBytes":memory}}),c){
  Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(_)=>return Ok(None)
 };
 if linked["state"]!="linked"||analysis::pure_closed(&linked["program"]).is_err(){return Ok(None);}
 let target=&modules[ct.target.module];
 // The expectation cannot invoke the suspect through a direct or transitive
 // source call, including an alias, nor reach a repository test function.
 if linked["resolvedSymbols"].as_array().into_iter().flatten().any(|r|r["path"]==target.path&&r["symbol"]==ct.target.symbol||r["path"].as_str().is_some_and(|p|!production(p))){return Ok(None);}
 let predicate_groups=predicate_witness::groups(ct,memory/16,c)?;
 let provenance=json!({"actualOriginalSourcePredicateWitnessGroups":predicate_groups,"actualConstructedShadowSource":ct.shadow_source,"actualOriginalProductionCaller":entry(modules,&ct.caller),"actualOriginalTargetDeclaration":entry(modules,&ct.target),"actualOriginalCallerSha256":sha(&module.source),"actualOriginalAssertionByteSpan":ct.assertion_span,"actualOriginalAssertion":&module.source[ct.assertion_span.0..ct.assertion_span.1],"actualOriginalInvocationByteSpan":ct.call_span,"actualOriginalExpectedExpressionSpan":ct.rhs_span,"actualOriginalArgumentRoleMapping":ct.mapped,"actualExactSourceArgumentExpressionBindings":ct.projected_arguments.iter().map(|r|json!({"actualTargetFormal":r.formal,"actualProjectedLexicalAlias":r.alias,"actualOriginalExpressionIdentity":r.identity,"actualOriginalExpressionSpan":span(&module.source,&r.expression),"actualOriginalExpressionBytes":text(&module.source,&r.expression),"actualReferenceUsesSameExactSourceExpression":true})).collect::<Vec<_>>(),"actualOriginalDependencySlice":ct.source_slice.iter().map(|a|json!({"binding":a.name,"sourceOrder":a.order,"sourceSpan":span(&module.source,&a.value)})).collect::<Vec<_>>(),"actualConstructedShadowCallable":shadow_entry,"actualShadowSourceDigest":sha(&ct.shadow_source),"actualShadowProgramDigest":linked["programDigest"],"actualResolvedSourceSymbols":linked["resolvedSymbols"],"actualReferenceDoesNotReachTarget":true,"actualExistingTestEvidenceRead":false});
 Ok(Some(Oracle::new(provenance,linked["program"].clone())))
}
fn expected(oracles:&[Oracle],input:&Value,b:&mut Budget,c:&AtomicBool)->R<Option<(Value,Value)>>{
 let mut rows=vec![];let mut agreed=None;
 for oracle in oracles{
  match oracle.observe(input,b,c){
   Ok((got,reused))=>{
    if oracle.contract.get("actualDerivedOriginalDocumentaryRules").is_some(){let Some(want)=documentary::meaning_expectation(oracle,input)?else{return Ok(None);};if want!=got["output"]{return Err("E_EVIDENCE: constructed documentary source contradicts the independent typed requirement evaluator".into());}}
    if agreed.as_ref().is_some_and(|v|v!=&got["output"]){return Err("E_EVIDENCE: original production contracts require competing outputs on the same input".into());}
    agreed=Some(got["output"].clone());rows.push(json!({"actualSourceContract":oracle.contract,"actualSourceReferenceExecutionReceipt":got["receipt"],"actualSourceExpectedValue":got["output"],"actualOriginalSourceReferenceObservationReused":reused}));
   },
   Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),
   Err(_)=>return Ok(None), // no contract admission outside actual source domain
  }
 }
 Ok(agreed.map(|value|(value,json!(rows))))
}
fn probe_rows(shape:&Value,identity:&Value,oracles:&[Oracle],memory:u64,c:&AtomicBool)->R<Vec<Value>>{
 let mut literals=BTreeMap::<String,Value>::new();
 for oracle in oracles{for literal in super::super::repository_probes::original_literals(&oracle.program,c)?{literals.entry(literal.to_string()).or_insert(literal);}}
 let literals=literals.into_values().collect::<Vec<_>>();
 let mut rows=super::super::repository_probes::probes(shape,identity,&literals,memory,c)?;
 let projection=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"python","shape":shape});
 for oracle in oracles{let groups=&oracle.contract["actualOriginalSourcePredicateWitnessGroups"];
  super::super::repository_probes::source_predicate_witnesses(&mut rows,&projection,identity,groups,&literals,memory,c)?;
 }
 Ok(rows)
}

/// Allocate source-directed *development* inputs by exact predicate
/// boundaries instead of executing a large unrelated Cartesian inventory
/// before constructing a candidate. The original, unchanged independent
/// host evaluator is still mandatory. The omitted sample inventory is
/// explicitly retained as a deferred exploration identity, not passed
/// coverage or behavioral equivalence.
fn source_predicate_portfolio(probes:Vec<Value>,oracles:&[Oracle],memory:u64,c:&AtomicBool)->R<(Vec<Value>,Value)>{
 let mut predicates=BTreeMap::<String,Value>::new();
 for oracle in oracles{
  for group in oracle.contract["actualOriginalSourcePredicateWitnessGroups"].as_array().into_iter().flatten(){
   for cond in group["conditions"].as_array().into_iter().flatten(){
    // Distinguish both strict inequality boundaries and both sides of
    // every original relation (including a candidate's potential <= bug).
    for operator in ["eq","lt","gt"]{
     let mut test=cond.clone();test["operator"]=json!(operator);predicates.entry(test.to_string()).or_insert(test);
    }
    predicates.entry(cond.to_string()).or_insert_with(||cond.clone());
   }
  }
  for rule in oracle.contract["actualDerivedOriginalDocumentaryRules"].as_array().into_iter().flatten(){
   for cond in rule["contract"]["conditions"].as_array().into_iter().flatten(){predicates.entry(cond.to_string()).or_insert_with(||cond.clone());}
  }
 }
 if predicates.is_empty(){let count=probes.len();return Ok((probes,json!({"actualFullGenericDevelopmentInventoryRetained":true,"actualOriginalProspectiveInputCount":count,"actualSourceDirectedPortfolioApplied":false})));}
 let predicates=predicates.into_values().collect::<Vec<_>>();
 let mut signatures=BTreeSet::<(String,Vec<bool>)>::new();
 let mut field_coverage=BTreeSet::<(String,String,String)>::new();
 let mut selected=Vec::new();let mut deferred=Vec::new();
 for row in probes{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source predicate portfolio".into());}
  let partition=row["partition"].as_str().unwrap_or("").to_owned();
  let input=&row["input"];
  let signature=predicates.iter().map(|cond|super::super::repository_probe_objective::condition_covers(cond,input)).collect::<Vec<_>>();
  let new_signature=signatures.insert((partition.clone(),signature));
  // Preserve every exact scalar/aggregate field representative at least
  // once within its prospective partition; an independent source condition
  // alone cannot establish that the other original parameters are inert.
  let mut new_value=false;
  if let Some(fields)=input.as_object(){for(k,v)in fields{new_value|=field_coverage.insert((partition.clone(),k.clone(),v.to_string()));}}
  let explicit=!row["actualProspectiveOriginalPredicateGroupDigest"].is_null()||!row["coverageAllocation"].is_null()||row["actualOriginalDocumentaryContrastiveWitness"]==true;
  if explicit||new_signature||new_value||partition=="finite-domain-probe"{selected.push(row);}else{deferred.push(row);}
 }
 let deferred_ids=deferred.iter().map(|r|r["id"].clone()).collect::<Vec<_>>();
 let deferred_pin=digest("control.production-contract-deferred-prospective-inputs",&json!(deferred_ids))?;
 let receipt=json!({"actualSourceDirectedPortfolioApplied":true,"actualOriginalProspectiveInputCount":selected.len()+deferred.len(),"actualSelectedProspectiveInputCount":selected.len(),"actualDeferredProspectiveInputCount":deferred.len(),"actualDeferredProspectiveInputDigest":deferred_pin,"actualDeferredProspectiveInputIds":deferred_ids,"actualExactSourceConditionPredicates":predicates,"actualPartitionedStructuralSignatures":signatures.len(),"actualPartitionedPerFieldRepresentatives":field_coverage.len(),"actualDeferredInputsExecuted":false,"actualOriginalIndependentEvaluationOpened":false,"actualSourceBehavioralEquivalenceProven":false});
 if resident_bytes(&receipt)?.saturating_mul(2)>memory{return Err("E_RESOURCE: source predicate portfolio evidence requires renewed physical memory".into());}
 Ok((selected,receipt))
}

/// Materialize an independently re-opened original production computation
/// directly in its target's source when the generic IR emitter cannot
/// preserve the callable identity across the two original modules.
/// Only a pure source candidate is proposed; actual source reopening and
/// held-out native oracle execution remain mandatory.
fn transplant_original_contract(snapshot:&Value,entry:&Value,original:&Value,oracle:&Oracle,memory:u64,c:&AtomicBool)->R<Option<Value>>{
 let Some(shadow)=oracle.contract["actualConstructedShadowSource"].as_str()else{return Ok(None)};
 if oracle.contract["actualShadowSourceDigest"]!=sha(shadow)||oracle.contract["actualOriginalTargetDeclaration"]!=*entry||analysis::pure_closed(&oracle.program).is_err()||analysis::pure_closed(&original["program"]).is_err(){return Ok(None);}
 let Some(path)=entry["path"].as_str()else{return Ok(None)};let Some(symbol)=entry["symbol"].as_str()else{return Ok(None)};
 let Some(row)=snapshot["files"].as_array().into_iter().flatten().find(|r|r["path"]==path)else{return Ok(None)};
 let Some(source)=row["source"].as_str()else{return Ok(None)};if row["sha256"]!=sha(source){return Err("E_INTEGRITY: original contract target source changed".into());}
 let ast=match python_syntax::module(source,memory/8){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>return Ok(None)};
 let defs=ast["body"].as_array().into_iter().flatten().filter(|v|k(v)=="FunctionDef"&&v["name"]==symbol).collect::<Vec<_>>();let [definition]=defs.as_slice()else{return Ok(None)};
 let Some(statements)=definition["body"].as_array()else{return Ok(None)};
 let body=statements.iter().filter(|r|!(k(r)=="Expr"&&k(&r["value"])=="Constant"&&r["value"]["value"].is_string())).collect::<Vec<_>>();
 let (Some(first),Some(last))=(body.first(),body.last())else{return Ok(None)};
 let (Some((a,_)),Some((_,z)))=(span(source,first),span(source,last))else{return Ok(None)};
 let line=source[..a].rfind('\n').map_or(0,|v|v+1);let indent=&source[line..a];
 if indent.is_empty()||!indent.chars().all(|c|matches!(c,' '| '\t')){return Ok(None);}
 let Some((_,body))=shadow.trim_start_matches('\n').split_once('\n')else{return Ok(None)};
 let mut lines=Vec::new();for row in body.lines(){let Some(line)=row.strip_prefix("    ")else{return Ok(None)};lines.push(line);}
 if lines.is_empty(){return Ok(None)};
 // A generated lexical name cannot overwrite an unrelated original target
 // binding. The generic exact alias proof is still used where it applies.
 let shadow_ast=match python_syntax::module(shadow,memory/8){Ok(v)=>v,Err(_)=>return Ok(None)};let mut all=BTreeSet::new();names(&shadow_ast,&mut all);
 if all.iter().filter(|n|n.starts_with("__asterion_inferred_")).any(|n|source.contains(n)){return Ok(None);}
 let replacement=lines.join(&format!("\n{indent}"));let mut revised_source=source.to_owned();revised_source.replace_range(a..z,&replacement);if revised_source==source{return Ok(None)};
 let mut revised=snapshot.clone();let edit=revised["files"].as_array_mut().and_then(|r|r.iter_mut().find(|r|r["path"]==path)).ok_or("E_INTEGRITY: missing original target source")?;
 edit["source"]=json!(revised_source);edit["sha256"]=json!(sha(&revised_source));if let Some(row)=edit.as_object_mut(){row.remove("syntax");row.remove("ast");}revised["revision"]=json!(format!("isolated-original-production-contract:{}",sha(&revised_source)));
 let linked=match repository::import(&json!({"snapshot":revised,"entry":entry,"grant":{"memoryBytes":memory}}),c){Ok(v)if v["state"]=="linked"=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),_=>return Ok(None)};
 if analysis::pure_closed(&linked["program"]).is_err(){return Ok(None)};
 let proposal=json!({"state":"source-proposed","language":"python","sourcePath":path,"entry":symbol,"beforeSha256":sha(source),"afterSha256":sha(&revised_source),"replacementSource":revised_source,"patch":{"startByte":a,"endByte":z,"before":&source[a..z],"after":replacement},"actualIndependentSourceComputationTransplanted":true,"actualOriginalTargetSignaturePreserved":true,"actualSourceOracleDigest":oracle.contract["actualShadowProgramDigest"],"externalEffectsAuthorized":false,"publicationAuthorized":false});
 Ok(Some(json!({"sourceProposal":proposal,"relinkedProgram":linked["program"],"actualRelinkedProgramDigest":linked["programDigest"],"actualPureReopenedSourceEstablished":true,"actualIndependentWholeObjectiveFulfillmentEstablished":false})))
}

/// A pure return-only target with an exact unconditional original caller
/// expectation has a source-bounded constructive alternative. Reopen that
/// actual source first instead of exhausting the grant on IR enumeration
/// before trying the already independently acquired implementation. Complex
/// bodies and competing expectations retain their existing causal search.
fn direct_original_return_contract(snapshot:&Value,entry:&Value,oracles:&[Oracle],memory:u64)->R<Option<usize>>{
 let Some(path)=entry["path"].as_str()else{return Ok(None)};let Some(symbol)=entry["symbol"].as_str()else{return Ok(None)};
 let Some(row)=snapshot["files"].as_array().into_iter().flatten().find(|r|r["path"]==path)else{return Ok(None)};
 let Some(source)=row["source"].as_str()else{return Ok(None)};if row["sha256"]!=sha(source){return Err("E_INTEGRITY: exact original direct-return source changed".into());}
 let tree=match python_syntax::module(source,memory/8){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Err(e),Err(_)=>return Ok(None)};
 let declarations=tree["body"].as_array().into_iter().flatten().filter(|r|k(r)=="FunctionDef"&&r["name"]==symbol).collect::<Vec<_>>();
 let [definition]=declarations.as_slice()else{return Ok(None)};
 let body=definition["body"].as_array().into_iter().flatten().filter(|r|!(k(r)=="Expr"&&k(&r["value"])=="Constant"&&r["value"]["value"].is_string())).collect::<Vec<_>>();
 if body.len()!=1||k(body[0])!="Return"||body[0]["value"].is_null(){return Ok(None);}
 // This optimization relies on an original unconditional comparison
 // discovered in a real caller, not a few generated output examples.
 let eligible=oracles.iter().enumerate().filter(|(_,o)|o.contract["actualOriginalTargetDeclaration"]==*entry&&o.contract["actualReferenceDoesNotReachTarget"]==true&&
  o.contract["actualExistingTestEvidenceRead"]==false&&o.contract["actualOriginalAssertion"].is_string()&&o.contract["actualConstructedShadowSource"].is_string()&&
  o.contract["actualOriginalArgumentRoleMapping"].is_object()).collect::<Vec<_>>();
 let Some((first,oracle))=eligible.first()else{return Ok(None)};
 if eligible.len()!=oracles.len()||eligible.iter().any(|(_,other)|other.program!=oracle.program){return Ok(None);}
 Ok(Some(*first))
}


/// Compare executable source computations, not a few predicted examples.
/// Exact program equality is sufficient. A single closed root can also be
/// compared modulo its independently relocated callable identifier: every
/// parameter, local binding, operator, argument, literal and nested body
/// remains byte-for-byte identical. Multiple or different closures fall
/// back to the existing general source reasoning and candidate competition.
fn exact_direct_program_identity(left:&Value,right:&Value)->R<Option<Value>>{
 analysis::pure_closed(left)?;analysis::pure_closed(right)?;
 if left==right{return Ok(Some(json!({"actualExactPureProgramIdentity":true,"actualOnlyRootDeclarationRenamed":false,"exactCanonicalProgramDigest":digest("control.source-contract-exact-executable-identity",left)?,"actualIndependentWholeObjectiveFulfillmentEstablished":false})));}
 // The source linker chooses temporary variable identities based on its
 // source traversal. Derive alpha identities from actual independently
 // inspected lexical definition edges, not names or literal text patterns.
 fn lexical_normalize(program:&Value)->Option<Value>{
  let(nodes,_)=analysis::inspect_nodes(program,None).ok()?;let mut result=program.clone();let mut definitions=BTreeMap::<String,(String,String)>::new();let mut names=BTreeSet::<String>::new();
  for n in &nodes{names.extend(n.lexical_definitions.keys().cloned());}
  for n in nodes.iter().filter(|n|n.operation=="let"){
   let bindings=program.pointer(&n.path)?["bindings"].as_array()?;
   for (i,binding) in bindings.iter().enumerate(){let name=binding["name"].as_str()?;names.insert(name.into());let base=format!("{}/bindings/{i}",n.path);let value=format!("{base}/value");let field=format!("{base}/name");definitions.insert(value,(field,name.into()));}
  }
  if let Some(functions)=program["functions"].as_object(){for(name,f)in functions{let base=format!("/functions/{}/parameters",analysis::escape(name));for(i,p)in f["parameters"].as_array()?.iter().enumerate(){let name=p.as_str()?;names.insert(name.into());let path=format!("{base}/{i}");definitions.insert(path.clone(),(path,name.into()));}}}
  let mut renames=BTreeMap::<String,String>::new();for path in definitions.keys(){let canonical=format!("__asterion_exact_lexical_{}",asterion_store::persistence::hash(path.as_bytes()));if names.contains(&canonical){return None;}renames.insert(path.clone(),canonical);}
  for n in nodes.iter().filter(|n|n.operation=="var"){
    let original=program.pointer(&n.path)?["name"].as_str()?;let definition=n.lexical_definitions.get(original)?;
    if let Some(canonical)=renames.get(definition){result.pointer_mut(&n.path)?["name"]=json!(canonical);}
  }
  for (definition,(field,original))in definitions{let target=result.pointer_mut(&field)?;if target.as_str()!=Some(original.as_str()){return None;}*target=json!(renames.get(&definition)?);}
  // Re-inspect the actual canonical result. Unknown binders are left
  // untouched; only the independently proved lexical edges are relocated.
  analysis::pure_closed(&result).ok()?;Some(result)
 }
 if let Some((a,b))=lexical_normalize(left).zip(lexical_normalize(right)){if a==b{return Ok(Some(json!({"actualExactPureProgramIdentity":true,"actualOnlyRootDeclarationRenamed":false,"actualExactLexicalDefinitionRelocation":true,"exactCanonicalProgramDigest":digest("control.source-contract-exact-executable-identity",&a)?,"actualIndependentWholeObjectiveFulfillmentEstablished":false})));}}
 fn root_normalize(program:&Value)->Option<Value>{
  let functions=program["functions"].as_object()?;if functions.len()!=1||program["body"]["op"]!="call"{return None;}
  let (name,definition)=functions.iter().next()?;if program["body"]["name"]!=name.as_str(){return None;}
  let mut revised=program.clone();let root="__asterion_exact_closed_callable_identity__";
  if name!=root&&functions.contains_key(root){return None;}
  // Walk only actual executable source nodes. A literal record with keys
  // such as "op" or "name" is data and must never be alpha-renamed.
  let (nodes,_)=analysis::inspect_nodes(program,None).ok()?;
  for n in nodes.iter().filter(|n|n.operation=="call"){
   let node=revised.pointer_mut(&n.path)?;if node["name"]!=name.as_str(){return None;}node["name"]=json!(root);
  }
  let definition=revised["functions"].get(name.as_str())?.clone();revised["functions"]=json!({(root):definition});Some(revised)
 }
 let Some((a,b))=root_normalize(left).and_then(|v|lexical_normalize(&v)).zip(root_normalize(right).and_then(|v|lexical_normalize(&v)))else{return Ok(None)};
 if a!=b{return Ok(None);}Ok(Some(json!({"actualExactPureProgramIdentity":true,"actualOnlyRootDeclarationRenamed":true,"actualExactLexicalDefinitionRelocation":true,"exactCanonicalProgramDigest":digest("control.source-contract-exact-executable-identity",&a)?,"actualIndependentWholeObjectiveFulfillmentEstablished":false})))
}
/// A source-independent, unconditional production contract can directly
/// construct and constrain the target before an exhaustive probe inventory.
/// Reopen the actual emitted source and establish exact pure computational
/// identity with the original caller's independent expectation. Observe an
/// actual contradictory original execution and a separate frozen-source
/// witness. Do not equate program identity relative to one source contract
/// with independently established whole-objective correctness.
fn exact_direct_source_candidate(q:&Value,snapshot:&Value,entry:&Value,original:&Value,oracles:&[Oracle],probes:&[Value],b:&mut Budget,memory:u64,c:&AtomicBool)->R<Option<Value>>{
 if q["diagnoseOnly"]==true{return Ok(None);}
 let Some(at)=direct_original_return_contract(snapshot,entry,oracles,memory)?else{return Ok(None);};let oracle=&oracles[at];
 let Some(mut reified)=transplant_original_contract(snapshot,entry,original,oracle,memory,c)?else{return Ok(None);};
 let Some(identity)=exact_direct_program_identity(&oracle.program,&reified["relinkedProgram"])?else{return Ok(None);};
 let mut witnessed=None;let mut tended=0usize;
 for probe in probes.iter().filter(|r|matches!(r["partition"].as_str(),Some("fit"|"finite-domain-probe"))){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: exact original source-directed construction".into());}
  let input=&probe["input"];let Some((want,evidence))=expected(oracles,input,b,c)?else{continue;};tended+=1;
  let old=match b.run(&original["program"],input,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(e)=>json!({"actualOriginalSourceExecutionError":e})};
  if old.get("output")==Some(&want)&&old["receipt"].is_object(){continue;}
  let actual=b.run(&reified["relinkedProgram"],input,c)?;if actual["output"]!=want{return Err("E_EVIDENCE: exact original source identity did not replay the actual contradiction".into());}
  witnessed=Some(json!({"id":probe["id"],"input":input,"partition":"fit","actualOriginalSourceBehavior":old,"actualOriginalSourceExpected":want,"actualOriginalSourceContractEvidence":evidence,"actualReopenedSourceExecution":actual,"matched":true}));break;
 }
 let Some(witness)=witnessed else{return Ok(None)};
 let proof=json!({"schema":"asterion.control.exact-direct-original-contract-construction/1","actualSourceContractIdentity":identity,"actualOriginalContradictionWitness":witness,
  "actualOriginalProductionContract":oracle.contract,"actualOriginalProbeObservationsBeforeContradiction":tended,"actualNoUnexecutedProspectiveInputCountedAsPassed":true,"actualIndependentWholeObjectiveFulfillmentEstablished":false});
 reified["sourceProposal"]["actualExactDirectOriginalContractConstruction"]=proof.clone();
 let frozen=json!({"actualNativeCandidateDigest":digest("control.production-contract-native-candidate",&reified["relinkedProgram"])?,"actualCandidateSourceReason":{"kind":"exact-original-source-directed-computational-construction","actualUnconditionalOriginalCallerContract":oracle.contract},"actualSourceMaterialization":reified,"actualReopenedProgram":reified["relinkedProgram"],"actualSourceConstructionReplay":[witness]});
 let pin=digest("control.production-contract-frozen-source-repair",&frozen)?;
 let mut reserved=None;
 for probe in probes.iter().filter(|r|r["partition"]=="final-evaluation"&&r["input"]!=witness["input"]){
   let x=&probe["input"];let Some((want,evidence))=expected(oracles,x,b,c)?else{continue;};let got=b.run(&frozen["actualReopenedProgram"],x,c)?;
   if got["output"]!=want{return Err("E_EVIDENCE: exact original candidate failed actual reserved source-contract replay".into());}
   reserved=Some(json!({"input":x,"actualOriginalSourceExpected":want,"actualOriginalSourceEvidence":evidence,"actualReopenedSourceOutput":got["output"],"actualReopenedSourceReceipt":got["receipt"],"matched":true}));break;
 }
 let Some(reserved)=reserved else{return Ok(None)};
 Ok(Some(json!({"schema":"asterion.control.production-contract-repository-diagnosis/1","state":"native-frozen-production-contract-source-invention-candidate","originalEntry":entry,
   "actualOriginalDevelopmentContradictions":1,"actualOriginalAdmittedDevelopmentCases":tended,"actualExactDirectOriginalContractConstruction":proof,
   "actualFrozenProductionSourceRepair":{"candidateDigest":pin,"candidate":frozen},"actualReservedSourceDerivedRepairAssessment":[reserved],"actualOriginalSourceReservedAssessmentAdmitted":1,
   "actualOriginalSourceFilesModified":false,"actualOriginalRepositoryModified":false,"actualHostCompilationEstablished":false,"actualIndependentAuthoredEvaluationEstablished":false,
   "actualProspectiveInputsNotExecutedAsRedundantUnderExactSourceIdentity":true,"sourceProposal":frozen["actualSourceMaterialization"]["sourceProposal"],"externalEffectsAuthorized":false,"publicationAuthorized":false})))
}

fn source_candidates(
 q:&Value,snapshot:&Value,entry:&Value,original:&Value,oracles:&[Oracle],probes:&[Value],b:&mut Budget,memory:u64,c:&AtomicBool
)->R<Option<Value>>{
 if let Some(candidate)=exact_direct_source_candidate(q,snapshot,entry,original,oracles,probes,b,memory,c)?{return Ok(Some(candidate));}
 let mut rows=vec![];let mut mismatches=0usize;let mut actual_admitted=0usize;
 for probe in probes.iter().filter(|r|matches!(r["partition"].as_str(),Some("fit"|"finite-domain-probe"))){
  let x=&probe["input"];let Some((wanted,evidence))=expected(oracles,x,b,c)?else{continue;};actual_admitted+=1;
  match b.run(&original["program"],x,c){
   Ok(got)=>{mismatches+=usize::from(got["output"]!=wanted);rows.push(json!({"id":probe["id"],"input":x,"partition":"fit","state":"observed-completion","observedOriginalSource":true,"nativeExecutionReceipt":got["receipt"],"output":got["output"],"objectiveAssessment":[{"expected":wanted,"actualReferenceDirectedOriginalSourceRequirement":true,"actualOriginalReferenceObservation":evidence}]}));},
   Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),
   Err(e)=>{mismatches+=1;rows.push(json!({"id":probe["id"],"input":x,"partition":"fit","state":"actual-original-source-execution-failed","observedOriginalSource":true,"actualOriginalExecutionError":e,"objectiveAssessment":[{"expected":wanted,"actualReferenceDirectedOriginalSourceRequirement":true,"actualOriginalReferenceObservation":evidence}]}));}
  }
 }
 if mismatches==0{return Ok(None);}
 let mut report=json!({"schema":"asterion.control.production-contract-repository-diagnosis/1","state":"native-original-production-contract-contradiction","originalEntry":entry,"originalLinkedSourceDigest":original["programDigest"],"actualSourceDerivedProductionContracts":oracles.iter().map(|o|o.contract.clone()).collect::<Vec<_>>(),"actualOriginalDevelopmentContradictions":mismatches,"actualOriginalAdmittedDevelopmentCases":actual_admitted,"actualOriginalDevelopmentContractExecutions":rows,"actualIndependentAuthoredEvaluationEstablished":false,"actualOriginalRepositoryModified":false,"actualHostCompilationEstablished":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 if q["diagnoseOnly"]==true{return Ok(Some(report));}
 let fit=json!({"actualReferenceDirectedCausalFit":true,"cases":rows,"originalIndependentEvaluationOpened":false});
 let mut candidates=vec![];
 // Prefer small synthesized causal edits, preserving the original repository
 // machinery. A source contract is not a request to replace all code.
 let mut causal_grant=b.investigation_slice(4)?;
 let causal_plans=repository_objective_repair::reference_directed_causal_plans(&original["program"],&fit,&q["grant"],memory,&mut causal_grant,c);
 b.settle_investigation(&causal_grant)?;
 match causal_plans{
  Ok(plans)=>for edits in plans{if let Ok(candidate)=repository_objective_repair::materialize(&original["program"],&json!(edits)){if candidate!=original["program"]{candidates.push((candidate,json!({"kind":"source-constraint-directed-causal-invention","edits":edits})));}}},
  Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),
  Err(e)=>report["actualSourceCausalInventionUnresolved"]=json!(e)
 }
 // The full independent source predicate also establishes a constructive
 // alternative when no local patch can reproduce the original behavior.
 for o in oracles{if o.program!=original["program"]&&!candidates.iter().any(|(p,_)|p==&o.program){candidates.push((o.program.clone(),json!({"kind":"source-derived-constructive-replacement","originalContract":o.contract})));}}
 let mut qualified=vec![];let mut used=BTreeSet::new();
 for (candidate,reason) in candidates{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: production contract repair".into());}
  let pin=digest("control.production-contract-native-candidate",&candidate)?;if !used.insert(pin.clone()){continue;}
  let mut all=true;let mut assessed=vec![];
  for probe in probes.iter().filter(|p|matches!(p["partition"].as_str(),Some("fit"|"finite-domain-probe"|"candidate-selection"))){
   let x=&probe["input"];let Some((wanted,proof))=expected(oracles,x,b,c)?else{continue;};
   let got=match b.run(&candidate,x,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(_)=>{all=false;break;}};
   if got["output"]!=wanted{all=false;break;}
   assessed.push(json!({"input":x,"actualOriginalSourceExpected":wanted,"actualSourceEvidence":proof,"actualProposedOutput":got["output"],"matched":true}));
  }
  if !all||assessed.len()<actual_admitted{continue;}
  let reified=match repository_objective_repair::materialize_verified_transfer(snapshot,entry,original,&candidate,memory,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{
   let Some(oracle)=oracles.iter().find(|o|o.program==candidate)else{continue;};let Some(v)=transplant_original_contract(snapshot,entry,original,oracle,memory,c)?else{continue;};
   // Re-check the actual emitted source, not just its derivation. A copied
   // name can bind differently in the target module.
   let mut reopened_matches=true;for row in &assessed{let got=match b.run(&v["relinkedProgram"],&row["input"],c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(_)=>{reopened_matches=false;break;}};if got["output"]!=row["actualOriginalSourceExpected"]{reopened_matches=false;break;}}
   if !reopened_matches{continue;}v
  }};
  qualified.push(json!({"actualNativeCandidateDigest":pin,"actualCandidateSourceReason":reason,"actualSourceConstructionReplay":assessed,"actualSourceMaterialization":reified,"actualReopenedProgram":reified["relinkedProgram"]}));

 }
 // Source structure and actual semantic equality distinguish exact
 // alternatives; do not silently select arbitrary implementations.
 // Deduplicate exact source products: multiple internal derivations of
 // the same replacement are not distinct repairs. Prefer an established
 // causal edit, then unique least-changed source; retain true alternatives.
 let mut by_source=BTreeMap::<String,Value>::new();for row in qualified{
  let proposal=&row["actualSourceMaterialization"]["sourceProposal"];
  let identity=if let Some(files)=proposal["sourceEdits"].as_array(){let mut pins=files.iter().map(|f|json!([f["path"],f["afterSha256"]]).to_string()).collect::<Vec<_>>();pins.sort();pins.join("|")}else{json!([proposal["sourcePath"],proposal["afterSha256"]]).to_string()};
  let prefer=row["actualCandidateSourceReason"]["kind"]=="source-constraint-directed-causal-invention";
  if by_source.get(&identity).is_none_or(|old|prefer&&old["actualCandidateSourceReason"]["kind"]!="source-constraint-directed-causal-invention"){by_source.insert(identity,row);}
 }
 let qualified=by_source.into_values().collect::<Vec<_>>();let causal=qualified.iter().filter(|r|r["actualCandidateSourceReason"]["kind"]=="source-constraint-directed-causal-invention").collect::<Vec<_>>();
 let selected=if causal.is_empty(){qualified.iter().collect::<Vec<_>>()}else{causal};
 report["actualSourceRepairCandidateCount"]=json!(selected.len());
 fn cost(snapshot:&Value,row:&Value)->Option<(usize,usize)>{let p=&row["actualSourceMaterialization"]["sourceProposal"];let edits=p["sourceEdits"].as_array().map(|v|v.iter().collect::<Vec<_>>()).unwrap_or_else(||vec![p]);let mut changed=0usize;
  for edit in &edits{let path=edit["path"].as_str().or_else(||edit["sourcePath"].as_str())?;let old=snapshot["files"].as_array()?.iter().find(|f|f["path"]==path)?["source"].as_str()?;let new=edit["replacementSource"].as_str().or_else(||edit["afterSource"].as_str())?;
   let prefix=old.as_bytes().iter().zip(new.as_bytes()).take_while(|(a,b)|a==b).count();let suffix=old.as_bytes()[prefix..].iter().rev().zip(new.as_bytes()[prefix..].iter().rev()).take_while(|(a,b)|a==b).count();changed=changed.saturating_add(old.len()+new.len()-2*prefix-2*suffix);
  }Some((edits.len(),changed))
 }
 let frozen=if selected.len()==1{selected[0]}else{
  let ranked=selected.iter().filter_map(|row|cost(snapshot,row).map(|score|(score,*row))).collect::<Vec<_>>();let best=ranked.iter().map(|(score,_)|*score).min();let winners=ranked.iter().filter(|(score,_)|Some(*score)==best).collect::<Vec<_>>();
  report["actualProductionContractRepairAlternatives"]=json!(ranked.iter().map(|(score,row)|json!({"candidateDigest":row["actualNativeCandidateDigest"],"sourceChangeCost":score,"actualSourceProposal":row["actualSourceMaterialization"]["sourceProposal"]})).collect::<Vec<_>>());
  if ranked.len()!=selected.len()||winners.len()!=1{report["actualProductionContractRepairAlternativeAmbiguity"]=json!(selected.iter().map(|r|r["actualNativeCandidateDigest"].clone()).collect::<Vec<_>>());return Ok(Some(report));}
  report["actualSourceCandidateSelectionBasis"]=json!("unique minimal changed source among independently source-observed candidates, not general behavioral equivalence");winners[0].1
 };let frozen_pin=digest("control.production-contract-frozen-source-repair",frozen)?;
 // Only after exact source materialization and freezing do we open the
 // prepartitioned source-derived reserved inputs. They are separate source
 // observations, not independently authored owner acceptance labels.
 let mut reserved=vec![];let mut admitted=0usize;let mut passed=true;
 for probe in probes.iter().filter(|r|r["partition"]=="final-evaluation"){
  let x=&probe["input"];let Some((want,evidence))=expected(oracles,x,b,c)?else{continue;};admitted+=1;
  let got=match b.run(&frozen["actualReopenedProgram"],x,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(e)=>{passed=false;reserved.push(json!({"input":x,"actualCandidateError":e,"matched":false}));continue;}};
  let matched=got["output"]==want;passed&=matched;reserved.push(json!({"input":x,"actualOriginalSourceExpected":want,"actualOriginalSourceEvidence":evidence,"actualReopenedSourceOutput":got["output"],"actualReopenedSourceReceipt":got["receipt"],"matched":matched}));
 }
 report["actualFrozenProductionSourceRepair"]=json!({"candidateDigest":frozen_pin,"candidate":frozen});
 report["actualReservedSourceDerivedRepairAssessment"]=json!(reserved);
 report["actualOriginalSourceReservedAssessmentAdmitted"]=json!(admitted);
 report["actualOriginalSourceReservedAssessmentPassed"]=json!(admitted>0&&passed);
 if admitted>0&&passed{report["state"]=json!("native-frozen-production-contract-source-repair-candidate");report["sourceProposal"]=frozen["actualSourceMaterialization"]["sourceProposal"].clone();}
 Ok(Some(report))
}

/// Admit exact source stubs independently of whether the incomplete original
/// body can enter the native executable subset. The original declaration,
/// signature, and surrounding source bytes remain unchanged.
fn stub_statement(definition:&Value)->Option<&Value>{
 let mut body=definition["body"].as_array()?.iter().filter(|r|!(k(r)=="Expr"&&k(&r["value"])=="Constant"&&r["value"]["value"].is_string()));
 let statement=body.next()?;if body.next().is_some(){return None;}
 if k(statement)=="Pass"{return Some(statement);}
 if k(statement)=="Raise"{
  let exception=&statement["exc"];
  let name=if k(exception)=="Call"{dotted(&exception["func"])?}else{dotted(exception)?};
  if name.len()==1&&name[0]=="NotImplementedError"{return Some(statement);}
 }
 None
}
fn stub_source_candidates(
 q:&Value,snapshot:&Value,module:&Module,target:&Site,entry:&Value,oracles:&[Oracle],probes:&[Value],return_shape:&Value,b:&mut Budget,memory:u64,c:&AtomicBool
)->R<Option<Value>>{
 let definition=&module.definitions[&target.symbol];
 let Some(statement)=stub_statement(definition)else{return Ok(None);};
 let Some((a,z))=span(&module.source,statement)else{return Ok(None);};
 let definition_start=span(&module.source,definition).ok_or("E_INTEGRITY: original stub source declaration range")?.0;
 let parameters=formals(definition).ok_or("E_SCOPE: original stub callable formal parameters")?;
 let mut report=json!({"schema":"asterion.control.production-contract-repository-diagnosis/1","state":"native-original-production-contract-missing-implementation","originalEntry":entry,"actualOriginalSourceStubByteSpan":[a,z],"actualOriginalSourceStub":&module.source[a..z],"actualOriginalSourceStubSha256":sha(&module.source),"actualSourceDerivedProductionContracts":oracles.iter().map(|o|o.contract.clone()).collect::<Vec<_>>(),"actualOriginalRepositoryModified":false,"actualIndependentAuthoredEvaluationEstablished":false,"actualHostCompilationEstablished":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 if q["diagnoseOnly"]==true{return Ok(Some(report));}
 let binding=json!({"schema":"asterion.control.python-source-binding/1","sourceSha256":sha(&module.source),"sourcePath":module.path,"entry":target.symbol,"parameters":parameters,"signature":{"vararg":null,"ellipsisParameters":[]},"definitionStartByte":definition_start,"expressionStartByte":a,"expressionEndByte":z,"originalExpression":&module.source[a..z],"replacementKind":"function-statements","sourceDeclaredExceptionOutcomes":false,"profile":"original-source-derived-missing-implementation"});
 let mut candidates=BTreeMap::<String,Value>::new();
 for oracle in oracles{
  let candidate=&oracle.program;
  let proposal=if let Some(statement)=oracle.contract["actualConstructedDocumentaryStatement"].as_str(){
   // Exact one-statement reification of a source-owned documentary
   // computation. It is not a generic runtime prelude or an emitted stub.
   let mut replacement=module.source.clone();replacement.replace_range(a..z,statement);
   json!({"state":"source-proposed","language":"python","sourcePath":module.path,"entry":target.symbol,"beforeSha256":sha(&module.source),"afterSha256":sha(&replacement),"replacementSource":replacement,"patch":{"startByte":a,"endByte":z,"before":&module.source[a..z],"after":statement},"nativeAuthoredSource":true,"minimalSourceTokenEdits":true,"actualOriginalDocumentarySourceExpression":oracle.contract["actualDerivedOriginalDocumentaryRules"],"sourceConstruction":{"targetSpecificExpressions":"independent original typed requirement computation","genericRuntimePrelude":"not required","targetCorrectionTemplateSupplied":false},"written":false,"publicationAuthorized":false})
  }else{match python_source::emit(&json!({"binding":binding,"source":module.source,"program":candidate})){Ok(v)=>v,Err(_)=>continue}};
  let Some(replacement)=proposal["replacementSource"].as_str()else{continue;};
  if replacement==module.source{continue;}
  let mut revised=snapshot.clone();let row=revised["files"].as_array_mut().ok_or("E_SOURCE: original stub source file inventory")?.iter_mut().find(|r|r["path"]==module.path).ok_or("E_INTEGRITY: original stub file disappeared")?;
  row["source"]=json!(replacement);if row.get("sha256").is_some(){row["sha256"]=json!(sha(replacement));}
  if let Some(o)=row.as_object_mut(){o.remove("syntax");o.remove("ast");}
  revised["revision"]=json!(format!("isolated-source-derived-stub-repair:{}",sha(replacement)));
  let linked=match repository::import(&json!({"snapshot":revised,"entry":entry,"grant":{"memoryBytes":memory}}),c){
   Ok(v)if v["state"]=="linked"=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),_=>continue
  };
  if analysis::pure_closed(&linked["program"]).is_err(){continue;}
  let mut accepted=true;let mut observations=vec![];
  for probe in probes.iter().filter(|r|matches!(r["partition"].as_str(),Some("fit"|"finite-domain-probe"|"candidate-selection"))){
   let input=&probe["input"];let Some((want,evidence))=expected(oracles,input,b,c)?else{continue;};
   if !return_shape.is_null()&&return_shape["kind"]!="any"&&!source_projection::matches_value_shape(return_shape,&want)?{accepted=false;break;}
   let got=match b.run(&linked["program"],input,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{accepted=false;break;}};
   if got["output"]!=want{accepted=false;break;}
   observations.push(json!({"input":input,"actualSourceExpected":want,"actualOriginalSourceContractEvidence":evidence,"actualReopenedSourceOutput":got["output"],"actualReopenedSourceReceipt":got["receipt"],"matched":true}));
  }
  if accepted&&!observations.is_empty(){candidates.entry(sha(replacement)).or_insert(json!({"sourceProposal":proposal,"actualReopenedSourceProgram":linked["program"],"actualReopenedSourceDigest":linked["programDigest"],"actualSourceDerivedDevelopmentObservations":observations,"actualUnchangedOriginalDeclaration":true}));}
 }
 if candidates.len()!=1{report["actualSourceDerivedStubRepairAlternatives"]=json!(candidates.values().collect::<Vec<_>>());return Ok(Some(report));}
 let (_,frozen)=candidates.pop_first().unwrap();let pin=digest("control.production-contract-frozen-stub-repair",&frozen)?;
 let mut reserved=vec![];let mut passed=true;let mut count=0usize;
 for probe in probes.iter().filter(|r|r["partition"]=="final-evaluation"){
  let input=&probe["input"];let Some((want,evidence))=expected(oracles,input,b,c)?else{continue;};count+=1;
  let got=match b.run(&frozen["actualReopenedSourceProgram"],input,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{passed=false;reserved.push(json!({"input":input,"actualReopenedSourceExecutionError":e,"matched":false}));continue;}};
  let matched=got["output"]==want;passed&=matched;reserved.push(json!({"input":input,"actualSourceExpected":want,"actualOriginalSourceContractEvidence":evidence,"actualReopenedSourceOutput":got["output"],"actualReopenedSourceReceipt":got["receipt"],"matched":matched}));
 }
 report["actualFrozenSourceDerivedStubMechanism"]=json!({"candidateDigest":pin,"candidate":frozen});
 report["actualReservedSourceDerivedRepairAssessment"]=json!(reserved);
 report["actualOriginalSourceReservedAssessmentAdmitted"]=json!(count);
 if passed&&count>0{report["state"]=json!("native-frozen-production-contract-source-invention-candidate");report["sourceProposal"]=frozen["sourceProposal"].clone();}
 Ok(Some(report))
}

/// Both source-language production solvers share the exact ordinary
/// repository objective carrier. A Rust fallback may not hide the Python
/// solver's result behind an unrelated private objective field.
fn original_production_objective(q:&Value)->R<String>{
 if let Some(original)=q["probeObjective"].as_str().filter(|v|!v.trim().is_empty()){
  if q["objective"].as_str().is_some_and(|other|other!=original){return Err("E_INTEGRITY: conflicting original repository objectives".into());}Ok(original.to_owned())
 }else{nonempty(q,"objective")}
}
pub(super) fn propose(q:&Value,discovery:&Value,c:&AtomicBool)->R<Option<Value>>{
 let snapshot=&q["snapshot"];
 let objective=original_production_objective(q)?;
 if q["diagnoseOnly"]==true{return Ok(None);}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 let mut b=Budget::new(q)?;
 let mut modules=vec![];
 let mut resident=0u64;
 for row in snapshot["files"].as_array().ok_or("E_SOURCE: original repository files")?{
  let Some(path)=row["path"].as_str().filter(|p|production(p))else{continue;};
  let Some(source)=row["source"].as_str()else{continue;};
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original production contract inventory".into());}
  b.spend(1,1)?;
  if row.get("sha256").is_some()&&row["sha256"]!=sha(source){return Err("E_INTEGRITY: original production source changed".into());}
  let tree=match python_syntax::module(source,memory/8){Ok(v)=>v,Err(_)=>continue};
  let Some(body)=tree["body"].as_array()else{continue;};
  resident=resident.saturating_add(resident_bytes(&tree)?.saturating_mul(3)).saturating_add(source.len()as u64);
  if resident>memory/3{return Ok(Some(json!({"schema":"asterion.control.original-source-production-contract-repair/1","state":"native-production-contract-inventory-needs-renewed-memory","actualOriginalRepositoryModified":false,"actualExistingTestLabelsRead":false,"actualRequiredInventoryBytes":resident,"externalEffectsAuthorized":false,"publicationAuthorized":false})));}
  let mut definitions=BTreeMap::new();let mut duplicate=BTreeSet::new();
  for row in body{if k(row)=="FunctionDef"{if let Some(name)=row["name"].as_str(){if definitions.insert(name.to_owned(),row.clone()).is_some(){duplicate.insert(name.to_owned());}}}}
  definitions.retain(|name,_|!duplicate.contains(name));
  let module_name=row["module"].as_str().filter(|v|!v.is_empty()).map(str::to_owned).or_else(||super::super::repository::implicit_python_module(path));
  modules.push(Module{path:path.into(),module_name,source:source.into(),body:body.clone(),definitions});
 }
 if modules.is_empty(){return rust_production::propose(q,discovery,c);}
 let all=discover(&modules,&mut b,c)?;
 let terms=words(&objective);let exact_objective_symbols=objective.split(|c:char|!c.is_alphanumeric()&&c!='_').filter(|s|!s.is_empty()).map(str::to_lowercase).collect::<BTreeSet<_>>();
 let mut groups=BTreeMap::<Site,Vec<Contract>>::new();for row in all{groups.entry(row.target.clone()).or_default().push(row);}
 // Missing and unlinked original declarations deserve independent discovery
 // from their actual owned documentation, not only production assertions.
 for (i,module) in modules.iter().enumerate(){for(symbol,definition)in &module.definitions{if definition["body"].as_array().and_then(|b|b.first()).is_some_and(|v|k(v)=="Expr"&&k(&v["value"])=="Constant"&&v["value"]["value"].is_string())||exact_objective_symbols.contains(&symbol.to_lowercase()){groups.entry(Site{module:i,symbol:symbol.clone()}).or_default();}}}
 let mut ranked=groups.into_iter().map(|(target,contracts)|{
  let score=words(&target.symbol).intersection(&terms).count()+words(&modules[target.module].path).intersection(&terms).count()+contracts.iter().map(|r|words(&r.caller.symbol).intersection(&terms).count()).max().unwrap_or(0);
  (score,target,contracts)
 }).collect::<Vec<_>>();ranked.sort_by_key(|r|(std::cmp::Reverse(r.0),r.1.clone()));
 let strongest=ranked.first().map_or(0,|r|r.0);let oracle_cache_per_scope=memory/8/(ranked.len().max(1)as u64);
 let mut diagnoses=vec![];let mut scopes=vec![];let mut unresolved_contradiction=false;
 for (score,target,contracts) in ranked{
  let e=entry(&modules,&target);
  let declaration=&modules[target.module].definitions[&target.symbol];
  let Some(signature)=source_projection::python_declared_signature(declaration)else{continue;};
  let projection=source_projection::python_witness_projection(&signature);
  if source_projection::validate(&projection).is_err(){continue;}
  let mut sources=documentary::acquire(snapshot,&modules[target.module],&target,&e,&signature,&projection,&objective,memory/4,c)?;
  if strongest>0&&score<strongest&&sources.is_empty()&&contracts.is_empty(){continue;}
  for ct in contracts{
   if let Some(other)=&ct.opposite{
    // For a symmetric source relation we need original objective evidence
    // naming which implementation should conform to the other.
    let target_match=words(&target.symbol).intersection(&terms).count();
    let other_match=words(&other.symbol).intersection(&terms).count();
    if target_match==0||target_match<=other_match{continue;}
   }
   match oracle(snapshot,&modules,&ct,memory/4,c){Ok(Some(v))=>sources.push(v),Ok(None)=>{},Err(x)if x.starts_with("E_CANCELLED")=>return Err(x),Err(_)=>{}}
  }
  if sources.is_empty(){continue;}prepare_cache(&sources,oracle_cache_per_scope);
  let identity=json!({"originalEntry":e,"originalSignature":signature,"originalProductionContracts":sources.iter().map(|o|o.contract.clone()).collect::<Vec<_>>()});
  let mut probes=probe_rows(&projection["shape"],&identity,&sources,memory/8,c)?;documentary::augment_probes(&mut probes,&sources,&projection)?;
  let (probes,portfolio)=source_predicate_portfolio(probes,&sources,memory/8,c)?;
  let is_stub=stub_statement(declaration).is_some();let mut original_linked=false;
  let candidate=if is_stub{
   stub_source_candidates(q,snapshot,&modules[target.module],&target,&e,&sources,&probes,&signature["returnProjection"]["shape"],&mut b,memory/2,c)
  }else{
   let original=match repository::import(&json!({"snapshot":snapshot,"entry":e,"grant":{"memoryBytes":memory/4}}),c){Ok(v)if v["state"]=="linked"=>v,Err(x)if x.starts_with("E_CANCELLED")=>return Err(x),other=>{unresolved_contradiction=true;diagnoses.push(json!({"originalEntry":e,"actualOriginalProductionContracts":sources.iter().map(|o|o.contract.clone()).collect::<Vec<_>>(),"actualOriginalSourceBehaviorNotEstablished":true,"actualOriginalSourceLinkUnresolved":match other{Ok(v)=>v,Err(x)=>json!(x)}}));continue}};
   if analysis::pure_closed(&original["program"]).is_err(){unresolved_contradiction=true;diagnoses.push(json!({"originalEntry":e,"actualOriginalProductionContracts":sources.iter().map(|o|o.contract.clone()).collect::<Vec<_>>(),"actualOriginalSourceBehaviorNotEstablished":true,"actualOriginalSourcePureSemanticsUnresolved":true}));continue;}original_linked=true;
   source_candidates(q,snapshot,&e,&original,&sources,&probes,&mut b,memory/2,c)
  };
  let proposal=match candidate{
   Ok(Some(mut v))=>{v["actualSourceDirectedDevelopmentPortfolio"]=portfolio.clone();let proposal=v.get("sourceProposal").cloned();unresolved_contradiction|=proposal.is_none();diagnoses.push(v);proposal},Ok(None)=>{unresolved_contradiction|=is_stub;None},Err(x)if x.starts_with("E_CANCELLED")=>return Err(x),Err(x)=>{unresolved_contradiction=true;diagnoses.push(json!({"originalEntry":e,"actualProductionContractResourceOrConstructionUnresolved":x,"actualSourceDirectedDevelopmentPortfolio":portfolio}));None}
  };scopes.push(joint_transaction::Scope{entry:e,sources,probes,proposal,original_scope_linked:original_linked});
 }
 if diagnoses.is_empty(){return rust_production::propose(q,discovery,c);}
 let mut result=json!({"schema":"asterion.control.original-source-production-contract-repair/1","state":"native-source-derived-repository-diagnosis","entryDiscovery":discovery,"originalObjective":objective,"actualOriginalProductionContractDiagnoses":diagnoses,"actualOriginalSourceFilesModified":false,"actualExistingTestLabelsRead":false,"actualIndependentWholeObjectiveFulfillmentEstablished":false,"actualHostCompilationEstablished":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"receipt":b.receipt()});
 let proposals=diagnoses.iter().filter_map(|r|r.get("sourceProposal")).cloned().collect::<Vec<_>>();
 if !unresolved_contradiction&&!proposals.is_empty(){match joint_transaction::qualify(snapshot,&scopes,memory/2,&mut b,c){Ok(Some(joint))=>{result["state"]=json!(if proposals.len()==1{"native-frozen-source-derived-repository-repair-candidate"}else{"native-frozen-joint-original-source-derived-repository-repair-candidate"});joint_transaction::retain_candidate(&mut result,snapshot,&objective,joint)?;},Ok(None)=>{result["actualJointSourceContractRequalificationUnresolved"]=json!(true);},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>result["actualJointSourceContractRequalificationUnresolved"]=json!(e)}}
 result["actualUnresolvedContradictedSourcePort"]=json!(unresolved_contradiction);result["actualOriginalSourceOracleObservationCache"]=json!(scopes.iter().flat_map(|s|s.sources.iter().map(Oracle::cache_receipt)).collect::<Vec<_>>());result["receipt"]=b.receipt();Ok(Some(result))
}
