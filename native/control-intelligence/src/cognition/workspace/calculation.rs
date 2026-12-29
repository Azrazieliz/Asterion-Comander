//! Recognize a complete numerical expression before attempting a copular
//! knowledge query. WP09 evaluates integer forms. The exact
//! rational path also handles decimal literals and division without rounding.
use super::*;
#[path="quantity.rs"]
mod quantity;
pub(super) use quantity::{SourceFormulaDimension,SourceFormulaUnitRegistry};

fn numeric_literal(text:&str)->bool{
    let digits=|s:&str|!s.is_empty()&&s.bytes().all(|b|b.is_ascii_digit());
    let unsigned=text.strip_prefix('-').unwrap_or(text);
    unsigned.split_once('.').map_or_else(||digits(unsigned),|(w,f)|(w.is_empty()||digits(w))&&digits(f))
}

fn operand(token:&str,last:Option<&str>)->Option<String>{
    match token.trim(){
        "it"|"that"|"the result"|"the answer"|"the previous result"=>Some(last?.to_string()),
        literal=>numeric_literal(literal).then(||literal.to_owned())
    }
}
fn pair(text:&str,separator:&str,last:Option<&str>)->Option<(String,String)>{
    let (a,b)=text.split_once(separator)?;
    Some((operand(a,last)?,operand(b,last)?))
}
fn command(text:&str,last:Option<&str>)->Option<String>{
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
        "divide"=>{
            let (a,b)=pair(rest," by ",last)
                .or_else(||Some((last?.to_string(),operand(rest.strip_prefix("by ")?,last)?)))?;
            (a,"/",b)
        },
        "double"|"triple"=>(operand(rest,last)?,"*",if verb=="double"{"2"}else{"3"}.to_owned()),
        _=>return None,
    };
    Some(format!("({left} {op} {right})"))
}
fn expression(text:&str,last:Option<&str>)->Option<String>{
    let mut buffer=String::new();
    for c in text.chars(){
        if matches!(c,'+'|'-'|'*'|'('|')'|'×'|'−'|'/'|'÷'){buffer.extend([' ',c,' ']);}
        else{buffer.push(c);}
    }
    let mut groups=Vec::new();let mut negative=false;
    let mut expect=true;let mut seen=false;let mut result=String::new();
    for t in buffer.split_whitespace(){
        let op=match t{"plus"|"+"=>"+","minus"|"-"|"−"=>"-","times"|"*"|"×"|"x"=>"*","/"|"÷"=>"/",_=>t};
        match op{
            "-" if expect&&!negative=>negative=true,
            "(" if expect=>{
                groups.push(negative);
                if negative{result.push_str("(0 - ");negative=false;}
                result.push('(');
            },
            ")" if !expect=>{
                result.push(')');
                if groups.pop()?{result.push(')');}
            },
            "+"|"-"|"*"|"/" if !expect=>{result.push(' ');result.push_str(op);result.push(' ');expect=true;seen=true;},
            _ if expect=>{
                let value=operand(t,last)?;
                if negative{result.push_str("(0 - ");result.push_str(&value);result.push(')');}
                else{result.push_str(&value);}
                negative=false;expect=false;
            },
            _=>return None,
        }
    }
    (groups.is_empty()&&!expect&&seen).then_some(result)
}
// A percentage is a ratio. Keep the denominator explicit so a fractional
// change and its base are combined before any conversion to display text.
fn percentage(text:&str,last:Option<&str>)->Option<String>{
    let rate=|token:&str|operand(token.strip_suffix('%').or_else(||token.strip_suffix(" percent"))?,last);
    if let Some((amount,base))=text.split_once(" of "){
        return Some(format!("(({} / 100) * {})",rate(amount)?,operand(base,last)?));
    }
    let (verb,rest)=text.split_once(' ')?;
    let op=match verb{"increase"=>"+","decrease"=>"-",_=>return None};
    let (base,amount)=rest.split_once(" by ")?;
    Some(format!("({} * ((100 {op} {}) / 100))",operand(base,last)?,rate(amount)?))
}

