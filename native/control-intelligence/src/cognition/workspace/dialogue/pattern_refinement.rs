//! Autonomous structural hypothesis refinement after a contradiction.
//! Search class guards shared by original fit examples, freeze each guard,
//! then independently evaluate held-out positives and exact counterexamples.
//! Missing guard membership is a proposed observation, not an exclusion.
use super::*;
const MAX_GUARDS:usize=64;
fn class_index(s:&Interaction)->BTreeMap<(String,String,bool),Vec<&Fact>>{
 let mut index=BTreeMap::<(String,String,bool),Vec<&Fact>>::new();
 for f in &s.knowledge.bases{
  if f.atom.predicate!="be"||f.atom.arguments.len()!=2||f.epistemic.conditional()||!f.valid.contains(s.time){continue;}
  let (Some(entity),Some(class))=(f.atom.arguments[0].as_str(),f.atom.arguments[1].as_str())else{continue;};
  if !class.starts_with("a ")&&!class.starts_with("an "){continue;}
  let witnesses=index.entry((entity.into(),class.into(),f.atom.negative)).or_default();if witnesses.len()<4{witnesses.push(f);}
 }
 index
}
fn case_sources(row:&Value)->BTreeSet<String>{row["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn evidence(f:&Fact)->Value{json!({"fact":f.id,"atom":f.atom,"sources":f.sources})}
fn positive_classes(index:&BTreeMap<(String,String,bool),Vec<&Fact>>,entity:&str)->BTreeSet<String>{
 index.keys().filter(|(who,class,negative)|who==entity&&!*negative&&!index.contains_key(&(who.clone(),class.clone(),true))).map(|(_,class,_)|class.clone()).collect()
}
pub(super) fn refine(s:&Interaction,patterns:&[Value])->Vec<Value>{
 let classes=class_index(s);let mut output=vec![];
 for row in patterns.iter().filter(|r|r["status"]=="refuted"){
  let Some(fit)=row["fitExamples"].as_array().filter(|r|r.len()>=2)else{continue;};
  let heldout=row["heldoutExamples"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  let contrary=row["explicitContraryEvidence"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  if contrary.is_empty(){continue;}
  for role in ["x","y","z"]{
   // Guard discovery has no access to the held-out class labels. Only the
   // original training bindings determine the candidate guard inventory.
   let mut intersection:Option<BTreeSet<String>>=None;
   for example in fit{
    let Some(entity)=example["binding"][role].as_str()else{intersection=Some(BTreeSet::new());break;};
    let labels=positive_classes(&classes,entity);
    intersection=Some(match intersection{None=>labels,Some(prior)=>prior.intersection(&labels).cloned().collect()});
   }
   for label in intersection.unwrap_or_default(){
    if output.len()>=MAX_GUARDS{return output;}
    let guard=Atom{predicate:"be".into(),arguments:vec![json!({"var":role}),json!(label)],negative:false};
    let mut guard_fit=vec![];let mut fit_sources=BTreeSet::new();
    for example in fit{
     let Some(entity)=example["binding"][role].as_str()else{continue;};
     let Some(witness)=classes.get(&(entity.into(),label.clone(),false)).and_then(|v|v.first())else{continue;};
     fit_sources.extend(case_sources(example));fit_sources.extend(witness.sources.iter().cloned());
     guard_fit.push(json!({"case":example,"guardWitness":evidence(witness)}));
    }
    if guard_fit.len()!=fit.len(){continue;}
    let mut guard_heldout=vec![];let mut heldout_sources=BTreeSet::new();
    for example in heldout{
     let Some(entity)=example["binding"][role].as_str()else{continue;};
     if classes.contains_key(&(entity.into(),label.clone(),true)){continue;}
     let Some(witness)=classes.get(&(entity.into(),label.clone(),false)).and_then(|v|v.first())else{continue;};
     let mut sources=case_sources(example);sources.extend(witness.sources.iter().cloned());
     if sources.is_disjoint(&fit_sources)&&sources.is_disjoint(&heldout_sources){heldout_sources.extend(sources);guard_heldout.push(json!({"case":example,"guardWitness":evidence(witness)}));}
    }
    let mut excluded=vec![];let mut still_contrary=vec![];let mut unresolved=vec![];let mut objectives=vec![];
    for example in contrary{
     let Some(entity)=example["binding"][role].as_str()else{continue;};
     let positive=classes.get(&(entity.into(),label.clone(),false)).and_then(|v|v.first());
     let negative=classes.get(&(entity.into(),label.clone(),true)).and_then(|v|v.first());
     match(positive,negative){
      (Some(v),None)=>still_contrary.push(json!({"case":example,"guardWitness":evidence(v)})),
      (None,Some(v))=>excluded.push(json!({"case":example,"explicitOppositeGuardWitness":evidence(v)})),
      _=>{unresolved.push(json!({"case":example,"guardEvidenceConflicts":positive.is_some()&&negative.is_some()}));let goal=Atom{predicate:"be".into(),arguments:vec![json!(entity),json!(label)],negative:false};if !objectives.contains(&goal){objectives.push(goal);}}
     }
    }
    if still_contrary.len()==contrary.len(){continue;} // no discriminating explanatory progress
    let Some(premises)=row["rule"]["premises"].as_array()else{continue;};let mut guarded=vec![json!(guard)];guarded.extend(premises.iter().cloned());
    let status=if !still_contrary.is_empty(){"refined-hypothesis-refuted"}else if !unresolved.is_empty()||guard_heldout.is_empty(){"refined-awaiting-discriminating-guard-evidence"}else{"refined-source-disjoint-validated-hypothesis"};
    output.push(json!({"status":status,"previousRule":row["rule"],"refinedRule":{"premises":guarded,"conclusion":row["rule"]["conclusion"],"epistemic":"hypothesis"},"discoveredGuard":guard,"fitGuardEvidence":guard_fit,"heldoutGuardEvidence":guard_heldout,"fitSources":fit_sources,"heldoutSources":heldout_sources,"explicitlyExcludedCounterexamples":excluded,"remainingCounterexamples":still_contrary,"unresolvedCounterexamples":unresolved,"proposedObservationCases":objectives,"absenceIsFalse":false,"ruleActivated":false}));
   }
  }
 }
 output.sort_by(|a,b|{
  let rank=|r:&Value|match r["status"].as_str(){Some("refined-source-disjoint-validated-hypothesis")=>2,Some("refined-awaiting-discriminating-guard-evidence")=>1,_=>0};
  rank(b).cmp(&rank(a)).then(b["explicitlyExcludedCounterexamples"].as_array().map(Vec::len).cmp(&a["explicitlyExcludedCounterexamples"].as_array().map(Vec::len)))
 });output
}
