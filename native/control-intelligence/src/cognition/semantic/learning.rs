//! Structural concepts, analogical transfer and abductive missing-evidence search.
//! Hypotheses never acquire the authority of observations merely by being useful.
use super::terms::{anti_unify, substitute, substitute_atom, unify, unify_atom, variables, Atom, Bindings};
use super::reason::{Fact,Interval,Rule,validate_rule};
use super::BaseFactIndex;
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
fn analogical_prediction(from:&Value,to:&Value,input:&Value)->Result<(bool,Value,Bindings),String>{
    let mut bindings=Bindings::new();let matched=unify(from,input,&mut bindings)?;
    let proposal=if matched{substitute(to,&bindings)?}else{Value::Null};Ok((matched,proposal,bindings))
}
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
    let from=generalized[0].clone();let to=generalized[1].clone();
    // Anti-unification of complete pairs establishes a relation, not
    // necessarily a functional mapping. Replay the source inputs without
    // seeing their outputs so an unbound target variable or contradictory
    // correspondence never becomes a supposedly usable transformation.
    let mut fit=vec![];let mut fit_inputs=BTreeSet::new();let mut fit_predictions=BTreeMap::<String,Value>::new();let mut conflicts=BTreeSet::new();
    for e in &examples{
        let key=digest("control.analogy.source-input",&e.from)?;fit_inputs.insert(key.clone());
        if let Some(prior)=fit_predictions.insert(key.clone(),e.to.clone()){if prior!=e.to{conflicts.insert(key);}}
        let (matched,actual,_)=analogical_prediction(&from,&to,&e.from)?;
        let executable=matched&&variables(&actual).is_empty();
        fit.push(json!({"id":e.id,"source":e.source,"actual":actual,"expected":e.to,"determinate":executable,"passed":executable&&actual==e.to}));
    }
    let fit_valid=conflicts.is_empty()&&fit.iter().all(|row|row["passed"]==true);
    let mut held=vec![];let mut held_sources=BTreeSet::new();let mut ids=examples.iter().map(|e|e.id.clone()).collect::<BTreeSet<_>>();
    // Held correspondences are never part of induction or selection. Replay
    // only the independently presented input and compare its observed output.
    let validation=q.get("validation").map(|v|decode::<Vec<AnalogyExample>>(v,"independent analogical validation")).transpose()?.unwrap_or_default();
    for e in &validation{
        if e.id.is_empty()||e.source.is_empty()||!ids.insert(e.id.clone())||sources.contains(&e.source){return Err("E_EVALUATION: independent source-disjoint analogy validation required".into());}
        if !variables(&e.from).is_empty()||!variables(&e.to).is_empty(){return Err("E_GROUND: held correspondence must be an actual observation".into());}
        if fit_inputs.contains(&digest("control.analogy.source-input",&e.from)?){return Err("E_EVALUATION: held analogy must use an input absent from fit".into());}
        held_sources.insert(e.source.clone());
        let (matched,actual,_)=analogical_prediction(&from,&to,&e.from)?;
        let executable=matched&&variables(&actual).is_empty();
        held.push(json!({"id":e.id,"source":e.source,"actual":actual,"expected":e.to,"determinate":executable,"passed":executable&&actual==e.to}));
    }
    let validated=fit_valid&&!held.is_empty()&&held.iter().all(|row|row["passed"]==true);
    let refuted=!conflicts.is_empty()||!held.is_empty()&&!validated;
    let (matches,proposed,b)=analogical_prediction(&from,&to,&q["input"])?;let missing=variables(&proposed);
    let state=if refuted{"hypothesis-refuted"}else if !matches{"unresolved"}else if !missing.is_empty()||!fit_valid{"underdetermined"}else if validated{"validated-hypothesis"}else{"hypothesis"};
    Ok(json!({"state":state,"fromPattern":from,"toPattern":to,"bindings":b,"proposal":if refuted{Value::Null}else{proposed},
        "missingVariables":missing,"sources":sources,"fitReplay":fit,"fitInputCount":fit_inputs.len(),"conflictingFitInputs":conflicts,
        "validation":held,"validationSources":held_sources,"validatedOnSuppliedEvidence":validated,"epistemic":"hypothesis",
        "independentValidationRequired":!validated,"nativeConstructed":true,"canonicalWrite":false,"generalIntelligenceQualified":false}))
}

