//! A compiler bridge for pure Python JSON constructor functions. CPython's
//! parser supplies syntax only; native code resolves dependencies, lexical
//! parameters, conditionals, structured values and source reconstruction.
//! No Python execution, file access or model is used here.
use super::{analysis, digest, nonempty, program, required};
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
    let column=column.as_u64().ok_or("E_SOURCE: Python byte column")? as usize;let mut start=0usize;
    for(index,text)in source.split_inclusive('\n').enumerate(){
        if index+1==line{let point=start.checked_add(column).filter(|n|*n<=start+text.len()&&source.is_char_boundary(*n)).ok_or("E_SOURCE: exact UTF-8 byte column")?;return Ok(point);}
        start+=text.len();
    }Err("E_SOURCE: Python span outside original bytes".into())
}
fn return_expression(function:&Value)->Result<&Value,String>{
    if kind(function)!="FunctionDef"||function["decorator_list"].as_array().is_some_and(|v|!v.is_empty()){
        return Err("E_UNSUPPORTED: undecorated pure Python function required".into());
    }
    let body=function["body"].as_array().ok_or("E_SYNTAX: Python function body")?;
    let statements=body.iter().filter(|n|!(kind(n)=="Expr"&&kind(&n["value"])=="Constant"&&n["value"]["value"].is_string())).collect::<Vec<_>>();
    if statements.len()!=1||kind(statements[0])!="Return"{return Err("E_UNSUPPORTED: constructor profile admits one expression return (with optional docstring)".into());}
    required(statements[0],"value")
}
fn parameters(function:&Value)->Result<Vec<String>,String>{
    let args=&function["args"];
    if !args["vararg"].is_null()||!args["kwarg"].is_null()||args["kwonlyargs"].as_array().is_some_and(|v|!v.is_empty()){
        return Err("E_UNSUPPORTED: explicit positional constructor parameters required".into());
    }
    let mut result=Vec::new();for field in ["posonlyargs","args"]{for arg in args[field].as_array().ok_or("E_SYNTAX: Python argument list")?{result.push(name(&arg["arg"])?);}}
    let unique:BTreeSet<_>=result.iter().collect();if unique.len()!=result.len(){return Err("E_SYNTAX: duplicate Python parameter".into());}Ok(result)
}

