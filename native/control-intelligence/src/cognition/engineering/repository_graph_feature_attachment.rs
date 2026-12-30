//! Reify newly acquired, requirement-scoped computational graphs in the
//! original ordinary repository rather than merely exporting another
//! detached application. Original call sites and declarations determine
//! the attachment ABI. Multiple independently derived components may be
//! composed into one reversible multi-file source transaction. No example
//! labels, runtime execution, external effects or incumbent body replacement.
use super::*;
#[path="repository_graph_state_attachment.rs"] mod state_attachment;
use super::super::{repository,repository_autodiscovery::words,python_syntax,python_backend};
use crate::reasoning::source::c_values::NativeSourceHost;
type R<T>=Result<T,String>;
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: original repository graph feature attachment".into())}else{Ok(())}}
fn k(v:&Value)->&str{v["_type"].as_str().unwrap_or("")}
fn rows<'a>(v:&'a Value,key:&str)->&'a [Value]{v[key].as_array().map(Vec::as_slice).unwrap_or_default()}
fn allowed(path:&str)->bool{repository::path_ok(path)&&path.ends_with(".py")&&!path.split('/').any(|p|matches!(p,"tests"|"test"|"fixtures"|"acceptance"|"assessment"|".git"|".github"))&&!path.rsplit('/').next().is_some_and(|p|p.starts_with("test_")||p.ends_with("_test.py")||p.starts_with("independent_")||p=="conftest.py"||p=="self_assessment.py")}
fn ident(s:&str)->bool{!s.is_empty()&&s.bytes().next().is_some_and(|c|c.is_ascii_alphabetic()||c==b'_')&&s.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_')&&!matches!(s,"False"|"None"|"True"|"and"|"as"|"assert"|"async"|"await"|"break"|"class"|"continue"|"def"|"del"|"elif"|"else"|"except"|"finally"|"for"|"from"|"global"|"if"|"import"|"in"|"is"|"lambda"|"nonlocal"|"not"|"or"|"pass"|"raise"|"return"|"try"|"while"|"with"|"yield")}
fn module_name(s:&str)->bool{s.split('.').all(ident)}
fn span(v:&Value,s:&str)->Option<(usize,usize)>{let lines=python_syntax::line_starts(s);let a=lines.get(v["lineno"].as_u64()?.checked_sub(1)? as usize)?.checked_add(v["col_offset"].as_u64()? as usize)?;let z=lines.get(v["end_lineno"].as_u64()?.checked_sub(1)? as usize)?.checked_add(v["end_col_offset"].as_u64()? as usize)?;s.get(a..z).map(|_|(a,z))}
fn source_scope(route:&Value,graph:&Value,objective:&str)->Value{if route["actualOriginalRequirementSourceScope"].is_object(){route["actualOriginalRequirementSourceScope"].clone()}else{route_portfolio::scope(&route["result"],graph,objective)}}
fn scope_ids(scope:&Value)->BTreeSet<u64>{rows(scope,"actualOriginalScopedMechanismRequirements").iter().filter(|v|v["actualExactSourceMechanismScope"]==true||v["actualSoleOriginalObjectiveScope"]==true).filter_map(|v|v["actualOriginalRequirement"].as_u64()).collect()}
fn required_shape(s:&Value)->bool{source_projection::matches_value_shape(s,&Value::Null).is_ok()}
fn compatible(actual:&Value,expected:&Value)->bool{actual["kind"]=="any"||expected["kind"]=="any"||control_source_compiler::value_projection::implies(actual,expected).unwrap_or(false)||control_source_compiler::value_projection::implies(expected,actual).unwrap_or(false)}
fn program_calls(v:&Value,out:&mut BTreeSet<String>){if v["op"]=="const"{return;}if v["op"]=="call"{if let Some(n)=v["name"].as_str(){out.insert(n.into());}}match v{Value::Object(o)=>for x in o.values(){program_calls(x,out)},Value::Array(a)=>for x in a{program_calls(x,out)},_=>{}}}
fn component(p:&Value,entry:&str)->Option<Value>{let table=p["functions"].as_object()?;if table.get(entry)?["parameters"].as_array()?.len()!=1{return None;}let mut pending=BTreeSet::from([entry.to_owned()]);let mut acquired=BTreeMap::new();while let Some(n)=pending.pop_first(){if acquired.contains_key(&n){continue;}let f=table.get(&n)?.clone();let mut d=BTreeSet::new();program_calls(&f["body"],&mut d);pending.extend(d);acquired.insert(n,f);}
 let p=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":acquired,"body":{"op":"call","name":entry,"args":[{"op":"input","path":""}]}});analysis::pure_closed(&p).ok()?;Some(p)}
#[derive(Clone)]struct Mechanism{ids:BTreeSet<u64>,program:Value,input:Value,output:Value,lineage:Value}
fn mechanisms(route:&Value,graph:&Value,objective:&str)->Vec<Mechanism>{let r=&route["result"];if route_portfolio::failure(r)||r["externalEffectsAuthorized"]!=false||r["publicationAuthorized"]!=false||r["productionActivationAuthorized"]==true{return vec![];}let Some(p)=r.get("program").or_else(||r.get("nativeFeatureProgram")).filter(|p|p["schema"]=="asterion.program/1"&&p["numericPolicy"]=="strict-reference-v1")else{return vec![];};let scope=source_scope(route,graph,objective);let admitted=scope_ids(&scope);let mut out=vec![];
 for node in rows(&r["proposedGraphDerivedArchitecture"],"componentSourceGraph"){let Some(id)=node["sourceRequirement"].as_u64()else{continue;};let ids=rows(node,"originalRequirementIds").iter().filter_map(Value::as_u64).chain(std::iter::once(id)).collect::<BTreeSet<_>>();if !ids.is_subset(&admitted){continue;}let Some(entry)=node["nativeStaticComponentEntry"].as_str()else{continue;};let mut artifacts=rows(r,"actualIsolatedComponentSourceArtifacts").iter().filter(|s|s["originalRequirement"]==id&&s["actualGeneratedSource"].is_array());let Some(artifact)=artifacts.next()else{continue;};if artifacts.next().is_some()||!required_shape(&artifact["typedInput"])||!required_shape(&artifact["typedOutput"]){continue;}let Some(program)=component(p,entry)else{continue;};out.push(Mechanism{ids,program,input:artifact["typedInput"].clone(),output:artifact["typedOutput"].clone(),lineage:json!({"actualOriginalRoute":route["route"],"actualOriginalGraphComponent":node,"actualOriginalComponentSourceIdentity":artifact["sourceIdentity"],"actualOriginalWholeProgramSha256":hash(&p.to_string())})});}
 // The independently synthesized source-contract dataflow uses a
 // different graph representation. Its own exact requirement span and
 // typed stage contract establish productive component scope without
 // requiring the generic application workspace's template vocabulary.
 if let Some(stages)=r["actualOriginalComputationalDependencyArchitecture"].as_array(){for stage in stages{
  let(Some(a),Some(z),Some(entry))=(stage["actualOriginalRequirementSpan"][0].as_u64(),stage["actualOriginalRequirementSpan"][1].as_u64(),stage["actualNativeModuleFunction"].as_str())else{continue;};
  let Some(original)=objective.get(a as usize..z as usize).filter(|s|!s.trim().is_empty())else{continue;};if !required_shape(&stage["actualTypedInput"])||!required_shape(&stage["actualOutputShape"])||stage["actualNewNativeComponentIdentity"].as_str().is_none()||!stage["actualGeneratedSourceMechanism"].is_object(){continue;}
  let ids=rows(&graph["body"],"originalRequirementNodes").iter().filter(|n|n["negativeDirectiveSignal"]!=true&&n["predicateSpan"][0].as_u64().is_some_and(|x|a<=x)&&n["predicateSpan"][1].as_u64().is_some_and(|x|x<=z)).filter_map(|n|n["sourceClauseId"].as_u64()).collect::<BTreeSet<_>>();
  if ids.is_empty(){continue;}let Some(program)=component(p,entry)else{continue;};out.push(Mechanism{ids,program,input:stage["actualTypedInput"].clone(),output:stage["actualOutputShape"].clone(),lineage:json!({"actualOriginalRoute":route["route"],"actualOriginalIntrinsicSourceContractStage":stage,"actualExactOriginalComputationSourceSpan":[a,z],"actualExactOriginalComputationSource":original,"actualOriginalIntrinsicGraphProgramSha256":hash(&p.to_string())})});
 }}
 // The full program may attach only when every original positive obligation
 // belongs to its frozen scope; it is a separate alternative from components.
 if scope["actualEveryOriginalRequirementHasScopedSourceProposal"]==true&&analysis::pure_closed(p).is_ok(){if let(Some(input),Some(output))=(r.get("derivedPublicInputInterface").or_else(||r.get("publicInput")).filter(|s|required_shape(s)),r.get("derivedPublicOutputInterface").or_else(||r.get("publicOutput")).filter(|s|required_shape(s))){out.push(Mechanism{ids:admitted,program:p.clone(),input:input.clone(),output:output.clone(),lineage:json!({"actualOriginalRoute":route["route"],"actualOriginalSourceScope":scope,"actualOriginalFrozenProgramDigest":r["frozenProgramDigest"],"actualWholeScopeAlternative":true})});}}
 out
}
#[derive(Clone)]struct Unit<'a>{path:&'a str,module:String,source:&'a str,sha:String,ast:Value}
fn units<'a>(snapshot:&'a Value,b:&mut Budget,c:&AtomicBool)->R<(Vec<Unit<'a>>,Vec<Value>)>{let mut out=vec![];let mut rejected=vec![];let mut retained=0u64;for row in rows(snapshot,"files"){let Some(path)=row["path"].as_str().filter(|p|allowed(p))else{continue;};stop(c)?;b.spend(1,1)?;let source=row["source"].as_str().ok_or("E_SCOPE: exact source feature owner bytes")?;let sha=hash(source);if row.get("sha256").is_some()&&row["sha256"]!=sha{return Err("E_INTEGRITY: original graph feature source bytes changed".into());}let Some(module)=row["module"].as_str().map(str::to_owned).or_else(||repository::implicit_python_module(path)).filter(|n|module_name(n))else{rejected.push(json!({"path":path,"actualSourceModuleOwnershipUnresolved":true}));continue;};let ast=match python_syntax::module(source,b.memory_limit()/4){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Err(e),Err(e)=>{rejected.push(json!({"path":path,"actualOriginalSourceSyntaxUnresolved":e}));continue;}};
 retained=retained.saturating_add((ast.to_string().len()as u64).saturating_mul(4));if retained>b.memory_limit()/2{return Err("E_RESOURCE: original source graph feature AST inventory needs renewed memory".into());}out.push(Unit{path,module,source,sha,ast});}Ok((out,rejected))}