/// Learn a relation's output structure from original source facts when an
/// ordinary query cannot be proved. Partition by connected original roots AND
/// input identity before looking at any output. The result is deliberately
/// only a reviewable hypothesis, never an added belief or an action.
pub(crate) fn project_relation(query:&Atom,facts:&[&Fact],time:Option<i64>,cancel:&AtomicBool,memory:u64)->Result<Option<Value>,String>{
    let input_slots=query.arguments.iter().enumerate().filter(|(_,term)|variables(term).is_empty()).map(|(i,_)|i).collect::<Vec<_>>();
    let output_slots=query.arguments.iter().enumerate().filter(|(_,term)|!variables(term).is_empty()).map(|(i,_)|i).collect::<Vec<_>>();
    if input_slots.is_empty()||output_slots.is_empty(){return Ok(None);}
    let project=|atom:&Atom,slots:&[usize]|Value::Array(slots.iter().map(|&i|atom.arguments[i].clone()).collect());
    // Without an explicit time, dated observations cannot be pooled into a
    // timeless learned transformation. Keep original actual source facts.
    let admissible=|f:&Fact|f.atom.predicate==query.predicate&&f.atom.arguments.len()==query.arguments.len()&&
        !matches!(f.epistemic,super::reason::Epistemic::Hypothesis|super::reason::Epistemic::Assumption|super::reason::Epistemic::Inferred)&&
        f.valid.contains(time)&&(time.is_some()||f.valid.from.is_none()&&f.valid.until.is_none());
    let requested=project(query,&input_slots);let mut rows=vec![];let mut admitted=0u64;
    for fact in facts{
        if cancel.load(Ordering::Acquire){return Ok(None);}
        if !admissible(fact)||fact.atom.negative!=query.negative{continue;}
        let from=project(&fact.atom,&input_slots);
        if from==requested{return Ok(None);} // A target already observed is not an unfamiliar input.
        admitted=admitted.saturating_add((serde_json::to_vec(fact).map_err(|e|e.to_string())?.len()as u64).saturating_mul(16));
        if admitted>memory{return Ok(None);} // Optional inference; no partial fit.
        rows.push((fact,from,project(&fact.atom,&output_slots)));
    }
    if rows.len()<3{return Ok(None);}
    rows.sort_by(|a,b|a.0.id.cmp(&b.0.id));
    let mut parent=(0..rows.len()).collect::<Vec<_>>();
    fn root(parent:&mut[usize],mut i:usize)->usize{while parent[i]!=i{parent[i]=parent[parent[i]];i=parent[i];}i}
    fn join(parent:&mut[usize],a:usize,b:usize){let a=root(parent,a);let b=root(parent,b);if a!=b{parent[a.max(b)]=a.min(b);}}
    let mut owners=BTreeMap::<(bool,String),usize>::new();
    for(i,(fact,from,_))in rows.iter().enumerate(){
        if cancel.load(Ordering::Acquire){return Ok(None);}
        let identity=digest("control.analogy.source-input",from)?;
        for key in fact.sources.iter().cloned().map(|s|(false,s)).chain(std::iter::once((true,identity))){
            if let Some(prior)=owners.insert(key,i){join(&mut parent,i,prior);}
        }
    }
    let mut groups=BTreeMap::<usize,Vec<usize>>::new();for i in 0..rows.len(){groups.entry(root(&mut parent,i)).or_default().push(i);}
    if groups.len()<3{return Ok(None);}
    let mut fit=vec![];let mut validation=vec![];let mut fit_roots=BTreeSet::new();let mut validation_roots=BTreeSet::new();
    let mut fit_ids=vec![];let mut validation_ids=vec![];
    // At least two disjoint components in fit, at least one held. Use every
    // admitted row, not a favorable hand-selected subset of outcomes.
    let fit_components=(groups.len()*2/3).max(2).min(groups.len()-1);
    for(component,indices)in groups.values().enumerate(){
        let group_roots=indices.iter().flat_map(|&i|rows[i].0.sources.iter().cloned()).collect::<BTreeSet<_>>();
        let group_id=digest("control.analogy.component",&json!(group_roots))?;
        for &i in indices{let(fact,from,to)=&rows[i];let e=json!({"id":fact.id,"source":group_id,"from":from,"to":to});
            if component<fit_components{fit.push(e);fit_ids.push(fact.id.clone());}else{validation.push(e);validation_ids.push(fact.id.clone());}}
        if component<fit_components{fit_roots.extend(group_roots);}else{validation_roots.extend(group_roots);}
    }
    if !fit_roots.is_disjoint(&validation_roots)||cancel.load(Ordering::Acquire){return Ok(None);}
    let result=analogy(&json!({"examples":fit,"validation":validation,"input":requested}))?;
    if result["state"]!="validated-hypothesis"||result["validatedOnSuppliedEvidence"]!=true{return Ok(None);}
    let outputs=result["proposal"].as_array().filter(|xs|xs.len()==output_slots.len()).ok_or("E_STATE: analogical projection output")?;
    let mut atom=query.clone();for (&slot,value)in output_slots.iter().zip(outputs){atom.arguments[slot]=value.clone();}
    let mut bindings=Bindings::new();
    if !unify_atom(query,&atom,&mut bindings)?||atom.validate(true).is_err(){return Ok(None);}
    for fact in facts.iter().filter(|f|admissible(f)&&f.atom.negative!=query.negative){
        if cancel.load(Ordering::Acquire){return Ok(None);}
        let (matched,candidate,_)=analogical_prediction(&result["fromPattern"],&result["toPattern"],&project(&fact.atom,&input_slots))?;
        if matched&&variables(&candidate).is_empty()&&candidate==project(&fact.atom,&output_slots){return Ok(None);}
    }
    Ok(Some(json!({"schema":"asterion.control.analogical-hypothesis/1","query":query,"proposal":atom,"bindings":bindings,
        "fitFacts":fit_ids,"validationFacts":validation_ids,"fitSourceRoots":fit_roots,"validationSourceRoots":validation_roots,
        "fitComponents":fit_components,"validationComponents":groups.len()-fit_components,"temporalScope":time,
        "fitReplay":result["fitReplay"],"validation":result["validation"],"sourceDisjoint":true,"heldInputDisjoint":true,
        "nativeConstructed":true,"established":false,"canonicalWrite":false,"externalEffectsAuthorized":false})))
}

