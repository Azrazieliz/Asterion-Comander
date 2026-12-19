//! Recognize a complete numerical expression before attempting a copular
//! knowledge query. The original WP09 evaluator owns the actual answer.
use super::*;

fn operand(token:&str,last:Option<i64>)->Option<String>{
    match token.trim(){
        "it"|"that"|"the result"|"the answer"|"the previous result"=>Some(last?.to_string()),
        literal=>Some(literal.parse::<i64>().ok()?.to_string())
    }
}
fn pair(text:&str,separator:&str,last:Option<i64>)->Option<(String,String)>{
    let (a,b)=text.split_once(separator)?;
    Some((operand(a,last)?,operand(b,last)?))
}
fn command(text:&str,last:Option<i64>)->Option<String>{
    let (verb,rest)=text.split_once(' ')?;
    let (left,op,right)=match verb{
        "add"=>{
            let (a,b)=pair(rest," to ",last).or_else(||pair(rest," and ",last))
                .or_else(||Some((operand(rest,last)?,last?.to_string())))?;
            (b,"+",a)
        },
        "subtract"=>{
            let (amount,base)=pair(rest," from ",last).or_else(||Some((operand(rest,last)?,last?.to_string())))?;
            (base,"-",amount)
        },
        "multiply"=>{
            let (a,b)=pair(rest," by ",last).or_else(||pair(rest," and ",last))
                .or_else(||Some((last?.to_string(),operand(rest.strip_prefix("by ")?,last)?)))?;
            (a,"*",b)
        },
        "double"|"triple"=>(operand(rest,last)?,"*",if verb=="double"{"2"}else{"3"}.to_owned()),
        _=>return None,
    };
    Some(format!("({left} {op} {right})"))
}
fn expression(text:&str,last:Option<i64>)->Option<String>{
    let mut buffer=String::new();
    for c in text.chars(){
        if matches!(c,'+'|'-'|'*'|'('|')'|'×'|'−'){buffer.extend([' ',c,' ']);}
        else{buffer.push(c);}
    }
    let mut depth=0usize;let mut negative=false;
    let mut expect=true;let mut seen=false;let mut result=String::new();
    for t in buffer.split_whitespace(){
        let op=match t{"plus"|"+"=>"+","minus"|"-"|"−"=>"-","times"|"*"|"×"|"x"=>"*",_=>t};
        match op{
            "-" if expect&&!negative=>negative=true,
            "(" if expect&&!negative=>{depth+=1;result.push('(');},
            ")" if !expect&&depth>0=>{depth-=1;result.push(')');},
            "+"|"-"|"*" if !expect=>{result.push(' ');result.push_str(op);result.push(' ');expect=true;seen=true;},
            _ if expect=>{
                let value=operand(t,last)?;
                if negative{result.push_str("(0 - ");result.push_str(&value);result.push(')');}
                else{result.push_str(&value);}
                negative=false;expect=false;
            },
            _=>return None,
        }
    }
    (depth==0&&!expect&&seen).then_some(result)
}
pub(super) fn source(s:&Interaction)->Option<String>{
    if !matches!(s.language.as_str(),"en"|"auto"){return None;}
    let lower=s.text.trim().trim_end_matches(['.','?','!']).to_ascii_lowercase();
    let mut body=lower.trim();
    for intro in ["can you ","could you ","would you ","please ","and ","now ","then "]{
        if let Some(tail)=body.strip_prefix(intro){body=tail.trim();}
    }
    for intro in ["what is ","what's ","how much is ","calculate ","evaluate ","compute ","work out "]{
        if let Some(tail)=body.strip_prefix(intro){body=tail.trim();break;}
    }
    let last=s.discourse["lastValue"].as_i64().or_else(||s.discourse["lastInvocation"]["result"].as_i64());
    let body=body.replace("multiplied by ","times ").replace("the previous result","it").replace("the result","it");
    command(&body,last).or_else(||expression(&body,last))
}
