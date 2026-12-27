//! Ground acquired references to selected objects in current reviewed
//! observations, before planning. Selection supplies typed bindings, not
//! authority or predicted outcomes. No repository-specific language required.
use super::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Selector {
    quantifier:String,
    pattern:Atom,
}

pub(super) fn ground_goal(s:&mut Interaction,grant:&Value,time:Option<i64>,cancel:&AtomicBool)->Result<bool,String>{
    super::source_visual_proof_transfer::planning_context(s,grant,cancel)?;
    let Some(raw)=s.meaning.get("selectionBinding")else{return Ok(true);};
    let selector:Selector=match decode(raw,"reviewed goal selector"){
        Ok(value)=>value,Err(e)=>{reject(s,"reference-resolution",json!({"detail":e}));return Ok(false);}
    };
    let template=atoms(&s.meaning)?;
    let names=semantic::variables(&json!(selector.pattern.arguments));
    let needed=semantic::variables(&json!(template));
    if selector.pattern.negative||names.is_empty()||needed.is_empty()||!needed.is_subset(&names)||
        !matches!(selector.quantifier.as_str(),"unique"|"all")||selector.pattern.validate(false).is_err(){
        reject(s,"reference-resolution",json!({"detail":"Selection must bind every goal variable using a positive typed observation."}));return Ok(false);
    }
    let limit=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let held=(crate::cognition::workspace::serialized_extent(s)?).saturating_mul(8);
    let roots=s.evidence.roots().collect::<BTreeSet<_>>();
    // A selector never chooses from unselected historical beliefs, asserted
    // hypotheses, or contradictory actual bases.
    let mut actual=BTreeSet::new();
    let mut cost=held;
    for fact in &s.knowledge.bases{
        if cancel.load(Ordering::Acquire){s.blocker=json!({"kind":"interrupted"});return Ok(false);}
        if fact.epistemic.conditional()||!fact.valid.contains(time)||!fact.atom.negative||fact.atom.predicate!=selector.pattern.predicate{continue;}
        let key=fact.atom.key();
        if !actual.contains(&key){
            cost=cost.saturating_add((key.len()as u64+64).saturating_mul(4));
            if cost>limit{s.blocker=json!({"kind":"memory","minimumMemoryBytes":cost});return Ok(false);}
            actual.insert(key);
        }
    }
    let mut selected:BTreeMap<String,(Bindings,BTreeSet<String>)>=BTreeMap::new();
    for fact in &s.knowledge.bases{
        if cancel.load(Ordering::Acquire){s.blocker=json!({"kind":"interrupted"});return Ok(false);}
        if fact.epistemic!=Epistemic::Observed||!fact.valid.contains(time)||fact.atom.negative||fact.sources.len()!=1||
            !roots.contains(fact.sources[0].as_str())||actual.contains(&fact.atom.opposite().key()){continue;}
        let mut bindings=Bindings::new();
        if !semantic::unify_atom(&selector.pattern,&fact.atom,&mut bindings)?{continue;}
        bindings.retain(|name,_|needed.contains(name));
        if !needed.iter().all(|name|bindings.get(name).is_some_and(|v|semantic::variables(v).is_empty())){continue;}
        let key=serde_json::to_string(&bindings).map_err(|e|e.to_string())?;
        if !selected.contains_key(&key){cost=cost.saturating_add((key.len()as u64+128).saturating_mul(8));}
        cost=cost.saturating_add((fact.sources[0].len()as u64+32).saturating_mul(4));
        if cost>limit{s.blocker=json!({"kind":"memory","minimumMemoryBytes":cost});return Ok(false);}
        selected.entry(key).or_insert_with(||(bindings,BTreeSet::new())).1.insert(fact.sources[0].clone());
    }
    if selected.is_empty()||selector.quantifier=="unique"&&selected.len()!=1{
        reject(s,"reference-resolution",json!({"detail":if selected.is_empty(){"No current reviewed observation supplies the selected goal reference."}else{"More than one reviewed reference matches. Select one or request all."},
            "matchingBindings":selected.len(),"observedSelectionRequired":true}));return Ok(false);
    }
    let mut goals=BTreeMap::new();let mut proofs=Vec::new();let mut sources=BTreeSet::new();
    for (_, (bindings,roots)) in selected{
        for atom in &template{
            let grounded=semantic::substitute_atom(atom,&bindings)?;grounded.validate(true)?;
            let key=grounded.key();
            if !goals.contains_key(&key){cost=cost.saturating_add((key.len()as u64+128).saturating_mul(8));}
            if cost>limit{s.blocker=json!({"kind":"memory","minimumMemoryBytes":cost});return Ok(false);}
            goals.insert(key,grounded);
        }
        sources.extend(roots.iter().cloned());
        proofs.push(json!({"bindings":bindings,"sources":roots}));
    }
    let grounded=goals.into_values().collect::<Vec<_>>();
    s.meaning["atoms"]=json!(grounded);
    let mut operands=s.meaning["operandSources"].as_array().cloned().unwrap_or_default();
    if let Some(origin)=s.evidence.planned_goal_origin(&grounded,&sources,s.model["revision"].as_str().unwrap_or(""))?{
        for root in origin["reviewedWorkSourceRoots"].as_array().into_iter().flatten(){if !operands.contains(root){operands.push(root.clone());}}
        s.meaning["originalGoalContinuation"]=origin;
    }
    for source in sources{let source=json!(source);if !operands.contains(&source){operands.push(source);}}
    s.meaning["operandSources"]=json!(operands);
    s.meaning["selectionReceipt"]=json!({"quantifier":selector.quantifier,"pattern":selector.pattern,
        "bindings":proofs,"observationRequired":true,"externalEffectsAuthorized":false});
    s.blocker=Value::Null;
    Ok(true)
}

// A predicted plan is not an observed outcome. When every selected typed
// goal already has an exact current observed source, independently checked
// semantic closure can establish that goal without proposing any new work.
pub(super) fn observe_goal(s:&Interaction,initial:&[Atom],time:Option<i64>)->Result<Option<Value>,String>{
    if !s.meaning["selectionReceipt"].is_object(){return Ok(None);}
    let roots=s.evidence.roots().collect::<BTreeSet<_>>();
    let goals=atoms(&s.meaning)?;
    let admitted=initial.iter().map(Atom::key).collect::<BTreeSet<_>>();
    let mut observations=Vec::new();
    for goal in goals{
        if !admitted.contains(&goal.key()){return Ok(None);}
        let sources=s.knowledge.bases.iter().filter(|fact|fact.atom==goal&&fact.epistemic==Epistemic::Observed&&
            fact.valid.contains(time)&&fact.sources.len()==1&&roots.contains(fact.sources[0].as_str()))
            .map(|fact|fact.sources[0].clone()).collect::<BTreeSet<_>>();
        if sources.is_empty(){return Ok(None);}
        observations.push(json!({"atom":goal,"epistemic":"observed","sourceRoots":sources}));
    }
    Ok(Some(json!({"status":"observed-selected-goal","observations":observations,
        "selectedGoalOnly":true,"closureComplete":true,"newWorkAuthorized":false,
        "externalEffectsAuthorized":false,"predictedEffectUsed":false,
        "overallProjectCompletionEstablished":false})))
}
