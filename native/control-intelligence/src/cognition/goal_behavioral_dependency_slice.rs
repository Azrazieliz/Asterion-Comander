//! Productive source-derived output slicing. A source may implement a
//! useful computation as part of a larger unrelated objective. Extract its
//! exact value dependency closure from owned pure source, preserve all
//! selected control/lexical dependencies and reachable function bodies,
//! and reopen original full and sliced behaviors separately before any
//! newly acquired operator can be qualified.
use super::{engineering,native_skill,R,esc,sha,stop};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::AtomicBool;

fn parts(path:&str)->Option<Vec<String>>{
 if path.is_empty(){return Some(vec![]);}
 let mut result=Vec::new();for raw in path.strip_prefix('/')?.split('/'){let mut decoded=String::new();let mut chars=raw.chars();while let Some(c)=chars.next(){if c!='~'{decoded.push(c);continue;}match chars.next(){Some('0')=>decoded.push('~'),Some('1')=>decoded.push('/'),_=>return None,}}result.push(decoded);}Some(result)
}
fn pointer(parts:&[String])->String{parts.iter().map(|p|format!("/{}",esc(p))).collect()}
fn contains(parent:&str,child:&str)->bool{parent==child||parent.is_empty()||child.strip_prefix(parent).is_some_and(|p|p.starts_with('/'))}
fn get(expr:Value,path:&[String])->Value{if path.is_empty(){expr}else{json!({"op":"get","value":expr,"path":pointer(path)})}}
fn free(program_body:&Value,functions:&BTreeMap<String,Value>)->R<BTreeSet<String>>{
 let report=engineering::analyze_program(&engineering::program(program_body.clone(),functions),None)?;
 if report["pure"]!=true||report["callsWellBound"]!=true||report["missingFunctions"].as_array().is_none_or(|a|!a.is_empty()){return Err("E_SCOPE: source result slice has unresolved pure lexical dependencies".into());}
 Ok(report["freeVariables"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect())
}
fn calls(value:&Value,out:&mut BTreeSet<String>){
 if value["op"]=="const"{return;}
 if value["op"]=="call"{if let Some(name)=value["name"].as_str(){out.insert(name.to_owned());}}
 match value{Value::Array(a)=>for child in a{calls(child,out)},Value::Object(o)=>for(key,child)in o{if key!="pattern"{calls(child,out)}},_=>{}}
}
fn reachable(body:&Value,all:&BTreeMap<String,Value>)->R<BTreeMap<String,Value>>{
 let mut needed=BTreeSet::new();calls(body,&mut needed);let mut pending=needed.into_iter().collect::<Vec<_>>();let mut result=BTreeMap::new();
 while let Some(name)=pending.pop(){if result.contains_key(&name){continue;}let function=all.get(&name).ok_or("E_SCOPE: source slice callable is not part of exact original program")?;let mut next=BTreeSet::new();calls(&function["body"],&mut next);pending.extend(next);result.insert(name,function.clone());}
 Ok(result)
}
/// Track field-only uses of each free parameter through the original
/// analyzed lexical/control tree. A whole-value, dynamic, defaulted or
/// array-index use keeps the complete original argument. Other uses may
/// transport only their static record paths, including across nested
/// specialized call boundaries.
fn parameter_demands(body:&Value,report:&Value,parameters:&BTreeSet<&str>)->BTreeMap<String,Option<Vec<Vec<String>>>>{
 let mut demands=BTreeMap::<String,Option<BTreeSet<String>>>::new();
 let program=json!({"body":body});
 for n in report["nodes"].as_array().into_iter().flatten().filter(|n|n["operation"]=="var"){
  let Some(mut at)=n["path"].as_str().filter(|p|p.starts_with("/body"))else{continue;};
  let Some(name)=program.pointer(at).and_then(|v|v["name"].as_str())else{continue;};
  if !parameters.contains(name)||n["lexicalDefinitions"].get(name).is_some(){continue;}
  let mut path=Vec::new();while let Some((parent,field))=at.rsplit_once('/'){
   if field!="value"{break;}let Some(node)=program.pointer(parent)else{break;};
   if node["op"]!="get"||node.get("default").is_some(){break;}
   let Some(more)=node["path"].as_str().and_then(parts)else{path.clear();break;};path.extend(more);at=parent;
  }
  // An unknown array or numeric object key must not be re-created as a
  // record merely because a particular original sample used that field.
  let record_only=!path.is_empty()&&path.iter().all(|p|!p.is_empty()&&p!="-"&&!p.bytes().all(|b|b.is_ascii_digit()));
  let entry=demands.entry(name.into()).or_insert_with(||Some(BTreeSet::new()));
  if record_only{if let Some(paths)=entry{paths.insert(pointer(&path));}}else{*entry=None;}
 }
 demands.into_iter().map(|(name,paths)|{let paths=paths.map(|paths|{let mut result=Vec::<String>::new();for p in paths{if !result.iter().any(|q|contains(q,&p)){result.push(p);}}result.into_iter().filter_map(|p|parts(&p)).collect()});(name,paths)}).collect()
}
type Demands=Vec<(usize,Option<Vec<Vec<String>>>)>;
struct Slicer<'a>{
 original:&'a Value,
 functions:BTreeMap<String,Value>,
 active:BTreeSet<(String,String)>,
 specialized:BTreeMap<(String,String),(String,Demands)>,
 work:u64,
 cancel:&'a AtomicBool,
}
impl<'a> Slicer<'a>{
 fn charge(&mut self)->R<()> {stop(self.cancel)?;if self.work==0{return Err("E_RESOURCE: native dependency slicing allocation exhausted".into());}self.work-=1;Ok(())}
 fn lexical_free(&self,body:&Value)->R<BTreeSet<String>>{free(body,&reachable(body,&self.functions)?)}
 /// Project exact output paths through known source dataflow. An unknown
 /// operation is preserved and selected at runtime rather than replaced
 /// with a guessed subexpression. Discarded eager computations can fail;
 /// hence slice/full equivalence is only judged where the full output
 /// actually existed, and never asserted as unconditional program equality.
 fn select(&mut self,expr:&Value,path:&[String])->R<Value>{
  self.charge()?;if path.is_empty(){return self.normalize(expr);}
  match expr["op"].as_str(){
   Some("record")=>{let child=expr["fields"].get(&path[0]).ok_or("E_SCOPE: selected original result field not produced by record")?;self.select(child,&path[1..])},
   Some("if")=>{let mut result=expr.clone();result["condition"]=self.normalize(&expr["condition"])?;result["then"]=self.select(&expr["then"],path)?;result["else"]=self.select(&expr["else"],path)?;Ok(result)},
   Some("let")=>self.let_slice(expr,path),
   Some("input")=>{let base=parts(expr["path"].as_str().unwrap_or("")).ok_or("E_TYPE: original source input pointer")?;let mut complete=base;complete.extend_from_slice(path);Ok(json!({"op":"input","path":pointer(&complete)}))},
   Some("get") if expr.get("default").is_none()=>{let mut complete=parts(expr["path"].as_str().ok_or("E_TYPE: original source property pointer")?).ok_or("E_TYPE: original source property path")?;complete.extend_from_slice(path);self.select(&expr["value"],&complete)},
   Some("call")=>self.call_slice(expr,path),
   _=>Ok(get(self.normalize(expr)?,path)),
  }
 }
 fn let_slice(&mut self,expr:&Value,path:&[String])->R<Value>{
  let body=self.select(&expr["body"],path)?;let mut needed=self.lexical_free(&body)?;let original=expr["bindings"].as_array().ok_or("E_TYPE: original sequential source let bindings")?;let mut bindings=Vec::new();
  for binding in original.iter().rev(){
   self.charge()?;let name=binding["name"].as_str().ok_or("E_TYPE: original lexical binding identity")?;
   if !needed.remove(name){continue;}
   let value=self.normalize(&binding["value"])?;needed.extend(self.lexical_free(&value)?);let mut retained=binding.clone();retained["value"]=value;bindings.push(retained);
  }
  if bindings.is_empty(){return Ok(body);}bindings.reverse();let mut result=expr.clone();result["bindings"]=json!(bindings);result["body"]=body;Ok(result)
 }
 fn projected_argument(&mut self,arg:&Value,paths:&[Vec<String>])->R<Value>{
  if paths.is_empty()||paths.iter().any(Vec::is_empty){return self.normalize(arg);}
  fn build(rows:&[(Vec<String>,Value)])->Option<Value>{
   if rows.len()==1&&rows[0].0.is_empty(){return Some(rows[0].1.clone());}
   if rows.is_empty()||rows.iter().any(|r|r.0.is_empty()){return None;}
   let mut groups=BTreeMap::<String,Vec<(Vec<String>,Value)>>::new();
   for(path,value)in rows{groups.entry(path[0].clone()).or_default().push((path[1..].to_vec(),value.clone()));}
   Some(json!({"op":"record","fields":groups.into_iter().map(|(name,rows)|Some((name,build(&rows)?))).collect::<Option<BTreeMap<_,_>>>()?}))
  }
  let mut selected=Vec::new();for path in paths{selected.push((path.clone(),self.select(arg,path)?));}
  build(&selected).ok_or("E_INTEGRITY: original parameter dependency path cut overlaps".into())
 }
 fn call_slice(&mut self,expr:&Value,path:&[String])->R<Value>{
  let name=expr["name"].as_str().ok_or("E_TYPE: original source callable name")?;let selected=pointer(path);let key=(name.to_owned(),selected.clone());
  if self.active.contains(&key){return Ok(get(self.normalize_call(expr)?,path));}
  let (special,kept)=if let Some(prior)=self.specialized.get(&key){prior.clone()}else{
   let original=self.original["functions"].get(name).cloned().ok_or("E_SCOPE: original callable unavailable for semantic projection")?;
   let params=original["parameters"].as_array().ok_or("E_TYPE: original callable parameter declarations")?;
   if !self.active.insert(key.clone()){return Ok(get(self.normalize_call(expr)?,path));}
   let body_res=self.select(&original["body"],path);self.active.remove(&key);let body=body_res?;
   let functions=reachable(&body,&self.functions)?;let report=engineering::analyze_program(&engineering::program(body.clone(),&functions),None)?;
   if report["pure"]!=true||report["callsWellBound"]!=true||report["missingFunctions"].as_array().is_none_or(|a|!a.is_empty()){return Err("E_SCOPE: projected original call has unresolved lexical dependencies".into());}
   let needed=report["freeVariables"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let names=params.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>();
   if names.len()!=params.len()||needed.iter().any(|name|!names.contains(name.as_str())){return Err("E_SCOPE: projection captures unknown caller lexical binding".into());}
   let demands=parameter_demands(&body,&report,&names);
   let kept=params.iter().enumerate().filter_map(|(i,name)|{let name=name.as_str()?;needed.contains(name).then(|| (i,demands.get(name).cloned().flatten()))}).collect::<Demands>();
   let fingerprint=sha(&json!([self.original["functions"][name],selected,body,kept]).to_string());let mut special=format!("control_result_slice_{}",&fingerprint[..20]);while self.functions.contains_key(&special){special.push('_');}
   let mut declaration=original.clone();declaration["parameters"]=json!(kept.iter().map(|(i,_)|&params[*i]).collect::<Vec<_>>());declaration["body"]=body;
   self.functions.insert(special.clone(),declaration);self.specialized.insert(key,(special.clone(),kept.clone()));(special,kept)
  };
  let args=expr["args"].as_array().ok_or("E_TYPE: original callable arguments")?;let original_params=self.original["functions"][name]["parameters"].as_array().ok_or("E_TYPE: original callable parameters")?;
  if args.len()!=original_params.len(){return Err("E_INTEGRITY: original call arity changed".into());}
  let mut mapped=Vec::new();for(i,paths)in kept{mapped.push(if let Some(paths)=paths{self.projected_argument(&args[i],&paths)?}else{self.normalize(&args[i])?});}
  let mut result=expr.clone();result["name"]=json!(special);result["args"]=json!(mapped);Ok(result)
 }
 fn normalize_call(&mut self,expr:&Value)->R<Value>{let mut result=expr.clone();let mut args=Vec::new();for arg in expr["args"].as_array().ok_or("E_TYPE: original callable arguments")?{args.push(self.normalize(arg)?);}result["args"]=json!(args);Ok(result)}
 fn normalize(&mut self,expr:&Value)->R<Value>{
  self.charge()?;
  match expr["op"].as_str(){
   Some("const"|"var"|"input")=>Ok(expr.clone()),
   Some("get") if expr.get("default").is_none()=>{let path=parts(expr["path"].as_str().ok_or("E_TYPE: exact source property path")?).ok_or("E_TYPE: native property path")?;self.select(&expr["value"],&path)},
   Some("let")=>self.let_slice(expr,&[]),
   Some("call")=>self.call_slice(expr,&[]),
   _=>self.normalize_container(expr),
  }
 }
 fn normalize_container(&mut self,v:&Value)->R<Value>{
  // The actual source analysis treats constant bodies and match patterns
  // as data; never interpret their JSON as native operations.
  match v{Value::Array(a)=>{let mut result=Vec::new();for x in a{result.push(if x["op"].is_string(){self.normalize(x)?}else{self.normalize_container(x)?});}Ok(json!(result))},
   Value::Object(o)=>{let mut result=serde_json::Map::new();for(k,x)in o{self.charge()?;let next=if k=="pattern"||v["op"]=="const"{x.clone()}else if x["op"].is_string(){self.normalize(x)?}else{self.normalize_container(x)?};result.insert(k.clone(),next);}Ok(Value::Object(result))},
   _=>Ok(v.clone())}
 }
}
fn source_slice(program:&Value,path:&str,work:u64,c:&AtomicBool)->R<(Value,u64)>{
 engineering::validate_owned_execution(program)?;let path=parts(path).filter(|p|!p.is_empty()).ok_or("E_SCOPE: exact source result path required")?;
 let mut s=Slicer{original:program,functions:program["functions"].as_object().into_iter().flatten().map(|(k,v)|(k.clone(),v.clone())).collect(),active:BTreeSet::new(),specialized:BTreeMap::new(),work,cancel:c};
 let body=s.select(&program["body"],&path)?;let functions=reachable(&body,&s.functions)?;let sliced=engineering::program(body,&functions);engineering::validate_owned_execution(&sliced)?;Ok((sliced,work.saturating_sub(s.work)))
}
fn complete(shape:&Value)->bool{
 if shape["optional"]==true||shape["kind"]=="unobserved"{return false;}
 match shape["kind"].as_str(){Some("record")=>shape["fields"].as_object().is_some_and(|m|!m.is_empty()&&m.values().all(complete)),Some("array")=>complete(&shape["item"]),Some("union")=>shape["variants"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(complete)),Some("number"|"integer"|"boolean"|"string"|"null")=>true,_=>false}
}
/// Preserve every actual static external read. Reads into arrays or a
/// variant-specific record lift to the nearest total original parent,
/// never to a handful of historical elements or one observed branch.
fn required_paths(program:&Value,original:&Value)->R<Option<Vec<String>>>{
 let report=engineering::analyze_program(program,None)?;let Some(reads)=report["inputPaths"].as_array()else{return Ok(None);};let mut all=BTreeSet::<String>::new();
 for read in reads{let Some(mut path)=read.as_str().and_then(parts)else{return Ok(None);};if path.is_empty(){return Ok(None);}
  loop{if path.is_empty(){return Ok(None);}let candidate=native_skill::total_port_shape(original,&path);if candidate.as_ref().is_some_and(complete){all.insert(pointer(&path));break;}path.pop();}
 }
 let mut paths=Vec::<String>::new();for path in all{if !paths.iter().any(|p|contains(p,&path)){paths.push(path);}}
 if paths.is_empty(){return Ok(None);}Ok(Some(paths))
}
fn insert_shape(root:&mut Value,path:&[String],shape:Value)->Option<()>{
 let(key,tail)=path.split_first()?;let fields=root["fields"].as_object_mut()?;
 if tail.is_empty(){if fields.insert(key.clone(),shape).is_some(){return None;}return Some(());}
 let child=fields.entry(key.clone()).or_insert_with(||json!({"kind":"record","fields":{}}));insert_shape(child,tail,shape)
}
fn reduced_shape(original:&Value,paths:&[String])->Option<Value>{
 let mut reduced=json!({"kind":"record","fields":{}});for p in paths{let parts=parts(p)?;let shape=native_skill::total_port_shape(original,&parts)?;if !complete(&shape){return None;}insert_shape(&mut reduced,&parts,shape)?;}Some(reduced)
}
fn dependency_proof(stage:&Value,projection:&Value,program:&Value)->R<Option<Value>>{
 let original=&stage["inputShape"];let Some(paths)=required_paths(program,original)?else{return Ok(None);};let Some(reduced)=reduced_shape(original,&paths)else{return Ok(None);};
 if reduced==*original||!native_skill::compatible(original,&reduced){return Ok(None);}
 let body=json!({"schema":"asterion.control.source-result-dependency-closure/1","actualOriginalWrappedProgramDigest":stage["programDigest"],"actualOriginalResultProjectionDigest":projection["digest"],"actualOriginalWholeInputShape":original,"actualOriginalWholeInputShapeDigest":sha(&original.to_string()),"actualOriginalSourceExampleCount":stage["sourceExamples"].as_array().map_or(0,Vec::len),"actualSlicedProgramDigest":engineering::digest("control.engineering.source",program)?,"actualSlicedProgramContentSha256":sha(&program.to_string()),"actualCompleteRequiredOriginalInputPaths":paths,"actualReducedOriginalInputShape":reduced,"actualStaticSourceClosureContainsOnlyReachableFunctions":true,"actualStaticSelectedValueDependencyHypothesis":true,"actualUnconditionalWholeSourceEquivalenceEstablished":false,"actualOriginalFullOutputAvailabilityStillRequiredForDonorEvidence":true,"actualSlicedNativeBehaviorIndependentlyQualified":false,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
 Ok(Some(json!({"digest":sha(&body.to_string()),"body":body})))
}
pub(super) fn discover(stage:&Value,projection:&Value,work:u64,c:&AtomicBool)->R<(Option<Value>,u64)>{
 let Some(path)=projection["body"]["actualOriginalOutputRolePath"].as_str()else{return Ok((None,1));};
 let (program,used)=match source_slice(&stage["program"],path,work,c){Ok(result)=>result,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(_)=>return Ok((None,work.max(1)))};
 Ok((dependency_proof(stage,projection,&program)?,used.max(1)))
}
pub(super) fn validate_basis(proof:&Value,basis:&Value)->R<()>{
 let b=&proof["body"];let projection=&basis["actualOriginalQualifiedOutputRoleProjection"];let original=&b["actualOriginalWholeInputShape"];
 let paths=b["actualCompleteRequiredOriginalInputPaths"].as_array().ok_or("E_INTEGRITY: original sliced required input paths")?.iter().map(|p|p.as_str().map(str::to_owned).ok_or("E_INTEGRITY: exact sliced input path")).collect::<Result<Vec<_>,_>>()?;
 let unique=paths.iter().collect::<BTreeSet<_>>();let Some(reduced)=reduced_shape(original,&paths)else{return Err("E_INTEGRITY: source dependency path projection changed".into());};
 if proof["digest"]!=sha(&b.to_string())||b["schema"]!="asterion.control.source-result-dependency-closure/1"||paths.is_empty()||unique.len()!=paths.len()||paths.iter().enumerate().any(|(i,p)|paths.iter().skip(i+1).any(|q|contains(p,q)||contains(q,p)))||
    b["actualOriginalWrappedProgramDigest"]!=basis["stageProgramDigest"]||b["actualOriginalResultProjectionDigest"]!=projection["digest"]||b["actualOriginalWholeInputShapeDigest"]!=sha(&original.to_string())||b["actualReducedOriginalInputShape"]!=reduced||reduced==*original||!native_skill::compatible(original,&reduced)||
    b["actualOriginalSourceExampleCount"].as_u64().unwrap_or(0)<2||b["actualStaticSourceClosureContainsOnlyReachableFunctions"]!=true||b["actualStaticSelectedValueDependencyHypothesis"]!=true||b["actualUnconditionalWholeSourceEquivalenceEstablished"]!=false||b["actualOriginalFullOutputAvailabilityStillRequiredForDonorEvidence"]!=true||b["actualSlicedNativeBehaviorIndependentlyQualified"]!=false||
    b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||["actualSlicedProgramDigest","actualSlicedProgramContentSha256"].iter().any(|k|b[*k].as_str().is_none_or(|p|p.len()!=64||!p.bytes().all(|c|c.is_ascii_hexdigit()))){return Err("E_INTEGRITY: exact original source-result dependency closure changed".into());}
 Ok(())
}
pub(super) fn reopen(stage:&Value,basis:&Value,cache:&mut Value,work:u64,c:&AtomicBool)->R<Value>{
 let proof=&basis["actualOriginalSourceResultDependencyClosure"];validate_basis(proof,basis)?;let b=&proof["body"];stop(c)?;
 let projection=&basis["actualOriginalQualifiedOutputRoleProjection"];let path=projection["body"]["actualOriginalOutputRolePath"].as_str().ok_or("E_SCOPE: exact original result role path")?;
 if stage["programDigest"]!=b["actualOriginalWrappedProgramDigest"]||stage["inputShape"]!=b["actualOriginalWholeInputShape"]{return Err("E_INTEGRITY: live original source dependency input or program changed".into());}
 let key=proof["digest"].as_str().ok_or("E_INTEGRITY: original dependency code cache identity")?;
 if cache.is_null(){*cache=json!({});}
 let rows=cache.as_object_mut().ok_or("E_INTEGRITY: original dependency code cache transport")?;
 if let Some(retained)=rows.get(key){
  let body=&retained["body"];let p=&body["actualSourceDerivedSlicedProgram"];
  if retained["digest"]!=sha(&body.to_string())||body["actualDependencyClosureDigest"]!=proof["digest"]||body["actualOriginalWrappedProgramDigest"]!=stage["programDigest"]||body["actualOriginalProjectionDigest"]!=projection["digest"]||
     b["actualSlicedProgramContentSha256"]!=sha(&p.to_string())||b["actualSlicedProgramDigest"]!=engineering::digest("control.engineering.source",p)?{
   return Err("E_INTEGRITY: reusable exact original dependency source derivation changed".into());
  }
  return Ok(p.clone());
 }
 let(sliced,_)=source_slice(&stage["program"],path,work,c)?;
 if dependency_proof(stage,projection,&sliced)?.as_ref()!=Some(proof){return Err("E_INTEGRITY: live original program no longer yields frozen exact dependency closure".into());}
 // The ordinary Work cursor retains source code only, never old concrete
 // operands. Future grants reopen this exact derivation without repeating
 // the source analysis; the full and sliced native replay remains mandatory.
 let body=json!({"actualDependencyClosureDigest":proof["digest"],"actualOriginalWrappedProgramDigest":stage["programDigest"],"actualOriginalProjectionDigest":projection["digest"],"actualSourceDerivedSlicedProgram":sliced,"actualHistoricalValuesRetained":false,"externalEffectsAuthorized":false});
 rows.insert(key.to_owned(),json!({"digest":sha(&body.to_string()),"body":body}));Ok(sliced)
}
/// Reconstruct only fields actually read by the static slice. The
/// source's original full input and its exact observed reduced tuple are
/// still linked by their own original case identity for dual replay.
pub(super) fn reduce_input(original:&Value,proof:&Value)->Option<Value>{
 let b=&proof["body"];let mut result=json!({});
 fn insert(root:&mut Value,path:&[String],value:Value)->Option<()>{
  let(key,tail)=path.split_first()?;let fields=root.as_object_mut()?;
  if tail.is_empty(){if fields.insert(key.clone(),value).is_some(){return None;}return Some(());}let child=fields.entry(key.clone()).or_insert_with(||json!({}));insert(child,tail,value)
 }
 for path in b["actualCompleteRequiredOriginalInputPaths"].as_array()?{let path=path.as_str()?;let value=original.pointer(path)?.clone();insert(&mut result,&parts(path)?,value)?;}
 native_skill::validate_observed_value(&result,&b["actualReducedOriginalInputShape"],"exact static original dependency closure").ok()?;Some(result)
}
