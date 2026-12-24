//! A compiler bridge for pure Python JSON constructor functions. CPython's
//! parser supplies syntax only; native code resolves dependencies, lexical
//! parameters, conditionals, structured values and source reconstruction.
//! No Python execution, file access or model is used here.
use super::{analysis, digest, nonempty, required};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn raw_digest(source:&str)->String{format!("{:x}",Sha256::digest(source.as_bytes()))}
pub(super) fn kind(node:&Value)->&str{node["_type"].as_str().unwrap_or("")}
pub(super) fn name(value:&Value)->Result<String,String>{
    let name=value.as_str().ok_or("E_TYPE: Python identifier")?;let mut chars=name.chars();
    if !chars.next().is_some_and(|c|c=='_'||c.is_alphabetic())||!chars.all(|c|c=='_'||c.is_alphanumeric())||
        ["False","None","True","and","as","assert","async","await","break","class","continue","def","del","elif","else","except","finally","for","from","global","if","import","in","is","lambda","nonlocal","not","or","pass","raise","return","try","while","with","yield"].contains(&name){
        return Err("E_SYNTAX: supported Python identifier".into());
    }Ok(name.into())
}
pub(super) fn offset(source:&str,line:&Value,column:&Value)->Result<usize,String>{
    let line=line.as_u64().filter(|n|*n>0).ok_or("E_SOURCE: Python line span")? as usize;
    let column=column.as_u64().ok_or("E_SOURCE: Python byte column")? as usize;
    let starts=super::python_syntax::line_starts(source);
    let start=*starts.get(line-1).ok_or("E_SOURCE: Python span outside original bytes")?;
    let limit=starts.get(line).copied().unwrap_or(source.len());
    start.checked_add(column).filter(|n|*n<=limit&&source.is_char_boundary(*n))
        .ok_or("E_SOURCE: exact UTF-8 byte column".into())
}
pub(crate) fn import(request:&Value)->Result<Value,String>{
    if request.get("definitions").is_some() {
        return super::python_frontend::import(request);
    }
    let source=required(request,"source")?.as_str().ok_or("E_TYPE: exact original Python source")?;
    let definitions=super::python_syntax::definitions(source,request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20))?;
    let mut native=request.clone();
    native["definitions"]=definitions;
    let mut imported=super::python_frontend::import(&native)?;
    imported["binding"]["parserAuthority"]=json!("native RustPython syntax from exact supplied bytes; native semantic lowering");
    imported["binding"]["sourceAstDerivedFromOriginalBytes"]=json!(true);
    Ok(imported)
}

