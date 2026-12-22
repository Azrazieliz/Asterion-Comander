//! Exact dimensional arithmetic over explicit quantities. No unit guessing,
//! ungrounded rates, affine temperature conversion, or execution of source text.
use super::{numeric_literal,Calculation,Interaction};
use serde_json::{json,Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool,Ordering};

type Dim=[i32;3]; // length, time, mass
const SCALAR:Dim=[0;3];
#[derive(Clone)]
struct Unit{label:String,dim:Dim,scale:String}
fn atomic_unit(name:&str)->Option<Unit>{
    let (label,dim,scale)=match name{
        "m"|"meter"|"meters"|"metre"|"metres"|"mètre"|"mètres"=>("m",[1,0,0],"1"),
        "km"|"kilometer"|"kilometers"|"kilometre"|"kilometres"|"kilomètre"|"kilomètres"=>("km",[1,0,0],"1000"),
        "cm"|"centimeter"|"centimeters"|"centimetre"|"centimetres"|"centimètre"|"centimètres"=>("cm",[1,0,0],"(1 / 100)"),
        "mm"|"millimeter"|"millimeters"|"millimètre"|"millimètres"=>("mm",[1,0,0],"(1 / 1000)"),
        "s"|"sec"|"second"|"seconds"|"seconde"|"secondes"=>("s",[0,1,0],"1"),
        "ms"|"millisecond"|"milliseconds"=>("ms",[0,1,0],"(1 / 1000)"),
        "min"|"minute"|"minutes"=>("min",[0,1,0],"60"),
        "h"|"hr"|"hour"|"hours"|"heure"|"heures"=>("h",[0,1,0],"3600"),
        "kg"|"kilogram"|"kilograms"|"kilogramme"|"kilogrammes"=>("kg",[0,0,1],"1"),
        "g"|"gram"|"grams"|"gramme"|"grammes"=>("g",[0,0,1],"(1 / 1000)"),
        "mg"|"milligram"|"milligrams"=>("mg",[0,0,1],"(1 / 1000000)"),
        "L"|"liter"|"liters"|"litre"|"litres"=>("L",[3,0,0],"(1 / 1000)"),
        "mL"|"milliliter"|"milliliters"=>("mL",[3,0,0],"(1 / 1000000)"),
        "Hz"|"hertz"=>("Hz",[0,-1,0],"1"),
        "kHz"=>("kHz",[0,-1,0],"1000"),
        "N"|"newton"|"newtons"=>("N",[1,-2,1],"1"),
        "kN"=>("kN",[1,-2,1],"1000"),
        "Pa"|"pascal"|"pascals"=>("Pa",[-1,-2,1],"1"),
        "kPa"=>("kPa",[-1,-2,1],"1000"),
        "MPa"=>("MPa",[-1,-2,1],"1000000"),
        "J"|"joule"|"joules"=>("J",[2,-2,1],"1"),
        "kJ"=>("kJ",[2,-2,1],"1000"),
        "W"|"watt"|"watts"=>("W",[2,-3,1],"1"),
        "kW"=>("kW",[2,-3,1],"1000"),
        "Wh"=>("Wh",[2,-2,1],"3600"),
        "kWh"=>("kWh",[2,-2,1],"3600000"),
        "1"=>("1",SCALAR,"1"),
        _=>return None,
    };Some(Unit{label:label.into(),dim,scale:scale.into()})
}
fn dimension(a:Dim,b:Dim,subtract:bool)->Option<Dim>{
    let mut result=SCALAR;for i in 0..3{result[i]=if subtract{a[i].checked_sub(b[i])?}else{a[i].checked_add(b[i])?};}Some(result)
}
fn factor(a:&str,b:&str,op:&str)->String{if b=="1"{a.into()}else if a=="1"&&op=="*"{b.into()}else{format!("({a} {op} {b})")}}
fn unit_atom(token:&str)->Option<Unit>{
    let (name,power)=if let Some((a,b))=token.split_once('^'){(a,b.parse::<i32>().ok()?.checked_abs()?)}else if let Some(a)=token.strip_suffix('²'){(a,2)}else if let Some(a)=token.strip_suffix('³'){(a,3)}else{(token,1)};
    if token.contains("^-")||power<1{return None;}
    let mut u=atomic_unit(name)?;
    for v in &mut u.dim{*v=v.checked_mul(power)?;}
    if power!=1{
        // Nontrivial unit scale powers in the supported source grammar:
        // squared/cubed engineering units. Base SI powers need no allocation.
        if u.scale!="1"{
            if !matches!(power,2|3){return None;}
            let base=u.scale.clone();u.scale=factor(&base,&base,"*");if power==3{u.scale=factor(&u.scale,&base,"*");}
        }
        u.label=format!("{}^{power}",u.label);
    }
    Some(u)
}
fn unit(token:&str)->Option<Unit>{
    let mut start=0;let mut result=Unit{label:String::new(),dim:SCALAR,scale:"1".into()};let mut op='*';
    for (at,ch) in token.char_indices().chain(std::iter::once((token.len(),'\0'))){
        if !matches!(ch,'*'|'/'|'\0'){continue;}
        let atom=unit_atom(&token[start..at])?;
        result.dim=dimension(result.dim,atom.dim,op=='/')?;
        result.scale=factor(&result.scale,&atom.scale,if op=='/'{"/"}else{"*"});
        if !result.label.is_empty(){result.label.push(op);}
        result.label.push_str(&atom.label);op=ch;start=at+ch.len_utf8();
    }
    (!result.label.is_empty()).then_some(result)
}
fn base_unit(dim:Dim)->Unit{
    let mut positive=vec![];let mut negative=vec![];
    for (axis,name) in ["m","s","kg"].into_iter().enumerate(){
        let n=dim[axis];if n==0{continue;}
        let abs=n.unsigned_abs();let term=if abs==1{name.to_owned()}else{format!("{name}^{abs}")};
        if n>0{positive.push(term);}else{negative.push(term);}
    }
    let top=if positive.is_empty(){"1".into()}else{positive.join("*")};
    // Keep a slash for each denominator factor; this is also the unit parser's
    // left-associative source form and preserves the exact retained dimension.
    let label=if negative.is_empty(){top}else{format!("{top}/{}",negative.join("/"))};
    Unit{dim,label,scale:"1".into()}
}

