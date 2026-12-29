//! Exact dimensional arithmetic over explicit quantities. No unit guessing,
//! ungrounded rates, affine temperature conversion, or execution of source text.
use super::{numeric_literal,Calculation,Interaction};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};

#[path="quantity_source_units.rs"]mod source_units;
use source_units::UnitRegistry;
/// Stable existing SI components plus open original-source dimensions.
/// Preserve the original wire array for legacy length/time/mass results.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
struct Dim{si:[i32;3],axes:BTreeMap<String,i32>}
impl Dim{
 fn standard(si:[i32;3])->Self{Self{si,axes:BTreeMap::new()}}
 fn source_axis(id:String)->Self{Self{si:[0;3],axes:BTreeMap::from([(id,1)])}}
 fn wire(&self)->Value{if self.axes.is_empty(){json!(self.si)}else{json!({"siLengthTimeMass":self.si,"additionalExactDimensions":self.axes})}}
 fn pow(&mut self,n:i32)->Option<()>{for p in &mut self.si{*p=p.checked_mul(n)?;}for p in self.axes.values_mut(){*p=p.checked_mul(n)?;}Some(())}
}
#[derive(Clone)]
struct Unit{label:String,dim:Dim,scale:String,proofs:BTreeSet<String>}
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
        "1"=>("1",[0;3],"1"),
        _=>return None,
    };Some(Unit{label:label.into(),dim:Dim::standard(dim),scale:scale.into(),proofs:BTreeSet::new()})
}
fn dimension(a:&Dim,b:&Dim,subtract:bool)->Option<Dim>{
    let mut result=a.clone();for i in 0..3{result.si[i]=if subtract{a.si[i].checked_sub(b.si[i])?}else{a.si[i].checked_add(b.si[i])?};}
    for(axis,n)in &b.axes{let p=result.axes.get(axis).copied().unwrap_or(0);let v=if subtract{p.checked_sub(*n)?}else{p.checked_add(*n)?};if v==0{result.axes.remove(axis);}else{result.axes.insert(axis.clone(),v);}}
    Some(result)
}
fn factor(a:&str,b:&str,op:&str)->String{if b=="1"{a.into()}else if a=="1"&&op=="*"{b.into()}else{format!("({a} {op} {b})")}}
fn unit_atom(token:&str,registry:&UnitRegistry)->Option<Unit>{
    let (name,power)=if let Some((a,b))=token.split_once('^'){(a,b.parse::<i32>().ok()?)}else if let Some(a)=token.strip_suffix('²'){(a,2)}else if let Some(a)=token.strip_suffix('³'){(a,3)}else{(token,1)};
    if power==0{return None;}
    let mut u=registry.unit(name)?;u.dim.pow(power)?;
    if power!=1{
        // Nontrivial unit scale powers in the supported source grammar:
        // squared/cubed engineering units. Base SI powers need no allocation.
        if u.scale!="1"{
            // The same exact rational evaluator handles arbitrary powers
            // of a qualified unit scale within the real expression grant.
            u.scale=source_units::exact_scale_power(&u.scale,power,registry.memory)?;
        }
        u.label=format!("{}^{power}",u.label);
    }
    Some(u)
}
fn unit(token:&str,registry:&UnitRegistry)->Option<Unit>{
    let mut start=0;let mut result=Unit{label:String::new(),dim:Dim::default(),scale:"1".into(),proofs:BTreeSet::new()};let mut op='*';
    for (at,ch) in token.char_indices().chain(std::iter::once((token.len(),'\0'))){
        if !matches!(ch,'*'|'/'|'\0'){continue;}
        let atom=unit_atom(&token[start..at],registry)?;
        result.dim=dimension(&result.dim,&atom.dim,op=='/')?;result.proofs.extend(atom.proofs.iter().cloned());
        result.scale=factor(&result.scale,&atom.scale,if op=='/'{"/"}else{"*"});
        if !result.label.is_empty(){result.label.push(op);}
        result.label.push_str(&atom.label);op=ch;start=at+ch.len_utf8();
    }
    (!result.label.is_empty()).then_some(result)
}
fn base_unit(dim:Dim,registry:&UnitRegistry)->Option<Unit>{
 let mut positive=vec![];let mut negative=vec![];
 let mut emit=|n:i32,name:&str|{if n!=0{let power=n.unsigned_abs();let term=if power==1{name.to_owned()}else{format!("{name}^{power}")};if n>0{positive.push(term);}else{negative.push(term);}}};
 for(axis,name)in ["m","s","kg"].into_iter().enumerate(){emit(dim.si[axis],name);}
 let mut proofs=BTreeSet::new();for(axis,n)in &dim.axes{let(label,proof)=registry.axis_basis(axis)?;emit(*n,&label);proofs.insert(proof);}
 let top=if positive.is_empty(){"1".into()}else{positive.join("*")};let label=if negative.is_empty(){top}else{format!("{top}/{}",negative.join("/"))};
 Some(Unit{dim,label,scale:"1".into(),proofs})
}

