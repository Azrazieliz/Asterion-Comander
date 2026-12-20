//! Infer a replacement expression from observed behavior. Take the signature
//! and exact replacement span from the selected project, not from an invented
//! stub. A checked straight-line prelude is retained; only the final return is changed.
use super::*;
use crate::evolution::Expr;
use std::{collections::BTreeSet,ops::Range};

#[derive(Clone,Copy,PartialEq)]
enum Target{Python,Int,Long}
#[derive(Clone,Copy)]
enum ReturnForm{Expression,Statement,Placeholder}
struct Function{
    arguments:Vec<String>, narrow_arguments:Vec<bool>, locals:Vec<Local>, early:Vec<EarlyReturn>,
    span:Range<usize>, target:Target, form:ReturnForm,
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
// Static initializer profile: integer literals, previously bound scalar
// names, grouping, and +, -, *. Never interpret arbitrary project code.
struct Initializer{expression:Expr,width:Target,promoted_int:Vec<Expr>}
struct Local{name:String,width:Target,initializer:Initializer}
struct Arithmetic<'a,'b>{
    tokens:&'a [&'b str],at:usize,scope:&'a BTreeMap<String,Target>,python:bool,cancel:&'a AtomicBool,
}
impl Arithmetic<'_,'_>{
    fn take(&mut self,token:&str)->bool{
        if self.tokens.get(self.at).copied()!=Some(token){return false;}
        self.at+=1;true
    }
    fn atom(&mut self)->Result<Initializer,String>{
        checked(self.cancel)?;
        if self.take("("){
            let result=self.sum()?;
            if !self.take(")"){return Err("Expected a complete local initializer group".into());}
            return Ok(result);
        }
        let negative=self.take("-");
        let word=*self.tokens.get(self.at).ok_or("Missing scalar local operand")?;
        self.at+=1;
        if !negative{
            if let Some(&width)=self.scope.get(word){
                return Ok(Initializer{expression:Expr::Input{name:word.to_owned()},width,promoted_int:vec![]});
            }
        }
        let (digits,width)=if self.python{(word,Target::Python)}
            else if let Some(digits)=word.strip_suffix(['L','l']){(digits,Target::Long)}
            else{(word,Target::Int)};
        if digits.is_empty()||!digits.bytes().all(|b|b.is_ascii_digit())||digits.len()>1&&digits.starts_with('0'){
            return Err("Expected a bound scalar name or decimal integer in the local initializer".into());
        }
        let magnitude=digits.parse::<i128>().map_err(|_|"Local integer literal is too large")?;
        let n=i64::try_from(if negative{-magnitude}else{magnitude}).map_err(|_|"Local integer is outside its execution type")?;
        literal(n,width)?;
        Ok(Initializer{expression:Expr::Const{value:n},width,promoted_int:vec![]})
    }
    fn product(&mut self)->Result<Initializer,String>{
        let mut left=self.atom()?;
        while self.take("*"){left=join_local(left,self.atom()?,"*");}
        Ok(left)
    }
    fn sum(&mut self)->Result<Initializer,String>{
        let mut left=self.product()?;
        while let Some(op @ ("+"|"-"))=self.tokens.get(self.at).copied(){
            self.at+=1;left=join_local(left,self.product()?,op);
        }
        Ok(left)
    }
}
fn join_local(mut left:Initializer,mut right:Initializer,op:&str)->Initializer{
    let width=if left.width==Target::Long||right.width==Target::Long{Target::Long}else{left.width};
    left.promoted_int.append(&mut right.promoted_int);
    if width==Target::Long{
        // Java widens the operands of this node, not the operations that
        // produced them. Remember each int subtree for a separate bound.
        if left.width==Target::Int{left.promoted_int.push(left.expression.clone());}
        if right.width==Target::Int{left.promoted_int.push(right.expression.clone());}
    }
    let args=[Box::new(left.expression),Box::new(right.expression)];
    let expression=match op{"+"=>Expr::Add{args},"-"=>Expr::Sub{args},_=>Expr::Mul{args}};
    Initializer{expression,width,promoted_int:left.promoted_int}
}
fn initializer(tokens:&[&str],scope:&BTreeMap<String,Target>,python:bool,cancel:&AtomicBool)->Result<Initializer,String>{
    let mut parse=Arithmetic{tokens,at:0,scope,python,cancel};
    let value=parse.sum()?;
    if parse.at!=tokens.len(){return Err("Unsupported operations in a local initializer".into());}
    Ok(value)
}
#[derive(Clone,Copy)]
enum Comparison{Lt,Le,Gt,Ge,Eq,Ne}
impl Comparison{
    fn parse(token:&str)->Option<Self>{
        Some(match token{"<"=>Self::Lt,"<="=>Self::Le,">"=>Self::Gt,">="=>Self::Ge,
            "=="=>Self::Eq,"!="=>Self::Ne,_=>return None})
    }
    fn matches(self,a:i64,b:i64)->bool{
        match self{Self::Lt=>a<b,Self::Le=>a<=b,Self::Gt=>a>b,Self::Ge=>a>=b,Self::Eq=>a==b,Self::Ne=>a!=b}
    }
}
struct ReturnSite{range:Range<usize>,form:ReturnForm}
struct EarlyReturn{left:Initializer,comparison:Comparison,right:Initializer,value:Initializer,site:Option<ReturnSite>}
fn early_return(condition:&[&str],result:&[&str],scope:&BTreeMap<String,Target>,target:Target,
    cancel:&AtomicBool)->Result<EarlyReturn,String>
{
    let mut condition=condition;
    // Peel complete enclosing parentheses only; grouped operands are kept.
    while condition.first()==Some(&"(")&&condition.last()==Some(&")"){
        let mut depth=0isize;
        let outside=condition[..condition.len()-1].iter().any(|token|{
            match *token{"("=>depth+=1,")"=>depth-=1,_=>{}}
            depth<=0
        });
        if outside{break;}
        condition=&condition[1..condition.len()-1];
    }
    let mut splits=condition.iter().enumerate().filter_map(|(i,token)|Comparison::parse(token).map(|op|(i,op)));
    let (at,comparison)=splits.next().ok_or("Expected one integer comparison in the early return")?;
    if splits.next().is_some(){return Err("Compound early conditions are not qualified".into());}
    let python=target==Target::Python;
    let left=initializer(&condition[..at],scope,python,cancel)?;
    let right=initializer(&condition[at+1..],scope,python,cancel)?;
    let value=initializer(result,scope,python,cancel)?;
    if target==Target::Int&&value.width==Target::Long{return Err("Early Java return would narrow a long".into());}
    Ok(EarlyReturn{left,comparison,right,value,site:None})
}
fn python_scalar_tokens<'a>(source:&'a str,cancel:&AtomicBool)->Result<Vec<&'a str>,String>{
    let mut rest=source.trim_start();
    let mut tokens=Vec::new();
    while !rest.is_empty(){
        checked(cancel)?;
        let head=rest.as_bytes()[0];
        let size=if head.is_ascii_alphanumeric()||head==b'_'{
            rest.bytes().take_while(|b|b.is_ascii_alphanumeric()||*b==b'_').count()
        }else if matches!(head,b'<'|b'>'|b'='|b'!'){
            1+usize::from(rest.as_bytes().get(1)==Some(&b'='))
        }else if matches!(head,b'+'|b'-'|b'*'|b'('|b')'){1}
        else{return Err("Unsupported token in a Python integer expression".into());};
        let (word,tail)=rest.split_at(size);tokens.push(word);rest=tail.trim_start();
    }
    Ok(tokens)
}
fn python_local(statement:&str,scope:&mut BTreeMap<String,Target>,cancel:&AtomicBool)->Result<Local,String>{
    let (left,expression)=statement.split_once('=').ok_or("Only scalar local assignments may precede the Python return")?;
    let (name,annotation)=left.split_once(':').map_or((left,None),|(n,a)|(n,Some(a.trim())));
    let name=name.trim();
    if !binding(name)||scope.contains_key(name)||annotation.is_some_and(|t|t!="int"){
        return Err("Expected a new, distinct Python integer local".into());
    }
    let tokens=python_scalar_tokens(expression,cancel)?;
    let initializer=initializer(&tokens,scope,true,cancel)?;
    scope.insert(name.to_owned(),Target::Python);
    Ok(Local{name:name.to_owned(),width:Target::Python,initializer})
}
struct PythonStatement<'a>{span:Range<usize>,indent:&'a str,text:String,inner_comment:bool}
fn python_return(text:&str)->Option<&str>{
    if let Some(value)=keyword(text,"return").filter(|_|text.starts_with("return")){
        Some(value.trim_start())
    }else{text.strip_prefix("return").filter(|tail|tail.starts_with('('))}
}
fn python_return_site(text:&str,offset:usize)->Option<ReturnSite>{
    let statement=text.trim_start();
    let value=python_return(statement)?;
    if value.is_empty(){return None;}
    let end=offset+text.len();
    let (begin,form)=if keyword(statement,"return").is_some(){
        (end-value.len(),ReturnForm::Expression)
    }else{
        (end-statement.len(),ReturnForm::Statement)
    };
    Some(ReturnSite{range:begin..end,form})
}
fn early_python_site(source:&str,statement:&PythonStatement<'_>,inline:bool)->Option<ReturnSite>{
    if statement.inner_comment{return None;}
    let text=&source[statement.span.clone()];
    let tail=if inline{text.split_once(':')?.1}else{text};
    python_return_site(tail,statement.span.end-tail.len())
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
    let (suite,indent,_)=python_suite(src,name,cancel,|line|{
        Ok(python_signature(line,name)?.map(|(names,suite)|{arguments=Some(names);suite}))
    })?;
    let arguments=arguments.ok_or("Missing selected Python signature")?;
    let mut lex=PythonLex::default();
    let mut offset=suite.start;
    let mut statements=Vec::new();
    let mut current:Option<PythonStatement<'_>>=None;
    for raw in src[suite.clone()].split_inclusive('\n'){
        checked(cancel)?;
        let line=raw.trim_end_matches(['\r','\n']);
        let (code,comment)=line.split_once('#').map_or((line,false),|(code,_)|(code,true));
        let code=code.trim_end();
        let content=indent_only(code);
        if !content.is_empty(){
            if content.contains([';','\\','"', '\'', '{','}']){
                return Err("Unsupported token in the Python arithmetic body".into());
            }
            if lex.logical_start(){
                let prefix=&code[..code.len()-content.len()];
                let at=offset+prefix.len();
                current=Some(PythonStatement{span:at..at,indent:prefix,text:String::new(),inner_comment:false});
            }
            let statement=current.as_mut().ok_or("Missing Python statement start")?;
            if !statement.text.is_empty(){statement.text.push(' ');}
            statement.text.push_str(content);
            statement.span.end=offset+code.len();
        }
        lex.scan(code)?;
        if comment&&!lex.logical_start(){
            if let Some(statement)=current.as_mut(){statement.inner_comment=true;}
        }
        if lex.logical_start(){
            if let Some(statement)=current.take(){statements.push(statement);}
        }
        offset+=raw.len();
    }
    if !lex.logical_start(){return Err("Incomplete Python scalar expression".into());}
    let selected=statements.pop().ok_or("Missing Python return statement")?;
    if selected.inner_comment{return Err("Cannot preserve a comment inside the replaced Python return".into());}
    let mut scope=arguments.iter().map(|name|(name.clone(),Target::Python)).collect::<BTreeMap<_,_>>();
    if selected.indent!=indent{return Err("Expected an editable Python fallthrough return".into());}
    let mut locals=Vec::new();let mut early=Vec::new();
    let mut statements=statements.iter();
    while let Some(statement)=statements.next(){
        if statement.indent!=indent{return Err("Unsupported nesting before the Python fallthrough return".into());}
        if let Some(after_if)=keyword(&statement.text,"if").filter(|_|statement.text.starts_with("if")){
            let (condition,inline)=after_if.split_once(':').ok_or("Missing early Python branch delimiter")?;
            let (result,site)=if inline.trim().is_empty(){
                let next=statements.next().ok_or("Missing early Python branch return")?;
                if next.indent==indent||!next.indent.starts_with(indent){
                    return Err("Expected one indented early Python return".into());
                }
                (next.text.as_str(),early_python_site(src,next,false))
            }else{(inline.trim(),early_python_site(src,statement,true))};
            let result=python_return(result).ok_or("Expected a single, scalar early Python return")?;
            let mut guard=early_return(&python_scalar_tokens(condition,cancel)?,&python_scalar_tokens(result,cancel)?,
                &scope,Target::Python,cancel)?;
            guard.site=site;early.push(guard);
        }else{
            if !early.is_empty(){return Err("Only additional early returns may precede the fallthrough".into());}
            locals.push(python_local(&statement.text,&mut scope,cancel)?);
        }
    }
    let Range{start,end}=selected.span;
    let statement=&src[start..end];
    let (begin,form)=if statement=="pass"{(start,ReturnForm::Placeholder)}
        else if let Some(expr)=keyword(statement,"return").map(str::trim_start).filter(|s|!s.is_empty()){
            (end-expr.len(),ReturnForm::Expression)
        }else if statement.strip_prefix("return").is_some_and(|s|s.starts_with('(')){
            (start,ReturnForm::Statement)
        }else{return Err("Expected a final Python return or pass".into());};
    Ok(Function{narrow_arguments:vec![false;arguments.len()],arguments,locals,early,
        span:begin..end,target:Target::Python,form})
}
#[derive(Clone,Copy)]
struct JavaToken<'a>{text:&'a str,start:usize,end:usize}
struct JavaScan<'a>{tokens:Vec<JavaToken<'a>>,comments:Vec<Range<usize>>}
fn java_identifier(ch:char)->bool{ch.is_alphanumeric()||matches!(ch,'_'|'$')}
fn java_scan<'a>(source:&'a str,cancel:&AtomicBool)->Result<JavaScan<'a>,String>{
    // Java expands these before lexical analysis, even within comments.
    // Abstain rather than accidentally selecting a different source scope.
    if source.as_bytes().windows(2).any(|w|w==b"\\u"){
        return Err("Cannot delimit Java Unicode escapes exactly".into());
    }
    let bytes=source.as_bytes();
    let mut at=0;
    let mut tokens=Vec::new();
    let mut comments=Vec::new();
    while at<bytes.len(){
        checked(cancel)?;
        let start=at;
        let rest=&source[at..];
        if rest.starts_with("//"){
            at+=rest.find(['\r','\n']).unwrap_or(rest.len());
            comments.push(start..at);
            continue;
        }
        if let Some(comment)=rest.strip_prefix("/*"){
            at+=comment.find("*/").ok_or("Unterminated Java block comment")?+4;
            comments.push(start..at);
            continue;
        }
        let ch=rest.chars().next().ok_or("Missing Java source character")?;
        if ch.is_whitespace(){at+=ch.len_utf8();continue;}
        if matches!(ch,'\''|'"'){
            let delimiter=if rest.starts_with("\"\"\""){&bytes[at..at+3]}else{&bytes[at..at+1]};
            at+=delimiter.len();
            loop{
                checked(cancel)?;
                if at>=bytes.len(){return Err("Unterminated Java literal".into());}
                if bytes[at..].starts_with(delimiter){at+=delimiter.len();break;}
                if bytes[at]==b'\\'{at+=2;continue;}
                if delimiter.len()==1&&matches!(bytes[at],b'\r'|b'\n'){return Err("Unterminated Java literal".into());}
                at+=1;
            }
        }else if java_identifier(ch){
            at+=rest.find(|c|!java_identifier(c)).unwrap_or(rest.len());
        }else{
            at+=ch.len_utf8();
        }
        tokens.push(JavaToken{text:&source[start..at],start,end:at});
    }
    Ok(JavaScan{tokens,comments})
}
fn java_close(tokens:&[JavaToken<'_>],open:usize,cancel:&AtomicBool)->Result<usize,String>{
    let mut delimiters=Vec::new();
    for (i,tok) in tokens.iter().enumerate().skip(open){
        checked(cancel)?;
        match tok.text{
            "("=>delimiters.push(")"),"["=>delimiters.push("]"),"{"=>delimiters.push("}"),
            ")"|"]"|"}"=>{
                if delimiters.pop()!=Some(tok.text){return Err("Unbalanced Java source delimiters".into());}
                if delimiters.is_empty(){return Ok(i);}
            }
            _=>{},
        }
    }
    Err("Incomplete Java source construct".into())
}
fn java_local(tokens:&[JavaToken<'_>],scope:&mut BTreeMap<String,Target>,cancel:&AtomicBool)->Result<Local,String>{
    let tokens=if tokens.first().is_some_and(|t|t.text=="final"){&tokens[1..]}else{tokens};
    let [declared,name,equals,body @ ..]=tokens else{return Err("Missing scalar Java local declaration".into());};
    let width=match declared.text{"int"=>Target::Int,"long"=>Target::Long,
        _=>return Err("Only integer declarations may precede the Java return".into())};
    if equals.text!="="||!binding(name.text)||scope.contains_key(name.text){
        return Err("Expected a new, distinct Java integer local".into());
    }
    if body.windows(2).any(|p|p[0].end==p[1].start&&p[0].text==p[1].text&&matches!(p[0].text,"+"|"-")){
        return Err("Cannot change a Java return preceded by an increment or decrement".into());
    }
    let collected=body.iter().map(|token|token.text).collect::<Vec<_>>();
    let initializer=initializer(&collected,scope,false,cancel)?;
    if width==Target::Int&&initializer.width==Target::Long{return Err("A Java local would narrow a long initializer".into());}
    scope.insert(name.text.to_owned(),width);
    Ok(Local{name:name.text.to_owned(),width,initializer})
}
fn java_scalar_tokens<'a>(src:&'a str,tokens:&[JavaToken<'a>],cancel:&AtomicBool)->Result<Vec<&'a str>,String>{
    let mut out=Vec::new();let mut at=0;
    while let Some(first)=tokens.get(at){
        checked(cancel)?;
        if let Some(second)=tokens.get(at+1).filter(|s|first.end==s.start){
            if first.text==second.text&&matches!(first.text,"+"|"-"){
                return Err("Mutating Java expressions are not qualified".into());
            }
            if second.text=="="&&matches!(first.text,"<"|">"|"!"|"="){
                out.push(&src[first.start..second.end]);at+=2;continue;
            }
        }
        out.push(first.text);at+=1;
    }
    Ok(out)
}
fn java_early<'a>(src:&'a str,body:&[JavaToken<'a>],at:usize,scope:&BTreeMap<String,Target>,
    target:Target,cancel:&AtomicBool)->Result<(EarlyReturn,usize),String>
{
    if body.get(at+1).map(|token|token.text)!=Some("("){
        return Err("Expected a parenthesized Java early condition".into());
    }
    let close=java_close(body,at+1,cancel)?;
    let start=close+1;
    let (branch,next)=if body.get(start).map(|token|token.text)==Some("{"){
        let end=java_close(body,start,cancel)?;
        (&body[start+1..end],end+1)
    }else{
        let end=body[start..].iter().position(|t|t.text==";").ok_or("Incomplete early Java return")?+start;
        (&body[start..=end],end+1)
    };
    if branch.len()<3||branch[0].text!="return"||branch[branch.len()-1].text!=";"{
        return Err("Expected one scalar return in the early Java branch".into());
    }
    let mut guard=early_return(&java_scalar_tokens(src,&body[at+2..close],cancel)?,
        &java_scalar_tokens(src,&branch[1..branch.len()-1],cancel)?,scope,target,cancel)?;
    let range=branch[1].start..branch[branch.len()-2].end;
    let original=&src[range.clone()];
    if !original.contains("/*")&&!original.contains("//"){
        guard.site=Some(ReturnSite{range,form:ReturnForm::Expression});
    }
    Ok((guard,next))
}
fn locate_java(src:&str,name:&str,cancel:&AtomicBool)->Result<Function,String>{
    let scan=java_scan(src,cancel)?;
    let tokens=&scan.tokens;
    let mut found=None;
    for (i,word) in tokens.iter().enumerate(){
        checked(cancel)?;
        if word.text!=name||tokens.get(i+1).map(|t|t.text)!=Some("("){continue;}
        let target=match i.checked_sub(1).and_then(|j|tokens.get(j)).map(|previous|previous.text){
            Some("int")=>Target::Int,Some("long")=>Target::Long,_=>continue,
        };
        if found.is_some(){return Err(format!("Multiple Java methods match {name}"));}
        let params_end=java_close(tokens,i+1,cancel)?;
        let mut arguments=Vec::new();
        let mut narrow_arguments=Vec::new();
        let params=&tokens[i+2..params_end];
        if !params.is_empty(){
            for field in params.split(|t|t.text==","){
                let (ty,parameter)=match field{
                    [ty,parameter]=>(ty.text,parameter.text),
                    [modifier,ty,parameter] if modifier.text=="final"=>(ty.text,parameter.text),
                    _=>return Err("Expected simple scalar Java parameters".into()),
                };
                if !(ty=="int"||ty=="long"&&target==Target::Long)||!binding(parameter)
                    ||arguments.iter().any(|a:&String|a.as_str()==parameter){
                    return Err("Expected distinct integer inputs without narrowing the return type".into());
                }
                arguments.push(parameter.to_owned());
                narrow_arguments.push(ty=="int");
            }
        }
        let mut body_open=params_end+1;
        if tokens.get(body_open).map(|t|t.text)==Some("throws"){
            body_open+=1;
            while tokens.get(body_open).is_some_and(|t|
                matches!(t.text,"."|",")||t.text.chars().next().is_some_and(java_identifier)
            ){body_open+=1;}
        }
        if tokens.get(body_open).map(|t|t.text)!=Some("{"){
            return Err("Expected a complete selected Java method body".into());
        }
        let body_end=java_close(tokens,body_open,cancel)?;
        let body=&tokens[body_open+1..body_end];
        if body.len()<3||body[body.len()-1].text!=";"{
            return Err("Expected a complete Java return statement".into());
        }
        let mut scope=arguments.iter().zip(&narrow_arguments).map(|(name,narrow)|
            (name.clone(),if *narrow{Target::Int}else{Target::Long})).collect::<BTreeMap<_,_>>();
        let mut locals=Vec::new();let mut early=Vec::new();let mut at=0;
        loop{
            checked(cancel)?;
            let token=body.get(at).ok_or("Missing Java fallthrough return")?;
            match token.text{
                "if"=>{let (guard,next)=java_early(src,body,at,&scope,target,cancel)?;early.push(guard);at=next;},
                "return"=>break,
                _ if early.is_empty()=>{
                    let end=body[at..].iter().position(|t|t.text==";").ok_or("Incomplete Java local")?+at;
                    locals.push(java_local(&body[at..end],&mut scope,cancel)?);at=end+1;
                },
                _=>return Err("Unsupported Java statement after an early return".into()),
            }
        }
        let expression=&body[at+1..body.len()-1];
        if expression.is_empty(){return Err("Expected a final scalar Java return".into());}
        // Reject competing statements; delimiters inside literals are already
        // opaque and cannot masquerade as source punctuation.
        if expression.iter().any(|tok|matches!(tok.text,";"|"{"|"}")){
            return Err("Expected a single editable Java scalar expression".into());
        }
        let begin=expression[0].start;
        let end=expression[expression.len()-1].end;
        if scan.comments.iter().any(|comment|comment.start<end&&begin<comment.end){
            return Err("Cannot preserve a comment inside the replaced Java expression".into());
        }
        found=Some(Function{arguments,narrow_arguments,locals,early,span:begin..end,target,form:ReturnForm::Expression});
    }
    found.ok_or_else(||format!("No matching Java method {name} in the selected file"))
}
fn locate(src:&str,name:&str,python:bool,cancel:&AtomicBool)->Result<Function,String>{
    if python{locate_python(src,name,cancel)}else{locate_java(src,name,cancel)}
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

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct EvidenceRow{inputs:BTreeMap<String,i64>,output:i64}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RepairEvidence{schema:String,function:String,fit:Vec<EvidenceRow>,#[serde(default)] validation:Vec<EvidenceRow>}
fn target_function(src:&str,file:&str,name:&str,cancel:&AtomicBool)->Result<Function,String>{
    if !binding(name){return Err("Expected the name of a function in this file".into());}
    let extension=file.to_ascii_lowercase();
    if !extension.ends_with(".py")&&!extension.ends_with(".java"){return Err("Expected a Python or Java source file".into());}
    locate(src,name,extension.ends_with(".py"),cancel)
}
fn normalize_observation(function:&Function,row:EvidenceRow)->Result<Value,String>{
    if row.inputs.len()!=function.arguments.len(){return Err("Input arity differs from the selected signature".into());}
    for (name,narrow) in function.arguments.iter().zip(&function.narrow_arguments){
        let n=row.inputs.get(name).ok_or_else(||format!("Missing observed input {name}"))?;
        if *narrow&&i32::try_from(*n).is_err(){
            return Err(format!("Observed input {name} is outside the declared Java int type"));
        }
    }
    if function.target==Target::Int&&i32::try_from(row.output).is_err(){
        return Err("Observation is outside the declared Java int return domain".into());
    }
    Ok(json!({"inputs":row.inputs,"output":row.output}))
}
fn text_observation(function:&Function,line:&str,cancel:&AtomicBool)->Result<Value,String>{
    let (given,expected)=line.split_once("->").ok_or("Provide input values -> output on each line")?;
    let inputs=if given.contains('='){
        let mut inputs=BTreeMap::new();
        for field in given.split(','){
            checked(cancel)?;
            let (name,value)=field.split_once('=').ok_or("Use either all named inputs or all positional inputs per observation")?;
            let name=name.trim();
            if !binding(name){return Err("Expected an exact parameter name in the observation".into());}
            if inputs.insert(name.to_owned(),number(value)?).is_some(){
                return Err(format!("Repeated observed input {name}"));
            }
        }
        inputs
    }else{
        let values=if given.trim().is_empty(){Vec::new()}else{given.split(',').map(number).collect::<Result<Vec<_>,_>>()?};
        if values.len()!=function.arguments.len(){return Err("Input arity differs from the selected signature".into());}
        function.arguments.iter().cloned().zip(values).collect::<BTreeMap<_,_>>()
    };
    normalize_observation(function,EvidenceRow{inputs,output:number(expected)?})
}
pub(super) fn structured_repair(q:&Value,src:&str,file:&str,evidence:&Value,cancel:&AtomicBool)
    ->Result<Option<(String,Value)>,String>
{
    checked(cancel)?;
    let evidence:RepairEvidence=serde::Deserialize::deserialize(evidence)
        .map_err(|detail|format!("Invalid typed source repair observations: {detail}"))?;
    if evidence.schema!="asterion.control.source-repair/1"{return Err("Unsupported typed source repair schema".into());}
    let function=target_function(src,file,&evidence.function,cancel)?;
    let normalize=|rows:Vec<EvidenceRow>|rows.into_iter().map(|row|{
        checked(cancel)?;normalize_observation(&function,row)
    }).collect::<Result<Vec<_>,String>>();
    let fit=normalize(evidence.fit)?;
    let held=normalize(evidence.validation)?;
    repair_observations(q,src,&evidence.function,function,fit,held,cancel)
}

pub(super) fn repair(q:&Value,src:&str,file:&str,requirements:&str,cancel:&AtomicBool)->Result<Option<(String,Value)>,String>{
    let mut lines=requirements.lines().map(str::trim).filter(|l|!l.is_empty());
    let Some(header)=lines.next()else{return Ok(None);};
    let trimmed=header.trim_end_matches(':');
    let lower=trimmed.to_ascii_lowercase();
    let Some(verb)=["repair ","fix ","implement "].into_iter().find(|v|lower.starts_with(*v))else{return Ok(None);};
    let Some(suffix)=[" from examples"," using examples"," from these examples"].into_iter().find(|v|lower.ends_with(*v))else{return Ok(None);};
    let name=trimmed.get(verb.len()..trimmed.len()-suffix.len()).ok_or("Missing function name")?.trim();
    let name=name.strip_prefix("function ").or_else(||name.strip_prefix("method ")).unwrap_or(name);
    let function=target_function(src,file,name,cancel)?;
    let mut fit=vec![];let mut held=vec![];let mut validation=false;
    for line in lines{
        checked(cancel)?;
        if matches!(line.trim_end_matches(':').to_ascii_lowercase().as_str(),"validation"|"check"|"validate"){
            validation=true;continue;
        }
        let row=text_observation(&function,line,cancel)?;
        if validation{held.push(row);}else{fit.push(row);}
    }
    repair_observations(q,src,name,function,fit,held,cancel)
}
fn repair_observations(q:&Value,src:&str,name:&str,mut function:Function,fit:Vec<Value>,held:Vec<Value>,
    cancel:&AtomicBool)->Result<Option<(String,Value)>,String>
{
    if fit.is_empty(){return Err("Supply construction examples first".into());}
    let fit_observation_count=fit.len();
    let fit_routes=route_observations(&function,&fit,cancel)?;
    let (selected,mut prior_final)=choose_arms(&function,src,&fit,&fit_routes,cancel)?;
    // Freeze the selected arms before even routing held-out examples.
    let held_routes=route_observations(&function,&held,cancel)?;
    if !selected.contains(&None)&&prior_final.is_none()&&held_routes.iter().any(Option::is_none){
        prior_final=Some(prior_return_initializer(&function,src,cancel)?);
    }
    let (mut fit,protected_fit)=partition_rows(&function,fit,fit_routes,&selected,prior_final.as_ref(),cancel)?;
    let (mut held,protected_held)=partition_rows(&function,held,held_routes,&selected,prior_final.as_ref(),cancel)?;
    let fallthrough=ReturnSite{range:function.span.clone(),form:function.form};
    let mut plan=Vec::new();let mut needs=Vec::new();
    // Identify each exact return and its independent validation requirements
    // before constructing any program or editing any source.
    for arm in selected{
        let site=if let Some(index)=arm{
            function.early.get(index).and_then(|guard|guard.site.as_ref())
                .ok_or("Cannot replace the selected early return without changing unsupported source")?
        }else{&fallthrough};
        let fit=fit.remove(&arm).ok_or("Supply fitting inputs for each selected return")?;
        let held=held.remove(&arm).unwrap_or_default();
        let bounds=fitting_bounds(&function,&fit,cancel)?;
        if let Some(need)=validation_need(&function,arm,&fit,&held,&bounds,cancel)?{needs.push(need);}
        plan.push((site.range.clone(),site.form,arm,fit,held,bounds));
    }
    if !needs.is_empty(){
        return Ok(Some((src.to_owned(),json!({"repairEvidenceNeeded":{
            "schema":"asterion.control.source-repair-evidence-needed/1","phase":"validation",
            "kind":"held-out-in-bounds","fitObservationCount":fit_observation_count,"returnArms":needs,
            "function":name,"candidateConstructed":false,"sourceChanged":false
        }}))));
    }
    plan.sort_by_key(|(span,_,_,_,_,_)|span.start);
    if plan.windows(2).any(|p|p[0].0.end>p[1].0.start){
        return Err("E_INVARIANT: overlapping source return edits".into());
    }
    let mut proposals=Vec::new();
    for (span,form,arm,fit,held,bounds) in plan{
        checked(cancel)?;
        function.span=span.clone();function.form=form;
        let (source,proof)=fit_return(q,src,&function,arm,&fit,&held,bounds,cancel)?;
        proposals.push((span,source,proof));
    }
    // All expressions have compiled/qualified in the existing native
    // induction path. Only now form one replacement source revision.
    let mut next=src.to_owned();
    for (span,replacement,_) in proposals.iter().rev(){
        checked(cancel)?;next.replace_range(span.start..span.end,replacement);
    }
    let changed=proposals.len();
    let mut edits=proposals.into_iter().map(|(_,_,proof)|proof).collect::<Vec<_>>();
    let mut proof=if changed==1{
        let mut leaf=edits.pop().ok_or("E_INVARIANT: absent single edit receipt")?;
        leaf["change"]=json!("expression-repair");leaf
    }else{json!({"change":"multi-return-expression-repair","edits":edits})};
    proof["function"]=json!(name);proof["atomic"]=json!(true);
    proof["protectedReturnCount"]=json!((function.early.len()+1).saturating_sub(changed));
    proof["protectedFitCases"]=json!(protected_fit);proof["protectedValidationCases"]=json!(protected_held);
    proof["targetExecuted"]=json!(false);proof["wholeDomainProof"]=json!(false);
    Ok(Some((next,proof)))
}
fn fitting_bounds(function:&Function,fit:&[Value],cancel:&AtomicBool)->Result<crate::evolution::Domain,String>{
    let mut domain=crate::evolution::Domain::new();
    // Freeze deployment bounds from fitting inputs alone. Validation input
    // coordinates are not evidence for widening the replacement's scope.
    for row in fit{
        checked(cancel)?;
        for name in &function.arguments{
            let value=row["inputs"][name.as_str()].as_i64().ok_or("Missing branch observation input")?;
            observe_extent(&mut domain,name,value);
        }
    }
    Ok(domain)
}
fn input_coordinates(function:&Function,row:&Value)->Result<Vec<i64>,String>{
    function.arguments.iter().map(|name|row["inputs"][name.as_str()].as_i64()
        .ok_or("Missing branch observation input".to_owned())).collect()
}
fn validation_need(function:&Function,arm:ReturnArm,fit:&[Value],held:&[Value],
    bounds:&crate::evolution::Domain,cancel:&AtomicBool)->Result<Option<Value>,String>
{
    let mut seen=BTreeMap::new();
    for row in fit{
        checked(cancel)?;
        let key=input_coordinates(function,row)?;
        let output=row["output"].as_i64().ok_or("Missing fitting output")?;
        if seen.insert(key,output).is_some_and(|prior|prior!=output){
            return Err("Fitting observations disagree for the same input".into());
        }
    }
    let mut covered=0usize;
    for row in held{
        checked(cancel)?;
        if !input_within(bounds,&row["inputs"])?{continue;}
        let key=input_coordinates(function,row)?;
        if let Some(previous)=seen.get(&key){
            if row["output"].as_i64()!=Some(*previous){
                return Err("Fitting and validation disagree for the same input".into());
            }
        }else{covered+=1;}
    }
    if covered>0{return Ok(None);}
    local_extents(function,bounds,cancel)?;
    // No enumeration. Once the integer rectangle exceeds the number of
    // fitted tuples, its exact size no longer matters for this receipt.
    let occupied=seen.len() as u128;
    let available=bounds.values().fold(1u128,|count,[lo,hi]|count
        .saturating_mul((i128::from(*hi)-i128::from(*lo)+1) as u128).min(occupied+1));
    let target=if let Some(index)=arm{json!({"kind":"early","ordinal":index+1})}else{json!({"kind":"fallthrough"})};
    Ok(Some(json!({"return":target,"inputBoundsFromFit":bounds,"fitCount":fit.len(),
        "distinctFitInputs":seen.len(),"heldCount":held.len(),"candidateValidationCount":0,
        "needsWiderFit":available<=occupied})))
}
fn fit_return(q:&Value,src:&str,function:&Function,arm:ReturnArm,fit:&[Value],held:&[Value],
    mut domain:crate::evolution::Domain,cancel:&AtomicBool)->Result<(String,Value),String>
{
    let mut candidate_held=Vec::new();let mut original_held=0;
    for row in held{
        checked(cancel)?;
        if input_within(&domain,&row["inputs"])?{candidate_held.push(row);}
        else{original_held+=1;}
    }
    if candidate_held.is_empty(){
        return Err("Supply independent validation inside the fitting bounds; fallback-only examples cannot qualify a replacement".into());
    }
    let locals=local_extents(function,&domain,cancel)?;
    let request=json!({"operation":"reasoning.synthesize","variables":function.arguments,"examples":fit,"validation":candidate_held,
        "memory_bytes":q["memory_bytes"]});
    let result=crate::reasoning::execute_cancelable(&request,cancel)?;
    if result["verification"]["validation_passed"]!=true||result["verification"]["validation_excluded_from_fit"]!=true{
        return Err(result["reason"].as_str().unwrap_or("A fitted return failed independent validation").into());
    }
    let expr:Expr=serde_json::from_value(result["expression"].clone()).map_err(|e|e.to_string())?;
    let (emitted,decoded)=checked_emission(&expr,function,cancel)?;
    let extent=range(&decoded,&mut domain,function.target,cancel)?;
    let (code,guarded)=guarded_replacement(function,src,emitted,&domain,cancel)?;
    let (actual,admitted)=read_guarded_replacement(function,src,&code,guarded,cancel)
        .ok_or("Cannot independently read the emitted return guard and fallback")?;
    if decoded!=actual||domain!=admitted{
        return Err("Emitted source does not preserve the qualified arithmetic and input bounds".into());
    }
    let mut fallback=None;
    for case in fit.iter().chain(held){
        checked(cancel)?;
        let inputs=&case["inputs"];
        let value=if input_within(&admitted,inputs)?{
            evaluate(&actual,inputs,function.target).ok_or("Emitted arithmetic failed on a candidate observation")?
        }else{
            if fallback.is_none(){
                fallback=Some(prior_return_initializer(function,src,cancel)
                    .map_err(|detail|format!("Cannot verify an outside-bound observation against the preserved source: {detail}"))?);
            }
            let prior=fallback.as_ref().ok_or("Missing proved original return")?;
            initializer_at(prior,&scoped_inputs(function,inputs,cancel)?)?
        };
        if case["output"].as_i64()!=Some(value){
            return Err("Emitted guarded return disagrees with a supplied observation".into());
        }
    }
    let target=if let Some(index)=arm{json!({"kind":"early","ordinal":index+1})}else{json!({"kind":"fallthrough"})};
    Ok((code,json!({"fit":fit.len(),"validation":candidate_held.len(),"preservedFallbackCases":original_held,
        "nativeRevision":result["package_revision"],"expressionRoundTripVerified":true,"guardRoundTripVerified":true,
        "inputBoundsFromObservations":domain,"inputBoundsFromFitOnly":true,"targetArithmeticExtent":extent,
        "preservedLocals":locals,"editedReturn":target,"domainGuardEmitted":guarded,
        "outsideDomainBehavior":"preserves-prior-return"})))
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
#[derive(PartialEq,Eq)]
struct Affine<'a>{constant:i128,terms:BTreeMap<&'a str,i128>}
impl<'a> Affine<'a>{
    fn constant(value:i64)->Self{Self{constant:i128::from(value),terms:BTreeMap::new()}}
    fn input(name:&'a str)->Self{Self{constant:0,terms:BTreeMap::from([(name,1)])}}
    fn combine(mut self,other:Self,sign:i128)->Option<Self>{
        self.constant=self.constant.checked_add(other.constant.checked_mul(sign)?)?;
        for (name,coefficient) in other.terms{
            let term=self.terms.entry(name).or_insert(0);
            *term=term.checked_add(coefficient.checked_mul(sign)?)?;
        }
        self.terms.retain(|_,term|*term!=0);
        Some(self)
    }
    fn scaled(mut self,factor:i128)->Option<Self>{
        self.constant=self.constant.checked_mul(factor)?;
        for term in self.terms.values_mut(){*term=term.checked_mul(factor)?;}
        self.terms.retain(|_,term|*term!=0);
        Some(self)
    }
    fn quotient(mut self,divisor:i128)->Option<Self>{
        if self.constant%divisor!=0||self.terms.values().any(|term|*term%divisor!=0){return None;}
        self.constant/=divisor;
        for term in self.terms.values_mut(){*term/=divisor;}
        Some(self)
    }
    fn extent(&self,domain:&crate::evolution::Domain)->Option<[i128;2]>{
        let (mut lo,mut hi)=(self.constant,self.constant);
        for (&name,&coefficient) in &self.terms{
            let [a,b]=domain.get(name)?.map(i128::from);
            let u=coefficient.checked_mul(a)?;let v=coefficient.checked_mul(b)?;
            lo=lo.checked_add(u.min(v))?;hi=hi.checked_add(u.max(v))?;
        }
        Some([lo,hi])
    }
}
struct TargetRange<'a>{extent:[i64;2],affine:Option<Affine<'a>>}
impl<'a> TargetRange<'a>{
    fn widened(self)->([i128;2],Option<Affine<'a>>){(self.extent.map(i128::from),self.affine)}
}
fn initializer_extent(value:&Initializer,scoped:&mut crate::evolution::Domain,cancel:&AtomicBool)->Result<[i64;2],String>{
    for subtree in &value.promoted_int{range(subtree,scoped,Target::Int,cancel)?;}
    range(&value.expression,scoped,value.width,cancel)
}
fn local_extents(function:&Function,domain:&crate::evolution::Domain,cancel:&AtomicBool)->Result<Vec<Value>,String>{
    let mut scoped=domain.clone();let mut proof=Vec::new();
    for local in &function.locals{
        checked(cancel)?;
        let value=&local.initializer;
        let extent=initializer_extent(value,&mut scoped,cancel)?;
        scoped.insert(local.name.clone(),extent);
        proof.push(json!({"local":local.name,"extent":extent,"checkedPromotedIntSubexpressions":value.promoted_int.len()}));
    }
    for guard in &function.early{
        initializer_extent(&guard.left,&mut scoped,cancel)?;
        initializer_extent(&guard.right,&mut scoped,cancel)?;
    }
    Ok(proof)
}
fn initializer_at(value:&Initializer,scoped:&Value)->Result<i64,String>{
    for subtree in &value.promoted_int{
        if evaluate(subtree,scoped,Target::Int).is_none(){return Err("Early branch has an overflowing Java int intermediate".into());}
    }
    evaluate(&value.expression,scoped,value.width).ok_or("Cannot evaluate protected branch on this observation".into())
}
fn scoped_inputs(function:&Function,inputs:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut scoped=inputs.clone();
    for local in &function.locals{
        checked(cancel)?;
        let value=initializer_at(&local.initializer,&scoped)?;
        scoped[local.name.as_str()]=json!(value);
    }
    Ok(scoped)
}
fn early_outcome(function:&Function,inputs:&Value,cancel:&AtomicBool)->Result<Option<(usize,i64)>,String>{
    if function.early.is_empty(){return Ok(None);}
    let scoped=scoped_inputs(function,inputs,cancel)?;
    for (branch,guard) in function.early.iter().enumerate(){
        checked(cancel)?;
        if guard.comparison.matches(initializer_at(&guard.left,&scoped)?,initializer_at(&guard.right,&scoped)?){
            return initializer_at(&guard.value,&scoped).map(|value|Some((branch,value)));
        }
    }
    Ok(None)
}
fn prior_return_initializer(function:&Function,source:&str,cancel:&AtomicBool)->Result<Initializer,String>{
    let target=function.target;
    let mut scope=function.arguments.iter().zip(&function.narrow_arguments).map(|(name,narrow)|{
        (name.clone(),if target==Target::Python{Target::Python}else if *narrow{Target::Int}else{Target::Long})
    }).collect::<BTreeMap<_,_>>();
    for local in &function.locals{scope.insert(local.name.clone(),local.width);}
    let prior=function.prior_value(source)?;
    if target==Target::Python{
        initializer(&python_scalar_tokens(prior,cancel)?,&scope,true,cancel)
    }else{
        let scanned=java_scan(prior,cancel)?;
        let value=initializer(&java_scalar_tokens(prior,&scanned.tokens,cancel)?,&scope,false,cancel)?;
        if target==Target::Int&&value.width==Target::Long{return Err("Unqualified narrowing in original Java return".into());}
        Ok(value)
    }
}
type Route=Option<(usize,i64)>;
fn route_observations(function:&Function,rows:&[Value],cancel:&AtomicBool)->Result<Vec<Route>,String>{
    rows.iter().map(|row|{
        checked(cancel)?;early_outcome(function,&row["inputs"],cancel)
    }).collect()
}
// None is the final return. Some(i) is the original zero-based early branch.
type ReturnArm=Option<usize>;
type ArmRows=BTreeMap<ReturnArm,Vec<Value>>;
fn choose_arms(function:&Function,source:&str,fit:&[Value],routes:&[Route],cancel:&AtomicBool)
    ->Result<(BTreeSet<ReturnArm>,Option<Initializer>),String>
{
    let mut arms=BTreeSet::new();
    for (row,route) in fit.iter().zip(routes){
        if let Some((branch,value))=*route{
            if row["output"].as_i64()!=Some(value){arms.insert(Some(branch));}
        }
    }
    // Preserve the established fallthrough-only path when no early mismatch
    // was supplied. With early mismatches, inspect other fit paths separately.
    if arms.is_empty(){arms.insert(None);return Ok((arms,None));}
    let mut original=None;
    for (row,route) in fit.iter().zip(routes){
        checked(cancel)?;
        if route.is_some(){continue;}
        if original.is_none(){original=Some(prior_return_initializer(function,source,cancel)?);}
        let prior=original.as_ref().ok_or("Missing original fallthrough")?;
        if row["output"].as_i64()!=Some(initializer_at(prior,&scoped_inputs(function,&row["inputs"],cancel)?)?){
            arms.insert(None);
        }
    }
    Ok((arms,original))
}
fn partition_rows(function:&Function,rows:Vec<Value>,routes:Vec<Route>,selected:&BTreeSet<ReturnArm>,
    prior_final:Option<&Initializer>,cancel:&AtomicBool)->Result<(ArmRows,usize),String>
{
    if rows.len()!=routes.len(){return Err("E_INVARIANT: incomplete source routes".into());}
    let mut groups=ArmRows::new();let mut protected=0;
    for (row,route) in rows.into_iter().zip(routes){
        checked(cancel)?;
        let arm=route.map(|(branch,_)|branch);
        if selected.contains(&arm){groups.entry(arm).or_default().push(row);continue;}
        let value=if let Some((_,value))=route{value}else{
            let original=prior_final.ok_or("Cannot qualify an observation against the original fallthrough")?;
            initializer_at(original,&scoped_inputs(function,&row["inputs"],cancel)?)?
        };
        if row["output"].as_i64()!=Some(value){
            return Err("An observation disagrees with a preserved return; held-out evidence cannot add a repair path".into());
        }
        protected+=1;
    }
    Ok((groups,protected))
}
fn observe_extent(domain:&mut crate::evolution::Domain,name:&str,value:i64){
    let bounds=domain.entry(name.to_owned()).or_insert([value,value]);
    bounds[0]=bounds[0].min(value);bounds[1]=bounds[1].max(value);
}
fn narrowed_range<'a>(expr:&'a Expr,domain:&mut crate::evolution::Domain,name:&str,limits:[i64;2],
    t:Target,cancel:&AtomicBool)->Result<TargetRange<'a>,String>
{
    let slot=domain.get_mut(name).ok_or_else(||format!("Unbound skill input {name}"))?;
    let previous=std::mem::replace(slot,limits);
    let extent=analyzed_range(expr,domain,t,cancel);
    *domain.get_mut(name).ok_or_else(||format!("Lost skill input {name}"))?=previous;
    extent
}
fn bounds(domain:&crate::evolution::Domain,name:&str)->Result<[i64;2],String>{
    domain.get(name).copied().ok_or_else(||format!("Unbound skill input {name}"))
}
fn range(expr:&Expr,domain:&mut crate::evolution::Domain,t:Target,cancel:&AtomicBool)->Result<[i64;2],String>{
    Ok(analyzed_range(expr,domain,t,cancel)?.extent)
}
fn analyzed_range<'a>(expr:&'a Expr,domain:&mut crate::evolution::Domain,t:Target,
    cancel:&AtomicBool)->Result<TargetRange<'a>,String>
{
    checked(cancel)?;
    let (interval,mut affine)=match expr{
        Expr::Input{name}=>(bounds(domain,name)?.map(i128::from),Some(Affine::input(name))),
        Expr::Const{value}=>([i128::from(*value);2],Some(Affine::constant(*value))),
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
                (Some(left),Some(right))=>{
                    let [a,b]=left.extent;let [c,d]=right.extent;
                    let affine=if left.affine==right.affine{left.affine}else{None};
                    ([i128::from(a.min(c)),i128::from(b.max(d))],affine)
                },
                (Some(value),None)|(None,Some(value))=>value.widened(),
                (None,None)=>return Err("Empty skill guard domain".into()),
            }
        },
        Expr::Add{args}|Expr::Sub{args}|Expr::Mul{args}=>{
            // Every operand is checked first. Cancellation such as x-x
            // never excuses an overflow in an intermediate operand.
            let ([a,b],left)=analyzed_range(&args[0],domain,t,cancel)?.widened();
            let ([c,d],right)=analyzed_range(&args[1],domain,t,cancel)?.widened();
            match expr{
                Expr::Add{..}=> ([a+c,b+d],left.zip(right).and_then(|(l,r)|l.combine(r,1))),
                Expr::Sub{..}=> ([a-d,b-c],left.zip(right).and_then(|(l,r)|l.combine(r,-1))),
                _ if left.is_some()&&left==right=>{
                    // Identical affine operands are one value, not two
                    // independent ranges. Their product is a square.
                    let lo=if a<=0&&0<=b{0}else{(a*a).min(b*b)};
                    ([lo,(a*a).max(b*b)],None)
                },
                _=>{
                    let products=[a*c,a*d,b*c,b*d];
                    let affine=if a==b{right.and_then(|r|r.scaled(a))}
                        else if c==d{left.and_then(|l|l.scaled(c))}else{None};
                    ([*products.iter().min().unwrap(),*products.iter().max().unwrap()],affine)
                },
            }
        },
        Expr::Quot{args}=>{
            let d=i128::from(divisor(&args[1],t)?);
            // Positive integer truncation is monotone. Keep a linear form
            // only if division is exact for every integer assignment.
            let ([a,b],affine)=analyzed_range(&args[0],domain,t,cancel)?.widened();
            ([a/d,b/d],affine.and_then(|form|form.quotient(d)))
        },
    };
    // Two independent sound enclosures may be intersected. If i128 cannot
    // represent an affine coefficient/sum, retain the interval proof alone.
    let [mut lo,mut hi]=interval;
    if let Some([a,b])=affine.as_ref().and_then(|form|form.extent(domain)){
        lo=lo.max(a);hi=hi.min(b);
    }
    if lo>hi{return Err("Inconsistent target arithmetic bounds".into());}
    let lo=i64::try_from(lo).map_err(|_|"Potential integer underflow")?;
    let hi=i64::try_from(hi).map_err(|_|"Potential integer overflow")?;
    literal(lo,t)?;literal(hi,t)?;
    if lo==hi{affine=Some(Affine::constant(lo));}
    Ok(TargetRange{extent:[lo,hi],affine})
}
// Restrict a replacement to its admitted input bounds and keep the original
// value computation elsewhere. This guard doesn't prove the candidate's
// expected result on every input inside those bounds.
fn java_input_extent(narrow:bool)->[i64;2]{
    if narrow{[i64::from(i32::MIN),i64::from(i32::MAX)]}else{[i64::MIN,i64::MAX]}
}
fn input_within(domain:&crate::evolution::Domain,inputs:&Value)->Result<bool,String>{
    for (name,[lo,hi]) in domain{
        let value=inputs.get(name.as_str()).and_then(Value::as_i64).ok_or("Missing source repair input")?;
        if !(*lo..=*hi).contains(&value){return Ok(false);}
    }
    Ok(true)
}
fn python_emitted_bounds(reader:&mut Emitted<'_>)->Option<crate::evolution::Domain>{
    let mut domain=crate::evolution::Domain::new();
    loop{
        reader.require("(")?;
        reader.require("(0).__class__.__class__(")?;
        let name=reader.name()?;
        reader.require(")")?;
        reader.expect_word("is").then_some(())?;
        reader.require("(0).__class__")?;
        reader.expect_word("and").then_some(())?;
        let lo=reader.integer()?;
        reader.require("<=")?;
        reader.expect_word(&name).then_some(())?;
        reader.require("<=")?;
        let hi=reader.integer()?;
        reader.require(")")?;
        if lo>hi||domain.insert(name,[lo,hi]).is_some(){return None;}
        if reader.expect_word("else"){return Some(domain);}
        reader.expect_word("and").then_some(())?;
    }
}
fn java_emitted_bounds(reader:&mut Emitted<'_>,function:&Function)->Option<crate::evolution::Domain>{
    let mut domain=function.arguments.iter().zip(&function.narrow_arguments)
        .map(|(name,narrow)|(name.clone(),java_input_extent(*narrow))).collect::<crate::evolution::Domain>();
    let mut seen=BTreeSet::new();
    loop{
        let (name,index,bound)=if let Some(lo)=reader.integer(){
            reader.require("<=")?;(reader.name()?,0,lo)
        }else{
            let name=reader.name()?;
            reader.require("<=")?;(name,1,reader.integer()?)
        };
        let interval=domain.get_mut(&name)?;
        // A missing comparison means the declared Java type limit. Explicit
        // comparisons may not widen either limit or duplicate one another.
        if !(interval[0]..=interval[1]).contains(&bound)||!seen.insert((name,index)){return None;}
        interval[index]=bound;
        if reader.token(")"){return Some(domain);}
        reader.require("&&")?;
    }
}
// Read the actual emitted envelope independently of the guard writer. The
// branch-specific candidate, observed bounds, and fallback bytes all matter.
fn read_guarded_replacement(function:&Function,source:&str,replacement:&str,guarded:bool,
    cancel:&AtomicBool)->Option<(Expr,crate::evolution::Domain)>
{
    let rest=match function.form{
        ReturnForm::Expression=>replacement,
        _=>replacement.strip_prefix("return ")?,
    };
    let mut reader=Emitted{rest,target:function.target,cancel};
    if !guarded{
        let expr=reader.expression()?;
        if !reader.rest.trim().is_empty(){return None;}
        let declared=if function.target==Target::Python{
            if !function.arguments.is_empty(){return None;}
            crate::evolution::Domain::new()
        }else{
            function.arguments.iter().zip(&function.narrow_arguments)
                .map(|(name,narrow)|(name.clone(),java_input_extent(*narrow))).collect()
        };
        return Some((expr,declared));
    }
    reader.require("(")?;reader.require("(")?;
    let (expr,admitted)=if function.target==Target::Python{
        let expr=reader.expression()?;
        reader.require(")")?;
        reader.expect_word("if").then_some(())?;
        (expr,python_emitted_bounds(&mut reader)?)
    }else{
        let admitted=java_emitted_bounds(&mut reader,function)?;
        reader.require("?")?;reader.require("(")?;
        let expr=reader.expression()?;
        reader.require(")")?;reader.require(":")?;
        (expr,admitted)
    };
    reader.require("(")?;
    let fallback=reader.rest.strip_suffix("))")?;
    if function.prior_value(source).ok()!=Some(fallback){return None;}
    Some((expr,admitted))
}
fn guarded_replacement(function:&Function,source:&str,code:String,domain:&crate::evolution::Domain,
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
    let locals=local_extents(&f,&domain,cancel)?;
    if early_outcome(&f,&skill["inputs"],cancel)?.is_some(){
        return Err("The live skill inputs reach an unchanged early return, not the selected fallthrough".into());
    }
    // Even an unreachable arm must be well-bound and legal emitted source.
    let (code,decoded)=checked_emission(&expr,&f,cancel)?;
    let extent=range(&decoded,&mut domain,f.target,cancel)?;
    let observed=skill["result"].as_i64().ok_or("Missing execution result")?;
    if evaluate(&decoded,&skill["inputs"],f.target)!=Some(observed){return Err("Target semantics disagree with the live skill".into());}
    let (code,guarded)=guarded_replacement(&f,src,code,&domain,cancel)?;
    let mut next=src.to_owned();next.replace_range(f.span,&code);
    Ok((next,json!({"change":"skill-reuse","function":name,"skill":skill["skill_id"],
        "skillRevision":skill["revision"],"domain":domain,"outputExtent":extent,"preservedLocals":locals,
        "protectedReturnCount":f.early.len(),"targetExecuted":false,
        "domainGuardEmitted":guarded,"outsideDomainBehavior":"preserves-prior-return","expressionRoundTripVerified":true})))
}
