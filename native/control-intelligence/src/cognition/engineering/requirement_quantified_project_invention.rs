//! Compose independently derived quantified expression mechanisms into a
//! whole executable project. Every named derivation is parsed using the
//! original typed source/public interfaces plus previously established
//! result shapes. Multiple consumers share an actual computation; no
//! recurrent computation or hidden hardcoded application family is assumed.
use super::*;
use super::requirement_quantified_query_invention as query;
use super::super::finite_domain_program_synthesis as ir;
type R<T>=Result<T,String>;
type Fields=BTreeMap<String,Value>;
#[derive(Clone)]
struct Definition{name:String,span:(usize,usize),language:Option<String>,language_span:Option<(usize,usize)>}
struct Specification{declarations:Vec<(usize,usize)>,definitions:Vec<Definition>,returned:Vec<String>,architecture_spans:Vec<(usize,usize)>}
fn valid_name(s:&str)->bool{s.chars().next().is_some_and(|c|c.is_alphabetic()||c=='_')&&s.chars().all(|c|c.is_alphanumeric()||c=='_')}
fn trim_span(s:&str,mut a:usize,mut z:usize)->(usize,usize){while a<z&&s[a..z].chars().next().is_some_and(char::is_whitespace){a+=s[a..z].chars().next().unwrap().len_utf8();}while a<z&&s[a..z].chars().next_back().is_some_and(char::is_whitespace){z-=s[a..z].chars().next_back().unwrap().len_utf8();}(a,z)}
fn sections(s:&str)->R<Vec<(usize,usize)>>{
 let mut result=vec![];let mut start=0;let mut parens=0i32;let mut quoted=false;let mut escape=false;
 for(i,c)in s.char_indices(){
  if quoted{if escape{escape=false}else if c=='\\'{escape=true}else if c=='"'{quoted=false}continue;}
  match c{'"'=>quoted=true,'('| '['=>parens+=1,')'|']'=>parens-=1,';' if parens==0=>{let(a,z)=trim_span(s,start,i);if a<z{result.push((a,z));}start=i+1;},_=>{}}
  if parens<0{return Err("Unbalanced original project section".into());}
 }
 if quoted||parens!=0{return Err("Incomplete original project expression".into());}
 let(a,z)=trim_span(s,start,s.len());if a<z{result.push((a,z));}Ok(result)
}
fn parse(objective:&str)->R<Specification>{
 let mut declarations=vec![];let mut definitions=vec![];let mut names=BTreeSet::new();let mut returned=None;let mut architecture_spans=vec![];
 for(a,z)in sections(objective)?{let text=&objective[a..z];let (first,remainder)=text.split_once(char::is_whitespace).ok_or("Original project section has no named role")?;
  match first.to_ascii_lowercase().as_str(){
   "input"|"inputs"|"given"=>{if !definitions.is_empty()||returned.is_some(){return Err("Original input declarations must precede derived results".into());}declarations.push((a,z));},
   "define"|"derive"|"compute"=>{if returned.is_some(){return Err("Original project has a definition after its result boundary".into());}let (head,expr)=remainder.split_once('=').ok_or("Original named computation has no explicit defining expression")?;
    let head=head.trim();let parts=head.split_whitespace().collect::<Vec<_>>();let (name,language)=match parts.as_slice(){[name]=>(*name,None),[name,marker,target] if matches!(marker.to_ascii_lowercase().as_str(),"in"|"using"|"language")=>(*name,Some(super::super::source_backends::canonical(target).ok_or("Unresolved original explicit component language")?.to_owned())),_=>return Err("Original named computation language/identity not established".into())};
    if !valid_name(name)||!names.insert(name.to_owned()){return Err("Conflicting original computed role identity".into());}let start=z-expr.len();let(ea,ez)=trim_span(objective,start,z);if ea==ez{return Err("Original computed role has empty requirement expression".into());}
    let language_span=language.as_ref().map(|_|{let offset=a+text.find(head).unwrap_or(0);(offset,offset+head.len())});definitions.push(Definition{name:name.into(),span:(ea,ez),language,language_span});},
   "coordinator"=>{let words=remainder.split_whitespace().collect::<Vec<_>>();if words.len()!=2||!matches!(words[0].to_ascii_lowercase().as_str(),"in"|"using")||super::super::source_backends::canonical(words[1]).is_none(){return Err("Original coordinator language requirement unresolved".into());}architecture_spans.push((a,z));},
   "polyglot"|"cross-language"=>{if !matches!(remainder.trim().to_ascii_lowercase().as_str(),"project"|"application"|"local project"|"local application"|"multi-module project"){return Err("Unknown original multi-language architecture requirement".into());}architecture_spans.push((a,z));},
   "return"|"output"=>{if returned.is_some(){return Err("Competing original project result interfaces".into());}let remainder=remainder.trim().trim_end_matches('.');let list=remainder.split(',').map(str::trim).map(str::to_owned).collect::<Vec<_>>();if list.is_empty()||list.iter().any(|n|!valid_name(n))||list.iter().collect::<BTreeSet<_>>().len()!=list.len(){return Err("Original named result interface unresolved".into());}returned=Some(list);},
   _=>return Err(format!("Unresolved original project connective {first}"))
  }
 }
 if definitions.len()<2{return Err("Original project requires interconnected named computations".into());}
 let returned=returned.ok_or("Original project result interface missing")?;if returned.iter().any(|n|!names.contains(n)){return Err("Original output not linked to any derived result".into());}
 Ok(Specification{declarations,definitions,returned,architecture_spans})
}
pub(super) fn requested(s:&str)->bool{let s=s.to_ascii_lowercase();s.contains(";")&&(s.matches("define ").count()+s.matches("derive ").count()+s.matches("compute ").count()>=2)&&(s.contains("return ")||s.contains("output "))}

