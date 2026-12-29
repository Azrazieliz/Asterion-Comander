//! Acquire exact multiplicative unit definitions from actual original material.
//! Each connected component is solved as a rational constraint graph. Neither
//! an unfamiliar symbol nor numerical equality alone establishes physical truth.
use super::{atomic_unit,Dim,Interaction,Unit};
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One,Signed,Zero};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};
use asterion_store::persistence::hash;

type Rational=BigRational;
fn decimal(raw:&str,memory:u64)->Option<Rational>{
    if raw.len() as u64>memory/256||!super::numeric_literal(raw){return None;}
    let digits=raw.split_once('.').map_or(0,|(_,v)|v.len());
    let numerator=raw.replace('.',"").parse::<BigInt>().ok()?;
    Some(Rational::new(numerator,BigInt::from(10).pow(u32::try_from(digits).ok()?)))
}
fn scale(raw:&str,memory:u64)->Option<Rational>{
    let raw=raw.trim().trim_start_matches('(').trim_end_matches(')').trim();
    if let Some((a,b))=raw.split_once('/'){
        let a=decimal(a.trim(),memory)?;let b=decimal(b.trim(),memory)?;
        if b.is_zero(){return None;}Some(a/b)
    }else{decimal(raw,memory)}
}
fn print(r:&Rational)->String{
    if r.denom().is_one(){r.numer().to_string()}else{format!("({} / {})",r.numer(),r.denom())}
}
fn bits(r:&Rational)->u64{r.numer().bits().saturating_add(r.denom().bits())}
pub(super) fn exact_scale_power(raw:&str,power:i32,memory:u64)->Option<String>{
    let r=scale(raw,memory)?;
    if bits(&r).saturating_mul(u64::from(power.unsigned_abs())).saturating_mul(32)>memory{return None;}
    if power<0&&r.is_zero(){return None;}
    Some(print(&r.pow(power)))
}
fn named(raw:&str)->bool{
    !raw.is_empty()&&raw.chars().any(|c|c.is_alphabetic())&&raw.chars().all(|c|c.is_alphanumeric()||matches!(c,'_'|'°'|'µ'))
}
fn pair(raw:&str,memory:u64)->Option<(Rational,String)>{
    let mut t=raw.split_whitespace();
    let n=decimal(t.next()?,memory)?;
    let u=t.next()?;
    if !n.is_positive()||!named(u)||t.next().is_some(){return None;}
    Some((n,u.into()))
}
fn equation(raw:&str,memory:u64)->Option<(String,String,Rational)>{
    let(a,b)=raw.trim().strip_suffix('.').unwrap_or(raw.trim()).split_once('=')?;
    let(a,u)=pair(a,memory)?;let(b,v)=pair(b,memory)?;
    Some((u,v,a/b))
}
#[derive(Clone)]
struct Edge{other:String,ratio:Rational,witness:String}
struct RegistryBuilder{
    graph:BTreeMap<String,Vec<Edge>>, witnesses:BTreeMap<String,Value>,
    memory:u64,used:u64,
}
impl RegistryBuilder{
    fn add(&mut self,root:&str,sha:&str,scope:&str,origin:&str,start:usize,text:&str)->Option<bool>{
        let Some((a,b,ratio))=equation(text,self.memory)else{return Some(false);};
        let cost=(text.len() as u64).saturating_mul(32).saturating_add(bits(&ratio).saturating_mul(16)).saturating_add(1024);
        self.used=self.used.checked_add(cost)?;
        if self.used>self.memory/4{return None;}
        let body=json!({"sourceRoot":root,"sourceSha256":sha,"sourceScopeDigest":scope,
            "originalDefinitionSpan":[start,start+text.len()],"originalDefinitionText":text,
            "definitionTextSha256":hash(text.as_bytes()),"origin":origin});
        let id=hash(serde_json::to_string(&body).ok()?.as_bytes());
        self.witnesses.insert(id.clone(),json!({"body":body,"digest":id}));
        self.graph.entry(a.clone()).or_default().push(Edge{other:b.clone(),ratio:ratio.clone(),witness:id.clone()});
        self.graph.entry(b).or_default().push(Edge{other:a,ratio:ratio.recip(),witness:id});
        Some(true)
    }
}
pub(super) struct UnitRegistry{
    pub(super) memory:u64,learned:BTreeMap<String,Unit>,
    axis_basis:BTreeMap<String,(String,String)>,proof_witnesses:BTreeMap<String,Value>,
}
impl UnitRegistry{
    pub(super) fn acquire(s:&Interaction,cancel:&AtomicBool)->Option<(Self,String)>{
        let memory=if s.meaning_memory_grant==0{64<<20}else{s.meaning_memory_grant};
        let mut b=RegistryBuilder{graph:BTreeMap::new(),witnesses:BTreeMap::new(),memory,used:0};
        // Only exact original equation clauses are admitted. A request can
        // supply definitions followed by its actual computation; ordinary
        // narrative and arithmetic are not consumed as unit declarations.
        let original=s.text.as_str();let sha=hash(original.as_bytes());
        let mut start=0;
        for piece in original.split_inclusive([';','\n']){
            if cancel.load(Ordering::Acquire){return None;}
            let raw=piece.trim_end_matches([';','\n']);
            if !b.add(&s.source,&sha,&sha,"owner-current-exact",start,raw)?{break;}
            start+=piece.len();
        }
        let query=original.get(start..)?.trim().to_owned();
        if query.is_empty(){return None;}
        // No need to traverse original documents for calculations with no
        // source context. Reviewed identities authenticate original bodies.
        for(root,sha,scope,text)in s.evidence.explanatory_document_refs().ok()?{
            let mut offset=0;
            for piece in text.split_inclusive([';','\n']){
                if cancel.load(Ordering::Acquire){return None;}
                let raw=piece.trim_end_matches([';','\n']);
                b.add(root,sha,&scope,"reviewed-original-document",offset,raw)?;
                offset+=piece.len();
            }
        }
        let mut registry=Self{memory,learned:BTreeMap::new(),axis_basis:BTreeMap::new(),proof_witnesses:b.witnesses};
        let mut visited=BTreeSet::new();
        for start in b.graph.keys(){
            if cancel.load(Ordering::Acquire){return None;}
            if visited.contains(start){continue;}
            let mut values=BTreeMap::from([(start.clone(),Rational::one())]);
            let mut queue=VecDeque::from([start.clone()]);
            let mut witnesses=BTreeSet::new();let mut consistent=true;
            while let Some(node)=queue.pop_front(){
                if cancel.load(Ordering::Acquire){return None;}
                visited.insert(node.clone());
                let v=values.get(&node)?.clone();
                for edge in b.graph.get(&node)?{
                    witnesses.insert(edge.witness.clone());
                    if bits(&v).saturating_add(bits(&edge.ratio)).saturating_mul(32)>memory/4{return None;}
                    let next=&v*&edge.ratio;
                    if let Some(old)=values.get(&edge.other){consistent&=*old==next;}
                    else{
                        b.used=b.used.checked_add(bits(&next).saturating_mul(16).saturating_add(128))?;
                        if b.used>memory/2{return None;}
                        values.insert(edge.other.clone(),next);queue.push_back(edge.other.clone());
                    }
                }
            }
            // Existing SI meanings are authoritative within this computation;
            // two incompatible known anchors invalidate the source component.
            let mut anchor:Option<(Dim,Rational)>=None;
            for(name,value)in &values{
                if let Some(u)=atomic_unit(name){
                    let k=scale(&u.scale,memory)?/value;
                    if let Some((dim,old))=&anchor{consistent&=*dim==u.dim&&*old==k;}
                    else{anchor=Some((u.dim,k));}
                }
            }
            if !consistent{continue;}
            let (dim,k)=if let Some(anchor)=anchor{anchor}else{
                let id=hash(serde_json::to_string(&json!({"base":start,"originalDefinitions":witnesses})).ok()?.as_bytes());
                let proof=witnesses.iter().next()?.clone();
                registry.axis_basis.insert(id.clone(),(start.clone(),proof));
                (Dim::source_axis(id),Rational::one())
            };
            b.used=b.used.checked_add((values.len() as u64).saturating_mul(witnesses.len() as u64).saturating_mul(128))?;
            if b.used>memory/2{return None;}
            for(name,value)in values{
                if atomic_unit(&name).is_some(){continue;}
                let factor=value*&k;
                if bits(&factor).saturating_mul(32)>memory/4{return None;}
                registry.learned.insert(name.clone(),Unit{label:name,dim:dim.clone(),scale:print(&factor),proofs:witnesses.clone()});
            }
        }
        Some((registry,query))
    }
    pub(super) fn unit(&self,name:&str)->Option<Unit>{atomic_unit(name).or_else(||self.learned.get(name).cloned())}
    pub(super) fn axis_basis(&self,axis:&str)->Option<(String,String)>{self.axis_basis.get(axis).cloned()}
    pub(super) fn witnesses(&self,proofs:&BTreeSet<String>)->Vec<Value>{
        proofs.iter().filter_map(|id|self.proof_witnesses.get(id).cloned()).collect()
    }
    pub(super) fn prior_proofs(&self,row:&Value)->Option<BTreeSet<String>>{
        // A prior value must not inherit a newly asserted conversion merely
        // because a label coincides. All previously used witnesses must still
        // be present in the exact current graph.
        let Some(rows)=row["actualSourceUnitDefinitionWitnesses"].as_array()else{return Some(BTreeSet::new());};
        rows.iter().map(|r|{let id=r["digest"].as_str()?; (self.proof_witnesses.get(id)==Some(r)).then(||id.to_owned())}).collect()
    }
}
