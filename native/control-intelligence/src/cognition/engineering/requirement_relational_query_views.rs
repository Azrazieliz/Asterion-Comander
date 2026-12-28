//! Compose independently derived analytical/view computations with the
//! original inferred persistent entity schema and actual mutation history.
//! Views run against immutable revision snapshots and cannot enter the
//! mutation/receipt dispatcher. Named intermediate views are true typed
//! source dependencies; no separate domain-specific report engine is used.
use super::*;
use super::super::requirement_quantified_query_invention as query;
type Fields=BTreeMap<String,Value>;
#[derive(Clone)]
struct Declaration{name:String,arguments:Fields,span:(usize,usize),language:Option<String>,expression:String}
struct View{declaration:Declaration,fragment:query::Fragment,tables:BTreeMap<String,String>,dependencies:BTreeSet<String>,native_name:String}
pub(super) struct ViewSystem{views:Vec<View>,program:Value,contract:Value,samples:BTreeMap<String,Vec<(Value,Value)>>,input:Value,output:Value}
pub(super) fn is_clause(row:&Text)->bool{row.tokens.first().is_some_and(|t|matches!(t.word.as_str(),"query"|"view")||t.word=="report"&&row.tokens.iter().any(|t|t.word=="="))}
pub(super) fn requested(objective:&str)->bool{clauses(objective).iter().any(is_clause)}
pub(super) fn mutation_objective(objective:&str)->String{let mut start=0;let mut result=String::new();for row in clauses(objective).iter().filter(|r|is_clause(r)){result.push_str(&objective[start..row.span.0]);start=row.span.1;}result.push_str(&objective[start..]);result}
fn parse(row:&Text,objective:&str,catalog:&[Owned])->R<Declaration>{
 let text=objective.get(row.span.0..row.span.1).ok_or("E_INTEGRITY: original view source span missing")?.trim();
 let (_,tail)=text.split_once(char::is_whitespace).ok_or("Original named view missing declaration")?;
 let(head,expression)=tail.split_once('=').ok_or("Original named view has no derived expression")?;let mut head=head.trim();let mut language=None;
 if let Some((before,target))=head.rsplit_once(" in "){language=Some(super::super::super::source_backends::canonical(target.trim()).ok_or("Unresolved original view target language")?.to_owned());head=before.trim();}
 let(name,arguments)=if let Some((name,rest))=head.split_once('('){
  let params=rest.trim_end().strip_suffix(')').ok_or("Unclosed named original view formal roles")?;
  (name.trim(),query::parameter_fields(params,catalog)?)
 }else{(head,Fields::new())};
 if !ident(name)||expression.trim().is_empty(){return Err("Original named view identity or expression unresolved".into());}
 Ok(Declaration{name:name.into(),arguments,span:row.span,language,expression:expression.trim().into()})
}
fn aliases(a:&Architecture)->R<BTreeMap<String,String>>{
 let mut result=BTreeMap::new();for entity in a.entities.keys(){
  let plural=if let Some(prefix)=entity.strip_suffix('y'){format!("{prefix}ies")}else if entity.ends_with('s'){format!("{entity}es")}else{format!("{entity}s")};
  for alias in [entity.clone(),plural]{if result.get(&alias).is_some_and(|old|old!=entity){return Err("Original persistent table names have ambiguous singular/plural query identity".into());}result.insert(alias,entity.clone());}
 }Ok(result)
}
fn input_shape(a:&Architecture,d:&Declaration)->Value{object_shape(&BTreeMap::from([("data".into(),entity_state_shape(&a.entities)),("arguments".into(),object_shape(&d.arguments))]))}
fn native_name(objective:&str,name:&str)->String{format!("native_relational_view_{}",&hash(&format!("{objective}:{name}"))[..16])}
fn derive(objective:&str,a:&Architecture,catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->R<Vec<View>>{
 let aliases=aliases(a)?;let state=entity_state_shape(&a.entities);let mut base=Fields::new();for(alias,table)in &aliases{base.insert(alias.clone(),state["fields"][table].clone());}
 let mut declarations=vec![];let mut names=BTreeSet::new();for row in clauses(objective).iter().filter(|r|is_clause(r)){
  let d=parse(row,objective,catalog)?;if base.contains_key(&d.name)||a.operations.contains_key(&d.name)||!names.insert(d.name.clone()){return Err("Original named view conflicts with a persistent entity/operation/view identity".into());}
  if d.arguments.keys().any(|k|base.contains_key(k)){return Err("Original view formal shadows an actual persistent table role".into());}declarations.push(d);
 }
 let mut prior=BTreeMap::<String,Value>::new();let mut pending=declarations;let mut views=vec![];let mut unresolved=BTreeMap::<String,String>::new();
 while !pending.is_empty(){let mut next=vec![];let mut progress=false;for declaration in pending{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native original relational view derivation".into());}b.spend(1,1)?;
  let mut known=base.clone();known.extend(prior.clone());known.extend(declaration.arguments.clone());
  if declaration.arguments.keys().any(|k|prior.contains_key(k)){return Err("Original view argument shadows an actual derived view dependency".into());}
  match query::fragment(&declaration.expression,catalog,&known){
   Ok(fragment)=>{
    let mut tables=BTreeMap::new();let mut dependencies=BTreeSet::new();
    for(name,t)in &fragment.inputs{
     if let Some(table)=aliases.get(name){if state["fields"][table]!=*t{return Err("E_INTEGRITY: original persistent view input shape changed".into());}tables.insert(name.clone(),table.clone());}
     else if let Some(actual)=prior.get(name){if actual!=t{return Err("E_INTEGRITY: original derived view dependency shape changed".into());}dependencies.insert(name.clone());}
     else if declaration.arguments.get(name)!=Some(t){return Err("E_INTEGRITY: original view input role has no actual table, dependency or formal".into());}
    }
    if tables.is_empty()&&dependencies.is_empty(){return Err("Original named relational view does not read actual persistent state".into());}
    if declaration.arguments.keys().any(|k|!fragment.inputs.contains_key(k)){return Err("Original named view includes an unused declared formal".into());}
    if declaration.arguments.is_empty(){prior.insert(declaration.name.clone(),fragment.output.clone());}
    unresolved.remove(&declaration.name);let native_name=native_name(objective,&declaration.name);views.push(View{declaration,fragment,tables,dependencies,native_name});progress=true;
   },
   Err(e)=>{unresolved.insert(declaration.name.clone(),e);next.push(declaration);}
  }
 }if !progress{return Err(format!("Original relational view expression, typed table role, parameter or dependency remains unresolved: {unresolved:?}"));}pending=next;}
 Ok(views)
}
fn compile_views(views:&[View],a:&Architecture,objective:&str)->R<Value>{
 let mut functions=BTreeMap::new();let ids=views.iter().map(|r|(r.declaration.name.clone(),r.native_name.clone())).collect::<BTreeMap<_,_>>();
 for view in views{
  let(f,entry)=mechanism_linker::link(&view.fragment.program,&format!("derived-relational-view:{}:{}",hash(objective),view.declaration.name))?;
  for(n,v)in f{if functions.insert(n,v).is_some(){return Err("E_INTEGRITY: derived relational view native namespace conflict".into());}}
  let value=v("original_view_argument");let data=field(value.clone(),"data");let args=field(value,"arguments");let mut inputs=vec![];
  for key in view.fragment.inputs.keys(){
   let item=if let Some(table)=view.tables.get(key){field(data.clone(),table)}
   else if view.dependencies.contains(key){let dep=ids.get(key).ok_or("E_INTEGRITY: original view dependency not linked")?;call(dep,vec![rec(vec![("data",data.clone()),("arguments",val(json!({})))])])}
   else{field(args.clone(),key)};
   inputs.push((key.clone(),item));
  }
  let body=call(&entry,vec![record(inputs)]);let admitted=shape_check(&object_shape(&view.declaration.arguments),args,&format!("{}_view_arguments",view.native_name));
  let body=json!({"op":"assert","condition":admitted,"value":body,"code":"E_ORIGINAL_RELATIONAL_VIEW_ARGUMENTS"});
  functions.insert(view.native_name.clone(),json!({"parameters":["original_view_argument"],"body":body}));
 }
 let data=inp("/data");let arguments=inp("/arguments");let choice=inp("/view");let mut result=json!({"op":"assert","condition":val(json!(false)),"value":val(Value::Null),"code":"E_UNKNOWN_ORIGINAL_RELATIONAL_VIEW"});
 for view in views.iter().rev(){let value=call(&view.native_name,vec![rec(vec![("data",data.clone()),("arguments",arguments.clone())])]);result=iff(eq(choice.clone(),val(json!(view.declaration.name))),value,result);}
 let valid=shape_check(&entity_state_shape(&a.entities),data,"original_relational_view_snapshot");let p=program(json!({"op":"assert","condition":valid,"value":result,"code":"E_ORIGINAL_RELATIONAL_VIEW_SNAPSHOT"}),&functions);analysis::pure_closed(&p)?;Ok(p)
}
fn interpret(views:&[View],view:&View,data:&Value,args:&Value,catalog:&[Owned],memo:&mut BTreeMap<String,Value>,b:&mut Budget,c:&AtomicBool)->R<Value>{
 if let Some(existing)=memo.get(&view.declaration.name){return Ok(existing.clone());}
 let mut values=serde_json::Map::new();for name in view.fragment.inputs.keys(){
  let value=if let Some(table)=view.tables.get(name){data.get(table).ok_or("Original view table data missing")?.clone()}
  else if view.dependencies.contains(name){let dep=views.iter().find(|r|r.declaration.name==*name).ok_or("Actual original view dependency missing")?;interpret(views,dep,data,&json!({}),catalog,memo,b,c)?}
  else{args.get(name).ok_or("Original view argument missing")?.clone()};
  values.insert(name.clone(),value);
 }
 let result=query::evaluate(&view.fragment,&Value::Object(values),catalog,b,c)?;memo.insert(view.declaration.name.clone(),result.clone());Ok(result)
}
pub(super) fn acquire(objective:&str,a:&Architecture,fit:&[Fit],catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->R<Option<ViewSystem>>{
 if !requested(objective){return Ok(None);}
 let views=derive(objective,a,catalog,b,c)?;let p=compile_views(&views,a,objective)?;
 let mut witnesses=vec![];let mut samples=BTreeMap::<String,Vec<(Value,Value)>>::new();
 let mut states=vec![];let mut pins=BTreeSet::new();for f in fit.iter().filter(|r|r.expected["status"]=="accepted"){
  for data in [&f.data,&f.expected["data"]]{if pins.insert(data.to_string()){states.push(data.clone());}}
  if states.len()>=8{break;}
 }
 for view in &views{
  let arg_shape=object_shape(&view.declaration.arguments);
  for(i,data)in states.iter().enumerate(){let Some(args)=boundary_value(&arg_shape,i/2,0)else{continue;};
   let mut memo=BTreeMap::new();let expected=match interpret(&views,view,data,&args,catalog,&mut memo,b,c){Ok(x)=>x,Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>continue,Err(e)=>return Err(e)};
   let input=json!({"view":view.declaration.name,"data":data,"arguments":args});let actual=b.run(&p,&input,c)?;if actual["output"]!=expected{return Err("E_INTEGRITY: original read-only relational view differs from separate source-derived expression at actual accepted state".into());}
   samples.entry(view.declaration.name.clone()).or_default().push((json!({"data":data,"arguments":args}),expected.clone()));
   witnesses.push(json!({"actualOriginalView":view.declaration.name,"actualAcceptedOriginalMutationState":data,"arguments":args,"actualSeparateReadOnlySourceExpression":expected,"actualCompiledViewOutput":actual["output"],"matched":true,"actualOriginalStateUnchanged":true,"independentlyAuthoredWholeObjective":false}));
  }
 }
 if views.iter().any(|r|samples.get(&r.declaration.name).is_none_or(|x|x.len()<2)){return Err("Original relational view has not established two accepted source-state interpretation witnesses".into());}
 let mut progression=vec![];
 // Re-evaluate the exact same arguments against actually accepted
 // before/after mutation data. Distinguish state change from changing a
 // view parameter or unrelated generated sample.
 for view in &views{
  let Some(args)=boundary_value(&object_shape(&view.declaration.arguments),0,0)else{continue;};
  for row in fit.iter().filter(|row|row.expected["status"]=="accepted"&&row.expected["data"]!=row.data).take(4){
   let mut before_memo=BTreeMap::new();let mut after_memo=BTreeMap::new();
   let before=interpret(&views,view,&row.data,&args,catalog,&mut before_memo,b,c)?;let after=interpret(&views,view,&row.expected["data"],&args,catalog,&mut after_memo,b,c)?;
   let left=b.run(&p,&json!({"view":view.declaration.name,"data":row.data,"arguments":args}),c)?;let right=b.run(&p,&json!({"view":view.declaration.name,"data":row.expected["data"],"arguments":args}),c)?;
   if left["output"]!=before||right["output"]!=after{return Err("E_INTEGRITY: original accepted mutation/view progression changed source-derived analytical result".into());}
   progression.push(json!({"actualOriginalMutation":row.operation,"actualReadOnlyView":view.declaration.name,"sameViewArguments":args,"actualBeforeViewResult":before,"actualAfterViewResult":after,"actualMutationChangedObservedViewResult":before!=after,"actualCompiledBeforeAndAfterMatched":true}));
  }
 }
 let output=json!({"kind":"union","options":views.iter().map(|r|r.fragment.output.clone()).collect::<Vec<_>>()});
 let input=object_shape(&BTreeMap::from([("view".into(),json!({"kind":"string"})),("data".into(),entity_state_shape(&a.entities)),("arguments".into(),json!({"kind":"any"}))]));
 let report=views.iter().map(|r|json!({"id":r.declaration.name,"title":r.declaration.name.replace('_'," "),"originalSpan":r.declaration.span,"actualOriginalPersistentTableRoles":r.tables,"actualViewDependencyRoles":r.dependencies,"actualTypedArguments":object_shape(&r.declaration.arguments),"actualOutputShape":r.fragment.output,"actualOriginalExpressionMeaning":r.fragment.description,"actualOriginalAcquiredSourceMechanisms":r.fragment.source_rows,"actualExplicitTargetLanguage":r.declaration.language,"actualNativeViewComponent":r.native_name,"actualReadOnly":true})).collect::<Vec<_>>();
 let contract=json!({"schema":"asterion.control.original-relational-read-only-source-views/1","originalObjectiveSha256":hash(objective),"actualViewDispatcherProgramDigest":digest("control.target-source-program",&p)?,"actualOriginalTypedPersistentDataInterface":entity_state_shape(&a.entities),"views":report,"actualAcceptedOriginalMutationStateViewReplays":witnesses,"actualOriginalMutationToViewProgression":progression,"actualMutationToViewStateProgressionEstablished":progression.iter().any(|r|r["actualMutationChangedObservedViewResult"]==true),"actualNativeViewSemanticsEstablished":true,"actualMutationReceiptStateCanChangeByView":false,"actualHostExecutionEstablished":false,"externalEffectsAuthorized":false});
 Ok(Some(ViewSystem{views,program:p,contract,samples,input,output}))
}
pub(super) fn add_source(system:&ViewSystem,objective:&str,a:&Architecture,files:&mut Vec<Value>,language:&Value,b:&mut Budget,c:&AtomicBool)->R<Value>{
 let python_host=language["selectedLanguage"]=="python"||language["selectedLanguage"]=="polyglot-local"&&language["actualCoordinatorLanguage"]=="python";
 if !python_host{return Ok(json!({"actualOriginalRelationalViewHostUnresolved":true,"actualRequestedTargetNotSubstituted":true,"contract":system.contract}));}
 let explicit=system.views.iter().filter_map(|r|r.declaration.language.clone()).collect::<BTreeSet<_>>();
 let mut added=vec![];let mut graph_report=Value::Null;
 let mode=if explicit.iter().any(|l|l!="python"){
  let mut names=vec![];for v in &system.views{names.push((v.native_name.clone(),v.declaration.name.clone(),input_shape(a,&v.declaration),v.fragment.output.clone(),system.samples[&v.declaration.name].clone(),v.declaration.language.clone()));}
  let view_objective=format!("Original relational read-only source views; coordinator in Python; {}",system.views.iter().filter_map(|r|r.declaration.language.as_ref().map(|l|format!("{} in {l}",r.declaration.name))).collect::<Vec<_>>().join("; "));
  let(mut source_files,report)=super::super::super::repository_system_invention::polyglot_owned_component_package_with_targets(&system.program,&names,&system.input,&system.output,None,&view_objective,b,c)?;
  for row in &mut source_files{let path=nonempty(row,"path")?;row["path"]=json!(format!("relational_views/{path}"));}added.extend(source_files);graph_report=report;"polyglot"
 }else{
  let emitted=super::super::super::source_backends::emit(&json!({"program":system.program,"language":"python"}))?;
  let mut row=emitted["generatedFiles"].as_array().and_then(|r|r.first()).cloned().ok_or("E_INTEGRITY: original relational view source backend missing")?;
  if emitted["pythonInputAbi"]!="exact complete native input value"{return Err("E_INTEGRITY: original relational view input ABI changed".into());}
  row["path"]=json!("relational_view_program.py");added.push(row);"python"
 };
 let mut contract=system.contract.clone();contract["actualViewHostMode"]=json!(mode);contract["actualOriginalIndependentViewModules"]=graph_report.clone();
 let pins=added.iter().map(|r|json!({"path":r["path"],"sha256":r["sha256"]})).collect::<Vec<_>>();contract["actualViewModuleSourceManifest"]=json!(pins);
 added.push(file("relational_view_contract.json",contract.to_string()));added.push(file("relational_view_runtime.py",include_str!("relational_view_runtime.py").into()));
 for row in added{replace(files,row);}
 if let Some(plan)=files.iter_mut().find(|r|r["path"]=="relational_application_plan.json"){let mut body:Value=serde_json::from_str(plan["source"].as_str().ok_or("Original relational application plan bytes")?).map_err(|e|e.to_string())?;body["queries"]=contract["views"].clone();*plan=file("relational_application_plan.json",body.to_string());}
 if let Some(readme)=files.iter_mut().find(|r|r["path"]=="README.md"){let mut body=readme["source"].as_str().unwrap_or("").to_owned();body.push_str("\n## Read-only source-derived views\nRun python relational_view_runtime.py --state application.db --view NAME against an explicit persistent path, with exact args JSON on stdin. The original view fields and typed dependencies are in relational_view_contract.json. Query execution uses a single revision snapshot and never commits state or receipts. Browser queries appear under Views.\n");*readme=file("README.md",body);}
 Ok(json!({"actualOriginalReadOnlyViewSourceIntegrated":true,"actualOriginalViewHostMode":mode,"actualOriginalViewContract":contract,"actualOriginalViewNativeProgram":system.program,"actualViewHostExecutionEstablished":false,"actualMutationStateCommitAuthorityPreserved":true}))
}
