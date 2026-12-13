//! Structural concepts, analogical transfer and abductive missing-evidence search.
//! Hypotheses never acquire the authority of observations merely by being useful.
use super::terms::{anti_unify, substitute, substitute_atom, unify, unify_atom, variables, Atom, Bindings};
use super::reason::{Fact,Rule,validate_fact,validate_rule};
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
#[serde(tag="kind",rename_all="kebab-case")]
enum AbductProof {
    Fact{id:String,goal:Atom},
    Rule{id:String,goal:Atom,premises:Vec<Atom>},
    Assumption{goal:Atom},
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Hypothesis {goals:Vec<Atom>,assumptions:Vec<Atom>,bindings:Bindings,sources:BTreeSet<String>,rules:Vec<String>,ancestors:BTreeSet<String>,
    // Each pending goal has its own proof ancestry. A sibling is not a
    // recursive invocation of an earlier goal merely because it is a variant.
    #[serde(default)]goal_ancestors:Option<Vec<BTreeSet<String>>>,
    #[serde(default)]proof:Vec<AbductProof>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Expand {node:Hypothesis,goal:Atom,rest:Vec<Atom>,fact:usize,rule:usize,assumption_done:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct AbductState{schema:String,facts:Vec<Fact>,rules:Vec<Rule>,agenda:VecDeque<Hypothesis>,expansion:Option<Expand>,
    explanations:Vec<Value>,visited:BTreeSet<String>,work:u64,fresh:u64,contradictions:BTreeSet<String>,
    #[serde(default)]query:Option<Vec<Atom>>,
    #[serde(default)]profile:u8,
    #[serde(default)]legacy_pruning:bool,
    #[serde(default)]explanation_keys:BTreeSet<String>}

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
    fn validate(&self)->Result<(),String>{
        if self.schema!="asterion.control.abductive-continuation/1"||self.profile!=3{return Err("E_VERSION: abductive continuation".into());}
        let mut fact_ids=BTreeSet::new();for fact in &self.facts{validate_fact(fact)?;if !fact_ids.insert(fact.id.as_str()){return Err("E_ID: duplicate abductive fact".into());}}
        let mut rule_ids=BTreeSet::new();for rule in &self.rules{validate_rule(rule)?;if !rule_ids.insert(rule.id.as_str()){return Err("E_ID: duplicate abductive rule".into());}}
        if let Some(query)=&self.query{for goal in query{goal.validate(false)?;}}
        let validate_node=|h:&Hypothesis|->Result<(),String>{
            for goal in h.goals.iter().chain(&h.assumptions){goal.validate(false)?;substitute_atom(goal,&h.bindings)?;}
            if h.goal_ancestors.as_ref().is_some_and(|scopes|scopes.len()!=h.goals.len()){return Err("E_CHECKPOINT: abductive goal ancestry length".into());}
            for name in h.bindings.keys(){substitute(&json!({"var":name}),&h.bindings)?;}
            if h.rules.iter().any(|id|!rule_ids.contains(id.as_str())){return Err("E_CHECKPOINT: abductive rule dependency".into());}
            for step in &h.proof{match step{
                AbductProof::Fact{id,goal}=>{if !fact_ids.contains(id.as_str()){return Err("E_CHECKPOINT: abductive fact dependency".into());}goal.validate(false)?;},
                AbductProof::Rule{id,goal,premises}=>{if !rule_ids.contains(id.as_str()){return Err("E_CHECKPOINT: abductive proof rule dependency".into());}goal.validate(false)?;for p in premises{p.validate(false)?;}},
                AbductProof::Assumption{goal}=>goal.validate(false)?,
            }}Ok(())
        };
        for node in &self.agenda{validate_node(node)?;}
        if let Some(ex)=&self.expansion{validate_node(&ex.node)?;ex.goal.validate(false)?;
            if ex.fact>self.facts.len()||ex.rule>self.rules.len()||ex.rest!=ex.node.goals{return Err("E_CHECKPOINT: abductive expansion cursor".into());}}
        for explanation in &self.explanations{let assumptions:Vec<Atom>=decode(&explanation["assumptions"],"stored assumptions")?;for a in assumptions{a.validate(false)?;}}
        Ok(())
    }
    fn answer(&self,bindings:&Bindings)->Result<Value,String>{
        if let Some(query)=&self.query{
            let answer=query.iter().map(|g|substitute_atom(g,bindings)).collect::<Result<Vec<_>,_>>()?;
            let names=query.iter().flat_map(|g|g.arguments.iter().flat_map(variables)).collect::<BTreeSet<_>>();
            let projected=names.into_iter().map(|name|Ok((name.clone(),substitute(&json!({"var":name}),bindings)?))).collect::<Result<Bindings,String>>()?;
            Ok(json!({"query":answer,"bindings":projected}))
        }else{
            // An old continuation did not retain the original query. All
            // substitutions remain distinct until that scope is supplied;
            // guessing its variables could merge legitimate answers.
            let projected=bindings.keys().map(|name|Ok((name.clone(),substitute(&json!({"var":name}),bindings)?))).collect::<Result<Bindings,String>>()?;
            Ok(json!({"query":null,"bindings":projected,"originalQueryUnknown":true}))
        }
    }
    fn resolved_proof(h:&Hypothesis)->Result<Value,String>{
        substitute(&serde_json::to_value(&h.proof).map_err(|e|e.to_string())?,&h.bindings)
    }
    fn exclusions(&self,assumptions:&[Atom])->Result<(Vec<Value>,BTreeSet<String>),String>{
        let mut constraints=Vec::new();let mut contradictions=BTreeSet::new();
        for (index,assumption)in assumptions.iter().enumerate(){
            let unresolved=assumption.arguments.iter().any(|term|!variables(term).is_empty());
            for fact in &self.facts{if fact.epistemic.conditional(){continue;}
                if unify_atom(&assumption.opposite(),&fact.atom,&mut Bindings::new())?{
                    // Negative evidence about one value does not refute an
                    // existentially unresolved value. Preserve the excluded
                    // substitution until later evidence binds that variable.
                    if !unresolved{contradictions.insert(assumption.key());continue;}
                    constraints.push(json!({"constraint":"must-not-unify-with-opposite","assumption":assumption,
                        "incompatibleObservation":fact.atom,"fact":fact.id,"sources":fact.sources}));
                }
            }
            for other in assumptions.iter().skip(index+1){
                if unify_atom(&assumption.opposite(),other,&mut Bindings::new())?{
                    let other_unresolved=other.arguments.iter().any(|term|!variables(term).is_empty());
                    if assumption.opposite()==*other||(!unresolved&&!other_unresolved){contradictions.insert(assumption.key());contradictions.insert(other.key());continue;}
                    constraints.push(json!({"constraint":"must-not-unify-with-opposite","assumption":assumption,"incompatibleAssumption":other}));
                }
            }
        }Ok((constraints,contradictions))
    }
    fn enqueue(&mut self,mut h:Hypothesis)->Result<(),String>{
        h.goals=h.goals.iter().map(|g|substitute_atom(g,&h.bindings)).collect::<Result<_,_>>()?;
        // Keep goal multiplicity and its scope. Two equal obligations can
        // have independent witnesses, and a later substitution may correlate
        // them with different positions in the original query.
        h.assumptions=h.assumptions.iter().map(|g|substitute_atom(g,&h.bindings)).collect::<Result<_,_>>()?;
        let (_,contradictions)=self.exclusions(&h.assumptions)?;if !contradictions.is_empty(){self.contradictions.extend(contradictions);return Ok(());}
        let key=digest("control.abduction.state/2",&json!(alpha_key(&json!({"answer":self.answer(&h.bindings)?,"goals":h.goals,
            "assumptions":h.assumptions,"sources":h.sources,"rules":h.rules,"proof":Self::resolved_proof(&h)?,
            "ancestors":h.ancestors,"goalAncestors":h.goal_ancestors}))))?;
        if self.visited.insert(key){self.agenda.push_back(h);}Ok(())
    }
    fn explain(&mut self,mut h:Hypothesis)->Result<(),String>{
        h.assumptions.sort_by_key(Atom::key);h.assumptions.dedup();
        let (constraints,contradictions)=self.exclusions(&h.assumptions)?;if !contradictions.is_empty(){self.contradictions.extend(contradictions);return Ok(());}
        let answer=self.answer(&h.bindings)?;let proof=Self::resolved_proof(&h)?;
        let answer_key=alpha_key(&answer);
        let key=digest("control.abduction.explanation/2",&json!(alpha_key(&json!({"answer":answer,"assumptions":h.assumptions,
            "sources":h.sources,"rules":h.rules,"proof":proof,"constraints":constraints}))))?;
        if !self.explanation_keys.insert(key.clone()){return Ok(());}
        let assumptions=h.assumptions.iter().map(Atom::key).collect::<BTreeSet<_>>();let mut minimal=true;
        for old in &mut self.explanations{
            // Minimality is a comparison within one answer, never a reason
            // to remove another answer or an independent source/proof path.
            if old["answerKey"]!=answer_key{continue;}
            let prior:Vec<Atom>=decode(&old["assumptions"],"stored assumptions")?;
            let prior=prior.iter().map(Atom::key).collect::<BTreeSet<_>>();
            if prior.len()<assumptions.len()&&prior.is_subset(&assumptions){minimal=false;}
            if assumptions.len()<prior.len()&&assumptions.is_subset(&prior){old["minimalAssumptions"]=json!(false);}
        }
        self.explanations.push(json!({"id":key,"answer":answer["query"],"queryBindings":answer["bindings"],"answerKey":answer_key,
            "assumptions":h.assumptions,"bindings":h.bindings,"sources":h.sources,"rules":h.rules,"proof":proof,
            "minimalAssumptions":minimal,"constraints":constraints,"epistemic":"hypothesis","established":false}));Ok(())
    }
    fn step(&mut self)->Result<bool,String>{
        if let Some(mut ex)=self.expansion.clone(){
            if ex.fact<self.facts.len(){let f=&self.facts[ex.fact];ex.fact+=1;let mut b=ex.node.bindings.clone();
                if !f.epistemic.conditional()&&unify_atom(&ex.goal,&f.atom,&mut b)?&&!known_opposite(&substitute_atom(&ex.goal,&b)?,&self.facts,&b)?{
                    let mut h=ex.node.clone();h.goals=ex.rest.clone();h.bindings=b;h.sources.extend(f.sources.iter().cloned());
                    h.proof.push(AbductProof::Fact{id:f.id.clone(),goal:ex.goal.clone()});self.enqueue(h)?;
                }
            }else if ex.rule<self.rules.len(){
                let mut occupied=ex.node.goals.iter().chain(&ex.rest).chain(&ex.node.assumptions).chain(std::iter::once(&ex.goal))
                    .flat_map(|a|a.arguments.iter().flat_map(variables)).collect::<BTreeSet<_>>();
                occupied.extend(ex.node.bindings.keys().cloned());for value in ex.node.bindings.values(){occupied.extend(variables(value));}
                let serial=self.fresh.checked_add(1).ok_or("E_RESOURCE: abductive scope identity")?;
                let r=standardized(&self.rules[ex.rule],serial,&occupied)?;self.fresh=serial;ex.rule+=1;let mut b=ex.node.bindings.clone();
                if unify_atom(&ex.goal,&r.conclusion,&mut b)?{
                    let mut h=ex.node.clone();h.proof.push(AbductProof::Rule{id:r.id.clone(),goal:ex.goal.clone(),premises:r.premises.clone()});
                    if let Some(rest_scopes)=&h.goal_ancestors{let mut scopes=vec![h.ancestors.clone();r.premises.len()];scopes.extend(rest_scopes.iter().cloned());h.goal_ancestors=Some(scopes);}
                    h.goals=r.premises;h.goals.extend(ex.rest.clone());h.bindings=b;h.sources.extend(r.sources);h.rules.push(r.id);self.enqueue(h)?;
                }
            }else if !ex.assumption_done{ex.assumption_done=true;
                let grounded=substitute_atom(&ex.goal,&ex.node.bindings)?;
                if grounded.arguments.iter().any(|term|!variables(term).is_empty())||!known_opposite(&grounded,&self.facts,&ex.node.bindings)?{
                    let mut h=ex.node.clone();h.goals=ex.rest.clone();h.proof.push(AbductProof::Assumption{goal:grounded.clone()});
                    if !h.assumptions.contains(&grounded){h.assumptions.push(grounded);}self.enqueue(h)?;
                }else{self.contradictions.insert(grounded.key());}
            }else{self.expansion=None;self.work=self.work.checked_add(1).ok_or("E_RESOURCE: abductive work counter")?;return Ok(true);}
            self.expansion=Some(ex);
        }else if let Some(mut h)=self.agenda.pop_front(){
            if h.goals.is_empty(){
                self.explain(h)?;
            }else{let goal=h.goals.remove(0);let key=alpha_key(&json!(goal));
                if let Some(scopes)=&mut h.goal_ancestors{
                    if scopes.len()!=h.goals.len()+1{return Err("E_CHECKPOINT: abductive goal ancestry length".into());}
                    h.ancestors=scopes.remove(0);
                }
                // A repeated variant may use evidence or a disclosed assumption, but does not expand rules again.
                let rule=if h.ancestors.insert(key){0}else{self.rules.len()};let rest=h.goals.clone();self.expansion=Some(Expand{node:h,goal,rest,fact:0,rule,assumption_done:false});
            }
        }else{return Ok(false);}
        self.work=self.work.checked_add(1).ok_or("E_RESOURCE: abductive work counter")?;Ok(true)
    }
}
fn query_goals(value:&Value)->Result<Vec<Atom>,String>{
    if value.is_array(){decode(value,"goals")}else{Ok(vec![decode(value,"goal")?])}
}
pub fn abduce(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut s=if let Some(v)=q.get("checkpoint"){
        let mut s:AbductState=decode(v,"abductive continuation")?;
        if s.schema!="asterion.control.abductive-continuation/1"{return Err("E_VERSION: abductive continuation".into());}
        if let Some(query)=q.get("query"){let query=query_goals(query)?;
            if s.query.as_ref().is_some_and(|stored|stored!=&query){return Err("E_CHECKPOINT: cannot replace the original abductive query inside its continuation".into());}
            s.query=Some(query);
        }
        if let Some(value)=q.get("facts"){let facts:Vec<Fact>=decode(value,"continuation facts")?;
            if serde_json::to_value(facts).map_err(|e|e.to_string())?!=serde_json::to_value(&s.facts).map_err(|e|e.to_string())?{return Err("E_CHECKPOINT: cannot replace abductive facts inside a continuation".into());}}
        if let Some(value)=q.get("rules"){let rules:Vec<Rule>=decode(value,"continuation rules")?;
            if serde_json::to_value(rules).map_err(|e|e.to_string())?!=serde_json::to_value(&s.rules).map_err(|e|e.to_string())?{return Err("E_CHECKPOINT: cannot replace abductive rules inside a continuation".into());}}
        if matches!(s.profile,0|2){
            // Continue every surviving cursor. Earlier code did not store
            // query scope or discarded alternatives, so their absence cannot
            // honestly be repaired by assigning new interpretation metadata.
            if s.profile==0{
                for node in &mut s.agenda{node.goal_ancestors=Some(vec![node.ancestors.clone();node.goals.len()]);}
                if let Some(ex)=&mut s.expansion{ex.node.goal_ancestors=Some(vec![ex.node.ancestors.clone();ex.rest.len()]);}
                for explanation in &mut s.explanations{explanation["legacyProofUnavailable"]=json!(true);explanation["minimalAssumptions"]=Value::Null;}
            }
            for explanation in &mut s.explanations{explanation["legacyConstraintChecksUnavailable"]=json!(true);}
            s.profile=3;s.legacy_pruning=true;s.visited.clear();
        }
        s
    }else{
        let facts:Vec<Fact>=decode(&q["facts"],"observed facts")?;let rules:Vec<Rule>=decode(&q["rules"],"rules")?;let goals=query_goals(&q["query"])?;
        let scopes=Some(vec![BTreeSet::new();goals.len()]);let query=Some(goals.clone());
        AbductState{schema:"asterion.control.abductive-continuation/1".into(),facts,rules,agenda:VecDeque::from([Hypothesis{goals,assumptions:vec![],bindings:Bindings::new(),sources:BTreeSet::new(),rules:vec![],ancestors:BTreeSet::new(),goal_ancestors:scopes,proof:vec![]}]),
            expansion:None,explanations:vec![],visited:BTreeSet::new(),work:0,fresh:0,contradictions:BTreeSet::new(),query,profile:3,legacy_pruning:false,explanation_keys:BTreeSet::new()}
    };
    s.validate()?;
    let grant=q.get("workGrant").map_or(Ok(10000),|v|v.as_u64().ok_or("E_TYPE: workGrant"))?;
    let memory=q.get("memoryBytes").map_or(Ok(64u64<<20),|v|v.as_u64().filter(|&n|n>0).ok_or("E_TYPE: memoryBytes"))?;
    let start=s.work;let mut size=serde_json::to_vec(&s).map_err(|e|e.to_string())?.len()as u64*8;let mut reason="work-grant";
    while s.work-start<grant&&(!s.agenda.is_empty()||s.expansion.is_some()){
        if cancel.load(Ordering::Acquire){reason="cancelled";break;}if size>memory{reason="memory-grant";break;}
        let count=s.agenda.len();s.step()?;if s.agenda.len()>count{size=size.saturating_add((s.agenda.len()-count)as u64*8192);}
    }
    let complete=s.agenda.is_empty()&&s.expansion.is_none();
    Ok(json!({"state":if complete{"alternatives-enumerated"}else{"suspended"},"complete":complete,"objectiveComplete":false,"explanations":s.explanations,"contradictions":s.contradictions,
        "coverage":{"originalQueryKnown":s.query.is_some(),"earlierCheckpointMayHaveDiscardedAlternatives":s.legacy_pruning,"proofAlternativesRetained":true,"minimalityDeletesAlternatives":false},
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

#[cfg(test)]mod answer_tests{
    use super::*;
    fn atom(name:&str,args:Value)->Value{json!({"predicate":name,"arguments":args})}
    fn fact(id:&str,value:Value)->Value{json!({"id":id,"atom":value,"sources":["one-observation-record"],"epistemic":"observed"})}
    fn rule(id:&str,premises:Vec<Value>,conclusion:Value)->Value{json!({"id":id,"premises":premises,"conclusion":conclusion,"sources":[format!("source/{id}")],"epistemic":"trusted"})}
    fn finish(mut q:Value,grant:u64)->Value{
        let stop=AtomicBool::new(false);q["workGrant"]=json!(grant);let mut turns=0;
        loop{let result=abduce(&q,&stop).unwrap();assert!(result["progress"]["workThisGrant"].as_u64().unwrap()<=grant);
            if result["complete"]==true{return result;}q=json!({"checkpoint":result["checkpoint"],"workGrant":grant});turns+=1;assert!(turns<10000);}
    }
    fn established(result:&Value)->Vec<&Value>{result["explanations"].as_array().unwrap().iter().filter(|e|e["assumptions"].as_array().unwrap().is_empty()).collect()}
    #[test]fn distinct_answers_and_same_source_fact_proofs_survive_empty_assumption_sets(){
        let q=json!({"facts":[fact("a/first",atom("member",json!(["a"]))),fact("a/independent",atom("member",json!(["a"]))),fact("b",atom("member",json!(["b"])))],"rules":[],"query":atom("member",json!([{"var":"answer"}]))});
        let full=finish(q.clone(),10000);let resumed=finish(q,1);assert_eq!(full["explanations"],resumed["explanations"]);
        let proofs=established(&full);assert_eq!(proofs.len(),3);
        assert_eq!(proofs.iter().map(|e|e["queryBindings"]["answer"].as_str().unwrap()).collect::<BTreeSet<_>>(),BTreeSet::from(["a","b"]));
        assert_eq!(proofs.iter().map(|e|e["proof"][0]["id"].as_str().unwrap()).collect::<BTreeSet<_>>(),BTreeSet::from(["a/first","a/independent","b"]));
        assert!(proofs.iter().all(|e|e["minimalAssumptions"]==true));assert_eq!(full["coverage"]["earlierCheckpointMayHaveDiscardedAlternatives"],false);
    }
    #[test]fn equal_assumptions_preserve_distinct_ground_answers_and_rule_sources(){
        let prerequisite=atom("unobserved-condition",json!([]));
        let q=json!({"facts":[],"rules":[rule("first",vec![prerequisite.clone()],atom("result",json!(["alpha"]))),rule("second",vec![prerequisite.clone()],atom("result",json!(["beta"]))),rule("independent-first",vec![prerequisite],atom("result",json!(["alpha"])))],"query":atom("result",json!([{"var":"which"}]))});
        let result=finish(q.clone(),10000);assert_eq!(result["explanations"],finish(q,1)["explanations"]);
        let alternatives=result["explanations"].as_array().unwrap().iter().filter(|e|e["assumptions"][0]["predicate"]=="unobserved-condition").collect::<Vec<_>>();
        assert_eq!(alternatives.len(),3);assert_eq!(alternatives.iter().map(|e|e["queryBindings"]["which"].as_str().unwrap()).collect::<BTreeSet<_>>(),BTreeSet::from(["alpha","beta"]));
        assert!(alternatives.iter().all(|e|e["minimalAssumptions"]==true));
    }
    #[test]fn minimality_ranks_but_does_not_discard_an_independent_longer_explanation(){
        let a=atom("condition-a",json!([]));let b=atom("condition-b",json!([]));let target=atom("target",json!([]));
        let q=json!({"facts":[],"rules":[rule("short",vec![a.clone()],target.clone()),rule("long",vec![a,b],target.clone())],"query":target});let result=finish(q,1);
        let explanations=result["explanations"].as_array().unwrap();
        let short=explanations.iter().find(|e|e["rules"]==json!(["short"])).unwrap();let long=explanations.iter().find(|e|e["rules"]==json!(["long"])).unwrap();
        assert_eq!(short["minimalAssumptions"],true);assert_eq!(long["minimalAssumptions"],false);assert_eq!(long["assumptions"].as_array().unwrap().len(),2);
    }
    #[test]fn sibling_variant_goals_retain_independent_rule_expansions_and_correlations(){
        let variable=json!({"var":"v"});let q=json!({"facts":[fact("a",atom("basis",json!(["a"]))),fact("b",atom("basis",json!(["b"])))],"rules":[rule("derive",vec![atom("basis",json!([variable.clone()]))],atom("ready",json!([variable])))],"query":[atom("ready",json!([{"var":"left"}])),atom("ready",json!([{"var":"right"}]))]});
        let full=finish(q.clone(),10000);let resumed=finish(q,1);assert_eq!(full["explanations"],resumed["explanations"]);
        let pairs=established(&full).iter().map(|e|(e["queryBindings"]["left"].as_str().unwrap(),e["queryBindings"]["right"].as_str().unwrap())).collect::<BTreeSet<_>>();
        assert_eq!(pairs,BTreeSet::from([("a","a"),("a","b"),("b","a"),("b","b")]));
        assert!(established(&full).iter().all(|e|e["rules"]==json!(["derive","derive"])));
    }
    #[test]fn checkpoint_scope_cannot_be_replaced_and_legacy_loss_is_disclosed(){
        let q=json!({"facts":[fact("a",atom("basis",json!(["a"]))),fact("b",atom("basis",json!(["b"])))],"rules":[],"query":atom("basis",json!([{"var":"answer"}])),"workGrant":1});let stop=AtomicBool::new(false);
        let paused=abduce(&q,&stop).unwrap();let mut cp=paused["checkpoint"].clone();
        assert!(abduce(&json!({"checkpoint":cp,"query":atom("basis",json!(["replaced"]))}),&stop).unwrap_err().contains("original abductive query"));
        let mut same=q.clone();same["checkpoint"]=cp.clone();same["workGrant"]=json!(0);assert!(abduce(&same,&stop).is_ok());
        cp["expansion"]["node"]["goal_ancestors"]=json!([[]]);assert!(abduce(&json!({"checkpoint":cp}),&stop).unwrap_err().contains("ancestry"));
        let mut legacy=paused["checkpoint"].clone();for name in ["query","profile","legacy_pruning","explanation_keys"]{legacy.as_object_mut().unwrap().remove(name);}
        legacy["expansion"]["node"].as_object_mut().unwrap().remove("goal_ancestors");legacy["expansion"]["node"].as_object_mut().unwrap().remove("proof");
        let upgraded=abduce(&json!({"checkpoint":legacy,"workGrant":0}),&stop).unwrap();assert_eq!(upgraded["progress"]["workTotal"],paused["progress"]["workTotal"]);
        assert_eq!(upgraded["coverage"]["earlierCheckpointMayHaveDiscardedAlternatives"],true);assert_eq!(upgraded["coverage"]["originalQueryKnown"],false);
        let continued=finish(json!({"checkpoint":upgraded["checkpoint"],"query":q["query"]}),1);assert_eq!(established(&continued).len(),2);
    }
    #[test]fn an_unbound_assumption_keeps_exclusions_until_later_evidence_selects_a_value(){
        let mut negative=atom("possible",json!(["excluded"]));negative["negative"]=json!(true);
        let variable=json!({"var":"v"});let q=json!({"facts":[fact("negative",negative),fact("allowed",atom("measured",json!(["other"]))),fact("rejected",atom("measured",json!(["excluded"])))],
            "rules":[rule("explain",vec![atom("possible",json!([variable.clone()])),atom("measured",json!([variable.clone()]))],atom("target",json!([variable])))],"query":atom("target",json!([{"var":"answer"}]))});
        let full=finish(q.clone(),10000);let resumed=finish(q,1);assert_eq!(full["explanations"],resumed["explanations"]);
        let explanations=full["explanations"].as_array().unwrap();
        assert!(explanations.iter().any(|e|e["queryBindings"]["answer"]=="other"&&e["rules"]==json!(["explain"])&&e["assumptions"].as_array().unwrap().len()==1&&e["constraints"]==json!([])));
        assert!(!explanations.iter().any(|e|e["queryBindings"]["answer"]=="excluded"&&e["rules"]==json!(["explain"])));
        let unbound=explanations.iter().find(|e|e["constraints"].as_array().is_some_and(|c|!c.is_empty())).unwrap();
        assert_eq!(unbound["constraints"][0]["fact"],"negative");assert_eq!(unbound["constraints"][0]["constraint"],"must-not-unify-with-opposite");
        assert!(super::variables(&unbound["queryBindings"]["answer"]).len()>0);
    }
    #[test]fn mutually_opposite_assumptions_cannot_claim_a_consistent_explanation(){
        let positive=atom("choice",json!([{"var":"same"}]));let mut negative=positive.clone();negative["negative"]=json!(true);
        let result=finish(json!({"facts":[],"rules":[],"query":[positive,negative]}),1);
        assert_eq!(result["explanations"],json!([]));assert_eq!(result["contradictions"].as_array().unwrap().len(),2);
    }
}
