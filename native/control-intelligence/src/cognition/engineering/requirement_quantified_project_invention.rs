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
struct Definition{name:String,span:(usize,usize)}
struct Specification{declarations:Vec<(usize,usize)>,definitions:Vec<Definition>,returned:Vec<String>}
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
 let mut declarations=vec![];let mut definitions=vec![];let mut names=BTreeSet::new();let mut returned=None;
 for(a,z)in sections(objective)?{let text=&objective[a..z];let (first,remainder)=text.split_once(char::is_whitespace).ok_or("Original project section has no named role")?;
  match first.to_ascii_lowercase().as_str(){
   "input"|"inputs"|"given"=>{if !definitions.is_empty()||returned.is_some(){return Err("Original input declarations must precede derived results".into());}declarations.push((a,z));},
   "define"|"derive"|"compute"=>{if returned.is_some(){return Err("Original project has a definition after its result boundary".into());}let (name,expr)=remainder.split_once('=').ok_or("Original named computation has no explicit defining expression")?;let name=name.trim();if !valid_name(name)||!names.insert(name.to_owned()){return Err("Conflicting original computed role identity".into());}let start=z-expr.len();let(ea,ez)=trim_span(objective,start,z);if ea==ez{return Err("Original computed role has empty requirement expression".into());}definitions.push(Definition{name:name.into(),span:(ea,ez)});},
   "return"|"output"=>{if returned.is_some(){return Err("Competing original project result interfaces".into());}let remainder=remainder.trim().trim_end_matches('.');let list=remainder.split(',').map(str::trim).map(str::to_owned).collect::<Vec<_>>();if list.is_empty()||list.iter().any(|n|!valid_name(n))||list.iter().collect::<BTreeSet<_>>().len()!=list.len(){return Err("Original named result interface unresolved".into());}returned=Some(list);},
   _=>return Err(format!("Unresolved original project connective {first}"))
  }
 }
 if definitions.len()<2{return Err("Original project requires interconnected named computations".into());}
 let returned=returned.ok_or("Original project result interface missing")?;if returned.iter().any(|n|!names.contains(n)){return Err("Original output not linked to any derived result".into());}
 Ok(Specification{declarations,definitions,returned})
}
pub(super) fn requested(s:&str)->bool{let s=s.to_ascii_lowercase();s.contains(";")&&(s.contains("define ")||s.contains("derive ")||s.contains("compute "))&&(s.contains("for each ")||s.contains("for every ")||s.contains("count of ")||s.contains("sum of "))}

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
 if !stages.iter().any(|r|r.fragment.binding_count>0){return Err("Original project contains no derived quantified computational mechanism".into());}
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
fn compose(stages:&[Stage],returned:&[String],objective:&str)->R<Value>{
 let mut functions=BTreeMap::new();let mut variables=BTreeMap::<String,String>::new();let mut bindings=vec![];
 for(i,s)in stages.iter().enumerate(){let (f,root)=mechanism_linker::link(&s.fragment.program,&format!("quantified-project:{}:{}",hash(objective),s.definition.name))?;
  for(n,v)in f{if functions.insert(n,v).is_some(){return Err("E_INTEGRITY: actual named computation source namespace collision".into());}}
  let mut fields=BTreeMap::new();for key in s.fragment.inputs.keys(){
   let node=if let Some(v)=variables.get(key){ir::v(v)}else if s.external.contains_key(key){json!({"op":"input","path":format!("/{}",esc(key))})}else{return Err("E_INTEGRITY: unresolved actual computation dependency".into());};
   fields.insert(key.clone(),node);
  }
  let var=format!("native_project_stage_{i}");bindings.push(json!({"name":var,"value":ir::call(&root,vec![record_expr(fields)])}));variables.insert(s.definition.name.clone(),var);
 }
 let fields=returned.iter().map(|n|Ok((n.clone(),ir::v(variables.get(n).ok_or("E_INTEGRITY: unbound project output")?)))).collect::<R<BTreeMap<_,_>>>()?;
 let p=program(json!({"op":"let","bindings":bindings,"body":record_expr(fields)}),&functions);analysis::pure_closed(&p)?;Ok(p)
}
fn reference(stages:&[Stage],returned:&[String],data:&Value,catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->R<Value>{
 let mut derived=BTreeMap::<String,Value>::new();
 for stage in stages{let mut fields=serde_json::Map::new();for key in stage.fragment.inputs.keys(){
  fields.insert(key.clone(),derived.get(key).or_else(||data.get(key)).ok_or("Original computed/query role missing")?.clone());
 }
 let answer=query::evaluate(&stage.fragment,&Value::Object(fields),catalog,b,c)?;derived.insert(stage.definition.name.clone(),answer);}
 Ok(Value::Object(returned.iter().map(|n|Ok((n.clone(),derived.get(n).ok_or("Original computed result missing")?.clone()))).collect::<R<_>>()?))
}
pub(super) fn run(_q:&Value,objective:&str,root:&str,graph:&Value,catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->R<Option<Value>>{
 if !requested(objective)||graph["body"]["originalObjectiveSha256"]!=hash(objective)||graph["digest"]!=hash(&graph["body"].to_string()){return Ok(None);}
 let (spec,stages,public,output)=match parse(objective).and_then(|spec|derive(objective,&spec,catalog,b,c).map(|(stages,p,o)|(spec,stages,p,o))){Ok(x)=>x,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(e)=>return Ok(Some(json!({"state":"native-original-quantified-project-meaning-unresolved","actualOriginalProjectMeaningBlocker":e,"originalObjective":objective,"externalEffectsAuthorized":false})))};
 let input=record(public);let output=record(output);let candidate=compose(&stages,&spec.returned,objective)?;
 let graph_rows=stages.iter().map(|r|json!({"name":r.definition.name,"exactOriginalExpressionSpan":r.definition.span,"actualDependencyRoles":r.dependencies,"actualAcquiredSourceMechanisms":r.fragment.source_rows,"actualTypedInputRoles":r.fragment.inputs,"actualOutputShape":r.fragment.output,"actualDerivedExpression":r.fragment.description,"standaloneNativeProgramDigest":digest("control.target-source-program",&r.fragment.program).ok()})).collect::<Vec<_>>();
 let mut rows=vec![];let mut distinct=BTreeSet::new();
 for seed in 0..8{let Some(data)=boundary_value(&input,seed,0)else{continue;};if !distinct.insert(data.to_string()){continue;}let expected=match reference(&stages,&spec.returned,&data,catalog,b,c){Ok(x)=>x,Err(e)if e.starts_with("E_EXECUTION")||e.starts_with("E_TYPE")=>continue,Err(e)=>return Err(e)};
  let actual=b.run(&candidate,&data,c)?;if actual["output"]!=expected{return Err("E_INTEGRITY: original composed query project disagrees with separately interpreted dependency graph".into());}
  rows.push(json!({"input":data,"actualSeparatedOriginalGraphExecution":expected,"actualFusedOriginalProgramOutput":actual["output"],"matched":true,"independentlyAuthoredWholeObjective":false}));
 }
 let(files,language,complete)=super::super::repository_system_invention::package_inferred_source_workflow(&candidate,None,&input,&output,objective,&[],None)?;
 Ok(Some(json!({"schema":"asterion.control.quantified-project-invention/1","state":if files.is_empty(){"native-original-quantified-project-lowering-unresolved"}else{"native-original-quantified-project-source-candidate-unqualified"},"originalObjective":objective,"sourceRoot":root,"originalRequirementGraphDigest":graph["digest"],"actualOriginalNamedComputationalDependencyGraph":graph_rows,"actualDistinctDerivedMechanisms":stages.len(),"actualSharedNamedComputationEvaluatedOnce":true,"actualOriginalReturnRoleNames":spec.returned,"actualSeparateNativeExpressionReplay":rows,"actualInternalLoweringWitnessCount":rows.len(),"actualNativeQuerySemanticsEstablished":rows.len()>=2,"derivedPublicInputInterface":input,"derivedPublicOutputInterface":output,"program":candidate,"frozenProgramDigest":digest("control.target-source-program",&candidate)?,"generatedFiles":files,"targetLanguageSelection":language,"actualTargetBackendPackageGenerated":complete,"completeTargetSourcePackage":false,"actualHostCompilationEstablished":false,"originalIndependentMeaningEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"receipt":b.receipt()})))
}