#[derive(Clone)]
struct Expr{base:String,dim:Dim,has_unit:bool,prior:bool,proofs:BTreeSet<String>}
struct Partial{node:usize,dim:Dim,has_unit:bool,prior:bool,proofs:BTreeSet<String>}
enum Node{Leaf(String),Binary{left:usize,right:usize,op:&'static str}}
fn leaf(arena:&mut Vec<Node>,expr:Expr)->Partial{
    let node=arena.len();arena.push(Node::Leaf(expr.base));
    Partial{node,dim:expr.dim,has_unit:expr.has_unit,prior:expr.prior,proofs:expr.proofs}
}
fn combine(values:&mut Vec<Partial>,arena:&mut Vec<Node>,op:&'static str)->Option<()>{
    let right=values.pop()?;let left=values.pop()?;
    let dim=match op{
        "+"|"-" if left.dim==right.dim=>left.dim.clone(),
        "*"=>dimension(&left.dim,&right.dim,false)?,
        "/"=>dimension(&left.dim,&right.dim,true)?,
        _=>return None,
    };
    let node=arena.len();arena.push(Node::Binary{left:left.node,right:right.node,op});
    let mut proofs=left.proofs;proofs.extend(right.proofs);values.push(Partial{node,dim,has_unit:left.has_unit||right.has_unit,prior:left.prior||right.prior,proofs});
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
fn prior(s:&Interaction,registry:&UnitRegistry)->Option<Expr>{
    let row=&s.discourse["lastQuantity"];
    if row["source"]!=s.discourse["lastValueSource"]||!row["source"].is_string(){return None;}
    let u=unit(row["unit"].as_str()?,registry)?;
    if row["dimension"]!=u.dim.wire(){return None;}
    let mut proofs=registry.prior_proofs(row)?;proofs.extend(u.proofs.iter().cloned());
    let value=exact_value(&row["value"])?;
    Some(Expr{base:factor(&value,&u.scale,"*"),dim:u.dim,has_unit:true,prior:true,proofs})
}
fn expression(text:&str,s:&Interaction,registry:&UnitRegistry,cancel:&AtomicBool)->Option<Expr>{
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
                values.push(leaf(&mut arena,prior(s,registry)?));expect=false;continue;
            }
            if !numeric_literal(t){return None;}
            let u=match tokens.peek(){Some(&next) if next!="1"=>unit(next,registry),_=>None};
            if let Some(u)=u{tokens.next();values.push(leaf(&mut arena,Expr{base:factor(t,&u.scale,"*"),dim:u.dim,has_unit:true,prior:false,proofs:u.proofs}));}
            else{values.push(leaf(&mut arena,Expr{base:t.into(),dim:Dim::default(),has_unit:false,prior:false,proofs:BTreeSet::new()}));}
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
    Some(Expr{base:render(&arena,value.node,cancel)?,dim:value.dim,has_unit:true,prior:value.prior,proofs:value.proofs})
}
pub(super) fn source(s:&Interaction,cancel:&AtomicBool)->Option<Calculation>{
    // Keep SI symbols case-sensitive; only command introductions are folded.
    let original=s.text.as_str();if !original.chars().any(|c|c.is_ascii_digit())&&s.discourse["lastQuantity"].is_null(){return None;}
    let(registry,body_source)=UnitRegistry::acquire(s,cancel)?;let raw=body_source.trim().trim_end_matches(['.','?','!']).trim();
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
            target=Some(unit(body[lead.len()..at].trim(),&registry)?);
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
            target=Some(unit(body[at+separator.len()..].trim(),&registry)?);body=body[..at].trim();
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
    let mut value=expression(body,s,&registry,cancel)?;
    if let Some(scale)=multiplier{
        value.base=factor(&value.base,scale,"*");
        if value.prior&&target.is_none(){target=s.discourse["lastQuantity"]["unit"].as_str().and_then(|u|unit(u,&registry));}
    }
    if speed&&value.dim!=Dim::standard([1,-1,0]){return None;}
    let selected=if let Some(target)=target{target}else{base_unit(value.dim.clone(),&registry)?};
    if value.dim!=selected.dim{return None;}
    let mut inputs=BTreeSet::new();
    if value.prior{
        inputs.insert(s.discourse["lastValueSource"].as_str()?.to_owned());
        inputs.extend(s.discourse["lastValueSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
    }
    let mut proofs=value.proofs;proofs.extend(selected.proofs.iter().cloned());let witnesses=registry.witnesses(&proofs);for w in &witnesses{if let Some(root)=w["body"]["sourceRoot"].as_str(){inputs.insert(root.into());}}
    let mut quantity=json!({"profile":if witnesses.is_empty(){"native-dimensional/1"}else{"native-source-dimensional/2"},"unit":selected.label,"dimension":selected.dim.wire()});
    if !witnesses.is_empty(){quantity["actualSourceUnitDefinitionWitnesses"]=json!(witnesses);quantity["actualOriginalSourceUnitMeaningConditional"]=json!(true);quantity["actualPhysicalUnitTruthIndependentlyEstablished"]=json!(false);}
    Some(Calculation{source:factor(&value.base,&selected.scale,"/"),inputs,french,percent:false,quantity:Some(quantity)})
}

/// Shared dimension/normalization adapter for source-bound numerical
/// formula reasoning. It exposes the existing exact dimensional algebra
/// and current source-unit registry, not a second unit interpretation.
#[derive(Clone,Debug,PartialEq,Eq)]
pub(in crate::cognition::workspace) struct SourceFormulaDimension(Dim);
impl SourceFormulaDimension{
    pub(in crate::cognition::workspace) fn scalar()->Self{Self(Dim::default())}
    pub(in crate::cognition::workspace) fn wire(&self)->Value{self.0.wire()}
    pub(in crate::cognition::workspace) fn multiply(&self,other:&Self)->Option<Self>{dimension(&self.0,&other.0,false).map(Self)}
    pub(in crate::cognition::workspace) fn divide(&self,other:&Self)->Option<Self>{dimension(&self.0,&other.0,true).map(Self)}
    pub(in crate::cognition::workspace) fn power(&self,n:i32)->Option<Self>{if n==0{return Some(Self::scalar());}let mut d=self.0.clone();d.pow(n)?;Some(Self(d))}
}

pub(in crate::cognition::workspace) struct SourceFormulaNormalizedUnit{
    pub label:String,pub dimension:SourceFormulaDimension,pub scale:num_rational::BigRational,pub witnesses:Vec<Value>
}
pub(in crate::cognition::workspace) struct SourceFormulaUnitRegistry(UnitRegistry);
impl SourceFormulaUnitRegistry{
    pub(in crate::cognition::workspace) fn acquire(s:&Interaction,cancel:&AtomicBool)->Option<Self>{
        UnitRegistry::acquire(s,cancel).map(|(registry,_)|Self(registry))
    }
    pub(in crate::cognition::workspace) fn resolve(&self,label:&str,steps:u64,memory:u64,cancel:&AtomicBool)->Result<Option<SourceFormulaNormalizedUnit>,String>{
        // Percent is an exact dimensionless ratio, not a guessed physical
        // unit or a calibrated pixel measurement.
        if label=="%"{return Ok(Some(SourceFormulaNormalizedUnit{label:label.into(),dimension:SourceFormulaDimension::scalar(),scale:num_rational::BigRational::new(1.into(),100.into()),witnesses:vec![]}));}
        let Some(u)=unit(label,&self.0)else{return Ok(None);};
        let e=super::evaluate(&u.scale,cancel,steps,memory)?;
        let n=e["receipt"]["numerator"].as_str().and_then(|v|v.parse::<num_bigint::BigInt>().ok()).ok_or("E_SCOPE: exact source unit scale numerator")?;
        let d=e["receipt"]["denominator"].as_str().and_then(|v|v.parse::<num_bigint::BigInt>().ok()).ok_or("E_SCOPE: exact source unit scale denominator")?;
        if d==num_bigint::BigInt::from(0)||n<=num_bigint::BigInt::from(0){return Ok(None);}
        let witnesses=self.0.witnesses(&u.proofs);if witnesses.len()!=u.proofs.len(){return Ok(None);}
        Ok(Some(SourceFormulaNormalizedUnit{label:u.label,dimension:SourceFormulaDimension(u.dim),scale:num_rational::BigRational::new(n,d),witnesses}))
    }
    pub(in crate::cognition::workspace) fn base_label(&self,dimension:&SourceFormulaDimension)->Option<(String,Vec<Value>)>{
        let unit=base_unit(dimension.0.clone(),&self.0)?;let witnesses=self.0.witnesses(&unit.proofs);(witnesses.len()==unit.proofs.len()).then_some((unit.label,witnesses))
    }
}
