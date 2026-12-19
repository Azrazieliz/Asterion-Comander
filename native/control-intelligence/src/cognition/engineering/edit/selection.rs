//! Closed, native synthesis for first/last-match selection over a list of
//! signed integers. Natural-language admission, source synthesis, and the
//! independent source-replay side all operate without a Python runtime.
use super::binding;
use serde_json::{json, Value};
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Selector { First, Last }
#[derive(Clone, Copy)]
enum Atom { Eq(i64), Ne(i64), Lt(i64), Le(i64), Gt(i64), Ge(i64), Mod { divisor: i64, remainder: i64 }, Between(i64,i64) }
struct Contract<'a> {
    name: &'a str,
    argument: &'a str,
    selector: Selector,
    // Disjunction of ordered conjunctions. A leading predicate on the
    // selected integer applies to every alternative in its relative clause.
    groups: Vec<Vec<Atom>>,
    otherwise: Option<i64>,
}

#[derive(Clone, Copy)]
enum Token<'a> { Word(&'a str), Integer(i64), Mark(u8) }
#[derive(Clone, Copy)]
struct Cursor<'a> { input: &'a str, at: usize }
impl<'a> Cursor<'a> {
    fn new(input: &'a str) -> Self { Self{input,at:0} }
    fn next(&mut self)->Option<Token<'a>>{
        let bytes=self.input.as_bytes();
        let mut i=self.at;
        while matches!(bytes.get(i),Some(b' '|b'\t'|b'\r'|b'\n')) {i+=1;}
        let start=i;
        let token=match *bytes.get(i)?{
            b'a'..=b'z'|b'A'..=b'Z'|b'_'=>{
                i+=1;
                while bytes.get(i).is_some_and(|b|b.is_ascii_alphanumeric()||*b==b'_'){i+=1;}
                Token::Word(&self.input[start..i])
            }
            b'0'..=b'9'|b'-'=>{
                i+=1;
                while bytes.get(i).is_some_and(u8::is_ascii_digit){i+=1;}
                Token::Integer(self.input[start..i].parse().ok()?)
            }
            mark @ (b'('|b')'|b','|b'.'|b'!'|b'?')=>{i+=1;Token::Mark(mark)}
            _=>return None,
        };
        self.at=i;
        Some(token)
    }
    fn words(&mut self, expect: &[&str]) -> bool {
        let mut probe=*self;
        if expect.iter().all(|w|matches!(probe.next(),Some(Token::Word(got)) if got.eq_ignore_ascii_case(w))) {
            *self=probe;true
        }else{false}
    }
    fn mark(&mut self, expect: u8) -> bool {
        let mut probe=*self;
        if matches!(probe.next(),Some(Token::Mark(got)) if got==expect){*self=probe;true}else{false}
    }
    fn ident(&mut self) -> Option<&'a str> {
        match self.next()?{Token::Word(w) if binding(w)=>Some(w),_=>None}
    }
    fn integer(&mut self) -> Option<i64> {
        match self.next()?{Token::Integer(n)=>Some(n),_=>None}
    }
    fn done(&self) -> bool {self.input[self.at..].trim().is_empty()}
}

