//! Structural concepts, analogical transfer and abductive missing-evidence search.
//! Hypotheses never acquire the authority of observations merely by being useful.
use super::terms::{anti_unify, substitute, substitute_atom, unify, unify_atom, variables, Atom, Bindings};
use super::reason::{Fact,Rule,validate_rule};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};
fn decode<T:serde::de::DeserializeOwned>(v:&Value,name:&str)->Result<T,String>{serde_json::from_value(v.clone()).map_err(|e|format!("E_TYPE: {name}: {e}"))}
fn digest(domain:&str,v:&Value)->Result<String,String>{asterion_store::operative::digest(domain,v).map_err(|e|e.to_string())}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Example{id:String,source:String,value:Value}
fn evidence(examples:&[Example])->Result<BTreeSet<String>,String>{
    let mut ids=BTreeSet::new();let mut sources=BTreeSet::new();
    for e in examples{if e.id.is_empty()||e.source.is_empty()||!ids.insert(&e.id){return Err("E_PROVENANCE: distinct grounded example identity and source".into());}
        if !variables(&e.value).is_empty(){return Err("E_GROUND: actual observations contain variables".into());}sources.insert(e.source.clone());
    }Ok(sources)
}
pub fn acquire(q:&Value)->Result<Value,String>{
    let examples:Vec<Example>=decode(&q["examples"],"concept examples")?;
    if examples.len()<2{return Err("E_ACQUISITION: distinct observed examples required to form an abstraction".into());}
    let sources=evidence(&examples)?;let pattern=anti_unify(&examples.iter().map(|e|e.value.clone()).collect::<Vec<_>>())?;
    let validations=q.get("validation").map(|v|v.as_array().cloned().ok_or("E_TYPE: concept validation must be an array")).transpose()?.unwrap_or_default();let mut outcomes=Vec::new();let mut ids=examples.iter().map(|e|e.id.clone()).collect::<BTreeSet<_>>();
    for v in validations{let id=v["id"].as_str().filter(|v|!v.is_empty()).ok_or("E_PROVENANCE: validation ID")?;
        let source=v["source"].as_str().filter(|v|!v.is_empty()).ok_or("E_PROVENANCE: validation source")?;
        if sources.contains(source)||!ids.insert(id.into()){return Err("E_EVALUATION: source-disjoint concept validation required".into());}
        let value=v.get("value").ok_or("E_EVALUATION: independent grounded validation value")?;if !variables(value).is_empty(){return Err("E_GROUND: validation observations contain unresolved variables".into());}
        let expected=v["matches"].as_bool().ok_or("E_TYPE: independently expected concept membership")?;let mut bindings=Bindings::new();let actual=unify(&pattern,value,&mut bindings)?;
        outcomes.push(json!({"id":id,"source":source,"actual":actual,"expected":expected,"passed":actual==expected,"bindings":bindings}));
    }
    let passed=!outcomes.is_empty()&&outcomes.iter().all(|v|v["passed"]==true);
    Ok(json!({"state":if passed{"generalized-and-validated-on-supplied-evidence"}else if outcomes.is_empty(){"hypothesis-awaiting-independent-evidence"}else{"hypothesis-refuted"},
        "concept":{"id":digest("control.concept.hypothesis",&pattern)?,"pattern":pattern,"sources":sources,"examples":examples.iter().map(|v|&v.id).collect::<Vec<_>>(),"epistemic":"hypothesis"},
        "validation":outcomes,"nativeConstructed":true,"canonicalWrite":false,"generalIntelligenceQualified":false}))
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct AnalogyExample{id:String,source:String,from:Value,to:Value}
pub fn analogy(q:&Value)->Result<Value,String>{
    let examples:Vec<AnalogyExample>=decode(&q["examples"],"analogical evidence")?;if examples.len()<2{return Err("E_ACQUISITION: at least two observed correspondences".into());}
    let source_evidence=examples.iter().map(|e|Example{id:e.id.clone(),source:e.source.clone(),value:json!([e.from,e.to])}).collect::<Vec<_>>();let sources=evidence(&source_evidence)?;
    let mut generalized=anti_unify(&source_evidence.iter().map(|e|e.value.clone()).collect::<Vec<_>>())?;
    let query_variables=variables(&q["input"]);
    if !query_variables.is_empty(){
        let induced=variables(&generalized);
        let length=induced.iter().chain(&query_variables).map(String::len).max().unwrap_or(0).checked_add(1).ok_or("E_RESOURCE: analogical variable namespace")?;
        let prefix=format!("{}analogy:","@".repeat(length));
        let renaming=induced.into_iter().map(|name|(name.clone(),json!({"var":format!("{prefix}{name}")}))).collect::<Bindings>();
        generalized=substitute(&generalized,&renaming)?;
    }
    let from=generalized[0].clone();let to=generalized[1].clone();let mut b=Bindings::new();
    let matches=unify(&from,&q["input"],&mut b)?;let proposed=if matches{substitute(&to,&b)?}else{Value::Null};let missing=variables(&proposed);
    Ok(json!({"state":if !matches{"unresolved"}else if !missing.is_empty(){"underdetermined"}else{"hypothesis"},"fromPattern":from,"toPattern":to,"bindings":b,"proposal":proposed,
        "missingVariables":missing,"sources":sources,"epistemic":"hypothesis","independentValidationRequired":true,"nativeConstructed":true,"canonicalWrite":false}))
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Hypothesis {goals:Vec<Atom>,assumptions:Vec<Atom>,bindings:Bindings,sources:BTreeSet<String>,rules:Vec<String>,ancestors:BTreeSet<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Expand {node:Hypothesis,goal:Atom,rest:Vec<Atom>,fact:usize,rule:usize,assumption_done:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct AbductState{schema:String,facts:Vec<Fact>,rules:Vec<Rule>,agenda:VecDeque<Hypothesis>,expansion:Option<Expand>,
    explanations:Vec<Value>,visited:BTreeSet<String>,work:u64,fresh:u64,contradictions:BTreeSet<String>}

fn alpha_key(value:&Value)->String{
    fn walk(v:&Value,names:&mut BTreeMap<String,String>)->Value{
        if let Some(name)=super::terms::variable(v){let next=format!("v{}",names.len());return json!({"var":names.entry(name.into()).or_insert(next)});}
        match v{Value::Array(a)=>Value::Array(a.iter().map(|v|walk(v,names)).collect()),Value::Object(o)=>Value::Object(o.iter().map(|(k,v)|(k.clone(),walk(v,names))).collect()),_=>v.clone()}
    }
    serde_json::to_string(&walk(value,&mut BTreeMap::new())).expect("serializable term")
}
fn known_opposite(goal:&Atom,facts:&[Fact],bindings:&Bindings)->Result<bool,String>{
    for f in facts{if f.epistemic.conditional(){continue;}let mut b=bindings.clone();if unify_atom(&goal.opposite(),&f.atom,&mut b)?{return Ok(true);}}Ok(false)
}
fn standardized(rule:&Rule,serial:u64,occupied:&BTreeSet<String>)->Result<Rule,String>{
    let vars=rule.premises.iter().chain(std::iter::once(&rule.conclusion)).flat_map(|a|a.arguments.iter().flat_map(variables)).collect::<BTreeSet<_>>();
    // Both rule keys and the enclosing query scope are legal arbitrary names.
    // A longer target namespace cannot capture a query variable, an earlier
    // assumption or another key followed by transitive substitution.
    let length=vars.iter().chain(occupied).map(String::len).max().unwrap_or(0).checked_add(1).ok_or("E_RESOURCE: abductive variable namespace")?;
    let prefix=format!("{}abduce:{serial}:","@".repeat(length));
    let bindings=vars.into_iter().map(|v|(v.clone(),json!({"var":format!("{prefix}{v}")}))).collect::<Bindings>();
    Ok(Rule{id:rule.id.clone(),premises:rule.premises.iter().map(|p|substitute_atom(p,&bindings)).collect::<Result<_,_>>()?,conclusion:substitute_atom(&rule.conclusion,&bindings)?,sources:rule.sources.clone(),epistemic:rule.epistemic.clone()})
}
impl AbductState{
    fn enqueue(&mut self,mut h:Hypothesis)->Result<(),String>{
        h.goals=h.goals.iter().map(|g|substitute_atom(g,&h.bindings)).collect::<Result<_,_>>()?;
        let mut unique=BTreeSet::new();h.goals.retain(|g|unique.insert(g.key()));
        h.assumptions=h.assumptions.iter().map(|g|substitute_atom(g,&h.bindings)).collect::<Result<_,_>>()?;
        let key=digest("control.abduction.state",&json!({"goals":h.goals,"assumptions":h.assumptions,"sources":h.sources,"rules":h.rules}))?;
        if self.visited.insert(key){self.agenda.push_back(h);}Ok(())
    }
    fn step(&mut self)->Result<bool,String>{
        if let Some(mut ex)=self.expansion.clone(){
            if ex.fact<self.facts.len(){let f=&self.facts[ex.fact];ex.fact+=1;let mut b=ex.node.bindings.clone();
                if !f.epistemic.conditional()&&unify_atom(&ex.goal,&f.atom,&mut b)?&&!known_opposite(&substitute_atom(&ex.goal,&b)?,&self.facts,&b)?{
                    let mut h=ex.node.clone();h.goals=ex.rest.clone();h.bindings=b;h.sources.extend(f.sources.iter().cloned());self.enqueue(h)?;
                }
            }else if ex.rule<self.rules.len(){
                let mut occupied=ex.node.goals.iter().chain(&ex.rest).chain(&ex.node.assumptions).chain(std::iter::once(&ex.goal))
                    .flat_map(|a|a.arguments.iter().flat_map(variables)).collect::<BTreeSet<_>>();
                occupied.extend(ex.node.bindings.keys().cloned());for value in ex.node.bindings.values(){occupied.extend(variables(value));}
                let serial=self.fresh.checked_add(1).ok_or("E_RESOURCE: abductive scope identity")?;
                let r=standardized(&self.rules[ex.rule],serial,&occupied)?;self.fresh=serial;ex.rule+=1;let mut b=ex.node.bindings.clone();
                if unify_atom(&ex.goal,&r.conclusion,&mut b)?{
                    let mut h=ex.node.clone();h.goals=r.premises;h.goals.extend(ex.rest.clone());h.bindings=b;h.sources.extend(r.sources);h.rules.push(r.id);self.enqueue(h)?;
                }
            }else if !ex.assumption_done{ex.assumption_done=true;
                let grounded=substitute_atom(&ex.goal,&ex.node.bindings)?;
                if !known_opposite(&grounded,&self.facts,&ex.node.bindings)?{
                    let mut h=ex.node.clone();h.goals=ex.rest.clone();if !h.assumptions.contains(&grounded){h.assumptions.push(grounded);}self.enqueue(h)?;
                }else{self.contradictions.insert(grounded.key());}
            }else{self.expansion=None;self.work+=1;return Ok(true);}
            self.expansion=Some(ex);
        }else if let Some(mut h)=self.agenda.pop_front(){
            if h.goals.is_empty(){
                h.assumptions.sort_by_key(Atom::key);h.assumptions.dedup();let keys=h.assumptions.iter().map(Atom::key).collect::<BTreeSet<_>>();
                let dominated=self.explanations.iter().any(|e|e["assumptions"].as_array().is_some_and(|a|a.iter().all(|v|decode::<Atom>(v,"stored assumption").is_ok_and(|a|keys.contains(&a.key())))));
                if !dominated{self.explanations.retain(|e|{let old=e["assumptions"].as_array().unwrap().iter().filter_map(|v|decode::<Atom>(v,"stored assumption").ok()).map(|a|a.key()).collect::<BTreeSet<_>>();!keys.is_subset(&old)});
                    self.explanations.push(json!({"assumptions":h.assumptions,"bindings":h.bindings,"sources":h.sources,"rules":h.rules,"epistemic":"hypothesis","established":false}));}
            }else{let goal=h.goals.remove(0);let key=alpha_key(&json!(goal));
                // A repeated variant may use evidence or a disclosed assumption, but does not expand rules again.
                let rule=if h.ancestors.insert(key){0}else{self.rules.len()};let rest=h.goals.clone();self.expansion=Some(Expand{node:h,goal,rest,fact:0,rule,assumption_done:false});
            }
        }else{return Ok(false);}
        self.work+=1;Ok(true)
    }
}
pub fn abduce(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut s=if let Some(v)=q.get("checkpoint"){
        let s:AbductState=decode(v,"abductive continuation")?;if s.schema!="asterion.control.abductive-continuation/1"{return Err("E_VERSION: abductive continuation".into());}s
    }else{
        let facts:Vec<Fact>=decode(&q["facts"],"observed facts")?;let rules:Vec<Rule>=decode(&q["rules"],"rules")?;let goals:Vec<Atom>=if q["query"].is_array(){decode(&q["query"],"goals")?}else{vec![decode(&q["query"],"goal")?]};
        for f in &facts{f.atom.validate(true)?;if f.id.is_empty()||f.sources.is_empty(){return Err("E_PROVENANCE: abductive observations need source dependencies".into());}}
        for r in &rules{validate_rule(r)?;}for g in &goals{g.validate(false)?;}
        AbductState{schema:"asterion.control.abductive-continuation/1".into(),facts,rules,agenda:VecDeque::from([Hypothesis{goals,assumptions:vec![],bindings:Bindings::new(),sources:BTreeSet::new(),rules:vec![],ancestors:BTreeSet::new()}]),expansion:None,explanations:vec![],visited:BTreeSet::new(),work:0,fresh:0,contradictions:BTreeSet::new()}
    };
    let grant=q.get("workGrant").map_or(Ok(10000),|v|v.as_u64().ok_or("E_TYPE: workGrant"))?;
    let memory=q.get("memoryBytes").map_or(Ok(64u64<<20),|v|v.as_u64().filter(|&n|n>0).ok_or("E_TYPE: memoryBytes"))?;
    let start=s.work;let mut size=serde_json::to_vec(&s).map_err(|e|e.to_string())?.len()as u64*8;let mut reason="work-grant";
    while s.work-start<grant&&(!s.agenda.is_empty()||s.expansion.is_some()){
        if cancel.load(Ordering::Acquire){reason="cancelled";break;}if size>memory{reason="memory-grant";break;}
        let count=s.agenda.len();s.step()?;if s.agenda.len()>count{size=size.saturating_add((s.agenda.len()-count)as u64*8192);}
    }
    let complete=s.agenda.is_empty()&&s.expansion.is_none();
    Ok(json!({"state":if complete{"alternatives-enumerated"}else{"suspended"},"complete":complete,"objectiveComplete":false,"explanations":s.explanations,"contradictions":s.contradictions,
        "reason":if complete{"hypotheses-require-discriminating-observation"}else{reason},"progress":{"workThisGrant":s.work-start,"workTotal":s.work,"previousWorkReplayed":0},"checkpoint":s,"hypothesesAreFacts":false}))
}

#[cfg(test)]mod tests{
    use super::*;
    #[test]fn analogy_preserves_correlated_roles_and_refuses_unbound_invention(){
        let q=json!({"examples":[{"id":"a","source":"first","from":{"owner":"A","child":"B"},"to":{"dependent":"B","root":"A"}},{"id":"b","source":"second","from":{"owner":"X","child":"Y"},"to":{"dependent":"Y","root":"X"}}],"input":{"owner":"moon","child":"probe"}});
        let out=analogy(&q).unwrap();assert_eq!(out["proposal"],json!({"dependent":"probe","root":"moon"}));assert_eq!(out["epistemic"],"hypothesis");
    }
    #[test]fn concept_generalization_is_refuted_by_independent_negative(){
        let q=json!({"examples":[{"id":"a","source":"one","value":["a","a"]},{"id":"b","source":"two","value":["b","b"]}],"validation":[{"id":"c","source":"three","value":["c","d"],"matches":true}]});
        assert_eq!(acquire(&q).unwrap()["state"],"hypothesis-refuted");
    }
    #[test]fn abduction_recovers_missing_shared_dependency_without_asserting_it(){
        let atom=|p:&str,a:Value|json!({"predicate":p,"arguments":a});
        let mut q=json!({"operation":"cognition.semantic.abduce","facts":[{"id":"one","atom":atom("powered",json!(["sensor"])) ,"epistemic":"observed","sources":["measurement"]}],"rules":[{"id":"measurement-availability","premises":[atom("powered",json!([{"var":"x"}])),atom("calibrated",json!([{"var":"x"}]))],"conclusion":atom("ready",json!([{"var":"x"}])) ,"sources":["instrument/specification"],"epistemic":"trusted"}],"query":atom("ready",json!(["sensor"])),"workGrant":1});
        let stop=AtomicBool::new(false);let mut iterations=0;
        let result=loop{let r=abduce(&q,&stop).unwrap();if r["complete"]==true{break r;}q=json!({"operation":"cognition.semantic.abduce","checkpoint":r["checkpoint"],"workGrant":1});iterations+=1;assert!(iterations<1000);};
        assert!(result["explanations"].as_array().unwrap().iter().any(|e|decode::<Vec<Atom>>(&e["assumptions"],"hypotheses").is_ok_and(|a|a==vec![decode::<Atom>(&atom("calibrated",json!(["sensor"])),"expected").unwrap()])));assert_eq!(result["hypothesesAreFacts"],false);
    }
}
