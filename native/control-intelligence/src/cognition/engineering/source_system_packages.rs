//! Portable source-package lowerings for the same inferred system. Selection
//! considers the original target environment and actual backend admission;
//! explicitly requested languages are never silently substituted.
use super::*;
use super::super::source_backends;
#[path="source_system_partition.rs"] mod partition;
#[path="source_relational_persistence.rs"] mod relational_persistence;
fn explicit_language(objective:&str)->Option<&'static str>{let prose=objective.split('{').next().unwrap_or(objective).to_ascii_lowercase();for(lang,aliases)in [("rust",&["rust"][..]),("python",&["python"]),("javascript",&["javascript","node.js","nodejs"]),("typescript",&["typescript"]),("kotlin",&["kotlin"]),("java",&["java"]),("go",&["go","golang"]),("cpp",&["c++","cpp"]),("c",&[" c "])]{for alias in aliases{if ["in ","using ","with ","written in "].iter().any(|prefix|prose.contains(&format!("{prefix}{alias}"))){return Some(lang);}}}if prose.contains("browser application")||prose.contains("web app"){return Some("javascript");}None}
const PY_INTERFACE:&str=r#"import json, math
def shape(s,x):
    k=s['kind']
    if k=='any': return True
    if k=='null': return x is None
    if k=='boolean': return type(x) is bool
    if k=='string': return isinstance(x,str)
    if k in ('integer','unsignedInteger'):
        lo=s.get('minimum',0 if k=='unsignedInteger' else -(2**63))
        hi=s.get('maximum',2**64-1 if k=='unsignedInteger' else 2**63-1)
        return type(x) is int and lo<=x<=hi
    if k=='number': return type(x) is int and -(2**63)<=x<=2**64-1 or type(x) is float and math.isfinite(x)
    if k=='array': return isinstance(x,list) and ('length' not in s or len(x)==s['length']) and all(shape(s['items'],v) for v in x)
    if k=='record':
        if not isinstance(x,dict): return False
        fields=s['fields']; optional=set(s.get('optionalFields',()))
        if not s.get('additional',False) and any(n not in fields for n in x):return False
        return all((n in optional if n not in x else shape(t,x[n])) for n,t in fields.items())
    if k=='union':return any(shape(t,x) for t in s['options'])
    return False
"#;
const PY_STORE:&str=r#"import json,os,tempfile
def step(path,data,run,state_field):
    if state_field is None: raise ValueError("no uniquely inferred durable state port")
    lock=path+'.asterion.lock'
    fd=os.open(lock,os.O_CREAT|os.O_EXCL|os.O_WRONLY,0o600)
    os.close(fd)
    temp=None
    try:
        try:
            with open(path,'r',encoding='utf-8') as f: state=json.load(f)
            data=dict(data);data[state_field]=state
        except FileNotFoundError:
            if state_field not in data: raise ValueError("explicit initial state required")
        result=run(data)
        parent=os.path.dirname(os.path.abspath(path))
        with tempfile.NamedTemporaryFile(mode='w',encoding='utf-8',dir=parent,delete=False) as f:
            temp=f.name;json.dump(result[state_field],f,ensure_ascii=False,allow_nan=False);f.flush();os.fsync(f.fileno())
        os.replace(temp,path);temp=None
        return result
    finally:
        if temp is not None:
            try: os.unlink(temp)
            except FileNotFoundError: pass
        os.unlink(lock)
"#;
pub(super) fn polyglot_coordinator_package(p:&Value,state:Option<&str>,input:&Value,output:&Value,objective:&str)->Result<Vec<Value>,String>{py_package(p,state,input,output,objective)}
pub(super) fn polyglot_node_coordinator_package(p:&Value,state:Option<&str>,input:&Value,output:&Value,objective:&str)->Result<Vec<Value>,String>{js_package(p,state,input,output,objective)}
fn py_package(p:&Value,state:Option<&str>,input:&Value,output:&Value,objective:&str)->Result<Vec<Value>,String>{
 let emitted=source_backends::emit(&json!({"program":p,"language":"python"}))?;let engine=nonempty(&emitted["generatedFiles"][0],"source")?;
 let abi=emitted["pythonInputAbi"].as_str().ok_or("E_SCOPE: original Python source backend ABI required")?;py_package_from_engine(engine,abi,state,input,output,objective)
}
/// Package an independently constructed ordinary Python coordinator using
/// the same exact typed interface and CLI; no generic native source emitter
/// or substitute implementation is invoked for this original source body.
pub(super) fn py_ordinary_package(engine:&str,input:&Value,output:&Value,objective:&str)->Result<Vec<Value>,String>{py_package_from_engine(engine.to_owned(),"exact complete native input value",None,input,output,objective)}
fn py_package_from_engine(engine:String,abi:&str,state:Option<&str>,input:&Value,output:&Value,objective:&str)->Result<Vec<Value>,String>{let argument=if abi=="historical logical problem payload"{"data['problem']"}else if abi=="exact complete native input value"{"data"}else{return Err("E_SCOPE: unqualified Python package ABI".into());};
 let input_literal=json!(input.to_string());let output_literal=json!(output.to_string());
 let system=format!("import json\nfrom engine import solve\nfrom interfaces import shape\nINPUT=json.loads({input_literal})\nOUTPUT=json.loads({output_literal})\nSTATE_FIELD={state}\ndef run(data):\n    if not shape(INPUT,data): raise ValueError('input does not satisfy inferred interface')\n    result=solve({argument})\n    if not shape(OUTPUT,result): raise ValueError('result does not satisfy inferred interface')\n    return result\n",state=state.map(|s|json!(s).to_string()).unwrap_or("None".into()));
 let cli="import argparse,json,sys\nfrom system import run,STATE_FIELD\nfrom state_store import step\np=argparse.ArgumentParser();p.add_argument('--state');a=p.parse_args()\ntry:\n    data=json.load(sys.stdin);result=step(a.state,data,run,STATE_FIELD) if a.state else run(data);print(json.dumps(result,ensure_ascii=False,allow_nan=False))\nexcept Exception as error:\n    print(str(error),file=sys.stderr);sys.exit(1)\n";
 Ok(vec![file("engine.py",engine),file("interfaces.py",PY_INTERFACE.into()),file("system.py",system),file("state_store.py",PY_STORE.into()),file("cli.py",cli.into()),file("pyproject.toml","[project]\nname = \"invented-source-system\"\nversion = \"0.1.0\"\nrequires-python = \">=3.10\"\n".into()),file("README.md",format!("# Original objective\n{objective}\n\nRun python cli.py with a JSON input; --state PATH explicitly authorizes state persistence."))])
}
const JS_INTERFACE:&str=r#"'use strict';
function parse(text) {
  let i=0; const space=()=>{while(/\s/.test(text[i]||'') && i<text.length)i++};
  function value(depth=0){if(depth>128)throw Error('JSON depth');space();const c=text[i];
    if(c==='"'){const a=i++;let esc=false;while(i<text.length){const t=text[i++];if(esc){esc=false;continue}if(t==='\\'){esc=true;continue}if(t==='"')return JSON.parse(text.slice(a,i));}throw Error('JSON string')}
    if(c==='['){i++;const a=[];space();if(text[i]===']'){i++;return a}for(;;){a.push(value(depth+1));space();if(text[i]===']'){i++;return a}if(text[i++]!==',')throw Error('JSON array')}}
    if(c==='{'){i++;const o=Object.create(null);space();if(text[i]==='}'){i++;return o}for(;;){const k=value(depth+1);if(typeof k!=='string'||Object.hasOwn(o,k))throw Error('JSON key');space();if(text[i++]!==':')throw Error('JSON object');o[k]=value(depth+1);space();if(text[i]==='}'){i++;return o}if(text[i++]!==',')throw Error('JSON object')}}
    for(const [w,v] of [['true',true],['false',false],['null',null]])if(text.startsWith(w,i)){i+=w.length;return v;}
    const match=/^-?(?:0|[1-9]\d*)(?:\.\d+)?(?:[eE][+-]?\d+)?/.exec(text.slice(i));if(!match)throw Error('JSON value');
    const t=match[0];i+=t.length;if(!/[.eE]/.test(t))return BigInt(t);const n=Number(t);if(!Number.isFinite(n))throw Error('finite number required');return n;
  }
  const v=value();space();if(i!==text.length)throw Error('trailing JSON');return v;
}
function stringify(v){if(typeof v==='bigint')return v.toString();if(v===null||typeof v==='string'||typeof v==='boolean')return JSON.stringify(v);if(typeof v==='number'){if(!Number.isFinite(v))throw Error('finite number required');if(Object.is(v,-0))return '-0.0';const t=JSON.stringify(v);return Number.isInteger(v)&&!/[.eE]/.test(t)?t+'.0':t;}if(Array.isArray(v))return '['+v.map(stringify).join(',')+']';if(typeof v==='object')return '{'+Object.keys(v).map(k=>JSON.stringify(k)+':'+stringify(v[k])).join(',')+'}';throw Error('JSON value required')}
function shape(s,x){switch(s.kind){
 case'any':return true;case'null':return x===null;case'boolean':return typeof x==='boolean';case'string':return typeof x==='string';
 case'integer':case'unsignedInteger':{const unsigned=s.kind==='unsignedInteger',lo=s.minimum===undefined?(unsigned?0n:-(1n<<63n)):BigInt(s.minimum),hi=s.maximum===undefined?(unsigned?(1n<<64n)-1n:(1n<<63n)-1n):BigInt(s.maximum);return typeof x==='bigint'&&x>=lo&&x<=hi;}
 case'number':return typeof x==='bigint'?x>=-(1n<<63n)&&x<(1n<<64n):typeof x==='number'&&Number.isFinite(x);
 case'array':return Array.isArray(x)&&(s.length===undefined||BigInt(x.length)===BigInt(s.length))&&x.every(v=>shape(s.items,v));
 case'record':{if(x===null||typeof x!=='object'||Array.isArray(x))return false;const fields=s.fields,optional=new Set(s.optionalFields||[]);if(s.additional!==true&&Object.keys(x).some(k=>!Object.hasOwn(fields,k)))return false;return Object.entries(fields).every(([k,v])=>Object.hasOwn(x,k)?shape(v,x[k]):optional.has(k));}
 case'union':return s.options.some(v=>shape(v,x));default:return false;
}}

module.exports={parse,stringify,shape};
"#;
const JS_STORE:&str=r#"'use strict';
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),{parse,stringify}=require('./interfaces');
function step(file,input,run,stateField){if(stateField===null)throw Error('no uniquely inferred durable state port');const lock=file+'.asterion.lock';const fd=fs.openSync(lock,'wx',0o600);fs.closeSync(fd);let temp=null;
 try {let data={...input};try{data[stateField]=parse(fs.readFileSync(file,'utf8'));}catch(e){if(e.code!=='ENOENT')throw e;if(!Object.hasOwn(data,stateField))throw Error('explicit initial state required');}
 const result=run(data);temp=path.join(path.dirname(path.resolve(file)),'.asterion-state-'+crypto.randomBytes(12).toString('hex'));const out=fs.openSync(temp,'wx',0o600);
 try{fs.writeFileSync(out,stringify(result[stateField]));fs.fsyncSync(out);}finally{fs.closeSync(out)}fs.renameSync(temp,file);temp=null;return result;
 } finally {if(temp!==null){try{fs.unlinkSync(temp)}catch(e){if(e.code!=='ENOENT')throw e}}fs.unlinkSync(lock);}
}module.exports={step};
"#;
fn js_package(p:&Value,state:Option<&str>,input:&Value,output:&Value,objective:&str)->Result<Vec<Value>,String>{
 let emitted=source_backends::emit(&json!({"program":p,"language":"javascript"}))?;let mut engine=nonempty(&emitted["generatedFiles"][0],"source")?;engine.push_str("\nmodule.exports={solve};\n");
 let system=format!("const {{solve}}=require('./engine'),{{shape,parse}}=require('./interfaces');\nconst input=parse({}),output=parse({}),stateField={};\nfunction run(x){{if(!shape(input,x))throw Error('input does not satisfy inferred interface');const y=solve(x);if(!shape(output,y))throw Error('result does not satisfy inferred interface');return y;}}module.exports={{run,stateField}};\n",json!(input.to_string()),json!(output.to_string()),json!(state));
 let cli="const fs=require('node:fs'),{parse,stringify}=require('./interfaces'),{run,stateField}=require('./system'),{step}=require('./state_store');\ntry{const x=parse(fs.readFileSync(0,'utf8')),a=process.argv.slice(2);let y;if(a.length===0)y=run(x);else if(a.length===2&&a[0]==='--state')y=step(a[1],x,run,stateField);else throw Error('usage: node cli.js [--state PATH] < input.json');console.log(stringify(y));}catch(e){console.error(String(e));process.exitCode=1;}\n";
 Ok(vec![file("engine.js",engine),file("interfaces.js",JS_INTERFACE.into()),file("system.js",system),file("state_store.js",JS_STORE.into()),file("cli.js",cli.into()),file("package.json","{\"name\":\"invented-source-system\",\"version\":\"0.1.0\",\"private\":true,\"type\":\"commonjs\"}".into()),file("README.md",format!("# Original objective\n{objective}\n\nRun node cli.js with exact JSON input; --state PATH explicitly authorizes state persistence."))])
}
fn graph_effect_package(p:&Value,state:Option<&str>,input:&Value,output:&Value,objective:&str,effects:&Value)->Result<Vec<Value>,String>{
 if effects["schema"]!="asterion.control.source-bound-service-graph/1"||effects["networkExecutionAuthorized"]!=false||effects["stages"].as_array().is_none_or(|a|a.is_empty()){return Err("E_SCOPE: original typed service graph unresolved".into());}
 let mut files=py_package(p,state,input,output,objective)?;files.extend([file("service-graph-plan.json",serde_json::to_string_pretty(effects).map_err(|e|e.to_string())?),file("service_graph_runtime.py",include_str!("service_graph_runtime.py").into()),file("service_graph_cli.py",include_str!("service_graph_cli.py").into()),file("service_graph_laws.py",include_str!("service_graph_laws.py").into())]);
 if let Some(program)=effects["actualSourceDependencyReadinessProgram"].get("program"){let compiled=super::super::source_backends::emit(&json!({"program":program,"language":"python"}))?;let mut source=compiled["generatedFiles"].as_array().and_then(|a|a.first()).ok_or("E_INTEGRITY: source-derived service dependency program lowering absent")?.clone();source["path"]=json!("service_graph_readiness.py");files.push(source);}
 if let Some(program)=effects["actualSourceCardinalityProgram"].get("program"){let compiled=super::super::source_backends::emit(&json!({"program":program,"language":"python"}))?;let mut source=compiled["generatedFiles"].as_array().and_then(|a|a.first()).ok_or("E_INTEGRITY: source-derived cardinality program lowering absent")?.clone();source["path"]=json!("service_graph_cardinality.py");files.push(source);}
 if let Some(program)=effects["actualSourcePaginationProgram"].get("program"){let compiled=super::super::source_backends::emit(&json!({"program":program,"language":"python"}))?;let mut source=compiled["generatedFiles"].as_array().and_then(|a|a.first()).ok_or("E_INTEGRITY: source-derived cursor pagination program lowering absent")?.clone();source["path"]=json!("service_graph_pagination.py");files.push(source);}
 if let Some(program)=effects["actualSourceOccurrenceReadinessProgram"].get("program"){let compiled=super::super::source_backends::emit(&json!({"program":program,"language":"python"}))?;let mut source=compiled["generatedFiles"].as_array().and_then(|a|a.first()).ok_or("E_INTEGRITY: source-derived occurrence readiness lowering absent")?.clone();source["path"]=json!("service_graph_occurrence_readiness.py");files.push(source);}
 if let Some(readme)=files.iter_mut().find(|f|f["path"]=="README.md"){*readme=file("README.md",format!("# Original typed service graph\n{objective}\n\nThe generated local Python application prepares each read from exact typed prior response roles. Use `python service_graph_cli.py --db jobs.sqlite submit '{{...}}'`, `prepare JOB STAGE`, review the exact request and documented credential environment alias, then `approve JOB STAGE DIGEST`. Operator-provided credential values belong in the documented environment variable only; they are not part of the approval document or journal. Explicit worker: `worker --execute-reviewed-network`; no startup, network or authentication is performed by generation. For a source-defined collection workflow, status lists actual occurrence IDs per original source collection; prepare and approve each occurrence separately. Ordered gathering waits for every original occurrence, including an empty collection requiring no request. If the original objective and reviewed source relations support eager pipelining, each downstream occurrence can be reviewed as soon as its own predecessor response is durably admitted; sibling requests are not implicitly approved. A source-defined cursor continuation requires a separate exact review for every page, retains ordered page data through interruption, and only admits the gathered result at the original terminal cursor. Interrupted or temporary reads require fresh approval. Finish commits pure source result and optional state only after all read stages complete, with a state revision fence. Generated fake transport/runtime laws: `python service_graph_laws.py`. Source generation does not establish host execution or whole objective fulfillment."));}Ok(files)
}
fn py_effect_package(p:&Value,state:Option<&str>,input:&Value,output:&Value,objective:&str,effects:&Value)->Result<Vec<Value>,String>{
 if effects["state"]!="native-independently-qualified-source-effect-architecture"||effects["complete"]!=true||effects["networkExecutionAuthorized"]!=false{return Err("E_EVIDENCE: independently qualified original source-bound effect plan required".into());}
 let mut files=py_package(p,state,input,output,objective)?;
 files.extend([
  file("effect-plan.json",serde_json::to_string_pretty(effects).map_err(|e|e.to_string())?),
  file("desktop_effect_runtime.py",include_str!("desktop_effect_runtime.py").into()),
  file("desktop_effect_jobs.py",include_str!("desktop_effect_jobs.py").into()),
  file("desktop_effect_worker.py",include_str!("desktop_effect_worker.py").into()),
  file("test_original_effect_workflows.py",include_str!("desktop_effect_acceptance.py").into()),
 ]);
 if let Some(readme)=files.iter_mut().find(|f|f["path"]=="README.md"){*readme=file("README.md",format!("# Original objective\n{objective}\n\nThe ordinary Python source contains a durable SQLite job journal, exact source-reviewed HTTPS GET authority, asynchronous explicit worker, revision-fenced commit, retries, cancellation and interruption recovery. No request runs until the exact prepared job is approved and the worker is explicitly started.\n\nPrepare: python desktop_effect_worker.py --db jobs.sqlite prepare < request.json\nReview the exact request and approvalDigest; enqueue the prepared JSON with --approved-request-digest DIGEST.\nRun an explicitly authorized worker: python desktop_effect_worker.py --db jobs.sqlite worker --execute-reviewed-network.\nCheck status/cancel by job ID; stop the worker with Ctrl+C.\nOriginal independent source-effect cases: python -m unittest test_original_effect_workflows. The assessment uses a fake transport only. Host execution and complete objective fulfillment are not asserted by source construction."));}
 Ok(files)
}
fn js_effect_package(p:&Value,state:Option<&str>,input:&Value,output:&Value,objective:&str,effects:&Value)->Result<Vec<Value>,String>{
 if effects["state"]!="native-independently-qualified-source-effect-architecture"||effects["complete"]!=true||effects["networkExecutionAuthorized"]!=false{return Err("E_EVIDENCE: independently qualified original source-bound effect plan required".into());}
 let mut files=js_package(p,state,input,output,objective)?;
 files.extend([
  file("effect-plan.json",serde_json::to_string_pretty(effects).map_err(|e|e.to_string())?),
  file("desktop_effect_runtime.js",include_str!("desktop_effect_runtime.js").into()),
  file("desktop_effect_jobs.js",include_str!("desktop_effect_jobs.js").into()),
  file("desktop_effect_worker.js",include_str!("desktop_effect_worker.js").into()),
  file("test_original_effect_workflows.js",include_str!("desktop_effect_acceptance.js").into()),
 ]);
 if let Some(readme)=files.iter_mut().find(|f|f["path"]=="README.md"){*readme=file("README.md",format!("# Original objective\n{objective}\n\nThe ordinary Node source contains a durable atomic SQLite job journal, exact reviewed HTTPS GET request approval, explicit asynchronous worker, state revision fencing, retries, cancellation and interruption recovery. Requires an authorized installed Node runtime exposing node:sqlite DatabaseSync and fetch; no dependency is silently fetched.\nPrepare: node desktop_effect_worker.js --db jobs.sqlite prepare < request.json\nReview exact request and approvalDigest; enqueue the prepared JSON with --approved-request-digest DIGEST.\nRun an explicitly authorized worker: node desktop_effect_worker.js --db jobs.sqlite worker --execute-reviewed-network.\nIndependent original effect fixtures: node --test test_original_effect_workflows.js. Fake transport only; actual host execution/availability not asserted."));}
 Ok(files)
}
/// Preserve the actual reviewed effect/async host architecture while its pure
/// computation is dispatched through a frozen local multi-language graph.
/// No worker acquires service authority; every effect plan, approval boundary
/// and state commit remains exactly the original independently qualified host.
pub(super) fn polyglot_effect_coordinator_package(p:&Value,state:Option<&str>,input:&Value,output:&Value,objective:&str,independent:&[Value],effects:&Value,graph_files:Vec<Value>,graph_report:Value)->Result<(Vec<Value>,Value,bool),String>{if graph_report["sourceComponentManifest"]["actualCoordinatorLanguage"].as_str().is_some_and(|l|l!="python"){return Err("E_SCOPE: explicit original coordinator has no reviewed effect host lowering; target not substituted".into());}let service_graph=effects["schema"]=="asterion.control.source-bound-service-graph/1";let inert=effects["schema"]=="asterion.control.source-external-intent-architecture/1";let mut files=if service_graph{graph_effect_package(p,state,input,output,objective,effects)?}else if inert{external_intent_package(p,state,input,output,objective,effects)?}else{py_effect_package(p,state,input,output,objective,effects)?};let relational=if service_graph{let mut evidence=independent.to_vec();evidence.extend(effects["actualIndependentSourceGraphDataflowEvaluation"].as_array().into_iter().flatten().cloned());relational_persistence::augment(&mut files,output,objective,&evidence)?}else{None};for row in graph_files{let path=nonempty(&row,"path")?;if !(path=="engine.py"||path=="system.py"||path=="component_wire.py"||path=="component_callback.py"||path=="component_graph.json"||path.starts_with("components/")){continue;}if let Some(old)=files.iter_mut().find(|f|f["path"]==path){*old=row;}else{files.push(row);}}if !files.iter().any(|f|f["path"]=="component_graph.json"){return Err("E_INTEGRITY: actual pure component manifest not integrated into reviewed effect host".into());}let complete=effects["complete"]==true&&relational.as_ref().is_none_or(|r|r["complete"]==true);Ok((files,json!({"selectedLanguage":"polyglot-local","targetPlatform":if inert{"local-inert-external-intent"}else{"local-reviewed-effect-host"},"actualPureCrossLanguageComponentGraph":graph_report,"actualOriginalReviewedEffectArchitecture":effects,"actualOriginalEffectHostStateCommitAndAsyncSemanticsPreserved":!inert,"actualOriginalRemoteTransportUnresolved":inert,"actualOriginalServiceGraphRelationalPersistence":relational,"actualTargetBackendPackageGenerated":true,"completeTargetSourcePackage":false,"actualHostCompilationEstablished":false,"actualHostExecutionEstablished":false,"actualExternalNetworkExecuted":false,"actualEffectBoundaryQualificationRetained":complete}),false))}
/// Emit a durable, inert source protocol alongside the ordinary generated
/// local computation. It is not a qualified remote-service backend and
/// intentionally contains no credential access or network transport.
fn external_intent_package(p:&Value,state:Option<&str>,input:&Value,output:&Value,objective:&str,effects:&Value)->Result<Vec<Value>,String>{
 let manifest=&effects["exactSourceIntentManifest"];let source=manifest.to_string();let pin=asterion_store::persistence::hash(source.as_bytes());
 if effects["exactSourceIntentManifestSha256"]!=pin||manifest["schema"]!="asterion.control.source-external-intent-contract/1"||manifest["networkExecutionAuthorized"]!=false||manifest["actualTransportImplemented"]!=false||effects["complete"]!=false{return Err("E_INTEGRITY: exact inert original external intent manifest required".into());}
 let mut files=py_package(p,state,input,output,objective)?;let runtime=format!("EXPECTED_SOURCE_MANIFEST_SHA256 = {}\n{}",json!(pin),include_str!("source_external_intent_runtime.py"));
 files.push(file("external_intent_manifest.json",source));files.push(file("external_intent_runtime.py",runtime));
 if let Some(readme)=files.iter_mut().find(|f|f["path"]=="README.md"){*readme=file("README.md",format!("# Original objective\n{objective}\n\nThe generated external_intent_runtime.Journal provides a persistent LOCAL intent protocol from the exact reviewed source contract. It has no network transport, credential extraction, execution authority, or remote effect verification. Explicit caller methods create/inspect/prepare, record_review, record_handoff, record_observation, recover_uncertain and cancel retain exact revision-fenced state and separate external references. A possibly applied mutation cannot automatically replay. The actual generated local computation can be explicitly derived from the typed observations with compute_local_candidate, but does not establish independent external execution or whole-objective completion. Unresolved contract bindings and alternative source projections remain in external_intent_manifest.json. This source is uncompiled and unqualified."));}Ok(files)
}
pub(super) fn select(p:&Value,state:Option<&str>,input:&Value,output:&Value,objective:&str,donors:&[Donor],used:&BTreeSet<usize>,independent:&[Value],effects:Option<&Value>)->Result<(Vec<Value>,Value,bool),String>{
 let explicit=explicit_language(objective);let prose=objective.split('{').next().unwrap_or(objective).to_ascii_lowercase();
 if prose.contains("android app")||prose.contains("android application")||prose.contains("android apk")||prose.contains("for android"){
  if explicit.is_none()||matches!(explicit,Some("java"|"kotlin")){return super::super::android_inferred_system::construct(p,state,input,output,objective,independent,explicit,effects);}
  return Ok((vec![],json!({"selectedLanguage":explicit,"targetPlatform":"android","completeTargetSourcePackage":false,"actualCompilationEstablished":false,"actualBackendBlocker":"Requested Android source language lacks a complete compatible Android application backend; no substitute language selected"}),false));
 }
 if let Some(effects)=effects{
 if effects["schema"]=="asterion.control.source-external-intent-architecture/1"{
  if explicit.is_none()||explicit==Some("python"){let files=external_intent_package(p,state,input,output,objective,effects)?;return Ok((files,json!({"selectedLanguage":"python","targetPlatform":"local-inert-external-intent","actualOriginalRemoteTransportUnresolved":true,"actualSourceIntentManifestSha256":effects["exactSourceIntentManifestSha256"],"actualCompleteSourceIntentContract":effects["actualCompleteSourceIntentContract"],"actualTypedLocalSourceIntentCandidate":true,"actualCompilationEstablished":false,"actualHostExecutionEstablished":false,"actualExternalNetworkExecuted":false,"completeTargetSourcePackage":false}),false));}
  return Ok((vec![],json!({"selectedLanguage":explicit,"actualOriginalRemoteTransportUnresolved":true,"completeTargetSourcePackage":false,"actualBackendBlocker":"Original explicit language lacks this exact inert source intent lowering; no substitute language selected"}),false));
 }
 if effects["schema"]=="asterion.control.source-bound-service-graph/1"{
  if explicit.is_none()||explicit==Some("python"){return match graph_effect_package(p,state,input,output,objective,effects){Ok(mut files)=>{let mut evidence=independent.to_vec();evidence.extend(effects["actualIndependentSourceGraphDataflowEvaluation"].as_array().into_iter().flatten().cloned());let relational=relational_persistence::augment(&mut files,output,objective,&evidence)?;if relational.as_ref().is_some_and(|r|r["complete"]!=true){let mut suspended=effects.clone();suspended["complete"]=json!(false);suspended["unresolvedRelationalPersistence"]=json!(relational);if let Some(row)=files.iter_mut().find(|f|f["path"]=="service-graph-plan.json"){*row=file("service-graph-plan.json",serde_json::to_string_pretty(&suspended).map_err(|e|e.to_string())?);}}let qualified=effects["complete"]==true&&effects["state"]=="native-independently-qualified-source-service-graph"&&relational.as_ref().is_none_or(|r|r["complete"]==true);Ok((files,json!({"selectedLanguage":"python","targetPlatform":"local-reviewed-service-graph","completeTargetSourcePackage":qualified,"actualCompilationEstablished":false,"actualHostExecutionEstablished":false,"sourceBoundServiceGraphPackage":true,"actualExternalNetworkExecuted":false,"independentOriginalServiceGraphQualified":effects["complete"],"derivedRelationalPersistence":relational}),qualified))},Err(e)=>Ok((vec![],json!({"selectedLanguage":"python","completeTargetSourcePackage":false,"actualCompilationEstablished":false,"actualBackendBlocker":e}),false))};}
  return Ok((vec![],json!({"selectedLanguage":explicit,"completeTargetSourcePackage":false,"actualCompilationEstablished":false,"actualBackendBlocker":"Original authenticated service graph currently requires explicit local Python worker backend"}),false));
 }
 if explicit.is_none()||explicit==Some("python"){match py_effect_package(p,state,input,output,objective,effects){Ok(files)=>return Ok((files,json!({"selectedLanguage":"python","targetPlatform":"desktop-or-service-worker","completeTargetSourcePackage":true,"actualCompilationEstablished":false,"actualHostExecutionEstablished":false,"actualExternalNetworkExecuted":false,"sourceBoundEffectPackage":true,"durableJobJournal":"SQLite atomic state/result transaction, lease and revision fence","asyncExecution":"asyncio explicit worker","independentOriginalEffectCasesEmitted":effects["actualIndependentSourceEffectDataflowEvaluation"].as_array().map(Vec::len).unwrap_or(0),"generatedDurabilityLawCasesEmitted":2}),true)),Err(reason)=>return Ok((vec![],json!({"selectedLanguage":"python","completeTargetSourcePackage":false,"actualCompilationEstablished":false,"actualBackendBlocker":reason}),false))}}
 if explicit==Some("javascript"){match js_effect_package(p,state,input,output,objective,effects){Ok(files)=>return Ok((files,json!({"selectedLanguage":"javascript","targetPlatform":"node-desktop-or-service-worker","completeTargetSourcePackage":true,"actualCompilationEstablished":false,"actualHostExecutionEstablished":false,"actualExternalNetworkExecuted":false,"sourceBoundEffectPackage":true,"durableJobJournal":"node:sqlite atomic state/result transaction, lease and revision fence","asyncExecution":"Node explicit asynchronous worker","requiredHostRuntimeCapabilities":["node:sqlite DatabaseSync","fetch"],"actualRequiredHostRuntimeAvailabilityEstablished":false}),true)),Err(reason)=>return Ok((vec![],json!({"selectedLanguage":"javascript","completeTargetSourcePackage":false,"actualCompilationEstablished":false,"actualBackendBlocker":reason}),false))}}
 return Ok((vec![],json!({"selectedLanguage":explicit,"completeTargetSourcePackage":false,"actualCompilationEstablished":false,"actualBackendBlocker":"Requested target lacks a qualified source-bound desktop/service effect backend; no substitute language selected"}),false));
 }
 if prose.contains("polyglot")||prose.contains("cross-language")||prose.contains("cross language")||prose.contains("multi-package")||prose.contains("multi package"){
  return match partition::package(p,state,input,output,objective,donors,used){Ok((files,report))=>Ok((files,report,true)),Err(reason)=>Ok((vec![],json!({"selectedLanguage":"polyglot-local","targetPlatform":"local-multi-package","completeTargetSourcePackage":false,"actualCompilationEstablished":false,"actualBackendBlocker":reason}),false))};
 }
 let mut counts=BTreeMap::<String,usize>::new();for i in used{*counts.entry(donors[*i].language.clone()).or_default()+=1;}
 let mut order=if let Some(language)=explicit{vec![language]}else{let mut choices=vec![("rust",counts.get("rust").copied().unwrap_or(0)),("python",counts.get("python").copied().unwrap_or(0)),("javascript",counts.get("typescript").copied().unwrap_or(0)+counts.get("javascript").copied().unwrap_or(0))];choices.sort_by(|a,b|b.1.cmp(&a.1));choices.into_iter().map(|(x,_)|x).collect()};order.dedup();if explicit.is_none()&&(super::incremental_program_invention::requested(objective)||super::reactive_source_architecture::requested(objective)||super::source_inverse_architecture::requested(objective)){order.sort_by_key(|language|*language!="python");}if explicit.is_none()&&(relational_persistence::contract(output,objective,independent)?.is_some()||["background","asynchronous","async","queue","worker"].iter().any(|w|prose.contains(*w))&&["persistent","durable","restart","recover","persistence"].iter().any(|w|prose.contains(*w))){order.sort_by_key(|language|*language!="python");}
 let mut attempts=vec![];for language in order{let result=match language{"rust"=>rust_package(p,state,input,output,objective),"python"=>py_package(p,state,input,output,objective),"javascript"=>js_package(p,state,input,output,objective),_=>{match source_backends::emit(&json!({"program":p,"language":language})){Ok(source)=>{attempts.push(json!({"language":language,"nativeMechanismSourceLowered":true,"completePlatformPackageAvailable":false}));let files=source["generatedFiles"].as_array().cloned().unwrap_or_default();return Ok((files,json!({"selectedLanguage":language,"explicitOriginalTarget":explicit,"attempts":attempts,"originalSourceLanguageCounts":counts,"completeTargetSourcePackage":false,"actualCompilationEstablished":false}),false));},Err(e)=>Err(e)}}};
 match result{Ok(mut files)=>{attempts.push(json!({"language":language,"nativeSourcePackageLowered":true}));let relational=if language=="python"{relational_persistence::augment(&mut files,output,objective,independent)?}else{relational_persistence::contract(output,objective,independent)?.map(|mut plan|{plan["complete"]=json!(false);plan["unresolvedTargetRuntime"]=json!("Relational persistence currently lowered only to local Python SQLite backend");plan})};let complete=relational.as_ref().is_none_or(|r|r["complete"]==true);return Ok((files,json!({"selectedLanguage":language,"explicitOriginalTarget":explicit,"attempts":attempts,"originalSourceLanguageCounts":counts,"selectionBasis":"original target environment, actual compatible semantic lowering and acquired source language mix","actualCompilationEstablished":false,"completeTargetSourcePackage":complete,"derivedRelationalPersistence":relational}),complete));},Err(e)=>attempts.push(json!({"language":language,"nativeSourcePackageLowered":false,"actualBackendBlocker":e}))}}
 Ok((vec![],json!({"selectedLanguage":Value::Null,"explicitOriginalTarget":explicit,"attempts":attempts,"originalSourceLanguageCounts":counts,"actualCompilationEstablished":false}),false))
}
