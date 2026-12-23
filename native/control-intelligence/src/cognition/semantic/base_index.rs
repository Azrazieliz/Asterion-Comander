//! Indexed selection of original source facts for contextual hypothesis
//! joins. The index never supplies a meaning or skips the full unifier.
use super::{Fact,Bindings,substitute};
use serde_json::Value;
use std::{collections::BTreeMap,sync::atomic::{AtomicBool,Ordering}};

pub(crate) struct BaseFactIndex{
    shape:BTreeMap<(usize,bool),Vec<usize>>,
    relation:BTreeMap<(String,usize,bool),Vec<usize>>,
    scalar:BTreeMap<(usize,bool,usize,String),Vec<usize>>,
    reservation:u64,
}
fn scalar_key(value:&Value)->Option<String>{
    (value.is_string()||value.is_boolean()).then(||value.to_string())
}
impl BaseFactIndex{
    pub(crate) fn build(facts:&[Fact],available:u64,cancel:&AtomicBool)->Result<Option<Self>,String>{
        let mut reservation=0u64;
        for fact in facts{
            if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: contextual base fact index".into());}
            reservation=reservation.saturating_add(384+fact.atom.predicate.len() as u64);
            for arg in &fact.atom.arguments{
                if let Some(key)=scalar_key(arg){reservation=reservation.saturating_add(256+key.len() as u64);}
            }
        }
        // A small physical grant may favor the existing incremental scan.
        // Leave actual working room for the unifier and new hypotheses.
        if reservation>available/2{return Ok(None);}
        let mut index=Self{shape:BTreeMap::new(),relation:BTreeMap::new(),scalar:BTreeMap::new(),reservation};
        for (i,fact) in facts.iter().enumerate(){
            if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: contextual base fact index".into());}
            let atom=&fact.atom;let arity=atom.arguments.len();
            index.shape.entry((arity,atom.negative)).or_default().push(i);
            index.relation.entry((atom.predicate.clone(),arity,atom.negative)).or_default().push(i);
            for (position,arg) in atom.arguments.iter().enumerate(){
                if let Some(key)=scalar_key(arg){index.scalar.entry((arity,atom.negative,position,key)).or_default().push(i);}
            }
        }
        Ok(Some(index))
    }
    pub(crate) fn reservation(&self)->u64{self.reservation}
    pub(crate) fn next(&self,pattern:&Value,bindings:&Bindings,at:usize)->Result<Option<usize>,String>{
        let args=pattern["arguments"].as_array().ok_or("E_STATE: contextual indexed atom arguments")?;
        let polarity=pattern["negative"].as_bool().ok_or("E_STATE: contextual indexed atom polarity")?;
        let predicate=substitute(&pattern["predicate"],bindings)?;
        let mut slots=if let Some(pred)=predicate.as_str(){
            self.relation.get(&(pred.to_owned(),args.len(),polarity)).map(Vec::as_slice).unwrap_or(&[])
        }else{self.shape.get(&(args.len(),polarity)).map(Vec::as_slice).unwrap_or(&[])};
        for (position,arg) in args.iter().enumerate(){
            if let Some(key)=scalar_key(&substitute(arg,bindings)?){
                let bucket=self.scalar.get(&(args.len(),polarity,position,key)).map(Vec::as_slice).unwrap_or(&[]);
                if bucket.len()<slots.len(){slots=bucket;}
            }
        }
        // Original monotonically increasing fact coordinates preserve the
        // existing sealed cursor format and match order across renewals.
        Ok(slots.get(slots.partition_point(|&slot|slot<at)).copied())
    }
}