#[derive(Clone,Debug,Serialize,Deserialize)]
struct Hypothesis {goals:Vec<Atom>,assumptions:Vec<Atom>,bindings:Bindings,sources:BTreeSet<String>,rules:Vec<String>,ancestors:BTreeSet<String>,
    #[serde(default)] valid:Interval,#[serde(default)] constraint_sources:BTreeSet<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Expand {node:Hypothesis,goal:Atom,rest:Vec<Atom>,fact:usize,rule:usize,assumption_done:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct AbductState{schema:String,facts:Vec<Fact>,rules:Vec<Rule>,agenda:VecDeque<Hypothesis>,expansion:Option<Expand>,
    explanations:Vec<Value>,visited:BTreeSet<String>,work:u64,fresh:u64,contradictions:BTreeSet<String>,
    #[serde(default)] initial_query:Vec<Atom>,#[serde(default)] query_variables:BTreeSet<String>,#[serde(default)] time:Option<i64>,
    #[serde(default)] prior_legacy_work:u64}

fn alpha_key(value:&Value)->String{
    fn walk(v:&Value,names:&mut BTreeMap<String,String>)->Value{
        if let Some(name)=super::terms::variable(v){let next=format!("v{}",names.len());return json!({"var":names.entry(name.into()).or_insert(next)});}
        match v{Value::Array(a)=>Value::Array(a.iter().map(|v|walk(v,names)).collect()),Value::Object(o)=>Value::Object(o.iter().map(|(k,v)|(k.clone(),walk(v,names))).collect()),_=>v.clone()}
    }
    serde_json::to_string(&walk(value,&mut BTreeMap::new())).expect("serializable term")
}
fn subtract_interval(within:&Interval,excluded:&Interval)->Vec<Interval>{
    let Some(overlap)=within.intersect(excluded)else{return vec![within.clone()];};let mut out=vec![];
    if overlap.from!=within.from&&overlap.from.is_some(){out.push(Interval{from:within.from,until:overlap.from});}
    if overlap.until!=within.until&&overlap.until.is_some(){out.push(Interval{from:overlap.until,until:within.until});}
    out
}
fn next_fact(index:Option<&BaseFactIndex>,facts:&[Fact],goal:&Atom,bindings:&Bindings,at:usize)->Result<Option<usize>,String>{
    match index{Some(index)=>index.next(&json!(goal),bindings,at),None=>Ok(facts.get(at).map(|_|at))}
}
// An opposing observation about one entity does not refute an unbound
// hypothesis about all entities. Ground hypotheses are constrained by the
// actual time intervals of their opposing source evidence.
fn allowed_intervals(goal:&Atom,facts:&[Fact],bindings:&Bindings,within:&Interval,time:Option<i64>,
                     index:Option<&BaseFactIndex>)->Result<(Vec<Interval>,BTreeSet<String>),String>{
    let grounded=substitute_atom(goal,bindings)?;
    if grounded.arguments.iter().any(|v|!variables(v).is_empty()){return Ok((vec![within.clone()],BTreeSet::new()));}
    let opposite=grounded.opposite();let mut at=0;let mut intervals=vec![within.clone()];let mut constraints=BTreeSet::new();
    while let Some(i)=next_fact(index,facts,&opposite,&Bindings::new(),at)?{
        at=i+1;let f=&facts[i];
        if f.epistemic.conditional()||f.atom!=opposite{continue;}
        if intervals.iter().any(|valid|valid.intersect(&f.valid).is_some()){
            constraints.extend(f.sources.iter().cloned());
            intervals=intervals.iter().flat_map(|valid|subtract_interval(valid,&f.valid)).filter(|valid|valid.contains(time)).collect();
        }
        if intervals.is_empty(){break;}
    }
    Ok((intervals,constraints))
}
struct RuleIndex(BTreeMap<String,Vec<usize>>);
impl RuleIndex{
    fn new(rules:&[Rule],available:u64)->Option<Self>{
        let estimate=rules.iter().fold(0u64,|sum,r|sum.saturating_add(160+r.conclusion.predicate.len()as u64));
        if estimate>available/2{return None;}let mut rows=BTreeMap::<String,Vec<usize>>::new();
        for (i,r) in rules.iter().enumerate(){rows.entry(r.conclusion.index_key()).or_default().push(i);}Some(Self(rows))
    }
    fn next(&self,goal:&Atom,at:usize)->Option<usize>{let slots=self.0.get(&goal.index_key())?;slots.get(slots.partition_point(|&i|i<at)).copied()}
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
    fn query_bindings(&self,h:&Hypothesis)->Result<Bindings,String>{
        self.query_variables.iter().map(|name|Ok((name.clone(),substitute(&json!({"var":name}),&h.bindings)?))).collect()
    }
    fn enqueue(&mut self,mut h:Hypothesis)->Result<(),String>{
        h.goals=h.goals.iter().map(|g|substitute_atom(g,&h.bindings)).collect::<Result<_,_>>()?;
        let mut unique=BTreeSet::new();h.goals.retain(|g|unique.insert(g.key()));
        h.assumptions=h.assumptions.iter().map(|g|substitute_atom(g,&h.bindings)).collect::<Result<_,_>>()?;
        h.assumptions.sort_by_key(Atom::key);h.assumptions.dedup();
        // Keep actual query bindings and evidence alternatives. Equivalent
        // rule-local variable renaming alone does not create a new state.
        let key=digest("control.abduction.state/2",&json!(alpha_key(&json!({"goals":h.goals,"assumptions":h.assumptions,
            "queryBindings":self.query_bindings(&h)?,"sources":h.sources,"constraintSources":h.constraint_sources,"rules":h.rules,"ancestors":h.ancestors,"valid":h.valid}))))?;
        if self.visited.insert(key){self.agenda.push_back(h);}Ok(())
    }
    fn finish_hypothesis(&mut self,mut h:Hypothesis,index:Option<&BaseFactIndex>)->Result<(),String>{
        h.assumptions=h.assumptions.iter().map(|a|substitute_atom(a,&h.bindings)).collect::<Result<_,_>>()?;
        h.assumptions.sort_by_key(Atom::key);h.assumptions.dedup();
        if let Some(conflict)=h.assumptions.iter().find(|a|h.assumptions.contains(&a.opposite())){
            self.contradictions.insert(conflict.key());return Ok(());
        }
        // A later relational binding can ground an earlier unknown
        // assumption. Recheck every final assumption after all bindings,
        // including actual temporal validity, rather than overlooking that
        // newly established contradiction.
        let mut intervals=vec![h.valid.clone()];
        for assumption in &h.assumptions{
            let mut allowed=vec![];
            for valid in &intervals{
                let (parts,roots)=allowed_intervals(assumption,&self.facts,&h.bindings,valid,self.time,index)?;
                allowed.extend(parts);h.constraint_sources.extend(roots);
            }
            intervals=allowed;
            if intervals.is_empty(){self.contradictions.insert(assumption.key());return Ok(());}
        }
        let query=self.query_bindings(&h)?;
        let unresolved=h.assumptions.iter().flat_map(|a|a.arguments.iter().flat_map(variables))
            .chain(query.values().flat_map(variables)).collect::<BTreeSet<_>>();
        let mut all_sources=h.sources.clone();all_sources.extend(h.constraint_sources.iter().cloned());
        let keys=h.assumptions.iter().map(Atom::key).collect::<BTreeSet<_>>();
        for valid in intervals{
            let query_json=json!(query);let source_json=json!(all_sources);let valid_json=json!(valid);
            let comparable=|e:&Value|e["queryBindings"]==query_json&&e["sources"]==source_json&&e["valid"]==valid_json&&
                e["rules"]==json!(h.rules)&&e["constraintSources"]==json!(h.constraint_sources);
            let dominated=self.explanations.iter().any(|e|comparable(e)&&e["assumptions"].as_array().is_some_and(|a|
                a.iter().all(|v|decode::<Atom>(v,"stored assumption").is_ok_and(|a|keys.contains(&a.key())))));
            if !dominated{
                self.explanations.retain(|e|{
                    if !comparable(e){return true;}
                    let old=e["assumptions"].as_array().into_iter().flatten().filter_map(|v|decode::<Atom>(v,"stored assumption").ok()).map(|a|a.key()).collect::<BTreeSet<_>>();
                    !keys.is_subset(&old)
                });
                self.explanations.push(json!({"assumptions":h.assumptions,"bindings":h.bindings,"queryBindings":query,"unresolvedVariables":unresolved,
                    "sources":all_sources,"supportSources":h.sources,"constraintSources":h.constraint_sources,"rules":h.rules,"valid":valid,
                    "epistemic":"hypothesis","established":false}));
            }
        }
        Ok(())
    }
    fn step(&mut self,index:Option<&BaseFactIndex>,rule_index:Option<&RuleIndex>)->Result<bool,String>{
        if let Some(mut ex)=self.expansion.clone(){
            if let Some(slot)=next_fact(index,&self.facts,&ex.goal,&ex.node.bindings,ex.fact)?{
                let f=&self.facts[slot];ex.fact=slot+1;let mut b=ex.node.bindings.clone();
                if !f.epistemic.conditional()&&f.valid.contains(self.time)&&unify_atom(&ex.goal,&f.atom,&mut b)?{
                    if let Some(valid)=ex.node.valid.intersect(&f.valid){
                        let (intervals,constraints)=allowed_intervals(&ex.goal,&self.facts,&b,&valid,self.time,index)?;
                        if intervals.is_empty(){self.contradictions.insert(substitute_atom(&ex.goal,&b)?.key());}
                        let source=f.sources.clone();
                        for span in intervals{
                            let mut h=ex.node.clone();h.goals=ex.rest.clone();h.bindings=b.clone();h.sources.extend(source.iter().cloned());
                            h.constraint_sources.extend(constraints.iter().cloned());h.valid=span;self.enqueue(h)?;
                        }
                    }
                }
            }else if let Some(slot)=match rule_index{Some(index)=>index.next(&ex.goal,ex.rule),None=>self.rules.get(ex.rule).map(|_|ex.rule)}{
                ex.fact=self.facts.len();
                let mut occupied=ex.node.goals.iter().chain(&ex.rest).chain(&ex.node.assumptions).chain(std::iter::once(&ex.goal))
                    .flat_map(|a|a.arguments.iter().flat_map(variables)).collect::<BTreeSet<_>>();
                occupied.extend(ex.node.bindings.keys().cloned());for value in ex.node.bindings.values(){occupied.extend(variables(value));}
                let serial=self.fresh.checked_add(1).ok_or("E_RESOURCE: abductive scope identity")?;
                let r=standardized(&self.rules[slot],serial,&occupied)?;self.fresh=serial;ex.rule=slot+1;let mut b=ex.node.bindings.clone();
                if unify_atom(&ex.goal,&r.conclusion,&mut b)?{
                    let mut h=ex.node.clone();h.goals=r.premises;h.goals.extend(ex.rest.clone());h.bindings=b;h.sources.extend(r.sources);h.rules.push(r.id);self.enqueue(h)?;
                }
            }else if !ex.assumption_done{
                ex.fact=self.facts.len();ex.rule=self.rules.len();ex.assumption_done=true;
                let grounded=substitute_atom(&ex.goal,&ex.node.bindings)?;
                let (intervals,constraints)=allowed_intervals(&grounded,&self.facts,&ex.node.bindings,&ex.node.valid,self.time,index)?;
                if intervals.is_empty(){self.contradictions.insert(grounded.key());}
                for span in intervals{
                    let mut h=ex.node.clone();h.goals=ex.rest.clone();if !h.assumptions.contains(&grounded){h.assumptions.push(grounded.clone());}
                    h.valid=span;h.constraint_sources.extend(constraints.iter().cloned());self.enqueue(h)?;
                }
            }else{self.expansion=None;self.work+=1;return Ok(true);}
            self.expansion=Some(ex);
        }else if let Some(mut h)=self.agenda.pop_front(){
            if h.goals.is_empty(){self.finish_hypothesis(h,index)?;}
            else{let goal=h.goals.remove(0);let key=alpha_key(&json!(goal));
                // A repeated variant may use evidence or a disclosed assumption, but does not expand rules again.
                let rule=if h.ancestors.insert(key){0}else{self.rules.len()};let rest=h.goals.clone();self.expansion=Some(Expand{node:h,goal,rest,fact:0,rule,assumption_done:false});
            }
        }else{return Ok(false);}
        self.work+=1;Ok(true)
    }
}
fn query(q:&Value)->Result<Vec<Atom>,String>{
    if q["query"].is_array(){decode(&q["query"],"goals")}else{Ok(vec![decode(&q["query"],"goal")?])}
}
fn query_time(q:&Value)->Result<Option<i64>,String>{
    q.get("time").map(|v|if v.is_null(){Ok(None)}else{v.as_i64().map(Some).ok_or("E_TYPE: exact abductive time")}).transpose().map(Option::flatten).map_err(str::to_owned)
}
fn start_abduction(facts:Vec<Fact>,rules:Vec<Rule>,goals:Vec<Atom>,time:Option<i64>,legacy:u64)->Result<AbductState,String>{
    for f in &facts{super::reason::validate_fact(f)?;}
    for r in &rules{validate_rule(r)?;}for g in &goals{g.validate(false)?;}
    if goals.is_empty(){return Err("E_INPUT: nonempty abductive query".into());}
    let query_variables=goals.iter().flat_map(|g|g.arguments.iter().flat_map(variables)).collect();
    Ok(AbductState{schema:"asterion.control.abductive-continuation/2".into(),facts,rules,initial_query:goals.clone(),query_variables,time,prior_legacy_work:legacy,
        agenda:VecDeque::from([Hypothesis{goals,assumptions:vec![],bindings:Bindings::new(),sources:BTreeSet::new(),rules:vec![],ancestors:BTreeSet::new(),
            valid:Interval::default(),constraint_sources:BTreeSet::new()}]),expansion:None,explanations:vec![],visited:BTreeSet::new(),work:0,fresh:0,contradictions:BTreeSet::new()})
}
fn encoded<T:Serialize>(v:&T)->Result<Value,String>{serde_json::to_value(v).map_err(|e|e.to_string())}
pub fn abduce(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut s=if let Some(v)=q.get("checkpoint"){
        if v["schema"]=="asterion.control.abductive-continuation/1"{
            let old:AbductState=decode(v,"legacy abductive continuation")?;
            if q.get("query").is_none(){return Err("E_REVISION: original query required to repair a legacy abductive branch-pruning cursor".into());}
            if q.get("facts").is_some()&&encoded(&decode::<Vec<Fact>>(&q["facts"],"observed facts")?)?!=encoded(&old.facts)?||
                q.get("rules").is_some()&&encoded(&decode::<Vec<Rule>>(&q["rules"],"rules")?)?!=encoded(&old.rules)?{
                return Err("E_REVISION: legacy abductive original evidence changed".into());
            }
            start_abduction(old.facts,old.rules,query(q)?,query_time(q)?,old.work)?
        }else{
            if v["digest"]!=digest("control.abduction.cursor",&v["state"])?{return Err("E_INTEGRITY: abductive continuation digest".into());}
            let s:AbductState=decode(&v["state"],"abductive continuation")?;
            if s.schema!="asterion.control.abductive-continuation/2"||s.initial_query.is_empty(){return Err("E_VERSION: abductive continuation".into());}
            if q.get("query").is_some()&&query(q)?!=s.initial_query||q.get("time").is_some()&&query_time(q)?!=s.time{
                return Err("E_REVISION: abductive original objective or time changed".into());
            }
            if q.get("facts").is_some()&&encoded(&decode::<Vec<Fact>>(&q["facts"],"observed facts")?)?!=encoded(&s.facts)?||
                q.get("rules").is_some()&&encoded(&decode::<Vec<Rule>>(&q["rules"],"rules")?)?!=encoded(&s.rules)?{
                return Err("E_REVISION: abductive original evidence changed".into());
            }
            s
        }
    }else{
        start_abduction(decode(&q["facts"],"observed facts")?,decode(&q["rules"],"rules")?,query(q)?,query_time(q)?,0)?
    };
    let grant=q.get("workGrant").map_or(Ok(10000),|v|v.as_u64().ok_or("E_TYPE: workGrant"))?;
    let memory=q.get("memoryBytes").map_or(Ok(64u64<<20),|v|v.as_u64().filter(|&n|n>0).ok_or("E_TYPE: memoryBytes"))?;
    let start=s.work;let mut size=serde_json::to_vec(&s).map_err(|e|e.to_string())?.len()as u64*8;let mut reason="work-grant";
    let available=memory.saturating_sub(size);
    let index=BaseFactIndex::build(&s.facts,available,cancel)?;
    let index_bytes=index.as_ref().map_or(0,BaseFactIndex::reservation);
    let rule_index=RuleIndex::new(&s.rules,available.saturating_sub(index_bytes));
    let index_bytes=index_bytes.saturating_add(rule_index.as_ref().map_or(0,|_|s.rules.iter().fold(0u64,|sum,r|sum.saturating_add(160+r.conclusion.predicate.len()as u64))));
    while s.work-start<grant&&(!s.agenda.is_empty()||s.expansion.is_some()){
        if cancel.load(Ordering::Acquire){reason="cancelled";break;}if size.saturating_add(index_bytes)>memory{reason="memory-grant";break;}
        let count=s.agenda.len();let explanations=s.explanations.len();
        s.step(index.as_ref(),rule_index.as_ref())?;
        if s.agenda.len()>count{size=size.saturating_add((s.agenda.len()-count)as u64*8192);}
        if s.explanations.len()!=explanations||(s.work-start)%64==0{size=(serde_json::to_vec(&s).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8);}
    }
    let complete=s.agenda.is_empty()&&s.expansion.is_none();let checkpoint=encoded(&s)?;
    Ok(json!({"state":if complete{"alternatives-enumerated"}else{"suspended"},"complete":complete,"objectiveComplete":false,"explanations":s.explanations,"contradictions":s.contradictions,
        "reason":if complete{"hypotheses-require-discriminating-observation"}else{reason},"progress":{"workThisGrant":s.work-start,"workTotal":s.work,"previousWorkReplayed":0,"priorLegacyWorkDiscarded":s.prior_legacy_work},
        "checkpoint":{"state":checkpoint,"digest":digest("control.abduction.cursor",&checkpoint)?},"hypothesesAreFacts":false}))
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

#[cfg(test)]
mod contextual_abduction_tests{
    use super::*;
    fn atom(p:&str,args:Value,negative:bool)->Value{json!({"predicate":p,"arguments":args,"negative":negative})}
    fn fact(id:&str,p:&str,args:Value,negative:bool,source:&str,valid:Value)->Value{
        json!({"id":id,"atom":atom(p,args,negative),"epistemic":"observed","sources":[source],"valid":valid})
    }
    fn settle(mut q:Value)->Value{
        let cancel=AtomicBool::new(false);let mut rounds=0;
        loop{let result=abduce(&q,&cancel).unwrap();
            if result["complete"]==true{return result;}
            q["checkpoint"]=result["checkpoint"].clone();rounds+=1;assert!(rounds<3000,"{}",result["progress"]);
        }
    }
    #[test]
    fn abduction_preserves_each_ground_binding_from_the_same_actual_source(){
        let result=settle(json!({"query":atom("ready",json!([{"var":"entity"}]),false),"rules":[],
            "facts":[fact("a","ready",json!(["A"]),false,"same-inspection",json!({})),fact("b","ready",json!(["B"]),false,"same-inspection",json!({}))],
            "workGrant":1}));
        let rows=result["explanations"].as_array().unwrap();
        let matched=rows.iter().filter(|row|row["assumptions"]==json!([])).filter_map(|row|row["queryBindings"]["entity"].as_str()).collect::<BTreeSet<_>>();
        assert_eq!(matched,BTreeSet::from(["A","B"]));
        assert_eq!(result["hypothesesAreFacts"],false);
    }
    #[test]
    fn earlier_symbolic_assumptions_are_rechecked_after_later_bindings(){
        let result=settle(json!({"query":[atom("ready",json!([{"var":"entity"}]),false),atom("available",json!([{"var":"entity"}]),false)],"rules":[],
            "facts":[fact("not-a","ready",json!(["A"]),true,"actual-obstacle",json!({})),
                fact("a","available",json!(["A"]),false,"inventory",json!({})),fact("b","available",json!(["B"]),false,"inventory",json!({}))],
            "workGrant":2}));
        let rows=result["explanations"].as_array().unwrap();
        assert!(rows.iter().any(|row|row["queryBindings"]["entity"]=="B"&&row["assumptions"]==json!([atom("ready",json!(["B"]),false)])));
        assert!(!rows.iter().any(|row|row["queryBindings"]["entity"]=="A"&&row["assumptions"].as_array().unwrap().contains(&atom("ready",json!(["A"]),false))));
        assert!(result["contradictions"].as_array().unwrap().iter().any(|key|key.as_str().unwrap_or("").contains("A")));
        let impossible=settle(json!({"query":[atom("ready",json!(["A"]),false),atom("ready",json!(["A"]),true)],"facts":[],"rules":[],"workGrant":1}));
        assert_eq!(impossible["explanations"],json!([]));
    }
    #[test]
    fn abduction_preserves_nonoverlapping_temporal_explanations_and_exact_resume(){
        let q=json!({"query":atom("ready",json!(["sensor"]),false),"rules":[],
            "facts":[fact("positive","ready",json!(["sensor"]),false,"observed-operation",json!({"from":0,"until":20})),
                fact("negative","ready",json!(["sensor"]),true,"observed-outage",json!({"from":5,"until":10}))],"workGrant":1});
        let result=settle(q.clone());let rows=result["explanations"].as_array().unwrap();
        let intervals=rows.iter().filter(|row|row["assumptions"]==json!([])).map(|row|{
            assert_eq!(row["constraintSources"],json!(["observed-outage"]));
            (row["valid"]["from"].as_i64().unwrap(),row["valid"]["until"].as_i64().unwrap())
        }).collect::<BTreeSet<_>>();
        assert_eq!(intervals,BTreeSet::from([(0,5),(10,20)]));
        let mut during=q.clone();during["time"]=json!(7);
        assert!(settle(during)["explanations"].as_array().unwrap().is_empty());
        let mut after=q.clone();after["time"]=json!(12);
        assert!(settle(after)["explanations"].as_array().unwrap().iter().any(|row|row["assumptions"]==json!([])&&row["valid"]==json!({"from":10,"until":20})));
        let first=abduce(&q,&AtomicBool::new(false)).unwrap();
        let mut changed=q.clone();changed["checkpoint"]=first["checkpoint"].clone();changed["query"]=atom("unknown",json!(["sensor"]),false);
        assert!(abduce(&changed,&AtomicBool::new(false)).unwrap_err().starts_with("E_REVISION:"));
        let mut tampered=q;tampered["checkpoint"]=first["checkpoint"].clone();tampered["checkpoint"]["state"]["work"]=json!(999);
        assert!(abduce(&tampered,&AtomicBool::new(false)).unwrap_err().starts_with("E_INTEGRITY:"));
    }
}
