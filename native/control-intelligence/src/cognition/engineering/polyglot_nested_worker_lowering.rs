//! Lower original nested source calls to fixed local component-process ports.
//! The existing canonical wire frame is reused. Each bridge call's caller
//! and callee are generated from the exact selected DAG, never from input.
//! Child processes delegate only to the same reviewed root dispatcher.
use super::*;
type R<T>=Result<T,String>;
fn replace_file(files:&mut Vec<Value>,path:&str,text:String)->R<()>{let file=files.iter_mut().find(|f|f["path"]==path).ok_or("E_INTEGRITY: nested worker source path missing")?;*file=worker_file(path,text);Ok(())}
fn class_port(id:&str)->String{format!("Nested{}",id.split('_').filter(|s|!s.is_empty()).map(|s|{let mut chars=s.chars();chars.next().map(|c|c.to_ascii_uppercase().to_string()+chars.as_str()).unwrap_or_default()}).collect::<String>())}
fn bridge(coordinator:&str)->R<(&'static str,&'static str)>{match coordinator{"python"=>Ok(("python3","../../component_callback.py")),"javascript"=>Ok(("node","../../component_callback.cjs")),_=>Err("E_UNSUPPORTED: original nested callback coordinator transport".into())}}
fn validated_ports(ports:&BTreeMap<String,String>,caller:&str)->R<()>{let valid=|id:&str|id.strip_prefix("port_").is_some_and(|s|!s.is_empty()&&s.bytes().all(|c|c.is_ascii_digit()));if !valid(caller)||ports.values().any(|id|!valid(id)){return Err("E_INTEGRITY: exact nested source port identity".into());}Ok(())}
const PY_BRIDGE:&str=r#"
def _asterion_local_port(name,value):
    if name not in NESTED_PORTS: raise ValueError('unknown source dependency callback')
    exe=os.environ.get('ASTERION_COMPONENT_CALLBACK_EXECUTABLE',BRIDGE_EXECUTABLE)
    timeout=int(os.environ.get('ASTERION_COMPONENT_TIMEOUT_MS','30000'))
    if timeout<=0:raise ValueError('explicit callback timeout extent')
    done=subprocess.run([exe,BRIDGE_SCRIPT,CALLER,name],input=encode(value),stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,timeout=timeout/1000,check=False)
    if done.returncode!=0 or not done.stdout or len(done.stdout)>MAX+1:raise RuntimeError('nested component callback failed')
    output=decode(done.stdout[1:])
    if done.stdout[0]!=0:raise RuntimeError('nested component rejected callback')
    return output
