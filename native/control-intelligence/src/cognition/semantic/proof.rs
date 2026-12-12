//! Independent proof replay has its own renewable cursor. Completing inference
//! does not authorize an answer until its exact support certificates replay.
use super::reason::{replay_belief,validate_fact,validate_rule,Belief,Fact,Rule};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::{collections::BTreeSet,sync::atomic::{AtomicBool,Ordering}};
fn decode<T:serde::de::DeserializeOwned>(v:&Value,name:&str)->Result<T,String>{serde_json::from_value(v.clone()).map_err(|e|format!("E_TYPE: {name}: {e}"))}
fn digest(v:&Value)->Result<String,String>{asterion_store::operative::digest("control.semantic.proof-inputs",v).map_err(|e|e.to_string())}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct State{schema:String,revision:String,facts:Vec<Fact>,rules:Vec<Rule>,beliefs:Vec<Option<Belief>>,verified:Vec<Option<Belief>>,derived:u64,work:u64}
impl State{
    fn identity(&self)->Value{json!({"facts":self.facts,"rules":self.rules,"beliefs":self.beliefs})}
    fn validate(&self)->Result<(),String>{
        if self.schema!="asterion.control.semantic-proof/1"||self.revision!=digest(&self.identity())?||self.verified.len()>self.beliefs.len()||self.work!=self.verified.len()as u64{return Err("E_CONTINUATION: independent proof cursor or input identity".into());}
        let mut ids=BTreeSet::new();for f in &self.facts{validate_fact(f)?;if !ids.insert(&f.id){return Err("E_ID: verifier duplicate source fact".into());}}
        let mut ids=BTreeSet::new();for r in &self.rules{validate_rule(r)?;if !ids.insert(&r.id){return Err("E_ID: verifier duplicate rule".into());}}
        Ok(())
    }
}
pub(super) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut state=if let Some(cp)=q.get("checkpoint"){
        let s:State=decode(cp,"independent proof checkpoint")?;s.validate()?;
        let identity=s.identity();for key in ["facts","rules","beliefs"]{if q.get(key).is_some_and(|v|v!=&identity[key]){return Err(format!("E_REVISION: independently trusted proof {key} changed"));}}s
    }else{
        let facts:Vec<Fact>=decode(&q["facts"],"independent source facts")?;let rules:Vec<Rule>=decode(&q["rules"],"independent rules")?;let beliefs:Vec<Option<Belief>>=decode(&q["beliefs"],"candidate certificates")?;
        let revision=digest(&json!({"facts":facts,"rules":rules,"beliefs":beliefs}))?;
        let s=State{schema:"asterion.control.semantic-proof/1".into(),revision,facts,rules,beliefs,verified:vec![],derived:0,work:0};s.validate()?;s
    };
    let grant=q.get("workGrant").map_or(Ok(10000),|v|v.as_u64().ok_or("E_TYPE: proof workGrant"))?;
    let memory=q.get("memoryBytes").map_or(Ok(64u64<<20),|v|v.as_u64().filter(|&n|n>0).ok_or("E_TYPE: proof memoryBytes"))?;
    let start=state.work;let mut admitted=serde_json::to_vec(&state).map_err(|e|e.to_string())?.len()as u64*8;let mut blocker=Value::Null;
    while state.verified.len()<state.beliefs.len()&&state.work-start<grant{
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"cancelled"});break;}
        if admitted>memory{blocker=json!({"kind":"memory","minimumMemoryBytes":admitted});break;}
        let index=state.verified.len();let next=if let Some(b)=&state.beliefs[index]{
            match replay_belief(&state.facts,&state.rules,&state.verified,index,b){
                Ok(v)=>{state.derived+=u64::from(v.rule.is_some());Some(v)},
                Err(error)=>{blocker=json!({"kind":"invalid-proof","index":index,"detail":error});break;}
            }
        }else{None};
        admitted=admitted.saturating_add(serde_json::to_vec(&next).map_err(|e|e.to_string())?.len()as u64*16+128);state.verified.push(next);state.work+=1;
    }
    let complete=state.verified.len()==state.beliefs.len();
    Ok(json!({"state":if complete{"verified"}else if blocker["kind"]=="invalid-proof"{"blocked"}else{"suspended"},"complete":complete,"verified":complete,"objectiveComplete":false,
        "beliefs":state.verified.iter().flatten().count(),"derived":state.derived,"checkpoint":state,"blocker":blocker,
        "progress":{"workThisGrant":state.work-start,"workTotal":state.work,"previousProofsReplayed":0},
        "scope":"exact structural derivations from independently supplied trusted observations and rules","sourceTruthIndependentlyEstablished":false}))
}
