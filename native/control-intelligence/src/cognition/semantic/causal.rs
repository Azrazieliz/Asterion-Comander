//! Counterfactual worlds from explicitly supplied structural mechanisms and original
//! background cases. Conditioning selects factual cases; intervention cuts the
//! corresponding mechanism and reuses the same background in the alternative world.
//! No causal relationship is inferred merely from correlation or from these schemas.
use crate::cognition::{continuation,engineering};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn decode<T:serde::de::DeserializeOwned>(v:&Value,name:&str)->Result<T,String>{serde_json::from_value(v.clone()).map_err(|e|format!("E_TYPE: {name}: {e}"))}
fn digest(domain:&str,v:&Value)->Result<String,String>{asterion_store::operative::digest(domain,v).map_err(|e|e.to_string())}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Background {id:String,source:String,weight:f64,values:BTreeMap<String,Value>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Mechanism {variable:String,parents:Vec<String>,program:Value,sources:Vec<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Model {id:String,background:Vec<Background>,mechanisms:Vec<Mechanism>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Outcome {values:BTreeMap<String,Value>,weight:f64,cases:Vec<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct State {
    schema:String,model:Model,model_revision:String,order:Vec<usize>,query:Vec<String>,evidence:BTreeMap<String,Value>,intervention:BTreeMap<String,Value>,
    row:usize,node:usize,phase:String,world:BTreeMap<String,Value>,evaluation:Option<Value>,outcomes:BTreeMap<String,Outcome>,
    selected_weight:f64,total_weight:f64,work:u64,
    #[serde(default)] factual_order:Option<Vec<usize>>,
    #[serde(default)] counterfactual_order:Option<Vec<usize>>,
    #[serde(default)] factual_values:BTreeMap<String,Value>,
    #[serde(default)] factual_inputs:BTreeMap<String,BTreeMap<String,Value>>,
    #[serde(default)] reused_mechanisms:u64,
    #[serde(default)] evaluated_mechanisms:u64,
}
fn validate(model:&Model)->Result<(Vec<usize>,BTreeSet<String>),String>{
    if model.id.is_empty()||model.background.is_empty(){return Err("E_MODEL: named structural model and original background cases required".into());}
    let mut ids=BTreeSet::new();let external=model.background[0].values.keys().cloned().collect::<BTreeSet<_>>();
    if external.is_empty(){return Err("E_MODEL: explicit background variables required".into());}
    for row in &model.background{
        if row.id.is_empty()||row.source.is_empty()||!ids.insert(&row.id)||!row.weight.is_finite()||row.weight<=0.||row.values.keys().cloned().collect::<BTreeSet<_>>()!=external{
            return Err("E_EVIDENCE: consistent original background variables, unique IDs, sources and positive finite weights required".into());
        }
    }
    let mut all=external.clone();for m in &model.mechanisms{
        if m.variable.is_empty()||!all.insert(m.variable.clone())||m.sources.is_empty()||m.sources.iter().any(String::is_empty){return Err("E_MODEL: unique endogenous variable and explicit mechanism evidence".into());}
        if m.program["schema"]!="asterion.program/1"||m.program["numericPolicy"]!="strict-reference-v1"{return Err("E_MODEL: actual WP09 structural program required".into());}
        let semantics=engineering::analyze_program(&m.program,None)?;
        if semantics["pure"]!=true||semantics["freeVariables"].as_array().is_none_or(|v|!v.is_empty()){
            return Err("E_CAUSAL: structural mechanisms must be pure and lexically closed; host effects are not causal observations".into());
        }
    }
    for m in &model.mechanisms{if m.parents.iter().any(|p|!all.contains(p)||p==&m.variable){return Err("E_CAUSAL: unknown or self-dependent parent".into());}}
    let mut ready=external;let mut order=Vec::new();let mut remaining=(0..model.mechanisms.len()).collect::<BTreeSet<_>>();
    while !remaining.is_empty(){let next=remaining.iter().copied().find(|&i|model.mechanisms[i].parents.iter().all(|p|ready.contains(p))).ok_or("E_CAUSAL: structural dependency cycle requires a separately specified equilibrium mechanism")?;
        remaining.remove(&next);ready.insert(model.mechanisms[next].variable.clone());order.push(next);
    }Ok((order,all))
}
/// Reverse dependency closure is exact for an explicitly acyclic structural
/// model. A cut variable obtains its intervened value rather than evaluating
/// the mechanism or its former parents. The original model stays intact.
fn ancestors(model:&Model,roots:impl IntoIterator<Item=String>,cut:&BTreeSet<String>,order:&[usize])->Vec<usize>{
    let variables=model.mechanisms.iter().enumerate().map(|(i,m)|(m.variable.as_str(),i)).collect::<BTreeMap<_,_>>();
    let mut pending=roots.into_iter().collect::<Vec<_>>();let mut reached=BTreeSet::new();
    while let Some(variable)=pending.pop(){
        if cut.contains(&variable){continue;}
        if let Some(&index)=variables.get(variable.as_str()){if reached.insert(index){pending.extend(model.mechanisms[index].parents.iter().cloned());}}
    }
    order.iter().copied().filter(|i|reached.contains(i)).collect()
}
impl State{
    fn start(q:&Value)->Result<Self,String>{
        let model:Model=decode(&q["model"],"structural causal model")?;let(order,variables)=validate(&model)?;
        let query:Vec<String>=decode(&q["query"],"queried causal variables")?;
        let evidence:BTreeMap<String,Value>=decode(q.get("evidence").unwrap_or(&json!({})),"factual evidence")?;
        let intervention:BTreeMap<String,Value>=decode(q.get("intervention").unwrap_or(&json!({})),"counterfactual intervention")?;
        if query.is_empty()||query.iter().chain(evidence.keys()).chain(intervention.keys()).any(|n|!variables.contains(n)){return Err("E_CAUSAL: query, observation or intervention names an unknown variable".into());}
        let total_weight=model.background.iter().map(|r|r.weight).sum::<f64>();if !total_weight.is_finite(){return Err("E_NUMERIC: causal mass exceeds represented range".into());}
        let model_revision=digest("control.structural-causal-model",&json!(model))?;
        let factual_order=Some(ancestors(&model,evidence.keys().cloned(),&BTreeSet::new(),&order));
        let counterfactual_order=Some(ancestors(&model,query.iter().cloned(),&intervention.keys().cloned().collect(),&order));
        Ok(Self{schema:"asterion.control.causal-continuation/1".into(),model,model_revision,order,query,evidence,intervention,row:0,node:0,phase:"begin-factual".into(),world:BTreeMap::new(),evaluation:None,outcomes:BTreeMap::new(),selected_weight:0.,total_weight,work:0,
            factual_order,counterfactual_order,factual_values:BTreeMap::new(),factual_inputs:BTreeMap::new(),reused_mechanisms:0,evaluated_mechanisms:0})
    }
    fn active_order(&self)->&[usize]{
        if matches!(self.phase.as_str(),"factual"|"begin-factual"){self.factual_order.as_deref().unwrap_or(&self.order)}
        else{self.counterfactual_order.as_deref().unwrap_or(&self.order)}
    }
    fn next_row(&mut self){self.row+=1;self.node=0;self.phase="begin-factual".into();self.world.clear();self.evaluation=None;self.factual_values.clear();self.factual_inputs.clear();}
    fn step(&mut self,primitive_work:u64,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
        let Some(row)=self.model.background.get(self.row)else{return Ok(None)};
        if self.phase=="begin-factual"{self.world=row.values.clone();self.node=0;self.phase="factual".into();self.work+=1;return Ok(None);}
        if self.phase=="begin-counterfactual"{self.world=row.values.clone();for(k,v)in &self.intervention{self.world.insert(k.clone(),v.clone());}self.node=0;self.phase="counterfactual".into();self.work+=1;return Ok(None);}
        if self.node==self.active_order().len(){
            if self.phase=="factual"{
                if self.evidence.iter().all(|(k,v)|self.world.get(k)==Some(v)){self.selected_weight+=row.weight;self.node=0;self.phase="begin-counterfactual".into();}else{self.next_row();}
            }else{
                let values=self.query.iter().map(|k|Ok((k.clone(),self.world.get(k).ok_or("E_CAUSAL: missing structural result")?.clone()))).collect::<Result<BTreeMap<_,_>,String>>()?;
                let key=digest("control.causal.outcome",&json!(values))?;
                let outcome=self.outcomes.entry(key).or_insert(Outcome{values,weight:0.,cases:vec![]});outcome.weight+=row.weight;outcome.cases.push(row.id.clone());self.next_row();
            }
            self.work+=1;return Ok(None);
        }
        let mechanism=&self.model.mechanisms[self.active_order()[self.node]];
        if self.phase=="counterfactual"&&self.intervention.contains_key(&mechanism.variable){self.node+=1;self.work+=1;return Ok(None);}
        if self.evaluation.is_none(){
            // Only declared causal parents are visible to the mechanism.
            let input=mechanism.parents.iter().map(|p|Ok((p.clone(),self.world.get(p).ok_or("E_CAUSAL: unmaterialized declared parent")?.clone()))).collect::<Result<BTreeMap<_,_>,String>>()?;
            if self.phase=="counterfactual"&&self.factual_inputs.get(&mechanism.variable)==Some(&input){
                if let Some(value)=self.factual_values.get(&mechanism.variable){
                    self.world.insert(mechanism.variable.clone(),value.clone());self.node+=1;self.work+=1;self.reused_mechanisms+=1;return Ok(None);
                }
            }
            if self.phase=="factual"{self.factual_inputs.insert(mechanism.variable.clone(),input.clone());}
            self.evaluation=Some(continuation::start(&mechanism.program,&json!(input))?);
        }
        let result=continuation::resume(self.evaluation.as_ref().unwrap(),&json!({"steps":1,"memoryBytes":memory,"primitiveWork":primitive_work}),cancel)?;
        self.evaluation=Some(result["checkpoint"].clone());
        if result["state"]=="blocked"{return Ok(Some(json!({"kind":"mechanism","variable":mechanism.variable,"detail":result["blocker"]})));}
        if result["state"]=="completed"{
            if self.phase=="factual"{self.factual_values.insert(mechanism.variable.clone(),result["result"].clone());}
            self.world.insert(mechanism.variable.clone(),result["result"].clone());self.evaluation=None;self.node+=1;
            self.evaluated_mechanisms+=1;
        }else if result["receipt"]["stepsThisGrant"]==0{return Ok(Some(result["blocker"].clone()));}
        self.work+=1;Ok(None)
    }
}
pub fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut state=if let Some(v)=q.get("checkpoint"){
        let s:State=decode(v,"causal continuation")?;
        if s.schema!="asterion.control.causal-continuation/1"||s.model_revision!=digest("control.structural-causal-model",&json!(s.model))?||s.row>s.model.background.len()||s.node>s.active_order().len()||s.order.len()!=s.model.mechanisms.len()||s.order.iter().any(|&i|i>=s.model.mechanisms.len())||!matches!(s.phase.as_str(),"begin-factual"|"factual"|"begin-counterfactual"|"counterfactual"){return Err("E_CONTINUATION: causal model or cursor identity".into());}
        let (order,variables)=validate(&s.model)?;
        if s.order!=order||s.query.is_empty()||s.query.iter().chain(s.evidence.keys()).chain(s.intervention.keys()).any(|name|!variables.contains(name)){
            return Err("E_CONTINUATION: causal dependency order or query identity".into());
        }
        if s.factual_order.as_ref().is_some_and(|actual|*actual!=ancestors(&s.model,s.evidence.keys().cloned(),&BTreeSet::new(),&order))
            ||s.counterfactual_order.as_ref().is_some_and(|actual|*actual!=ancestors(&s.model,s.query.iter().cloned(),&s.intervention.keys().cloned().collect(),&order)){
            return Err("E_CONTINUATION: causal dependency slice".into());
        }
        for(name,old)in [("model",json!(s.model)),("query",json!(s.query)),("evidence",json!(s.evidence)),("intervention",json!(s.intervention))]{
            if q.get(name).is_some_and(|current|current!=&old){return Err(format!("E_REVISION: causal {name} changed while resuming; start a separate inquiry"));}
        }s
    }else{State::start(q)?};
    let grant=q.get("workGrant").map_or(Ok(10000),|v|v.as_u64().ok_or("E_TYPE: workGrant"))?;
    let memory=q.get("memoryBytes").map_or(Ok(64u64<<20),|v|v.as_u64().filter(|&n|n>0).ok_or("E_TYPE: memoryBytes"))?;
    let native=q.get("primitiveWork").map_or(Ok(1000000),|v|v.as_u64().filter(|&n|n>0).ok_or("E_TYPE: primitiveWork"))?;
    let start=state.work;let mut admitted=serde_json::to_vec(&state).map_err(|e|e.to_string())?.len()as u64*8;let mut blocker=Value::Null;
    while state.row<state.model.background.len()&&state.work-start<grant{
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"cancelled"});break;}
        if admitted>=memory{blocker=json!({"kind":"memory","minimumMemoryBytes":admitted.saturating_add(1)});break;}
        let before=(state.row,state.node,state.phase.clone());
        match state.step(native,memory-admitted,cancel){Ok(Some(mut reason))=>{
            for field in ["minimumMemoryBytes","requestedMemoryBytes"]{if let Some(value)=reason[field].as_u64(){reason[field]=json!(value.saturating_add(admitted));}}
            blocker=reason;break;
        },Ok(None)=>{},Err(error)=>{blocker=json!({"kind":if error.starts_with("E_RESOURCE")||error.starts_with("E_LIMIT"){"resource"}else{"mechanism"},"detail":error});break;}}
        if before!=(state.row,state.node,state.phase.clone()){
            // Account for accumulated world values and outcome groups at their
            // mutation boundary; no whole-state recount on each VM instruction.
            admitted=serde_json::to_vec(&state).map_err(|e|e.to_string())?.len()as u64*8;
        }
    }
    let complete=state.row==state.model.background.len();let selected=state.selected_weight;
    let distribution=if complete&&selected>0.{state.outcomes.values().map(|o|json!({"values":o.values,"probability":o.weight/selected,"supportingBackgroundCases":o.cases})).collect::<Vec<_>>()}else{vec![]};
    Ok(json!({"state":if complete&&selected>0.{"model-evaluated"}else if complete{"unresolved"}else if blocker["kind"]=="mechanism"{"blocked"}else{"suspended"},"complete":complete,"objectiveComplete":false,
        "distribution":distribution,"factualEvidenceMass":if complete{json!(selected/state.total_weight)}else{Value::Null},
        "progress":{"workThisGrant":state.work-start,"workTotal":state.work,"backgroundCasesCompleted":state.row,"previousWorldsReplayed":0,
            "mechanismsExecuted":state.evaluated_mechanisms,"sameInputMechanismsReused":state.reused_mechanisms},
        "dependencySlice":{"factualMechanisms":state.factual_order.as_deref().unwrap_or(&state.order).iter().map(|&i|state.model.mechanisms[i].variable.clone()).collect::<Vec<_>>(),
            "counterfactualMechanisms":state.counterfactual_order.as_deref().unwrap_or(&state.order).iter().map(|&i|state.model.mechanisms[i].variable.clone()).collect::<Vec<_>>(),
            "basis":"exact declared-parent ancestors; interventions cut only their own mechanisms; model and source provenance retained",
            "legacyFullOrderRetained":state.factual_order.is_none()||state.counterfactual_order.is_none()},
        "checkpoint":state,"blocker":blocker,
        "scope":"counterfactual distribution conditional on supplied structural mechanisms and weighted background cases","causalIdentificationEstablished":false,
        "interventionIsObservation":false,"numericPolicy":"finite binary64 weights; exact structured world values; WP09 mechanism semantics"}))
}
#[cfg(test)]mod tests{
    use super::*;
    fn program(body:Value)->Value{json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":body})}
    fn model()->Value{json!({"id":"confounded-assignment","background":[{"id":"low","source":"original/low","weight":1.0,"values":{"background":false}},{"id":"high","source":"original/high","weight":1.0,"values":{"background":true}}],"mechanisms":[{"variable":"treatment","parents":["background"],"program":program(json!({"op":"input","path":"/background"})),"sources":["mechanism/assignment"]},{"variable":"outcome","parents":["background"],"program":program(json!({"op":"input","path":"/background"})),"sources":["mechanism/outcome"]}]})}
    #[test]fn intervention_and_observation_are_computationally_distinct(){
        let c=AtomicBool::new(false);let observed=execute(&json!({"model":model(),"query":["outcome"],"evidence":{"treatment":true}}),&c).unwrap();
        assert_eq!(observed["distribution"].as_array().unwrap().len(),1);assert_eq!(observed["distribution"][0]["values"]["outcome"],true);
        let intervened=execute(&json!({"model":model(),"query":["outcome"],"intervention":{"treatment":true}}),&c).unwrap();assert_eq!(intervened["distribution"].as_array().unwrap().len(),2);
        for p in intervened["distribution"].as_array().unwrap(){assert_eq!(p["probability"],0.5);}assert_eq!(intervened["causalIdentificationEstablished"],false);
    }
    #[test]fn same_background_counterfactual_resumes_between_every_native_step(){
        let c=AtomicBool::new(false);let input=json!({"model":model(),"query":["treatment","outcome"],"evidence":{"treatment":true},"intervention":{"treatment":false}});
        let single=execute(&input,&c).unwrap();let mut q=input;q["workGrant"]=json!(1);let mut rounds=0;
        let result=loop{let r=execute(&q,&c).unwrap();if r["complete"]==true{break r;}q=json!({"checkpoint":r["checkpoint"],"workGrant":1});rounds+=1;assert!(rounds<200);};
        assert_eq!(result["distribution"],single["distribution"]);assert_eq!(result["progress"]["workTotal"],single["progress"]["workTotal"]);
        assert_eq!(result["distribution"][0]["values"],json!({"treatment":false,"outcome":true}));
    }
}