"#;
const JS_BRIDGE:&str=r#"
export function callback(name,value){
 if(!PORTS.includes(name))throw Error('unknown source dependency callback');
 const timeout=Number(process.env.ASTERION_COMPONENT_TIMEOUT_MS||30000);
 if(!Number.isSafeInteger(timeout)||timeout<=0)throw Error('explicit callback timeout extent');
 const result=child.spawnSync(process.env.ASTERION_COMPONENT_CALLBACK_EXECUTABLE||BRIDGE_EXECUTABLE,[BRIDGE_SCRIPT,CALLER,name],{input:wireEncode(value),maxBuffer:WMAX+1,timeout,shell:false,windowsHide:true});
 if(result.error||result.status!==0||!result.stdout||!result.stdout.length||result.stdout.length>WMAX+1)throw Error('nested component callback failed');
 const output=wireDecode(result.stdout.subarray(1));if(result.stdout[0]!==0)throw Error('nested component rejected callback');return output;
}
"#;
const RUST_BRIDGE:&str=r#"
fn callback(name:&str,value:&V)->R<V>{
 if !NESTED_PORTS.contains(&name){return Err("unknown source dependency callback".into());}
 use std::process::{Command,Stdio};
 let mut raw=vec![];put(&mut raw,value,0)?;
 let executable=std::env::var("ASTERION_COMPONENT_CALLBACK_EXECUTABLE").unwrap_or_else(|_|BRIDGE_EXECUTABLE.into());
 let mut child=Command::new(executable).args([BRIDGE_SCRIPT,CALLER,name]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e|e.to_string())?;
 let written=child.stdin.take().ok_or("nested callback stdin").and_then(|mut pipe|pipe.write_all(&raw).map_err(|_|"nested callback write"));
 if let Err(e)=written{let _=child.kill();let _=child.wait();return Err(e.into());}
 let mut response=vec![];let read=child.stdout.take().ok_or("nested callback stdout").and_then(|pipe|pipe.take((MAX+2)as u64).read_to_end(&mut response).map_err(|_|"nested callback read"));
 if read.is_err()||response.is_empty()||response.len()>MAX+1{let _=child.kill();let _=child.wait();return Err("nested callback frame extent".into());}
 if !child.wait().map_err(|e|e.to_string())?.success(){return Err("nested callback process failure".into());}
 let mut r=Reader{b:&response[1..],at:0};let answer=r.value(0)?;if r.at!=response.len()-1||response[0]!=0{return Err("nested component rejected callback".into());}Ok(answer)
}
"#;
const JVM_BRIDGE:&str=r#"
 static Object callback(String name,Object value){
   if(!NESTED_PORTS.contains(name))throw new IllegalArgumentException("unknown source dependency callback");
   Process child=null;
   try{
    ByteArrayOutputStream o=new ByteArrayOutputStream();DataOutputStream w=new DataOutputStream(o);write(w,value,0);
    String executable=System.getenv("ASTERION_COMPONENT_CALLBACK_EXECUTABLE");if(executable==null||executable.isEmpty())executable=BRIDGE_EXECUTABLE;
    child=new ProcessBuilder(executable,BRIDGE_SCRIPT,CALLER,name).redirectError(ProcessBuilder.Redirect.DISCARD).start();
    try(OutputStream pipe=child.getOutputStream()){pipe.write(o.toByteArray());}
    byte[] raw;try(InputStream pipe=child.getInputStream()){raw=pipe.readNBytes(MAX+2);}
    if(raw.length==0||raw.length>MAX+1||child.waitFor()!=0)throw new IOException("nested callback frame extent");
    DataInputStream r=new DataInputStream(new ByteArrayInputStream(raw,1,raw.length-1));Object result=read(r,0);if(raw[0]!=0||r.available()!=0)throw new IOException("nested component rejected callback");return result;
   }catch(Exception e){if(child!=null&&child.isAlive())child.destroyForcibly();throw new IllegalStateException("nested source component call failed",e);}
 }