struct Stage{definition:Definition,fragment:query::Fragment,dependencies:BTreeSet<String>,external:Fields}
fn derive(objective:&str,spec:&Specification,catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->R<(Vec<Stage>,Fields,Fields)>{
 let mut declarations=String::new();for(a,z)in &spec.declarations{declarations.push_str(&objective[*a..*z]);declarations.push(';');}
 let public=query::schema(&declarations,catalog)?;let mut known=public.clone();
 let declared=spec.definitions.iter().map(|d|d.name.clone()).collect::<BTreeSet<_>>();
 if declared.iter().any(|k|public.contains_key(k)){return Err("Original computed name collides with an actual original input role".into());}
 let mut pending=spec.definitions.clone();let mut stages=vec![];let mut external=Fields::new();let mut computed=Fields::new();let mut diagnostics=BTreeMap::new();
 while !pending.is_empty(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native quantified whole-project composition".into());}
  let mut remaining=vec![];let mut progress=false;
  for definition in pending{
   b.spend(1,1)?;let text=&objective[definition.span.0..definition.span.1];
   match query::fragment(text,catalog,&known){
    Ok(fragment)=>{
     let mut deps=BTreeSet::new();let mut own=Fields::new();
     for(name,t)in &fragment.inputs{if computed.contains_key(name){deps.insert(name.clone());}else if let Some(original)=public.get(name){if original!=t{return Err("E_INTEGRITY: inferred project input representation changed".into());}external.insert(name.clone(),t.clone());own.insert(name.clone(),t.clone());}else{return Err("E_INTEGRITY: unknown successfully parsed query input role".into());}}
     computed.insert(definition.name.clone(),fragment.output.clone());known.insert(definition.name.clone(),fragment.output.clone());diagnostics.remove(&definition.name);stages.push(Stage{definition,fragment,dependencies:deps,external:own});progress=true;
    },
    Err(reason)=>{diagnostics.insert(definition.name.clone(),reason);remaining.push(definition);}
   }
  }
  if !progress{return Err(format!("Original project includes an unresolved expression, type dependency or ungrounded cycle: {diagnostics:?}"));}pending=remaining;
 }
 if stages.iter().all(|r|r.dependencies.is_empty()){return Err("No actual dependency between original named project computations".into());}
 if !stages.iter().any(|r|r.fragment.binding_count>0||!r.fragment.source_rows.is_empty()||r.dependencies.len()>0){return Err("Original project contains no derived interacting computational mechanism".into());}
 // No silently ignored requested computation: all named results must be
 // returned or contribute an actual dependency of a returned computation.
 let mut needed=spec.returned.iter().cloned().collect::<BTreeSet<_>>();
 for stage in stages.iter().rev(){if needed.contains(&stage.definition.name){needed.extend(stage.dependencies.iter().cloned());}}
 if stages.iter().any(|r|!needed.contains(&r.definition.name)){return Err("At least one named original computation is disconnected from the requested interface".into());}
 let output=spec.returned.iter().map(|n|(n.clone(),computed[n].clone())).collect();
 Ok((stages,external,output))
}
fn record(fields:Fields)->Value{json!({"kind":"record","fields":fields,"additional":false})}
fn record_expr(fields:BTreeMap<String,Value>)->Value{json!({"op":"record","fields":fields})}
fn compose(stages:&[Stage],returned:&[String],objective:&str)->R<(Value,BTreeMap<String,String>)>{
 let mut functions=BTreeMap::new();let mut variables=BTreeMap::<String,String>::new();let mut roots=BTreeMap::<String,String>::new();let mut bindings=vec![];
 for(i,s)in stages.iter().enumerate(){let (f,root)=mechanism_linker::link(&s.fragment.program,&format!("quantified-project:{}:{}",hash(objective),s.definition.name))?;
  for(n,v)in f{if functions.insert(n,v).is_some(){return Err("E_INTEGRITY: actual named computation source namespace collision".into());}}
  let mut fields=BTreeMap::new();for key in s.fragment.inputs.keys(){
   let node=if let Some(v)=variables.get(key){ir::v(v)}else if s.external.contains_key(key){json!({"op":"input","path":format!("/{}",esc(key))})}else{return Err("E_INTEGRITY: unresolved actual computation dependency".into());};
   fields.insert(key.clone(),node);
  }
  let var=format!("native_project_stage_{i}");bindings.push(json!({"name":var,"value":ir::call(&root,vec![record_expr(fields)])}));variables.insert(s.definition.name.clone(),var);roots.insert(s.definition.name.clone(),root);
 }
 let fields=returned.iter().map(|n|Ok((n.clone(),ir::v(variables.get(n).ok_or("E_INTEGRITY: unbound project output")?)))).collect::<R<BTreeMap<_,_>>>()?;
 let p=program(json!({"op":"let","bindings":bindings,"body":record_expr(fields)}),&functions);analysis::pure_closed(&p)?;Ok((p,roots))
}
fn reference(stages:&[Stage],returned:&[String],data:&Value,catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->R<(Value,BTreeMap<String,(Value,Value)>)>{
 let mut derived=BTreeMap::<String,Value>::new();let mut witnesses=BTreeMap::new();
 for stage in stages{let mut fields=serde_json::Map::new();for key in stage.fragment.inputs.keys(){
  fields.insert(key.clone(),derived.get(key).or_else(||data.get(key)).ok_or("Original computed/query role missing")?.clone());
 }
 let arguments=Value::Object(fields);let answer=query::evaluate(&stage.fragment,&arguments,catalog,b,c)?;witnesses.insert(stage.definition.name.clone(),(arguments,answer.clone()));derived.insert(stage.definition.name.clone(),answer);}
 Ok((Value::Object(returned.iter().map(|n|Ok((n.clone(),derived.get(n).ok_or("Original computed result missing")?.clone()))).collect::<R<_>>()?),witnesses))
}
pub(super) fn run(_q:&Value,objective:&str,root:&str,graph:&Value,catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->R<Option<Value>>{
 if !requested(objective)||graph["body"]["originalObjectiveSha256"]!=hash(objective)||graph["digest"]!=hash(&graph["body"].to_string()){return Ok(None);}
 let host=super::application_computation_project::split(objective);
 let (spec,stages,public,output)=match parse(&host.core).and_then(|spec|derive(&host.core,&spec,catalog,b,c).map(|(stages,p,o)|(spec,stages,p,o))){Ok(x)=>x,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(e)=>return Ok(Some(json!({"state":"native-original-quantified-project-meaning-unresolved","actualOriginalProjectMeaningBlocker":e,"originalObjective":objective,"externalEffectsAuthorized":false})))};
 let input=record(public);let output=record(output);let (candidate,roots)=compose(&stages,&spec.returned,objective)?;
 let graph_rows=stages.iter().map(|r|json!({"name":r.definition.name,"exactOriginalExpressionSpan":host.span(r.definition.span),"actualDependencyRoles":r.dependencies,"actualExactNativeComponentRoot":roots[&r.definition.name],"actualExplicitOriginalTargetLanguage":r.definition.language,"actualExplicitTargetLanguageSpan":r.definition.language_span.map(|r|host.span(r)),"actualAcquiredSourceMechanisms":r.fragment.source_rows,"actualTypedInputRoles":r.fragment.inputs,"actualOutputShape":r.fragment.output,"actualDerivedExpression":r.fragment.description,"standaloneNativeProgramDigest":digest("control.target-source-program",&r.fragment.program).ok()})).collect::<Vec<_>>();
 let mut rows=vec![];let mut samples=BTreeMap::<String,Vec<(Value,Value)>>::new();let mut distinct=BTreeSet::new();
 for seed in 0..8{let Some(data)=boundary_value(&input,seed,0)else{continue;};if !distinct.insert(data.to_string()){continue;}let (expected,witnesses)=match reference(&stages,&spec.returned,&data,catalog,b,c){Ok(x)=>x,Err(e)if e.starts_with("E_EXECUTION")||e.starts_with("E_TYPE")=>continue,Err(e)=>return Err(e)};
  let actual=b.run(&candidate,&data,c)?;if actual["output"]!=expected{return Err("E_INTEGRITY: original composed query project disagrees with separately interpreted dependency graph".into());}
  for(k,witness)in witnesses{samples.entry(k).or_default().push(witness);}
  rows.push(json!({"input":data,"actualSeparatedOriginalGraphExecution":expected,"actualFusedOriginalProgramOutput":actual["output"],"matched":true,"independentlyAuthoredWholeObjective":false}));
 }
 let explicit_targets=stages.iter().filter_map(|s|s.definition.language.clone()).collect::<BTreeSet<_>>();
 let partition_requested=super::super::repository_system_invention::cross_language_requested(objective)||!explicit_targets.is_empty()||!spec.architecture_spans.is_empty();
 let mut module_report=Value::Null;
 let(mut files,language,complete)=if partition_requested{
  let modules=stages.iter().map(|s|(roots[&s.definition.name].clone(),s.definition.name.clone(),record(s.fragment.inputs.clone()),s.fragment.output.clone(),samples.get(&s.definition.name).cloned().unwrap_or_default(),s.definition.language.clone())).collect::<Vec<_>>();
  match super::super::repository_system_invention::polyglot_owned_component_package_with_targets(&candidate,&modules,&input,&output,None,objective,b,c){
   Ok((files,report))=>{module_report=report.clone();(files,report,false)},
   Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),
   Err(e)=>{module_report=json!({"actualOriginalIndependentModuleLoweringUnresolved":e,"actualExplicitTargetLanguageNotSubstituted":true});(vec![],module_report.clone(),false)}
  }
 }else{
  let(mut files,language,complete)=super::super::repository_system_invention::package_inferred_source_workflow(&candidate,None,&input,&output,objective,&[],None)?;
  let target=language["selectedLanguage"].as_str().unwrap_or("");let module_names=stages.iter().map(|s|roots[&s.definition.name].clone()).collect::<Vec<_>>();let development=rows.iter().map(|r|r["input"].clone()).collect::<Vec<_>>();
  if !files.is_empty()&&matches!(target,"python"|"rust"|"javascript"|"typescript"|"java"|"kotlin"|"go"|"c"|"cpp"){
   match super::super::repository_system_invention::contract_component_source_graph(&candidate,&module_names,target,objective,&development,b,c){
    Ok((graph_files,report))=>{module_report=report.clone();if target=="python"&&files.iter().any(|r|r["path"]=="engine.py")&&graph_files.iter().any(|r|r["path"]=="source_program.py"){
     for row in graph_files{if let Some(old)=files.iter_mut().find(|f|f["path"]==row["path"]){*old=row;}else{files.push(row);}}
     let source="from source_program import solve\n";if let Some(engine)=files.iter_mut().find(|r|r["path"]=="engine.py"){*engine=json!({"path":"engine.py","source":source,"sha256":hash(source)});}module_report["actualAllDerivedSourceModulesIntegratedInPublicEntry"]=json!(true);
    }else if matches!(target,"rust"|"javascript"){match super::super::repository_system_invention::integrate_compiled_lifecycle_package(&mut files,graph_files,target,&report){Ok(integration)=>module_report["actualCompiledModuleLifecycleIntegration"]=integration,Err(e)=>module_report["actualModuleLifecycleIntegrationUnresolved"]=json!(e)}}else{module_report["actualIndependentComponentSourceFiles"]=json!(graph_files);}},
    Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>module_report=json!({"actualOriginalIndependentModuleSourceGraphUnresolved":e})
   }
  }
  (files,language,complete)
 };
 let application=super::application_computation_project::integrate(&host,objective,&mut files,&language,&input,&output,&candidate,&json!(graph_rows))?;
 Ok(Some(json!({"schema":"asterion.control.quantified-project-invention/1","state":if files.is_empty(){"native-original-quantified-project-lowering-unresolved"}else{"native-original-quantified-project-source-candidate-unqualified"},"originalObjective":objective,"sourceRoot":root,"originalRequirementGraphDigest":graph["digest"],"actualOriginalNamedComputationalDependencyGraph":graph_rows,"actualOriginalModuleArchitectureSpans":spec.architecture_spans.iter().map(|r|host.span(*r)).collect::<Vec<_>>(),"actualOriginalIndependentModuleSourceArchitecture":module_report,"actualDistinctDerivedMechanisms":stages.len(),"actualSharedNamedComputationEvaluatedOnce":true,"actualOriginalReturnRoleNames":spec.returned,"actualSeparateNativeExpressionReplay":rows,"actualInternalLoweringWitnessCount":rows.len(),"actualNativeQuerySemanticsEstablished":rows.len()>=2,"derivedPublicInputInterface":input,"derivedPublicOutputInterface":output,"program":candidate,"frozenProgramDigest":digest("control.target-source-program",&candidate)?,"generatedFiles":files,"actualSourceComputationApplication":application,"targetLanguageSelection":language,"actualTargetBackendPackageGenerated":complete,"completeTargetSourcePackage":false,"actualHostCompilationEstablished":false,"originalIndependentMeaningEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"receipt":b.receipt()})))
}