impl Atom {
    fn parity(remainder: i64) -> Self { Self::Mod{divisor:2,remainder} }
    fn parse(c:&mut Cursor<'_>)->Option<Self>{
        if c.words(&["even"]){Some(Self::parity(0))}
        else if c.words(&["odd"]){Some(Self::parity(1))}
        else if c.words(&["divisible","by"]){let n=c.integer()?; (n>0).then_some(Self::Mod{divisor:n,remainder:0})}
        else if c.words(&["not","equal","to"]){Some(Self::Ne(c.integer()?))}
        else if c.words(&["equal","to"]){Some(Self::Eq(c.integer()?))}
        else if c.words(&["greater","than","or","equal","to"])||c.words(&["at","least"]){Some(Self::Ge(c.integer()?))}
        else if c.words(&["greater","than"]){Some(Self::Gt(c.integer()?))}
        else if c.words(&["less","than","or","equal","to"])||c.words(&["at","most"]){Some(Self::Le(c.integer()?))}
        else if c.words(&["less","than"]){Some(Self::Lt(c.integer()?))}
        else if c.words(&["between"]){
            let lo=c.integer()?;if !c.words(&["and"]){return None}let hi=c.integer()?;
            (lo<=hi&&c.words(&["inclusive"])).then_some(Self::Between(lo,hi))
        }else{None}
    }
    // Reference semantics describe the desired relation, not the emitted
    // loop or its control flow.
    fn specification(self,n:i64)->bool{
        use std::cmp::Ordering::*;
        match self {
            Self::Eq(v)=>n.cmp(&v)==Equal, Self::Ne(v)=>n.cmp(&v)!=Equal,
            Self::Lt(v)=>n.cmp(&v)==Less, Self::Le(v)=>n.cmp(&v)!=Greater,
            Self::Gt(v)=>n.cmp(&v)==Greater, Self::Ge(v)=>n.cmp(&v)!=Less,
            Self::Mod{divisor,remainder}=>((n as i128-remainder as i128) % divisor as i128)==0,
            Self::Between(lo,hi)=>(lo..=hi).contains(&n),
        }
    }
    fn expression(self,n:&str)->String{
        match self {
            Self::Eq(v)=>format!("{n} == {v}"), Self::Ne(v)=>format!("{n} != {v}"),
            Self::Lt(v)=>format!("{n} < {v}"), Self::Le(v)=>format!("{n} <= {v}"),
            Self::Gt(v)=>format!("{n} > {v}"), Self::Ge(v)=>format!("{n} >= {v}"),
            Self::Mod{divisor,remainder}=>format!("{n} % {divisor} == {remainder}"),
            Self::Between(lo,hi)=>format!("{n} >= {lo} and {n} <= {hi}"),
        }
    }
    fn boundaries(self, out:&mut BTreeSet<i64>){
        let mut around=|x:i64|out.extend([x.saturating_sub(1),x,x.saturating_add(1)]);
        match self {
            Self::Eq(v)|Self::Ne(v)|Self::Lt(v)|Self::Le(v)|Self::Gt(v)|Self::Ge(v)=>around(v),
            Self::Between(lo,hi)=>{around(lo);around(hi);}
            Self::Mod{divisor,remainder}=>{
                around(remainder);
                around(remainder.saturating_add(divisor));
                around(remainder.saturating_sub(divisor));
            }
        }
    }
    fn describe(self)->Value{
        match self {
            Self::Eq(v)=>json!({"relation":"eq","value":v}), Self::Ne(v)=>json!({"relation":"ne","value":v}),
            Self::Lt(v)=>json!({"relation":"lt","value":v}), Self::Le(v)=>json!({"relation":"le","value":v}),
            Self::Gt(v)=>json!({"relation":"gt","value":v}), Self::Ge(v)=>json!({"relation":"ge","value":v}),
            Self::Mod{divisor,remainder}=>json!({"relation":"mod","divisor":divisor,"remainder":remainder}),
            Self::Between(lo,hi)=>json!({"relation":"closed-interval","min":lo,"max":hi}),
        }
    }
}
fn contract(text:&str)->Option<Contract<'_>>{
    let mut c=Cursor::new(text);
    c.words(&["please"]);
    if !c.words(&["write","a","python","function"])&&!c.words(&["implement","a","python","function"]){return None;}
    let name=c.ident()?;
    if !c.mark(b'('){return None}
    let argument=c.ident()?;
    if !c.mark(b')')||(!c.words(&["that","returns","the"])&&!c.words(&["that","selects","the"])){return None;}
    let selector=if c.words(&["first"]){Selector::First}else if c.words(&["last"]){Selector::Last}else{return None};
    let base=if c.words(&["even"]){Some(Atom::parity(0))}
        else if c.words(&["odd"]){Some(Atom::parity(1))}else{None};
    if !c.words(&["integer","in"]){return None}
    if c.ident()?!=argument {return None;}
    let mut clauses=Vec::new();
    if c.words(&["that","is"]){
        let requires_alternative=c.words(&["either"]);
        let mut current:Vec<_>=base.into_iter().collect();
        current.push(Atom::parse(&mut c)?);
        loop {
            let mut probe=c;
            if probe.words(&["and"]){
                probe.words(&["is"]);
                current.push(Atom::parse(&mut probe)?);
            }else if probe.words(&["or"]){
                probe.words(&["is"]);
                // "or" also starts the existing fallback. Do not consume
                // the connector unless a complete next predicate follows.
                let Some(next)=Atom::parse(&mut probe)else{break;};
                clauses.push(current);
                current=base.into_iter().chain(std::iter::once(next)).collect();
            }else{break;}
            c=probe;
        }
        if requires_alternative&&clauses.is_empty(){return None;}
        clauses.push(current);
    }else{
        clauses.push(vec![base?]);
    }
    let single=if clauses.len()==1{clauses[0].as_slice()}else{&[]};
    c.mark(b',');
    if !c.words(&["or"]){return None;}
    let otherwise=if c.words(&["none"]){None}else{Some(c.integer()?)};
    if !c.words(&["if","nothing","matches"])&&!c.words(&["if","none","match"])&&!c.words(&["if","no","match"])&&
        !c.words(&["if","there","is","no","match"])&&!c.words(&["if","there","are","no","matches"])&&
        !c.words(&["if","there","are","no","matching","integers"])&&
        !(matches!(single,[Atom::Mod{divisor:2,remainder:0}])&&c.words(&["if","there","are","no","even","integers"]))&&
        !(matches!(single,[Atom::Mod{divisor:2,remainder:1}])&&c.words(&["if","there","are","no","odd","integers"])){return None;}
    let _=c.mark(b'.')||c.mark(b'!')||c.mark(b'?');
    if !c.done(){return None;}
    Some(Contract{name,argument,selector,groups:clauses,otherwise})
}

