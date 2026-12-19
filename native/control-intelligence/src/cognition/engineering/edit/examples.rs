//! Infer a replacement expression from observed behavior. Take the signature
//! and exact replacement span from the selected project, not from an invented
//! stub. Only the single expression is changed.
use super::*;
use crate::evolution::Expr;
use std::ops::Range;

#[derive(Clone,Copy,PartialEq)]
enum Target{Python,Int,Long}
#[derive(Clone,Copy)]
enum ReturnForm{Expression,Statement,Placeholder}
struct Function{
    arguments:Vec<String>, narrow_arguments:Vec<bool>, span:Range<usize>, target:Target, form:ReturnForm,
}
impl Function{
    fn replacement(&self,expression:String)->String{
        match self.form{ReturnForm::Expression=>expression,_=>format!("return {expression}")}
    }
    fn prior_value<'a>(&self,src:&'a str)->Result<&'a str,String>{
        let selected=src.get(self.span.clone()).ok_or("Selected return span no longer exists")?;
        match self.form{
            ReturnForm::Expression=>Ok(selected),
            ReturnForm::Statement=>selected.strip_prefix("return").map(str::trim_start)
                .filter(|s|!s.is_empty()).ok_or("Missing original Python return value".into()),
            ReturnForm::Placeholder=>Ok("None"),
        }
    }
}
fn python_signature(line:&str,name:&str)->Result<Option<(Vec<String>,PythonSuiteStart)>,String>{
    let Some(after_def)=keyword(line,"def")else{
        if keyword(line,"async").and_then(|r|keyword(r.trim_start(),"def"))
            .and_then(|r|r.trim_start().split_once('(')).is_some_and(|(found,_)|found.trim()==name){
            return Err("The selected Python function is asynchronous".into());
        }
        return Ok(None);
    };
    let def=after_def.trim_start();
    let Some((found,after_name))=def.split_once('(')else{return Ok(None);};
    if found.trim()!=name{return Ok(None);}
    let (parameters,tail)=after_name.split_once(')').ok_or("Expected a complete Python signature on one line")?;
    let (declared_return,body)=tail.split_once(':').ok_or("Missing Python suite delimiter")?;
    let declared_return=declared_return.trim();
    if !declared_return.is_empty()&&!declared_return.strip_prefix("->").is_some_and(|t|t.trim()=="int"){
        return Err("Expected a Python integer return".into());
    }
    let mut arguments=Vec::new();
    let parameters=parameters.trim();
    let parameters=parameters.strip_suffix(',').unwrap_or(parameters).trim();
    if !parameters.is_empty(){
        for each in parameters.split(','){
            let (parameter,annotation)=each.split_once(':').map_or((each,None),|(n,a)|(n,Some(a.trim())));
            let parameter=parameter.trim();
            if annotation.is_some_and(|a|a!="int")||!binding(parameter)||arguments.iter().any(|a:&String|a.as_str()==parameter){
                return Err("Expected distinct Python integer parameters".into());
            }
            arguments.push(parameter.to_owned());
        }
    }
    let body=body.trim_start();
    let suite=if body.is_empty()||body.starts_with('#'){PythonSuiteStart::Block}
        else{PythonSuiteStart::Inline(line.len()-body.len())};
    Ok(Some((arguments,suite)))
}
fn locate_python(src:&str,name:&str,cancel:&AtomicBool)->Result<Function,String>{
    let mut arguments=None;
    let (suite,_,_)=python_suite(src,name,cancel,|line|{
        Ok(python_signature(line,name)?.map(|(names,suite)|{arguments=Some(names);suite}))
    })?;
    let arguments=arguments.ok_or("Missing selected Python signature")?;
    let mut lex=PythonLex::default();
    let mut offset=suite.start;
    let mut start=None;
    let mut end=suite.start;
    for raw in src[suite.clone()].split_inclusive('\n'){
        checked(cancel)?;
        let line=raw.trim_end_matches(['\r','\n']);
        let (code,comment)=line.split_once('#').map_or((line,false),|(code,_)|(code,true));
        let code=code.trim_end();
        let content=indent_only(code);
        if !content.is_empty(){
            if content.contains([';','\\','"', '\'', '{','}']){
                return Err("Not a single editable Python scalar statement".into());
            }
            if lex.logical_start(){
                if start.is_some(){return Err("Expected one Python return or placeholder".into());}
                start=Some(offset+code.len()-content.len());
            }
            end=offset+code.len();
        }
        lex.scan(code)?;
        if comment&&!lex.logical_start(){
            return Err("Cannot preserve a comment inside the replaced Python expression".into());
        }
        offset+=raw.len();
    }
    if !lex.logical_start(){return Err("Incomplete Python scalar expression".into());}
    let start=start.ok_or("Missing Python scalar statement")?;
    let statement=&src[start..end];
    let (begin,form)=if statement=="pass"{(start,ReturnForm::Placeholder)}
        else if let Some(expr)=keyword(statement,"return").map(str::trim_start).filter(|s|!s.is_empty()){
            (end-expr.len(),ReturnForm::Expression)
        }else if statement.strip_prefix("return").is_some_and(|s|s.starts_with('(')){
            // In return(expr) there is no separating whitespace to preserve.
            (start,ReturnForm::Statement)
        }else{return Err("Expected one Python return or pass".into());};
    Ok(Function{narrow_arguments:vec![false;arguments.len()],arguments,
        span:begin..end,target:Target::Python,form})
}
fn java_signature<'a>(line:&'a str,name:&str)->Option<(Target,&'a str,&'a str)>{
    let (head,rest)=line.split_once('(')?;
    let (parameters,tail)=rest.split_once(')')?;
    let mut prefix=head.split_whitespace().collect::<Vec<_>>();
    if prefix.pop()!=Some(name){return None;}
    let ty=match prefix.pop()?{"int"=>Target::Int,"long"=>Target::Long,_=>return None};
    if prefix.iter().any(|w|!matches!(*w,"private"|"public"|"protected"|"final"|"static"|"synchronized")){return None;}
    Some((ty,parameters,tail.trim_start().strip_prefix('{')?.trim_start()))
}
fn locate(src:&str,name:&str,python:bool,cancel:&AtomicBool)->Result<Function,String>{
    if python{return locate_python(src,name,cancel);}
    if src.contains("\"\"\""){
        return Err("Cannot delimit a function inside multiline literals".into());
    }
    let mut found=None;
    let mut offset=0;
    for raw in src.split_inclusive('\n'){
        let line=raw.trim_end();let start=offset;offset+=raw.len();
        checked(cancel)?;
        let Some((target,params,tail))=java_signature(line,name)else{continue;};
        if src[..start].rfind("/*")>src[..start].rfind("*/"){continue;}
        if found.is_some(){return Err(format!("Multiple functions match {name}"));}
        let mut arguments:Vec<String>=vec![];
        let mut narrow_arguments=vec![];
        for p in params.split(','){
            let p=p.trim();
            let mut words=p.split_whitespace();
            let mut ty=words.next().ok_or("Missing parameter type")?;
            if ty=="final"{ty=words.next().ok_or("Missing parameter type")?;}
            let variable=words.next().ok_or("Missing parameter name")?;
            if words.next().is_some()||!(ty=="int"||ty=="long"&&target==Target::Long){
                return Err("Expected scalar integer inputs without narrowing the return type".into());
            }
            let narrow=ty=="int";
            if !binding(variable)||arguments.iter().any(|v|v.as_str()==variable){return Err("Expected simple distinct parameter names".into());}
            arguments.push(variable.to_owned());
            narrow_arguments.push(narrow);
        }
        let body=if tail.is_empty(){src[offset..].trim_start()}
            else{&src[start+line.len()-tail.len()..]};
        let body_start=src.len()-body.len();
        let line_body=body.lines().next().ok_or("Missing function body")?;
        let end=line_body.find(';').ok_or("Expected a complete return statement")?;
        if !body[end+1..].trim_start().starts_with('}'){return Err("Expected a single Java return".into());}
        let statement=line_body[..end].trim_end();
        if end==0||statement.contains([';','\\','"', '\'', '{','}'])||statement.contains("/*")||statement.contains("//"){
            return Err("Not a single editable scalar statement".into());
        }
        if !statement.starts_with("return "){return Err("Expected a single Java return".into());}
        let begin=body_start+"return ".len();
        found=Some(Function{arguments,narrow_arguments,span:begin..body_start+statement.len(),target,form:ReturnForm::Expression});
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
// Match the native verified quotient contract, not floating-point division
// or Python's floor division for negative numerators.
fn divisor(e:&Expr,t:Target)->Result<i64,String>{
    match e {
        Expr::Const{value} if *value>0 && *value<=crate::evolution::SAFE
            && (t!=Target::Int || i32::try_from(*value).is_ok()) => Ok(*value),
        _=>Err("Expected a positive safe constant divisor representable in the target".into()),
    }
}
fn emit(e:&Expr,t:Target,parameters:&[String],cancel:&AtomicBool)->Result<String,String>{
    checked(cancel)?;
    let named=|name:&str|parameters.iter().any(|arg|arg==name);
    match e{
        // A long return does not widen Java int operands before arithmetic.
        // Widen at leaves so the emitted intermediates use the verified i64 semantics.
        Expr::Input{name}=>{
            if !named(name){return Err(format!("Unbound target parameter {name}"));}
            Ok(if t==Target::Long {format!("((long) {name})")}else{name.clone()})
        },
        Expr::Const{value}=>literal(*value,t),
        Expr::Add{args}|Expr::Sub{args}|Expr::Mul{args}=>{
            let op=match e{Expr::Add{..}=>"+",Expr::Sub{..}=>"-",_=>"*"};
            Ok(format!("({} {op} {})",emit(&args[0],t,parameters,cancel)?,emit(&args[1],t,parameters,cancel)?))
        },
        Expr::IfLt{name,threshold,args}=>{
            if !named(name){return Err(format!("Unbound target guard parameter {name}"));}
            let a=emit(&args[0],t,parameters,cancel)?;
            let b=emit(&args[1],t,parameters,cancel)?;
            let x=literal(*threshold,t)?;
            Ok(if t==Target::Python{format!("({a} if {name} < {x} else {b})")}else{format!("({name} < {x} ? {a} : {b})")})
        },
        Expr::Quot{args}=>{
            let n=emit(&args[0],t,parameters,cancel)?;
            let d=literal(divisor(&args[1],t)?,t)?;
            Ok(if t==Target::Python {
                // Bind the numerator once. No floating conversion or shadowable
                // builtin; the original operand is outside the lambda's scope.
                format!("(lambda n: -(-n // {d}) if n < 0 else n // {d})({n})")
            }else{
                format!("({n} / {d})")
            })
        },
    }
}
// Read the actual Python/Java expression back before treating an edit as
// verified. This decoder has no dependency on the emitter's formatting or
// expression construction and is deliberately limited to the admitted subset.
struct Emitted<'a>{rest:&'a str,target:Target,cancel:&'a AtomicBool}
impl<'a> Emitted<'a>{
    fn token(&mut self,mark:&str)->bool{
        if let Some(after)=self.rest.trim_start().strip_prefix(mark){
            self.rest=after;true
        }else{false}
    }
    fn require(&mut self,mark:&str)->Option<()>{self.token(mark).then_some(())}
    fn word(&mut self)->Option<&'a str>{
        let text=self.rest.trim_start();
        let start=*text.as_bytes().first()?;
        if !start.is_ascii_alphabetic()&&start!=b'_'{return None;}
        let width=text.bytes().take_while(|b|b.is_ascii_alphanumeric()||*b==b'_').count();
        let (word,rest)=text.split_at(width);
        self.rest=rest;
        Some(word)
    }
    fn expect_word(&mut self,expected:&str)->bool{
        let before=self.rest;
        if self.word()==Some(expected){true}else{self.rest=before;false}
    }
    fn name(&mut self)->Option<String>{
        self.word().filter(|name|binding(name)).map(str::to_owned)
    }
    fn integer(&mut self)->Option<i64>{
        let text=self.rest.trim_start();
        let sign=usize::from(text.starts_with('-'));
        let digits=text[sign..].bytes().take_while(u8::is_ascii_digit).count();
        if digits==0{return None;}
        let (number,after)=text.split_at(sign+digits);
        let after=if self.target==Target::Long{after.strip_prefix('L')?}else{after};
        if after.starts_with(|c:char|c.is_ascii_alphanumeric()||c=='_'){return None;}
        let number=number.parse().ok()?;
        if self.target==Target::Int&&i32::try_from(number).is_err(){return None;}
        self.rest=after;
        Some(number)
    }
    fn python_quotient(&mut self)->Option<Expr>{
        let bound=self.name()?;
        self.require(":")?;self.require("-")?;self.require("(")?;self.require("-")?;
        self.expect_word(&bound).then_some(())?;
        self.require("//")?;
        let divisor=self.integer()?;
        if divisor<=0{return None;}
        self.require(")")?;
        self.expect_word("if").then_some(())?;
        self.expect_word(&bound).then_some(())?;
        self.require("<")?;
        if self.integer()?!=0{return None;}
        self.expect_word("else").then_some(())?;
        self.expect_word(&bound).then_some(())?;
        self.require("//")?;
        if self.integer()?!=divisor{return None;}
        self.require(")")?;self.require("(")?;
        let value=self.expression()?;
        self.require(")")?;
        Some(Expr::Quot{args:[Box::new(value),Box::new(Expr::Const{value:divisor})]})
    }
    fn expression(&mut self)->Option<Expr>{
        checked(self.cancel).ok()?;
        if !self.token("("){
            if let Some(value)=self.integer(){return Some(Expr::Const{value});}
            if self.target==Target::Long{return None;} // Java long inputs must be explicitly widened.
            return Some(Expr::Input{name:self.name()?});
        }
        let start=self.rest;
        if self.target==Target::Python&&self.expect_word("lambda"){return self.python_quotient();}
        if self.target==Target::Long{
            if self.token("(")&&self.expect_word("long")&&self.token(")"){
                let name=self.name()?;
                self.require(")")?;
                return Some(Expr::Input{name});
            }
            self.rest=start;
        }
        if self.target!=Target::Python{
            if let Some(name)=self.name(){
                if self.token("<"){
                    let threshold=self.integer()?;
                    self.require("?")?;
                    let yes=self.expression()?;
                    self.require(":")?;
                    let no=self.expression()?;
                    self.require(")")?;
                    return Some(Expr::IfLt{name,threshold,args:[Box::new(yes),Box::new(no)]});
                }
            }
            self.rest=start;
        }
        let left=self.expression()?;
        if self.target==Target::Python&&self.expect_word("if"){
            let name=self.name()?;
            self.require("<")?;
            let threshold=self.integer()?;
            self.expect_word("else").then_some(())?;
            let right=self.expression()?;
            self.require(")")?;
            return Some(Expr::IfLt{name,threshold,args:[Box::new(left),Box::new(right)]});
        }
        let op=["+","-","*","/"].into_iter().find(|mark|self.token(mark))?;
        let right=self.expression()?;
        self.require(")")?;
        let args=[Box::new(left),Box::new(right)];
        match op{
            "+"=>Some(Expr::Add{args}),
            "-"=>Some(Expr::Sub{args}),
            "*"=>Some(Expr::Mul{args}),
            "/" if self.target!=Target::Python=>Some(Expr::Quot{args}),
            _=>None,
        }
    }
}
fn checked_emission(expr:&Expr,func:&Function,cancel:&AtomicBool)->Result<(String,Expr),String>{
    let source=emit(expr,func.target,&func.arguments,cancel)?;
    let mut reader=Emitted{rest:&source,target:func.target,cancel};
    let read=reader.expression();
    checked(cancel)?;
    let read=read.filter(|value|value==expr&&reader.rest.trim().is_empty())
        .ok_or("Emitted source does not preserve the qualified arithmetic expression")?;
    Ok((source,read))
}
fn evaluate(e:&Expr,inputs:&Value,t:Target)->Option<i64>{
    let n=match e{
        Expr::Input{name}=>inputs.get(name.as_str())?.as_i64()?,
        Expr::Const{value}=>*value,
        Expr::Add{args}=>evaluate(&args[0],inputs,t)?.checked_add(evaluate(&args[1],inputs,t)?)?,
        Expr::Sub{args}=>evaluate(&args[0],inputs,t)?.checked_sub(evaluate(&args[1],inputs,t)?)?,
        Expr::Mul{args}=>evaluate(&args[0],inputs,t)?.checked_mul(evaluate(&args[1],inputs,t)?)?,
        Expr::IfLt{name,threshold,args}=>evaluate(&args[usize::from(inputs.get(name.as_str())?.as_i64()? >= *threshold)],inputs,t)?,
        Expr::Quot{args}=>evaluate(&args[0],inputs,t)?.checked_div(divisor(&args[1],t).ok()?)?,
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
    let function=locate(src,name,extension.ends_with(".py"),cancel)?;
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
        if values.iter().zip(&function.narrow_arguments).any(|(n,narrow)|*narrow&&i32::try_from(*n).is_err()){
            return Err("Observation is outside the declared Java int input domain".into());
        }
        if function.target==Target::Int&&i32::try_from(y).is_err(){
            return Err("Observation is outside the declared Java int return domain".into());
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
    let (emitted,decoded)=checked_emission(&expr,&function,cancel)?;
    for case in fit.iter().chain(&held){
        checked(cancel)?;
        if evaluate(&decoded,&case["inputs"],function.target)!=case["output"].as_i64(){return Err("Target integer semantics differ on a supplied case".into());}
    }
    let code=function.replacement(emitted);
    let mut next=src.to_owned();next.replace_range(function.span,&code);
    Ok(Some((next,json!({"change":"expression-repair","function":name,"fit":fit.len(),"validation":held.len(),
        "nativeRevision":result["package_revision"],"expressionRoundTripVerified":true,"targetExecuted":false,"wholeDomainProof":false}))))
}

// Resolve the selected signature before asking the host for any executable.
// No path, package, expression or permission comes from text in the project.
pub(super) fn skill_request(src:&str,file:&str,requirement:&str,cancel:&AtomicBool)->Result<Option<Value>,String>{
    let line=requirement.trim().trim_end_matches('.').trim();
    if line.contains(['\n','\r']){return Ok(None);}
    let lower=line.to_ascii_lowercase();
    let Some(verb)=["implement ","repair ","fix ","update "].into_iter().find(|v|lower.starts_with(*v))else{return Ok(None);};
    let Some((at,sep))=[" using skill "," with skill "," using the skill "].into_iter()
        .find_map(|sep|lower.find(sep).map(|pos|(pos,sep)))else{return Ok(None);};
    let name=line.get(verb.len()..at).ok_or("Missing function name")?.trim();
    let name=unquote(name.strip_prefix("method ").or_else(||name.strip_prefix("function ")).unwrap_or(name));
    let skill=unquote(&line[at+sep.len()..]);
    if !binding(name)||skill.is_empty(){return Err("Specify a function and retained skill".into());}
    let extension=file.to_ascii_lowercase();
    if !extension.ends_with(".py")&&!extension.ends_with(".java"){return Err("Expected Python or Java source".into());}
    let f=locate(src,name,extension.ends_with(".py"),cancel)?;
    Ok(Some(json!({"function":name,"skill_id":skill,"parameters":f.arguments})))
}

// All reachable arithmetic nodes must fit the target representation over
// the declared input domain, not merely at the live invocation's sample.
// Temporary refinements are local to the branch and restored on failure.
fn narrowed_range(expr:&Expr,domain:&mut crate::evolution::Domain,name:&str,limits:[i64;2],
    t:Target,cancel:&AtomicBool)->Result<[i64;2],String>
{
    let slot=domain.get_mut(name).ok_or_else(||format!("Unbound skill input {name}"))?;
    let previous=std::mem::replace(slot,limits);
    let extent=range(expr,domain,t,cancel);
    *domain.get_mut(name).ok_or_else(||format!("Lost skill input {name}"))?=previous;
    extent
}
fn bounds(domain:&crate::evolution::Domain,name:&str)->Result<[i64;2],String>{
    domain.get(name).copied().ok_or_else(||format!("Unbound skill input {name}"))
}
fn range(expr:&Expr,domain:&mut crate::evolution::Domain,t:Target,cancel:&AtomicBool)->Result<[i64;2],String>{
    checked(cancel)?;
    let [lo,hi]=match expr{
        Expr::Input{name}=>bounds(domain,name)?,
        Expr::Const{value}=>[*value,*value],
        Expr::IfLt{name,threshold,args}=>{
            let [lo,hi]=bounds(domain,name)?;
            literal(*threshold,t)?;
            // lo < threshold guarantees threshold - 1 is representable.
            let left=if lo<*threshold{
                Some(narrowed_range(&args[0],domain,name,[lo,hi.min(*threshold-1)],t,cancel)?)
            }else{None};
            let right=if hi>=*threshold{
                Some(narrowed_range(&args[1],domain,name,[lo.max(*threshold),hi],t,cancel)?)
            }else{None};
            match (left,right){
                (Some([a,b]),Some([c,d]))=>[a.min(c),b.max(d)],
                (Some(extent),None)|(None,Some(extent))=>extent,
                (None,None)=>return Err("Empty skill guard domain".into()),
            }
        },
        Expr::Add{args}|Expr::Sub{args}|Expr::Mul{args}=>{
            let [a,b]=range(&args[0],domain,t,cancel)?.map(i128::from);
            let [c,d]=range(&args[1],domain,t,cancel)?.map(i128::from);
            let result=match expr{
                Expr::Add{..}=>[a+c,b+d],
                Expr::Sub{..}=>[a-d,b-c],
                _=>{let products=[a*c,a*d,b*c,b*d];
                    [*products.iter().min().unwrap(),*products.iter().max().unwrap()]}
            };
            [i64::try_from(result[0]).map_err(|_|"Potential integer underflow")?,
             i64::try_from(result[1]).map_err(|_|"Potential integer overflow")?]
        },
        Expr::Quot{args}=>{
            let d=divisor(&args[1],t)?;
            // A positive divisor makes truncation monotone, including across zero.
            // Check every numerator intermediate against the target before division.
            let [a,b]=range(&args[0],domain,t,cancel)?;
            [a/d,b/d]
        },
    };
    literal(lo,t)?;literal(hi,t)?;
    Ok([lo,hi])
}
// A verified expression only carries evidence for the original domain.
// Keep the original value computation for every other input rather than
// silently swapping in an unqualified extrapolation.
fn guard_retained(function:&Function,source:&str,code:String,domain:&crate::evolution::Domain,
    cancel:&AtomicBool)->Result<(String,bool),String>
{
    let mut terms=Vec::new();
    for (name,narrow) in function.arguments.iter().zip(&function.narrow_arguments){
        checked(cancel)?;
        let [lo,hi]=bounds(domain,name)?;
        if function.target==Target::Python{
            // Get the builtin type through the integer literal's class:
            // a project may itself bind the unqualified names "type" or "int".
            terms.push(format!("((0).__class__.__class__({name}) is (0).__class__ and {lo} <= {name} <= {hi})"));
        }else{
            let [minimum,maximum]=if *narrow{[i64::from(i32::MIN),i64::from(i32::MAX)]}
                else{[i64::MIN,i64::MAX]};
            if minimum<lo{terms.push(format!("{} <= {name}",literal(lo,function.target)?));}
            if hi<maximum{terms.push(format!("{name} <= {}",literal(hi,function.target)?));}
        }
    }
    if terms.is_empty(){return Ok((function.replacement(code),false));}
    let prior=function.prior_value(source)?;
    let guarded=if function.target==Target::Python {
        format!("(({code}) if {} else ({prior}))",terms.join(" and "))
    }else{
        format!("(({}) ? ({code}) : ({prior}))",terms.join(" && "))
    };
    Ok((function.replacement(guarded),true))
}
pub(super) fn reuse(src:&str,file:&str,plan:&Value,skill:&Value,cancel:&AtomicBool)->Result<(String,Value),String>{
    let name=plan["function"].as_str().ok_or("Missing function")?;
    let f=locate(src,name,file.to_ascii_lowercase().ends_with(".py"),cancel)?;
    let expr:Expr=serde_json::from_value(skill["expression"].clone()).map_err(|e|e.to_string())?;
    let mut domain:crate::evolution::Domain=serde_json::from_value(skill["domain"].clone()).map_err(|e|e.to_string())?;
    if plan["skill_id"]!=skill["skill_id"]||domain.len()!=f.arguments.len()||
        !f.arguments.iter().all(|arg|domain.contains_key(arg)){
        return Err("The skill and target must have matching named inputs".into());
    }
    let inputs=skill["inputs"].as_object().filter(|o|o.len()==f.arguments.len())
        .ok_or("Missing exact live skill inputs")?;
    for (name,narrow) in f.arguments.iter().zip(&f.narrow_arguments){
        let [lo,hi]=domain[name];
        if lo>hi{return Err("Invalid skill bounds".into());}
        let input_target=if *narrow{Target::Int}else{f.target};
        literal(lo,input_target)?;
        literal(hi,input_target)?;
        let value=inputs.get(name).and_then(Value::as_i64).ok_or("Missing typed live skill input")?;
        if !(lo..=hi).contains(&value){return Err(format!("Live skill input {name} is outside its qualified domain"));}
    }
    // Even an unreachable arm must be well-bound and legal emitted source.
    let (code,decoded)=checked_emission(&expr,&f,cancel)?;
    let extent=range(&decoded,&mut domain,f.target,cancel)?;
    let observed=skill["result"].as_i64().ok_or("Missing execution result")?;
    if evaluate(&decoded,&skill["inputs"],f.target)!=Some(observed){return Err("Target semantics disagree with the live skill".into());}
    let (code,guarded)=guard_retained(&f,src,code,&domain,cancel)?;
    let mut next=src.to_owned();next.replace_range(f.span,&code);
    Ok((next,json!({"change":"skill-reuse","function":name,"skill":skill["skill_id"],
        "skillRevision":skill["revision"],"domain":domain,"outputExtent":extent,"targetExecuted":false,
        "domainGuardEmitted":guarded,"outsideDomainBehavior":"preserves-prior-return","expressionRoundTripVerified":true})))
}
