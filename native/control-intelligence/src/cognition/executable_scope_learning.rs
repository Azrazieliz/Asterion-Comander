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
pub(in crate::cognition) fn features(input:&Value)->BTreeSet<String>{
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
pub(in crate::cognition) fn learn(rows:&[Value])->Vec<Value>{learn_kind(rows,false)}
pub(in crate::cognition) fn learn_macro_carrier_associations(rows:&[Value])->Vec<Value>{learn_kind(rows,true)}
fn learn_kind(rows:&[Value],macro_carrier:bool)->Vec<Value>{
 let mut by_artifact=BTreeMap::<String,BTreeMap<String,Case>>::new();let mut conflicts=BTreeMap::<String,BTreeSet<String>>::new();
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
   let case=Case{pin,source,root:root.into(),carrier:carrier.into(),input:input.into(),features,pass,witness:witness.into()};let cases=by_artifact.entry(artifact.into()).or_default();
   if cases.get(&key).is_some_and(|p|p.pass!=pass||p.features!=case.features){conflicts.entry(artifact.into()).or_default().insert(key);continue;}cases.entry(key).or_insert(case);
  }
 }
 let mut models=Vec::new();for(artifact,mut cases)in by_artifact{
  if let Some(bad)=conflicts.get(&artifact){cases.retain(|p,_|!bad.contains(p));}
  let roots=cases.values().map(|r|if macro_carrier{r.carrier.clone()}else{r.root.clone()}).collect::<BTreeSet<_>>();
  if roots.len()<2{continue;}
  // Exact source identities, not observed outcomes, determine the fixed
  // fit/held split. Overlapping original input or source content excludes
  // the affected held scope rather than manufacturing independence.
  let split=roots.iter().enumerate().filter(|(i,_)|i%2==0).map(|(_,r)|r.clone()).collect::<BTreeSet<_>>();
  let fit=cases.values().filter(|r|split.contains(if macro_carrier{&r.carrier}else{&r.root})).collect::<Vec<_>>();let fit_sources=fit.iter().flat_map(|r|r.source.iter().cloned()).collect::<BTreeSet<_>>();let fit_inputs=fit.iter().map(|r|r.input.clone()).collect::<BTreeSet<_>>();
  let held=cases.values().filter(|r|!split.contains(if macro_carrier{&r.carrier}else{&r.root})&&r.source.is_disjoint(&fit_sources)&&!fit_inputs.contains(&r.input)).collect::<Vec<_>>();
  if !fit.iter().any(|r|r.pass)||!fit.iter().any(|r|!r.pass)||!held.iter().any(|r|r.pass)||!held.iter().any(|r|!r.pass){continue;}
  let candidate_set=frozen_conditions(&fit);if candidate_set.is_empty(){continue;}let frozen=hash(&json!(candidate_set));
  let held_sources=held.iter().flat_map(|r|r.source.iter().cloned()).collect::<BTreeSet<_>>();let mut qualified=Vec::new();let mut negative=Vec::new();
  for candidates in &candidate_set{let outcomes=held.iter().map(|r|json!({"actualOriginalCasePin":r.pin,"actualWholeCarrierProgramDigest":r.carrier,"actualFrozenApplicabilityPrediction":satisfies(&r.features,candidates),"actualOriginalCompleteNativeOutcomeMatched":r.pass})).collect::<Vec<_>>();
   let matched=held.iter().all(|r|satisfies(&r.features,candidates)==r.pass);let receipt=json!({"actualAnonymousStructuralConditions":candidates,"actualIndependentApplicabilityAssessmentDigest":hash(&json!(outcomes)),"actualIndependentApplicabilityComparisonCount":outcomes.len(),"actualAllIndependentScopePredictionsMatched":matched});
   if matched{qualified.push(receipt);}else{negative.push(hash(&receipt));}
  }
  if qualified.is_empty(){continue;}
  let mut body=json!({"schema":if macro_carrier{"asterion.control.independently-compared-abstract-production-carrier-applicability/1"}else{"asterion.control.independently-qualified-native-structural-applicability/1"},"artifactIdentity":artifact,"actualFrozenCandidateSetDigest":frozen,"actualFitCasePins":fit.iter().map(|r|&r.pin).collect::<Vec<_>>(),"actualHeldCasePins":held.iter().map(|r|&r.pin).collect::<Vec<_>>(),"actualFitSourceContentPins":fit_sources,"actualIndependentHeldSourceContentPins":held_sources,"actualSourceAndExactInputDisjoint":true,"actualOriginalWorkWitnessIds":fit.iter().chain(held.iter()).map(|r|&r.witness).collect::<BTreeSet<_>>(),"actualQualifiedApplicabilityAlternatives":qualified,"actualRejectedCandidateReceiptDigests":negative,"conditionalHistoricalApplicabilityOnly":true,"historicalValuesRetained":false,"currentOutcomeEstablished":false,"externalEffectsAuthorized":false});
  if macro_carrier{body["actualFitCarrierProgramDigests"]=json!(fit.iter().map(|r|&r.carrier).collect::<BTreeSet<_>>());body["actualIndependentHeldCarrierProgramDigests"]=json!(held.iter().map(|r|&r.carrier).collect::<BTreeSet<_>>());body["actualFitCarrierCaseIdentities"]=json!(fit.iter().map(|r|json!([r.carrier,r.pin])).collect::<Vec<_>>());body["actualHeldCarrierCaseIdentities"]=json!(held.iter().map(|r|json!([r.carrier,r.pin])).collect::<Vec<_>>());body["sourceIndependentCarrierContextAssociationOnly"]=json!(true);body["standaloneMacroCausalAttributionEstablished"]=json!(false);}
  models.push(json!({"digest":hash(&body),"body":body}));
 }models
}
/// Transport completeness for carrier-context evidence, distinct from
/// independently qualified executable substitution or macro causation.
pub(in crate::cognition) fn macro_case_coverage_pin(rows:&[Value])->String{
 let mut inventory=BTreeSet::new();for w in rows{if w["kind"]!="native-abstract-production-carrier-outcome"||w["independentQualificationEstablished"]!=true||w["externalEffectsAuthorized"]!=false||w["historicalValuesRetained"]!=false{continue;}let e=&w["originalEvidenceReceipt"];if e["actualCarrierAssociationEvidenceOnly"]!=true||e["standaloneMacroCausalAttributionEstablished"]!=false{continue;}
  let Some(id)=w["artifactIdentity"].as_str().filter(|x|hex(x))else{continue;};let Some(carrier)=e["actualCarrierWholeProgramDigest"].as_str().filter(|x|hex(x))else{continue;};let fit=strings(&e["constructionContentPins"]);let held=strings(&e["independentHeldContentPins"]);
  for row in e["actualCompactIndependentExecutableCaseComparisons"].as_array().into_iter().flatten(){if row["actualEvaluatedProgramDigest"]!=carrier{continue;}if let Some((pin,source,passed))=super::executable_case_identity::verified_pin(row,&fit,&held){inventory.insert(hash(&json!([id,carrier,pin,source,passed,row["actualAnonymousInputStructuralFeatureDigest"]])));}}
 }hash(&json!(inventory))
}
/// Return source-qualified applicability only when every admitted alternative
/// agrees on every current construction input. Unresolved/boundary structure
/// never blocks exploration, guesses an outcome, or changes authorization.
pub(in crate::cognition) fn disposition(models:&Value,artifact:&str,current:&[BTreeSet<String>])->Option<bool>{disposition_kind(models,artifact,current,false)}
pub(in crate::cognition) fn macro_carrier_disposition(models:&Value,artifact:&str,current:&[BTreeSet<String>])->Option<bool>{disposition_kind(models,artifact,current,true)}
fn disposition_kind(models:&Value,artifact:&str,current:&[BTreeSet<String>],macro_carrier:bool)->Option<bool>{
 if current.is_empty(){return None;}let mut outcomes=BTreeSet::new();
 for model in models.as_array().into_iter().flatten(){let b=&model["body"];if b["artifactIdentity"]!=artifact||model["digest"]!=hash(b)||b["schema"]!=(if macro_carrier{"asterion.control.independently-compared-abstract-production-carrier-applicability/1"}else{"asterion.control.independently-qualified-native-structural-applicability/1"})||b["actualSourceAndExactInputDisjoint"]!=true||macro_carrier&&(b["sourceIndependentCarrierContextAssociationOnly"]!=true||b["standaloneMacroCausalAttributionEstablished"]!=false)||b["externalEffectsAuthorized"]!=false{continue;}
  for alternative in b["actualQualifiedApplicabilityAlternatives"].as_array().into_iter().flatten(){if alternative["actualAllIndependentScopePredictionsMatched"]!=true{continue;}let Ok(condition)=serde_json::from_value::<BTreeSet<Literal>>(alternative["actualAnonymousStructuralConditions"].clone())else{continue;};if condition.is_empty(){continue;}for features in current{outcomes.insert(satisfies(features,&condition));}}
 }
 if outcomes.len()==1{outcomes.first().copied()}else{None}
}
