//! Learn an attribute *relationship*, not the literal names of the
//! participants in its training examples. The native structural anti-
//! unifier discovers shared variable identities across source propositions.
//! Direct source class/example partitions and explicit contrary witnesses
//! remain authoritative; a missing path is never a negative observation.
use super::*;

#[derive(Clone,Default,Serialize,Deserialize)]
pub(super) struct State{
    pair:[usize;2], active:Option<Pair>, seen:BTreeSet<String>, fit:BTreeMap<String,Fitted>,
    best:Option<usize>, pending:Option<Pending>, frozen:Vec<Fitted>,
    held_index:usize, pub(super) complete:bool, pub(super) examined:u64, pub(super) minimum_work:u64, pub(super) minimum_memory:u64,
}
#[derive(Clone,Default,Serialize,Deserialize)]
struct Fitted{body:Vec<Atom>,proofs:Vec<Value>}
#[derive(Clone,Serialize,Deserialize)]
struct Pair{aligned:Vec<(usize,usize)>,agenda:std::collections::VecDeque<Vec<usize>>,current:Option<(Vec<usize>,usize)>}
#[derive(Clone,Serialize,Deserialize)]
struct Pending{body:Vec<Atom>,case:usize,join:Option<Join>,fit:Vec<Value>,held:Vec<Value>,held_phase:bool}
#[derive(Clone,Serialize,Deserialize)]
struct Join{opposite:Option<usize>,stack:Vec<Frame>}
#[derive(Clone,Serialize,Deserialize)]
struct Frame{bindings:Bindings,chosen:Vec<usize>,next:usize}
impl Join{
    fn new(name:&str)->Self{Self{opposite:None,stack:vec![Frame{bindings:Bindings::from([("entity".into(),json!(name))]),chosen:vec![],next:0}]}}
    fn reset(&mut self,name:&str,opposite:usize){self.opposite=Some(opposite);self.stack=Self::new(name).stack;}
}
fn fields(e:&Entity)->Vec<&(Atom,Vec<Value>)>{e.features.values().chain(e.relational_context.values()).collect()}
fn grounded(a:&Atom,name:&str)->Result<Atom,String>{semantic::substitute_atom(a,&Bindings::from([("entity".into(),json!(name))]))}
pub(super) fn generalized(body:&[Atom])->bool{
    let mut counts=BTreeMap::<String,usize>::new();
    for a in body{for arg in &a.arguments{for v in semantic::variables(arg){if v!="entity"{*counts.entry(v).or_default()+=1;}}}}
    counts.values().any(|&count|count>=2)
}
fn connected(body:&[Atom])->bool{
    let vars=body.iter().map(|a|a.arguments.iter().flat_map(semantic::variables).collect::<BTreeSet<_>>()).collect::<Vec<_>>();
    let mut reachable=BTreeSet::from(["entity".to_owned()]);let mut left=(0..body.len()).collect::<BTreeSet<_>>();
    loop{let next=left.iter().copied().filter(|&i|!vars[i].is_disjoint(&reachable)).collect::<Vec<_>>();if next.is_empty(){break;}for i in next{left.remove(&i);reachable.extend(vars[i].iter().cloned());}}
    left.is_empty()
}
/// Source-scoped adjacency retains actual other participants and their
/// observed roles, without expanding an example into another source
/// component or turning a class-name literal into a physical participant.
fn participants(atom:&Atom)->BTreeSet<String>{
    fn walk(v:&Value,out:&mut BTreeSet<String>){match v{Value::String(s)=>{out.insert(s.clone());},Value::Array(a)=>for v in a{walk(v,out);},Value::Object(o)=>{if !o.contains_key("var"){for v in o.values(){walk(v,out);}}},_=>{}}}
    let mut out=BTreeSet::new();for(i,a)in atom.arguments.iter().enumerate(){if atom.predicate=="be"&&i>0{continue;}walk(a,&mut out);}out
}
pub(super) fn adjacent_index(entities:&BTreeMap<String,Entity>)->BTreeMap<String,BTreeSet<String>>{
    let mut index=BTreeMap::<String,BTreeSet<String>>::new();for(name,e)in entities{for(a,_)in e.features.values(){for p in participants(a){if &p!=name{index.entry(p).or_default().insert(name.clone());}}}}index
}
/// Pin the complete original evidence cohort whose observed positive and
/// contrary paths were compared. Later correction/additional extraction
/// in any of these original roots invalidates this structural hypothesis;
/// unrelated new source material remains eligible for transfer.
pub(super) fn context_pin<'a>(facts:impl Iterator<Item=&'a Fact>,roots:&BTreeSet<&str>)->Result<String,String>{
    let mut pins=BTreeMap::new();for f in facts{if f.sources.iter().any(|r|roots.contains(r.as_str())){
        pins.insert(f.id.as_str(),digest("control.original-concept-source-fact",&witness(f))?);
    }}
    digest("control.relational-concept-complete-original-source-context",&json!([roots,pins]))
}
pub(super) fn adjacent_entities(atom:&Atom,index:&BTreeMap<String,BTreeSet<String>>)->BTreeSet<String>{participants(atom).iter().filter_map(|p|index.get(p)).flat_map(|names|names.iter().cloned()).collect()}
pub(super) fn admit_adjacent(f:&Fact,class:&str,name:&str,e:&mut Entity){
    if f.sources.is_empty()||f.sources.iter().any(|r|!e.sources.contains(r))||f.atom.validate(true).is_err(){return;}
    // Class targets are prediction outcomes, never candidate inputs.
    if f.atom.predicate=="be"&&f.atom.arguments.get(1).and_then(Value::as_str)==Some(class){return;}
    if entity_feature(&f.atom,name,class).is_some(){return;}
    e.relational_context.entry(f.atom.key()).or_insert_with(||(f.atom.clone(),vec![])).1.push(witness(f));
}
fn local_opposite(e:&Entity,row:&Atom)->bool{evidence_for(e,&row.opposite()).is_some()||e.relational_context.contains_key(&row.opposite().key())}

