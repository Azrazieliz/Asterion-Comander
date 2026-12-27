//! Original background workflows using independently acquired typed source roles.
//! Application-specific dispatch and explicit typed edges are emitted as ordinary
//! Python code; the reusable journal only supplies persistence and fenced leases.
use super::{digest,nonempty,source_port_inventory::Port,source_projection,transfer_learning::Budget};
#[path="concurrent_source_workflow.rs"] mod concurrent_workflow;
#[path="source_cardinality_workflow.rs"] mod source_cardinality_workflow;
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn py(s:&str)->String{serde_json::to_string(s).unwrap()}
fn add_file(files:&mut Vec<Value>,path:&str,text:String){files.push(json!({"path":path,"source":text,"sha256":hash(&text)}));}
fn words(s:&str)->BTreeSet<String>{super::repository_autodiscovery::words(s)}
pub(super) fn requested(q:&Value,objective:&str)->bool{
 if q["snapshot"]["files"].as_array().is_some_and(|x|!x.is_empty()){return false;}
 if q["targetLanguage"].as_str().is_some_and(|s|s!="python"){return false;}
 let w=words(objective);if w.iter().any(|v|matches!(v.as_str(),"android"|"kotlin"|"rust"|"java"|"javascript"|"typescript"|"golang"|"network"|"remote"|"http"|"https"|"upload")){return false;}
 let negative=objective.to_ascii_lowercase();
 if ["no background","without background","not background","without persistence","no persistence"].iter().any(|v|negative.contains(*v)){return false;}
 w.iter().any(|v|matches!(v.as_str(),"background"|"asynchronous"|"worker"|"queue"))&&w.iter().any(|v|matches!(v.as_str(),"durable"|"persistent"|"persist"|"restart"|"resume"|"recover"))&&q["reviewedSourceRepositories"].as_array().is_some_and(|v|!v.is_empty())
}
#[derive(Clone)]enum From{Public(String),Prior(usize,Option<String>)}
#[derive(Clone)]struct Stage<'a>{port:&'a Port,span:(usize,usize),bindings:BTreeMap<String,From>,lifted_index:usize}
fn literal_identifier_spans(s:&str,needle:&str)->Vec<(usize,usize)>{
 let lower=s.to_ascii_lowercase();let needle=needle.to_ascii_lowercase();lower.match_indices(&needle).filter(|(i,m)|lower[..*i].chars().next_back().is_none_or(|c|!c.is_alphanumeric()&&c!='_')&&lower[*i+m.len()..].chars().next().is_none_or(|c|!c.is_alphanumeric()&&c!='_')).map(|(i,m)|(i,i+m.len())).collect()
}
fn stage_architecture<'a>(objective:&str,ports:&[&'a Port])->Result<(Vec<Stage<'a>>,Value),String>{
 let mut named=vec![];for p in ports{let symbol=nonempty(&p.declaration.entry,"symbol")?;let spans=literal_identifier_spans(objective,&symbol);
 if spans.len()>1{return Err(format!("repeated original task role {symbol} requires an explicit loop/branch contract"));}
 if let Some(span)=spans.first(){named.push((*span,*p));}}
 named.sort_by_key(|r|r.0);if named.is_empty()||named.len()>16{return Err("one to sixteen unique actual source-named task roles required".into());}
 if named.windows(2).any(|p|p[0].0.1>p[1].0.0){return Err("ambiguous original source task name".into());}
 for pair in named.windows(2){let between=&objective[pair[0].0.1..pair[1].0.0];let w=words(between);if !w.iter().any(|v|matches!(v.as_str(),"then"|"next"|"subsequently"|"followed"|"after")){return Err("original task ordering unresolved; equal source signatures alone cannot establish sequence".into());}}
 let mut public=BTreeMap::<String,Value>::new();let mut outputs=Vec::<Value>::new();let mut stages=vec![];
 for (n,(span,port))in named.into_iter().enumerate(){let input=&port.signature["inputProjection"]["shape"];let output=&port.signature["returnProjection"]["shape"];
 let fields=input["fields"].as_object().ok_or("original named callable arguments required")?;
 let mut bindings=BTreeMap::new();for(key,shape)in fields{
 if super::source_projection::record_field_optional(input,key){return Err("optional omitted callable argument semantics unresolved".into());}
 let mut choices=vec![];for(i,out)in outputs.iter().enumerate(){if out["fields"].get(key)==Some(shape)&&!super::source_projection::record_field_optional(out,key){choices.push(From::Prior(i,Some(key.clone())));}}
 if choices.is_empty()&&n>0&&fields.len()==1&&outputs[n-1]==*shape{
  return Err(format!("single-value source edge to {key} has no matching named role; original mapping unresolved"));
 }
 let binding=match choices.len(){1=>choices.pop().unwrap(),0=>{if let Some(old)=public.get(key){if old!=shape{return Err(format!("conflicting original public task field {key}"));}}else{public.insert(key.clone(),shape.clone());}From::Public(key.clone())},_=>return Err(format!("ambiguous prior producer for original field {key}"))};
 bindings.insert(key.clone(),binding);}
 if n>0&&bindings.values().all(|v|matches!(v,From::Public(_))){return Err("subsequent task has no established typed dependency; independent task/parallel branch semantics unresolved".into());}
 outputs.push(output.clone());stages.push(Stage{port,span,bindings,lifted_index:n});}
 Ok((stages,json!({"kind":"record","fields":public,"additional":false})))
}
fn binding_value(b:&From)->Value{match b{From::Public(n)=>json!({"publicInput":n}),From::Prior(i,key)=>json!({"priorStage":i,"outputField":key})}}
pub(super) fn run(q:&Value,objective:&str,obligations:&Value,ports:&[&Port],b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 if !requested(q,objective){return Ok(None);}
 if let Some(result)=source_cardinality_workflow::run(q,objective,obligations,ports,b,c)?{return Ok(Some(result));}
 if let Some(result)=concurrent_workflow::run(q,objective,obligations,ports,b,c)?{return Ok(Some(result));}
 let (stages,input)=match stage_architecture(objective,ports){Ok(v)=>v,Err(e)=>return Ok(Some(json!({"schema":"asterion.control.original-source-task-workflow/1","originalObjective":objective,"state":"native-original-background-task-architecture-unresolved","unresolvedOriginalArchitecture":e,"originalObligationContract":obligations,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false})))};
 let mut files=vec![];let mut imports=String::new();let mut dispatch=String::new();let mut architecture=vec![];
 for stage in &stages{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original background task source".into());}b.spend(1,1)?;
 let l=match super::typed_program_source_lifting::lift_port(stage.port,stage.lifted_index,true){Ok(l)=>l,Err(e)=>return Ok(Some(json!({"schema":"asterion.control.original-source-task-workflow/1","originalObjective":objective,"state":"native-original-background-task-source-lowering-unresolved","originalTaskEntry":stage.port.declaration.entry,"unresolvedOriginalSource":e,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false})))};
 let i=stage.lifted_index;let output=&stage.port.signature["returnProjection"]["shape"];let parameters=l.interfaces["targetParameterIdentifiers"].as_object().ok_or("E_INTEGRITY: exact target task parameter mapping")?;
 let args=stage.bindings.iter().map(|(key,from)|{let alias=parameters.get(key).and_then(Value::as_str).ok_or("E_INTEGRITY: task source identifier mapping")?;
 let expr=match from{From::Public(n)=>format!("payload[{}]",py(n)),From::Prior(i,Some(k))=>format!("outputs[{i}][{}]",py(k)),From::Prior(i,None)=>format!("outputs[{i}]")};Ok(format!("{alias}={expr}"))}).collect::<Result<Vec<_>,String>>()?.join(", ");
 imports.push_str(&format!("from .{} import {} as task_{i}\n",l.module,l.name));
 dispatch.push_str(&format!("    if stage == {i}:\n        result = task_{i}({args})\n        validate(OUTPUTS[{i}], result)\n        return result, stage == {}\n",stages.len()-1));
 architecture.push(json!({"originalOperationSpan":[stage.span.0,stage.span.1],"exactOriginalOperation":&objective[stage.span.0..stage.span.1],"actualSourceEntry":stage.port.declaration.entry,"sourceProgramDigest":stage.port.program_digest,"actualSourceClosure":stage.port.actual_source_binding["actualSourceClosure"],"actualTypedInputBindings":stage.bindings.iter().map(|(k,v)|(k,binding_value(v))).collect::<BTreeMap<_,_>>(),"actualOriginalOutputShape":output,"directOrdinarySourceInterface":l.interfaces}));
 add_file(&mut files,&format!("application/{}.py",l.module),l.text);
 }
 let outputs=stages.iter().map(|s|s.port.signature["returnProjection"]["shape"].clone()).collect::<Vec<_>>();
 let plan=digest("control.original-source.background-plan",&json!({"objective":objective,"stages":architecture,"input":input,"outputs":outputs}))?;
 let application=format!("import json\nfrom .types import validate\n{imports}\nPLAN = {}\nINPUT = json.loads({})\nOUTPUTS = json.loads({})\n\ndef execute_stage(stage, payload, outputs):\n    validate(INPUT,payload)\n    if len(outputs)!=stage: raise ValueError('invalid stored stage history')\n    for i, output in enumerate(outputs): validate(OUTPUTS[i],output)\n{dispatch}    raise ValueError('invalid stored stage')\n",py(&plan),py(&input.to_string()),py(&json!(outputs).to_string()));
 add_file(&mut files,"application/application.py",application);add_file(&mut files,"application/types.py",include_str!("plain_source_task_types.py").into());add_file(&mut files,"application/journal.py",include_str!("plain_source_task_store.py").into());add_file(&mut files,"application/__main__.py",include_str!("plain_source_task_cli.py").into());add_file(&mut files,"application/__init__.py",String::new());
 add_file(&mut files,"pyproject.toml","[project]\nname = \"native-background-application\"\nversion = \"0.1.0\"\nrequires-python = \">=3.10\"\ndependencies = []\n".into());
 add_file(&mut files,"README.md",format!("# Original local background application\n\n{objective}\n\nRun with Python 3.10+: python -m application --db jobs.sqlite submit '{{...}}' and run a separate worker: python -m application --db jobs.sqlite worker. Use status/history/cancel with the returned job ID. Multiple local worker processes share the durable SQLite journal. Pure tasks may replay after a crash or expired lease, and the fencing owner prevents stale or cancelled work from committing. A worker need not run for submissions or inspection. No network or daemon installation is performed.\n\nInput: `{}`\n",input));
 let frozen=digest("control.original-source.background-candidate",&json!({"plan":plan,"files":files}))?;
 let mut observations=vec![];let doc=&q["independentEvaluationDocument"];
 if !doc.is_null(){let text=nonempty(doc,"text")?;let sha=hash(&text);
 if doc["sha256"]!=sha||doc["sourceRoot"]==q["sourceRoot"]||sha==hash(objective)||q["reviewedSourceRepositories"].as_array().into_iter().flatten().any(|r|r["sourceRoot"]==doc["sourceRoot"]){return Err("E_PROVENANCE: separately authored original task evidence required".into());}
 if let Ok(data)=serde_json::from_str::<Value>(&text){if data["schema"]=="asterion.control.independent-task-workflow/1"&&data["originalObjective"]==objective{
 let cases=data["cases"].as_array().filter(|a|(1..=64).contains(&a.len())).ok_or("E_EVIDENCE: original independently authored local task cases")?;let mut seen=BTreeSet::new();
 for case in cases{if !seen.insert(case["input"].to_string())||case.get("expectedStages").is_none(){return Err("E_EVIDENCE: task case expected stages absent or duplicate input".into());}
 if !source_projection::matches_value_shape(&input,&case["input"])?{observations.push(json!({"case":case,"matched":false,"reason":"original input shape differs"}));continue;}
 let mut values:Vec<Value>=vec![];for stage in &stages{let args=stage.bindings.iter().map(|(k,v)|(k.clone(),match v{From::Public(n)=>case["input"][n].clone(),From::Prior(i,Some(k))=>values[*i][k].clone(),From::Prior(i,None)=>values[*i].clone()})).collect::<BTreeMap<_,_>>();
 let actual=b.run(&stage.port.program,&json!(args),c)?;values.push(actual["output"].clone());}
 let actual=json!(values);observations.push(json!({"actualNativeSeparateSourceStageOutputs":actual,"independentOriginalExpectedStageOutputs":case["expectedStages"],"matched":actual==case["expectedStages"]}));}
 }}}
 Ok(Some(json!({"schema":"asterion.control.original-source-task-workflow/1","state":"native-original-background-task-source-generated-runtime-unverified","sourceRoot":nonempty(q,"sourceRoot")?,"originalObjective":objective,"originalObligationContract":obligations,"generatedFiles":files,"frozenCandidateDigest":frozen,"sourcePlanDigest":plan,"targetLanguage":"python","actualOriginalTypedTaskArchitecture":architecture,"originalPublicInput":input,"nativeIndependentOriginalSeparateSourceObservations":observations,"independentRuntimeWorkflowAcceptanceStillRequired":["restart after completed intermediate stage","stale or cancelled worker cannot commit","two worker processes claim distinct same-plan jobs","original expected values and named behavior","explicit retry policy and original failure semantics"],"actualHostCompilationEstablished":false,"actualGeneratedSourcesExecuted":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false})))
}