#[derive(Clone,Copy,PartialEq,Eq)]
enum Strategy { ForwardReturn, ForwardRetain, ReverseReturn }
impl Strategy {
    fn name(self)->&'static str{match self{Self::ForwardReturn=>"forward-early-return",Self::ForwardRetain=>"forward-retain-last",Self::ReverseReturn=>"reverse-slice-early-return"}}
    fn supports(self, selector: Selector)->bool{
        matches!((self,selector),(Self::ForwardReturn,Selector::First)|(Self::ForwardRetain|Self::ReverseReturn,Selector::Last))
    }
    fn copies_input(self)->bool{matches!(self,Self::ReverseReturn)}
}
fn fresh(base:&str, forbidden:&[&str])->String{
    let mut s=base.to_owned();
    while forbidden.contains(&s.as_str()){s.push('_');}
    s
}
fn render(c:&Contract<'_>,strategy:Strategy)->String{
    let item=fresh("_item",&[c.name,c.argument]);
    let result=fresh("_result",&[c.name,c.argument,&item]);
    let cond=c.groups.iter().map(|group|{
        let clause=group.iter().map(|a|a.expression(&item)).collect::<Vec<_>>().join(" and ");
        if c.groups.len()>1&&clause.contains(" and "){format!("({clause})")}else{clause}
    }).collect::<Vec<_>>().join(" or ");
    let fallback=c.otherwise.map_or_else(||"None".into(),|x|x.to_string());
    let f=c.name;let xs=c.argument;
    match strategy{
        Strategy::ForwardReturn=>format!("def {f}({xs}):\n    for {item} in {xs}:\n        if {cond}:\n            return {item}\n    return {fallback}"),
        Strategy::ReverseReturn=>format!("def {f}({xs}):\n    for {item} in {xs}[::-1]:\n        if {cond}:\n            return {item}\n    return {fallback}"),
        Strategy::ForwardRetain=>format!("def {f}({xs}):\n    {result} = {fallback}\n    for {item} in {xs}:\n        if {cond}:\n            {result} = {item}\n    return {result}"),
    }
}