fn body_pair(a:&str,b:&str,ea:&Entity,eb:&Entity,aligned:&[(usize,usize)],indices:&[usize])->Result<Option<Vec<Atom>>,String>{
    let aa=fields(ea);let bb=fields(eb);
    let mut left=Vec::new();let mut right=Vec::new();
    for &i in indices{let(x,y)=aligned[i];left.push(grounded(&aa[x].0,a)?);right.push(grounded(&bb[y].0,b)?);}
    let raw=semantic::anti_unify(&[json!([a,left]),json!([b,right])])?;
    let Some(name)=raw[0]["var"].as_str()else{return Ok(None);};
    let normalized=semantic::substitute(&raw[1],&Bindings::from([(name.into(),json!({"var":"entity"}))]))?;
    let mut body=decode::<Vec<Atom>>(&normalized,"relationally generalized source feature body")?;
    if body.iter().any(|v|v.validate(false).is_err())||!connected(&body)||!generalized(&body){return Ok(None);}
    body.sort_by_key(Atom::key);body.dedup();if body.len()!=indices.len(){return Ok(None);}
    Ok(Some(body))
}
fn local_grounded(name:&str,row:&(Atom,Vec<Value>))->Result<Atom,String>{grounded(&row.0,name)}
/// Incremental original-source join. All selected premises share a single
/// binding environment; conflicted grounded observations are inadmissible.
/// When no complete positive reading exists, search actual opposed
/// conjunctions, not an assumed closed world.
fn check_step(join:&mut Join,body:&[Atom],name:&str,entity:&Entity,positive:bool,work:&mut u64,limit:u64,c:&AtomicBool)->Result<Option<Value>,String>{
    let rows=fields(entity);
    while *work<limit{
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source concept role join".into());}
        *work+=1;
        if join.stack.is_empty(){
            let next=join.opposite.map_or(0,|i|i+1);
            if next>=body.len(){return Ok(Some(json!({"entity":name,"classPositive":positive,"status":"unresolved-feature-evidence","sourceWitnesses":{"supportedFeatureWitnesses":[],"oppositeFeatureWitnesses":[],"unknownFeatures":body,"classWitnesses":if positive{&entity.class_positive}else{&entity.class_negative}}})));}
            join.reset(name,next);continue;
        }
        let frame=join.stack.last_mut().unwrap();let ordinal=frame.chosen.len();
        if ordinal==body.len(){
            let mut yes=Vec::new();let mut no=Vec::new();
            for(i,&j)in frame.chosen.iter().enumerate(){if join.opposite==Some(i){no.extend(rows[j].1.iter().cloned());}else{yes.extend(rows[j].1.iter().cloned());}}
            let state=if join.opposite.is_none(){if positive{"supported-positive-example"}else{"negative-example-refutes-definition"}}else if positive{"positive-example-refutes-definition"}else{"explicitly-excluded-negative-example"};
            return Ok(Some(json!({"entity":name,"classPositive":positive,"status":state,"sourceWitnesses":{"supportedFeatureWitnesses":yes,"oppositeFeatureWitnesses":no,"unknownFeatures":[],"classWitnesses":if positive{&entity.class_positive}else{&entity.class_negative},"actualSharedRelationalVariableBindings":frame.bindings,"actualSourceLocalContraryPathOnly":join.opposite.is_some(),"absenceIsFalse":false}})));
        }
        if frame.next>=rows.len(){join.stack.pop();continue;}
        let j=frame.next;frame.next+=1;
        let wanted=if join.opposite==Some(ordinal){body[ordinal].opposite()}else{body[ordinal].clone()};
        let row=rows[j];if wanted.index_key()!=row.0.index_key()||local_opposite(entity,&row.0){continue;}
        let mut bind=frame.bindings.clone();let ground=local_grounded(name,row)?;
        if !semantic::unify_atom(&wanted,&ground,&mut bind)?{continue;}
        let mut chosen=frame.chosen.clone();chosen.push(j);
        join.stack.push(Frame{bindings:bind,chosen,next:0});
    }Ok(None)
}
fn case_rows<'a>(pos:&'a[String],neg:&'a[String])->Vec<(&'a str,bool)>{pos.iter().map(|n|(n.as_str(),true)).chain(neg.iter().map(|n|(n.as_str(),false))).collect()}
fn next_pair(state:&mut State,n:usize){
    state.active=None;state.pair[1]+=1;
    if state.pair[1]>=n{state.pair[0]+=1;state.pair[1]=state.pair[0]+1;}
}
fn exact_fit(proofs:&[Value])->bool{proofs.iter().all(|r|matches!(r["status"].as_str(),Some("supported-positive-example"|"explicitly-excluded-negative-example")))}
fn record(body:&[Atom],fit:Vec<Value>,held:Vec<Value>,class:&str,fit_pos:&[String],fit_neg:&[String],fit_sources:&BTreeSet<String>,held_sources:&BTreeSet<String>)->Result<Value,String>{
    let pos=held.iter().filter(|v|v["status"]=="supported-positive-example").count();
    let neg=held.iter().filter(|v|v["status"]=="explicitly-excluded-negative-example").count();
    let contradictions=held.iter().filter(|v|matches!(v["status"].as_str(),Some("positive-example-refutes-definition"|"negative-example-refutes-definition"))).count();
    let unresolved=held.len().saturating_sub(pos+neg+contradictions);
    let qualified=pos>0&&neg>0&&unresolved==0&&contradictions==0&&exact_fit(&fit)&&fit_sources.is_disjoint(held_sources);
    let status=if contradictions>0{"refuted-concept-hypothesis"}else if qualified{"source-disjoint-validated-concept-hypothesis"}else{"concept-hypothesis-awaiting-independent-evidence"};
    let frozen=digest("control.fit-only-source-concept-definition",&json!([class,body,fit_sources,fit_pos,fit_neg]))?;
    Ok(json!({"status":status,"actualFrozenFitOnlyDefinitionDigest":frozen,"hypothesizedDefinition":{"premises":body,"conclusion":{"predicate":"be","arguments":[{"var":"entity"},class],"negative":false},"epistemic":"hypothesis"},"fitExamples":fit,"fitExplicitNegativesExcluded":fit_neg.len(),"fitFalsePositiveCount":0,"heldoutExamples":held,"heldoutPositiveMatches":pos,"heldoutExplicitNegativesExcluded":neg,"heldoutContradictions":contradictions,"heldoutUnresolved":unresolved,"fitSourceRoots":fit_sources,"heldoutSourceRoots":held_sources,"actualFitCandidateNotSelectedUsingHeldout":true,"actualSharedRoleStructureLearnedByAntiUnification":true,"actualObservedSourceLocalContraryPathsNotUniversalAbsence":true,"worldFactsAsserted":false,"ruleActivated":false}))
}
/// All search choices and retained candidate structures are made exclusively
/// from the original fit partition. Freeze its minimal connected structural
/// alternatives before opening the held partition. No candidate can see a
/// held label during structural search.
pub(super) fn advance(state:&mut State,entities:&BTreeMap<String,Entity>,fit_pos:&[String],fit_neg:&[String],held_pos:&[String],held_neg:&[String],fit_sources:&BTreeSet<String>,held_sources:&BTreeSet<String>,class:&str,hypotheses:&mut Vec<Value>,limit:u64,memory:u64,c:&AtomicBool)->Result<u64,String>{
    if fit_pos.len()<2||fit_neg.is_empty(){state.complete=true;return Ok(0);}
    let fit_cases=case_rows(fit_pos,fit_neg);let mut work=0u64;let mut next_extent=0u64;state.minimum_work=0;state.minimum_memory=0;
    if state.pair==[0,0]{state.pair=[0,1];}
    while !state.complete&&work<limit{
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: source relational concept acquisition".into());}
        if work>=next_extent{let extent=crate::cognition::workspace::serialized_extent(state)?.saturating_mul(8);if extent>memory{state.minimum_memory=extent;return Ok(work);}next_extent=work.saturating_add(32);}
        if let Some(pending)=state.pending.as_mut(){
            let held_cases=if pending.held_phase{case_rows(held_pos,held_neg)}else{Vec::new()};let cases=if pending.held_phase{&held_cases}else{&fit_cases};
            if let Some(&(name,positive))=cases.get(pending.case){
                let join=pending.join.get_or_insert_with(||Join::new(name));
                let Some(row)=check_step(join,&pending.body,name,&entities[name],positive,&mut work,limit,c)?else{break;};
                if pending.held_phase{pending.held.push(row);}else{pending.fit.push(row);}
                pending.case+=1;pending.join=None;
                if !pending.held_phase&&!exact_fit(&pending.fit){state.pending=None;}
                continue;
            }
            let p=state.pending.take().unwrap();work+=1;
            if p.held_phase{hypotheses.push(record(&p.body,p.fit,p.held,class,fit_pos,fit_neg,fit_sources,held_sources)?);state.held_index+=1;}
            else if exact_fit(&p.fit){
                let size=p.body.len();if state.best.is_none_or(|n|size<n){state.best=Some(size);state.fit.clear();}
                if state.best==Some(size){let key=digest("control.relational-concept-fit-body",&json!(p.body))?;state.fit.insert(key,Fitted{body:p.body,proofs:p.fit});}
            }
            continue;
        }
        if state.pair[0]+1>=fit_pos.len(){
            if state.frozen.is_empty()&&state.held_index==0{state.frozen=std::mem::take(&mut state.fit).into_values().collect();}
            let Some(fitted)=state.frozen.get_mut(state.held_index)else{state.complete=true;break;};let fitted=std::mem::take(fitted);
            state.pending=Some(Pending{body:fitted.body,case:0,join:None,fit:fitted.proofs,held:vec![],held_phase:true});continue;
        }
        let a=&fit_pos[state.pair[0]];let b=&fit_pos[state.pair[1]];
        let ea=&entities[a];let eb=&entities[b];
        if !ea.sources.is_disjoint(&eb.sources){next_pair(state,fit_pos.len());work+=1;continue;}
        if state.active.is_none(){
            let left=fields(ea);let right=fields(eb);let cost=(left.len()as u64).saturating_mul(right.len()as u64).max(1);
            if cost>limit-work{state.minimum_work=cost;break;}if cost.saturating_mul(64)>memory{state.minimum_memory=cost.saturating_mul(64);break;}work+=cost;
            let mut aligned=Vec::new();for(i,x)in left.iter().enumerate(){for(j,y)in right.iter().enumerate(){if x.0.index_key()==y.0.index_key(){aligned.push((i,j));}}}
            let agenda=(0..aligned.len()).map(|i|vec![i]).collect();
            state.active=Some(Pair{aligned,agenda,current:None});continue;
        }
        let pair=state.active.as_mut().unwrap();
        if let Some((selected,next))=pair.current.as_mut(){
            if *next>=pair.aligned.len(){pair.current=None;continue;}
            let i=*next;*next+=1;work+=1;
            if selected.iter().any(|&j|{let a=pair.aligned[j];let b=pair.aligned[i];a.0==b.0||a.1==b.1}){continue;}
            let mut child=selected.clone();child.push(i);pair.agenda.push_back(child);continue;
        }
        let Some(selected)=pair.agenda.pop_front()else{next_pair(state,fit_pos.len());continue;};let cost=(selected.len()as u64).max(1);if cost>limit-work{pair.agenda.push_front(selected);state.minimum_work=cost;break;}work+=cost;
        if state.best.is_some_and(|best|selected.len()>best){continue;}
        if state.best.is_none_or(|best|selected.len()<best){pair.current=Some((selected.clone(),selected.last().unwrap()+1));}
        let Some(body)=body_pair(a,b,ea,eb,&pair.aligned,&selected)?else{continue;};
        let key=digest("control.relational-concept-fit-body",&json!(body))?;
        if !state.seen.insert(key){continue;}
        state.examined=state.examined.saturating_add(1);
        state.pending=Some(Pending{body,case:0,join:None,fit:vec![],held:vec![],held_phase:false});
    }Ok(work)
}

