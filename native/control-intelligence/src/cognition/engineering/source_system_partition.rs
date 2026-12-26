//! Derive independent local package boundaries from the exact selected source
//! closures. All boundary calls retain the original one-record ABI and native
//! input/output shape. A generated coordinator never chooses shell commands
//! from its data; process dispatch is a fixed manifest of local package paths.
use super::*;

fn prefix_files(files:Vec<Value>,prefix:&str)->Result<Vec<Value>,String>{
 files.into_iter().map(|mut f|{let path=nonempty(&f,"path")?;f["path"]=json!(format!("{prefix}/{path}"));Ok(f)}).collect()
}
fn local_boundary(d:&Donor)->Value{json!({"kind":"record","fields":d.names.iter().map(|(k,v)|(k.clone(),v.clone())).collect::<BTreeMap<_,_>>(),"additional":false})}
const DISPATCH:&str=r#"
import json as _port_json
import pathlib as _port_path
import subprocess as _port_process
import sys as _port_sys
from interfaces import shape as _port_shape
_PORT_ROOT = _port_path.Path(__file__).resolve().parent
_PORTS = _port_json.loads((_PORT_ROOT / 'boundary_manifest.json').read_text(encoding='utf-8'))['ports']
def _asterion_local_port(name, value):
    spec = _PORTS[name]
    if not _port_shape(spec['input'], value):
        raise ValueError('input does not satisfy source boundary ' + name)
    directory = (_PORT_ROOT / spec['package']).resolve()
    if _PORT_ROOT not in directory.parents:
        raise ValueError('source boundary package path escaped')
    executable = _port_sys.executable if spec['language'] == 'python' else 'node'
    entry = 'cli.py' if spec['language'] == 'python' else 'cli.js'
    request = _port_json.dumps(value, ensure_ascii=False, allow_nan=False).encode('utf-8')
    if len(request) > 16 * 1024 * 1024:
        raise ValueError('source boundary request extent')
    completed = _port_process.run([executable, str(directory / entry)], input=request, stdout=_port_process.PIPE, stderr=_port_process.PIPE, cwd=directory, timeout=30, check=False)
    if completed.returncode != 0:
        raise RuntimeError('source boundary failure ' + name)
    if len(completed.stdout) > 16 * 1024 * 1024:
        raise ValueError('source boundary response extent')
    def reject_constant(value):
        raise ValueError('nonfinite source boundary response')
    result = _port_json.loads(completed.stdout, parse_constant=reject_constant)
    if not _port_shape(spec['output'], result):
        raise ValueError('result does not satisfy source boundary ' + name)
    return result
"#;