// Read the emitted source back rather than checking only the pre-emission plan.
// This deliberately small decoder handles the emitted primitive, side-effect-free
// Python statements and reports no equivalence outside them.
struct Compare<'a>{op:&'a str,rhs:i64,modulus:Option<i64>}
impl Compare<'_>{
    fn replay(&self,n:i64)->bool{
        let left=self.modulus.map_or(n,|d|n.rem_euclid(d));
        let right=self.rhs;
        match self.op{"=="=>left==right,"!="=>left!=right,"<"=>left<right,"<="=>left<=right,">"=>left>right,">="=>left>=right,_=>false}
    }
}
fn comparison<'a>(item:&str,text:&'a str)->Option<Compare<'a>>{
    let parts:Vec<_>=text.split_ascii_whitespace().collect();
    let (a,op,rhs,modulus)=match parts.as_slice(){
        [a,op,b] if matches!(*op,"=="|"!="|"<"|"<="|">"|">=")=>(*a,*op,b.parse().ok()?,None),
        [a,"%",m,"==",b]=>{
            let divisor=m.parse::<i64>().ok()?;let residue=b.parse::<i64>().ok()?;
            if divisor<=0||residue<0||residue>=divisor{return None;}
            (*a,"==",residue,Some(divisor))
        }
        _=>return None,
    };
    (a==item).then_some(Compare{op,rhs,modulus})
}
fn fallback(source:&str)->Option<Option<i64>>{
    if source=="None"{Some(None)}else{source.parse().ok().map(Some)}
}
struct Decoded<'a>{name:&'a str,argument:&'a str,strategy:Strategy,conditions:Vec<Vec<Compare<'a>>>,otherwise:Option<i64>}
impl Decoded<'_>{
    fn replay(&self,items:&[i64])->Option<i64>{
        let accepts=|n:i64|self.conditions.iter().any(|group|group.iter().all(|c|c.replay(n)));
        let mut result=self.otherwise;
        if self.strategy==Strategy::ReverseReturn {
            for n in items.iter().rev().copied(){if accepts(n){return Some(n);}}
        }else{
            for n in items.iter().copied(){
                if accepts(n){
                    if self.strategy==Strategy::ForwardReturn{return Some(n);}
                    result=Some(n);
                }
            }
        }
        result
    }
}
fn spelling(name:&str)->bool{
    let mut bytes=name.bytes();
    bytes.next().is_some_and(|b|b.is_ascii_alphabetic()||b==b'_')&&
        bytes.all(|b|b.is_ascii_alphanumeric()||b==b'_')&&binding(name)
}
fn decode(source:&str)->Option<Decoded<'_>>{
    let lines:Vec<_>=source.lines().collect();
    let (head,init,loop_line,test_line,action,tail)=match lines.as_slice(){
        [h,l,t,a,r]=>(*h,None,*l,*t,*a,*r),
        [h,i,l,t,a,r]=>(*h,Some(*i),*l,*t,*a,*r),
        _=>return None,
    };
    let (name,argument)=head.strip_prefix("def ")?.strip_suffix("):")?.split_once('(')?;
    let (item,iterable)=loop_line.strip_prefix("    for ")?.strip_suffix(':')?.split_once(" in ")?;
    if item==argument||!spelling(name)||!spelling(argument)||!spelling(item){return None;}
    let condition=test_line.strip_prefix("        if ")?.strip_suffix(':')?;
    let multiple=condition.contains(" or ");
    let conditions=condition.split(" or ").map(|group|{
        let terms=if multiple {
            if group.contains(" and "){group.strip_prefix('(')?.strip_suffix(')')?}
            else{group}
        }else{group};
        terms.split(" and ").map(|p|comparison(item,p)).collect::<Option<Vec<_>>>()
    }).collect::<Option<Vec<_>>>()?;
    let tail=tail.strip_prefix("    return ")?;
    let (strategy,otherwise)=if let Some(init)=init {
        let (carry,value)=init.strip_prefix("    ")?.split_once(" = ")?;
        let (target,rhs)=action.strip_prefix("            ")?.split_once(" = ")?;
        if iterable!=argument||carry==argument||carry==item||!spelling(carry)||target!=carry||rhs!=item||tail!=carry{return None;}
        (Strategy::ForwardRetain,fallback(value)?)
    }else{
        if action.strip_prefix("            return ")?!=item{return None;}
        let s=if iterable==argument {Strategy::ForwardReturn}
            else if iterable.strip_suffix("[::-1]")==Some(argument){Strategy::ReverseReturn}else{return None;};
        (s,fallback(tail)?)
    };
    Some(Decoded{name,argument,strategy,conditions,otherwise})
}