/// Current ordinary semantic closure join, using exact grounded proofs
/// and one shared role environment. A learned pattern with multiple
/// witnesses may match even when no literal donor name occurs now.
pub(super) fn current_positive(s:&Interaction,body:&[Atom],name:&str,forbidden:&BTreeSet<&str>,independent_required:bool,maximum:u64,memory:u64,c:&AtomicBool)->Result<(Option<Vec<Value>>,u64),String>{
    if !connected(body){return Ok((None,0));}
    let mut stack=vec![((0..body.len()).collect::<Vec<_>>(),Bindings::from([("entity".into(),json!(name))]),Vec::<Value>::new(),0u64)];
    let mut work=0u64;let mut extent=0u64;let mut fallback=None;let mut fallback_extent=0u64;
    while let Some((mut remaining,bindings,evidence,retained))=stack.pop(){
        extent=extent.saturating_sub(retained);
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: acquired native relational concept application".into());}
        if remaining.is_empty(){
            if evidence.iter().all(|v|v["actualIndependentCurrentFeatureWitnesses"].as_array().is_some_and(|p|!p.is_empty())){return Ok((Some(evidence),work));}
            if !independent_required&&fallback.is_none(){fallback_extent=crate::cognition::workspace::serialized_extent(&evidence)?.saturating_mul(4);fallback=Some(evidence);}
            continue;
        }
        if work>=maximum{return Ok((fallback,work));}work+=1;
        // Anchor every expansion in a role already bound by this actual
        // interpretation. Do not query unrelated global pairs before the
        // entity/participant that connects them is known.
        let Some((choice,_))=remaining.iter().enumerate().map(|(index,&ordinal)|{
            let vars=body[ordinal].arguments.iter().flat_map(semantic::variables).collect::<BTreeSet<_>>();
            let bound=vars.iter().filter(|v|bindings.contains_key(*v)).count();(index,(bound,std::cmp::Reverse(vars.len())))
        }).filter(|(_,key)|key.0>0).max_by_key(|(_,key)|*key)else{continue;};
        let ordinal=remaining.remove(choice);
        let pattern=semantic::substitute_atom(&body[ordinal],&bindings)?;
        let observed=s.knowledge.query(&pattern,s.time)?;
        let observed_extent=crate::cognition::workspace::serialized_extent(&observed)?;
        if observed_extent.saturating_mul(4)>memory||work.saturating_add(observed_extent.div_ceil(64))>maximum{return Ok((fallback,work));}work+=observed_extent.div_ceil(64);
        if observed["closureComplete"]!=true{continue;}
        let mut distinct=BTreeSet::new();
        for row in observed["positive"].as_array().into_iter().flatten(){
            if work>=maximum{return Ok((fallback,work));}work+=1;
            let atom=decode::<Atom>(&row["atom"],"current grounded learned concept relation")?;
            if atom.validate(true).is_err()||!distinct.insert(atom.key()){continue;}
            let mut next=bindings.clone();if !semantic::unify_atom(&body[ordinal],&atom,&mut next)?{continue;}
            let actual=s.knowledge.query(&atom,s.time)?;
            let cost=crate::cognition::workspace::serialized_extent(&actual)?.div_ceil(64);
            if work.saturating_add(cost)>maximum{return Ok((fallback,work));}work+=cost;
            if actual["closureComplete"]!=true||actual["status"]!="supported"{continue;}
            let independent=actual["positive"].as_array().into_iter().flatten().filter(|v|v["sources"].as_array().is_some_and(|r|!r.is_empty()&&r.iter().all(|v|v.as_str().is_some_and(|x|!forbidden.contains(x))))).cloned().collect::<Vec<_>>();
            if independent_required&&independent.is_empty(){continue;}
            let mut proof=evidence.clone();proof.push(json!({"actualGroundFeature":atom,"actualCurrentProof":actual,"actualIndependentCurrentFeatureWitnesses":independent,"actualFeatureSupported":true,"actualFeatureExplicitlyOpposed":false,"actualSharedRelationalVariableBindings":next}));
            let charge=crate::cognition::workspace::serialized_extent(&proof)?.saturating_mul(4);
            if extent.saturating_add(charge).saturating_add(fallback_extent)>memory{return Ok((fallback,work));}
            extent=extent.saturating_add(charge);
            stack.push((remaining.clone(),next,proof,charge));
        }
    }Ok((fallback,work))
}