// Normalize only the bounded numerical grammar. A bare comma in auto
// language can be a thousands separator and is not evidence of a decimal.
fn french_body(text:&str)->Option<String>{
    let mut body=text;
    for prefix in ["et ","maintenant ","puis ","peux-tu ","combien font ","combien fait ","calcule ","évalue "]{
        if let Some(rest)=body.strip_prefix(prefix){body=rest;}
    }
    let cleaned=body.replace("du résultat","de ça").replace("ce résultat","ça")
        .replace("le résultat","ça").replace("divisé par","/").replace("multiplié par","*")
        .replace("pour cent","%").replace(',',".");
    let subtract=cleaned.starts_with("soustrais ");
    let mut words=Vec::new();
    for token in cleaned.split_whitespace(){
        words.push(match token{
            "ajoute"=>"add","soustrais"=>"subtract","multiplie"=>"multiply","divise"=>"divide",
            "fois"=>"*","moins"=>"-","par"=>"by","à"=>"to","et"=>"and","ça"|"cela"=>"it",
            "de" if subtract=>"from","de"=>"of","plus"|"double"|"triple"|"x"=>token,
            _ if token.chars().all(|c|c.is_ascii_digit()||"+-−×*/÷().%".contains(c))=>token,
            _=>return None,
        });
    }
    Some(words.join(" "))
}

pub(super) struct Calculation{
    pub source:String,pub inputs:BTreeSet<String>,pub french:bool,pub percent:bool,pub quantity:Option<Value>,
}

pub(super) fn needs_exact(source:&str)->bool{
    // For addition, subtraction and multiplication, the sum of input digit
    // lengths bounds the magnitude of every intermediate. Keep WP09 for
    // provably small integers and use arbitrary precision beyond that range.
    source.contains(['.','/'])||source.bytes().filter(u8::is_ascii_digit).take(19).count()==19
}

pub(super) fn source(s:&Interaction,cancel:&AtomicBool)->Option<Calculation>{
    if !matches!(s.language.as_str(),"en"|"fr"|"auto"){return None;}
    if let Some(quantity)=quantity::source(s,cancel){return Some(quantity);}
    let lower=s.text.trim().trim_end_matches(['.','?','!']).to_lowercase();
    let normalized=lower.split_whitespace().collect::<Vec<_>>().join(" ");
    let french=s.language=="fr"||(s.language=="auto"&&normalized.split_whitespace().any(|w|
        matches!(w,"combien"|"calcule"|"évalue"|"ajoute"|"soustrais"|"multiplie"|"divise"|"fois"|"moins"|"résultat"|"divisé"|"multiplié"|"ça")));
    let translated;
    let mut body=normalized.as_str();
    if french{
        translated=french_body(body)?;
        body=&translated;
    }else{
        for intro in ["can you ","could you ","would you ","please ","and ","now ","then "]{
            if let Some(tail)=body.strip_prefix(intro){body=tail.trim();}
        }
        for intro in ["what is ","what's ","how much is ","calculate ","evaluate ","compute ","work out "]{
            if let Some(tail)=body.strip_prefix(intro){body=tail.trim();break;}
        }
    }
    let prior=&s.discourse["lastValue"];
    // An invocation may survive to allow a repeat even after a status
    // observation has explicitly revoked its scalar result.
    let integer=prior.as_i64();
    let prior_text=integer.map(|n|n.to_string()).or_else(||{
        // Strings from arbitrary tools are data, never expression source.
        let raw=prior.as_str()?;
        if s.discourse["exactValueSource"]!=s.discourse["lastValueSource"]||
            !s.discourse["lastValueSource"].is_string(){return None;}
        let (n,d)=raw.split_once('/').unwrap_or((raw,"1"));
        (numeric_literal(n)&&numeric_literal(d)).then(||format!("({n} / {d})"))
    });
    // Only the operand grammar can emit this placeholder. Substitute after
    // parsing so independent expressions never inherit a previous answer.
    let last=prior_text.as_ref().map(|_|"@");
    let body=body.split_whitespace().collect::<Vec<_>>().join(" ").replace("multiplied by ","times ").replace("divided by ","/ ").replace("the previous result","it").replace("the result","it");
    let percent=body.starts_with("what percentage of ");
    let template=if let Some(rest)=body.strip_prefix("what percentage of "){
        let (base,part)=pair(rest," is ",last)?;
        format!("(({part} / {base}) * 100)")
    }else{
        percentage(&body,last).or_else(||command(&body,last)).or_else(||expression(&body,last))?
    };
    let mut inputs=BTreeSet::new();
    let source=if template.contains('@'){
        inputs.insert(s.discourse["lastValueSource"].as_str().filter(|v|!v.is_empty())?.to_owned());
        inputs.extend(s.discourse["lastValueSources"].as_array().into_iter().flatten()
            .filter_map(Value::as_str).map(str::to_owned));
        template.replace('@',&prior_text?)
    }else{template};
    Some(Calculation{source,inputs,french,percent,quantity:None})
}

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{ToPrimitive,Zero};

