//! Native composition of independently owned computational mechanisms.
//! A mechanism's operations need not be known to the composer: its actual
//! closed WP09 program and source-bound input/output observations establish
//! ports. Exact compatible named ports are linked; ambiguity is retained.
//! The fused program and both ordinary source backends are generated, not
//! selected from an application-domain runtime. Evaluation compares the
//! fused program to separate native execution of each original mechanism.
use super::{analysis,digest,nonempty,resident_bytes};
use serde_json::{json,Map,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
const SCHEMA:&str="asterion.control.composed-mechanisms/1";
fn var(name:&str)->Value{json!({"op":"var","name":name})}
fn get(value:Value,path:&str)->Value{if path.is_empty(){value}else{json!({"op":"get","value":value,"path":path})}}
fn ptr(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn rec(fields:BTreeMap<String,Value>)->Value{json!({"op":"record","fields":fields})}
fn bind(name:&str,value:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":name,"value":value}],"body":body})}
fn file(path:String,source:String,lang:&str)->Value{json!({"path":path,"sha256":asterion_store::persistence::hash(source.as_bytes()),"source":source,"language":lang})}
/// Derive an application-facing topology from inferred source ports, not a
/// human-supplied screen or a fixed domain/action vocabulary. The generic
/// workspace substrate executes the exact independently generated programs.
fn composition_interface(graph:&Value,components:&[Value],fingerprint:&str,original:&str,first_case:&Value)->Result<Value,String>{
 let mut stages=graph["stages"].as_array().ok_or("E_COMPOSE: interface stages")?.clone();
 let mut solvers=String::from("const COMPOSITION_SOLVERS = Object.freeze({\n");
 let mut labels=vec![];let mut initial=BTreeMap::<String,String>::new();
 for (i,(stage,c)) in stages.iter_mut().zip(components).enumerate(){
  let id=stage["id"].as_str().ok_or("E_COMPOSE: interface stage id")?.to_owned();
  let label=c["contract"]["entity"].as_str().map(|name|format!("{} · {}",name,c["contract"]["resultField"].as_str().unwrap_or("output"))).unwrap_or_else(||stage["outputPorts"].as_array().into_iter().flatten().filter_map(|p|p["name"].as_str()).collect::<Vec<_>>().join(" · "));
  let label=if label.is_empty(){format!("Stage {}",i+1)}else{label};
  stage["label"]=json!(label);labels.push(label);
  if let Some(ports)=stage["ports"].as_array_mut(){for port in ports{
   if port["field"]=="local"&&c["contract"]["localField"].is_string(){port["sourceSemanticInputPort"]=c["contract"]["localField"].clone();}
   if port["field"]=="dependencyValues"&&c["contract"]["dependencyField"].is_string(){port["sourceSemanticInputPort"]=c["contract"]["dependencyField"].clone();}
   if let Some(path)=port["externalInput"].as_str(){let sample=first_case.pointer(path).ok_or("E_COMPOSE: observed initial value missing")?;initial.insert(path.into(),sample.to_string());}
  }}
  let compiled=super::mechanism_javascript::compile_exact_i64_script(&c["program"])?;
  solvers.push_str(&format!("{id:?}:(()=>{{{compiled}\nreturn solve;}})(),\n"));
 }
 solvers.push_str("});\n");
 let title=labels.first().zip(labels.last()).map(|(a,b)|format!("{a} → {b}")).unwrap_or_else(||"Connected project".into());
 let config=json!({"digest":fingerprint,"title":title,"originalObjective":original,"stages":stages,"edges":graph["edges"],"initialInputs":initial});
 let package=format!("com.asterion.generated.composition.c{}",&fingerprint[..12]);
 let config_file=file("composition_contract.js".into(),format!("const COMPOSITION = Object.freeze({});\n{}",serde_json::to_string(&config).map_err(|e|e.to_string())?,solvers),"javascript");
 let assets=vec![config_file,file("composition_workspace.html".into(),include_str!("composition_workspace.html").into(),"html"),file("composition_workspace.css".into(),include_str!("composition_workspace.css").into(),"css"),file("composition_workspace.js".into(),include_str!("composition_workspace.js").into(),"javascript"),file("composition_worker.js".into(),include_str!("composition_worker.js").into(),"javascript")];
 let wrapper=include_str!("graph_workspace_activity.java").replace("__PACKAGE__",&package).replace("GraphActivity","CompositionActivity").replace("graph.control.invalid","composition.control.invalid").replace("graph_workspace_worker.js","composition_worker.js").replace("graph_workspace","composition_workspace").replace("graph_contract","composition_contract");
 let mut android=vec![file("AndroidManifest.xml".into(),format!(r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="{package}" android:versionCode="1" android:versionName="1.0"><uses-sdk android:minSdkVersion="26" android:targetSdkVersion="35"/><application android:label="Connected project" android:allowBackup="false" android:theme="@android:style/Theme.Material.NoActionBar"><activity android:name=".CompositionActivity" android:exported="true"><intent-filter><action android:name="android.intent.action.MAIN"/><category android:name="android.intent.category.LAUNCHER"/></intent-filter></activity></application></manifest>"#),"xml"),file(format!("src/{}/CompositionActivity.java",package.replace('.',"/")),wrapper,"java")];
 for asset in &assets{android.push(file(format!("assets/{}",asset["path"].as_str().unwrap()),asset["source"].as_str().unwrap().into(),asset["language"].as_str().unwrap()));}
 Ok(json!({"schema":"asterion.control.composed-workspace-interface/1","originalMechanismDigest":fingerprint,"config":config,"plan":{"informationStructure":"inferred connected stage topology","inputs":"editable external source ports only","linkedValues":"display inferred connections","outputs":"stage-specific source roles","execution":"exact independently lowered worker programs and incremental semantic input reuse","persistence":"atomic staged local revision; verify computed outputs on reopening","originalUseCaseInferred":true},"generatedFiles":assets,"androidCandidate":{"package":package,"generatedFiles":android,"permissions":[],"apkAssembled":false,"androidDeviceExecuted":false},"provenance":{"originalStageRolesInferred":true,"genericWorkspaceInfrastructureManuallyImplemented":true,"eachStageProgramIndependentlyLowered":true,"independentInterfaceInventionQualified":false,"browserExecutionObserved":false},"publicationAuthorized":false,"objectiveComplete":false}))
}
fn tag(v:&Value)->String{match v{
 Value::Null=>"null".into(),Value::Bool(_)=>"boolean".into(),Value::String(_)=>"text".into(),
 Value::Number(n)=>if n.is_i64()||n.is_u64(){"integer".into()}else{"number".into()},
 Value::Array(a)=>{let t=a.iter().map(tag).collect::<BTreeSet<_>>();format!("array<{}>",t.into_iter().collect::<Vec<_>>().join("|"))},
 Value::Object(o)=>format!("record<{}>",o.iter().map(|(k,v)|format!("{k}:{}",tag(v))).collect::<Vec<_>>().join(","))
}}
fn compatible(a:&BTreeSet<String>,b:&BTreeSet<String>)->bool{
 if a.is_empty()||b.is_empty(){return false;}
 a.iter().all(|x|b.contains(x)||(x=="integer"&&b.contains("number"))||
   (x=="array<>"&&b.iter().any(|t|t.starts_with("array<"))))
}
fn cases(candidate:&Value)->Result<Vec<&Value>,String>{
 let rows=candidate["prospectiveEvaluation"].as_array().ok_or("E_COMPOSE: source-bound component behavior unavailable")?;
 let out=rows.iter().filter(|x|x.get("input").is_some()&&x.get("expected").is_some()).collect::<Vec<_>>();
 if out.len()<2{return Err("E_COMPOSE: at least two source-bound input/output observations required".into());}Ok(out)
}
fn named_outputs(c:&Value,rows:&[&Value])->BTreeMap<String,(String,BTreeSet<String>)>{
 let mut out=BTreeMap::new();
 if rows.iter().all(|r|r["expected"].is_object()){
  let Some(first)=rows[0]["expected"].as_object()else{return out;};
  for k in first.keys(){
   if rows.iter().all(|r|r["expected"].get(k).is_some()){
    out.insert(k.clone(),(format!("/{}",ptr(k)),rows.iter().map(|r|tag(&r["expected"][k])).collect()));
   }
  }
 }else if let Some(name)=c["contract"]["resultField"].as_str().filter(|x|!x.is_empty()){
  out.insert(name.to_owned(),("".into(),rows.iter().map(|r|tag(&r["expected"])).collect()));
 }
 out
}
fn named_inputs(rows:&[&Value])->Option<BTreeMap<String,BTreeSet<String>>>{
 let first=rows[0]["input"].as_object()?;
 if !rows.iter().all(|r|r["input"].as_object().is_some_and(|o|o.keys().eq(first.keys()))){return None;}
 Some(first.keys().map(|k|(k.clone(),rows.iter().map(|r|tag(&r["input"][k])).collect())).collect())
}
fn make_graph(comps:&[Value])->Result<Value,String>{
 let mut stages=vec![];let mut edges=vec![];let mut ambiguities=vec![];let mut outputs:Vec<(usize,String,String,BTreeSet<String>)>=vec![];
 let mut functions=BTreeMap::new();let mut lets=vec![];let mut returned=BTreeMap::new();
 for (i,c) in comps.iter().enumerate(){
  let stage=format!("stage{}",i+1);let owner=c["sourceRoot"].as_str().ok_or("E_COMPOSE: component source identity")?;
  if owner.is_empty()||!c["program"].is_object(){return Err("E_COMPOSE: component has no exact owned computational source".into());}
  analysis::pure_closed(&c["program"])?;let rows=cases(c)?;
  let source_digest=digest("control.composition.owned-stage",&json!({"source":owner,"program":c["program"],"contract":c["contract"]}))?;
  let (linked,root)=super::mechanism_linker::link(&c["program"],&stage)?;
  for (name,f) in linked{if functions.insert(name,f).is_some(){return Err("E_COMPOSE: linked namespace collision".into());}}
  let mut ports=vec![];
  let problem=if let Some(inputs)=named_inputs(&rows){
   let mut fields=BTreeMap::new();
   for (name,kinds) in inputs{
    // Original recurrence programs lower their source-named local input
    // to the backend port `local`. Preserve the source role rather than
    // interpreting a backend implementation name as the requested meaning.
    let semantic=if name=="local"&&c["contract"]["schema"]=="asterion.control.original-dependency-recurrence/1"{c["contract"]["localField"].as_str().unwrap_or(&name)}else{&name};
    let matches=outputs.iter().filter(|(_,field,_,types)|field==semantic&&compatible(types,&kinds)).collect::<Vec<_>>();
    let ext=format!("/problem/{}/{}",stage,ptr(&name));
    if matches.len()==1{
     let (from,_,path,_)=matches[0];let pred=format!("stage{}",from+1);
     fields.insert(name.clone(),get(var(&pred),path));
     let edge=json!({"from":pred,"outputPath":path,"to":stage,"inputField":name,"sourceSemanticInputPort":semantic,"basis":"exact matching source-observed port name and compatible value shape"});
     edges.push(edge.clone());ports.push(json!({"field":name,"sourceSemanticInputPort":semantic,"types":kinds,"binding":edge}));
    }else{
     fields.insert(name.clone(),json!({"op":"input","path":ext}));
     if matches.len()>1{
      ambiguities.push(json!({"stage":stage,"field":name,"sourceSemanticInputPort":semantic,"compatibleSources":matches.iter().map(|(j,_,p,_)|json!({"stage":format!("stage{}",j+1),"path":p})).collect::<Vec<_>>() }));
     }
     ports.push(json!({"field":name,"types":kinds,"externalInput":ext}));
    }
   }rec(fields)
  }else{
   // A changing or scalar original shape is preserved as a whole value.
   let ext=format!("/problem/{stage}");ports.push(json!({"externalInput":ext,"types":rows.iter().map(|r|tag(&r["input"])).collect::<BTreeSet<_>>() }));json!({"op":"input","path":ext})
  };
  let call=json!({"op":"call","name":root,"args":[rec(BTreeMap::from([("problem".into(),problem)]))]});
  lets.push((stage.clone(),call));returned.insert(stage.clone(),var(&stage));
  let exposed=named_outputs(c,&rows);
  for(name,(path,types))in &exposed{outputs.push((i,name.clone(),path.clone(),types.clone()));}
  stages.push(json!({"id":stage,"sourceRoot":owner,"sourceDigest":source_digest,"ports":ports,
    "outputPorts":exposed.iter().map(|(n,(p,t))|json!({"name":n,"path":p,"types":t})).collect::<Vec<_>>(),
    "originalObjective":c["originalObjective"]}));
 }
 let mut body=rec(returned);
 for (name,expr) in lets.into_iter().rev(){body=bind(&name,expr,body);}
 let program=super::program(body,&functions);analysis::pure_closed(&program)?;
 Ok(json!({"stages":stages,"edges":edges,"ambiguities":ambiguities,"program":program,"runtimeFrameworkUsed":false}))
}
// Generic durable orchestration is infrastructure, not an independently
// invented transaction engine. The architecture and executable component
// source are derived from the exact original mechanisms, without a domain
// registry or a predefined set of component operations.
const DURABLE_SESSION:&str=r#"import hashlib
import importlib
import json
import os
import pathlib
import tempfile


def canonical(value):
    return json.dumps(value,sort_keys=True,separators=(',',':'),ensure_ascii=False,allow_nan=False).encode('utf-8')


def digest(value):
    return hashlib.sha256(canonical(value)).hexdigest()


def resolve(value,path):
    if not path:
        return value
    for token in path.split('/')[1:]:
        token=token.replace('~1','/').replace('~0','~')
        value=value[int(token)] if isinstance(value,list) else value[token]
    return value


class CompositionSession:
    def __init__(self,path):
        self.path=pathlib.Path(path)
        self.state=None
        if self.path.exists():
            record=json.loads(self.path.read_text(encoding='utf-8'))
            body=record['body']
            if record['digest']!=digest(body) or body.get('architecture')!=ARCHITECTURE['identity']:
                raise ValueError('invalid or incompatible prior composition state')
            self.state=body

    def apply(self,problem):
        # The caller cannot mutate inputs or cached values after an accepted
        # transaction by retaining references to Python dictionaries/lists.
        problem=json.loads(canonical(problem))
        previous=self.state or {'inputs':{},'outputs':{},'revision':0}
        effective={}; outputs={}; recomputed=[]; reused=[]
        for stage in ARCHITECTURE['stages']:
            name=stage['id']
            ports=stage['ports']
            if len(ports)==1 and 'field' not in ports[0]:
                values=problem[name]
            else:
                values={}
                for port in ports:
                    field=port['field']
                    if 'binding' in port:
                        edge=port['binding']
                        values[field]=resolve(outputs[edge['from']],edge['outputPath'])
                    else:
                        values[field]=problem[name][field]
            # Effective inputs include all connected upstream values. A
            # component can be reused only when its complete inputs match.
            effective[name]=values
            if name in previous['outputs'] and previous['inputs'].get(name)==values:
                outputs[name]=previous['outputs'][name]; reused.append(name)
            else:
                outputs[name]=importlib.import_module(stage['pythonModule']).solve(values); recomputed.append(name)
        body={'architecture':ARCHITECTURE['identity'],'revision':previous['revision']+1,'inputs':effective,'outputs':outputs}
        # Whole composition publication occurs after every component has
        # returned and its exact values are serializable. No stage failure
        # writes a partial durable revision.
        record={'digest':digest(body),'body':body}
        self.path.parent.mkdir(parents=True,exist_ok=True)
        fd,tmp=tempfile.mkstemp(prefix=self.path.name+'.',dir=self.path.parent)
        try:
            with os.fdopen(fd,'wb') as stream:
                stream.write(canonical(record));stream.flush();os.fsync(stream.fileno())
            os.replace(tmp,self.path)
        finally:
            if os.path.exists(tmp):os.unlink(tmp)
        self.state=json.loads(canonical(body))
        return {'revision':body['revision'],'outputs':json.loads(canonical(outputs)),'recomputed':recomputed,'reused':reused}
"#;
fn durable_project(graph:&Value,components:&[Value],identity:&str)->Result<(Vec<Value>,Value),String>{
 let mut files=vec![];let mut stages=graph["stages"].clone();
 for (i,c) in components.iter().enumerate(){
  let module=format!("component_stage{}",i+1);let (expression,prelude)=super::python_backend::compile("",&json!({"parameters":["problem"]}),&c["program"])?;
  let source=format!("{prelude}\ndef solve(problem):\n    return {expression}\n");files.push(file(format!("{module}.py"),source,"python"));stages[i]["pythonModule"]=json!(module);
 }
 let architecture_pin=digest("control.composed-durable-architecture",&json!({"program":identity,"stages":stages,"edges":graph["edges"]}))?;
 let architecture=json!({"identity":architecture_pin,"programDigest":identity,"stages":stages,"edges":graph["edges"],"sourceDrivenComponentOrder":true,"durableRequested":true});
 let encoded=serde_json::to_string(&architecture).map_err(|e|e.to_string())?;
 let python_literal=serde_json::to_string(&encoded).map_err(|e|e.to_string())?;
 let source=format!("import json\nARCHITECTURE=json.loads({python_literal})\n{DURABLE_SESSION}");
 files.push(file("composition_session.py".into(),source,"python"));
 let project=json!({"schema":"asterion.control.composed-durable-project/1","architecture":architecture,"independentComponentSourceModules":components.len(),"generatedOrchestrator":"composition_session.py","atomicCompleteRevision":true,"incrementalDependencyReuse":true,"sourceSpecificArchitectureGenerated":true,"genericDurableOrchestrationManuallyImplemented":true,"concurrentWritersQualified":false,"maliciousLocalStateAuthenticityEstablished":false,"actualHostPersistenceObserved":false});
 Ok((files,project))
}
fn external_sample(comps:&[Value],at:usize)->Result<Value,String>{
 let mut input=Map::new();
 for (i,c) in comps.iter().enumerate(){let cases=cases(c)?;input.insert(format!("stage{}",i+1),cases[at%cases.len()]["input"].clone());}
 Ok(json!({"problem":input}))
}
fn stage_input(graph:&Value,sample:&Value,outputs:&Value,idx:usize)->Result<Value,String>{
 let name=format!("stage{}",idx+1);let mut problem=sample["problem"][&name].clone();
 for edge in graph["edges"].as_array().ok_or("E_COMPOSE: edges")?{
  if edge["to"]!=name{continue;}
  let source=edge["from"].as_str().ok_or("E_COMPOSE: input source")?;
  let path=edge["outputPath"].as_str().ok_or("E_COMPOSE: output port")?;
  let value=outputs.get(source).and_then(|v|v.pointer(path)).ok_or("E_COMPOSE: upstream result unavailable at source port")?.clone();
  let field=edge["inputField"].as_str().ok_or("E_COMPOSE: input field")?;
  problem.as_object_mut().ok_or("E_COMPOSE: input record changed")?.insert(field.into(),value);
 }
 Ok(json!({"problem":problem}))
}
fn suspended(state:&Value,blocker:Value)->Result<Value,String>{
 Ok(json!({"state":"suspended","schema":SCHEMA,"complete":false,"checkpoint":{"digest":digest("control.composed-mechanisms.cursor",state)?,"state":state},"blocker":blocker,
 "publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
fn unresolved(contract:&Value,why:Value,stages:Value)->Value{
 json!({"schema":SCHEMA,"state":"composite-mechanism-unresolved","complete":false,"contract":contract,"reason":why,"observedComponents":stages,
 "publicationAuthorized":false,"externalEffectsAuthorized":false,"objectiveComplete":false})
}
/// A direct composite objective carries explicit natural-language sequencing,
/// not a guessed split of a single multi-clause algorithm specification.
pub(super) fn probe(original:&str,root:&str)->Result<Option<Value>,String>{
 let lower=original.to_ascii_lowercase();let mut bounds=vec![];let mut from=0;
 for sep in ["; then ",". then ","\nthen "]{
  for (idx,_) in lower.match_indices(sep){bounds.push((idx,idx+sep.len()));}
 }bounds.sort_unstable();bounds.dedup();
 if bounds.is_empty(){return Ok(None);}
 let mut clauses=vec![];
 for (end,next) in bounds.into_iter().chain(std::iter::once((original.len(),original.len()))){
  if end<from{continue;}let text=original[from..end].trim();
  if text.is_empty(){return Ok(None);}
  let candidate=super::graph_recurrence_invention::conversational_contract(text,root)?
   .or(super::lifecycle_invention::conversational_contract(text,root)?)
   .or(super::index_invention::conversational_contract(text,root)?)
   .or(super::replica_invention::conversational_contract(text,root)?);
  let Some(contract)=candidate.filter(|c|c["complete"]==true)else{return Ok(None);};
  clauses.push(json!({"sourceSpan":[from,end],"text":text,"contract":contract}));from=next;
 }
 if clauses.len()<2{return Ok(None);}
 Ok(Some(json!({"schema":SCHEMA,"complete":true,"originalObjective":original,"sourceRoot":root,"orderedSourceClauses":clauses,
 "sourceDerivedSequence":true,"originalObjectiveInterpreted":false})))
}
pub(super) fn construct(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let original=nonempty(q,"objective")?;let source=nonempty(q,"sourceRoot")?;
 let direct=q["components"].is_array();
 let contract=if direct{json!({"schema":SCHEMA,"complete":true,"originalObjective":original,"sourceRoot":source,"ownedComponentInputs":true})}
  else{probe(&original,&source)?.ok_or("E_COMPOSE: source clauses not admitted")?};
 let pin=digest("control.composed-mechanisms.input",&json!({"contract":contract,"components":q.get("components")}))?;
 let mut state=if let Some(cp)=q.get("checkpoint"){
  let s=&cp["state"];if cp["digest"]!=digest("control.composed-mechanisms.cursor",s)?||s["pin"]!=pin{return Err("E_REVISION: original composite source changed".into());}s.clone()
 }else{json!({"pin":pin,"contract":contract,"components":if direct{q["components"].clone()}else{json!([])},"phase":if direct{"link"}else{"invent"},"child":null,"row":0,"stage":0,"values":{},"vm":null,"receipts":[]})};
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 let used=resident_bytes(&state)?.saturating_mul(2);let available=memory.saturating_sub(used);
 if available<8<<20{return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":used.saturating_add(8<<20)}));}
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: composite mechanism".into());}
 let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(available);
 match state["phase"].as_str().unwrap_or("") {
 "invent"=>{
  let at=state["components"].as_array().unwrap().len();let clauses=contract["orderedSourceClauses"].as_array().unwrap();
  if at>=clauses.len(){state["phase"]=json!("link");return suspended(&state,Value::Null);}
  let mut child=json!({"operation":"cognition.engineering.mechanism.invent","objective":clauses[at]["text"],"sourceRoot":source,"grant":grant});
  if !state["child"].is_null(){child["checkpoint"]=state["child"].clone();}
  let candidate=super::mechanism_invention::invent(&child,cancel)?;
  if candidate["state"]=="suspended"{state["child"]=candidate["checkpoint"].clone();let mut b=candidate["blocker"].clone();super::include_parent_memory(&mut b,used);return suspended(&state,b);}
  if !candidate["program"].is_object()||candidate["complete"]!=true||candidate["contract"]!=clauses[at]["contract"]{
   return Ok(unresolved(&contract,json!({"stage":at+1,"candidateState":candidate["state"],"reason":"the derived stage did not establish a closed program"}),state["components"].clone()));
  }
  state["components"].as_array_mut().unwrap().push(candidate);state["child"]=Value::Null;
  suspended(&state,Value::Null)
 }
 "link"=>{
  let comps=state["components"].as_array().ok_or("E_COMPOSE: components")?;
  if comps.len()<2{return Err("E_COMPOSE: distinct stages required".into());}
  let graph=match make_graph(comps){Ok(v)=>v,Err(e)=>return Ok(unresolved(&contract,json!(e),state["components"].clone()))};
  if graph["edges"].as_array().is_none_or(|v|v.is_empty())||
     graph["ambiguities"].as_array().is_some_and(|v|!v.is_empty()){
   return Ok(unresolved(&contract,json!({"reason":"no unambiguous source-observed dataflow established","graph":graph}),state["components"].clone()));
  }
  let count=comps.iter().map(|c|cases(c).map(|v|v.len())).collect::<Result<Vec<_>,_>>()?.into_iter().min().unwrap_or(0);
  state["graph"]=graph;state["caseCount"]=json!(count);
  state["phase"]=json!("validate");suspended(&state,Value::Null)
 }
 "validate"=>{
  let row=state["row"].as_u64().unwrap_or(0)as usize;let total=state["caseCount"].as_u64().unwrap_or(0)as usize;
  if row>=total{state["phase"]=json!("emit");return suspended(&state,Value::Null);}
  let comps=state["components"].as_array().unwrap();let at=state["stage"].as_u64().unwrap_or(0)as usize;let sample=external_sample(comps,row)?;let stage_count=comps.len();
  let (program,input)=if at<stage_count{(comps[at]["program"].clone(),stage_input(&state["graph"],&sample,&state["values"],at)?)}else{(state["graph"]["program"].clone(),sample.clone())};
  if state["vm"].is_null(){state["vm"]=crate::cognition::continuation::start(&program,&input)?;}
  let actual=crate::cognition::continuation::resume(&state["vm"],&grant,cancel)?;
  if actual["state"]=="suspended"{state["vm"]=actual["checkpoint"].clone();let mut b=actual["blocker"].clone();super::include_parent_memory(&mut b,used);return suspended(&state,b);}
  state["vm"]=Value::Null;
  if actual["state"]!="completed"{return Ok(unresolved(&contract,json!({"stage":at,"row":row,"execution":actual}),state["components"].clone()));}
  if at<stage_count{state["values"][format!("stage{}",at+1)]=actual["result"].clone();state["stage"]=json!(at+1);}
  else{
   let matched=actual["result"]==state["values"];
   let receipt=json!({"row":row,"input":sample["problem"],"expected":state["values"],"matched":matched,"separateNativeStageExecution":state["values"],"fusedNativeExecution":actual["result"],"independentlyAuthored":false});state["receipts"].as_array_mut().unwrap().push(receipt);
   if !matched{return Ok(unresolved(&contract,json!({"reason":"fused behavior differs from separate mechanisms","receipts":state["receipts"]}),state["components"].clone()));}
   state["row"]=json!(row+1);state["stage"]=json!(0);state["values"]=json!({});
  }
  suspended(&state,Value::Null)
 }
 "emit"=>{
  let program=&state["graph"]["program"];let fingerprint=digest("control.composite.native-program",program)?;
  let (expression,prelude)=super::python_backend::compile("",&json!({"parameters":["problem"]}),program)?;
  let py=format!("{prelude}\ndef solve(problem):\n    return {expression}\n");
  let class=format!("Composition{}",&fingerprint[..12]);let java=super::mechanism_java::compile(program,&class)?;
  let mut files=vec![file("composition.py".into(),py,"python"),file(format!("{class}.java"),java,"java")];
  let components=state["components"].as_array().unwrap();let durable=components.iter().any(|c|c["contract"]["durableRequested"]==true||c["contract"]["executionArchitecture"]["persistent"]==true);
  let project=if durable{let (project_files,manifest)=durable_project(&state["graph"],components,&fingerprint)?;files.extend(project_files);manifest}else{Value::Null};
  let interface_candidate=if let Some(row)=state["receipts"].as_array().and_then(|v|v.first()){match composition_interface(&state["graph"],components,&fingerprint,&original,&json!({"problem":row["input"]})){Ok(v)=>v,Err(e)=>json!({"state":"composition-interface-unresolved","reason":e,"publicationAuthorized":false})}}else{Value::Null};
  Ok(json!({"schema":SCHEMA,"state":"native-composite-mechanism-source-proposed","complete":true,"objectiveComplete":false,"originalObjective":original,"sourceRoot":source,
   "contract":contract,"program":program,"mechanismDigest":fingerprint,"architecture":state["graph"],"prospectiveEvaluation":state["receipts"],
   "generatedFiles":files,"durableProject":project,"interfaceCandidate":interface_candidate,
   "provenance":{"arbitraryOwnedSourceProgramsLinked":true,"sourceObservedPortsInferred":true,"predefinedApplicationFrameworkUsed":false,
   "independentProductQualificationEstablished":false,"hostExecutionObserved":false,"externalModel":false},"publicationAuthorized":false,"externalEffectsAuthorized":false,"generalEngineeringQualified":false}))
 }
 _=>Err("E_COMPOSE: invalid checkpoint phase".into())
 }
}
