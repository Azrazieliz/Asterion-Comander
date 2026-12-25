//! Finite quotient of an otherwise unbounded relational input domain.
//! Coordinate axes in the same source-comparison component share *all* literal
//! boundaries. Between two different classes the relation is fixed. Within the
//! same class, integer order types are ordered set partitions (including ties)
//! and unlisted strings have arbitrary equality partitions. A canonical actual
//! witness represents every realizable class; no bounded-value sampling.
use super::{integer,number,resident_bytes,Evidence};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};

pub(super) fn components(n:usize,evidence:&[Evidence])->Vec<usize>{
    let mut ids:Vec<_>=(0..n).collect();
    for e in evidence { for &(a,b) in &e.relations {
        let lower=ids[a].min(ids[b]);let higher=ids[a].max(ids[b]);for id in &mut ids{if *id==higher{*id=lower;}}
    }}ids
}
struct Group { ord:bool, indices:Vec<usize>, values:Vec<Value> }
fn groups(row:&Value,component:&[usize],types:&[String])->Result<Vec<Group>,String>{
    let classes=row["cellClasses"].as_array().ok_or("E_SCOPE: missing relational base classes")?;
    let mut groups=BTreeMap::<(usize,String),Vec<usize>>::new();
    for (i,c) in classes.iter().enumerate(){if matches!(c["kind"].as_str(),Some("integer-closed-interval"|"all-other-strings")){
        groups.entry((component[i],c.to_string())).or_default().push(i);
    }}
    let mut out=vec![];for (_,indices) in groups {if indices.len()<2{continue;}
        let i=indices[0];let c=&classes[i];let ord=types[i]!="&str";
        let values=if ord {
            let lo=number(&c["minimum"]).ok_or("E_TYPE: relational interval lower bound")?;let hi=number(&c["maximum"]).ok_or("E_TYPE: relational interval upper bound")?;
            (0..indices.len()).map(|r|lo+r as i128).take_while(|v|*v<=hi).map(integer).collect::<Result<Vec<_>,_>>()?
        }else{
            let banned=c["excludedExactValues"].as_array().ok_or("E_TYPE: relational string class exclusions")?.iter().map(|s|s.as_str().ok_or("E_TYPE: relational string literal")).collect::<Result<BTreeSet<_>,_>>()?;
            let mut values=Vec::with_capacity(indices.len());let mut seed=0usize;
            while values.len()<indices.len(){let s=format!("__asterion_relational_witness_{seed}");seed+=1;if !banned.contains(s.as_str()){values.push(json!(s));}}values
        };
        out.push(Group{ord,indices,values});
    }Ok(out)
}
struct Accum<'a>{out:Vec<Value>,bytes:u64,cap:u64,maximum:usize,cancel:&'a AtomicBool}
impl Accum<'_>{
    fn admit(&self)->Result<(),String>{if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: exact relational source partition refinement".into());}if self.out.len()>=self.maximum{return Err("E_RESOURCE: exhaustive relational order/equality cells exceed grant; no sampled fallback".into());}Ok(())}
    fn emit(&mut self,row:&Value)->Result<(),String>{
        self.admit()?;self.bytes=self.bytes.saturating_add(resident_bytes(row)?);if self.bytes.saturating_mul(2)>self.cap{return Err("E_RESOURCE: native complete relational source cell evidence workspace".into());}
        self.out.push(row.clone());Ok(())
    }
    fn next_group(&mut self,row:&mut Value,gs:&[Group],idx:usize)->Result<(),String>{
        self.admit()?;if idx==gs.len(){return self.emit(row);}self.ranks(row,gs,idx,&[0],1)
    }
    fn ranks(&mut self,row:&mut Value,gs:&[Group],idx:usize,ranks:&[usize],used:usize)->Result<(),String>{
        self.admit()?;let g=&gs[idx];if ranks.len()==g.indices.len(){
            let dest=row["representatives"].as_array_mut().ok_or("E_SCOPE: original relational cell values")?;
            for (&i,&rank) in g.indices.iter().zip(ranks){dest[i]=g.values[rank].clone();}
            let relation=json!({"kind":if g.ord{"integer-order-type"}else{"string-equality-type"},"sourceFormalIndices":g.indices,"orderedRanksOrFirstOccurrenceClassIds":ranks});
            row["relationalClasses"].as_array_mut().unwrap().push(relation);self.next_group(row,gs,idx+1)?;row["relationalClasses"].as_array_mut().unwrap().pop();return Ok(());
        }
        // Every rank vector has exactly one predecessor after deleting its
        // final coordinate and compacting its labels. Restrict classes to the
        // actual interval cardinality; adjacent integer boundaries leave no
        // ghost orders and finite degenerate intervals permit ties only.
        for r in 0..used{let mut p=ranks.to_vec();p.push(r);self.ranks(row,gs,idx,&p,used)?;}
        if used<g.values.len(){if g.ord{for r in 0..=used{
            let mut p:Vec<_>=ranks.iter().map(|&x|if x>=r{x+1}else{x}).collect();p.push(r);self.ranks(row,gs,idx,&p,used+1)?;
        }}else{let mut p=ranks.to_vec();p.push(used);self.ranks(row,gs,idx,&p,used+1)?;}}Ok(())
    }
}
pub(super) fn refine(base:Vec<Value>,components:&[usize],types:&[String],maximum:usize,cap:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
    let mut acc=Accum{out:vec![],bytes:0,cap,maximum,cancel};for mut row in base{let gs=groups(&row,components,types)?;row["relationalClasses"]=json!([]);acc.next_group(&mut row,&gs,0)?;}Ok(acc.out)
}