struct Compiler<'a>{definitions:&'a BTreeMap<String,Value>,functions:BTreeMap<String,Value>,active:BTreeSet<String>,used:BTreeSet<String>}
impl<'a> Compiler<'a>{
    fn function(&mut self,id:&str)->Result<(),String>{
        if self.functions.contains_key(id){return Ok(());}
        if !self.active.insert(id.into()){return Err("E_UNSUPPORTED: recursive Python constructor dependency requires a separately verified recursion profile".into());}
        let definition=self.definitions.get(id).ok_or_else(||format!("E_DEPENDENCY: Python constructor {id} is not in the exact parsed source"))?.clone();
        let params=parameters(&definition)?;let scope=params.iter().map(|p|(p.clone(),json!({"op":"var","name":p}))).collect();
        let body=self.expression(return_expression(&definition)?,&scope,0)?;
        self.functions.insert(id.into(),json!({"parameters":params,"body":body}));self.active.remove(id);self.used.insert(id.into());Ok(())
    }
    fn expression(&mut self,node:&Value,scope:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{
        if depth>256{return Err("E_RESOURCE: native Python constructor compiler stack".into());}
        Ok(match kind(node){
            "Name"=>{let id=name(&node["id"])?;scope.get(&id).cloned().ok_or_else(||format!("E_SCOPE: Python global {id} has no declared original value"))?},
            "Constant"=>{let value=required(node,"value")?;if value.is_array()||value.is_object(){return Err("E_UNSUPPORTED: actual JSON scalar Python constant".into());}json!({"op":"const","value":value})},
            "List"|"Tuple"=>json!({"op":"array","items":node["elts"].as_array().ok_or("E_SYNTAX: Python sequence")?.iter()
                .map(|v|self.expression(v,scope,depth+1)).collect::<Result<Vec<_>,_>>()?}),
            "Dict"=>{
                let keys=node["keys"].as_array().ok_or("E_SYNTAX: Python dictionary keys")?;
                let values=node["values"].as_array().filter(|v|v.len()==keys.len()).ok_or("E_SYNTAX: Python dictionary values")?;
                let mut components=Vec::new();let mut fields=serde_json::Map::new();
                for(key,value)in keys.iter().zip(values){
                    if key.is_null(){
                        if !fields.is_empty(){components.push(json!({"op":"record","fields":std::mem::take(&mut fields)}));}
                        components.push(self.expression(value,scope,depth+1)?);
                    }else{
                        if kind(key)!="Constant"{return Err("E_UNSUPPORTED: constructor dictionary needs literal string keys".into());}
                        let k=key["value"].as_str().ok_or("E_TYPE: actual JSON record key")?;let compiled=self.expression(value,scope,depth+1)?;
                        if fields.contains_key(k){components.push(json!({"op":"record","fields":std::mem::take(&mut fields)}));}
                        fields.insert(k.into(),compiled);
                    }
                }
                if !fields.is_empty()||components.is_empty(){components.push(json!({"op":"record","fields":fields}));}
                if components.len()==1{components.remove(0)}else{json!({"op":"merge","replace":true,"args":components})}
            },
            "IfExp"=>json!({"op":"if","condition":self.expression(&node["test"],scope,depth+1)?,
                "then":self.expression(&node["body"],scope,depth+1)?,"else":self.expression(&node["orelse"],scope,depth+1)?}),
            "Compare"=>{
                let ops=node["ops"].as_array().ok_or("E_SYNTAX: Python comparison operators")?;
                let rights=node["comparators"].as_array().filter(|v|v.len()==ops.len()&&!v.is_empty()).ok_or("E_SYNTAX: Python comparison operands")?;
                let mut left=self.expression(&node["left"],scope,depth+1)?;let mut terms=Vec::new();
                for(op,right)in ops.iter().zip(rights){
                    let operator=match kind(op){"Eq"=>"eq","NotEq"=>"ne","Lt"=>"lt","LtE"=>"le","Gt"=>"gt","GtE"=>"ge","In"=>"in",_=>return Err("E_UNSUPPORTED: Python comparison is outside the strict JSON-value profile".into())};
                    let rhs=self.expression(right,scope,depth+1)?;let mut comparison=json!({"op":"compare","operator":operator,"args":[left,rhs]});
                    if matches!(operator,"lt"|"le"|"gt"|"ge"){comparison["numeric"]=json!("exact-real");}terms.push(comparison);left=rhs;
                }
                if terms.len()==1{terms.remove(0)}else{json!({"op":"and","items":terms})}
            },
            "UnaryOp" if kind(&node["op"])=="Not"=>json!({"op":"not","value":self.expression(&node["operand"],scope,depth+1)?}),
            "Subscript"=>json!({"op":"at","value":self.expression(&node["value"],scope,depth+1)?,"key":self.expression(&node["slice"],scope,depth+1)?}),
            "Call"=>{
                if kind(&node["func"])!="Name"||node["keywords"].as_array().is_some_and(|v|!v.is_empty()){
                    return Err("E_UNSUPPORTED: direct owned positional constructor calls required".into());
                }
                let id=name(&node["func"]["id"])?;
                let mut arguments=node["args"].as_array().ok_or("E_SYNTAX: constructor call arguments")?.iter()
                    .map(|v|self.expression(v,scope,depth+1)).collect::<Result<Vec<_>,_>>()?;
                if id=="len"&&arguments.len()==1{json!({"op":"length","value":arguments.remove(0)})}
                else{
                    self.function(&id)?;let definition=self.definitions.get(&id).ok_or("E_DEPENDENCY: exact source call")?;
                    let params=parameters(definition)?;let defaults=definition["args"]["defaults"].as_array().ok_or("E_SYNTAX: exact parameter defaults")?;
                    if arguments.len()>params.len()||arguments.len()+defaults.len()<params.len(){return Err("E_TYPE: original Python call arity".into());}
                    while arguments.len()<params.len(){let at=arguments.len()-(params.len()-defaults.len());arguments.push(self.expression(&defaults[at],&BTreeMap::new(),depth+1)?);}
                    json!({"op":"call","name":id,"args":arguments})
                }
            },
            other=>return Err(format!("E_UNSUPPORTED: Python constructor expression {other}; semantic import remains unresolved")),
        })
    }
}

pub(crate) fn import(request:&Value)->Result<Value,String>{
    match import_expression(request) {
        Ok(imported) => Ok(imported),
        Err(error) if error.starts_with("E_UNSUPPORTED:") || error.starts_with("E_DEPENDENCY:") || error.starts_with("E_SCOPE:") =>
            super::python_frontend::import(request),
        Err(error) => Err(error),
    }
}
fn import_expression(request:&Value)->Result<Value,String>{
    let source=required(request,"source")?.as_str().ok_or("E_TYPE: exact original Python source bytes")?;let entry=nonempty(request,"entry")?;
    let definitions:BTreeMap<String,Value>=serde_json::from_value(required(request,"definitions")?.clone()).map_err(|e|format!("E_TYPE: host-parsed Python function definitions: {e}"))?;
    let definition=definitions.get(&entry).ok_or("E_SOURCE: selected original Python function missing")?;
    let params=parameters(definition)?;let expression=return_expression(definition)?;
    let start=offset(source,&expression["lineno"],&expression["col_offset"])?;let end=offset(source,&expression["end_lineno"],&expression["end_col_offset"])?;
    if end<start{return Err("E_SOURCE: inverted original expression span".into());}
    let mut compiler=Compiler{definitions:&definitions,functions:BTreeMap::new(),active:BTreeSet::new(),used:BTreeSet::new()};
    let scope=params.iter().map(|p|(p.clone(),json!({"op":"input","path":format!("/{}",analysis::escape(p))}))).collect();
    let body=compiler.expression(expression,&scope,0)?;let compiled=program(body,&compiler.functions);analysis::pure_closed(&compiled)?;
    let binding=json!({"schema":"asterion.control.python-source-binding/1","sourcePath":request["sourcePath"],
        "sourceSha256":raw_digest(source),"entry":entry,"parameters":params,
        "definitionStartByte":offset(source,&definition["lineno"],&definition["col_offset"])?,"expressionStartByte":start,"expressionEndByte":end,
        "originalExpression":&source[start..end],"programDigest":digest("control.engineering.source",&compiled)?,
        "profile":"pure JSON constructor expressions; strict JSON equality, numeric ordered comparisons and nonnegative subscripts",
        "parserAuthority":"host CPython AST and source spans; semantic lowering performed natively","sourceAstAuthenticatedByThisOperation":false});
    Ok(json!({"state":"imported","program":compiled,"binding":binding,"dependencies":compiler.used,
        "sourceSemanticLoweringPerformed":true,"sourceProfileComplete":false,"generalPythonComprehension":false}))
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
    let source_program=required(request,"program")?;analysis::pure_closed(source_program)?;
    let parameters:BTreeSet<String>=serde_json::from_value(binding["parameters"].clone()).map_err(|e|format!("E_TYPE: imported Python signature: {e}"))?;
    let rendered=if binding["signature"]["vararg"].is_string(){Err("E_UNSUPPORTED: variadic entry requires explicit array projection".into())}else{render(&source_program["body"],&parameters,&BTreeMap::new(),&source_program["functions"],&mut BTreeSet::new(),0)};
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