fn decimal(literal:&str)->Result<BigRational,String>{
    if !numeric_literal(literal){return Err("E_TYPE: invalid decimal".into());}
    let places=literal.split_once('.').map_or(0,|(_,frac)|frac.len());
    let scale=u32::try_from(places).map_err(|_|"E_RESOURCE: decimal scale exceeds memory")?;
    let numerator=literal.replace('.', "").parse::<BigInt>().map_err(|_|"E_TYPE: decimal digits")?;
    Ok(BigRational::new(numerator,BigInt::from(10).pow(scale)))
}

fn apply(values:&mut Vec<BigRational>,op:&str)->Result<(),String>{
    let b=values.pop().ok_or("E_SYNTAX: missing right operand")?;
    let a=values.pop().ok_or("E_SYNTAX: missing left operand")?;
    values.push(match op{
        "+"=>a+b,"-"=>a-b,"*"=>a*b,
        "/" if b.is_zero()=>return Err("E_ARITHMETIC: zero denominator".into()),
        "/"=>a/b,
        _=>return Err("E_SYNTAX: unknown exact operation".into()),
    });
    Ok(())
}

// Iterative precedence reduction. Only complete numerical expressions reach
// this evaluator. In particular it never evaluates an arbitrary chat string.
pub(super) fn evaluate(source:&str,cancel:&AtomicBool,steps:u64,memory:u64)->Result<Value,String>{
    if (source.len() as u64).saturating_mul(256)>memory{
        return Err("E_RESOURCE: exact expression memory".into());
    }
    let spaced=source.replace('('," ( ").replace(')'," ) ");
    let mut values=Vec::new();
    let mut ops=Vec::new();
    let precedence=|op:&str|match op{"*"|"/"=>2,"+"|"-"=>1,_=>0};
    let mut used=0u64;
    let mut expect=true;
    for token in spaced.split_whitespace(){
        if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: exact calculation".into());}
        used=used.saturating_add(token.len() as u64);
        if used>steps{return Err("E_RESOURCE: exact expression execution budget".into());}
        match token{
            "(" if expect=>ops.push(token),
            ")" if !expect=>loop{
                let op=ops.pop().ok_or("E_SYNTAX: unmatched closing parenthesis")?;
                if op=="("{break;}
                apply(&mut values,op)?;
            },
            "+"|"-"|"*"|"/" if !expect=>{
                while ops.last().is_some_and(|op|precedence(op)>=precedence(token)){
                    apply(&mut values,ops.pop().unwrap())?;
                }
                ops.push(token);expect=true;
            },
            _ if expect=>{values.push(decimal(token)?);expect=false;},
            _=>return Err("E_SYNTAX: missing exact operator".into()),
        }
    }
    while let Some(op)=ops.pop(){apply(&mut values,op)?;}
    if expect||values.len()!=1{return Err("E_SYNTAX: incomplete exact expression".into());}
    let result=values.pop().unwrap();
    let value=if result.is_integer(){
        result.numer().to_i64().map(Value::from).unwrap_or_else(||json!(result.to_string()))
    }else{json!(result.to_string())};
    Ok(json!({"sourceProfile":"control-exact-rational/1","result":value,
        "receipt":{"steps":used,"numerator":result.numer().to_string(),"denominator":result.denom().to_string()}}))
}
