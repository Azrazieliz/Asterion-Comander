//! Infer a replacement expression from observed behavior. Take the signature
//! and exact replacement span from the selected project, not from an invented
//! stub. Only the single expression is changed.
use super::*;
use crate::evolution::Expr;
use std::ops::Range;

#[derive(Clone,Copy,PartialEq)]
enum Target{Python,Int,Long}
struct Function{
    arguments:Vec<String>, span:Range<usize>, target:Target, placeholder:bool,
}
fn signature<'a>(line:&'a str,name:&str,python:bool)->Option<(Target,&'a str,&'a str)>{
    let (head,rest)=line.split_once('(')?;
    let (parameters,tail)=rest.split_once(')')?;
    let mut prefix=head.split_whitespace().collect::<Vec<_>>();
    if prefix.pop()!=Some(name){return None;}
    if python{
        if prefix!=["def"]{return None;}
        return Some((Target::Python,parameters,tail.strip_prefix(':')?.trim_start()));
    }
    let ty=match prefix.pop()?{"int"=>Target::Int,"long"=>Target::Long,_=>return None};
    if prefix.iter().any(|w|!matches!(*w,"private"|"public"|"protected"|"final"|"static"|"synchronized")){return None;}
    Some((ty,parameters,tail.trim_start().strip_prefix('{')?.trim_start()))
}
fn locate(src:&str,name:&str,python:bool)->Result<Function,String>{
    if src.contains("\"\"\"")||python&&src.contains("'''"){
        return Err("Cannot delimit a function inside multiline literals".into());
    }
    let mut found=None;
    let mut offset=0;
    for raw in src.split_inclusive('\n'){
        let line=raw.trim_end();let start=offset;offset+=raw.len();
        if python&&line.starts_with(char::is_whitespace){continue;}
        let Some((target,params,tail))=signature(line,name,python)else{continue;};
        if found.is_some(){return Err(format!("Multiple functions match {name}"));}
        if !python&&src[..start].rfind("/*")>src[..start].rfind("*/"){continue;}
        let mut arguments:Vec<String>=vec![];
        for p in params.split(','){
            let p=p.trim();
            let variable=match target{
                Target::Python=>p.strip_suffix(": int").unwrap_or(p),
                Target::Int=>p.strip_prefix("int ").ok_or("Expected integer parameters")?.trim(),
                Target::Long=>p.strip_prefix("long ").ok_or("Expected long parameters")?.trim(),
            };
            if !binding(variable)||arguments.iter().any(|v|v.as_str()==variable){return Err("Expected simple distinct parameter names".into());}
            arguments.push(variable.to_owned());
        }
        let body=if tail.is_empty(){
            let rest=&src[offset..];let statement=rest.trim_start();
            if python&&(rest.starts_with(|c:char|!c.is_whitespace())||!rest[..rest.len()-statement.len()].ends_with([' ','\t'])){
                return Err("Missing indented Python function body".into());
            }
            statement
        }else{&src[start+line.len()-tail.len()..]};
        let body_start=src.len()-body.len();
        let line_body=body.lines().next().ok_or("Missing function body")?;
        let (statement,end)=if python{
            let end=line_body.find('#').unwrap_or(line_body.len());
            let mut rest=body.lines().skip(1).filter(|l|!l.trim().is_empty()&&!l.trim_start().starts_with('#'));
            if rest.next().is_some_and(|l|l.starts_with(char::is_whitespace)){return Err("Expected one Python return or placeholder".into());}
            (line_body[..end].trim_end(),end)
        }else{
            let end=line_body.find(';').ok_or("Expected a complete return statement")?;
            if !body[end+1..].trim_start().starts_with('}'){return Err("Expected a single Java return".into());}
            (line_body[..end].trim_end(),end)
        };
        if end==0||statement.contains([';','\\','"', '\'', '{','}'])||statement.contains("/*")||statement.contains("//")&&!python{
            return Err("Not a single editable scalar statement".into());
        }
        let placeholder=python&&statement=="pass";
        if !placeholder&&!statement.starts_with("return "){return Err("Expected a single return or pass".into());}
        let begin=body_start+if placeholder{0}else{"return ".len()};
        found=Some(Function{arguments,span:begin..body_start+statement.len(),target,placeholder});
    }
    found.ok_or_else(||format!("No matching function {name} in the selected file"))
}
fn literal(n:i64,t:Target)->Result<String,String>{
    match t{
        Target::Int if i32::try_from(n).is_err()=>Err("Constant is outside the Java return type".into()),
        Target::Long=>Ok(format!("{n}L")),
        _=>Ok(n.to_string())
    }
}
fn emit(e:&Expr,t:Target)->Result<String,String>{
    match e{
        Expr::Input{name}=>Ok(name.clone()),
        Expr::Const{value}=>literal(*value,t),
        Expr::Add{args}|Expr::Sub{args}|Expr::Mul{args}=>{
            let op=match e{Expr::Add{..}=>"+",Expr::Sub{..}=>"-",_=>"*"};
            Ok(format!("({} {op} {})",emit(&args[0],t)?,emit(&args[1],t)?))
        },
        Expr::IfLt{name,threshold,args}=>{
            let a=emit(&args[0],t)?;let b=emit(&args[1],t)?;let x=literal(*threshold,t)?;
            Ok(if t==Target::Python{format!("({a} if {name} < {x} else {b})")}else{format!("({name} < {x} ? {a} : {b})")})
        },
        Expr::Quot{..}=>Err("The fitted expression needs division semantics outside this emitter".into()),
    }
}
fn evaluate(e:&Expr,inputs:&Value,t:Target)->Option<i64>{
    let n=match e{
        Expr::Input{name}=>inputs.get(name.as_str())?.as_i64()?,
        Expr::Const{value}=>*value,
        Expr::Add{args}=>evaluate(&args[0],inputs,t)?.checked_add(evaluate(&args[1],inputs,t)?)?,
        Expr::Sub{args}=>evaluate(&args[0],inputs,t)?.checked_sub(evaluate(&args[1],inputs,t)?)?,
        Expr::Mul{args}=>evaluate(&args[0],inputs,t)?.checked_mul(evaluate(&args[1],inputs,t)?)?,
        Expr::IfLt{name,threshold,args}=>evaluate(&args[usize::from(inputs.get(name.as_str())?.as_i64()? >= *threshold)],inputs,t)?,
        Expr::Quot{..}=>return None,
    };
    (t!=Target::Int||i32::try_from(n).is_ok()).then_some(n)
}
fn number(s:&str)->Result<i64,String>{s.trim().parse().map_err(|_|"Expected exact integer observations".into())}

