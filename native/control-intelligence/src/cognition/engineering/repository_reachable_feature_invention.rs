//! Reify an independently derived implicit-state search mechanism as an
//! actual source-linked feature of the original repository. The native
//! algorithm is lowered with real source port calls, not copied donor
//! implementations. Only candidate source snapshots are returned; no
//! original repository writes, import-time execution or external effects.
use super::*;
fn identifier(s:&str)->bool{s.as_bytes().first().is_some_and(|c|c.is_ascii_alphabetic()||*c==b'_')&&s.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_')}
fn module(s:&str)->bool{!s.is_empty()&&s.split('.').all(identifier)}
fn canonical_path(s:&str)->bool{!s.is_empty()&&!s.starts_with('/')&&!s.contains('\\')&&s.split('/').all(|x|!x.is_empty()&&x!="."&&x!="..")}
fn parent(path:&str)->&str{path.rsplit_once('/').map_or("",|x|x.0)}
fn join(parent:&str,part:&str)->String{if parent.is_empty(){part.into()}else{format!("{parent}/{part}")}}
fn local_path(dir:&str,target:&str)->R<String>{
 if !canonical_path(target){return Err("E_INTEGRITY: original target module path invalid".into());}
 let a=dir.split('/').filter(|x|!x.is_empty()).collect::<Vec<_>>();let mut b=target.split('/').collect::<Vec<_>>();
 let file=b.pop().ok_or("Original module filename missing")?;let file=if let Some(s)=file.strip_suffix(".ts"){format!("{s}.js")}else if let Some(s)=file.strip_suffix(".mts"){format!("{s}.mjs")}else{return Err("Original TypeScript module extension unsupported".into());};
 let common=a.iter().zip(&b).take_while(|(x,z)|x==z).count();let mut items=vec!["..".to_owned();a.len()-common];items.extend(b[common..].iter().map(|x|x.to_string()));items.push(file);let route=items.join("/");
 Ok(if route.starts_with("../"){route}else{format!("./{route}")})
}
pub(super) fn requested(q:&Value,objective:&str)->bool{
 q["snapshot"]["files"].as_array().is_some_and(|f|!f.is_empty())&&(q["featureTarget"].is_object()||words(objective).iter().any(|w|matches!(w.as_str(),"add"|"implement"|"extend"|"feature"|"repository")))
}
fn source<'a>(snapshot:&'a Value,path:&str)->Option<&'a Value>{snapshot["files"].as_array()?.iter().find(|r|r["path"]==path)}
fn named_feature(objective:&str,s:&Spec,q:&Value)->R<String>{
 let supplied=q["featureTarget"]["symbol"].as_str().map(str::to_owned).or_else(||{let lower=objective.to_ascii_lowercase();for prefix in ["function named ","feature named ","procedure named ","method named "]{if let Some(i)=lower.find(prefix){let raw=&objective[i+prefix.len()..];let name=raw.split(|c:char|!c.is_alphanumeric()&&c!='_').next()?;if !name.is_empty(){return Some(name.to_owned());}}}None});
 let n=supplied.unwrap_or_else(||match s.policy{Policy::Reachable=>"find_reachable_states".into(),Policy::Shortest=>"find_shortest_path".into(),Policy::MinimumCost=>"find_minimum_cost_path".into()});
 if !identifier(&n){return Err("Original feature public function identity is not a valid native source identifier".into());}Ok(n)
}
fn target_path(q:&Value,objective:&str,language:&str)->Option<String>{
 q["featureTarget"]["path"].as_str().map(str::to_owned).or_else(||{
  let hits=q["snapshot"]["files"].as_array()?.iter().filter_map(|row|row["path"].as_str()).filter(|p|if language=="python"{p.ends_with(".py")}else{p.ends_with(".ts")||p.ends_with(".mts")}).filter(|p|[format!("in {p}"),format!("to {p}"),format!("inside {p}"),format!("at {p}")].iter().any(|r|objective.contains(r))).map(str::to_owned).collect::<Vec<_>>();
  let [path]=hits.as_slice()else{return None;};Some(path.clone())
 })
}
#[derive(Clone)]struct Port{index:usize,linked_name:String,owner_module:String,path:String,symbol:String,public_alias:String,parameters:Vec<String>,keywords:Vec<String>,input:Value,output:Value,source_sha:String}
fn port_roles(s:&Spec,catalog:&[Owned],root:&str,language:&str,pin:&str,snapshot:&Value)->R<Vec<Port>>{
 let mut result=vec![];let mut seen=BTreeSet::new();
 for role in std::iter::once(&s.successor).chain(s.goal.iter()).chain(s.guard.iter()){
  if !seen.insert(role.index){continue;}
  let original=&catalog[role.index];if original.root!=root||original.port.declaration.language!=language{return Err("Original search role comes from a different source root or target language; exact repository import not established".into());}
  let entry=&original.port.declaration.entry;let path=nonempty(entry,"path")?;let symbol=nonempty(entry,"symbol")?;
  if !canonical_path(&path)||!identifier(&symbol){return Err("Original source callable import identity is not a canonical ordinary module".into());}
  let row=source(snapshot,&path).ok_or("Actual original source role is absent from target repository")?;
  let text=row["source"].as_str().ok_or("Actual original source role bytes missing")?;let before_sha=hash(text);
  let binding=&original.port.actual_source_binding["originalEntryBinding"];
  if binding["sourceSha256"]!=before_sha{return Err("E_INTEGRITY: acquired graph source binding no longer matches original repository bytes".into());}
  let (parameters,keywords,owner_module)=if language=="python"{
   let owner=entry["module"].as_str().filter(|n|module(n)).ok_or("Exact original Python module identity unresolved")?.to_owned();
   let signature=&binding["signature"];if signature["vararg"].is_string()||signature["kwarg"].is_string(){return Err("Actual variadic source port requires an explicit original argument expansion ABI".into());}
   let pos=signature["positional"].as_array().ok_or("Actual original Python positional formal declarations missing")?.iter().map(|x|x.as_str().map(str::to_owned).ok_or("Actual Python formal name".into())).collect::<R<Vec<_>>>()?;
   let kws=signature["keywordOnly"].as_array().into_iter().flatten().map(|x|x.as_str().map(str::to_owned).ok_or("Actual Python keyword-only formal name".into())).collect::<R<Vec<_>>>()?;
   (pos,kws,owner)
  }else{
   if original.port.declaration.indexed["declaredValueSignature"]["exported"]!=true{return Err("Actual TypeScript original source callable is not exported for named relative import".into());}
   let parameters=binding["originalDeclaredValueSignature"]["parameters"].as_array().ok_or("Actual original TypeScript positional formal declarations missing")?.iter().map(|x|x["name"].as_str().map(str::to_owned).ok_or("Actual TypeScript original formal name".into())).collect::<R<Vec<_>>>()?;
   (parameters,vec![],path.clone())
  };
  let input=original.port.signature["inputProjection"]["shape"].clone();let output=original.port.signature["returnProjection"]["shape"].clone();
  let names=parameters.iter().chain(&keywords).cloned().collect::<BTreeSet<_>>();
  if names.len()!=parameters.len()+keywords.len()||input["fields"].as_object().is_none_or(|f|f.len()!=names.len()||f.keys().any(|k|!names.contains(k)))||names.iter().any(|k|!identifier(k)){return Err("Actual source argument ordering disagrees with acquired named role shape".into());}
  let(_,linked_name)=mechanism_linker::link(&original.port.program,&format!("implicit-graph-search:{pin}:{}",role.index))?;
  result.push(Port{index:role.index,linked_name,owner_module,path,symbol,public_alias:format!("asterion_state_port_{}_{}",result.len(),&pin[..8]),parameters,keywords,input,output,source_sha:before_sha});
 }
 Ok(result)
}
fn prune_owned_port_bodies(p:&Value,ports:&[Port])->R<Value>{
 let mut wrapper=p.clone();
 let functions=wrapper["functions"].as_object_mut().ok_or("E_INTEGRITY: generated graph source functions absent")?;
 for port in ports{let f=functions.get_mut(&port.linked_name).ok_or("E_INTEGRITY: actual graph port root not present in derived native source")?;
  if f["parameters"].as_array().map(Vec::len)!=Some(1){return Err("E_INTEGRITY: actual linked graph source root must receive original named argument record".into());}
  // The target backend overrides this root with the actual original source
  // import. No duplicated source semantics is compiled or executed here.
  f["body"]=json!({"op":"const","value":null});
 }
 fn gather(v:&Value,out:&mut BTreeSet<String>){match v{Value::Object(o)=>{if v["op"]=="const"{return;}if v["op"]=="call"{if let Some(name)=v["name"].as_str(){out.insert(name.into());}}for x in o.values(){gather(x,out);}},Value::Array(a)=>for x in a{gather(x,out);},_=>{}}}
 let mut pending=BTreeSet::new();gather(&wrapper["body"],&mut pending);let mut reachable=BTreeSet::new();while let Some(n)=pending.pop_first(){if reachable.insert(n.clone()){gather(wrapper["functions"].get(&n).ok_or("E_INTEGRITY: original target graph port closure unresolved")?,&mut pending);}}
 wrapper["functions"].as_object_mut().unwrap().retain(|n,_|reachable.contains(n));analysis::pure_closed(&wrapper)?;Ok(wrapper)
}
fn python_module(p:&Value,ports:&[Port],feature:&str,original_source:&str)->R<String>{
 let mut wrapper=prune_owned_port_bodies(p,ports)?;
 let(nodes,_)=analysis::inspect_nodes(&wrapper,None)?;for row in nodes.iter().filter(|n|n.operation=="input"){let x=wrapper.pointer_mut(&row.path).ok_or("E_INTEGRITY: actual Python feature native input projection missing")?;let path=x["path"].as_str().unwrap_or("");x["path"]=json!(format!("/argument{path}"));}
 let mapping=ports.iter().map(|r|(r.linked_name.clone(),r.public_alias.clone())).collect::<BTreeMap<_,_>>();
 let(expression,prelude)=super::super::super::python_backend::compile_with_ports(original_source,&json!({"parameters":["argument"]}),&wrapper,&mapping)?;
 let mut imports=String::new();let mut dispatch=String::from("def _asterion_local_port(name, arguments):\n");
 for port in ports{
  let original_alias=format!("_original_{}",port.public_alias);imports.push_str(&format!("from {} import {} as {}\n",port.owner_module,port.symbol,original_alias));
  let mut args=port.parameters.iter().map(|n|format!("_asterion_original_graph_result(arguments[{}])",json!(n))).collect::<Vec<_>>();
  args.extend(port.keywords.iter().map(|n|format!("{n}=_asterion_original_graph_result(arguments[{}])",json!(n))));
  dispatch.push_str(&format!("    if name == {}:\n        return _asterion_original_graph_result({}({}))\n",json!(&port.public_alias),original_alias,args.join(", ")));
 }
 dispatch.push_str("    raise ValueError('Unknown original source graph port')\n");
 // Python original source projection treats tuples as JSON collections.
 // Preserve exact scalar/record/array results, not ambient object identity.
 let bridge="def _asterion_original_graph_result(value):\n    if isinstance(value, (tuple, list)):\n        return [_asterion_original_graph_result(item) for item in value]\n    if isinstance(value, dict):\n        return {key: _asterion_original_graph_result(item) for key, item in value.items()}\n    return value\n";
 let alias=if feature=="solve"{String::new()}else{format!("\ndef solve(argument):\n    return {feature}(argument)\n")};
 Ok(format!("{imports}\n{bridge}\n{dispatch}\n{prelude}\ndef {feature}(argument):\n    return {expression}\n{alias}"))
}
fn ts_adapter(port:&Port,main:&str,dir:&str)->R<String>{
 let route=local_path(dir,&port.path)?;let mut args=vec![];for(i,name)in port.parameters.iter().enumerate(){let shape=&port.input["fields"][name];args.push(format!("decode({}, row[{}]) as Parameters<typeof original>[{i}]",shape,json!(name)));}
 // Shapes are actual TypeScript original source structural projections.
 // Preserve source number representation via finite binary64 conversion,
 // and leave signed integer graph bookkeeping in native BigInt space.
 let bridge=r#"
type Shape={kind:string;fields?:Record<string,Shape>;items?:Shape;additional?:boolean;[key:string]:unknown};
function jsonValue(x:unknown):V{if(x===null||typeof x==="string"||typeof x==="boolean"||typeof x==="bigint")return x as V;if(typeof x==="number"&&Number.isFinite(x))return x;if(Array.isArray(x))return x.map(jsonValue);if(typeof x==="object"){const result:Record<string,V>=Object.create(null);for(const [k,v] of Object.entries(x as Record<string,unknown>))result[k]=jsonValue(v);return result;}throw new TypeError("Original source JSON representation");}
function decode(s:Shape,x:V):unknown{
 if(s.kind==="number"){if(typeof x!=="number"&&typeof x!=="bigint")throw new TypeError("Original source numeric role");const v=Number(x);if(!Number.isFinite(v))throw new TypeError("Nonfinite original source number");return v;}
 if(s.kind==="integer"||s.kind==="unsignedInteger"){if(typeof x!=="bigint")throw new TypeError("Original source integer role");return x;}
 if(s.kind==="boolean"){if(typeof x!=="boolean")throw new TypeError("Original source Boolean role");return x;}
 if(s.kind==="string"){if(typeof x!=="string")throw new TypeError("Original source text role");return x;}
 if(s.kind==="null"){if(x!==null)throw new TypeError("Original source null role");return null;}
 if(s.kind==="array"){if(!Array.isArray(x)||!s.items)throw new TypeError("Original source array role");return x.map(v=>decode(s.items!,v));}
 if(s.kind==="record"){if(x===null||typeof x!=="object"||Array.isArray(x)||!s.fields)throw new TypeError("Original source named record role");const result:Record<string,unknown>=Object.create(null);for(const [k,t] of Object.entries(s.fields)){if(!Object.hasOwn(x,k))throw new TypeError("Missing original source role "+k);result[k]=decode(t,x[k]);}if(s.additional){for(const [k,v] of Object.entries(x)){if(!Object.hasOwn(result,k))result[k]=jsonValue(v);}}else if(Object.keys(x).some(k=>!Object.hasOwn(result,k)))throw new TypeError("Unexpected original source role");return result;}
 throw new TypeError("Unsupported original source representation");
}
function encode(s:Shape,x:unknown):V{
 if(s.kind==="number"){if(typeof x!=="number"||!Number.isFinite(x))throw new TypeError("Original source number output");return x;}
 if(s.kind==="integer"||s.kind==="unsignedInteger"){if(typeof x!=="bigint")throw new TypeError("Original source integer output");return x;}
 if(s.kind==="boolean"){if(typeof x!=="boolean")throw new TypeError("Original source Boolean output");return x;}
 if(s.kind==="string"){if(typeof x!=="string")throw new TypeError("Original source text output");return x;}
 if(s.kind==="null"){if(x!==null)throw new TypeError("Original source null output");return null;}
 if(s.kind==="array"){if(!Array.isArray(x)||!s.items)throw new TypeError("Original source array output");return x.map(v=>encode(s.items!,v));}
 if(s.kind==="record"){if(x===null||typeof x!=="object"||Array.isArray(x)||!s.fields)throw new TypeError("Original source record output");const row=x as Record<string,unknown>,result:Record<string,V>=Object.create(null);for(const [k,t] of Object.entries(s.fields)){if(!Object.hasOwn(row,k))throw new TypeError("Missing original source result "+k);result[k]=encode(t,row[k]);}if(s.additional){for(const [k,v] of Object.entries(row)){if(!Object.hasOwn(result,k))result[k]=jsonValue(v);}}else if(Object.keys(row).some(k=>!Object.hasOwn(result,k)))throw new TypeError("Unexpected original source result");return result;}
 throw new TypeError("Unsupported original source result representation");
}
"#;
 Ok(format!("import {{ {} as original }} from {};\nimport type {{V}} from {};\n{bridge}\nexport function solve(input:V):V{{if(input===null||typeof input!=='object'||Array.isArray(input))throw new TypeError('Original source named arguments');const row=input as Record<string,V>;return encode({},original({}));}}\n",port.symbol,json!(route),json!(format!("./{main}.js")),port.output,args.join(", ")))
}
fn ts_module(p:&Value,ports:&[Port],feature:&str)->R<String>{
 let wrapper=prune_owned_port_bodies(p,ports)?;
 let mapping=ports.iter().map(|r|(r.linked_name.clone(),r.public_alias.clone())).collect::<BTreeMap<_,_>>();
 let mut code=super::super::super::mechanism_javascript::compile_ports(&wrapper,true,&mapping)?;
 if feature!="solve"{code.push_str(&format!("\nexport {{solve as {feature}}};\n"));}Ok(code)
}
fn add(candidate:&mut Value,edits:&mut Vec<Value>,path:&str,text:String,module_name:Option<&str>)->R<()>{
 if source(candidate,path).is_some(){return Err(format!("Original repository feature source path already exists: {path}"));}
 let pin=hash(&text);let mut row=json!({"path":path,"source":text,"sha256":pin});if let Some(m)=module_name{row["module"]=json!(m);}
 candidate["files"].as_array_mut().ok_or("Original repository candidate file inventory missing")?.push(row);
 edits.push(json!({"path":path,"beforeSource":null,"beforeSha256":null,"afterSource":text,"afterSha256":pin}));Ok(())
}
pub(super) fn construct(q:&Value,objective:&str,root:&str,s:&Spec,catalog:&[Owned],p:&Value,pin:&str,input:&Value,output:&Value)->R<Value>{
 if !requested(q,objective){return Ok(Value::Null);}
 let snapshot=&q["snapshot"];let original_manifest=source_port_inventory::manifest(snapshot)?;
 let original=&catalog[s.successor.index].port;let language=original.declaration.language.as_str();
 if !matches!(language,"python"|"typescript"){return Ok(json!({"state":"native-original-source-linked-search-feature-target-unresolved","actualOriginalTargetLanguage":language,"actualExistingSourcePortImportLoweringRequired":true}));}
 let feature=named_feature(objective,s,q)?;let ports=port_roles(s,catalog,root,language,pin,snapshot)?;
 let source_dir=parent(&ports[0].path);let target=target_path(q,objective,language);
 if let Some(path)=&target{if !canonical_path(path){return Err("E_SCOPE: explicit original feature source path invalid".into());}}
 let generated_base=format!("asterion_state_search_{}",&pin[..12]);let generated_ext=if language=="python"{"py"}else{"ts"};
 // Place the new actual feature beside its original source mechanism or
 // directly at an explicitly requested new canonical source path.
 let new_target=target.as_ref().filter(|path|source(snapshot,path).is_none());
 let feature_path=new_target.cloned().unwrap_or_else(||join(source_dir,&format!("{generated_base}.{generated_ext}")));
 let feature_dir=parent(&feature_path);let main_base=feature_path.rsplit('/').next().and_then(|f|f.strip_suffix(&format!(".{generated_ext}"))).ok_or("Original feature source extension unresolved")?;
 if !identifier(main_base){return Err("Original target feature source module identity cannot be statically imported".into());}
 let mut candidate=snapshot.clone();let mut edits=vec![];let mut module_name=None;
 if language=="python"{
  let owner=&ports[0];let package=if owner.path.ends_with("/__init__.py")||owner.path=="__init__.py"{owner.owner_module.clone()}else{owner.owner_module.rsplit_once('.').map(|x|x.0.to_owned()).unwrap_or_default()};
  let generated_module=if feature_dir==source_dir{if package.is_empty(){main_base.into()}else{format!("{package}.{main_base}")}}else{
   // Use actual known package root from original path/module suffix,
   // not an assumed filesystem working directory or sys.path mutation.
   let original_noninit=owner.path.trim_end_matches(".py");let canonical_suffix=owner.owner_module.replace('.',"/");
   let root_prefix=if owner.path.ends_with("/__init__.py"){owner.path.strip_suffix(&format!("{canonical_suffix}/__init__.py"))}else{original_noninit.strip_suffix(&canonical_suffix)}.ok_or("Original explicit Python module roots cannot be transferred to different feature directory")?;
   let relative=feature_path.strip_prefix(root_prefix).and_then(|p|p.strip_suffix(".py")).ok_or("New feature outside actual original Python source package root")?;
   relative.replace('/',".")
  };
  if !module(&generated_module){return Err("New actual Python feature has no valid original module identity".into());}
  let source_text=source(snapshot,&ports[0].path).and_then(|r|r["source"].as_str()).ok_or("Original source feature preimage missing")?;
  let text=python_module(p,&ports,&feature,source_text)?;
  add(&mut candidate,&mut edits,&feature_path,text,Some(&generated_module))?;module_name=Some(generated_module);
 }else{
  let text=ts_module(p,&ports,&feature)?;add(&mut candidate,&mut edits,&feature_path,text,None)?;
  for port in &ports{let path=join(feature_dir,&format!("{}.ts",port.public_alias));let text=ts_adapter(port,main_base,feature_dir)?;add(&mut candidate,&mut edits,&path,text,None)?;}
 }
 // Where the original objective expressly selects an existing source
 // module, wire a public feature entry into it without changing unrelated
 // implementation or creating an eager import cycle.
 let mut public_entry=feature_path.clone();let mut explicit_existing_entry=false;
 if let Some(path)=target.as_ref().filter(|path|source(snapshot,path).is_some()){
  let before=source(snapshot,path).and_then(|r|r["source"].as_str()).ok_or("Actual original target source bytes missing")?;
  if catalog.iter().any(|o|o.root==root&&o.port.declaration.entry["path"]==*path&&o.port.declaration.entry["symbol"]==feature)||before.contains(&format!("def {feature}"))||before.contains(&format!("function {feature}")){return Err("Requested source feature name is already present; replace/repair intent must be established separately".into());}
  let suffix=if language=="python"{
   let m=module_name.as_ref().ok_or("Actual generated Python module identity missing")?;
   format!("\n\ndef {feature}(argument):\n    from {m} import {feature} as _asterion_generated_feature\n    return _asterion_generated_feature(argument)\n")
  }else{
   let route=local_path(parent(path),&feature_path)?;
   format!("\nexport {{ {feature} }} from {};\n",json!(route))
  };
  let after=format!("{before}{suffix}");let row=candidate["files"].as_array_mut().unwrap().iter_mut().find(|r|r["path"]==*path).ok_or("Original target feature source row missing")?;
  row["source"]=json!(after);row["sha256"]=json!(hash(&after));
  edits.push(json!({"path":path,"beforeSource":before,"beforeSha256":hash(before),"afterSource":after,"afterSha256":hash(&after)}));
  public_entry=path.clone();explicit_existing_entry=true;
 }
 let candidate_manifest=source_port_inventory::manifest(&candidate)?;
 let transaction_pin=digest("control.original-source-linked-state-search-feature",&json!({"actualOriginalRepositoryManifest":original_manifest,"actualCandidateManifest":candidate_manifest,"sourceEdits":edits,"nativeSearch":digest("control.target-source-program",p)?}))?;
 candidate["revision"]=json!(format!("isolated-source-linked-state-feature:{transaction_pin}"));
 let imports=ports.iter().map(|r|json!({"actualOriginalSourcePath":r.path,"actualOriginalSourceSha256":r.source_sha,"originalModule":r.owner_module,"actualOriginalCallable":r.symbol,"actualOriginalFormalOrder":r.parameters,"actualOriginalKeywordOnlyRoles":r.keywords,"actualNativeSourcePortIdentity":r.linked_name,"actualGeneratedAdapterIdentity":r.public_alias,"actualAcquiredSourceRole":r.index})).collect::<Vec<_>>();
 Ok(json!({"state":"native-original-source-linked-search-feature-candidate","candidateSnapshot":candidate,"actualSourceTransaction":{"originalSourceManifest":original_manifest,"candidateSourceManifest":candidate_manifest,"sourceEdits":edits,"originalRepositoryWritten":false},"actualSourceDependenciesLinkedByStaticImports":imports,"actualGeneratedNativeAlgorithmLoweredWithOriginalSourceCallbacks":true,"actualOriginalDonorImplementationsNotDuplicatedInFeature":true,"actualOriginalPublicFeatureName":feature,"actualOriginalPublicFeaturePath":public_entry,"actualOriginalExistingModuleIntegrationProposed":explicit_existing_entry,"actualFeatureModule":feature_path,"actualOriginalTargetLanguage":language,"actualGeneratedFeatureEntry":{"language":language,"path":feature_path,"module":module_name,"symbol":if language=="python"{feature.as_str()}else{"solve"}},"actualFeatureInputInterface":input,"actualFeatureOutputInterface":output,"frozenCandidateDigest":transaction_pin,"actualHostCompilationEstablished":false,"actualOriginalSourceImportTimeBehaviorQualified":false,"actualGeneratedSourceReimportEstablished":false,"actualOriginalWholeObjectiveFulfilled":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
/// Inspect the actual generated candidate source through the repository's
/// own source importer. A successful native candidate is not misreported
/// as successful generated source unless the exact new entry is reopened
/// and independently observed against actual original source executions.
pub(super) fn qualify(q:&Value,feature:&mut Value,replay:&[Value],b:&mut Budget,c:&AtomicBool)->R<()>{
 if !feature["candidateSnapshot"].is_object(){return Ok(());}
 let snapshot=&feature["candidateSnapshot"];
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 let requested=q["grant"]["maxGeneratedFeatureSourceIndexWork"].as_u64().unwrap_or(8192);
 let available=b.remaining_primitive();let work=requested.min(available/2);
 if work>0{
  let indexed=super::super::super::repository::index(&json!({"snapshot":snapshot,"grant":{"memoryBytes":memory/2,"work":work}}),c)?;
  let used=indexed["progress"]["workThisGrant"].as_u64().unwrap_or(0);b.spend(1,used)?;
  let generated=feature["actualSourceTransaction"]["sourceEdits"].as_array().into_iter().flatten().map(|r|r["path"].clone()).collect::<Vec<_>>();
  let units=indexed["units"].as_array().into_iter().flatten().filter(|r|generated.contains(&r["path"])).map(|r|json!({"path":r["path"],"status":r["status"],"sourceSha256":r["sourceSha256"],"actualDeclaredSymbols":r["file"]["symbols"],"actualSourceModule":r["module"]})).collect::<Vec<_>>();
  feature["actualGeneratedFeatureSourceIndexInspection"]=json!({"state":indexed["state"],"actualGeneratedSourceUnits":units,"actualGeneratedSourceFilesIndexed":indexed["state"]=="indexed"&&units.len()==generated.len()&&units.iter().all(|u|u["status"]=="indexed"),"actualHostCompilationEstablished":false});
 }
 let snapshot=&feature["candidateSnapshot"];let entry=&feature["actualGeneratedFeatureEntry"];
 if b.remaining_primitive()==0{return Ok(());}
 let imported=match super::super::super::repository::import(&json!({"snapshot":snapshot,"entry":entry,"grant":{"memoryBytes":memory/2}}),c){
  Ok(x)=>x,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{feature["actualGeneratedFeatureSourceReimport"]=json!({"state":"native-generated-source-reimport-unresolved","actualOriginalSourceImporterBlocker":e});return Ok(());}
 };
 if imported["state"]!="linked"||!imported["program"].is_object(){feature["actualGeneratedFeatureSourceReimport"]=json!({"state":imported["state"],"actualOriginalSourceImporterResult":imported,"actualSourceSemanticEquivalenceEstablished":false});return Ok(());}
 let expected_parameter=if entry["language"]=="python"{"argument"}else{"input"};
 let actual_binding=&imported["originalEntryBinding"];
 let actual_parameter=if entry["language"]=="python"{actual_binding["parameters"].as_array().and_then(|a|if a.len()==1{a[0].as_str()}else{None})}else{actual_binding["originalDeclaredValueSignature"]["parameters"].as_array().and_then(|a|if a.len()==1{a[0]["name"].as_str()}else{None})};
 if actual_parameter!=Some(expected_parameter){feature["actualGeneratedFeatureSourceReimport"]=json!({"state":"native-generated-source-public-parameter-unresolved","actualReopenedParameter":actual_parameter,"actualExpectedPublicParameter":expected_parameter});return Ok(());}
 let linked_originals=feature["actualSourceDependenciesLinkedByStaticImports"].as_array().into_iter().flatten().all(|role|{
  let path=role["actualOriginalSourcePath"].as_str().unwrap_or("");let expected=source(snapshot,path).and_then(|r|r["sha256"].as_str());
  imported["sourceClosure"].as_array().into_iter().flatten().any(|r|r["path"]==path&&expected.is_some_and(|pin|r["sourceSha256"]==pin||r["sha256"]==pin))
 });
 let mut observations=vec![];let mut contradicted=false;
 for row in replay.iter().take(6){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native generated graph feature source reopening".into());}
  let data=Value::Object(serde_json::Map::from_iter([(expected_parameter.to_owned(),row["input"].clone())]));
  let source=match b.run(&imported["program"],&data,c){Ok(x)=>x,Err(e)if e.starts_with("E_RESOURCE")=>break,Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>{contradicted=true;observations.push(json!({"input":row["input"],"actualReopenedGeneratedFeatureExecutionError":e,"matched":false}));continue;},Err(e)=>return Err(e)};
  let matched=source["output"]==row["actualSeparateSourceSuccessorExploration"];contradicted|=!matched;
  observations.push(json!({"input":row["input"],"actualExpectedFromSeparateOriginalSourceExploration":row["actualSeparateSourceSuccessorExploration"],"actualReopenedGeneratedFeatureOutput":source["output"],"matched":matched,"actualNativeSourceExecutionReceipt":source["receipt"],"independentlyAuthoredWholeObjective":false}));
 }
 let qualified=linked_originals&&!contradicted&&observations.len()>=2;
 feature["actualGeneratedFeatureSourceReimport"]=json!({"state":if contradicted{"native-frozen-generated-source-behavior-contradicted"}else{"native-generated-source-reimported"},"actualSourceClosure":imported["sourceClosure"],"actualOriginalCallbackSourceClosureComplete":linked_originals,"actualOriginalResolvedSymbols":imported["resolvedSymbols"],"actualNativeSourceObservations":observations,"actualSourceSemanticEquivalenceEstablished":qualified,"actualHostExecutionEstablished":false});
 feature["actualGeneratedSourceReimportEstablished"]=json!(qualified);
 if contradicted{feature["state"]=json!("native-frozen-repository-source-linked-search-feature-contradicted");feature["candidateSnapshot"]=Value::Null;feature["actualSourceTransaction"]=Value::Null;}
 Ok(())
}