"#;
/// All generated call bridges use fixed manifest entry identities. Worker
/// code itself still contains the original lexical branch/call placement.
pub(super) fn lower(p:&Value,language:&str,ports:&BTreeMap<String,String>,caller:&str,coordinator:&str)->R<(Vec<Value>,Value)>{
 if ports.is_empty(){return super::lower(p,language);}validated_ports(ports,caller)?;let(exe,script)=bridge(coordinator)?;
 if !matches!(language,"python"|"javascript"|"typescript"|"rust"|"go"|"java"|"kotlin"){return Err("E_UNSUPPORTED: selected nested source boundary target lacks exact fixed local callback lowering; leaf targets remain available".into());}
 let(mut files,mut manifest)=super::lower(p,language)?;let source_path=nonempty(&files[0],"path")?;let ids=ports.values().cloned().collect::<Vec<_>>();let js_ids=json!(ids);
 let py_constants=format!("import os,subprocess\nfrom wire import encode,decode,MAX\nNESTED_PORTS={}\nCALLER={}\nBRIDGE_EXECUTABLE={}\nBRIDGE_SCRIPT={}\n",js_ids,json!(caller),json!(exe),json!(script));
 let js_constants=format!("import child from 'node:child_process';\nconst PORTS={},CALLER={},BRIDGE_EXECUTABLE={},BRIDGE_SCRIPT={};\n",js_ids,json!(caller),json!(exe),json!(script));
 let rust_constants=format!("const NESTED_PORTS:&[&str]=&[{}];\nconst CALLER:&str={};\nconst BRIDGE_EXECUTABLE:&str={};\nconst BRIDGE_SCRIPT:&str={};\n",ids.iter().map(|v|format!("{v:?}")).collect::<Vec<_>>().join(","),json!(caller),json!(exe),json!(script));
 let jvm_constants=format!("static final Set<String> NESTED_PORTS=Set.of({});\nstatic final String CALLER={},BRIDGE_EXECUTABLE={},BRIDGE_SCRIPT={};\n",ids.iter().map(|v|json!(v).to_string()).collect::<Vec<_>>().join(","),json!(caller),json!(exe),json!(script));
 let commands=match language{
 "python"=>{let mut core=p.clone();let(nodes,_)=analysis::inspect_nodes(&core,None)?;for n in nodes.iter().filter(|n|n.operation=="input"){let x=core.pointer_mut(&n.path).ok_or("E_INTEGRITY: nested Python public projection")?;let path=x["path"].as_str().unwrap_or("");*x=json!({"op":"input","path":format!("/argument{path}")});}
 let(expr,prelude)=super::super::super::python_backend::compile_with_ports("",&json!({"parameters":["argument"]}),&core,ports)?;
 replace_file(&mut files,&source_path,format!("from worker_callback import _asterion_local_port\n{prelude}\ndef solve(argument):\n    return {expr}\n"))?;
 files.push(worker_file("worker_callback.py",format!("{py_constants}{PY_BRIDGE}")));
 vec![descriptor("python3",vec!["-m".into(),"py_compile".into(),source_path.clone(),"worker.py".into(),"wire.py".into(),"worker_callback.py".into()])]},
 "javascript"=>{let mut source=super::super::super::mechanism_javascript::compile_ports(p,false,ports)?;
 for id in &ids{source=source.replace(&format!("./{id}.js"),&format!("./{id}.mjs"));files.push(worker_file(&format!("{id}.mjs"),format!("import {{callback}} from './worker_callback.mjs';\nexport function solve(value){{return callback({},value);}}\n",json!(id))));}
 replace_file(&mut files,&source_path,source)?;files.push(worker_file("package.json",json!({"type":"module","private":true}).to_string()));
 files.push(worker_file("worker_callback.mjs",format!("{js_constants}{JS_WIRE}\n{JS_BRIDGE}")));
 files.push(worker_file("worker.mjs",format!("import fs from 'node:fs';\nimport {{solve}} from './{source_path}';\n{JS_WIRE}\nwireMain(fs,solve);\n")));
 manifest["runtimeArgv"]=json!(["worker.mjs"]);files.iter().filter_map(|f|f["path"].as_str()).filter(|p|p.ends_with(".js")||p.ends_with(".mjs")).map(|p|descriptor("node",vec!["--check".into(),p.into()])).collect()},
 "typescript"=>{let source=super::super::super::mechanism_javascript::compile_ports(p,true,ports)?;replace_file(&mut files,&source_path,source)?;
 // The compiler sees an exact declaration for a generated source bridge;
 // the emitted JavaScript imports the source bridge in its output folder.
 // No external package, type provider or npm install is required.
 for id in &ids{files.push(worker_file(&format!("{id}.d.ts"),"export declare function solve(value: any): any;\n".into()));files.push(worker_file(&format!("build/{id}.js"),format!("import {{callback}} from '../worker_callback.mjs';\nexport function solve(value){{return callback({},value);}}\n",json!(id))));}
 files.push(worker_file("worker_callback.mjs",format!("{js_constants}{JS_WIRE}\n{JS_BRIDGE}")));
 vec![descriptor("tsc",vec!["--target".into(),"ES2022".into(),"--module".into(),"NodeNext".into(),"--moduleResolution".into(),"NodeNext".into(),"--outDir".into(),"build".into(),source_path.clone()]),descriptor("node",vec!["--check".into(),"worker_callback.mjs".into()])]},
 "go"=>{let source=super::super::super::mechanism_go::compile_partition(p,None,ports)?;replace_file(&mut files,&source_path,source)?;
 let mut callback=format!("package main\nimport(\"bytes\";\"context\";\"os\";\"os/exec\";\"strconv\";\"time\")\nconst nestedCaller={}\nconst nestedExecutable={}\nconst nestedScript={}\n",json!(caller),json!(exe),json!(script));
 callback.push_str(r#"func nestedCallback(name string,value V)V{
  exe:=os.Getenv("ASTERION_COMPONENT_CALLBACK_EXECUTABLE");if exe==""{exe=nestedExecutable}
  timeout:=30000;if raw:=os.Getenv("ASTERION_COMPONENT_TIMEOUT_MS");raw!=""{n,e:=strconv.Atoi(raw);if e!=nil||n<=0{panic("explicit callback timeout extent")};timeout=n}
  if int64(timeout)>int64(^uint64(0)>>1)/int64(time.Millisecond){panic("callback timeout extent")}
  ctx,cancel:=context.WithTimeout(context.Background(),time.Duration(timeout)*time.Millisecond);defer cancel()
  input:=&bytes.Buffer{};wireWrite(input,value,0);cmd:=exec.CommandContext(ctx,exe,nestedScript,nestedCaller,name);cmd.Stdin=input
  raw,e:=cmd.Output();if e!=nil||len(raw)==0||len(raw)>wireMax+1{panic("nested component callback failed")}
  r:=bytes.NewReader(raw[1:]);result:=wireRead(r,0);if raw[0]!=0||r.Len()!=0{panic("nested component rejected callback")};return result
}
"#);
 for id in &ids{callback.push_str(&format!("func {id}_solve(value V)V{{return nestedCallback({},value)}}\n",json!(id)));}
 files.push(worker_file("worker_callback.go",callback));vec![descriptor("go",vec!["build".into(),"-o".into(),"worker".into(),source_path.clone(),"worker.go".into(),"worker_callback.go".into()])]},
 "rust"=>{let source=super::super::super::mechanism_rust::compile_partition(p,ports,false,&ids)?;replace_file(&mut files,&source_path,source)?;
 for id in &ids{files.push(worker_file(&format!("source_program/{id}.rs"),format!("pub(super) fn solve(value:&super::V)->Result<super::V,String>{{super::super::callback({},value)}}\n",json!(id))));}
 replace_file(&mut files,"worker.rs",format!("{RUST_WIRE}\n{rust_constants}\n{RUST_BRIDGE}"))?;
 vec![descriptor("rustc",vec!["--edition=2021".into(),"worker.rs".into(),"-o".into(),"worker".into()])]},
 "java"|"kotlin"=>{let class=source_path.rsplit_once('.').map(|x|x.0).ok_or("E_INTEGRITY: nested JVM source class")?;let mapped=ports.iter().map(|(name,id)|(name.clone(),class_port(id))).collect::<BTreeMap<_,_>>();
 let source=if language=="java"{super::super::super::mechanism_java::compile_ports(p,class,&mapped)?}else{super::super::super::mechanism_kotlin::compile_ports(p,class,&mapped)?};replace_file(&mut files,&source_path,source)?;
 let full=JVM_WIRE.replace("WORKER_CLASS",class);let close=full.rfind('}').ok_or("E_INTEGRITY: nested JVM worker close")?;let worker=format!("{}\n{jvm_constants}\n{JVM_BRIDGE}\n}}\n",&full[..close]);replace_file(&mut files,"WireWorker.java",worker)?;
 let mut wrapper_paths=vec![];for id in &ids{let name=class_port(id);let (path,text)=if language=="java"{(format!("{name}.java"),format!("public final class {name} {{public static Object solve(Object value){{return WireWorker.callback({},value);}}}}\n",json!(id)))}else{(format!("{name}.kt"),format!("object {name} {{@JvmStatic fun solve(value:Any?):Any?=WireWorker.callback({},value)}}\n",json!(id)))};wrapper_paths.push(path.clone());files.push(worker_file(&path,text));}
 if language=="java"{let mut args=vec![source_path.clone(),"WireWorker.java".into()];args.extend(wrapper_paths);vec![descriptor("javac",args)]}else{let mut args=vec![source_path.clone(),"WireWorker.java".into()];args.extend(wrapper_paths);args.extend(["-include-runtime".into(),"-d".into(),"mechanism.jar".into()]);vec![descriptor("kotlinc",args),descriptor("javac",vec!["-cp".into(),"mechanism.jar".into(),"WireWorker.java".into()])]}},
 _=>unreachable!()};
 manifest["actualBuildCommands"]=json!(commands);manifest["actualNestedCallerPortIdentity"]=json!(caller);manifest["actualNestedComponentPortIds"]=json!(ids);manifest["actualNestedCallbackCoordinatorLanguage"]=json!(coordinator);manifest["actualSourceBackendProgramDigest"]=json!(digest("control.target-source-program",p)?);manifest["actualNestedDynamicCallPositionPreserved"]=json!(true);manifest["actualNestedCallbackHostExecutionEstablished"]=json!(false);Ok((files,manifest))
}