pub(crate) fn literal(value:&Value)->Result<String,String>{
    Ok(match value{
        Value::Null=>"None".into(),Value::Bool(b)=>if *b{"True"}else{"False"}.into(),Value::Number(n)=>n.to_string(),Value::String(s)=>serde_json::to_string(s).map_err(|e|e.to_string())?,
        Value::Array(values)=>format!("[{}]",values.iter().map(literal).collect::<Result<Vec<_>,_>>()?.join(", ")),
        Value::Object(values)=>format!("{{{}}}",values.iter().map(|(k,v)|Ok(format!("{}: {}",literal(&json!(k))?,literal(v)?))).collect::<Result<Vec<_>,String>>()?.join(", ")),
    })
}
fn render(node:&Value,parameters:&BTreeSet<String>,scope:&BTreeMap<String,String>,functions:&Value,stack:&mut BTreeSet<String>,depth:usize)->Result<String,String>{
    if depth>256{return Err("E_RESOURCE: native Python expression reconstruction stack".into());}
    let child=|key:&str,stack:&mut BTreeSet<String>|render(&node[key],parameters,scope,functions,stack,depth+1);
    Ok(match node["op"].as_str().unwrap_or(""){
        "const"=>literal(&node["value"])?,
        "input"=>{
            let pointer=node["path"].as_str().unwrap_or("");
            let id=pointer.strip_prefix('/').filter(|v|!v.contains('/')).ok_or("E_UNSUPPORTED: Python reconstruction requires named input parameters")?.replace("~1","/").replace("~0","~");
            if !parameters.contains(&id){return Err("E_SCOPE: reconstructed input is not an original function parameter".into());}name(&json!(id))?
        },
        "var"=>{let id=nonempty(node,"name")?;scope.get(&id).cloned().ok_or("E_SCOPE: reconstructed lexical parameter")?},
        "record"=>format!("{{{}}}",node["fields"].as_object().ok_or("E_TYPE: reconstructed record")?.iter().map(|(k,v)|
            Ok(format!("{}: {}",literal(&json!(k))?,render(v,parameters,scope,functions,stack,depth+1)?))).collect::<Result<Vec<_>,String>>()?.join(", ")),
        "array"=>format!("[{}]",node["items"].as_array().ok_or("E_TYPE: reconstructed list")?.iter().map(|v|render(v,parameters,scope,functions,stack,depth+1)).collect::<Result<Vec<_>,_>>()?.join(", ")),
        "merge"=>{if node["replace"]!=true{return Err("E_UNSUPPORTED: Python dict reconstruction requires explicit replacement semantics".into());}
            format!("{{{}}}",node["args"].as_array().ok_or("E_TYPE: reconstructed dictionary composition")?.iter().map(|v|
                Ok(format!("**({})",render(v,parameters,scope,functions,stack,depth+1)?))).collect::<Result<Vec<_>,String>>()?.join(", "))},
        "if"=>format!("({} if {} else {})",child("then",stack)?,child("condition",stack)?,child("else",stack)?),
        "compare"=>{
            let args=node["args"].as_array().filter(|a|a.len()==2).ok_or("E_TYPE: reconstructed comparison")?;
            let op=match node["operator"].as_str().unwrap_or(""){"eq"=>"==","ne"=>"!=","lt"=>"<","le"=>"<=","gt"=>">","ge"=>">=","in"=>"in",_=>return Err("E_UNSUPPORTED: reconstructed comparator".into())};
            format!("({} {op} {})",render(&args[0],parameters,scope,functions,stack,depth+1)?,render(&args[1],parameters,scope,functions,stack,depth+1)?)},
        "and"|"or"=>{
            let op=node["op"].as_str().unwrap();let values=node["items"].as_array().ok_or("E_TYPE: reconstructed boolean composition")?;
            if values.is_empty(){if op=="and"{"True".into()}else{"False".into()}}else{format!("({})",values.iter().map(|v|render(v,parameters,scope,functions,stack,depth+1)).collect::<Result<Vec<_>,_>>()?.join(&format!(" {op} ")))}}
        "not"=>format!("(not {})",child("value",stack)?),"at"=>format!("({})[{}]",child("value",stack)?,child("key",stack)?),"length"=>format!("len({})",child("value",stack)?),
        "call"=>{
            let id=nonempty(node,"name")?;if !stack.insert(id.clone()){return Err("E_UNSUPPORTED: recursive source reconstruction requires an admitted definition block".into());}
            let f=functions.get(&id).ok_or("E_DEPENDENCY: reconstructed function body unavailable")?;
            let names=f["parameters"].as_array().ok_or("E_TYPE: reconstructed function parameters")?;
            let args=node["args"].as_array().filter(|a|a.len()==names.len()).ok_or("E_TYPE: reconstructed owned call arity")?;
            let mut local=BTreeMap::new();for(n,a)in names.iter().zip(args){local.insert(name(n)?,format!("({})",render(a,parameters,scope,functions,stack,depth+1)?));}
            let result=render(&f["body"],parameters,&local,functions,stack,depth+1)?;stack.remove(&id);result},
        other=>return Err(format!("E_UNSUPPORTED: Python reconstruction has no verified spelling for {other}")),
    })
}

