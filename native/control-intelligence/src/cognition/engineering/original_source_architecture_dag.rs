//! Original-goal backward architectural planning over actual independently
//! acquired typed source. No prescribed stage order: choose producers and
//! interfaces from exact physical source roles, recursively satisfy their
//! dependencies, retain counterfactual architectures, then lower the unique
//! complete acyclic plan to ordinary interconnected source files.
use super::{digest,nonempty,source_port_inventory::Port,source_projection,transfer_learning::Budget};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn py(s:&str)->String{serde_json::to_string(s).unwrap()}
fn add_file(out:&mut Vec<Value>,path:&str,text:String){out.push(json!({"path":path,"source":text,"sha256":hash(&text)}));}
fn words(s:&str)->BTreeSet<String>{super::repository_autodiscovery::words(s)}
pub(super) fn requested(q:&Value,objective:&str)->bool{
 if q["snapshot"]["files"].as_array().is_some_and(|x|!x.is_empty())||!q["reviewedSourceRepositories"].as_array().is_some_and(|v|!v.is_empty())||q["reviewedServiceContractDocuments"].as_array().is_some_and(|x|!x.is_empty()){return false;}
 if q["targetLanguage"].as_str().is_some_and(|x|x!="python"){return false;}
 let w=words(objective);if w.iter().any(|x|matches!(x.as_str(),"android"|"ios"|"network"|"https"|"remote"|"upload"|"webhook")){return false;}
 let lower=objective.to_ascii_lowercase();let output=["produce","output","return","calculate","report","generate","derive","provide"].iter().any(|x|w.contains(*x));let input=["given","accept","input","receive","supplied","provided"].iter().any(|x|w.contains(*x));
 let architecture=["architecture","architect","components","modules","workflow","pipeline","system","application","project","program","software","tool"].iter().any(|x|w.contains(*x));
 !lower.contains("without source")&&output&&input&&architecture
}
#[derive(Clone,Debug)]struct Word{start:usize,end:usize,text:String}
fn tokens(s:&str)->Vec<Word>{let mut out=vec![];let mut start=None;let mut prev_lower=false;
 for(i,c)in s.char_indices().chain(std::iter::once((s.len(),' '))){if c.is_alphanumeric(){if prev_lower&&c.is_uppercase(){if let Some(a)=start{out.push(Word{start:a,end:i,text:s[a..i].to_lowercase()});}start=Some(i);}else if start.is_none(){start=Some(i);}prev_lower=c.is_lowercase();}else{if let Some(a)=start.take(){out.push(Word{start:a,end:i,text:s[a..i].to_lowercase()});}prev_lower=false;}}
 out
}
fn role_hits(text:&str,name:&str)->Vec<(usize,usize)>{let text_tokens=tokens(text);let role=tokens(name).into_iter().map(|w|w.text).collect::<Vec<_>>();if role.is_empty(){return vec![];}text_tokens.windows(role.len()).filter(|w|w.iter().map(|t|&t.text).eq(role.iter())).map(|w|(w[0].start,w.last().unwrap().end)).collect()}
#[derive(Clone)]struct Intent{inputs:BTreeMap<String,Vec<(usize,usize)>>,outputs:BTreeMap<String,Vec<(usize,usize)>>,required:BTreeSet<usize>,unresolved:Vec<Value>,durable:bool,concurrent:bool}
fn infer_intent(objective:&str,ports:&[&Port])->Result<Intent,String>{
 let mut inputs=BTreeSet::<String>::new();let mut outputs=BTreeSet::<String>::new();let mut named=BTreeSet::new();
 for (i,p)in ports.iter().enumerate(){if let Some(fs)=p.signature["inputProjection"]["shape"]["fields"].as_object(){inputs.extend(fs.keys().cloned());}
 if let Some(fs)=p.signature["returnProjection"]["shape"]["fields"].as_object(){outputs.extend(fs.keys().cloned());}
 if p.declaration.entry["symbol"].as_str().is_some_and(|s|!role_hits(objective,s).is_empty()){named.insert(i);}}
 let w=tokens(objective);let input_markers=["given","accept","input","inputs","receive","supplied","provided"];let output_markers=["produce","output","outputs","return","calculate","report","generate","derive","provide"];
 let mut input_spans=BTreeMap::<String,Vec<(usize,usize)>>::new();let mut output_spans=BTreeMap::<String,Vec<(usize,usize)>>::new();let mut unresolved=vec![];
 let mut at=0;while at<w.len(){let mode=if input_markers.contains(&w[at].text.as_str()){Some(true)}else if output_markers.contains(&w[at].text.as_str()){Some(false)}else{None};
 if let Some(mode)=mode{let a=w[at].end;let mut end=at+1;while end<w.len()&&end-at<=24&&!input_markers.contains(&w[end].text.as_str())&&!output_markers.contains(&w[end].text.as_str())&&!objective[w[end-1].end..w[end].start].contains(['.',';','!','\n']){end+=1;}
 let z=if end>at+1{w[end-1].end}else{a};let phrase=&objective[a..z];
 let names=if mode{&inputs}else{&outputs};let target=if mode{&mut input_spans}else{&mut output_spans};let mut found=false;
 let mut hits=names.iter().flat_map(|n|role_hits(phrase,n).into_iter().map(move |span|(span,n))).collect::<Vec<_>>();hits.sort_by_key(|r|std::cmp::Reverse(r.0.1-r.0.0));let mut used=Vec::<((usize,usize),&String)>::new();for ((x,y),n) in hits{if used.iter().any(|(s,old)|*s==(x,y)&&*old!=n){return Err("ambiguous original typed field identity for exact role phrase".into());}if used.iter().any(|(s,_)|x<s.1&&s.0<y){continue;}used.push(((x,y),n));target.entry(n.clone()).or_default().push((a+x,a+y));found=true;}
 if !found{unresolved.push(json!({"originalRoleClauseSpan":[w[at].start,z],"exactOriginalRoleClause":&objective[w[at].start..z],"role":if mode{"publicInput"}else{"desiredOutput"},"unresolvedOriginalDataIdentity":true}));}
 at=end;continue;
 }at+=1;}
 if input_spans.is_empty()||output_spans.is_empty(){return Err("original input and output roles do not uniquely correspond to actual typed source fields".into());}
 if output_spans.keys().any(|k|input_spans.contains_key(k)){return Err("same original role named as input and output; in-place state mutation or passthrough meaning unresolved".into());}
 let terms=words(objective);let durable=terms.iter().any(|t|matches!(t.as_str(),"durable"|"persistent"|"persist"|"restart"|"resume"|"recover"))&&terms.iter().any(|t|matches!(t.as_str(),"background"|"queue"|"worker"|"asynchronous"));
 let concurrent=terms.iter().any(|t|matches!(t.as_str(),"parallel"|"concurrent"|"simultaneous"|"independent"));
 Ok(Intent{inputs:input_spans,outputs:output_spans,required:named,unresolved,durable,concurrent})
}
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]enum From{Public(String),Source(usize,String)}
#[derive(Clone,Default)]struct Plan{nodes:BTreeMap<usize,BTreeMap<String,From>>,public:BTreeMap<String,Value>,outputs:BTreeMap<String,From>}
fn binding(v:&From)->Value{match v{From::Public(k)=>json!({"actualPublicInput":k}),From::Source(i,k)=>json!({"actualProducerSourceRole":i,"exactOutputField":k})}}
fn plan_value(p:&Plan)->Value{json!({"typedPublicInput":p.public,"actualNodeBindings":p.nodes.iter().map(|(i,m)|(i.to_string(),m.iter().map(|(k,f)|(k,binding(f))).collect::<BTreeMap<_,_>>())).collect::<BTreeMap<_,_>>(),"originalOutputBindings":p.outputs.iter().map(|(k,f)|(k,binding(f))).collect::<BTreeMap<_,_>>()})}
struct Planner<'a,'b>{ports:&'a[&'a Port],intent:&'a Intent,b:&'b mut Budget,c:&'b AtomicBool,work:usize,max:usize,truncated:bool}
impl Planner<'_, '_>{
 fn tick(&mut self)->Result<bool,String>{if self.c.load(Ordering::Acquire){return Err("E_CANCELLED: native source architecture discovery".into());}if self.work>=self.max{self.truncated=true;return Ok(false);}self.work+=1;self.b.spend(1,1)?;Ok(true)}
 fn resolve(&mut self,key:&str,want:Option<&Value>,plan:Plan,ancestors:&BTreeSet<usize>,force_source:bool)->Result<Vec<(Plan,From)>,String>{
 if !self.tick()?{return Ok(vec![]);}
 if !force_source&&self.intent.inputs.contains_key(key){let Some(want)=want else{return Ok(vec![]);};if plan.public.get(key).is_some_and(|v|v!=want){return Ok(vec![]);}let mut plan=plan;plan.public.insert(key.into(),want.clone());return Ok(vec![(plan,From::Public(key.into()))]);}
 let mut candidates=vec![];for(i,p)in self.ports.iter().enumerate(){if ancestors.contains(&i){continue;}let out=&p.signature["returnProjection"]["shape"];if out["kind"]!="record"||source_projection::record_field_optional(out,key){continue;}if let Some(shape)=out["fields"].get(key){if want.is_none_or(|v|v==shape){candidates.push(i);}}}
 // An original explicitly named physical mechanism is evidence, while a
 // type-compatible substitute is not licensed to defeat that named role.
 if candidates.iter().any(|i|self.intent.required.contains(i)){candidates.retain(|i|self.intent.required.contains(i));}
 let mut resolved=vec![];
 for i in candidates{if !self.tick()?{break;}if plan.nodes.contains_key(&i){resolved.push((plan.clone(),From::Source(i,key.into())));continue;}
 if plan.nodes.len()+ancestors.len()>=16{self.truncated=true;continue;}
 let input=&self.ports[i].signature["inputProjection"]["shape"];let Some(fields)=input["fields"].as_object()else{continue;};if fields.keys().any(|k|source_projection::record_field_optional(input,k)){continue;}
 let fields=fields.iter().map(|(k,v)|(k.clone(),v.clone())).collect::<Vec<_>>();let mut parents=ancestors.clone();parents.insert(i);
 let mut partials=vec![(plan.clone(),BTreeMap::new())];for(arg,shape)in fields{let mut next=vec![];
  for(p,args)in partials{for(next_plan,src)in self.resolve(&arg,Some(&shape),p,&parents,false)?{let mut a=args.clone();a.insert(arg.clone(),src);next.push((next_plan,a));if next.len()>=64{self.truncated=true;break;}}if next.len()>=64{break;}}
  partials=next;if partials.is_empty(){break;}}
 for(mut candidate,args)in partials{if candidate.nodes.contains_key(&i){continue;}candidate.nodes.insert(i,args);resolved.push((candidate,From::Source(i,key.into())));if resolved.len()>=64{self.truncated=true;break;}}
 if resolved.len()>=64{break;}}
 Ok(resolved)}
 fn search(&mut self)->Result<Vec<Plan>,String>{let goals=self.intent.outputs.keys().cloned().collect::<Vec<_>>();let mut current=vec![Plan::default()];for key in goals{let mut next=vec![];for plan in current{for(mut p,from)in self.resolve(&key,None,plan,&BTreeSet::new(),true)?{p.outputs.insert(key.clone(),from);next.push(p);if next.len()>=64{self.truncated=true;break;}}if next.len()>=64{break;}}current=next;}
 let mut unique=BTreeMap::new();for p in current{if self.intent.required.iter().all(|i|p.nodes.contains_key(i))&&self.intent.inputs.keys().all(|k|p.public.contains_key(k)){unique.insert(plan_value(&p).to_string(),p);}}
 Ok(unique.into_values().collect())}
}
fn levels(p:&Plan)->Result<Vec<Vec<usize>>,String>{let mut done=BTreeSet::new();let mut result=vec![];while done.len()<p.nodes.len(){let next=p.nodes.iter().filter(|(i,bindings)|!done.contains(*i)&&bindings.values().all(|from|match from{From::Public(_)=>true,From::Source(i,_)=>done.contains(i)})).map(|(i,_)|*i).collect::<Vec<_>>();if next.is_empty(){return Err("E_INTEGRITY: inferred actual source architecture has cyclic dependency".into());}done.extend(next.iter().copied());result.push(next);}Ok(result)}
fn from_expr(f:&From)->String{match f{From::Public(k)=>format!("payload[{}]",py(k)),From::Source(i,k)=>format!("known[{}][{}]",py(&i.to_string()),py(k))}}
fn emit(q:&Value,objective:&str,intent:&Intent,p:&Plan,ports:&[&Port],layers:&[Vec<usize>],b:&mut Budget,c:&AtomicBool)->Result<(Vec<Value>,Value,String),String>{
 let mut files=vec![];let mut imports=String::new();let mut methods=String::new();let mut metadata=vec![];let mut outputs=BTreeMap::<String,Value>::new();
 for(i,bindings)in &p.nodes{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source architecture emission".into());}b.spend(1,1)?;
 let port=ports[*i];let lift=super::typed_program_source_lifting::lift_port(port,*i,true)?;
 let aliases=lift.interfaces["targetParameterIdentifiers"].as_object().ok_or("E_INTEGRITY: actual target source role parameter identifiers")?;
 let args=bindings.iter().map(|(k,f)|Ok(format!("{}={}",aliases.get(k).and_then(Value::as_str).ok_or("E_INTEGRITY: inferred actual source ABI argument")?,from_expr(f)))).collect::<Result<Vec<_>,String>>()?.join(", ");
 imports.push_str(&format!("from .{} import {} as source_{i}\n",lift.module,lift.name));
 methods.push_str(&format!("\ndef node_{i}(payload, known):\n    result=source_{i}({args})\n    validate(OUTPUTS[{}],result)\n    return result\n",py(&i.to_string())));
 outputs.insert(i.to_string(),port.signature["returnProjection"]["shape"].clone());
 metadata.push(json!({"actualSourceRoleIndex":i,"exactOriginalSourceDeclaration":port.declaration.entry,"actualOriginalSourceProgramDigest":port.program_digest,"actualSourceClosure":port.actual_source_binding["actualSourceClosure"],"derivedTypedDependencyBindings":bindings.iter().map(|(k,b)|(k,binding(b))).collect::<BTreeMap<_,_>>(),"actualOrdinarySourceInterface":lift.interfaces}));
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);super::python_syntax::module(&lift.text,memory/8)?;
 add_file(&mut files,&format!("application/{}.py",lift.module),lift.text);}
 let input=json!({"kind":"record","fields":p.public,"additional":false});let layers_str=json!(layers.iter().map(|l|l.iter().map(usize::to_string).collect::<Vec<_>>()).collect::<Vec<_>>());
 let goal=p.outputs.iter().map(|(k,v)|Ok(format!("{}: {}",py(k),match v{From::Source(i,name)=>format!("known[{}][{}]",py(&i.to_string()),py(name)),From::Public(_)=>return Err("E_INTEGRITY: original desired output must have actual source producer".into())}))).collect::<Result<Vec<_>,String>>()?.join(", ");
 let plan=digest("control.original-source.backward-architecture",&json!({"objective":objective,"plan":plan_value(p),"actualSourceModules":metadata,"layers":layers,"durable":intent.durable,"concurrent":intent.concurrent}))?;
 let mut dispatch=String::new();
 for(i,layer)in layers.iter().enumerate(){dispatch.push_str(&format!("    if stage == {i}:\n"));
 if intent.concurrent&&layer.len()>1{
 dispatch.push_str(&format!("        with ThreadPoolExecutor(max_workers={}) as pool:\n",layer.len()));
 for n in layer{dispatch.push_str(&format!("            future_{n}=pool.submit(node_{n},payload,known)\n"));}
 dispatch.push_str(&format!("            result={{{}}}\n",layer.iter().map(|n|format!("{}: future_{n}.result()",py(&n.to_string()))).collect::<Vec<_>>().join(", ")));
 }else{dispatch.push_str(&format!("        result={{{}}}\n",layer.iter().map(|n|format!("{}: node_{n}(payload,known)",py(&n.to_string()))).collect::<Vec<_>>().join(", ")));}
 dispatch.push_str(&format!("        return result, stage == {}\n",layers.len()-1));}
 let source=format!("import json\nfrom concurrent.futures import ThreadPoolExecutor\nfrom .types import validate\n{imports}\nPLAN = {}\nINPUT = json.loads({})\nOUTPUTS = json.loads({})\nLAYERS = json.loads({})\n{methods}\ndef validated_history(history):\n    if len(history)>len(LAYERS): raise ValueError('invalid architecture history')\n    known={{}}\n    for i,record in enumerate(history):\n        if type(record) is not dict or set(record)!=set(LAYERS[i]): raise ValueError('invalid persisted stage outputs')\n        for name,value in record.items(): validate(OUTPUTS[name],value)\n        known.update(record)\n    return known\n\ndef execute_stage(stage,payload,history):\n    validate(INPUT,payload)\n    if stage!=len(history): raise ValueError('invalid persisted architecture progress')\n    known=validated_history(history)\n{dispatch}    raise ValueError('invalid stage')\n\ndef final_output(history):\n    if len(history)!=len(LAYERS): raise ValueError('incomplete original architecture')\n    known=validated_history(history)\n    return {{{goal}}}\n\ndef run(payload):\n    history=[]\n    for stage in range(len(LAYERS)):\n        result,done=execute_stage(stage,payload,history)\n        history.append(result)\n    return final_output(history)\n",py(&plan),py(&input.to_string()),py(&json!(outputs).to_string()),py(&layers_str.to_string()));
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);super::python_syntax::module(&source,memory/8)?;add_file(&mut files,"application/application.py",source);
 add_file(&mut files,"application/types.py",include_str!("plain_source_task_types.py").into());
 if intent.durable{add_file(&mut files,"application/journal.py",include_str!("plain_source_task_store.py").into());}
 let cli=if intent.durable{include_str!("original_source_architecture_cli.py").to_owned()}else{
 "import argparse,json\nfrom .application import run,INPUT,PLAN\np=argparse.ArgumentParser(description='Original native source application')\np.add_argument('input',nargs='?')\np.add_argument('--contract',action='store_true')\na=p.parse_args()\ntry:\n    result={'plan':PLAN,'input':INPUT} if a.contract else run(json.loads(a.input))\nexcept (ValueError,TypeError) as exc: p.exit(2,str(exc)+'\\n')\nprint(json.dumps(result,allow_nan=False))\n".into()};
 super::python_syntax::module(&cli,memory/8)?;add_file(&mut files,"application/__main__.py",cli);add_file(&mut files,"application/__init__.py",String::new());
 add_file(&mut files,"pyproject.toml","[project]\nname=\"native-source-architecture\"\nversion=\"0.1.0\"\nrequires-python=\">=3.10\"\ndependencies=[]\n".into());
 add_file(&mut files,"README.md",format!("# Original source-derived application\n\n{objective}\n\nPublic input: `{input}`\n\n{}\n\nThe application contains one direct source module per derived actual source role and an ordinary topological execution program. No external actions or deployment are performed.\n",if intent.durable{"Use python -m application run '{...}', or submit to a local SQLite journal with --db jobs.sqlite submit '{...}', then launch an explicitly initiated local worker and inspect result/history/status."}else{"Use python -m application '{...}' or --contract."}));
 Ok((files,json!(metadata),plan))
}
fn actual_source_result(p:&Plan,ports:&[&Port],layers:&[Vec<usize>],input:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let mut known=BTreeMap::<usize,Value>::new();for layer in layers{for i in layer{let bindings=&p.nodes[i];let args=bindings.iter().map(|(k,f)|(k.clone(),match f{From::Public(n)=>input[n].clone(),From::Source(j,n)=>known[j][n].clone()})).collect::<BTreeMap<_,_>>();
 let actual=b.run(&ports[*i].program,&json!(args),c)?;let output=actual["output"].clone();if !source_projection::matches_value_shape(&ports[*i].signature["returnProjection"]["shape"],&output)?{return Err("E_TYPE: actual original source result violates declared output shape".into());}known.insert(*i,output);}}
 let result=p.outputs.iter().map(|(k,f)|(k.clone(),match f{From::Source(i,n)=>known[i][n].clone(),From::Public(n)=>input[n].clone()})).collect::<BTreeMap<_,_>>();
 Ok(json!({"output":result,"actualSeparateSourceNodeOutputs":known}))
}
pub(super) fn run(q:&Value,objective:&str,obligations:&Value,ports:&[&Port],b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 if !requested(q,objective)||ports.is_empty(){return Ok(None);}
 let intent=match infer_intent(objective,ports){Ok(v)=>v,Err(_)=>return Ok(None)};
 if intent.required.len()>=2&&!intent.concurrent&&words(objective).iter().any(|w|matches!(w.as_str(),"then"|"subsequently")){return Ok(None);}
 let cap=q["grant"]["maxArchitectureSearchSteps"].as_u64().unwrap_or(8192).clamp(128,32768)as usize;
 let mut planner=Planner{ports,intent:&intent,b,c,work:0,max:cap,truncated:false};let mut plans=planner.search()?;let searched=planner.work;let truncated=planner.truncated;drop(planner);
 let mut result=json!({"schema":"asterion.control.original-source-backward-architecture-project/1","originalObjective":objective,"sourceRoot":nonempty(q,"sourceRoot")?,"originalObligationContract":obligations,"originalExplicitInputRoleSpans":intent.inputs,"originalExplicitOutputRoleSpans":intent.outputs,"originalNamedPhysicalSourceRoles":intent.required,"unresolvedOriginalRoleClauses":intent.unresolved,"actualArchitecturalSearchWork":searched,"actualArchitecturalSearchBound":cap,"actualSearchTruncated":truncated,"counterfactualArchitectureCount":plans.len(),"state":"native-original-source-architecture-unresolved","actualWholeOriginalObjectiveFulfillmentEstablished":false,"actualHostCompilationEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 if plans.len()!=1||truncated{result["counterfactualTypedArchitectures"]=json!(plans.iter().take(12).map(plan_value).collect::<Vec<_>>());result["receipt"]=b.receipt();return Ok(Some(result));}
 let p=plans.pop().unwrap();let layers=levels(&p)?;
 // Distinct independently inferred multi-module architecture, not a single
 // isolated callable wrapper or a route for an existing linear template.
 if p.nodes.len()<2{return Ok(None);}
 let(files,source_modules,plan)=match emit(q,objective,&intent,&p,ports,&layers,b,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(e)=>{result["actualArchitectureLoweringUnresolved"]=json!(e);return Ok(Some(result));}};
 let frozen=digest("control.original-source.backward-architecture.candidate",&json!({"actualSourcePlan":plan,"files":files}))?;
 let mut observations=vec![];if let Some(doc)=q.get("independentEvaluationDocument").filter(|d|!d.is_null()){
 let text=nonempty(doc,"text")?;let sha=hash(&text);if doc["sha256"]!=sha||doc["sourceRoot"]==q["sourceRoot"]||sha==hash(objective)||q["reviewedSourceRepositories"].as_array().into_iter().flatten().any(|r|r["sourceRoot"]==doc["sourceRoot"]){return Err("E_PROVENANCE: separately authored original architecture acceptance required".into());}
 if let Ok(data)=serde_json::from_str::<Value>(&text){if data["schema"]=="asterion.control.independent-source-architecture/1"&&data["originalObjective"]==objective{
 let cases=data["cases"].as_array().filter(|x|(2..=128).contains(&x.len())).ok_or("E_EVIDENCE: original independently authored architecture cases")?;let mut seen=BTreeSet::new();let input=json!({"kind":"record","fields":p.public,"additional":false});
 for case in cases{if !seen.insert(case["input"].to_string())||case.get("expected").is_none(){return Err("E_EVIDENCE: original architecture case expected output or uniqueness missing".into());}if !source_projection::matches_value_shape(&input,&case["input"])?{observations.push(json!({"originalCase":case,"matched":false,"reason":"original input role shape differs"}));continue;}
 match actual_source_result(&p,ports,&layers,&case["input"],b,c){Ok(v)=>observations.push(json!({"originalCase":case,"actualIndependentOriginalSourceExecution":v,"matched":v["output"]==case["expected"]})),Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>observations.push(json!({"originalCase":case,"nativeSourceExecutionFailure":e,"matched":false})),Err(e)=>return Err(e)}}}
 }}
 result["state"]=json!("native-original-source-backward-architecture-project-generated-runtime-unverified");result["actualChosenTypedSourceArchitecture"]=plan_value(&p);result["actualDirectSourceModules"]=source_modules;result["actualDerivedIndependentTopologicalLevels"]=json!(layers);result["actualDurableLocalWorkerArchitecture"]=json!(intent.durable);result["actualConcurrentIndependentBranchesEmitted"]=json!(intent.concurrent&&layers.iter().any(|l|l.len()>1));result["generatedFiles"]=json!(files);result["frozenCandidateDigest"]=json!(frozen);result["targetLanguage"]=json!("python");result["nativeIndependentOriginalSourceArchitectureObservations"]=json!(observations);result["actualGeneratedSourceRuntimeObserved"]=json!(false);result["receipt"]=b.receipt();Ok(Some(result))
}
