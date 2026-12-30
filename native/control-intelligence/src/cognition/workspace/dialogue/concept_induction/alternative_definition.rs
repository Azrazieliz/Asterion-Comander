//! Learn an independently witnessed union of genuinely different sufficient
//! conditions. A class need not have one conjunction shared by every member.
//! Signed original observations distinguish exclusion from missing evidence.
//! Formula construction sees only fit groups; entire minimal formulas freeze
//! before their alternative branches are independently evaluated.
use super::*;
const OP:&str="source-grounded-disjunction-of-conjunctions";
#[derive(Clone,Default,Serialize,Deserialize)]struct Feature{atom:Option<Atom>,positive:BTreeSet<usize>,excluded:BTreeSet<usize>}
#[derive(Clone,Serialize,Deserialize)]struct Clause{ids:Vec<usize>,positive:BTreeSet<usize>,excluded:BTreeSet<usize>}
#[derive(Clone,Default,Serialize,Deserialize)]struct Review{candidate:usize,example:usize,fit:Vec<Value>,held:Vec<Value>,fit_exclusive:BTreeSet<usize>,held_exclusive:BTreeSet<usize>,#[serde(default)]fit_exclusive_groups:BTreeMap<usize,BTreeSet<String>>,#[serde(default)]held_exclusive_groups:BTreeMap<usize,BTreeSet<String>>,held_positive:usize,held_negative:usize,contradictions:usize,unresolved:usize}
#[derive(Clone,Default,Serialize,Deserialize)]pub(super) struct State{
 pub stage:String,fit_groups:Vec<String>,features:Vec<Feature>,clause_frontier:Vec<Vec<usize>>,clause_seen:BTreeSet<Vec<usize>>,clauses:Vec<Clause>,
 formula_frontier:Vec<Vec<usize>>,formula_seen:BTreeSet<Vec<usize>>,best:Option<(usize,usize)>,frozen:BTreeSet<Vec<usize>>,review:Review,pub completed:bool,pub work:u64,#[serde(default)]pub minimum_work:u64,#[serde(default)]pub minimum_memory:u64,
}
pub(super) fn disjunctive(h:&Value)->bool{h["hypothesizedDefinition"]["operator"]==OP}
pub(super) fn clauses(h:&Value)->Result<Vec<Vec<Atom>>,String>{
 let definition=&h["hypothesizedDefinition"];let mut result=if definition["operator"]==OP{decode::<Vec<Vec<Atom>>>(&definition["alternativePremiseConjunctions"],"frozen heterogeneous concept alternatives")?}else{vec![decode::<Vec<Atom>>(&definition["premises"],"frozen original concept premises")?]};
 if result.is_empty()||result.iter().any(|a|a.is_empty()||a.iter().any(|v|v.validate(false).is_err())){return Err("E_INTEGRITY: empty or invalid original concept definition".into());}
 if definition["operator"]==OP{
  if result.len()<2||definition["premises"]!=json!([])||result.iter().any(|a|a.iter().any(|v|v.arguments.iter().flat_map(semantic::variables).any(|v|v!="entity"))||a.iter().any(|v|a.contains(&v.opposite()))){return Err("E_INTEGRITY: invalid heterogeneous native concept roles".into());}
  let original=result.clone();for a in &mut result{a.sort_by_key(Atom::key);a.dedup();}result.sort_by_key(|a|a.iter().map(Atom::key).collect::<Vec<_>>());result.dedup();if original!=result{return Err("E_INTEGRITY: noncanonical heterogeneous concept formula".into());}
 }Ok(result)
}
pub(super) fn pin(class:&Value,clauses:&[Vec<Atom>],fit:&Value,positive:&Value,negative:&Value)->Result<String,String>{
 digest("control.fit-only-source-concept-disjunctive-definition",&json!([OP,class,clauses,fit,positive,negative]))
}
fn feature_atoms(s:&State,ids:&[usize])->Vec<Atom>{ids.iter().filter_map(|&i|s.features[i].atom.clone()).collect()}
fn materialize(s:&State,ids:&[usize])->Vec<Vec<Atom>>{let mut result=ids.iter().map(|&i|feature_atoms(s,&s.clauses[i].ids)).collect::<Vec<_>>();result.sort_by_key(|a|a.iter().map(Atom::key).collect::<Vec<_>>());result}
fn witnessed_group_count(positive:&BTreeSet<usize>,groups:&[String])->usize{positive.iter().filter_map(|i|groups.get(*i)).collect::<BTreeSet<_>>().len()}
fn subset(a:&[usize],b:&[usize])->bool{a.iter().all(|i|b.binary_search(i).is_ok())}
fn signed(e:&Entity,a:&Atom)->(bool,bool){let yes=evidence_for(e,a).is_some();let no=evidence_for(e,&a.opposite()).is_some();(yes&&!no,no&&!yes)}
fn supported(e:&Entity,a:&Atom)->bool{signed(e,a).0}
fn excluded(e:&Entity,a:&Atom)->bool{signed(e,a).1}
fn initialize(s:&mut State,entities:&BTreeMap<String,Entity>,fit_pos:&[String],fit_neg:&[String],components:&[Value]){
 if fit_pos.len()<2||fit_neg.is_empty(){s.completed=true;s.stage="done".into();return;}
 // All feature values and candidate choice come from fit entities only.
 s.fit_groups=fit_pos.iter().map(|name|components.iter().find(|r|r["partition"]=="fit"&&r["actualOriginalEntityLabels"].as_array().into_iter().flatten().any(|v|v==name.as_str())).and_then(|r|r["actualSourceConnectedComponentId"].as_str()).unwrap_or("").to_owned()).collect();
 if s.fit_groups.iter().any(String::is_empty){s.completed=true;s.stage="done".into();return;}
 let mut features=BTreeMap::<String,Feature>::new();
 for (i,name)in fit_pos.iter().enumerate(){let e=&entities[name];for (key,(atom,_))in &e.features{if !supported(e,atom)||atom.arguments.iter().flat_map(semantic::variables).any(|v|v!="entity"){continue;}let row=features.entry(key.clone()).or_insert_with(||Feature{atom:Some(atom.clone()),..Default::default()});row.positive.insert(i);}}
 for feature in features.values_mut(){let Some(atom)=&feature.atom else{continue;};for (i,name)in fit_neg.iter().enumerate(){if excluded(&entities[name],atom){feature.excluded.insert(i);}}}
 s.features=features.into_values().filter(|f|witnessed_group_count(&f.positive,&s.fit_groups)>=2&&!f.excluded.is_empty()).collect();
 if s.features.is_empty(){s.completed=true;s.stage="done".into();return;}s.clause_frontier.push(vec![]);s.clause_seen.insert(vec![]);s.stage="clauses".into();
}
fn clause_state(s:&State,ids:&[usize],num_positive:usize)->(BTreeSet<usize>,BTreeSet<usize>){let mut positive=(0..num_positive).collect::<BTreeSet<_>>();let mut excluded=BTreeSet::new();for &i in ids{positive.retain(|v|s.features[i].positive.contains(v));excluded.extend(s.features[i].excluded.iter().copied());}(positive,excluded)}
fn add_sorted(mut ids:Vec<usize>,i:usize)->Vec<usize>{match ids.binary_search(&i){Ok(_)=>{},Err(at)=>ids.insert(at,i)}ids}
fn clause_step(s:&mut State,num_positive:usize,num_negative:usize){
 let Some(ids)=s.clause_frontier.pop()else{s.clauses.sort_by(|a,b|a.ids.cmp(&b.ids));s.formula_frontier.push(vec![]);s.formula_seen.insert(vec![]);s.stage="formulas".into();return;};
 let (positive,excluded)=clause_state(s,&ids,num_positive);if witnessed_group_count(&positive,&s.fit_groups)<2{return;}
 if s.clauses.iter().any(|c|subset(&c.ids,&ids)){return;}
 if excluded.len()==num_negative&&!ids.is_empty(){
  s.clauses.retain(|c|!subset(&ids,&c.ids));s.clauses.push(Clause{ids,positive,excluded});return;
 }
 // Branch only on actual unsatisfied explicit negative exclusion, least
 // alternatives first. All minimal clauses remain reachable; no fixed
 // maximum conjunction depth or candidate count is imposed.
 let next=(0..num_negative).filter(|i|!excluded.contains(i)).map(|negative|{
  let options=s.features.iter().enumerate().filter(|(i,f)|ids.binary_search(i).is_err()&&f.excluded.contains(&negative)&&witnessed_group_count(&positive.intersection(&f.positive).copied().collect(),&s.fit_groups)>=2).map(|(i,_)|i).collect::<Vec<_>>();(negative,options)
 }).min_by_key(|(i,options)|(options.len(),*i));if let Some((_,options))=next{for i in options{let next=add_sorted(ids.clone(),i);if s.clause_seen.insert(next.clone()){s.clause_frontier.push(next);}}}
}
fn formula_state(s:&State,ids:&[usize])->(BTreeSet<usize>,usize){let mut covered=BTreeSet::new();let mut size=0usize;for &i in ids{covered.extend(s.clauses[i].positive.iter().copied());size=size.saturating_add(s.clauses[i].ids.len());}(covered,size)}
fn formula_step(s:&mut State,num_positive:usize){
 let Some(ids)=s.formula_frontier.pop()else{s.stage="held-review".into();return;};let(covered,size)=formula_state(s,&ids);if s.best.is_some_and(|best|(size,ids.len())>best){return;}
 if covered.len()==num_positive{
  if ids.len()<2{return;} // Existing single-conjunction search retains this family independently.
  if ids.iter().any(|i|!s.clauses[*i].positive.iter().any(|p|ids.iter().all(|j|i==j||!s.clauses[*j].positive.contains(p)))){return;}
  let score=(size,ids.len());if s.best.is_none_or(|old|score<old){s.best=Some(score);s.frozen.clear();}s.frozen.insert(ids);return;
 }
 if s.best.is_some_and(|best|size>=best.0){return;}
 let next=(0..num_positive).filter(|i|!covered.contains(i)).map(|positive|(positive,s.clauses.iter().enumerate().filter(|(i,c)|ids.binary_search(i).is_err()&&c.positive.contains(&positive)).map(|(i,_)|i).collect::<Vec<_>>())).min_by_key(|(i,o)|(o.len(),*i));
 if let Some((_,options))=next{for i in options{let next=add_sorted(ids.clone(),i);if s.formula_seen.insert(next.clone()){s.formula_frontier.push(next);}}}
}
/// A negative class example is excluded only when every sufficient-condition
/// branch has explicit contrary evidence. An unknown clause never counts
/// as false. Each evidence receipt preserves all alternative branch proofs.
fn evaluate(e:&Entity,formula:&[Vec<Atom>],positive:bool)->(String,Value,Option<usize>){
 let mut matched=vec![];let mut excluded_count=0;let mut supported=vec![];let mut opposed=vec![];let mut unknown=vec![];let mut alternatives=vec![];
 for (i,clause)in formula.iter().enumerate(){let(status,proof)=check(e,clause,positive);let yes=matches!(status.as_str(),"supported-positive-example"|"negative-example-refutes-definition");let no=matches!(status.as_str(),"positive-example-refutes-definition"|"explicitly-excluded-negative-example");if yes{matched.push(i);}if no{excluded_count+=1;}for (key,out)in [("supportedFeatureWitnesses",&mut supported),("oppositeFeatureWitnesses",&mut opposed),("unknownFeatures",&mut unknown)]{out.extend(proof[key].as_array().into_iter().flatten().cloned());}alternatives.push(json!({"actualClauseOrdinal":i,"actualAllConditionsSupported":yes,"actualConditionExplicitlyOpposed":no,"actualBranchSourceWitnesses":proof}));}
 let state=if !matched.is_empty(){if positive{"supported-positive-example"}else{"negative-example-refutes-definition"}}else if excluded_count==formula.len(){if positive{"positive-example-refutes-definition"}else{"explicitly-excluded-negative-example"}}else{"unresolved-feature-evidence"};
 // Exclusive evidence for a new branch requires explicit exclusion of
 // every competing branch, not merely absent witness data.
 let exclusive=(matched.len()==1&&excluded_count+1==formula.len()).then(||matched[0]);
 (state.into(),json!({"actualAlternativeSourceClauseAssessments":alternatives,"actualMatchedClauseOrdinals":matched,"supportedFeatureWitnesses":supported,"oppositeFeatureWitnesses":opposed,"unknownFeatures":unknown,"classWitnesses":if positive{&e.class_positive}else{&e.class_negative}}),exclusive)
}
/// Match a distinct independently sourced positive component to every
/// alternative. Repeated examples from one observation cannot qualify
/// multiple supposedly independent branches.
fn independent_branches(groups:&BTreeMap<usize,BTreeSet<String>>,size:usize)->Option<BTreeMap<usize,String>>{
 fn attach(i:usize,groups:&BTreeMap<usize,BTreeSet<String>>,seen:&mut BTreeSet<String>,assigned:&mut BTreeMap<String,usize>)->bool{for group in groups.get(&i).into_iter().flatten(){if !seen.insert(group.clone()){continue;}let prior=assigned.get(group).copied();if prior.is_none_or(|old|attach(old,groups,seen,assigned)){assigned.insert(group.clone(),i);return true;}}false}
 let mut assigned=BTreeMap::new();for i in 0..size{if !attach(i,groups,&mut BTreeSet::new(),&mut assigned){return None;}}Some(assigned.into_iter().map(|(g,i)|(i,g)).collect())
}
fn review_step(s:&mut State,entities:&BTreeMap<String,Entity>,fit_pos:&[String],fit_neg:&[String],held_pos:&[String],held_neg:&[String],fit_roots:&BTreeSet<String>,held_roots:&BTreeSet<String>,components:&[Value],independent_content:bool,class:&str,out:&mut Vec<Value>)->Result<(),String>{
 let Some(ids)=s.frozen.iter().nth(s.review.candidate)else{s.completed=true;s.stage="done".into();return Ok(());};
 let formula=materialize(s,ids);let rows=fit_pos.iter().map(|n|(n,true,false)).chain(fit_neg.iter().map(|n|(n,false,false))).chain(held_pos.iter().map(|n|(n,true,true))).chain(held_neg.iter().map(|n|(n,false,true))).collect::<Vec<_>>();
 let r=&mut s.review;if let Some(&(name,positive,held))=rows.get(r.example){let(state,proof,exclusive)=evaluate(&entities[name],&formula,positive);let row=json!({"entity":name,"classPositive":positive,"status":state,"sourceWitnesses":proof});if let Some(i)=exclusive.filter(|_|positive){let group=components.iter().find(|row|row["partition"]==(if held{"heldout"}else{"fit"})&&row["actualOriginalEntityLabels"].as_array().into_iter().flatten().any(|v|v==name.as_str())).and_then(|row|row["actualSourceConnectedComponentId"].as_str());if let Some(group)=group{if held{r.held_exclusive.insert(i);r.held_exclusive_groups.entry(i).or_default().insert(group.into());}else{r.fit_exclusive.insert(i);r.fit_exclusive_groups.entry(i).or_default().insert(group.into());}}}
 if matches!(state.as_str(),"positive-example-refutes-definition"|"negative-example-refutes-definition"){r.contradictions+=1;}else if state=="unresolved-feature-evidence"{r.unresolved+=1;}if held{if state=="supported-positive-example"{r.held_positive+=1;}if state=="explicitly-excluded-negative-example"{r.held_negative+=1;}r.held.push(row);}else{r.fit.push(row);}r.example+=1;return Ok(());}
 let fit_independent=independent_branches(&r.fit_exclusive_groups,formula.len());let held_independent=independent_branches(&r.held_exclusive_groups,formula.len());let qualified=independent_content&&fit_independent.is_some()&&held_independent.is_some()&&r.contradictions==0&&r.unresolved==0&&r.fit_exclusive.len()==formula.len()&&r.held_exclusive.len()==formula.len()&&r.held_positive>0&&r.held_negative>0&&fit_roots.is_disjoint(held_roots);
 let frozen=pin(&json!(class),&formula,&json!(fit_roots),&json!(fit_pos),&json!(fit_neg))?;
 out.push(json!({"status":if qualified{"source-disjoint-validated-concept-hypothesis"}else if r.contradictions>0{"refuted-concept-hypothesis"}else{"concept-hypothesis-awaiting-independent-evidence"},"actualFrozenFitOnlyDefinitionDigest":frozen,"hypothesizedDefinition":{"operator":OP,"premises":[],"alternativePremiseConjunctions":formula,"conclusion":{"predicate":"be","arguments":[{"var":"entity"},class],"negative":false},"epistemic":"hypothesis"},"fitExamples":r.fit,"heldoutExamples":r.held,"actualFitExclusiveAlternativeClauseOrdinals":r.fit_exclusive,"actualHeldExclusiveAlternativeClauseOrdinals":r.held_exclusive,"actualFitExclusiveAlternativeSourceGroups":fit_independent,"actualHeldExclusiveAlternativeSourceGroups":held_independent,"heldoutPositiveMatches":r.held_positive,"heldoutExplicitNegativesExcluded":r.held_negative,"heldoutContradictions":r.contradictions,"heldoutUnresolved":r.unresolved,"fitSourceRoots":fit_roots,"heldoutSourceRoots":held_roots,"actualAllAlternativeClausesIndependentlyWitnessed":qualified,"actualFitCandidateNotSelectedUsingHeldout":true,"worldFactsAsserted":false,"ruleActivated":false}));
 let next=r.candidate+1;*r=Review{candidate:next,..Default::default()};Ok(())
}
pub(super) fn advance(s:&mut State,entities:&BTreeMap<String,Entity>,fit_pos:&[String],fit_neg:&[String],held_pos:&[String],held_neg:&[String],fit_roots:&BTreeSet<String>,held_roots:&BTreeSet<String>,components:&[Value],independent_content:bool,class:&str,out:&mut Vec<Value>,maximum:u64,memory:u64,c:&AtomicBool)->Result<u64,String>{
 let mut used=0u64;s.minimum_work=0;s.minimum_memory=0;while !s.completed&&used<maximum&&!c.load(Ordering::Acquire){
  let cost=match s.stage.as_str(){""=>fit_pos.iter().map(|n|entities[n].features.len()as u64).sum::<u64>().saturating_mul((fit_neg.len()as u64).saturating_add(1)).max(1),"clauses"=>(s.features.len()as u64).saturating_mul((fit_pos.len()+fit_neg.len())as u64).max(1),"formulas"=>(s.clauses.len()as u64).saturating_mul(fit_pos.len()as u64).max(1),"held-review"=>s.frozen.iter().nth(s.review.candidate).map(|v|v.iter().map(|i|s.clauses[*i].ids.len()as u64).sum::<u64>()).unwrap_or(1).max(1),_=>1};
  let extent=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8);if extent>memory{s.minimum_memory=extent;break;}if used.saturating_add(cost)>maximum{s.minimum_work=cost;break;}
  match s.stage.as_str(){""=>initialize(s,entities,fit_pos,fit_neg,components),"clauses"=>clause_step(s,fit_pos.len(),fit_neg.len()),"formulas"=>formula_step(s,fit_pos.len()),"held-review"=>review_step(s,entities,fit_pos,fit_neg,held_pos,held_neg,fit_roots,held_roots,components,independent_content,class,out)?,_=>return Err("E_CONTINUATION: heterogeneous native concept search stage".into())}
  used=used.saturating_add(cost);s.work=s.work.saturating_add(cost);
 }Ok(used)
}