pub(crate) fn emit(request:&Value)->Result<Value,String>{
    let source=required(request,"source")?.as_str().ok_or("E_TYPE: exact original Python source")?;let binding=required(request,"binding")?;
    if binding["schema"]!="asterion.control.python-source-binding/1"||binding["sourceSha256"]!=raw_digest(source){return Err("E_REVISION: original Python source changed since semantic import".into());}
    if binding["sourceDeclaredExceptionOutcomes"]==true{return Err("E_UNSUPPORTED: exact Python exception reconstruction has not been independently qualified; original source remains unchanged".into());}
    let source_program=required(request,"program")?;analysis::pure_closed(source_program)?;
    let parameters:BTreeSet<String>=serde_json::from_value(binding["parameters"].clone()).map_err(|e|format!("E_TYPE: imported Python signature: {e}"))?;
    let rendered=if binding["signature"]["vararg"].is_string()||binding["signature"]["ellipsisParameters"].as_array().is_some_and(|v|!v.is_empty()){Err("E_UNSUPPORTED: entry signature requires explicit value projection".into())}else{render(&source_program["body"],&parameters,&BTreeMap::new(),&source_program["functions"],&mut BTreeSet::new(),0)};
    let(text,prelude)=match rendered{
        Ok(text)=>(text,String::new()),
        Err(error) if !error.starts_with("E_RESOURCE:")=>super::python_backend::compile(source,binding,source_program)?,
        Err(error)=>return Err(error),
    };
    let text=if binding["replacementKind"]=="function-statements"{format!("return {text}")}else{text};
    let start=binding["expressionStartByte"].as_u64().ok_or("E_SOURCE: expression start")? as usize;let end=binding["expressionEndByte"].as_u64().ok_or("E_SOURCE: expression end")? as usize;
    if start>end||!source.is_char_boundary(start)||!source.is_char_boundary(end)||end>source.len()||binding["originalExpression"]!=source[start..end]{return Err("E_REVISION: exact original Python expression span changed".into());}
    let definition=if prelude.is_empty(){start}else{binding["definitionStartByte"].as_u64().ok_or("E_SOURCE: imported function definition start required for owned helper insertion")? as usize};
    if definition>start||!source.is_char_boundary(definition){return Err("E_SOURCE: exact owned helper insertion point".into());}
    if !prelude.is_empty()&&source[..definition].chars().next_back().is_some_and(|c|c!='\n'){
        return Err("E_UNSUPPORTED: owned helper definitions require an original top-level function".into());
    }
    let mut replacement=String::with_capacity(source.len()-end+start+text.len()+prelude.len());
    replacement.push_str(&source[..definition]);replacement.push_str(&prelude);replacement.push_str(&source[definition..start]);
    replacement.push_str(&text);replacement.push_str(&source[end..]);
    Ok(json!({"state":"source-proposed","language":"python","sourcePath":binding["sourcePath"],"entry":binding["entry"],
        "beforeSha256":raw_digest(source),"afterSha256":raw_digest(&replacement),"replacementSource":replacement,
        "patch":{"startByte":start,"endByte":end,"before":&source[start..end],"after":text},"nativeAuthoredSource":true,
        "helperInsertion":if prelude.is_empty(){Value::Null}else{json!({"startByte":definition,"text":prelude,"origin":"externally developed generic compiler runtime plus native lowering of ordinary WP09 functions and control flow"})},
        "sourceConstruction":{"targetSpecificExpressions":"native compiler lowering of the selected ordinary WP09 candidate",
            "genericRuntimePrelude":if prelude.is_empty(){"not required"}else{"externally developed compiler infrastructure, copied during native emission"},
            "targetCorrectionTemplateSupplied":false},
        "programDigest":digest("control.engineering.source",source_program)?,"retainedSignature":binding["parameters"],"importsAdded":false,
        "written":false,"publicationAuthorized":false,"verificationRequired":["host Python parse/compile","independent behavioral equivalence to constructed program","prior supported behavior retention"],
        "sourceProfile":binding["profile"],"generalPythonEngineeringQualified":false}))
}