fn lexical(v:&Value)->Option<String>{match k(v){"Name"=>v["id"].as_str().map(str::to_owned),"Attribute"=>Some(format!("{}.{}",lexical(&v["value"])?,v["attr"].as_str()?)),_=>None}}
fn walk(v:&Value,f:&mut impl FnMut(&Value)){f(v);match v{Value::Object(o)=>for x in o.values(){walk(x,f)},Value::Array(a)=>for x in a{walk(x,f)},_=>{}}}
fn assigned(v:&Value)->BTreeSet<String>{let mut names=BTreeSet::new();walk(v,&mut |n|{if k(n)=="Name"&&matches!(k(&n["ctx"]),"Store"|"Del"){if let Some(name)=n["id"].as_str(){names.insert(name.into());}}if k(n)=="arg"{if let Some(name)=n["arg"].as_str(){names.insert(name.into());}}});names}
fn declared(u:&Unit,name:&str)->Vec<Value>{rows(&u.ast,"body").iter().filter(|n|matches!(k(n),"FunctionDef"|"AsyncFunctionDef"|"ClassDef")&&n["name"]==name).cloned().collect()}
fn dynamic_or_defined(u:&Unit,name:&str)->bool{rows(&u.ast,"body").iter().any(|n|{if matches!(k(n),"FunctionDef"|"AsyncFunctionDef"|"ClassDef"){n["name"]==name||n["name"]=="__getattr__"}else if matches!(k(n),"Import"|"ImportFrom"){rows(n,"names").iter().any(|a|a["name"]=="*"||a["asname"].as_str().or_else(||a["name"].as_str()).is_some_and(|n|n.split('.').next()==Some(name)))}else{assigned(n).contains(name)}})}
fn module_import(u:&Unit,row:&Value)->Option<String>{if k(row)!="ImportFrom"{return None;}repository::resolve_module(&u.module,u.path,row["module"].as_str().unwrap_or(""),row["level"].as_u64().unwrap_or(0)).ok()}
fn imports(u:&Unit,module:&str,symbol:&str)->BTreeSet<String>{let mut names=BTreeSet::new();if u.module==module{names.insert(symbol.into());}for r in rows(&u.ast,"body"){if k(r)=="ImportFrom"&&module_import(u,r).as_deref()==Some(module){for a in rows(r,"names"){if a["name"]==symbol{if let Some(n)=a["asname"].as_str().or_else(||a["name"].as_str()){names.insert(n.into());}}}}
 else if k(r)=="Import"{for a in rows(r,"names"){if a["name"]==module{if let Some(n)=a["asname"].as_str().or_else(||a["name"].as_str()){names.insert(format!("{n}.{symbol}"));}}}}}names}