#[cfg(test)]
mod productive_tests {
    use super::*;
    fn program(body:Value)->Value{json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":body})}
    fn mechanism(name:&str,parents:Vec<&str>,body:Value)->Value{json!({"variable":name,"parents":parents,"program":program(body),"sources":[format!("observed-mechanism:{name}")]})}
    fn model()->Value{json!({"id":"dependency-fixture","background":[
        {"id":"first","source":"first-observation","weight":1.0,"values":{"input":2}},
        {"id":"second","source":"second-observation","weight":1.0,"values":{"input":5}}],"mechanisms":[
            mechanism("middle",vec!["input"],json!({"op":"integer","operator":"mul","args":[{"op":"input","path":"/input"},{"op":"const","value":3}]})),
            mechanism("outcome",vec!["middle"],json!({"op":"integer","operator":"add","args":[{"op":"input","path":"/middle"},{"op":"const","value":1}]})),
            mechanism("unrelated",vec!["input"],json!({"op":"input","path":"/input"}))]})}
    fn finish(mut q:Value)->Value{
        let stop=AtomicBool::new(false);
        for _ in 0..500{
            let out=execute(&q,&stop).unwrap();if out["complete"]==true{return out;}
            assert_eq!(out["state"],"suspended","{out}");
            q=json!({"checkpoint":out["checkpoint"],"workGrant":1});
        }
        panic!("finite causal fixture watchdog");
    }
    #[test]
    fn ancestor_slice_matches_complete_world_distribution_and_keeps_intervention_cut(){
        let q=json!({"model":model(),"query":["outcome"],"intervention":{"middle":10},"workGrant":1});
        let sliced=finish(q.clone());
        assert_eq!(sliced["distribution"][0]["values"]["outcome"],11);
        assert_eq!(sliced["dependencySlice"]["factualMechanisms"],json!([]));
        assert_eq!(sliced["dependencySlice"]["counterfactualMechanisms"],json!(["outcome"]));
        assert_eq!(sliced["progress"]["mechanismsExecuted"],2);
        let mut legacy=serde_json::to_value(State::start(&q).unwrap()).unwrap();legacy["factual_order"]=Value::Null;legacy["counterfactual_order"]=Value::Null;
        let full=finish(json!({"checkpoint":legacy,"workGrant":1}));
        assert_eq!(full["distribution"],sliced["distribution"]);assert_eq!(full["factualEvidenceMass"],sliced["factualEvidenceMass"]);
        assert!(full["progress"]["mechanismsExecuted"].as_u64().unwrap()>2);
        assert_eq!(full["dependencySlice"]["legacyFullOrderRetained"],true);
    }
    #[test]
    fn factual_values_reuse_only_identical_parent_environments(){
        let q=json!({"model":model(),"query":["outcome"],"evidence":{"middle":6},"workGrant":1});
        let same=finish(q.clone());assert_eq!(same["distribution"][0]["values"]["outcome"],7);
        assert_eq!(same["progress"]["sameInputMechanismsReused"],1);
        let mut changed=q;changed["intervention"]=json!({"input":9});
        let counter=finish(changed);assert_eq!(counter["distribution"][0]["values"]["outcome"],28);
        assert_eq!(counter["progress"]["sameInputMechanismsReused"],0);
    }
    #[test]
    fn changing_an_inquiry_or_forging_its_dependency_order_is_rejected(){
        let q=json!({"model":model(),"query":["outcome"],"workGrant":1});let stopped=execute(&q,&AtomicBool::new(false)).unwrap();
        assert!(execute(&json!({"checkpoint":stopped["checkpoint"],"intervention":{"input":9}}),&AtomicBool::new(false)).unwrap_err().contains("E_REVISION"));
        let mut forged=stopped["checkpoint"].clone();forged["counterfactual_order"]=json!([1]);
        assert!(execute(&json!({"checkpoint":forged}),&AtomicBool::new(false)).unwrap_err().contains("dependency slice"));
    }
}