pub(super) fn repair(q:&Value,src:&str,file:&str,requirements:&str,cancel:&AtomicBool)->Result<Option<(String,Value)>,String>{
    let mut lines=requirements.lines().map(str::trim).filter(|l|!l.is_empty());
    let Some(header)=lines.next()else{return Ok(None);};
    let trimmed=header.trim_end_matches(':');
    let lower=trimmed.to_ascii_lowercase();
    let Some(verb)=["repair ","fix ","implement "].into_iter().find(|v|lower.starts_with(*v))else{return Ok(None);};
    let Some(suffix)=[" from examples"," using examples"," from these examples"].into_iter().find(|v|lower.ends_with(*v))else{return Ok(None);};
    let name=trimmed.get(verb.len()..trimmed.len()-suffix.len()).ok_or("Missing function name")?.trim();
    let name=name.strip_prefix("function ").or_else(||name.strip_prefix("method ")).unwrap_or(name);
    if !binding(name){return Err("Expected the name of a function in this file".into());}
    let extension=file.to_ascii_lowercase();
    if !extension.ends_with(".py")&&!extension.ends_with(".java"){return Err("Expected a Python or Java source file".into());}
    let function=locate(src,name,extension.ends_with(".py"))?;
    let mut fit=vec![];let mut held=vec![];let mut validation=false;
    for line in lines{
        checked(cancel)?;
        if matches!(line.trim_end_matches(':').to_ascii_lowercase().as_str(),"validation"|"check"|"validate"){
            validation=true;continue;
        }
        let (given,expected)=line.split_once("->").ok_or("Provide input values -> output on each line")?;
        let values=given.split(',').map(number).collect::<Result<Vec<_>,_>>()?;
        if values.len()!=function.arguments.len(){return Err("Input arity differs from the selected signature".into());}
        let y=number(expected)?;
        if function.target==Target::Int&&values.iter().chain(std::iter::once(&y)).any(|n|i32::try_from(*n).is_err()){
            return Err("Observation is outside the Java int domain".into());
        }
        let inputs=function.arguments.iter().cloned().zip(values).collect::<BTreeMap<_,_>>();
        let row=json!({"inputs":inputs,"output":y});
        if validation{held.push(row);}else{fit.push(row);}
    }
    if fit.is_empty()||held.is_empty(){return Err("Supply construction examples and a separate validation section".into());}
    let request=json!({"operation":"reasoning.synthesize","variables":function.arguments,"examples":fit,"validation":held,
        "memory_bytes":q["memory_bytes"]});
    let result=crate::reasoning::execute_cancelable(&request,cancel)?;
    if result["verification"]["validation_passed"]!=true||result["verification"]["validation_excluded_from_fit"]!=true{
        return Err(result["reason"].as_str().unwrap_or("The fitted expression failed independent validation").into());
    }
    let expr:Expr=serde_json::from_value(result["expression"].clone()).map_err(|e|e.to_string())?;
    for case in fit.iter().chain(&held){
        checked(cancel)?;
        if evaluate(&expr,&case["inputs"],function.target)!=case["output"].as_i64(){return Err("Target integer semantics differ on a supplied case".into());}
    }
    let mut code=emit(&expr,function.target)?;
    if function.placeholder{code=format!("return {code}");}
    let mut next=src.to_owned();next.replace_range(function.span,&code);
    Ok(Some((next,json!({"change":"expression-repair","function":name,"fit":fit.len(),"validation":held.len(),
        "nativeRevision":result["package_revision"],"targetExecuted":false,"wholeDomainProof":false}))))
}