fn ambiguous_import_binding(u:&Unit,aliases:&BTreeSet<String>,module:&str,symbol:&str)->bool{
 for name in aliases{let root=name.split('.').next().unwrap_or(name);for row in rows(&u.ast,"body"){if !matches!(k(row),"Import"|"ImportFrom"){continue;}for a in rows(row,"names"){let imported=a["name"].as_str().unwrap_or("");let lexical=a["asname"].as_str().unwrap_or_else(||imported.split('.').next().unwrap_or(imported));if imported=="*"{return true;}if lexical!=root{continue;}
  let target=if k(row)=="ImportFrom"{module_import(u,row).is_some_and(|m|m==module)&&imported==symbol&&name==root}else{imported==module&&*name==format!("{}.{symbol}",a["asname"].as_str().unwrap_or(imported))};
  // Separate unaliased submodule imports share the package root and do
  // not replace its identity, but an explicitly bound unrelated object does.
  let shared_package=k(row)=="Import"&&a["asname"].is_null()&&name.starts_with(&format!("{root}."))&&imported.starts_with(&format!("{root}."));
  if !target&&!shared_package{return true;}
 }}}
 false
}
fn shape_of(v:&Value,env:&BTreeMap<String,Value>)->Option<Value>{match k(v){"Name"=>env.get(v["id"].as_str()?).cloned(),"Constant"=>{let value=v.get("value")?;if value.get("_unsupportedPythonConstant").is_some(){None}else{Some(super::super::repository_system_invention::shape(&[value.clone()]))}},"Dict"=>{let mut fields=BTreeMap::new();for(key,value)in rows(v,"keys").iter().zip(rows(v,"values")){if k(key)!="Constant"{return None;}let name=key["value"].as_str()?.to_owned();if fields.insert(name,shape_of(value,env)?).is_some(){return None;}}Some(json!({"kind":"record","fields":fields,"additional":false}))},"List"=>{let mut shapes=rows(v,"elts").iter().map(|x|shape_of(x,env)).collect::<Option<Vec<_>>>()?;shapes.sort_by_key(Value::to_string);shapes.dedup();let item=match shapes.len(){0=>json!({"kind":"any"}),1=>shapes.pop()?,_=>json!({"kind":"union","options":shapes})};Some(json!({"kind":"array","items":item}))},"Subscript"=>{let base=shape_of(&v["value"],env)?;if base["kind"]=="record"{base["fields"].get(v["slice"]["value"].as_str()?).cloned()}else if base["kind"]=="array"&&v["slice"]["value"].is_u64(){base.get("items").cloned()}else{None}},_=>None}}
fn preceding_source_shapes(u:&Unit,caller:&Value,node:&Value,initial:&BTreeMap<String,Value>)->BTreeMap<String,Value>{
 let mut env=initial.clone();let Some((at,_))=span(node,u.source)else{return env;};for stmt in rows(caller,"body"){let Some((_,end))=span(stmt,u.source)else{continue;};if end>at{break;}
  let assignment=match k(stmt){"AnnAssign" if k(&stmt["target"])=="Name"=>stmt["target"]["id"].as_str().map(|name|(name,source_projection::python_annotation(&stmt["annotation"],0),shape_of(&stmt["value"],&env))),
   "Assign" if rows(stmt,"targets").len()==1&&k(&stmt["targets"][0])=="Name"=>stmt["targets"][0]["id"].as_str().map(|name|(name,None,shape_of(&stmt["value"],&env))),_=>None};
  let written=assigned(stmt);for name in written{env.remove(&name);}
  if let Some((name,annotation,value))=assignment{let shape=match(annotation,value){(Some(a),Some(v))if compatible(&a,&v)=>Some(v),(Some(a),None)=>Some(a),(None,Some(v))=>Some(v),_=>None};if let Some(shape)=shape{env.insert(name.into(),shape);}}
 }env
}
#[derive(Clone)]struct Call{args:Vec<(Option<String>,Option<Value>)>,keywords:BTreeMap<String,Option<Value>>,result:Option<Value>,evidence:Value}
fn ingest_call(u:&Unit,caller:&Value,node:&Value,env:&BTreeMap<String,Value>,ret:Option<Value>,state_outcome:bool)->Option<Call>{
 let mut args=vec![];for a in rows(node,"args"){if k(a)=="Starred"{return None;}args.push((lexical(a).and_then(|n|n.rsplit('.').next().map(str::to_owned)),shape_of(a,env)));}
 let mut keywords=BTreeMap::new();for a in rows(node,"keywords"){let name=a["arg"].as_str()?.to_owned();if !ident(&name)||keywords.insert(name,shape_of(&a["value"],env)).is_some(){return None;}}
 let(a,z)=span(node,u.source)?;let evidence=json!({"actualOriginalCallerModule":u.module,"actualOriginalCallerPath":u.path,"actualOriginalCaller":caller["name"],"actualOriginalCallerSourceSha256":u.sha,"actualOriginalCallByteSpan":[a,z],"actualOriginalCallSource":&u.source[a..z],"actualOriginalCallSourceSha256":hash(&u.source[a..z]),"actualOriginalArgumentExpressions":node["args"],"actualOriginalKeywordArguments":node["keywords"],"actualOriginalPositionalTypeHypotheses":args,"actualOriginalKeywordTypeHypotheses":keywords,"actualOriginalConsumerReturnTypeHypothesis":ret,"actualOriginalConsumerResultFieldPaths":if state_outcome{state_attachment::source_consumer_fields(u,caller,node)}else{vec![]},"actualOriginalCompilerBindingUnverified":true});Some(Call{args,keywords,result:ret,evidence})
}
fn call_sites(units:&[Unit],module:&str,symbol:&str,state_outcome:bool,b:&mut Budget,c:&AtomicBool)->R<(Vec<Call>,Vec<Value>)>{
 let mut calls=vec![];let mut unresolved=vec![];for u in units{let aliases=imports(u,module,symbol);if aliases.is_empty(){continue;}stop(c)?;b.spend(1,1)?;
 let roots=aliases.iter().filter_map(|n|n.split('.').next()).collect::<BTreeSet<_>>();let shadow=ambiguous_import_binding(u,&aliases,module,symbol)||rows(&u.ast,"body").iter().filter(|n|!matches!(k(n),"Import"|"ImportFrom")&&!(u.module==module&&k(n)=="FunctionDef"&&n["name"]==symbol)).any(|n|if matches!(k(n),"FunctionDef"|"AsyncFunctionDef"|"ClassDef"){n["name"].as_str().is_some_and(|s|roots.contains(s))}else{assigned(n).iter().any(|s|roots.contains(s.as_str()))});
 // A top-level alias redefinition makes every lexical call in that module
 // uncertain. Preserve it as unresolved rather than guessing runtime binding.
 for f in rows(&u.ast,"body"){if !matches!(k(f),"FunctionDef"|"AsyncFunctionDef"){continue;}let mut actual=vec![];walk(&f["body"],&mut |n|{if k(n)=="Call"&&lexical(&n["func"]).is_some_and(|x|aliases.contains(&x)){actual.push(n.clone());}});if actual.is_empty(){continue;}stop(c)?;b.spend(1,actual.len()as u64)?;
 let mut local=assigned(&f["body"]);local.extend(assigned(&f["args"]));let mut nested=false;walk(&f["body"],&mut |n|{if matches!(k(n),"FunctionDef"|"AsyncFunctionDef"|"ClassDef"|"Lambda"){walk(n,&mut |v|{if k(v)=="Call"&&lexical(&v["func"]).is_some_and(|x|aliases.contains(&x)){nested=true;}});}});if shadow||nested||roots.iter().any(|n|local.contains(*n)){unresolved.push(json!({"actualOriginalCallerPath":u.path,"caller":f["name"],"actualCompetingLexicalAliasBinding":true}));continue;}
 let mut env=BTreeMap::new();for key in ["posonlyargs","args","kwonlyargs"]{for a in rows(&f["args"],key){if let(Some(name),Some(shape))=(a["arg"].as_str(),source_projection::python_annotation(&a["annotation"],0)){env.insert(name.into(),shape);}}}
 let mutated=assigned(&f["body"]);env.retain(|name,_|!mutated.contains(name));let mut typed_return=BTreeMap::<(usize,usize),Value>::new();for statement in rows(f,"body"){let(node,ret)=match k(statement){"Return"=>(&statement["value"],source_projection::python_annotation(&f["returns"],0)),"AnnAssign"=>(&statement["value"],source_projection::python_annotation(&statement["annotation"],0)),_=>continue};if k(node)=="Call"{if let(Some(s),Some(ret))=(span(node,u.source),ret){typed_return.insert(s,ret);}}}
 for node in actual{let ret=span(&node,u.source).and_then(|s|typed_return.get(&s).cloned());let actual_env=preceding_source_shapes(u,f,&node,&env);if let Some(call)=ingest_call(u,f,&node,&actual_env,ret,state_outcome){calls.push(call);}else{unresolved.push(json!({"path":u.path,"caller":f["name"],"actualOriginalSpreadOrDynamicCallAbiUnresolved":true,"originalSourceCall":node}));}}
 }
 // Calls at module initialization or inside methods are not presumed to
 // have the same lexical receiver/parameter identities as ordinary functions.
 for row in rows(&u.ast,"body"){if matches!(k(row),"FunctionDef"|"AsyncFunctionDef"|"Import"|"ImportFrom"){continue;}let mut has=false;walk(row,&mut |n|{if k(n)=="Call"&&lexical(&n["func"]).is_some_and(|x|aliases.contains(&x)){has=true;}});if has{unresolved.push(json!({"path":u.path,"actualNonOrdinaryOriginalCallerBindingRequiresReview":true,"actualOriginalCallerSourceSpan":span(row,u.source)}));}}
 }Ok((calls,unresolved))
}
fn by_scope(m:&Mechanism,graph:&Value,objective:&str,name:&str)->bool{
 let wanted=words(name);if wanted.is_empty(){return false;}let mut text=String::new();for req in rows(&graph["body"],"originalRequirementNodes"){if !req["sourceClauseId"].as_u64().is_some_and(|id|m.ids.contains(&id)){continue;}let mut extent=vec![&req["predicateSpan"]];extent.extend(rows(req,"exactOriginalArguments").iter().map(|a|&a["originalArgument"]["originalSpan"]));for s in extent{if let(Some(a),Some(z))=(s[0].as_u64(),s[1].as_u64()){if let Some(piece)=objective.get(a as usize..z as usize){text.push_str(piece);text.push(' ');}}}}
 let all=rows(&graph["body"],"originalRequirementNodes").iter().filter(|r|r["negativeDirectiveSignal"]!=true).filter_map(|r|r["sourceClauseId"].as_u64()).collect::<BTreeSet<_>>();if all==m.ids{text.push_str(objective);}
 text.split(|c:char|!(c.is_alphanumeric()||c=='_')).any(|x|x==name)||(wanted.len()>1&&wanted.is_subset(&words(&text)))
}
fn uniquely_grounded(roles:&Value,m:&Mechanism,path:&str,name:&str)->bool{
 let hypotheses=rows(roles,"actualOriginalUnexecutedSourceRoleBindings");m.ids.iter().all(|id|hypotheses.iter().find(|r|r["originalRequirement"]["sourceClauseId"]==*id).and_then(|r|r["actualUniqueSourceRoleHypothesis"].as_str()).is_some_and(|key|{let row=&roles["actualAllOriginalSourceDeclarationsRetained"][key];row["actualOriginalSourcePath"]==path&&row["originalName"]==name}))
}
fn stub_body(u:&Unit,f:&Value)->Option<(usize,usize,String)>{if k(f)!="FunctionDef"||!rows(f,"decorator_list").is_empty()||!f["args"]["vararg"].is_null()||!f["args"]["kwarg"].is_null(){return None;}let mut statements=rows(f,"body");if statements.first().is_some_and(|v|k(v)=="Expr"&&v["value"]["value"].is_string()){statements=&statements[1..];}let [s]=statements else{return None;};let ex=&s["exc"];if k(s)!="Pass"&&!(k(s)=="Raise"&&(ex["id"]=="NotImplementedError"||ex["func"]["id"]=="NotImplementedError")){return None;}let(a,z)=span(s,u.source)?;let l=u.source[..a].rfind('\n').map_or(0,|i|i+1);let indent=&u.source[l..a];if indent.is_empty()||!indent.chars().all(|c|c==' '){return None;}Some((a,z,indent.into()))}
#[derive(Clone)]struct Target{unit:usize,symbol:String,definition:Option<Value>,evidence:Value}
fn targets(units:&[Unit],m:&Mechanism,graph:&Value,objective:&str,roles:&Value)->Vec<Target>{
 let mut out=BTreeMap::<(usize,String),Target>::new();let mut owners=BTreeMap::<String,Vec<usize>>::new();for(i,u)in units.iter().enumerate(){owners.entry(u.module.clone()).or_default().push(i);}
 for(i,u)in units.iter().enumerate(){if owners[&u.module].len()!=1{continue;}for f in rows(&u.ast,"body"){let Some(name)=f["name"].as_str().filter(|n|ident(n))else{continue;};if stub_body(u,f).is_none()||declared(u,name).len()!=1||rows(&u.ast,"body").iter().filter(|n|*n!=f&&!matches!(k(n),"FunctionDef"|"AsyncFunctionDef"|"ClassDef")).any(|n|assigned(n).contains(name)){continue;}if by_scope(m,graph,objective,name)||uniquely_grounded(roles,m,u.path,name){out.insert((i,name.into()),Target{unit:i,symbol:name.into(),definition:Some(f.clone()),evidence:json!({"actualOriginalExactStubDeclaration":f,"actualExactOriginalStaticSourceRoleBinding":uniquely_grounded(roles,m,u.path,name)})});}}
 }
 // Missing callable declarations are inferred from real imports and
 // qualified uses, never from a guessed target folder or template.
 for u in units{for row in rows(&u.ast,"body"){let mut found=Vec::new();if let Some(module)=module_import(u,row){for a in rows(row,"names"){if let Some(name)=a["name"].as_str().filter(|s|ident(s)){found.push((module.clone(),name.to_owned()));}}}
 else if k(row)=="Import"{for a in rows(row,"names"){let Some(module)=a["name"].as_str()else{continue;};let prefix=a["asname"].as_str().unwrap_or(module);walk(&u.ast,&mut |v|{if k(v)=="Call"{if let Some(name)=lexical(&v["func"]).and_then(|n|n.strip_prefix(&format!("{prefix}.")).map(str::to_owned)).filter(|s|ident(s)){found.push((module.into(),name));}}});}}
 for(module,name)in found{let Some([i])=owners.get(&module).map(Vec::as_slice)else{continue;};if !by_scope(m,graph,objective,&name)||dynamic_or_defined(&units[*i],&name){continue;}out.entry((*i,name.clone())).or_insert(Target{unit:*i,symbol:name,definition:None,evidence:json!({"actualOriginalUndefinedImportedCallable":true,"actualOriginalImportSourcePath":u.path,"actualOriginalImportSourceSha256":u.sha,"actualOriginalImportByteSpan":span(row,u.source),"actualOriginalImportStatement":row})});}
 }}
 for(i,u)in units.iter().enumerate(){if owners[&u.module].len()!=1{continue;}let mut referenced=BTreeSet::new();walk(&u.ast,&mut |v|{if k(v)=="Call"&&k(&v["func"])=="Name"{if let Some(name)=v["func"]["id"].as_str().filter(|n|ident(n)&&!n.starts_with("__")&&words(n).len()>1){referenced.insert(name.to_owned());}}});for name in referenced{if !by_scope(m,graph,objective,&name)||dynamic_or_defined(u,&name){continue;}out.entry((i,name.clone())).or_insert(Target{unit:i,symbol:name,definition:None,evidence:json!({"actualOriginalMissingLocalCallableReference":true,"actualOriginalOwningModule":u.module,"actualOriginalSourceSha256":u.sha,"actualOriginalCallerDirectNameBindingStillRequiresReview":true})});}}
 out.into_values().collect()
}
#[derive(Clone)]struct Abi{signature:String,input:String,proof:Value}
fn positional(f:&Value)->Vec<String>{["posonlyargs","args"].iter().flat_map(|key|rows(&f["args"],key).iter()).filter_map(|a|a["arg"].as_str().map(str::to_owned)).collect()}
fn existing_abi(f:&Value,m:&Mechanism,calls:&[Call])->Option<Abi>{
 let pos=positional(f);let posonly=rows(&f["args"],"posonlyargs").len();let kw=rows(&f["args"],"kwonlyargs").iter().map(|a|a["arg"].as_str().map(str::to_owned)).collect::<Option<Vec<_>>>()?;
 let formals=pos.iter().chain(&kw).cloned().collect::<BTreeSet<_>>();if formals.len()!=pos.len()+kw.len()||!formals.iter().all(|n|ident(n)){return None;}
 let annotations=["posonlyargs","args","kwonlyargs"].iter().flat_map(|key|rows(&f["args"],key).iter()).filter_map(|a|Some((a["arg"].as_str()?.to_owned(),source_projection::python_annotation(&a["annotation"],0)?))).collect::<BTreeMap<_,_>>();
 let mut defaults=BTreeMap::new();let dp=rows(&f["args"],"defaults");if dp.len()>pos.len(){return None;}for(n,v)in pos.iter().rev().take(dp.len()).rev().zip(dp){defaults.insert(n.clone(),shape_of(v,&BTreeMap::new()));}for(n,v)in kw.iter().zip(rows(&f["args"],"kw_defaults")){if !v.is_null(){defaults.insert(n.clone(),shape_of(v,&BTreeMap::new()));}}
 if source_projection::python_annotation(&f["returns"],0).is_some_and(|s|!compatible(&m.output,&s)){return None;}
 let direct=m.input["kind"]=="record"&&m.input["fields"].as_object().is_some_and(|o|o.keys().cloned().collect::<BTreeSet<_>>()==formals);
 let root_binding=!direct&&formals.len()==1;
 if !direct&&!root_binding{return None;}let root_name=formals.first().cloned();
 let expected=|n:&str|if direct{m.input["fields"].get(n).cloned()}else if root_name.as_deref()==Some(n){Some(m.input.clone())}else{None};
 for(n,shape)in &annotations{if !compatible(shape,&expected(n)?){return None;}}
 let mut root_structure_evidence=root_name.as_ref().and_then(|r|annotations.get(r)).is_some_and(|t|t["kind"]!="any"&&compatible(t,&m.input));
 for call in calls{if call.result.as_ref().is_some_and(|s|!compatible(&m.output,s))||call.args.len()>pos.len(){return None;}let mut bound=BTreeSet::new();
  for(i,(_,shape))in call.args.iter().enumerate(){let n=&pos[i];if shape.as_ref().is_some_and(|s|!compatible(s,&expected(n).unwrap_or(Value::Null))){return None;}if root_binding&&shape.as_ref().is_some_and(|s|compatible(s,&m.input)&&s["kind"]!="any"){root_structure_evidence=true;}bound.insert(n.clone());}
  for(n,shape)in &call.keywords{if !formals.contains(n)||pos.iter().take(posonly).any(|p|p==n)||!bound.insert(n.clone())||shape.as_ref().is_some_and(|s|!compatible(s,&expected(n).unwrap_or(Value::Null))){return None;}if root_binding&&shape.as_ref().is_some_and(|s|compatible(s,&m.input)&&s["kind"]!="any"){root_structure_evidence=true;}}
  for missing in formals.difference(&bound){let Some(default)=defaults.get(missing)else{return None;};if default.as_ref().is_none_or(|s|!compatible(s,&expected(missing).unwrap_or(Value::Null))){return None;}}
 }
 if root_binding&&!root_structure_evidence{return None;}
 let input=if direct{format!("{{{}}}",formals.iter().map(|n|format!("{n:?}: {n}")).collect::<Vec<_>>().join(", "))}else{root_name?};
 Some(Abi{signature:String::new(),input,proof:json!({"actualOriginalFormalRoles":formals,"actualOriginalPositionalRoleOrder":pos,"actualOriginalKeywordOnlyRoles":kw,"actualOriginalFormalAnnotations":annotations,"actualOriginalDefaultsRetained":true,"actualOriginalReturnAnnotation":f["returns"],"actualExactNamedRoleBinding":direct,"actualOriginalWholeRecordOrScalarParameterBinding":root_binding,"actualOriginalConsumerEvidence":calls.iter().map(|r|&r.evidence).collect::<Vec<_>>(),"actualOriginalSurfaceSignaturePreserved":true})})
}
fn missing_abis(m:&Mechanism,calls:&[Call],b:&mut Budget,c:&AtomicBool)->R<(Vec<Abi>,bool)>{
 if calls.is_empty()||calls.iter().any(|r|r.result.as_ref().is_some_and(|s|!compatible(&m.output,s))){return Ok((vec![],true));}
 if m.input["kind"]!="record"{let mut names=BTreeSet::new();for call in calls{if call.args.len()+call.keywords.len()!=1{return Ok((vec![],true));}if let Some((_,shape))=call.args.first(){if shape.as_ref().is_some_and(|s|!compatible(s,&m.input)){return Ok((vec![],true));}}else if let Some((n,s))=call.keywords.first_key_value(){names.insert(n.clone());if s.as_ref().is_some_and(|s|!compatible(s,&m.input)){return Ok((vec![],true));}}}if names.len()>1{return Ok((vec![],true));}let name=names.pop_first().unwrap_or_else(||"argument".into());return Ok((vec![Abi{signature:name.clone(),input:name,proof:json!({"actualOriginalMissingScalarCallableOneArgument":true,"actualOriginalConsumerEvidence":calls.iter().map(|r|&r.evidence).collect::<Vec<_>>()})}],true));}
 let mut whole_record=Vec::<Abi>::new();let mut root_names=BTreeSet::new();let mut root_shape_witness=false;let mut root_possible=true;
 for call in calls{if call.args.len()+call.keywords.len()!=1{root_possible=false;break;}let shape=if let Some((_,shape))=call.args.first(){shape.as_ref()}else if let Some((name,shape))=call.keywords.first_key_value(){root_names.insert(name.clone());shape.as_ref()}else{None};
  if let Some(shape)=shape{if !compatible(shape,&m.input)||shape["kind"]!="record"{root_possible=false;break;}let observed=shape["fields"].as_object().is_some_and(|fs|!fs.is_empty()&&m.input["fields"].as_object().is_some_and(|want|want.keys().filter(|n|!source_projection::record_field_optional(&m.input,n)).all(|n|fs.contains_key(n))));root_shape_witness|=observed;}
 }
 if root_possible&&root_shape_witness&&root_names.len()<=1{let formal=root_names.pop_first().unwrap_or_else(||"argument".into());whole_record.push(Abi{signature:formal.clone(),input:formal,proof:json!({"actualOriginalMissingWholeRecordCallableAbi":true,"actualOriginalCallerRecordFieldWitness":true,"actualOriginalConsumerEvidence":calls.iter().map(|r|&r.evidence).collect::<Vec<_>>()})});}
 let Some(fields)=m.input["fields"].as_object()else{return Ok((whole_record,true));};if !fields.keys().all(|n|ident(n))||calls.iter().any(|r|r.args.len()+r.keywords.len()!=fields.len()||r.keywords.iter().any(|(n,s)|fields.get(n).is_none_or(|expected|s.as_ref().is_some_and(|s|!compatible(s,expected))))){return Ok((whole_record,true));}
 let extent=calls.iter().map(|r|r.args.len()).max().unwrap_or(0);let mut possible=vec![fields.keys().cloned().collect::<BTreeSet<_>>();extent];
 for call in calls{stop(c)?;b.spend(1,1)?;for(i,(lexical,shape))in call.args.iter().enumerate(){let named=lexical.as_ref().filter(|n|fields.contains_key(*n));possible[i].retain(|n|!call.keywords.contains_key(n)&&named.is_none_or(|wanted|wanted==n)&&shape.as_ref().is_none_or(|s|compatible(s,&fields[n])));}}
 if possible.iter().any(BTreeSet::is_empty){return Ok((whole_record,true));}
 let mut frontier=vec![Vec::<String>::new()];let mut solutions=whole_record;let mut exhaustive=true;
 while let Some(prefix)=frontier.pop(){stop(c)?;if b.spend(1,1).is_err(){exhaustive=false;break;}if prefix.len()==extent{
  let used=prefix.iter().cloned().collect::<BTreeSet<_>>();let remainder=fields.keys().filter(|n|!used.contains(*n)).cloned().collect::<Vec<_>>();
  let mut signature=prefix.clone();if !remainder.is_empty(){signature.push("*".into());signature.extend(remainder.iter().cloned());}
  // A named-only unobserved positional ordering is not invented. Preserve
  // all actual source caller positions; remaining roles remain keyword-only.
  let input=format!("{{{}}}",fields.keys().map(|n|format!("{n:?}: {n}")).collect::<Vec<_>>().join(", "));
  solutions.push(Abi{signature:signature.join(", "),input,proof:json!({"actualDerivedMissingOriginalFormalRoles":fields,"actualExactOriginalPositionalRoleOrder":prefix,"actualOriginalKeywordOnlyRoles":remainder,"actualOriginalConsumerEvidence":calls.iter().map(|r|&r.evidence).collect::<Vec<_>>(),"actualOriginalCandidateRoleOrderSourceHypotheses":possible})});
  if (solutions.len()as u64).saturating_mul(512)>b.memory_limit()/8{exhaustive=false;break;}
 }else{for next in possible[prefix.len()].iter().rev().filter(|n|!prefix.contains(*n)){let mut p=prefix.clone();p.push(next.clone());frontier.push(p);}}}
 Ok((solutions,exhaustive))
}
fn py_string(s:&str)->String{serde_json::to_string(s).unwrap_or_else(|_|"\"\"".into())}
fn guard(s:&Value,v:&str,depth:usize)->Option<String>{
 let check=match s["kind"].as_str()?{
 "any"=>"True".into(),"null"=>format!("{v} is None"),"boolean"=>format!("type({v}) is bool"),"string"=>format!("type({v}) is str"),"number"=>format!("(type({v}) is int or (type({v}) is float and _control_math.isfinite({v})))"),
 "integer"=>format!("type({v}) is int and {} <= {v} <= {}",s["minimum"].as_i64().unwrap_or(i64::MIN),s["maximum"].as_i64().unwrap_or(i64::MAX)),
 "unsignedInteger"=>format!("type({v}) is int and {} <= {v} <= {}",s["minimum"].as_u64().unwrap_or(0),s["maximum"].as_u64().unwrap_or(u64::MAX)),
 "array"=>{let item=format!("_control_item_{depth}");let length=s["length"].as_u64().map(|n|format!(" and len({v}) == {n}")).unwrap_or_default();format!("type({v}) is list{length} and all({} for {item} in {v})",guard(&s["items"],&item,depth+1)?)},
 "record"=>{let fields=s["fields"].as_object()?;let mut clauses=vec![format!("type({v}) is dict")];if s["additional"]==false{clauses.push(format!("set({v}).issubset({{{}}})",fields.keys().map(|k|py_string(k)).collect::<Vec<_>>().join(", ")));}
  for(name,shape)in fields{let key=py_string(name);let member=format!("{v}[{key}]");let sub=guard(shape,&member,depth+1)?;clauses.push(if source_projection::record_field_optional(s,name){format!("({key} not in {v} or {sub})")}else{format!("{key} in {v} and {sub}")});}clauses.join(" and ")},
 "union"=>rows(s,"options").iter().map(|shape|guard(shape,v,depth+1)).collect::<Option<Vec<_>>>()?.join(" or "),_=>return None};
 Some(format!("({check})"))
}
fn native_source(p:&Value)->R<String>{
 if let Ok(source)=control_source_compiler::plain_python_lowering::lower(&NativeSourceHost,p,&BTreeMap::new(),"",""){return Ok(source);}
 // Same generalized native source compiler as ordinary program emission.
 // Link full native input as one lexical value without a special problem ABI.
 let(functions,entry)=mechanism_linker::link(p,"original-repository-feature-input")?;
 let wrapper=program(json!({"op":"call","name":entry,"args":[{"op":"input","path":"/argument"}]}),&functions);
 let(expr,prelude)=python_backend::compile("",&json!({"parameters":["argument"]}),&wrapper)?;
 Ok(format!("{prelude}\ndef run(argument):\n    return {expr}\n"))
}
#[derive(Clone)]struct Draft{path:String,start:usize,end:usize,old:String,replacement:String,new_path:String,new_module:String,generated:String,ids:BTreeSet<u64>,proof:Value}
fn materialize(units:&[Unit],target:&Target,m:&Mechanism,abi:&Abi,snapshot:&Value,b:&mut Budget)->R<Option<Draft>>{
 let u=&units[target.unit];let pin=digest("control.original-repository-graph-attachment",&json!({"originalOwner":u.sha,"symbol":target.symbol,"input":m.input,"output":m.output,"program":m.program,"originalAbi":abi.proof}))?;
 let leaf=format!("control_acquired_feature_{}",&pin[..20]);let dir=u.path.rsplit_once('/').map(|r|r.0).unwrap_or("");let package=if u.path=="__init__.py"||u.path.ends_with("/__init__.py"){u.module.as_str()}else{u.module.rsplit_once('.').map(|r|r.0).unwrap_or("")};let new_module=if package.is_empty(){leaf.clone()}else{format!("{package}.{leaf}")};let new_path=if dir.is_empty(){format!("{leaf}.py")}else{format!("{dir}/{leaf}.py")};
 if !allowed(&new_path)||rows(snapshot,"files").iter().any(|r|r["path"]==new_path||r["module"]==new_module)||units.iter().any(|x|x.module==new_module)||u.source.contains(&leaf){return Ok(None);}
 let (Some(input_guard),Some(output_guard))=(guard(&m.input,"argument",0),guard(&m.output,"result",0))else{return Ok(None);};
 let mut generated=match native_source(&m.program){Ok(v)=>v,Err(_)=>return Ok(None)};generated.push_str(&format!("\ndef checked(argument):\n    import math as _control_math\n    if not {input_guard}:\n        raise ValueError(\"Input outside acquired original source contract\")\n    result = run(argument)\n    if not {output_guard}:\n        raise ValueError(\"Acquired computation did not meet its declared result boundary\")\n    return result\n"));
 if python_syntax::module(&generated,b.memory_limit()/8).is_err(){return Ok(None);}
 let alias=format!("_control_feature_{}",&pin[..12]);if u.source.contains(&alias){return Ok(None);}let call=format!("from {new_module} import checked as {alias}\n{{indent}}return {alias}({})",abi.input);
 let (start,end,replacement)=if let Some(f)=&target.definition{let Some((a,z,indent))=stub_body(u,f)else{return Ok(None);};(a,z,call.replace("{indent}",&indent))}else{let body=call.replace("{indent}","    ");(u.source.len(),u.source.len(),format!("\n\ndef {}({}):\n    {body}\n",target.symbol,abi.signature))};
 let old=u.source.get(start..end).ok_or("E_INTEGRITY: exact original feature attachment source extent")?.to_owned();
 let mut after=u.source.to_owned();after.replace_range(start..end,&replacement);if python_syntax::module(&after,b.memory_limit()/8).is_err(){return Ok(None);}
 let proof=json!({"nativeStaticComponentEntry":new_module,"actualMechanism":{"actualFrozenNewNativeProgramDigest":digest("control.target-source-program",&m.program)?,"actualFrozenOriginalGraphNativeProgram":m.program,"actualOriginalSourceMechanismLineage":m.lineage,"actualNativeSourceLoweringOnly":true},"originalRequirementIds":m.ids,"actualOriginalTarget":{"path":u.path,"module":u.module,"symbol":target.symbol,"sourceSha256":u.sha,"actualOriginalSourceRoleEvidence":target.evidence},"actualOriginalSourceDefinedAbi":abi.proof,"actualMissingSourceDeclarationInvented":target.definition.is_none(),"actualOriginalExistingPlaceholderBodyReplaced":target.definition.is_some(),"actualOriginalUnrelatedSourceBodyPreserved":true,"actualSourceCandidateInputInterface":m.input,"actualSourceCandidateOutputInterface":m.output,"actualIndependentSourceBehaviorEstablished":false,"actualOriginalCompilerBindingEstablished":false});
 Ok(Some(Draft{path:u.path.into(),start,end,old,replacement,new_path,new_module,generated,ids:m.ids.clone(),proof}))
}
fn conflict(a:&Draft,z:&Draft)->bool{
 if a.new_path==z.new_path{return true;}if a.path!=z.path{return false;}if a.start==a.end&&z.start==z.end&&a.start==z.start{return a.proof["actualOriginalTarget"]["symbol"]==z.proof["actualOriginalTarget"]["symbol"];}
 a.start==z.start&&a.end==z.end||a.start<z.end&&z.start<a.end||a.start==a.end&&z.start<a.start&&a.start<z.end||z.start==z.end&&a.start<z.start&&z.start<a.end
}
fn assemble(snapshot:&Value,drafts:&[Draft],graph:&Value,objective:&str,route:&Value,b:&mut Budget,c:&AtomicBool)->R<Option<Value>>{
 if drafts.is_empty(){return Ok(None);}let mut groups=BTreeMap::<String,Vec<&Draft>>::new();for draft in drafts{groups.entry(draft.path.clone()).or_default().push(draft);}let original=source_port_inventory::manifest(snapshot)?;let mut candidate=snapshot.clone();let mut edits=vec![];
 for(path,mut rows)in groups{stop(c)?;b.spend(1,1)?;let row=candidate["files"].as_array_mut().ok_or("E_SCOPE: original exact repository source inventory")?.iter_mut().find(|r|r["path"]==path).ok_or("E_INTEGRITY: original feature attachment source missing")?;let before=row["source"].as_str().ok_or("E_SCOPE: exact source owner bytes")?.to_owned();let mut after=before.clone();rows.sort_by_key(|r|(std::cmp::Reverse((r.start,r.end)),r.new_module.clone()));let mut previous=before.len();for draft in rows{if draft.proof["actualOriginalTarget"]["sourceSha256"]!=hash(&before){return Err("E_INTEGRITY: original feature target source revision changed".into());}if draft.end>previous||before.get(draft.start..draft.end)!=Some(draft.old.as_str()){return Err("E_INTEGRITY: original feature attachment source overlaps or preimage changed".into());}after.replace_range(draft.start..draft.end,&draft.replacement);previous=draft.start;}
 if python_syntax::module(&after,b.memory_limit()/8).is_err(){return Ok(None);}row["source"]=json!(after);row["sha256"]=json!(hash(&after));if let Some(o)=row.as_object_mut(){o.remove("ast");o.remove("syntax");}
 edits.push(json!({"path":path,"beforeSource":before,"beforeSha256":hash(&before),"afterSource":after,"afterSha256":hash(&after)}));}
 for d in drafts{stop(c)?;candidate["files"].as_array_mut().unwrap().push(json!({"path":d.new_path,"module":d.new_module,"source":d.generated,"sha256":hash(&d.generated)}));edits.push(json!({"path":d.new_path,"beforeSource":null,"beforeSha256":null,"afterSource":d.generated,"afterSha256":hash(&d.generated)}));}
 let manifest=source_port_inventory::manifest(&candidate)?;let pin=digest("control.original-graph-feature-source-transaction",&json!({"original":original,"candidate":manifest,"edits":edits,"mechanisms":drafts.iter().map(|d|&d.proof).collect::<Vec<_>>()}))?;candidate["revision"]=json!(format!("isolated-original-graph-feature:{pin}"));
 let state_assessment=state_attachment::assessment(drafts);let covered=drafts.iter().flat_map(|d|d.ids.iter().copied()).collect::<BTreeSet<_>>();let mut unresolved=rows(&graph["body"],"originalRequirementNodes").iter().filter(|r|r["sourceClauseId"].as_u64().is_none_or(|id|!covered.contains(&id))).map(|r|json!({"actualOriginalRequirement":r["sourceClauseId"],"actualExactOriginalPredicate":r["originalPredicate"],"actualOriginalRequirementScopeUnresolved":true})).collect::<Vec<_>>();
 if state_assessment.as_array().is_some_and(|r|!r.is_empty()){unresolved.push(json!({"actualOriginalStateOwnerPersistenceAndCompleteHistoryUnresolved":true,"actualOriginalTransitionAssessmentSourceDigest":hash(&state_assessment.to_string())}));}
 let proposal=json!({"schema":"asterion.control.original-native-graph-repository-feature/1","state":"native-original-graph-multi-source-feature-candidate-unverified","originalObjective":objective,"targetLanguage":"python","candidateSnapshot":candidate,"actualSourceTransaction":{"originalSourceManifest":original,"candidateSourceManifest":manifest,"sourceEdits":edits,"originalRepositoryWritten":false},"frozenCandidateDigest":pin,"actualOriginalRequirementGraphDigest":graph["digest"],"actualOriginalNativeFeatureRoute":route["route"],"actualOriginalAttachedFeatureMechanisms":drafts.iter().map(|d|&d.proof).collect::<Vec<_>>(),"actualOriginalAttachedStateTransitionHistoryAssessmentPlan":state_assessment,"actualOriginalUnresolvedRequirementsPreserved":unresolved,"actualOriginalSourcePreimagesVerified":true,"actualGeneratedExecutableMechanismCount":drafts.len(),"actualOrdinaryOriginalRepositorySourceIntegrationProposed":true,"actualOriginalSourceModified":false,"actualIndependentOriginalMeaningEstablished":false,"actualOriginalWholeObjectiveFulfillmentEstablished":false,"actualCandidateCompilerExecutionEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 b.memory(&proposal)?;Ok(Some(proposal))
}
pub(super) fn propose(q:&Value,objective:&str,graph:&Value,architecture:&Value,routes:&[Value],b:&mut Budget,c:&AtomicBool)->R<(Vec<Value>,Value)>{
 let snapshot=&q["snapshot"];if graph["body"]["originalObjectiveSha256"]!=hash(objective)||graph["digest"]!=hash(&graph["body"].to_string()){return Err("E_INTEGRITY: exact original feature requirement graph changed".into());}
 if !rows(snapshot,"files").iter().any(|r|r["path"].as_str().is_some_and(allowed)){return Ok((vec![],Value::Null));}
 let mut portfolios=vec![];let mut unresolved=vec![];
 for route in routes{stop(c)?;let mut m=mechanisms(route,graph,objective);
  if route["result"]["actualOriginalMultiStateContractArchitecture"].is_object()&&!route_portfolio::failure(&route["result"])&&route["result"]["externalEffectsAuthorized"]==false&&route["result"]["publicationAuthorized"]==false&&route["result"]["productionActivationAuthorized"]==false{
   match b.investigation_slice(4){Ok(mut child)=>{let actual=state_attachment::components(route,graph,objective,&mut child,c);b.settle_investigation(&child)?;let(components,pending)=actual?;m.extend(components);if !pending.is_null(){unresolved.push(pending);}},Err(e)=>unresolved.push(json!({"actualOriginalStateTransitionAttachmentResourceRenewal":e}))}
  }portfolios.push(m);
 }
 if portfolios.iter().all(Vec::is_empty){return Ok((vec![],if unresolved.is_empty(){Value::Null}else{json!({"actualOriginalSourceGraphFeatureAttachmentUnresolved":unresolved})}));}
 let roles=&architecture["actualOriginalGoalStaticArchitecture"]["originalSourceRoleArchitecture"];let (units,rejected)=units(snapshot,b,c)?;let mut candidates=BTreeMap::<String,Value>::new();
 for(route,mechanisms)in routes.iter().zip(portfolios){let mut groups=Vec::<Vec<Draft>>::new();let mut whole=vec![];
  for m in mechanisms{stop(c)?;let matches=targets(&units,&m,graph,objective,roles);let mut drafts=vec![];
   for target in matches{let unit=&units[target.unit];let(calls,unknown)=call_sites(&units,&unit.module,&target.symbol,m.lineage["actualOriginalStateTransitionAttachment"]==true,b,c)?;
    let uncertain_inventory=rejected.iter().filter(|r|rows(snapshot,"files").iter().find(|f|f["path"]==r["path"]).and_then(|f|f["source"].as_str()).is_some_and(|s|s.contains(&target.symbol)||s.contains(&unit.module))).collect::<Vec<_>>();if !unknown.is_empty()||!uncertain_inventory.is_empty()||!state_attachment::envelope_supported(&m,&calls){unresolved.push(json!({"actualOriginalRequirementIds":m.ids,"path":unit.path,"symbol":target.symbol,"actualUnresolvedSourceCallableBinding":unknown,"actualSourceInventoryUnresolved":uncertain_inventory,"actualOriginalStateOutcomeConsumerContractUnresolved":!state_attachment::envelope_supported(&m,&calls)}));continue;}
    let (abis,exhaustive)=if let Some(f)=&target.definition{(existing_abi(f,&m,&calls).or_else(||state_attachment::nested_existing_abi(f,&m,&calls)).into_iter().collect::<Vec<_>>(),true)}else{let(mut direct,first_complete)=missing_abis(&m,&calls,b,c)?;let(nested,second_complete)=state_attachment::nested_missing_abis(&m,&calls,b,c)?;direct.extend(nested);(direct,first_complete&&second_complete)};
    if !exhaustive||abis.is_empty(){unresolved.push(json!({"actualOriginalRequirementIds":m.ids,"path":unit.path,"symbol":target.symbol,"actualOriginalSourceAbiHypotheses":abis.iter().map(|a|&a.proof).collect::<Vec<_>>(),"actualOriginalCallerAbiUnresolved":true,"actualOriginalSourceAbiSearchComplete":exhaustive}));continue;}
    for abi in abis{if let Some(draft)=materialize(&units,&target,&m,&abi,snapshot,b)?{drafts.push(draft);}}
   }
   if drafts.is_empty(){unresolved.push(json!({"actualOriginalRequirementIds":m.ids,"actualOriginalMechanismLineage":m.lineage,"actualExactOriginalCallableAttachmentUnresolved":true}));continue;}
   if m.lineage["actualWholeScopeAlternative"]==true{whole.extend(drafts);}else{groups.push(drafts);}
  }
  // Whole-program attachment and separately source-scoped component
  // attachments are deliberate alternatives, not duplicated computation.
  for draft in whole{if let Some(candidate)=assemble(snapshot,&[draft],graph,objective,route,b,c)?{candidates.entry(nonempty(&candidate,"frozenCandidateDigest")?).or_insert(candidate);}}
  let mut agenda=vec![(0usize,Vec::<(usize,usize)>::new())];while let Some((at,prefix))=agenda.pop(){stop(c)?;if b.spend(1,1).is_err(){unresolved.push(json!({"actualOriginalFeatureAttachmentAlternativeSearchRequiresRenewal":true,"actualOriginalOmittedSearchStateCount":agenda.len().saturating_add(1),"actualEarlierSourceTransactionsRetained":true}));break;}
   if at==groups.len(){
    if groups.iter().enumerate().any(|(i,g)|!prefix.iter().any(|(owner,_)|*owner==i)&&g.iter().any(|d|!prefix.iter().any(|(a,z)|conflict(&groups[*a][*z],d)))){continue;}
    let selected=prefix.iter().map(|(i,j)|groups[*i][*j].clone()).collect::<Vec<_>>();match assemble(snapshot,&selected,graph,objective,route,b,c){Ok(Some(candidate))=>{let pin=nonempty(&candidate,"frozenCandidateDigest")?;if b.memory(&json!({"retained":candidates.values().collect::<Vec<_>>(),"next":candidate})).is_err(){unresolved.push(json!({"actualOriginalFeatureSourceAlternativesRequireRenewedMemory":true,"actualEarlierSourceTransactionsRetained":true}));break;}candidates.entry(pin).or_insert(candidate);},Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{unresolved.push(json!({"actualOriginalFeatureSourceTransactionRequiresRenewal":e,"actualEarlierSourceTransactionsRetained":true}));break;},Err(e)=>return Err(e)}continue;}
   agenda.push((at+1,prefix.clone()));for(j,draft)in groups[at].iter().enumerate().rev().filter(|(_,d)|!prefix.iter().any(|(i,j)|conflict(&groups[*i][*j],d))){let mut next=prefix.clone();next.push((at,j));agenda.push((at+1,next));}
  }
 }
 Ok((candidates.into_values().collect(),json!({"actualOriginalSourceGraphFeatureAttachmentUnresolved":unresolved,"actualOriginalSourceUnitInventoryUnresolved":rejected,"actualGeneratedOriginalSourceMechanismBehaviorUnverified":true,"actualOriginalStandaloneProjectTemplateNotUsedToAttach":true})))
}
