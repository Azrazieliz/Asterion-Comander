//! General target-language emission from the same exact native program.
//! New backends are separate platform lowerings, never domain-specific
//! generators or external code models.
use super::{analysis,digest,nonempty,required};use serde_json::{json,Value};
pub(super) const TARGETS:&[&str]=&["rust","go","c","cpp","kotlin","java","python","typescript","javascript"];
pub(super) fn canonical(language:&str)->Option<&'static str>{match language.trim().to_ascii_lowercase().as_str(){
 "c"=>Some("c"),"rust"|"rs"=>Some("rust"),"go"|"golang"=>Some("go"),"cpp"|"c++"|"cxx"=>Some("cpp"),"kotlin"|"kt"=>Some("kotlin"),
 "java"=>Some("java"),"python"|"py"=>Some("python"),"typescript"|"ts"=>Some("typescript"),"javascript"|"js"=>Some("javascript"),_=>None
}}
pub(super) fn emit(request:&Value)->Result<Value,String>{
 let p=required(request,"program")?;analysis::pure_closed(p)?;
 let language=nonempty(request,"language")?.to_lowercase();
 let pin=digest("control.target-source-program",p)?;
 let class=format!("SourceProgram{}",&pin[..12]);
 let mut python_input_abi=Value::Null;let(path,source)=match language.as_str(){
  "rust"|"rs"=>("source_program.rs".into(),super::mechanism_rust::compile(p)?),
  "go"|"golang"=>("source_program.go".into(),super::mechanism_go::compile(p)?),
  "c"=>("source_program.c".into(),super::mechanism_c::compile(p)?),
  "cpp"|"c++"|"cxx"=>("source_program.cpp".into(),super::mechanism_cpp::compile(p)?),
  "kotlin"|"kt"=>(format!("{class}.kt"),super::mechanism_kotlin::compile(p,&class)?),
  "java"=>(format!("{class}.java"),super::mechanism_java::compile(p,&class)?),
  "python"|"py"=>{
   let mut paths=std::collections::BTreeSet::new();super::program_application::input_paths(p,&mut paths);
   if paths.iter().all(|v|v=="/problem"||v.starts_with("/problem/")){
    python_input_abi=json!("historical logical problem payload");let (expr,prelude)=super::python_backend::compile("",&json!({"parameters":["problem"]}),p)?;("source_program.py".into(),format!("{prelude}\ndef solve(problem):\n    return {expr}\n"))
   }else{
    // Exact complete input (including scalar root and unusual object keys)
    // is passed as one lexical value through the native source linker.
    let(functions,entry)=super::mechanism_linker::link(p,"python-target-full-input")?;
    let wrapper=super::program(json!({"op":"call","name":entry,"args":[{"op":"input","path":"/argument"}]}),&functions);
    python_input_abi=json!("exact complete native input value");let(expr,prelude)=super::python_backend::compile("",&json!({"parameters":["argument"]}),&wrapper)?;("source_program.py".into(),format!("{prelude}\ndef solve(argument):\n    return {expr}\n"))
   }
  },
  "typescript"|"ts"=>("source_program.ts".into(),super::mechanism_javascript::compile_typescript(p)?),
  "javascript"|"js"=>("source_program.js".into(),super::mechanism_javascript::compile_exact_i64_script(p)?),
  other=>return Err(format!("E_UNSUPPORTED: native source target {other}"))
 };
 Ok(json!({"schema":"asterion.control.native-target-source/1","state":"native-source-proposed","programDigest":pin,"language":language,"pythonInputAbi":python_input_abi,"generatedFiles":[{"path":path,"source":source,"sha256":asterion_store::persistence::hash(source.as_bytes())}],"nativeSourceLowered":true,"actualCompilationEstablished":false,"actualExecutionEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"generalLanguageQualified":false}))
}