#[derive(Clone)]
struct Expr{base:String,dim:Dim,has_unit:bool,prior:bool}
struct Partial{node:usize,dim:Dim,has_unit:bool,prior:bool}
enum Node{Leaf(String),Binary{left:usize,right:usize,op:&'static str}}
fn leaf(arena:&mut Vec<Node>,expr:Expr)->Partial{
    let node=arena.len();arena.push(Node::Leaf(expr.base));
    Partial{node,dim:expr.dim,has_unit:expr.has_unit,prior:expr.prior}
}
fn combine(values:&mut Vec<Partial>,arena:&mut Vec<Node>,op:&'static str)->Option<()>{
    let right=values.pop()?;let left=values.pop()?;
    let dim=match op{
        "+"|"-" if left.dim==right.dim=>left.dim,
        "*"=>dimension(left.dim,right.dim,false)?,
        "/"=>dimension(left.dim,right.dim,true)?,
        _=>return None,
    };
    let node=arena.len();arena.push(Node::Binary{left:left.node,right:right.node,op});
    values.push(Partial{node,dim,has_unit:left.has_unit||right.has_unit,prior:left.prior||right.prior});
    Some(())
}
fn render(arena:&[Node],root:usize,cancel:&AtomicBool)->Option<String>{
    // Iterative exact expression emission: repeatedly combining left-hand
    // strings would otherwise copy every earlier term in a long sum.
    enum Piece{Node(usize),Text(&'static str)}
    let mut pending=vec![Piece::Node(root)];let mut text=String::new();
    while let Some(piece)=pending.pop(){
        if cancel.load(Ordering::Acquire){return None;}
        match piece{
            Piece::Text(t)=>text.push_str(t),
            Piece::Node(i)=>match arena.get(i)?{
                Node::Leaf(value)=>text.push_str(value),
                Node::Binary{left,right,op}=>{
                    pending.extend([Piece::Text(")"),Piece::Node(*right),Piece::Text(" "),Piece::Text(op),
                        Piece::Text(" "),Piece::Node(*left),Piece::Text("(")]);
                },
            },
        }
    }
    Some(text)
}
fn exact_value(value:&Value)->Option<String>{
    if let Some(v)=value.as_i64(){return Some(v.to_string());}
    let raw=value.as_str()?;let (n,d)=raw.split_once('/').unwrap_or((raw,"1"));
    (numeric_literal(n)&&numeric_literal(d)).then(||format!("({n} / {d})"))
}
fn prior(s:&Interaction)->Option<Expr>{
    let row=&s.discourse["lastQuantity"];
    if row["source"]!=s.discourse["lastValueSource"]||!row["source"].is_string(){return None;}
    let u=unit(row["unit"].as_str()?)?;
    if row["dimension"]!=json!(u.dim){return None;}
    let value=exact_value(&row["value"])?;
    Some(Expr{base:factor(&value,&u.scale,"*"),dim:u.dim,has_unit:true,prior:true})
}
fn expression(text:&str,s:&Interaction,cancel:&AtomicBool)->Option<Expr>{
    let mut spaced=String::new();
    for ch in text.chars(){if cancel.load(Ordering::Acquire){return None;}if matches!(ch,'('|')'|'×'|'÷'|'−'){spaced.extend([' ',ch,' ']);}else{spaced.push(ch);}}
    let mut tokens=spaced.split_whitespace().peekable();let mut values=Vec::new();let mut arena=Vec::new();let mut ops:Vec<&'static str>=Vec::new();
    let precedence=|op:&str|match op{"*"|"/"=>2,"+"|"-"=>1,_=>0};
    let mut expect=true;
    while let Some(t)=tokens.next(){
        if cancel.load(Ordering::Acquire){return None;}
        if expect{
            if t=="("{ops.push("(");continue;}
            if t.eq_ignore_ascii_case("it")||t.eq_ignore_ascii_case("that")||t=="ça"{
                values.push(leaf(&mut arena,prior(s)?));expect=false;continue;
            }
            if !numeric_literal(t){return None;}
            let u=match tokens.peek(){Some(&next) if next!="1"=>unit(next),_=>None};
            if let Some(u)=u{tokens.next();values.push(leaf(&mut arena,Expr{base:factor(t,&u.scale,"*"),dim:u.dim,has_unit:true,prior:false}));}
            else{values.push(leaf(&mut arena,Expr{base:t.into(),dim:SCALAR,has_unit:false,prior:false}));}
            expect=false;continue;
        }
        if t==")"{
            loop{let op=ops.pop()?;if op=="("{break;}combine(&mut values,&mut arena,op)?;}
            continue;
        }
        let op=match t{
            "+"|"plus"=>"+","-"|"−"|"minus"|"moins"=>"-",
            "*"|"×"|"times"|"fois"=>"*","/"|"÷"=>"/",
            "multiplied" if tokens.next()==Some("by")=>"*",
            "divided" if tokens.next()==Some("by")=>"/",
            _=>return None,
        };
        while ops.last().is_some_and(|p|precedence(p)>=precedence(op)){combine(&mut values,&mut arena,ops.pop()?)?;}
        ops.push(op);expect=true;
    }
    while let Some(op)=ops.pop(){if op=="("{return None;}combine(&mut values,&mut arena,op)?;}
    if expect||values.len()!=1{return None;}let value=values.pop()?;if !value.has_unit{return None;}
    Some(Expr{base:render(&arena,value.node,cancel)?,dim:value.dim,has_unit:true,prior:value.prior})
}
pub(super) fn source(s:&Interaction,cancel:&AtomicBool)->Option<Calculation>{
    // Keep SI symbols case-sensitive; only command introductions are folded.
    let raw=s.text.trim().trim_end_matches(['.','?','!']).trim();
    let lower=raw.to_ascii_lowercase();
    let mut body=raw;let mut convert=false;let mut speed=false;
    let mut french=s.language=="fr";
    for lead in ["please ","can you ","could you ","peux-tu ","s'il te plaît "]{if lower.starts_with(lead){
        body=&raw[lead.len()..];french|=matches!(lead,"peux-tu "|"s'il te plaît ");break;
    }}
    let lower=body.to_ascii_lowercase();
    let mut target=None;
    // The target can precede or follow a complete quantity expression.
    for (lead,separator,is_french) in [("how many "," are in ",false),("combien de "," y a-t-il dans ",true),("combien de "," dans ",true)]{
        if lower.starts_with(lead){
            let Some(relative)=lower[lead.len()..].find(separator)else{continue;};
            let at=relative+lead.len();
            target=Some(unit(body[lead.len()..at].trim())?);
            body=body[at+separator.len()..].trim();french|=is_french;break;
        }
    }
    let lower=body.to_ascii_lowercase();
    if target.is_none(){
        for lead in ["what is the average speed for ","average speed for ","what is the speed for ","speed for ","vitesse moyenne pour "]{
            if lower.starts_with(lead){body=&body[lead.len()..];speed=true;french|=lead=="vitesse moyenne pour ";break;}
        }
        if !speed{
            for lead in ["convert ","convertis ","what is ","how much is ","calculate ","evaluate ","compute ","work out ","calcule "]{
                if lower.starts_with(lead){body=&body[lead.len()..];convert=matches!(lead,"convert "|"convertis ");french|=matches!(lead,"convertis "|"calcule ");break;}
            }
        }
        if convert{
            let folded=body.to_ascii_lowercase();
            let separator=if french&&folded.contains(" en "){" en "}else{" to "};
            let at=folded.rfind(separator)?;
            target=Some(unit(body[at+separator.len()..].trim())?);body=body[..at].trim();
        }
    }
    let mut multiplier=None;
    for (prefix,scale) in [("double ","2"),("triple ","3")]{
        if body.to_ascii_lowercase().starts_with(prefix){body=body[prefix.len()..].trim();multiplier=Some(scale);break;}
    }
    let rate;
    if speed{
        let (a,b)=body.split_once(if french{" en "}else{" in "})?;
        rate=format!("{a} / {b}");body=&rate;
    }
    let mut value=expression(body,s,cancel)?;
    if let Some(scale)=multiplier{
        value.base=factor(&value.base,scale,"*");
        if value.prior&&target.is_none(){target=s.discourse["lastQuantity"]["unit"].as_str().and_then(unit);}
    }
    if speed&&value.dim!=[1,-1,0]{return None;}
    let selected=target.unwrap_or_else(||base_unit(value.dim));
    if value.dim!=selected.dim{return None;}
    let mut inputs=BTreeSet::new();
    if value.prior{
        inputs.insert(s.discourse["lastValueSource"].as_str()?.to_owned());
        inputs.extend(s.discourse["lastValueSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
    }
    Some(Calculation{source:factor(&value.base,&selected.scale,"/"),inputs,french,percent:false,
        quantity:Some(json!({"profile":"native-dimensional/1","unit":selected.label,"dimension":selected.dim}))})
}
