//! Construct new repository feature implementations from original objective
//! observations and actually linked repository procedures. Existing source
//! operations remain static imports; missing computation is synthesized as
//! native IR. Reviewed previous Work receipts may contribute exact source
//! closures only after native re-link and actual prior observation replay.
use super::*;
#[path="plain_python_semantic_lowering.rs"] mod plain_python_semantic_lowering;
#[path="repository_interaction_invention.rs"] mod repository_interaction_invention;
#[path="repository_authored_feature_invention.rs"] mod repository_authored_feature_invention;
#[path="repository_contextual_interface_discovery.rs"] mod contextual_interface_discovery;
#[path="repository_record_projection_revision.rs"] mod record_projection_revision;
use super::super::repository_system_invention::{Example,examples};
#[derive(Clone)]struct Source{root:String,port:source_port_inventory::Port,prior_files:Vec<Value>,prior_evidence:Value}
#[derive(Clone)]struct Stub{path:String,module:String,name:String,start:usize,end:usize,indent:String,parameters:Vec<String>,signature:Value}
fn ident(s:&str)->bool{!s.is_empty()&&s.len()<=128&&s.bytes().next().is_some_and(|b|b.is_ascii_alphabetic()||b==b'_')&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')&&!matches!(s,"def"|"class"|"async"|"await"|"from"|"import"|"pass"|"if"|"else"|"lambda"|"return"|"try"|"except"|"raise"|"with"|"for"|"while"|"and"|"or"|"not"|"global"|"nonlocal"|"in"|"is"|"del"|"yield"|"assert"|"None"|"True"|"False")}
fn module_name(x:&str)->bool{x.split('.').all(ident)}
fn safe_path(s:&str)->bool{!s.is_empty()&&!s.starts_with('/')&&!s.contains('\\')&&s.split('/').all(|x|!x.is_empty()&&x!="."&&x!=".."&&x.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'_'|b'.'|b'-')))}
fn source_file<'a>(snapshot:&'a Value,path:&str)->Option<&'a Value>{snapshot["files"].as_array()?.iter().find(|f|f["path"]==path)}
fn module_of(snapshot:&Value,path:&str)->Option<String>{source_file(snapshot,path)?.get("module").and_then(Value::as_str).map(str::to_owned).or_else(||super::super::repository::implicit_python_module(path)).filter(|n|module_name(n))}
fn explicit_name(objective:&str)->Option<String>{
 let prose=objective.split('{').next().unwrap_or(objective);let lower=prose.to_ascii_lowercase();
 for marker in [" function "," method "," entry point "," feature named "," function named "]{if let Some(i)=lower.find(marker){let rest=&prose[i+marker.len()..];let word=rest.split(|c:char|!c.is_alphanumeric()&&c!='_').next().unwrap_or("");if ident(word)&&!matches!(word,"that"|"which"|"to"|"for"|"using"|"named"|"called"){return Some(word.into());}}}None
}
pub(super) fn requested(q:&Value,objective:&str)->bool{
 if q["snapshot"]["files"].as_array().is_none_or(|a|!a.iter().any(|f|f["path"].as_str().is_some_and(|p|p.ends_with(".py")))){return false;}
 let prose=objective.split('{').next().unwrap_or(objective).to_ascii_lowercase();let first=prose.split_whitespace().next().unwrap_or("");
 matches!(first,"add"|"implement"|"create"|"introduce"|"develop"|"extend"|"build"|"complete")&&(examples(objective).is_ok_and(|r|r.len()>=3)||repository_authored_feature_invention::available(q))
}
fn scope_score(name:&str,path:&str,objective:&str)->usize{let want=words(objective.split('{').next().unwrap_or(objective));words(name).intersection(&want).count()*100+words(path).intersection(&want).count()*10}
fn fit_shape(port:&source_port_inventory::Port,fit:&[Example])->usize{
 let Some(fields)=port.signature["inputProjection"]["shape"]["fields"].as_object()else{return 0;};
 fields.iter().filter(|(k,t)|fit.iter().all(|r|r.input.get(*k).is_some_and(|x|source_projection::matches_value_shape(t,x).unwrap_or(false)))).count()
}
fn prior_snapshot(source:&Value,pin:&str)->Result<Value,String>{
 let rows=source["reviewedWorkerPlan"]["body"]["candidateSourceFiles"].as_array().ok_or("E_SCOPE: exact prior executed source bytes required")?;
 let mut files=vec![];for row in rows{let path=nonempty(row,"path")?;let text=row["source"].as_str().ok_or("E_SCOPE: prior exact source text")?;if !safe_path(&path)||row["sha256"]!=hash(text){return Err("E_INTEGRITY: previous executed source path or bytes changed".into());}
  // Repository importer treats non-Python source as identity-only units;
  // no prior executable or arbitrary build artifact is imported.
  files.push(json!({"path":path,"source":text,"sha256":hash(text)}));}
 Ok(json!({"repositoryId":format!("reviewed-executed-source:{pin}"),"revision":pin,"files":files}))
}
fn package_initializers(snapshot:&Value,files:&mut Vec<Value>,paths:&mut BTreeSet<String>,memory:u64)->Result<(),String>{
 let originals=paths.iter().cloned().collect::<Vec<_>>();for path in originals{let mut p=path.as_str();while let Some((parent,_))=p.rsplit_once('/'){let name=format!("{parent}/__init__.py");if !paths.contains(&name){if let Some(row)=source_file(snapshot,&name){let text=row["source"].as_str().ok_or("E_SCOPE: exact prior package initializer")?;
   let ast=super::super::python_syntax::module(text,memory/8)?;
   if ast["body"].as_array().into_iter().flatten().any(|v|!(v["_type"]=="Pass"||v["_type"]=="Expr"&&v["value"]["_type"]=="Constant"&&v["value"]["value"].is_string())){return Err("E_SCOPE: prior package initializer has additional original runtime behavior; separate integration evidence required".into());}
   files.push(row.clone());paths.insert(name);
  }}p=parent;}}
 Ok(())
}
fn prior(q:&Value,objective:&str,snapshot:&Value,b:&mut Budget,c:&AtomicBool)->Result<(Vec<Source>,Vec<Value>,BTreeMap<String,String>),String>{
 let mut out=vec![];let mut evidence=vec![];let mut all_witnesses=BTreeMap::<String,String>::new();let mut pins=BTreeSet::new();let manifest=source_port_inventory::manifest(snapshot)?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 for row in q["reviewedExecutedSourceProcedures"].as_array().into_iter().flatten().take(4){
  let artifact=&row["procedure"];let original=super::super::compiler_repair_continuation::reopen_executed_procedure(artifact)?;let pin=nonempty(artifact,"digest")?;
  if !pins.insert(pin.clone())||original["originalObjectiveSha256"]==hash(objective){return Err("E_PROVENANCE: previous executed feature and new destination objective must be distinct".into());}
  for(k,v)in original["originalIndependentSourceWitnesses"].as_object().ok_or("E_SCOPE: prior exact receipt witnesses")?{let sha=v.as_str().ok_or("E_SCOPE: prior exact source hash")?;if all_witnesses.insert(k.clone(),sha.into()).is_some_and(|old|old!=sha){return Err("E_INTEGRITY: prior independently authored source changed".into());}}
  let module=nonempty(&original,"module")?;let symbol=nonempty(&original,"symbol")?;
  if scope_score(&symbol,&module,objective)==0{evidence.push(json!({"priorProcedureDigest":pin,"state":"original destination role not grounded"}));continue;}
  let src=prior_snapshot(&original,&pin)?;let stem=module.replace('.',"/");let paths=[format!("{stem}.py"),format!("{stem}/__init__.py")];let matches=paths.iter().filter(|p|source_file(&src,p).is_some()).collect::<Vec<_>>();let [path]=matches.as_slice()else{continue;};
  let declaration=source_port_inventory::Declaration{name:format!("prior-executed:{pin}"),language:"python".into(),entry:json!({"language":"python","path":path,"module":module,"symbol":symbol}),indexed:Value::Null};
  let port=match source_port_inventory::link(&src,&declaration,&q["grant"],b,c){Ok(p)=>p,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{evidence.push(json!({"priorProcedureDigest":pin,"state":"prior host source not natively linked in destination","reason":e}));continue;}};
  let expected=original["actualIndependentProcedureBehavior"].as_array().ok_or("E_SCOPE: prior exact original worker observations")?;let mut verified=vec![];
  for r in expected{let input=if original["argumentMode"]=="record"{let Some(fields)=port.signature["inputProjection"]["shape"]["fields"].as_object().filter(|a|a.len()==1)else{break;};json!({(fields.keys().next().unwrap()):r["actualInput"]})}else{r["actualInput"].clone()};
   if !source_projection::matches(&port.signature["inputProjection"],&input)?{break;}
   let got=match b.run(&port.program,&input,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>break};if got["output"]!=r["actualOutput"]{break;}verified.push(json!({"priorOriginalProbeId":r["originalProbeId"],"actualNativeReopenedResult":got["output"],"matchedExactPriorWorkerObservation":true,"actualNativeExecutionReceipt":got["receipt"]}));
  }
  if verified.len()!=expected.len()||verified.len()<2{evidence.push(json!({"priorProcedureDigest":pin,"state":"native reimport did not reproduce exact prior worker behavior"}));continue;}
  let mut files=vec![];let mut paths=BTreeSet::new();for row in port.actual_source_binding["actualSourceClosure"].as_array().into_iter().flatten(){let p=nonempty(row,"path")?;let actual=source_file(&src,&p).ok_or("E_INTEGRITY: retained previous source closure path disappeared")?;if actual["sha256"]!=row["sourceSha256"]{return Err("E_INTEGRITY: retained previous source closure hash differs".into());}paths.insert(p);files.push(actual.clone());}
  if files.is_empty(){continue;}if let Err(e)=package_initializers(&src,&mut files,&mut paths,memory){evidence.push(json!({"priorProcedureDigest":pin,"state":"prior actual package ownership unresolved","reason":e}));continue;}
  if files.iter().any(|f|manifest.get(f["path"].as_str().unwrap()).is_some_and(|h|Some(h.as_str())!=f["sha256"].as_str())){evidence.push(json!({"priorProcedureDigest":pin,"state":"actual prior closure collides with different destination original source"}));continue;}
  let binding=json!({"priorProcedureDigest":pin,"actualPriorWorkerObservationSha256":original["actualWorkerObservation"]["receiptSha256"],"actualPriorIndependentSourceWitnesses":original["originalIndependentSourceWitnesses"],"actualNativeReopenReplays":verified,"priorHostAuthenticationRevalidatedByNative":false,"newDestinationExecutionAuthorized":false});
  evidence.push(binding.clone());out.push(Source{root:format!("reviewed-executed-source:{pin}"),port,prior_files:files,prior_evidence:binding});
 }
 Ok((out,evidence,all_witnesses))
}
fn function_ast(snapshot:&Value,path:&str,symbol:&str,memory:u64)->Result<Value,String>{
 let row=source_file(snapshot,path).ok_or("E_SCOPE: exact feature source unit")?;let src=row["source"].as_str().ok_or("E_SCOPE: exact feature source text")?;
 let ast=super::super::python_syntax::module(src,memory/8)?;
 let entries=ast["body"].as_array().into_iter().flatten().filter(|v|v["_type"]=="FunctionDef"&&v["name"]==symbol).collect::<Vec<_>>();let [f]=entries.as_slice()else{return Err("E_SCOPE: unique original top-level callable required".into());};Ok((*f).clone())
}
fn actual_parameters(f:&Value)->Result<(Vec<String>,Vec<String>),String>{
 if f["decorator_list"].as_array().is_some_and(|a|!a.is_empty())||!f["args"]["vararg"].is_null()||!f["args"]["kwarg"].is_null(){return Err("E_SCOPE: exact ordinary original callable parameters required".into());}
 let mut positional=vec![];let mut named=vec![];
 for key in ["posonlyargs","args","kwonlyargs"]{for a in f["args"][key].as_array().ok_or("E_SCOPE: actual source argument inventory")?{let n=nonempty(a,"arg")?;if !ident(&n){return Err("E_TYPE: original callable parameter identity".into());}if key=="posonlyargs"{positional.push(n);}else{named.push(n);}}}Ok((positional,named))
}
fn target_stub(snapshot:&Value,objective:&str,fit:&[Example],memory:u64)->Result<Option<Stub>,String>{
 let name=explicit_name(objective);let mut matches=vec![];let mut rows=snapshot["files"].as_array().into_iter().flatten().filter(|f|f["path"].as_str().is_some_and(|p|p.ends_with(".py"))).collect::<Vec<_>>();
 rows.sort_by_key(|r|std::cmp::Reverse(scope_score("",r["path"].as_str().unwrap_or(""),objective)));
 for row in rows.into_iter().take(24){let path=nonempty(row,"path")?;let Some(module)=module_of(snapshot,&path)else{continue;};let text=row["source"].as_str().ok_or("E_SCOPE: original feature source bytes")?;
  let ast=match super::super::python_syntax::module(text,memory/8){Ok(v)=>v,Err(_)=>continue,};
  for f in ast["body"].as_array().into_iter().flatten().filter(|v|v["_type"]=="FunctionDef"){
   let symbol=nonempty(f,"name")?;let score=if name.as_ref()==Some(&symbol){10000}else{scope_score(&symbol,&path,objective)};if score==0||!ident(&symbol)||name.as_ref().is_some_and(|n|n!=&symbol){continue;}
   let Some(body)=f["body"].as_array()else{continue;};let body=if body.first().is_some_and(|v|v["_type"]=="Expr"&&v["value"]["_type"]=="Constant"&&v["value"]["value"].is_string()){&body[1..]}else{body.as_slice()};let [stub]=body else{continue;};
   let ex=&stub["exc"];if stub["_type"]!="Pass"&&!(stub["_type"]=="Raise"&&(ex["id"]=="NotImplementedError"||ex["func"]["id"]=="NotImplementedError")){continue;}
   let Some(signature)=source_projection::python_declared_signature(f)else{continue;};let Some(return_shape)=signature["returnProjection"]["shape"].as_object()else{continue;};let _=return_shape;
   if !fit.iter().all(|r|source_projection::matches(&signature["inputProjection"],&r.input).unwrap_or(false)&&source_projection::matches_value_shape(&signature["returnProjection"]["shape"],&r.output).unwrap_or(false)){continue;}
   let (p,n)=actual_parameters(f)?;if !p.is_empty(){continue;}let params=n;
   let lines=super::super::python_syntax::line_starts(text);let start=*lines.get(stub["lineno"].as_u64().unwrap_or(0).saturating_sub(1)as usize).ok_or("E_SCOPE: original stub start")?+stub["col_offset"].as_u64().unwrap_or(0)as usize;
   let end=*lines.get(stub["end_lineno"].as_u64().unwrap_or(0).saturating_sub(1)as usize).ok_or("E_SCOPE: original stub end")?+stub["end_col_offset"].as_u64().unwrap_or(0)as usize;
   if text.get(start..end).is_none(){continue;}let indent_start=text[..start].rfind('\n').map_or(0,|x|x+1);let indent=&text[indent_start..start];if indent.chars().any(|c|c!=' ')||text.get(start..end).is_none(){continue;}
   matches.push((score,Stub{path:path.clone(),module:module.clone(),name:symbol,start,end,indent:indent.into(),parameters:params,signature}));
  }
 }
 matches.sort_by_key(|r|(std::cmp::Reverse(r.0),r.1.path.clone(),r.1.name.clone()));if matches.get(1).is_some_and(|r|r.0==matches[0].0){return Err("E_SCOPE: original intended public feature placeholder ambiguous".into());}Ok(matches.into_iter().next().map(|r|r.1))
}
fn emitted_core(p:&Value,deps:&[Value],snapshot:&Value,memory:u64)->Result<String,String>{emitted_core_mode(p,deps,snapshot,memory,false)}
fn emitted_core_mode(p:&Value,deps:&[Value],snapshot:&Value,memory:u64,direct:bool)->Result<String,String>{
 let mut core=p.clone();let functions=core["functions"].as_object_mut().ok_or("E_INTEGRITY: invented feature function table")?;
 let mut ports=BTreeMap::new();let mut adapters=String::new();let mut imports=String::new();let mut entries=vec![];
 for (i,d) in deps.iter().enumerate(){let entry=nonempty(d,"linkedEntry")?;let f=functions.get(&entry).ok_or("E_INTEGRITY: actual selected dependency entry absent")?;
  let parameter=f["parameters"].as_array().filter(|a|a.len()==1).and_then(|a|a[0].as_str()).ok_or("E_TYPE: exact one-record source port ABI")?.to_owned();
  for name in d["exactLinkedFunctionNames"].as_array().ok_or("E_INTEGRITY: exact selected source closure inventory")?.iter().filter_map(Value::as_str){functions.remove(name).ok_or("E_INTEGRITY: selected source closure changed")?;}
  functions.insert(entry.clone(),json!({"parameters":[parameter],"body":{"op":"var","name":parameter}}));
  let original=&d["originalSourceBinding"]["actualOriginalDeclaration"];let path=nonempty(original,"path")?;let module=nonempty(original,"module")?;let symbol=nonempty(original,"symbol")?;
  if !module_name(&module)||!ident(&symbol)||module_of(snapshot,&path).as_deref()!=Some(module.as_str()){return Err("E_INTEGRITY: actual original source import identity changed".into());}
  let f=function_ast(snapshot,&path,&symbol,memory)?;let (positional,named)=actual_parameters(&f)?;let mut arguments=positional.iter().map(|n|format!("value[{}]",json!(n))).collect::<Vec<_>>();arguments.extend(named.iter().map(|n|format!("{n}=value[{}]",json!(n))));
  let id=format!("port_{i}");if direct{let alias=format!("native_original_source_{i}");imports.push_str(&format!("from {module} import {symbol} as {alias}\n"));ports.insert(entry,format!("_{id}"));adapters.push_str(&format!("def _{id}(value):\n    return {alias}({})\n",arguments.join(", ")));}else{ports.insert(entry,id.clone());adapters.push_str(&format!("def _{id}(value):\n    from {module} import {symbol} as original_source\n    return original_source({})\n",arguments.join(", ")));entries.push(format!("{id:?}: _{id}"));}
 }
 if direct{return plain_python_semantic_lowering::lower(&core,&ports,&imports,&adapters);}
 let (nodes,_)=analysis::inspect_nodes(&core,None)?;for n in nodes.iter().filter(|n|n.operation=="input"){let x=core.pointer_mut(&n.path).ok_or("E_INTEGRITY: feature input projection path")?;let p=x["path"].as_str().unwrap_or("");*x=json!({"op":"input","path":format!("/argument{p}")});}
 analysis::pure_closed(&core)?;let (expr,prelude)=super::super::python_backend::compile_with_ports("",&json!({"parameters":["argument"]}),&core,&ports)?;
 Ok(format!("{adapters}\n_ports = {{{}}}\ndef _asterion_local_port(name, value):\n    return _ports[name](value)\n\n{prelude}\ndef run(argument):\n    return {expr}\n",entries.join(", ")))
}
fn reimport_feature(snapshot:&Value,module:&str,symbol:&str,record:bool,fit:&[Example],memory:u64,b:&mut Budget,c:&AtomicBool)->Result<(Value,Value),String>{
 let path=snapshot["files"].as_array().into_iter().flatten().filter_map(|r|r["path"].as_str()).find(|p|module_of(snapshot,p).as_deref()==Some(module)).ok_or("E_SCOPE: actual feature public module source not found")?;
 let linked=super::super::repository::import(&json!({"snapshot":snapshot,"entry":{"language":"python","path":path,"module":module,"symbol":symbol},"grant":{"memoryBytes":memory}}),c)?;
 if linked["state"]!="linked"{return Err("E_SCOPE: actual generated Python source closure not linked".into());}let p=&linked["program"];analysis::pure_closed(p)?;let mut rows=vec![];let mut all=true;for row in fit.iter().take(16){let input=if record{json!({"argument":row.input})}else{row.input.clone()};let actual=b.run(p,&input,c)?;let matched=actual["output"]==row.output;all&=matched;rows.push(json!({"originalInput":row.input,"actualSourceInput":input,"actualSourceOutput":actual["output"],"matched":matched,"actualSourceNativeReceipt":actual["receipt"]}));}
 let evidence=json!({"actualOriginalSourceEntry":linked["entry"],"actualSourceClosure":linked["sourceClosure"],"actualFrozenReopenedProgramDigest":digest("control.target-source-program",p)?,"actualSourceDevelopmentReplays":rows,"actualAllDevelopmentMatched":all&&rows.len()>=2,"actualHostExecutionEstablished":false});Ok((p.clone(),evidence))
}
fn observe_feature_source(p:&Value,record:bool,input:&Value,expected:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{if p.is_null(){return Ok(None);}let input=if record{json!({"argument":input})}else{input.clone()};match b.run(p,&input,c){Ok(r)=>Ok(Some(json!({"actualReopenedSourceInput":input,"actualReopenedSourceOutput":r["output"],"actualSourceNativeReceipt":r["receipt"],"matched":r["output"]==*expected}))),Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>Err(e),Err(e)=>Ok(Some(json!({"actualSourceNativeRejection":e,"matched":false})))}
}
fn discover_callers(snapshot:&Value,feature:&str,target:Option<&Stub>,memory:u64)->Vec<Value>{
 let mut out=vec![];for row in snapshot["files"].as_array().into_iter().flatten().filter(|r|r["path"].as_str().is_some_and(|p|p.ends_with(".py"))).take(32){let path=row["path"].as_str().unwrap();let src=row["source"].as_str().unwrap_or("");if !src.contains(feature){continue;}
  let Ok(ast)=super::super::python_syntax::module(src,memory/8)else{continue;};
  fn walk(v:&Value,feature:&str,out:&mut Vec<Value>,depth:usize){if depth>64||out.len()>=48{return;}if v["_type"]=="Call"&&(v["func"]["id"]==feature||v["func"]["attr"]==feature){out.push(json!({"actualCallSourceLine":v["lineno"],"actualCallColumn":v["col_offset"],"actualOriginalCallExpression":v["func"],"actualArgumentCount":v["args"].as_array().map(Vec::len),"runtimeBindingEstablished":false}));}match v{Value::Object(o)=>for x in o.values(){walk(x,feature,out,depth+1)},Value::Array(a)=>for x in a{walk(x,feature,out,depth+1)},_=>{}}}
  let mut found=vec![];walk(&ast,feature,&mut found,0);if !found.is_empty(){out.push(json!({"actualOriginalCallerPath":path,"actualSourceSha256":hash(src),"possibleFeatureCallSites":found,"targetDeclarationPreserved":target.is_some(),"actualHostCallerExecutionEstablished":false}));}
 }out
}
pub(super) fn run(q:&Value,objective:&str,obligations:&Value,root:&str,catalog:&[Owned],b:&mut Budget,cancel:&AtomicBool)->Result<Option<Value>,String>{
 // A productive source record projection needs no externally authored example set.
 if let Some(candidate)=record_projection_revision::run(q,objective,obligations,root,b,cancel)?{return Ok(Some(candidate));}
 if !requested(q,objective){return Ok(None);}if examples(objective)?.len()<3{return repository_authored_feature_invention::run(q,objective,obligations,root,catalog,b,cancel);}let interaction_unresolved=match repository_interaction_invention::run(q,objective,root,catalog,b,cancel)?{Some(candidate) if candidate["candidateSnapshot"].is_object()||candidate["state"]=="native-frozen-repository-feature-failed-original-independent-assessment"=>return Ok(Some(candidate)),other=>other};let fit=examples(objective)?;let snapshot=&q["snapshot"];let original_manifest=source_port_inventory::manifest(snapshot)?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 let mut result=json!({"schema":"asterion.control.original-repository-synthesized-feature/1","originalObjective":objective,"originalObligationContract":obligations,"sourceRoot":root,"state":"native-original-repository-feature-invention-unresolved","actualWholeOriginalObjectiveFulfillmentEstablished":false,"actualHostCompilationEstablished":false,"actualOriginalRepositoryWritten":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 result["actualInteractingComponentDiscoveryUnresolved"]=json!(interaction_unresolved);
 let stub=match target_stub(snapshot,objective,&fit,memory){Ok(v)=>v,Err(e)=>{result["actualTargetSourceArchitectureUnresolved"]=json!(e);return Ok(Some(result));}};
 let mut current=catalog.iter().filter(|o|o.root==root&&o.port.declaration.language=="python").map(|o|(scope_score(o.port.declaration.entry["symbol"].as_str().unwrap_or(""),o.port.declaration.entry["path"].as_str().unwrap_or(""),objective)+fit_shape(&o.port,&fit),o)).filter(|(score,_)|*score>0).collect::<Vec<_>>();current.sort_by_key(|(score,o)|(std::cmp::Reverse(*score),o.port.declaration.name.clone()));current.truncate(6);
 let mut sources=current.iter().map(|(_,o)|Source{root:root.into(),port:o.port.clone(),prior_files:vec![],prior_evidence:Value::Null}).collect::<Vec<_>>();
 let (reviewed,prior_evidence,witnesses)=prior(q,objective,snapshot,b,cancel)?;sources.extend(reviewed);sources.truncate(8);result["actualReopenedPriorWorkSourceEvidence"]=json!(prior_evidence);
 let mut joined=snapshot.clone();let role_ports=sources.iter().map(|s|(s.root.clone(),s.port.clone())).collect::<Vec<_>>();
 let hypothesis=super::super::repository_system_invention::invent_repository_feature(q,&fit,&role_ports,b,cancel)?;
 result["nativeFeatureHypothesis"]=hypothesis.clone();if hypothesis["state"]!="native-original-repository-feature-mechanism-frozen"{return Ok(Some(result));}
 let program=&hypothesis["program"];let deps=hypothesis["selectedStaticSourceDependencies"].as_array().ok_or("E_INTEGRITY: actual feature dependencies")?;
 let mut additions=BTreeMap::<String,Value>::new();for d in deps{let src=sources.iter().find(|s|s.root==d["sourceRoot"]&&s.port.declaration.name==d["sourcePort"]).ok_or("E_INTEGRITY: selected original feature source role disappeared")?;
  for row in &src.prior_files{let path=nonempty(row,"path")?;if let Some(old)=source_file(&joined,&path){if hash(old["source"].as_str().unwrap_or(""))!=row["sha256"]{return Err("E_INTEGRITY: reviewed prior source conflicts with current original source".into());}continue;}if additions.insert(path.clone(),row.clone()).is_some_and(|r|r["sha256"]!=row["sha256"]){return Err("E_INTEGRITY: selected prior source closures conflict".into());}}
 }
 for row in additions.values(){joined["files"].as_array_mut().ok_or("E_SCOPE: actual original source inventory")?.push(row.clone());}
 let (dir,package)=if let Some(s)=&stub{(s.path.rsplit_once('/').map(|x|x.0).unwrap_or("").to_owned(),s.module.rsplit_once('.').map(|x|x.0).unwrap_or("").to_owned())}else{
  let mut ranked=BTreeMap::<(String,String),usize>::new();for (score,o) in &current{let p=o.port.declaration.entry["path"].as_str().unwrap_or("");let Some(module)=module_of(snapshot,p)else{continue;};let dir=p.rsplit_once('/').map(|x|x.0).unwrap_or("").to_owned();let package=module.rsplit_once('.').map(|x|x.0).unwrap_or("").to_owned();*ranked.entry((dir,package)).or_default()+=*score;}
  let mut owners=ranked.into_iter().collect::<Vec<_>>();owners.sort_by_key(|(d,n)|(std::cmp::Reverse(*n),d.clone()));if owners.is_empty()||owners.get(1).is_some_and(|r|r.1==owners[0].1){result["actualFeatureSourceOwnerUnresolved"]=json!({"competingOriginalSourcePackageOwners":owners});return Ok(Some(result));}owners.remove(0).0
 };
 let pin=nonempty(&hypothesis,"frozenNativeProgramDigest")?;let leaf=format!("control_feature_{}",&pin[..16]);let new_path=if dir.is_empty(){format!("{leaf}.py")}else{format!("{dir}/{leaf}.py")};let module=if package.is_empty(){leaf.clone()}else{format!("{package}.{leaf}")};
 if !module_name(&module)||source_file(&joined,&new_path).is_some(){result["actualFeatureSourceOwnerUnresolved"]=json!("generated module identity collides or does not preserve exact Python source path");return Ok(Some(result));}
 let direct=match emitted_core_mode(program,deps,&joined,memory,true){Ok(text)=>{let mut isolated=joined.clone();isolated["files"].as_array_mut().ok_or("E_SCOPE: actual source feature inventory")?.push(json!({"path":new_path,"module":module,"source":text,"sha256":hash(&text)}));isolated["revision"]=json!(format!("isolated-direct-native-feature:{}",hash(&text)));match reimport_feature(&isolated,&module,"run",true,&fit,memory,b,cancel){Ok((_,report))if report["actualAllDevelopmentMatched"]==true=>{result["actualDirectNativeSourceLoweringDevelopment"]=report;Some(text)},Ok((_,report))=>{result["actualDirectNativeSourceLoweringUnresolved"]=report;None},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{result["actualDirectNativeSourceLoweringUnresolved"]=json!(e);None}}},Err(e)=>{result["actualDirectNativeSourceLoweringUnresolved"]=json!(e);None}};
 let mut source=if let Some(source)=direct{source}else{match emitted_core(program,deps,&joined,memory){Ok(v)=>v,Err(e)=>{result["actualFeatureSourceLoweringBlocker"]=json!(e);return Ok(Some(result));}}};
 let explicit=explicit_name(objective);
 let public_name=if let Some(s)=&stub{s.name.clone()}else{explicit.clone().filter(|x|x!="run").unwrap_or("run".into())};
 let mut argument_mode="record";if stub.is_none()&&public_name!="run"{let fields=hypothesis["derivedPublicInputInterface"]["fields"].as_object().ok_or("E_SCOPE: public feature argument record")?;if fields.keys().all(|k|ident(k)){
  let args=fields.keys().cloned().collect::<Vec<_>>().join(", ");let rows=fields.keys().map(|k|format!("{}: {k}",json!(k))).collect::<Vec<_>>().join(", ");source.push_str(&format!("\ndef {public_name}({args}):\n    return run({{{rows}}})\n"));argument_mode="named-fields";
 }else{source.push_str(&format!("\ndef {public_name}(argument):\n    return run(argument)\n"));}}
 super::super::python_syntax::module(&source,memory/8)?;
 let mut edits=additions.into_values().map(|row|json!({"path":row["path"],"beforeSource":null,"beforeSha256":null,"afterSource":row["source"],"afterSha256":row["sha256"],"actualReopenedPriorWorkerSource":true})).collect::<Vec<_>>();
 edits.push(json!({"path":new_path,"beforeSource":null,"beforeSha256":null,"afterSource":source,"afterSha256":hash(&source),"newSynthesizedFeatureSource":true}));joined["files"].as_array_mut().unwrap().push(json!({"path":new_path,"module":module,"source":source,"sha256":hash(&source)}));
 let (public_module,public_symbol)=if let Some(stub)=&stub{
  let before=source_file(snapshot,&stub.path).and_then(|r|r["source"].as_str()).ok_or("E_SCOPE: feature target preimage")?;let mut after=before.to_owned();let alias=format!("control_feature_call_{}",&pin[..12]);if before.contains(&alias){return Err("E_SCOPE: original feature adapter name collides".into());}
  let args=stub.parameters.iter().map(|n|format!("{}: {n}",json!(n))).collect::<Vec<_>>().join(", ");let replacement=format!("from {module} import run as {alias}\n{}return {alias}({{{args}}})",stub.indent);after.replace_range(stub.start..stub.end,&replacement);
  let ast=super::super::python_syntax::module(&after,memory/8)?;let found=ast["body"].as_array().into_iter().flatten().find(|f|f["_type"]=="FunctionDef"&&f["name"]==stub.name).and_then(source_projection::python_declared_signature).ok_or("E_INTEGRITY: original public feature declaration disappeared")?;
  if found["inputProjection"]!=stub.signature["inputProjection"]||found["returnProjection"]!=stub.signature["returnProjection"]{return Err("E_INTEGRITY: original feature public declaration changed".into());}
  let row=joined["files"].as_array_mut().unwrap().iter_mut().find(|r|r["path"]==stub.path).ok_or("E_INTEGRITY: original feature source owner disappeared")?;row["source"]=json!(after);row["sha256"]=json!(hash(&after));
  edits.push(json!({"path":stub.path,"beforeSource":before,"beforeSha256":hash(before),"afterSource":after,"afterSha256":hash(&after),"actualOriginalPlaceholderSpan":[stub.start,stub.end],"actualOriginalPublicDeclarationPreserved":true}));argument_mode="named-fields";(stub.module.clone(),stub.name.clone())
 }else{(module.clone(),public_name.clone())};
 let candidate_manifest=source_port_inventory::manifest(&joined)?;joined["revision"]=json!(format!("isolated-invented-feature:{}",digest("control.repository-invented-feature-source", &json!(edits))?));
 let frozen=digest("control.repository-invented-feature.transaction",&json!({"originalManifest":original_manifest,"candidateManifest":candidate_manifest,"nativeProgramDigest":pin,"edits":edits,"publicModule":public_module,"publicSymbol":public_symbol}))?;
 let callers=discover_callers(snapshot,&public_symbol,stub.as_ref(),memory);
 result["state"]=json!("native-original-repository-synthesized-feature-source-proposed");result["nativeFeatureProgram"]=program.clone();result["frozenCandidateDigest"]=json!(frozen);result["candidateSnapshot"]=joined;result["actualSourceTransaction"]=json!({"originalSourceManifest":original_manifest,"candidateSourceManifest":candidate_manifest,"sourceEdits":edits,"originalRepositoryWritten":false});
 result["actualPublicFeatureInterface"]=json!({"module":public_module,"symbol":public_symbol,"argumentMode":argument_mode,"inputProjection":hypothesis["derivedPublicInputInterface"],"outputProjection":hypothesis["derivedPublicOutputInterface"],"explicitOwnerNamedFeature":explicit.is_some(),"actualOriginalPlaceholderAttached":stub.is_some()});
 result["actualOriginalCallerImpactHypotheses"]=json!(callers);result["actualSourceDependenciesLinkedByStaticImports"]=json!(deps);result["targetLanguage"]=json!("python");result["actualCandidateSourceSyntaxParsed"]=json!(true);result["actualCandidateSourceReimportEstablished"]=json!(false);let reopened=match reimport_feature(&result["candidateSnapshot"],&public_module,&public_symbol,argument_mode=="record",&fit,memory,b,cancel){Ok((p,report))=>{let matched=report["actualAllDevelopmentMatched"]==true;result["actualFrozenCandidateSourceLanguageDevelopment"]=report;if !matched{result["candidateSnapshot"]=Value::Null;result["actualSourceTransaction"]=Value::Null;result["state"]=json!("native-frozen-repository-feature-source-language-contradicted");return Ok(Some(result));}result["actualCandidateSourceReimportEstablished"]=json!(true);p},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{result["actualCandidateSourceReimportUnresolved"]=json!(e);Value::Null}};
 // Independent labels are opened only after the actual source transaction
 // and native program are frozen; actual worker execution remains separate.
 if let Some(doc)=q.get("independentEvaluationDocument").filter(|d|!d.is_null()){
  let (r,text,sha)=super::super::source_effect_architecture::exact_document(doc)?;if r==root||witnesses.contains_key(&r)||witnesses.values().any(|x|x==&sha)||sha==hash(objective){return Err("E_PROVENANCE: fresh original feature assessment overlaps source or prior receipt".into());}
  let mut held=vec![];let mut all=true;
  if let Ok(data)=serde_json::from_str::<Value>(&text){if !matches!(data["schema"].as_str(),Some("asterion.control.independent-source-project-acceptance/1"|"asterion.control.independent-repository-feature-workflows/1"))||data["originalObjective"]!=objective{return Err("E_EVIDENCE: independent original feature objective changed".into());}
   for row in data["cases"].as_array().into_iter().flatten(){if row["module"]!=public_module||row["symbol"]!=public_symbol||row["returnMode"]=="complete-return-with-independent-projection"{continue;}if fit.iter().any(|e|e.input==row["input"]){return Err("E_PROVENANCE: independent feature input repeats fit".into());}
    let actual=b.run(program,&row["input"],cancel)?;let source_actual=observe_feature_source(&reopened,argument_mode=="record",&row["input"],&row["expected"],b,cancel)?;let matched=actual["output"]==row["expected"]&&source_actual.as_ref().is_none_or(|r|r["matched"]==true);all&=matched;held.push(json!({"actualFrozenSourceLanguageIndependentReplay":source_actual,"input":row["input"],"actual":actual["output"],"expected":row["expected"],"matched":matched,"receipt":actual["receipt"]}));}
  }else{for row in examples(&text)?{if fit.iter().any(|e|e.input==row.input){return Err("E_PROVENANCE: independent original feature input repeats fit".into());}let actual=b.run(program,&row.input,cancel)?;let source_actual=observe_feature_source(&reopened,argument_mode=="record",&row.input,&row.output,b,cancel)?;let matched=actual["output"]==row.output&&source_actual.as_ref().is_none_or(|r|r["matched"]==true);all&=matched;held.push(json!({"actualFrozenSourceLanguageIndependentReplay":source_actual,"input":row.input,"actual":actual["output"],"expected":row.output,"matched":matched,"receipt":actual["receipt"]}));}}
  result["independentFrozenNativeFeatureReplay"]=json!({"sourceRoot":r,"sourceSha256":sha,"actualObservations":held,"allMatched":all,"actualCandidateHostSourceExecuted":false});result["actualIndependentNativeFeatureBehaviorEstablished"]=json!(all&&held.len()>=2);result["actualIndependentReopenedFeatureSourceBehaviorEstablished"]=json!(all&&held.len()>=2&&!reopened.is_null());
  if !all{result["candidateSnapshot"]=Value::Null;result["actualSourceTransaction"]=Value::Null;result["state"]=json!("native-frozen-repository-feature-failed-original-independent-assessment");}
 }
 result["unresolvedOriginalIntegrationRequirements"]=json!({"actualOriginalPublicCallerHostExecutionRequired":true,"actualRepositoryBuildRequired":true,"actualIndependentDestinationWorkerReceiptRequired":true,"noExistingEntryOrCallerWasAttached":stub.is_none(),"actualOtherOriginalBehaviorPreservationNotEstablished":true});result["receipt"]=b.receipt();Ok(Some(result))
}
