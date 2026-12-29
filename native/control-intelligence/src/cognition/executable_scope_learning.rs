//! Learn anonymous structural applicability from actual independently
//! assessed executable cases. No original field names or scalar values
//! recur in the learned mechanism, nor current held outcomes in retrieval.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).filter(|x|hex(x)).map(str::to_owned).collect()}
fn kind(v:&Value)->&'static str{match v{Value::Null=>"null",Value::Bool(_)=>"boolean",Value::Number(n)=>if n.is_i64()||n.is_u64(){"integer"}else{"number"},Value::String(_)=>"string",Value::Array(_)=>"collection",Value::Object(_)=>"record"}}
/// Feature identities describe anonymous typed topology and cardinality,
/// not historical data. Ordered path edges identify container kinds, while
/// record labels and collection element values are never retained.
pub(in crate::cognition) fn structural_features(input:&Value)->BTreeSet<String>{
 let mut out=BTreeSet::new();let mut todo=vec![(Vec::<&str>::new(),input)];
 while let Some((path,node))=todo.pop(){let k=kind(node);out.insert(hash(&json!([path,"observed-role-kind",k])));
  let children:Vec<&Value>=match node{Value::Object(o)=>o.values().collect(),Value::Array(a)=>a.iter().collect(),_=>continue};
  let count=children.len();let extent=if count==0{"empty"}else if count==1{"single"}else{"multiple"};
  out.insert(hash(&json!([path,k,"cardinality-class",extent])));
  out.insert(hash(&json!([path,k,"observed-role-count",count])));
  let mut composition=BTreeMap::<&str,usize>::new();for child in &children{*composition.entry(kind(child)).or_default()+=1;}
  for (child,n) in &composition{out.insert(hash(&json!([path,k,"child-kind",child])));out.insert(hash(&json!([path,k,"child-kind-multiplicity",child,n])));}
  out.insert(hash(&json!([path,k,"anonymous-child-kind-composition",composition])));
  let mut child_path=path;child_path.push(k);for child in children{todo.push((child_path.clone(),child));}
 }out
}
/// Anonymous relation topology: equality/alias multiplicity, ordering and
/// joint row-role dependencies. Original values and field names exist only
/// during the local projection; no value digest or order magnitude escapes.
pub(in crate::cognition) fn relational_features(input:&Value)->BTreeSet<String>{
 let mut out=BTreeSet::new();let mut todo=vec![(Vec::<&str>::new(),input)];
 while let Some((path,node))=todo.pop(){let k=kind(node);let children:Vec<&Value>=match node{Value::Object(o)=>o.values().collect(),Value::Array(a)=>a.iter().collect(),_=>continue};let mut multiplicities=BTreeMap::<(&str,String),usize>::new();
  for child in &children{*multiplicities.entry((kind(child),child.to_string())).or_default()+=1;}
  let mut equality_partition=BTreeMap::<&str,Vec<usize>>::new();for ((t,_),count) in multiplicities{equality_partition.entry(t).or_default().push(count);}
  for (t,counts) in &mut equality_partition{counts.sort_unstable();out.insert(hash(&json!(["anonymous-relation/1",path,k,"identity-partition",t,counts])));out.insert(hash(&json!(["anonymous-relation/1",path,k,"has-repeated-role-value",t,counts.iter().any(|n|*n>1)])));}
  if let Value::Array(a)=node{
   // Exact integer order is not approximated by a floating conversion.
   fn exact_cmp(a:&Value,b:&Value)->Option<std::cmp::Ordering>{match(a,b){(Value::Number(x),Value::Number(y))if (x.is_i64()||x.is_u64())&&(y.is_i64()||y.is_u64())=>{let i=|n:&serde_json::Number|n.as_i64().map(i128::from).or_else(||n.as_u64().map(i128::from));Some(i(x)?.cmp(&i(y)?))},(Value::String(x),Value::String(y))=>Some(x.cmp(y)),_ if a==b=>Some(std::cmp::Ordering::Equal),_=>None}}
   let orders=a.windows(2).map(|w|exact_cmp(&w[0],&w[1])).collect::<Option<Vec<_>>>();if let Some(orders)=orders.filter(|x|!x.is_empty()){use std::cmp::Ordering::*;out.insert(hash(&json!(["anonymous-relation/1",path,k,"adjacent-order",orders.iter().all(|o|*o!=Greater),orders.iter().all(|o|*o!=Less),orders.iter().any(|o|*o==Equal)])));}
   // Across rows, compute anonymous per-column functional dependencies.
   // Field names identify current local roles only. Retained descriptors
   // are sorted structural role pairs and their actual equality relation.
   if a.len()>1&&a.iter().all(Value::is_object){let first=a[0].as_object().unwrap();let columns=first.keys().filter(|name|a.iter().all(|row|row.get(*name).is_some())).collect::<Vec<_>>();
    let mut role_values=Vec::new();for name in columns{let values=a.iter().map(|row|row.get(name).unwrap()).collect::<Vec<_>>();let types=values.iter().map(|v|kind(v)).collect::<BTreeSet<_>>();let mut groups=BTreeMap::<String,(usize,usize)>::new();let mut ids=Vec::new();for v in &values{let next=groups.len();let (id,count)=groups.entry(v.to_string()).or_insert((next,0));*count+=1;ids.push(*id);}let mut partition=groups.into_values().map(|(_,n)|n).collect::<Vec<_>>();partition.sort_unstable();role_values.push((ids,types,partition));}
    let mut dependencies=BTreeMap::<String,usize>::new();for (i,(left,lt,lp)) in role_values.iter().enumerate(){// A unique determinant has no repeated context to test; do not credit it with a vacuous relation.
     if lp.iter().all(|n|*n==1){continue;}
     for (j,(right,rt,rp)) in role_values.iter().enumerate(){if i==j{continue;}let mut functional=vec![None;lp.len()];let holds=left.iter().zip(right).all(|(&l,&r)|{if let Some(prev)=functional[l]{prev==r}else{functional[l]=Some(r);true}});let description=hash(&json!(["anonymous-relation/1",path,"row-functional-dependency",lt,rt,lp,rp,holds]));*dependencies.entry(description).or_default()+=1;}}
    for (descriptor,count) in dependencies{out.insert(hash(&json!(["anonymous-relation/1",path,"dependency-multiplicity",descriptor,count])));}
   }
  }
  let mut child_path=path;child_path.push(k);for child in children{todo.push((child_path.clone(),child));}
 }out
}
fn relational_marker()->String{hash(&json!(["anonymous-relation/1","complete-local-projection"]))}
pub(in crate::cognition) fn features(input:&Value)->BTreeSet<String>{let mut out=structural_features(input);out.extend(relational_features(input));out.insert(relational_marker());out}
#[derive(Clone)]struct Case{pin:String,source:BTreeSet<String>,root:String,carrier:String,input:String,features:BTreeSet<String>,pass:bool,witness:String}
type Literal=(String,bool);
fn satisfies(features:&BTreeSet<String>,condition:&BTreeSet<Literal>)->bool{condition.iter().all(|(feature,present)|features.contains(feature)==*present)}
fn frozen_conditions(fit:&[&Case])->BTreeSet<BTreeSet<Literal>>{
 let positive=fit.iter().filter(|r|r.pass).collect::<Vec<_>>();let negative=fit.iter().filter(|r|!r.pass).collect::<Vec<_>>();if positive.is_empty()||negative.is_empty(){return BTreeSet::new();}
 let all=fit.iter().flat_map(|r|r.features.iter().cloned()).collect::<BTreeSet<_>>();
 let mut literal_covers=BTreeMap::<Literal,BTreeSet<usize>>::new();
 for f in all{for expected in [true,false]{if !positive.iter().all(|r|r.features.contains(&f)==expected){continue;}let covers=negative.iter().enumerate().filter(|(_,r)|r.features.contains(&f)!=expected).map(|(i,_)|i).collect::<BTreeSet<_>>();if !covers.is_empty(){literal_covers.insert((f.clone(),expected),covers);}}}
 let target=(0..negative.len()).collect::<BTreeSet<_>>();let mut candidates=BTreeSet::new();
 // Each alternative starts with a distinct real positive-compatible
 // literal; greedily cover every observed contrary construction case.
 // No held case participates in this candidate inventory.
 for (seed,initial) in &literal_covers{
  let mut chosen=BTreeSet::from([seed.clone()]);let mut left=target.difference(initial).copied().collect::<BTreeSet<_>>();
  while !left.is_empty(){let Some((literal,new))=literal_covers.iter().map(|(l,c)|(l,c.intersection(&left).copied().collect::<BTreeSet<_>>())).filter(|(_,c)|!c.is_empty()).max_by(|a,b|a.1.len().cmp(&b.1.len()).then_with(||b.0.cmp(a.0)))else{break;};chosen.insert(literal.clone());left=left.difference(&new).copied().collect();}
  if left.is_empty(){// Remove redundant literals while preserving fit distinctions.
   for literal in chosen.clone(){let mut smaller=chosen.clone();smaller.remove(&literal);if !smaller.is_empty()&&negative.iter().all(|r|!satisfies(&r.features,&smaller)){chosen=smaller;}}
   candidates.insert(chosen);
  }
 }candidates
}
type Clause=BTreeSet<Literal>;
type Formula=BTreeSet<Clause>;
fn predicts(features:&BTreeSet<String>,formula:&Formula)->bool{formula.iter().any(|clause|satisfies(features,clause))}
/// Discover multiple alternate sufficient contexts where the same original
/// mechanism works; one global conjunction cannot represent disjoint
/// applicability regions. Every clause must exclude every observed negative
/// fit case and the complete disjunction must cover every positive fit case.
/// The independent source partition is never consulted here.
fn frozen_formulas(fit:&[&Case])->BTreeSet<Formula>{
 let mut out=frozen_conditions(fit).into_iter().map(|condition|BTreeSet::from([condition])).collect::<BTreeSet<_>>();
 let positives=fit.iter().filter(|x|x.pass).copied().collect::<Vec<_>>();let negatives=fit.iter().filter(|x|!x.pass).copied().collect::<Vec<_>>();if positives.is_empty()||negatives.is_empty(){return out;}
 let feature_universe=fit.iter().flat_map(|x|x.features.iter().cloned()).collect::<BTreeSet<_>>();let all_negative=(0..negatives.len()).collect::<BTreeSet<_>>();let all_positive=(0..positives.len()).collect::<BTreeSet<_>>();let mut clauses=BTreeMap::<Clause,BTreeSet<usize>>::new();
 for anchor in &positives{
  let covers=feature_universe.iter().map(|f|{let present=anchor.features.contains(f);((f.clone(),present),negatives.iter().enumerate().filter(|(_,r)|r.features.contains(f)!=present).map(|(i,_)|i).collect::<BTreeSet<_>>())}).filter(|(_,c)|!c.is_empty()).collect::<BTreeMap<_,_>>();
  let mut remaining=all_negative.clone();let mut clause=Clause::new();while !remaining.is_empty(){let Some((literal,new))=covers.iter().map(|(l,c)|(l,c.intersection(&remaining).copied().collect::<BTreeSet<_>>())).filter(|(_,c)|!c.is_empty()).max_by(|a,b|a.1.len().cmp(&b.1.len()).then_with(||b.0.cmp(a.0)))else{break;};clause.insert(literal.clone());remaining=remaining.difference(&new).copied().collect();}
  if !remaining.is_empty()||clause.is_empty(){continue;}
  for literal in clause.clone(){let mut shorter=clause.clone();shorter.remove(&literal);if !shorter.is_empty()&&negatives.iter().all(|r|!satisfies(&r.features,&shorter)){clause=shorter;}}
  let covered=positives.iter().enumerate().filter(|(_,r)|satisfies(&r.features,&clause)).map(|(i,_)|i).collect::<BTreeSet<_>>();clauses.insert(clause,covered);
 }
 // Distinct seed clauses produce alternate sufficient-context covers. A
 // formula is not qualified unless actual source-disjoint positive *and*
 // contrary outcomes agree with its full predictions.
 for (seed,coverage) in &clauses{let mut remaining=all_positive.difference(coverage).copied().collect::<BTreeSet<_>>();let mut formula=Formula::from([seed.clone()]);while !remaining.is_empty(){let Some((clause,new))=clauses.iter().map(|(c,p)|(c,p.intersection(&remaining).copied().collect::<BTreeSet<_>>())).filter(|(_,c)|!c.is_empty()).max_by(|a,b|a.1.len().cmp(&b.1.len()).then_with(||b.0.len().cmp(&a.0.len())).then_with(||b.0.cmp(a.0)))else{break;};formula.insert(clause.clone());remaining=remaining.difference(&new).copied().collect();}
  if !remaining.is_empty(){continue;}for clause in formula.clone(){let mut smaller=formula.clone();smaller.remove(&clause);if !smaller.is_empty()&&positives.iter().all(|r|predicts(&r.features,&smaller)){formula=smaller;}}out.insert(formula);
 }out
}
/// Learn independent directional laws, not a closed-world classifier.
/// A genuine failure law needs actual counterexamples; lack of support for
/// a success law is unknown, not failure. Induce minimal separating
/// conjunctions around each observation, then retain laws only where they
/// predict an independently observed result in a new source context.
fn directional_laws(fit:&[&Case])->BTreeSet<(bool,Clause)>{
 let universe=fit.iter().flat_map(|r|r.features.iter().cloned()).collect::<BTreeSet<_>>();
 let mut result=BTreeSet::new();
 for polarity in [true,false]{
  let same=fit.iter().filter(|r|r.pass==polarity).copied().collect::<Vec<_>>();
  let contrary=fit.iter().filter(|r|r.pass!=polarity).copied().collect::<Vec<_>>();
  if same.is_empty()||contrary.is_empty(){continue;}
  let target=(0..contrary.len()).collect::<BTreeSet<_>>();
  for anchor in &same{
   let choices=universe.iter().filter_map(|f|{
    let present=anchor.features.contains(f);
    let incompatible=contrary.iter().enumerate().filter(|(_,r)|r.features.contains(f)!=present).map(|(i,_)|i).collect::<BTreeSet<_>>();
    (!incompatible.is_empty()).then_some(((f.clone(),present),incompatible))
   }).collect::<BTreeMap<_,_>>();
   if choices.is_empty(){continue;}
   // Explore each distinct first separator, prioritizing shared support,
   // so one incidental feature does not monopolize all learned hypotheses.
   for (seed,coverage) in &choices{
    let mut clause=Clause::from([seed.clone()]);
    let mut remaining=target.difference(coverage).copied().collect::<BTreeSet<_>>();
    while !remaining.is_empty(){
     let Some((literal,new,_))=choices.iter().map(|(lit,cov)|{
      let added=cov.intersection(&remaining).copied().collect::<BTreeSet<_>>();
      let retained=same.iter().filter(|r|satisfies(&r.features,&clause)&&r.features.contains(&lit.0)==lit.1).count();
      (lit,added,retained)
     }).filter(|(_,added,_)|!added.is_empty()).max_by(|a,b|a.1.len().cmp(&b.1.len()).then(a.2.cmp(&b.2)).then_with(||b.0.cmp(a.0)))else{break;};
     clause.insert(literal.clone());remaining=remaining.difference(&new).copied().collect();
    }
    if !remaining.is_empty(){continue;}
    for literal in clause.clone(){let mut shorter=clause.clone();shorter.remove(&literal);if !shorter.is_empty()&&contrary.iter().all(|r|!satisfies(&r.features,&shorter)){clause=shorter;}}
    if !clause.is_empty(){result.insert((polarity,clause));}
   }
  }
 }
 // Remove subsumed rules with the same consequence. No source-specific
 // example values or observations are carried into executable hypotheses.
 let all=result.clone();
 result.retain(|(direction,clause)|!all.iter().any(|(d,other)|d==direction&&other.len()<clause.len()&&other.is_subset(clause)));
 result
}
fn validate_directional_laws(laws:&BTreeSet<(bool,Clause)>,fit:&[&Case],held:&[&Case])->(Vec<Value>,Vec<String>){
 let mut accepted=Vec::new();let mut rejected=Vec::new();
 for (direction,clause) in laws{
  let matching_fit=fit.iter().filter(|r|satisfies(&r.features,clause)).collect::<Vec<_>>();
  let matching_held=held.iter().filter(|r|satisfies(&r.features,clause)).collect::<Vec<_>>();
  // Independent corroboration and independent contrasting observations
  // are required. A law can abstain on unlike contexts while any actual
  // contrary prediction invalidates it.
  let passed=!matching_fit.is_empty()&&!matching_held.is_empty()&&matching_fit.iter().all(|r|r.pass==*direction)&&matching_held.iter().all(|r|r.pass==*direction)&&held.iter().any(|r|r.pass!=*direction&&!satisfies(&r.features,clause));
  let receipt=json!({"actualDirectionalOutcome":direction,"actualAnonymousSufficientCondition":clause,"actualCoveredFitCasePins":matching_fit.iter().map(|r|&r.pin).collect::<Vec<_>>(),"actualCoveredIndependentCasePins":matching_held.iter().map(|r|&r.pin).collect::<Vec<_>>(),"actualIndependentDirectionalEvaluationDigest":hash(&json!(held.iter().map(|r|json!([r.pin,r.carrier,satisfies(&r.features,clause).then_some(*direction),r.pass])).collect::<Vec<_>>())),"actualAllCoveredIndependentPredictionsMatched":passed,"uncoveredCasesAreUnknown":true});
  if passed{accepted.push(receipt);}else{rejected.push(hash(&receipt));}
 }
 (accepted,rejected)
}
pub(in crate::cognition) fn learn(rows:&[Value])->Vec<Value>{learn_kind(rows,false)}
pub(in crate::cognition) fn learn_macro_carrier_associations(rows:&[Value])->Vec<Value>{learn_kind(rows,true)}
fn learn_kind(rows:&[Value],macro_carrier:bool)->Vec<Value>{
 let mut by_artifact=BTreeMap::<(String,bool),BTreeMap<String,Case>>::new();let mut conflicts=BTreeMap::<(String,bool),BTreeSet<String>>::new();
 for w in rows{
  if w["kind"]!=(if macro_carrier{"native-abstract-production-carrier-outcome"}else{"native-executable-outcome"})||w["independentQualificationEstablished"]!=true||w["historicalValuesRetained"]!=false||w["externalEffectsAuthorized"]!=false{continue;}
  let Some(artifact)=w["artifactIdentity"].as_str().filter(|x|hex(x))else{continue;};let Some(witness)=w["experienceId"].as_str().filter(|x|hex(x))else{continue;};
  let mut witness_body=w.clone();let Some(seal)=witness_body.as_object_mut().and_then(|o|o.remove("witnessDigest"))else{continue;};if seal!=hash(&witness_body){continue;}
  let e=&w["originalEvidenceReceipt"];let fit=strings(&e["constructionContentPins"]);let held=strings(&e["independentHeldContentPins"]);
  if macro_carrier&&(e["actualCarrierAssociationEvidenceOnly"]!=true||e["standaloneMacroCausalAttributionEstablished"]!=false||!e["actualCarrierWholeProgramDigest"].as_str().is_some_and(hex)||!e["actualAbstractProductionOutcomeStudyDigest"].as_str().is_some_and(hex)||!e["actualSelectedAbstractProductionCarrierComparisonDigest"].as_str().is_some_and(hex)){continue;}
  for row in e["actualCompactIndependentExecutableCaseComparisons"].as_array().into_iter().flatten(){
   let Some((pin,source,pass))=super::executable_case_identity::verified_pin(row,&fit,&held)else{continue;};let structure=&row["actualAnonymousInputStructuralFeatures"];let features=strings(structure);if features.is_empty()||structure.as_array().is_none_or(|a|a.len()!=features.len())||row["actualAnonymousInputStructuralFeatureDigest"]!=hash(&json!(features)){continue;}
   let b=&row["actualExactIndependentExecutableCase"]["body"];let Some(root)=b["originalIndependentSource"]["sourceRoot"].as_str()else{continue;};let Some(input)=b["actualSelectedOriginalInputDigest"].as_str().filter(|x|hex(x))else{continue;};
   let Some(carrier)=row["actualEvaluatedProgramDigest"].as_str().filter(|x|hex(x))else{continue;};if macro_carrier&&e["actualCarrierWholeProgramDigest"]!=carrier{continue;}
   let key=if macro_carrier{hash(&json!([carrier,pin]))}else{pin.clone()};
   let case=Case{pin,source,root:root.into(),carrier:carrier.into(),input:input.into(),features,pass,witness:witness.into()};let vocabulary=(artifact.to_owned(),case.features.contains(&relational_marker()));let cases=by_artifact.entry(vocabulary.clone()).or_default();
   if cases.get(&key).is_some_and(|p|p.pass!=pass||p.features!=case.features){conflicts.entry(vocabulary).or_default().insert(key);continue;}cases.entry(key).or_insert(case);
  }
 }
 let mut models=Vec::new();for((artifact,relational),mut cases)in by_artifact{
  if let Some(bad)=conflicts.get(&(artifact.clone(),relational)){cases.retain(|p,_|!bad.contains(p));}
  let roots=cases.values().map(|r|if macro_carrier{r.carrier.clone()}else{r.root.clone()}).collect::<BTreeSet<_>>();
  if roots.len()<2{continue;}
  // Exact source identities, not observed outcomes, determine the fixed
  // fit/held split. Overlapping original input or source content excludes
  // the affected held scope rather than manufacturing independence.
  let split=roots.iter().enumerate().filter(|(i,_)|i%2==0).map(|(_,r)|r.clone()).collect::<BTreeSet<_>>();
  let fit=cases.values().filter(|r|split.contains(if macro_carrier{&r.carrier}else{&r.root})).collect::<Vec<_>>();let fit_sources=fit.iter().flat_map(|r|r.source.iter().cloned()).collect::<BTreeSet<_>>();let fit_inputs=fit.iter().map(|r|r.input.clone()).collect::<BTreeSet<_>>();
  let held=cases.values().filter(|r|!split.contains(if macro_carrier{&r.carrier}else{&r.root})&&r.source.is_disjoint(&fit_sources)&&!fit_inputs.contains(&r.input)).collect::<Vec<_>>();
  if !fit.iter().any(|r|r.pass)||!fit.iter().any(|r|!r.pass)||!held.iter().any(|r|r.pass)||!held.iter().any(|r|!r.pass){continue;}
  let candidate_set=frozen_formulas(&fit);let directional=directional_laws(&fit);if candidate_set.is_empty()&&directional.is_empty(){continue;}let frozen=hash(&json!(candidate_set));let frozen_directional=hash(&json!(directional));
  let held_sources=held.iter().flat_map(|r|r.source.iter().cloned()).collect::<BTreeSet<_>>();let mut qualified=Vec::new();let mut negative=Vec::new();
  for candidates in &candidate_set{let outcomes=held.iter().map(|r|json!({"actualOriginalCasePin":r.pin,"actualWholeCarrierProgramDigest":r.carrier,"actualFrozenApplicabilityPrediction":predicts(&r.features,candidates),"actualOriginalCompleteNativeOutcomeMatched":r.pass})).collect::<Vec<_>>();
   let matched=held.iter().all(|r|predicts(&r.features,candidates)==r.pass);let receipt=json!({"actualAnonymousStructuralConditionClauses":candidates,"actualAnonymousStructuralConditions":if candidates.len()==1{candidates.first().map(|clause|json!(clause)).unwrap_or(Value::Null)}else{Value::Null},"actualIndependentApplicabilityAssessmentDigest":hash(&json!(outcomes)),"actualIndependentApplicabilityComparisonCount":outcomes.len(),"actualAllIndependentScopePredictionsMatched":matched});
   if matched{qualified.push(receipt);}else{negative.push(hash(&receipt));}
  }
  let (qualified_directional,rejected_directional)=validate_directional_laws(&directional,&fit,&held);if qualified.is_empty()&&qualified_directional.is_empty(){continue;}
  let mut body=json!({"schema":if macro_carrier{"asterion.control.independently-compared-abstract-production-carrier-applicability/1"}else{"asterion.control.independently-qualified-native-structural-applicability/1"},"artifactIdentity":artifact,"actualFrozenCandidateSetDigest":frozen,"actualFitCasePins":fit.iter().map(|r|&r.pin).collect::<Vec<_>>(),"actualHeldCasePins":held.iter().map(|r|&r.pin).collect::<Vec<_>>(),"actualFitSourceContentPins":fit_sources,"actualIndependentHeldSourceContentPins":held_sources,"actualSourceAndExactInputDisjoint":true,"actualOriginalWorkWitnessIds":fit.iter().chain(held.iter()).map(|r|&r.witness).collect::<BTreeSet<_>>(),"actualQualifiedApplicabilityAlternatives":qualified,"actualRejectedCandidateReceiptDigests":negative,"actualAnonymousRelationalProjectionRequired":relational,"conditionalHistoricalApplicabilityOnly":true,"historicalValuesRetained":false,"currentOutcomeEstablished":false,"externalEffectsAuthorized":false});
  body["actualFrozenDirectionalLawSetDigest"]=json!(frozen_directional);body["actualQualifiedDirectionalLaws"]=json!(qualified_directional);body["actualRejectedDirectionalLawDigests"]=json!(rejected_directional);
  if macro_carrier{body["actualFitCarrierProgramDigests"]=json!(fit.iter().map(|r|&r.carrier).collect::<BTreeSet<_>>());body["actualIndependentHeldCarrierProgramDigests"]=json!(held.iter().map(|r|&r.carrier).collect::<BTreeSet<_>>());body["actualFitCarrierCaseIdentities"]=json!(fit.iter().map(|r|json!([r.carrier,r.pin])).collect::<Vec<_>>());body["actualHeldCarrierCaseIdentities"]=json!(held.iter().map(|r|json!([r.carrier,r.pin])).collect::<Vec<_>>());body["sourceIndependentCarrierContextAssociationOnly"]=json!(true);body["standaloneMacroCausalAttributionEstablished"]=json!(false);}
  models.push(json!({"digest":hash(&body),"body":body}));
 }models
}
/// Transport completeness for carrier-context evidence, distinct from
/// independently qualified executable substitution or macro causation.
pub(in crate::cognition) fn macro_case_coverage_components(rows:&[Value])->BTreeSet<String>{
 let mut inventory=BTreeSet::new();for w in rows{if w["kind"]!="native-abstract-production-carrier-outcome"||w["independentQualificationEstablished"]!=true||w["externalEffectsAuthorized"]!=false||w["historicalValuesRetained"]!=false{continue;}let e=&w["originalEvidenceReceipt"];if e["actualCarrierAssociationEvidenceOnly"]!=true||e["standaloneMacroCausalAttributionEstablished"]!=false{continue;}
  let Some(id)=w["artifactIdentity"].as_str().filter(|x|hex(x))else{continue;};let Some(carrier)=e["actualCarrierWholeProgramDigest"].as_str().filter(|x|hex(x))else{continue;};let fit=strings(&e["constructionContentPins"]);let held=strings(&e["independentHeldContentPins"]);
  for row in e["actualCompactIndependentExecutableCaseComparisons"].as_array().into_iter().flatten(){if row["actualEvaluatedProgramDigest"]!=carrier{continue;}if let Some((pin,source,passed))=super::executable_case_identity::verified_pin(row,&fit,&held){inventory.insert(hash(&json!([id,carrier,pin,source,passed,row["actualAnonymousInputStructuralFeatureDigest"]])));}}
 }inventory
}
pub(in crate::cognition) fn macro_case_coverage_pin(rows:&[Value])->String{hash(&json!(macro_case_coverage_components(rows)))}
/// Return source-qualified applicability only when every admitted alternative
/// agrees on every current construction input. Unresolved/boundary structure
/// never blocks exploration, guesses an outcome, or changes authorization.
pub(in crate::cognition) fn disposition(models:&Value,artifact:&str,current:&[BTreeSet<String>])->Option<bool>{disposition_kind(models,artifact,current,false)}
pub(in crate::cognition) fn macro_carrier_disposition(models:&Value,artifact:&str,current:&[BTreeSet<String>])->Option<bool>{disposition_kind(models,artifact,current,true)}
fn disposition_kind(models:&Value,artifact:&str,current:&[BTreeSet<String>],macro_carrier:bool)->Option<bool>{
 if current.is_empty(){return None;}let mut outcomes=vec![BTreeSet::new();current.len()];
 for model in models.as_array().into_iter().flatten(){let b=&model["body"];if b["artifactIdentity"]!=artifact||model["digest"]!=hash(b)||b["schema"]!=(if macro_carrier{"asterion.control.independently-compared-abstract-production-carrier-applicability/1"}else{"asterion.control.independently-qualified-native-structural-applicability/1"})||b["actualSourceAndExactInputDisjoint"]!=true||macro_carrier&&(b["sourceIndependentCarrierContextAssociationOnly"]!=true||b["standaloneMacroCausalAttributionEstablished"]!=false)||b["externalEffectsAuthorized"]!=false{continue;}
  if b["actualAnonymousRelationalProjectionRequired"]==true&&current.iter().any(|f|!f.contains(&relational_marker())){continue;}
  for alternative in b["actualQualifiedApplicabilityAlternatives"].as_array().into_iter().flatten(){if alternative["actualAllIndependentScopePredictionsMatched"]!=true{continue;}let formula=if alternative["actualAnonymousStructuralConditionClauses"].is_array(){serde_json::from_value::<Formula>(alternative["actualAnonymousStructuralConditionClauses"].clone()).ok()}else{serde_json::from_value::<Clause>(alternative["actualAnonymousStructuralConditions"].clone()).ok().map(|clause|Formula::from([clause]))};let Some(formula)=formula.filter(|f|!f.is_empty()&&f.iter().all(|clause|!clause.is_empty()))else{continue;};for (i,features) in current.iter().enumerate(){outcomes[i].insert(predicts(features,&formula));}}
  for law in b["actualQualifiedDirectionalLaws"].as_array().into_iter().flatten(){if law["actualAllCoveredIndependentPredictionsMatched"]!=true||law["uncoveredCasesAreUnknown"]!=true{continue;}let Some(direction)=law["actualDirectionalOutcome"].as_bool()else{continue;};let Ok(clause)=serde_json::from_value::<Clause>(law["actualAnonymousSufficientCondition"].clone())else{continue;};if clause.is_empty(){continue;}for (i,features) in current.iter().enumerate(){if satisfies(features,&clause){outcomes[i].insert(direction);}}}
 }
 let mut consensus=BTreeSet::new();for predictions in outcomes{if predictions.len()!=1{return None;}consensus.extend(predictions);}if consensus.len()==1{consensus.first().copied()}else{None}
}
/// For choosing between otherwise equivalent current algorithms require
/// an actual independently corroborated directional law on the present
/// input, not a closed-world complement of a positive classifier. A novel
/// structure outside any learned region is unknown, not a proven failure.
pub(in crate::cognition) fn strategy_disposition(models:&Value,artifact:&str,current:&BTreeSet<String>)->Option<bool>{
 let predicted=disposition(models,artifact,&[current.clone()])?;
 let mut supported=BTreeSet::new();
 for model in models.as_array().into_iter().flatten(){
  let b=&model["body"];if b["artifactIdentity"]!=artifact||model["digest"]!=hash(b)||b["schema"]!="asterion.control.independently-qualified-native-structural-applicability/1"||b["actualSourceAndExactInputDisjoint"]!=true||b["externalEffectsAuthorized"]!=false{continue;}
  if b["actualAnonymousRelationalProjectionRequired"]==true&&!current.contains(&relational_marker()){continue;}
  for law in b["actualQualifiedDirectionalLaws"].as_array().into_iter().flatten(){
   if law["actualAllCoveredIndependentPredictionsMatched"]!=true||law["uncoveredCasesAreUnknown"]!=true||law["actualCoveredIndependentCasePins"].as_array().is_none_or(Vec::is_empty){continue;}
   let Some(direction)=law["actualDirectionalOutcome"].as_bool()else{continue;};
   let Ok(clause)=serde_json::from_value::<Clause>(law["actualAnonymousSufficientCondition"].clone())else{continue;};
   if !clause.is_empty()&&satisfies(current,&clause){supported.insert(direction);}
  }
 }
 (supported.len()==1&&supported.contains(&predicted)).then_some(predicted)
}