pub(super) fn package(p:&Value,state:Option<&str>,input:&Value,output:&Value,objective:&str,donors:&[Donor],used:&BTreeSet<usize>)->Result<(Vec<Value>,Value),String>{
 if !(2..=3).contains(&used.len()){return Err("E_SCOPE: local multi-package lowering currently admits two or three independently selected source closures".into());}
 let mut stubs=BTreeMap::new();let mut external=BTreeMap::new();let mut ports=BTreeMap::new();let mut files=vec![];let mut selected_languages=BTreeSet::new();let source_functions=p["functions"].as_object().ok_or("E_SCOPE: exact source functions required for package boundaries")?;
 let mut prior_exact=BTreeMap::new();
 for (ordinal,i) in used.iter().enumerate(){let d=&donors[*i];for(n,f)in &d.link{if prior_exact.insert(n.clone(),f.clone()).is_some()||source_functions.get(n)!=Some(f){return Err("E_INTEGRITY: source boundary does not match exact original linked closure".into());}}
  let original=d.link.get(&d.entry).ok_or("E_INTEGRITY: exact source entry")?;let parameter=original["parameters"].as_array().filter(|a|a.len()==1).and_then(|a|a[0].as_str()).ok_or("E_SCOPE: one-record source boundary ABI required")?;
  stubs.insert(d.entry.clone(),json!({"parameters":[parameter],"body":{"op":"var","name":parameter}}));let id=format!("port_{ordinal}");external.insert(d.entry.clone(),id.clone());
  let shape=local_boundary(d);let mut order=if matches!(d.language.as_str(),"javascript"|"typescript"){vec!["javascript","python"]}else{vec!["python","javascript"]};
  // When the goal requests a polyglot package, try an independently
  // lowerable second runtime before repeating the same one.
  if ordinal>0&&selected_languages.len()==1{order.sort_by_key(|x|selected_languages.contains(*x));}
  let mut worker=None;for language in order{let result=if language=="python"{py_package(&d.program,None,&shape,&d.return_shape,&format!("Original source port {}",d.symbol))}else{js_package(&d.program,None,&shape,&d.return_shape,&format!("Original source port {}",d.symbol))};if let Ok(v)=result{worker=Some((language,v));break;}}
  let (language,worker)=worker.ok_or("E_UNSUPPORTED: original source port lacks one-record local worker lowering")?;selected_languages.insert(language);
  let folder=format!("workers/{id}");files.extend(prefix_files(worker,&folder)?);ports.insert(id,json!({"package":folder,"language":language,"input":shape,"output":d.return_shape,"originalSourceRoot":d.root,"originalSourcePort":d.symbol,"originalProgramDigest":d.pin,"linkedEntry":d.entry}));
 }
 if p["functions"]!=json!(prior_exact){return Err("E_INTEGRITY: selected package contains an unclassified source closure".into());}
 if selected_languages.len()<2{return Err("E_UNSUPPORTED: requested polyglot source package could not lower two different worker runtimes".into());}
 let mut core=program(p["body"].clone(),&stubs);let (nodes,_)=analysis::inspect_nodes(&core,None)?;for n in nodes.iter().filter(|n|n.operation=="input"){let x=core.pointer_mut(&n.path).ok_or("E_INVARIANT: package coordinator public input path")?;let path=x["path"].as_str().unwrap_or("");*x=json!({"op":"input","path":format!("/argument{path}")});}
 analysis::pure_closed(&core)?;let(expr,prelude)=super::super::super::python_backend::compile_with_ports("",&json!({"parameters":["argument"]}),&core,&external)?;
 let coordinator=format!("{prelude}\n{DISPATCH}\ndef solve(argument):\n    return {expr}\n");
 // Build exactly the same top-level facade and atomic state store. The
 // separately emitted local port functions are the only dispatch authority.
 let shell=program(json!({"op":"input","path":"/argument"}),&BTreeMap::new());let mut outer=py_package(&shell,state,input,output,objective)?;
 for f in &mut outer{if f["path"]=="engine.py"{*f=file("engine.py",coordinator.clone());}}
 let manifest=json!({"schema":"asterion.control.local-source-package-boundaries/1","ports":ports,"originalProgramDigest":digest("control.target-source-program",p)?,"coordinatorArgumentInterface":input,"coordinatorResultInterface":output,"stateField":state,"commitLifecycle":"only top-level output after all pure local child calls succeed; optional explicit state-store transaction","transport":"fixed local process command, exact JSON record, one reply; no shell or network"});
 files.push(file("boundary_manifest.json",manifest.to_string()));files.extend(outer);if files.len()>32{return Err("E_RESOURCE: local source package file extent".into());}
 Ok((files,json!({"selectedLanguage":"polyglot-local","targetPlatform":"local-multi-package","completeTargetSourcePackage":true,"actualCompilationEstablished":false,"actualHostExecutionEstablished":false,"sourceBoundaryManifest":manifest,"actualSourceClosuresPartitioned":used.len(),"actualWorkerLanguages":selected_languages,"coordinatorLanguage":"python","noAmbientExternalEffectsExecuted":true})))
}
#[cfg(test)]
mod tests{
 use super::*;
 fn source(name:&str,operator:&str,language:&str)->Donor{
  let p=program(json!({"op":"integer","operator":operator,"args":[{"op":"input","path":"/x"},{"op":"const","value":2}]}),&BTreeMap::new());let(link,entry)=mechanism_linker::link(&p,name).unwrap();Donor{root:name.into(),symbol:name.into(),language:language.into(),program:p.clone(),names:vec![("x".into(),json!({"kind":"integer"}))],return_shape:json!({"kind":"integer"}),source_binding:json!({}),link,entry,pin:digest("control.target-source-program",&p).unwrap()}
 }
 #[test]fn partition_exact_two_stage_source_dataflow_into_distinct_worker_runtimes(){
  let donors=[source("a","add","python"),source("b","mul","javascript")];let mut fs=BTreeMap::new();for d in &donors{fs.extend(d.link.clone());}
  let stage=json!({"op":"call","name":donors[0].entry,"args":[{"op":"record","fields":{"x":{"op":"input","path":"/start"}}}]});let p=program(json!({"op":"record","fields":{"result":{"op":"call","name":donors[1].entry,"args":[{"op":"record","fields":{"x":stage}}]}}}),&fs);
  let input=json!({"kind":"record","fields":{"start":{"kind":"integer"}},"additional":false});let output=json!({"kind":"record","fields":{"result":{"kind":"integer"}},"additional":false});let (files,report)=package(&p,None,&input,&output,"Build a polyglot local project",&donors,&BTreeSet::from([0,1])).unwrap();
  assert_eq!(report["actualSourceClosuresPartitioned"],2);assert!(files.iter().any(|f|f["path"]=="workers/port_0/cli.py"));assert!(files.iter().any(|f|f["path"]=="workers/port_1/cli.js"));let engine=files.iter().find(|f|f["path"]=="engine.py").unwrap()["source"].as_str().unwrap();assert!(engine.contains("_asterion_local_port(\"port_0\""));assert!(engine.contains("_asterion_local_port(\"port_1\""));
 }
}