fn oracle(spec:&Contract<'_>,items:&[i64])->Option<i64>{
    let mut matching=items.iter().enumerate().filter(|(_,n)|
        spec.groups.iter().any(|group|group.iter().all(|a|a.specification(**n))));
    let chosen=match spec.selector {Selector::First=>matching.next(),Selector::Last=>matching.next_back()};
    chosen.map(|(i,_)|items[i]).or(spec.otherwise)
}
// Check the decoded comparison tree independently of render(). In particular,
// do not let an omitted or duplicated predicate pass if a directed vector
// census happens never to produce a satisfying value for the conjunction.
fn exact_conditions(atoms:&[Atom],conditions:&[Compare<'_>])->bool{
    let mut clauses=conditions.iter();
    let mut take=|op:&str,rhs:i64,modulus:Option<i64>|
        clauses.next().is_some_and(|c|c.op==op&&c.rhs==rhs&&c.modulus==modulus);
    for a in atoms {
        let ok=match *a {
            Atom::Eq(x)=>take("==",x,None), Atom::Ne(x)=>take("!=",x,None),
            Atom::Lt(x)=>take("<",x,None), Atom::Le(x)=>take("<=",x,None),
            Atom::Gt(x)=>take(">",x,None), Atom::Ge(x)=>take(">=",x,None),
            Atom::Between(lo,hi)=>take(">=",lo,None)&&take("<=",hi,None),
            Atom::Mod{divisor,remainder}=>take("==",remainder,Some(divisor)),
        };
        if !ok{return false;}
    }
    clauses.next().is_none()
}
fn probe_domain(spec:&Contract<'_>)->BTreeSet<i64>{
    let mut domain=BTreeSet::from([i64::MIN,-3,-2,-1,0,1,2,3,i64::MAX]);
    for a in spec.groups.iter().flatten(){a.boundaries(&mut domain);}
    let boundaries:Vec<_>=domain.iter().copied().collect();
    let mut congruences=BTreeSet::new();
    for a in spec.groups.iter().flatten(){
        if let Atom::Mod{divisor,remainder}=*a{
            if !congruences.insert((divisor,remainder)){continue;}
            for &near in &boundaries{
                let shift=(remainder-near.rem_euclid(divisor)).rem_euclid(divisor);
                for step in [shift,shift-divisor]{
                    if let Some(n)=near.checked_add(step){domain.insert(n);}
                }
            }
        }
    }
    domain
}
fn probe_work(spec:&Contract<'_>,domain:&BTreeSet<i64>)->u64{
    let n=domain.len() as u64;
    let candidates=if spec.selector==Selector::First{1}else{2};
    // Every directed single/pair/zero-anchored triple is visited once.
    // Charge a conservative per-probe cost for both independent machines,
    // worst-case clause traversal, and preparation of each strategy's source.
    let arity=spec.groups.iter().fold(0u64,|sum,group|sum.saturating_add(group.len() as u64));
    let per_probe=16u64.saturating_add(12u64.saturating_mul(arity));
    let initialization=64u64.saturating_add(64u64.saturating_mul(arity))
        .saturating_add(12u64.saturating_mul((spec.name.len() as u64).saturating_add(spec.argument.len() as u64)));
    n.saturating_mul(n).saturating_add(3u64.saturating_mul(n))
        .saturating_add(1).saturating_mul(per_probe).saturating_add(initialization)
        .saturating_mul(candidates)
}
pub(super) fn cost(text:&str)->Option<u64>{
    let spec=contract(text)?;
    Some(probe_work(&spec,&probe_domain(&spec)))
}
fn verify(spec:&Contract<'_>,source:&str,chosen:Strategy,domain:&BTreeSet<i64>)->Option<usize>{
    let p=decode(source)?;
    if p.name!=spec.name||p.argument!=spec.argument||p.strategy!=chosen||!p.strategy.supports(spec.selector)||p.otherwise!=spec.otherwise
        ||spec.groups.len()!=p.conditions.len(){return None;}
    if !spec.groups.iter().zip(&p.conditions).all(|(atoms,decoded)|exact_conditions(atoms,decoded)){return None;}
    let mut checked=0;
    let mut check=|values:&[i64]|{
        checked+=1;
        p.replay(values)==oracle(spec,values)
    };
    if !check(&[]){return None;}
    for &a in domain{
        if !check(&[a])||!check(&[a,0,a])||(a!=0&&!check(&[0,a,0])){return None;}
        // Ordered pairs check order sensitivity with every directed value.
        for &b in domain {if !check(&[a,b]){return None;}}
    }
    Some(checked)
}

pub(super) fn synthesize(text:&str)->Option<Value>{
    let spec=contract(text)?;
    let domain=probe_domain(&spec);
    let candidates=[Strategy::ForwardReturn,Strategy::ForwardRetain,Strategy::ReverseReturn];
    let mut admitted=Vec::new();
    for strategy in candidates.into_iter().filter(|s|s.supports(spec.selector)){
        let source=render(&spec,strategy);
        if let Some(checked)=verify(&spec,&source,strategy,&domain){admitted.push((strategy,source,checked));}
    }
    let checked_candidates=admitted.len();
    let (strategy,source,checked)=admitted.into_iter().min_by_key(|(s,_,_)|s.copies_input())?;
    let selector=match spec.selector{Selector::First=>"first",Selector::Last=>"last"};
    let description=match strategy{
        Strategy::ForwardReturn=>"It returns immediately on the first match.",
        Strategy::ForwardRetain=>"It keeps the most recent match without copying the list.",
        Strategy::ReverseReturn=>"It searches in reverse and returns the first match it encounters.",
    };
    let start=text.len()-text.trim_start().len();
    let mut contract=json!({"function":spec.name,"parameter":spec.argument,"input":"integer-list","selector":selector,"otherwise":spec.otherwise});
    if spec.groups.len()==1{
        contract["allPredicates"]=json!(spec.groups[0].iter().map(|a|a.describe()).collect::<Vec<_>>());
    }else if spec.groups.iter().all(|group|group.len()==1){
        contract["anyPredicates"]=json!(spec.groups.iter().map(|group|group[0].describe()).collect::<Vec<_>>());
    }else{
        contract["predicateGroups"]=json!(spec.groups.iter().map(|group|
            group.iter().map(|a|a.describe()).collect::<Vec<_>>()).collect::<Vec<_>>());
    }
    Some(json!({
        "operation":"python.selection.synthesize",
        "scope":"original Python source for one pure first/last integer-list selection contract",
        "sourceSpan":[start,start+text.trim().len()],
        "answer":format!("{}

```python
{}
```",description,source),
        "codeExecuted":false,"sourceModified":false,"generalCodingQualified":false,
        "evidence":{
            "contract":contract,
            "synthesizedSource":source,"loopStrategy":strategy.name(),"independentlyComparedInputs":checked,
            "verifiedCandidates":checked_candidates,"nativeWorkUnits":probe_work(&spec,&domain),
            "verification":"decode emitted source and compare native bounded replay to a separate selection oracle on directed integer boundary inputs",
            "conditionRoundTripVerified":true,"wholeDomainProof":false,"pythonRuntimeUsed":false
        }
    }))
}
