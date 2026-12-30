//! Bridge ordinary source-learned concept definitions into the common
//! experience graph. Reopen original independent class observations and
//! replay the actual native conditional relation against their original
//! source-local inputs. The learner's own status is never the outcome.
//! This is an ordinary retained conversation/project source lease, not a
//! host-reviewed Work certificate or a globally activated rule.
use super::*;
#[path="ordinary_concept_experience/conditional_mechanism.rs"] mod conditional_mechanism;
use conditional_mechanism::{Mechanism,Prediction};
type R<T>=Result<T,String>;
pub(super) const KIND:&str="native-ordinary-source-conditional-concept";
pub(super) const STATE:&str="independently-observed-source-bound-dialogue-rule";
pub(super) const COUNTER:&str="independently-observed-source-bound-dialogue-counterexample";
pub(super) const PAIRED:&str="native-ordinary-source-conditional-comparison";
pub(super) const REPLAYED:&str="historically-replayed-source-bound-dialogue-rule";
pub(super) const COMPARED:&str="independently-compared-source-bound-dialogue-rule";
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn seal_progress(body:Value)->Value{json!({"body":body,"digest":hash(&body)})}
fn open_progress(v:&Value,scope:&str)->Value{
 if v["digest"]==hash(&v["body"])&&v["body"]["actualExactReplayScope"]==scope{v["body"].clone()}else{Value::Null}
}

fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn witness(f:&Fact)->Value{json!({"fact":f.id,"atom":f.atom,"sources":f.sources,"epistemic":f.epistemic,"valid":f.valid})}
fn witness_pin(f:&Fact)->R<String>{digest("control.original-concept-source-fact",&witness(f))}
fn original(f:&Fact,s:&Interaction)->bool{matches!(f.epistemic,Epistemic::Observed|Epistemic::Trusted)&&f.valid.contains(s.time)&&!f.sources.is_empty()}
fn records<'a>(s:&'a Interaction)->impl Iterator<Item=(&'a str,&'a Value)>+'a{
 let project=super::super::meaning_context::project_identity(s);
 s.discourse["nativeConceptHypotheses"].as_object().into_iter().flatten().filter_map(move |(key,r)|{
  (r["schema"]=="asterion.control.native-concept-induction/1"&&r["actualConceptProjectIdentity"]==json!(project)&&
   r["conceptSource"].as_str().is_some_and(registered_utterance)&&r["actualFitCandidateSearchComplete"]==true).then_some((key.as_str(),r))
 })
}
fn frozen_candidate(h:&Value)->bool{
 (h["baseStatus"]=="source-disjoint-validated-concept-hypothesis"||h["status"]=="source-disjoint-validated-concept-hypothesis")&&
 (h["actualSharedRoleStructureLearnedByAntiUnification"]==true||conditional_mechanism::disjunctive(h)&&h["actualAllAlternativeClausesIndependentlyWitnessed"]==true)&&h["actualFitCandidateNotSelectedUsingHeldout"]==true&&h["ruleActivated"]==false
}
fn candidate(h:&Value)->bool{
 frozen_candidate(h)&&h["status"]=="source-disjoint-validated-concept-hypothesis"&&
 h["feedback"].as_array().is_none_or(|a|!a.iter().any(|r|matches!(r["status"].as_str(),Some("positive-example-refutes-definition"|"negative-example-refutes-definition"))))
}
fn basis(key:&str,r:&Value,h:&Value)->String{
 let mut original=json!([key,r["conceptSource"],r["actualConceptProjectIdentity"],r["actualOriginalRelationalSourceContextPin"],r["actualSourceConnectedPartition"],r["actualFitPositiveEntityLabels"],r["actualFitNegativeEntityLabels"],r["actualHeldoutPositiveEntityLabels"],r["actualHeldoutNegativeEntityLabels"],h["hypothesizedDefinition"],h["fitSourceRoots"],h["heldoutSourceRoots"],h["actualFrozenFitOnlyDefinitionDigest"],h["actualOriginalSourceWitnessPins"]]);if conditional_mechanism::disjunctive(h){original.as_array_mut().unwrap().push(json!([r["actualOriginalContentPartitionPins"],h["actualFitExclusiveAlternativeSourceGroups"],h["actualHeldExclusiveAlternativeSourceGroups"]]));}hash(&original)
}
struct Sources<'a>{facts:BTreeMap<&'a str,&'a Fact>,native_current:BTreeMap<&'a str,&'a Fact>,pins:BTreeMap<String,BTreeSet<String>>}
impl<'a> Sources<'a>{
 fn new(s:&'a Interaction)->R<Self>{
  let mut pins=BTreeMap::<String,BTreeSet<String>>::new();
  // Only actual verified current/retained canonical source pins carry
  // content identity. A syntactically valid utterance id alone does not.
  for graph in super::super::meaning_context::retained(s)?.into_iter(){
   for pin in graph.sources.values(){if registered_utterance(&pin.root)&&pin.sha256_kind.as_deref()!=Some("original-utterance-bytes"){continue;}if let Some(sha)=pin.sha256.as_deref().filter(|v|hex(v)){pins.entry(pin.root.clone()).or_default().insert(sha.into());}}
  }
  if registered_utterance(&s.source){pins.entry(s.source.clone()).or_default().insert(asterion_store::persistence::hash(s.text.as_bytes()));}
  let needs_reviewed=records(s).flat_map(|(_,r)|r["hypotheses"].as_array().into_iter().flatten().filter(|h|frozen_candidate(h))).any(|h|strings(&h["fitSourceRoots"]).union(&strings(&h["heldoutSourceRoots"])).any(|p|!registered_utterance(p)));
  let (observed,docs)=if needs_reviewed{let (observed,_)=s.evidence.goal_workflow_sources()?;(observed,s.evidence.explanatory_documents()?)}else{(Value::Null,Value::Null)};
  for row in observed.as_array().into_iter().flatten().chain(docs.as_array().into_iter().flatten()){
   if let(Some(root),Some(sha))=(row["sourceId"].as_str(),row["sourceSha256"].as_str().filter(|v|hex(v))){
    let into=pins.entry(root.into()).or_default();into.insert(sha.into());into.extend(strings(&row["originalIndependentWitnessSha256s"]).into_iter().filter(|p|hex(p)));
   }
  }
  let live=s.evidence.roots().collect::<BTreeSet<_>>();
  // A stale reviewed root in an older meaning graph cannot reopen its
  // current external source lease. Ordinary history roots remain local.
  pins.retain(|root,_|registered_utterance(root)||live.contains(root.as_str()));
  Ok(Self{facts:s.knowledge.bases.iter().filter(|f|original(f,s)).map(|f|(f.id.as_str(),f)).collect(),
   native_current:s.knowledge.bases.iter().filter(|f|!f.epistemic.conditional()&&f.valid.contains(s.time)).map(|f|(f.id.as_str(),f)).collect(),pins})
 }
 fn context_current(&self,r:&Value,h:&Value)->R<bool>{
  let roots=strings(&h["fitSourceRoots"]).union(&strings(&h["heldoutSourceRoots"])).cloned().collect::<BTreeSet<_>>();
  if conditional_mechanism::disjunctive(h){
   let Some(original)=r["actualOriginalContentPartitionPins"].as_object()else{return Ok(false);};let mut fit=BTreeSet::<String>::new();let mut held=BTreeSet::<String>::new();for (source_roots,into)in [(&h["fitSourceRoots"],&mut fit),(&h["heldoutSourceRoots"],&mut held)]{for root in source_roots.as_array().into_iter().flatten().filter_map(Value::as_str){let Some(now)=self.pins.get(root)else{return Ok(false);};let Some(before)=original.get(root)else{return Ok(false);};let before=strings(before);if before.is_empty()||!before.is_subset(now){return Ok(false);}into.extend(now.iter().cloned());}}
   if fit.is_empty()||held.is_empty()||!fit.is_disjoint(&held){return Ok(false);}
  }else{
   let Some(expected)=r["actualOriginalRelationalSourceContextPin"].as_str().filter(|p|hex(p))else{return Ok(false);};
   let mut exact=BTreeMap::new();for(&id,f)in &self.native_current{if f.sources.iter().any(|r|roots.contains(r)){exact.insert(id,witness_pin(f)?);}}
   if digest("control.relational-concept-complete-original-source-context",&json!([roots,exact]))?!=expected{return Ok(false);}
  }
  let Some(pins)=h["actualOriginalSourceWitnessPins"].as_object().filter(|m|!m.is_empty())else{return Ok(false);};
  for(id,w)in pins{let Some(f)=self.facts.get(id.as_str())else{return Ok(false);};if w.as_str()!=Some(witness_pin(f)?.as_str()){return Ok(false);}}
  Ok(true)
 }
 fn source_identities(&self,roots:&BTreeSet<String>,partition:&str)->R<Option<(Vec<Value>,BTreeSet<String>)>>{
  let mut result=Vec::new();let mut content=BTreeSet::new();
  for root in roots{
   let Some(pins)=self.pins.get(root).filter(|p|!p.is_empty())else{return Ok(None);};
   let facts=self.facts.values().filter(|f|f.sources.contains(root)).map(|f|witness_pin(f)).collect::<R<BTreeSet<_>>>()?;
   if facts.is_empty(){return Ok(None);}
   let scope=hash(&json!([root,pins,facts]));
   let mut upstream=pins.clone();upstream.extend(facts);upstream.insert(scope.clone());content.extend(upstream.iter().cloned());
   result.push(json!({"sourceRoot":root,"sourceSha256":pins.first(),"sourceScopeDigest":scope,"partition":partition,"originalIndependentWitnessSha256s":upstream,"actualOriginalSemanticObservationScope":true,"actualOriginalSourceBytesFromCanonicalPin":true}));
  }Ok(Some((result,content)))
 }
}
fn legacy_rule_for(r:&Value,h:&Value)->R<Option<Rule>>{
 if !frozen_candidate(h){return Ok(None);}
 let fit=strings(&h["fitSourceRoots"]);let held=strings(&h["heldoutSourceRoots"]);
 if fit.is_empty()||held.is_empty()||!fit.is_disjoint(&held){return Ok(None);}
 let premises:Vec<Atom>=decode(&h["hypothesizedDefinition"]["premises"],"original learned relational premises")?;
 let conclusion:Atom=decode(&h["hypothesizedDefinition"]["conclusion"],"original learned relational conclusion")?;
 if premises.is_empty()||conclusion.predicate!="be"||conclusion.negative||conclusion.arguments!=vec![json!({"var":"entity"}),r["class"].clone()]||
    h["hypothesizedDefinition"]["epistemic"]!="hypothesis"{return Ok(None);}
 let pin=digest("control.fit-only-source-concept-definition",&json!([r["class"],premises,fit,r["actualFitPositiveEntityLabels"],r["actualFitNegativeEntityLabels"]]))?;
 if h["actualFrozenFitOnlyDefinitionDigest"]!=pin{return Ok(None);}
 let id=hash(&json!([premises,conclusion]));let rule=Rule{id:format!("ordinary-source-concept:{id}"),premises,conclusion,sources:fit.union(&held).cloned().collect(),epistemic:Epistemic::Hypothesis};
 if semantic::validate_rule(&rule).is_err(){return Ok(None);}Ok(Some(rule))
}
#[derive(Clone)]
struct Case{atom:Atom,expected:bool,roots:BTreeSet<String>,facts:Vec<Atom>,input_pin:String,label_pin:String,exact:Value,content:BTreeSet<String>}
fn exact_case(sources:&Sources<'_>,atom:Atom,expected:bool,roots:BTreeSet<String>,facts:Vec<Atom>,labels:Vec<String>)->R<Option<Case>>{
 let Some((_,content))=sources.source_identities(&roots,"held")?else{return Ok(None);};
 let input_pin=semantic::original_relational_input_pin(&facts)?;let label_pin=hash(&json!(labels));
 let actual=facts.iter().map(Atom::key).collect::<BTreeSet<_>>();
 let mut input_witnesses=BTreeMap::new();for f in sources.facts.values().filter(|f|f.sources.iter().all(|id|roots.contains(id))&&actual.contains(&f.atom.key())){input_witnesses.insert(f.id.as_str(),witness_pin(f)?);}
 if input_witnesses.is_empty(){return Ok(None);}
 let input_scope=hash(&json!(input_witnesses));let query=semantic::relational_context_identity::anonymous_query_pin(&atom);
 let exact=semantic::relational_context_identity::held_source_component_case(&content,&input_pin,&query,&input_scope,&label_pin,expected);
 if exact.is_null(){return Ok(None);}Ok(Some(Case{atom,expected,roots,facts,input_pin,label_pin,exact,content}))
}
fn cases(sources:&Sources<'_>,r:&Value,h:&Value,part:&str,memory:u64)->R<Option<Vec<Case>>>{
 let fit=part=="fit";let roots=strings(if fit{&h["fitSourceRoots"]}else{&h["heldoutSourceRoots"]});
 let positives=strings(if fit{&r["actualFitPositiveEntityLabels"]}else{&r["actualHeldoutPositiveEntityLabels"]});
 let negatives=strings(if fit{&r["actualFitNegativeEntityLabels"]}else{&r["actualHeldoutNegativeEntityLabels"]});
 if positives.is_empty()||negatives.is_empty()||!positives.is_disjoint(&negatives){return Ok(None);}
 let mut result=Vec::new();let mut components=BTreeSet::new();let mut extent=0u64;
 for(name,expected)in positives.iter().map(|n|(n,true)).chain(negatives.iter().map(|n|(n,false))){
  let groups=r["actualSourceConnectedPartition"].as_array().into_iter().flatten().filter(|g|g["partition"]==part&&g["actualOriginalEntityLabels"].as_array().into_iter().flatten().any(|n|n==name.as_str())).collect::<Vec<_>>();
  let [group]=groups.as_slice()else{return Ok(None);};let component=strings(&group["actualOriginalSourceRoots"]);
  if component.is_empty()||!component.is_subset(&roots){return Ok(None);}
  let names=group["actualOriginalEntityLabels"].as_array().ok_or("E_SCOPE: original class connected components")?;
  let pin=digest("control.source-connected-concept-partition",&json!([r["class"],component,names]))?;
  if group["actualSourceConnectedComponentId"]!=pin{return Ok(None);}components.insert(pin);
  let atom=Atom{predicate:"be".into(),arguments:vec![json!(name),r["class"].clone()],negative:false};let mut labels=Vec::new();let mut facts=BTreeMap::<String,Atom>::new();
  for f in sources.facts.values().filter(|f|f.sources.iter().all(|p|component.contains(p))){
   // The entire target membership vocabulary is withheld in this case.
   // Class labels are outcome witnesses, never input features.
   if f.atom.predicate=="be"&&f.atom.arguments.get(1)==Some(&r["class"]){
    if f.atom.arguments==atom.arguments{if f.atom.negative==expected{return Ok(None);}labels.push(witness_pin(f)?);}
    continue;
   }
   let key=f.atom.key();if !facts.contains_key(&key){let charge=(key.len()as u64).saturating_mul(4).saturating_add(128);if extent.saturating_add(charge)>memory{return Ok(None);}extent+=charge;facts.insert(key,f.atom.clone());}
  }
  if labels.is_empty(){return Ok(None);}
  let conflicts=facts.values().filter(|a|facts.contains_key(&a.opposite().key())).map(Atom::key).collect::<Vec<_>>();
  for key in conflicts{facts.remove(&key);}
  let facts=facts.into_values().collect::<Vec<_>>();if facts.is_empty(){return Ok(None);}
  let Some(case)=exact_case(sources,atom,expected,component,facts,labels)?else{return Ok(None);};result.push(case);
 }
 if components.len()<2{return Ok(None);}Ok(Some(result))
}
/// A fresh independently observed contrary class label is an actual
/// negative outcome, not the candidate's report of its own failure.
/// Only replay on an exact new source-local snapshot from the original
/// current proof roots; exclude every original construction/held root.
fn counter_case(sources:&Sources<'_>,r:&Value,h:&Value,feedback:&Value)->R<Option<Case>>{
 let expected=feedback["status"]=="positive-example-refutes-definition";if (!expected&&feedback["status"]!="negative-example-refutes-definition")||expected&&!conditional_mechanism::disjunctive(h)||feedback["independentOfOriginalFitAndHeldout"]!=true{return Ok(None);}
 let Some(name)=feedback["newEntity"].as_str()else{return Ok(None);};let Some(source)=feedback["newSource"].as_str().filter(|v|registered_utterance(v))else{return Ok(None);};
 let atom=Atom{predicate:"be".into(),arguments:vec![json!(name),r["class"].clone()],negative:false};
 if feedback["membership"]!=json!(if expected{atom.clone()}else{atom.opposite()}){return Ok(None);}
 let old=strings(&h["fitSourceRoots"]).union(&strings(&h["heldoutSourceRoots"])).cloned().collect::<BTreeSet<_>>();
 let mut roots=BTreeSet::from([source.to_owned()]);
 for row in feedback["sourceWitnesses"]["supportedFeatureWitnesses"].as_array().into_iter().flatten(){
  for p in row["actualIndependentCurrentFeatureWitnesses"].as_array().into_iter().flatten(){roots.extend(strings(&p["sources"]));}
 }
 if conditional_mechanism::disjunctive(h){
  for row in feedback["sourceWitnesses"]["oppositeFeatureWitnesses"].as_array().into_iter().flatten(){for p in row["actualIndependentCurrentOppositeWitnesses"].as_array().into_iter().flatten(){roots.extend(strings(&p["sources"]));}}
  for row in feedback["actualOriginalClassMembershipSources"].as_array().into_iter().flatten(){roots.extend(strings(&row["sources"]));}
 }
 if !roots.is_disjoint(&old){return Ok(None);}
 let mut labels=Vec::new();let mut facts=BTreeMap::<String,Atom>::new();
 for f in sources.facts.values().filter(|f|f.sources.iter().all(|p|roots.contains(p))){
  if f.atom.predicate=="be"&&f.atom.arguments.get(1)==Some(&r["class"]){
   if f.atom.arguments==atom.arguments{if f.atom.negative==expected{return Ok(None);}if f.sources.iter().any(|r|r==source){labels.push(witness_pin(f)?);}}
   continue;
  }facts.entry(f.atom.key()).or_insert_with(||f.atom.clone());
 }
 if labels.is_empty(){return Ok(None);}let conflicts=facts.values().filter(|a|facts.contains_key(&a.opposite().key())).map(Atom::key).collect::<Vec<_>>();for key in conflicts{facts.remove(&key);}
 let facts=facts.into_values().collect::<Vec<_>>();if facts.is_empty(){return Ok(None);}
 exact_case(sources,atom,expected,roots,facts,labels)
}
fn comparison(case:&Case,predicted:bool)->Value{
 json!({"actualOriginalInputRelationDigest":case.input_pin,"exactOriginalInputRelationDigest":case.input_pin,"actualOriginalSourceRoots":case.roots,"actualIndependentObservedOutcomeProofDigest":case.label_pin,"actualExactIndependentRelationalCase":case.exact,"actualOriginalObservedOutcomePolarity":case.expected,"actualObservedOutcomePolarity":case.expected,"actualFrozenCandidatePrediction":predicted,"actualPredictionMatched":predicted==case.expected,"actualOriginalOutcomeWasExcludedFromInputs":true})
}
fn replay(mechanism:&Mechanism,rows:&[Case],prior:&Value,mut available:u64,c:&AtomicBool)->R<(String,Vec<Value>,u64)>{
 let initial=available;let mut results=prior.as_array().cloned().unwrap_or_default();
 if results.len()>rows.len()||results.iter().zip(rows).any(|(r,case)|r["actualOriginalInputRelationDigest"]!=case.input_pin||
    r["actualIndependentObservedOutcomeProofDigest"]!=case.label_pin||r["actualOriginalSourceRoots"]!=json!(case.roots)||
    !r["actualExactIndependentRelationalCase"].is_null()&&r["actualExactIndependentRelationalCase"]!=case.exact||r["actualOriginalObservedOutcomePolarity"]!=case.expected||r["actualFrozenCandidatePrediction"]!=case.expected||r["actualPredictionMatched"]!=true){results.clear();}
 for (i,previous) in results.iter_mut().enumerate(){if previous["actualExactIndependentRelationalCase"].is_null(){*previous=comparison(&rows[i],rows[i].expected);}}
 for case in rows.iter().skip(results.len()){
  let cost=case.facts.len()as u64+1;if cost>available{return Ok(("pending".into(),results,initial-available));}available-=cost;
  let(predicted,used)=mechanism.predict(&case.facts,&case.atom,available,c,false)?;available=available.saturating_sub(used);
  let predicted=match predicted{Prediction::Known(v)=>v,Prediction::Unknown=>return Ok(("source-unresolved".into(),results,initial-available)),Prediction::Deferred=>return Ok(("pending".into(),results,initial-available))};
  results.push(comparison(case,predicted));
  if predicted!=case.expected{return Ok(("source-disagreement".into(),results,initial-available));}
 }Ok(("complete".into(),results,initial-available))
}
/// Source/local scope revalidation is cheap relative to candidate reasoning.
/// No independent outcome replay is repeated when the exact original
/// record, source cohort and admitted canonical pins are unchanged.
fn current_in(s:&Interaction,w:&Value,source:&Sources<'_>,allow_historical:bool,permit_missing:bool)->R<bool>{
 if w["kind"]==PAIRED{return paired_current(s,source,w,permit_missing);}if w["kind"]!=KIND{return Ok(true);}let e=&w["originalEvidenceReceipt"];
 let mut sealed=w.clone();let Some(seal)=sealed.as_object_mut().and_then(|b|b.remove("witnessDigest"))else{return Ok(false);};
 if seal!=hash(&sealed)||w["familyDigest"]!=hash(&w["typedFamily"])||!matches!(w["epistemicState"].as_str(),Some(STATE|COUNTER))||
    w["independentQualificationEstablished"]!=true||w["historicalValuesRetained"]!=false||w["externalEffectsAuthorized"]!=false||
    e["actualOrdinaryScopedHistoryOnly"]!=true||e["actualSourceOutcomeNotCandidateSelfReport"]!=true||
    w["epistemicState"]==STATE&&(if e["conditionalCandidateFormula"].is_object(){e["actualExactOriginalConditionalFormulaReplayMatched"]!=true}else{e["actualExactOriginalConditionalRuleReplayMatched"]!=true})||
    w["epistemicState"]==COUNTER&&(if e["conditionalCandidateFormula"].is_object(){e["actualExactOriginalConditionalFormulaReplayCompleted"]!=true||e["actualExactOriginalConditionalFormulaReplayMatched"]!=false}else{e["actualExactOriginalConditionalRuleReplayCompleted"]!=true||e["actualExactOriginalConditionalRuleReplayMatched"]!=false}){return Ok(false);}
 let Some(key)=e["actualOrdinaryConceptRecordKey"].as_str()else{return Ok(false);};
 let Some((_,r))=records(s).find(|(k,_)|*k==key)else{return Ok(false);};
 let Some(h)=r["hypotheses"].as_array().into_iter().flatten().find(|h|frozen_candidate(h)&&e["actualExactOrdinaryConceptBasis"]==basis(key,r,h))else{return Ok(false);};
 if !source.context_current(r,h)?{return Ok(false);}
 let fit=strings(&h["fitSourceRoots"]);let held=strings(&h["heldoutSourceRoots"]);
 let Some(mechanism)=Mechanism::from_record(r,h)?else{return Ok(false);};
 if !mechanism.matches_wire(e)||w["artifactIdentity"]!=mechanism.artifact(){return Ok(false);}
 let Some((a,fp))=source.source_identities(&fit,"fit")?else{return Ok(permit_missing);};
 let Some((b,hp))=source.source_identities(&held,"held")?else{return Ok(permit_missing);};
 let mut identities=a;identities.extend(b);
 if !mechanism.matches_wire(e)||e["actualOriginalSourceIdentities"]!=json!(identities)||e["constructionContentPins"]!=json!(fp)||e["independentHeldContentPins"]!=json!(hp){return Ok(false);}
 if w["epistemicState"]==STATE{return Ok(candidate(h)||allow_historical&&h["status"]=="refuted-by-independent-source-observation");}
 let Some(fb)=h["feedback"].as_array().into_iter().flatten().find(|r|e["actualOriginalCorrectionFeedbackDigest"]==hash(r))else{return Ok(false);};
 let Some(case)=counter_case(source,r,h,fb)?else{return Ok(false);};
 let Some((new_ids,new_pins))=source.source_identities(&case.roots,"observed-counterexample")?else{return Ok(permit_missing);};
 Ok(new_pins.is_disjoint(&fp)&&new_pins.is_disjoint(&hp)&&e["actualOriginalCorrectionSourceIdentities"]==json!(new_ids)&&
    e["actualOriginalCorrectionContentPins"]==json!(new_pins)&&e["actualOriginalCorrectionInputRelationDigest"]==case.input_pin&&
    e["actualOriginalCorrectionOutcomeProofDigest"]==case.label_pin&&(e["actualOriginalCorrectionExactComparison"].is_null()||e["actualOriginalCorrectionExactComparison"]==comparison(&case,!case.expected))&&e["actualFrozenCandidatePrediction"]==!case.expected&&e["actualOriginalObservedOutcomePolarity"]==case.expected)

}
pub(super) fn active_scope(s:&Interaction,rows:&[Value])->(BTreeSet<String>,BTreeMap<String,BTreeSet<String>>){
 if !rows.iter().any(|w|w["kind"]==KIND||w["kind"]==PAIRED){return (BTreeSet::new(),BTreeMap::new());}
 let Ok(sources)=Sources::new(s)else{return (BTreeSet::new(),BTreeMap::new());};
 let ids=rows.iter().filter(|w|(w["kind"]==KIND||w["kind"]==PAIRED)&&current_in(s,w,&sources,false,false).unwrap_or(false)).filter_map(|w|w["experienceId"].as_str().map(str::to_owned)).collect();
 (ids,sources.pins)
}
pub(super) fn active_ids(s:&Interaction,rows:&[Value])->BTreeSet<String>{active_scope(s,rows).0}
pub(super) fn active_and_competitive(s:&Interaction,rows:&[Value])->(BTreeSet<String>,BTreeSet<String>){
 if !rows.iter().any(|w|w["kind"]==KIND||w["kind"]==PAIRED){return (BTreeSet::new(),BTreeSet::new());}
 let Ok(sources)=Sources::new(s)else{return (BTreeSet::new(),BTreeSet::new());};let mut active=BTreeSet::new();let mut competitive=BTreeSet::new();
 for w in rows.iter().filter(|w|w["kind"]==KIND||w["kind"]==PAIRED){
  let Some(id)=w["experienceId"].as_str()else{continue;};if !current_in(s,w,&sources,true,false).unwrap_or(false){continue;}competitive.insert(id.to_owned());
  if w["kind"]!=KIND||w["epistemicState"]!=STATE{active.insert(id.to_owned());continue;}
  let e=&w["originalEvidenceReceipt"];let Some(key)=e["actualOrdinaryConceptRecordKey"].as_str()else{continue;};
  if records(s).find(|(k,_)|*k==key).is_some_and(|(_,r)|r["hypotheses"].as_array().into_iter().flatten().any(|h|candidate(h)&&e["actualExactOrdinaryConceptBasis"]==basis(key,r,h))){active.insert(id.to_owned());}
 }
 (active,competitive)
}
pub(super) fn retained_ids(s:&Interaction,rows:&[Value])->BTreeSet<String>{
 if !rows.iter().any(|w|w["kind"]==KIND||w["kind"]==PAIRED){return BTreeSet::new();}
 let Ok(sources)=Sources::new(s)else{return BTreeSet::new();};
 rows.iter().filter(|w|(w["kind"]==KIND||w["kind"]==PAIRED)&&current_in(s,w,&sources,true,true).unwrap_or(false)).filter_map(|w|w["experienceId"].as_str().map(str::to_owned)).collect()
}

/// A donor is an independently source-qualified ordinary conditional
/// mechanism; an evaluated alternative never becomes an executable Work
/// certificate. The destination Case is candidate-independent.
struct Donor<'a>{key:&'a str,record:&'a Value,h:&'a Value,mechanism:Mechanism,basis:String,artifact:String,fit:BTreeSet<String>,witness:&'a Value}
fn donors<'a>(s:&'a Interaction,sources:&Sources<'_>,rows:&[&'a Value])->R<Vec<Donor<'a>>>{
 let mut result=Vec::new();for(key,r)in records(s){for h in r["hypotheses"].as_array().into_iter().flatten().filter(|h|frozen_candidate(h)){
  let identity=basis(key,r,h);let Some(w)=rows.iter().copied().find(|w|w["kind"]==KIND&&w["epistemicState"]==STATE&&w["originalEvidenceReceipt"]["actualExactOrdinaryConceptBasis"]==identity&&w["originalEvidenceReceipt"]["actualOriginalNativeHeldCaseComparisons"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(|v|v["actualExactIndependentRelationalCase"].is_object())))else{continue;};
  if !current_in(s,w,sources,true,false)?{continue;}let Some(mechanism)=Mechanism::from_record(r,h)?else{continue;};
  let Some((_,fit))=sources.source_identities(&strings(&h["fitSourceRoots"]),"fit")?else{continue;};
  let artifact=mechanism.artifact();result.push(Donor{key,record:r,h,mechanism,basis:identity,artifact,fit,witness:w});
 }}Ok(result)
}
fn known_case(w:&Value)->Vec<(&Value,bool)>{
 let e=&w["originalEvidenceReceipt"];
 if w["kind"]==KIND&&w["epistemicState"]==STATE{return e["actualOriginalNativeHeldCaseComparisons"].as_array().into_iter().flatten().map(|r|(r,true)).collect();}
 if w["kind"]==KIND&&w["epistemicState"]==COUNTER{return vec![(&e["actualOriginalCorrectionExactComparison"],true)];}
 if w["kind"]==PAIRED{return vec![(&e["actualPairedExactComparison"],w["epistemicState"]==COMPARED)];}vec![]
}
fn destination<'a>(s:&'a Interaction,sources:&Sources<'_>,e:&Value,memory:u64)->R<Option<(Case,&'a Value,&'a Value)>>{
 let Some(key)=e["actualDestinationRecordKey"].as_str()else{return Ok(None);};
 let Some((_,r))=records(s).find(|(k,_)|*k==key)else{return Ok(None);};
 let Some(h)=r["hypotheses"].as_array().into_iter().flatten().find(|h|frozen_candidate(h)&&e["actualDestinationConceptBasis"]==basis(key,r,h))else{return Ok(None);};
 if !sources.context_current(r,h)?{return Ok(None);}
 let case=if let Some(pin)=e["actualDestinationCorrectionFeedbackDigest"].as_str(){
  let Some(fb)=h["feedback"].as_array().into_iter().flatten().find(|f|hash(f)==pin)else{return Ok(None);};
  counter_case(sources,r,h,fb)?
 }else{cases(sources,r,h,"held",memory)?.into_iter().flatten().find(|case|e["actualPairedExactComparison"]["actualExactIndependentRelationalCase"]==case.exact)};
 Ok(case.filter(|case|e["actualPairedExactComparison"]["actualExactIndependentRelationalCase"]==case.exact).map(|case|(case,r,h)))
}
fn paired_current(s:&Interaction,sources:&Sources<'_>,w:&Value,permit_missing:bool)->R<bool>{
 let e=&w["originalEvidenceReceipt"];let Some(key)=e["actualCandidateRecordKey"].as_str()else{return Ok(false);};
 let mut sealed=w.clone();let Some(seal)=sealed.as_object_mut().and_then(|b|b.remove("witnessDigest"))else{return Ok(false);};
 if seal!=hash(&sealed)||w["familyDigest"]!=hash(&w["typedFamily"])||w["historicalValuesRetained"]!=false||w["externalEffectsAuthorized"]!=false||
    e["actualOrdinaryScopedHistoryOnly"]!=true||e["actualSameOriginalObservedCaseNotCandidateSelfReport"]!=true||e["actualOwnedProgramIndependentlyQualified"]!=false||
    e["conditionalMechanismNotSemanticTruth"]!=true{return Ok(false);}
 let Some((_,r))=records(s).find(|(k,_)|*k==key)else{return Ok(false);};
 let Some(h)=r["hypotheses"].as_array().into_iter().flatten().find(|h|frozen_candidate(h)&&e["actualCandidateConceptBasis"]==basis(key,r,h))else{return Ok(false);};
 if !sources.context_current(r,h)?{return Ok(false);}
 let Some(mechanism)=Mechanism::from_record(r,h)?else{return Ok(false);};
 let artifact=mechanism.artifact();if w["artifactIdentity"]!=artifact||!mechanism.matches_wire(e){return Ok(false);}
 let memory=if s.meaning_memory_grant==0{8<<20}else{s.meaning_memory_grant/16};
 let Some(dest_key)=e["actualDestinationRecordKey"].as_str()else{return Ok(false);};
 let Some((_,dr))=records(s).find(|(k,_)|*k==dest_key)else{return Ok(false);};
 let Some(dh)=dr["hypotheses"].as_array().into_iter().flatten().find(|h|frozen_candidate(h)&&e["actualDestinationConceptBasis"]==basis(dest_key,dr,h))else{return Ok(false);};
 if !sources.context_current(dr,dh)?{return Ok(false);}
 let Some((case,_,_))=destination(s,sources,e,memory)?else{return Ok(permit_missing);};
 let Some(predicted)=e["actualPairedExactComparison"]["actualFrozenCandidatePrediction"].as_bool()else{return Ok(false);};
 if e["actualPairedExactComparison"]!=comparison(&case,predicted)||e["actualOriginalDestinationCaseContentPins"]!=json!(case.content){return Ok(false);}
 let fit=strings(&e["constructionContentPins"]);
 let Some((_,current_fit))=sources.source_identities(&strings(&h["fitSourceRoots"]),"fit")?else{return Ok(permit_missing);};
 if !current_fit.is_subset(&fit){return Ok(false);}
 let independent=w["epistemicState"]==COMPARED;
 Ok(if independent{fit.is_disjoint(&case.content)&&strings(&e["actualPriorAssessmentContentPins"]).is_disjoint(&case.content)&&e["actualNewSourceDisjointFromPriorAssessment"]==true&&w["independentQualificationEstablished"]==true}else{w["epistemicState"]==REPLAYED&&w["independentQualificationEstablished"]==false&&e["actualHistoricalRetentionIsIndependentGain"]==false})
}
/// Compare a frozen rule with another mechanism's exact original held or
/// independently observed contrary case. New evidence is counted as a
/// gain only outside *all known construction content* for that artifact;
/// replay of an earlier successful case is retention, not new learning.
fn paired(s:&Interaction,sources:&Sources<'_>,existing:&BTreeMap<String,Value>,new:&[Value],mut work:u64,c:&AtomicBool)->R<Vec<Value>>{
 if work==0{return Ok(vec![]);}let rows=existing.values().chain(new.iter()).collect::<Vec<_>>();let candidates=donors(s,sources,&rows)?;
 if candidates.iter().map(|x|&x.artifact).collect::<BTreeSet<_>>().len()<2{return Ok(vec![]);}
 let mut construction=BTreeMap::<String,BTreeSet<String>>::new();let mut known_roots=BTreeMap::<String,BTreeSet<String>>::new();
 for d in &candidates{construction.entry(d.artifact.clone()).or_default().extend(d.fit.iter().cloned());}
 for w in &rows{if (w["kind"]==KIND&&w["epistemicState"]==STATE||w["kind"]==PAIRED)&&w["historicalValuesRetained"]==false&&w["externalEffectsAuthorized"]==false{
  let Some(id)=w["artifactIdentity"].as_str()else{continue;};let mut body=(**w).clone();let Some(seal)=body.as_object_mut().and_then(|b|b.remove("witnessDigest"))else{continue;};if seal!=hash(&body){continue;}
  construction.entry(id.into()).or_default().extend(strings(&w["originalEvidenceReceipt"]["constructionContentPins"]));known_roots.entry(id.into()).or_default().extend(strings(&w["sourceDependencies"]));
 }}
 let mut evaluated=BTreeSet::<(String,String)>::new();for w in &rows{if let Some(artifact)=w["artifactIdentity"].as_str(){for(case,_)in known_case(w){if let Some(pin)=case["actualExactIndependentRelationalCase"]["digest"].as_str(){evaluated.insert((artifact.into(),pin.into()));}}}}
 let memory=if s.meaning_memory_grant==0{8<<20}else{s.meaning_memory_grant/16};
 let mut result=Vec::new();let mut attempted=BTreeSet::new();
 for owner in &candidates{
  if work==0||c.load(Ordering::Acquire){return Ok(result);}
  let Some(orig)=cases(sources,owner.record,owner.h,"held",memory)?else{continue;};
  let mut destinations=orig.into_iter().filter_map(|case|{
   let receipt=owner.witness["originalEvidenceReceipt"]["actualOriginalNativeHeldCaseComparisons"].as_array()?.iter().find(|v|v["actualExactIndependentRelationalCase"]==case.exact&&v["actualPredictionMatched"]==true)?;
   Some((case,None::<String>,owner.witness["experienceId"].as_str()?.to_owned(),hash(receipt)))
  }).collect::<Vec<_>>();
  for feedback in owner.h["feedback"].as_array().into_iter().flatten().filter(|v|v["status"]=="negative-example-refutes-definition"||owner.mechanism.is_formula()&&v["status"]=="positive-example-refutes-definition"){
   let feedback_pin=hash(feedback);
   let Some(w)=rows.iter().copied().find(|w|w["kind"]==KIND&&w["epistemicState"]==COUNTER&&w["artifactIdentity"]==owner.artifact&&w["originalEvidenceReceipt"]["actualOriginalCorrectionFeedbackDigest"]==feedback_pin)else{continue;};
   let Some(case)=counter_case(sources,owner.record,owner.h,feedback)?else{continue;};
   let receipt=&w["originalEvidenceReceipt"]["actualOriginalCorrectionExactComparison"];if receipt["actualExactIndependentRelationalCase"]!=case.exact{continue;}
   destinations.push((case,Some(feedback_pin),w["experienceId"].as_str().unwrap_or("").into(),hash(receipt)));
  }
  for(case,feedback,destination_witness,destination_receipt)in destinations{let Some(case_id)=case.exact["digest"].as_str()else{continue;};
   for donor in &candidates{
    if work==0||c.load(Ordering::Acquire){return Ok(result);}
    if donor.artifact==owner.artifact||donor.mechanism.conclusion()!=owner.mechanism.conclusion()||
       evaluated.contains(&(donor.artifact.clone(),case_id.into()))||!attempted.insert((donor.artifact.clone(),case_id.to_owned())){continue;}
    let fit=&construction[&donor.artifact];
    let mut previous_assessment=BTreeSet::new();
    for w in rows.iter().filter(|w|w["artifactIdentity"]==donor.artifact){let e=&w["originalEvidenceReceipt"];
     if w["kind"]==KIND{previous_assessment.extend(strings(&e["independentHeldContentPins"]));previous_assessment.extend(strings(&e["actualOriginalCorrectionContentPins"]));}
     else if w["kind"]==PAIRED&&w["epistemicState"]==COMPARED&&
        (e["actualDestinationConceptBasis"]!=owner.basis||e["actualCandidateConceptBasis"]!=donor.basis){previous_assessment.extend(strings(&e["independentHeldContentPins"]));}
    }
    let independent=fit.is_disjoint(&case.content)&&previous_assessment.is_disjoint(&case.content);
    let cost=case.facts.len()as u64+1;if cost>work{continue;}work-=cost;
    let(predicted,used)=donor.mechanism.predict(&case.facts,&case.atom,work,c,donor.mechanism.is_formula()||owner.mechanism.is_formula())?;work=work.saturating_sub(used);
    let Prediction::Known(predicted)=predicted else{continue;};
    let actual=comparison(&case,predicted);let state=if independent{COMPARED}else{REPLAYED};
    let mut dependencies=strings(&donor.witness["sourceDependencies"]);dependencies.extend(strings(&owner.witness["sourceDependencies"]));dependencies.extend(case.roots.iter().cloned());
    // Known construction from other scopes of the same artifact is
    // part of this comparison's source dependency and independence proof.
    if let Some(roots)=known_roots.get(&donor.artifact){dependencies.extend(roots.iter().cloned());}
    let mut content=fit.union(&case.content).cloned().collect::<BTreeSet<_>>();content.extend(previous_assessment.iter().cloned());content.extend(strings(&donor.witness["originalEvidenceContentPins"]));
    let evidence=json!({"actualComparisonDigest":hash(&json!([donor.artifact,case_id,predicted,independent,donor.basis,destination_receipt])),"actualCandidateRecordKey":donor.key,"actualCandidateConceptBasis":donor.basis,"actualPriorQualificationWitnessId":donor.witness["experienceId"],"actualDestinationRecordKey":owner.key,"actualDestinationConceptBasis":owner.basis,"actualDestinationCorrectionFeedbackDigest":feedback,"actualDestinationOriginalWitnessId":destination_witness,"actualDestinationOriginalComparisonDigest":destination_receipt,"actualOriginalDestinationCaseContentPins":case.content,"constructionContentPins":fit,"actualPriorAssessmentContentPins":previous_assessment,"actualNewSourceDisjointFromPriorAssessment":independent,"independentHeldContentPins":if independent{json!(case.content)}else{json!([])},"conditionalCandidateRule":donor.mechanism.rule_wire(),"conditionalCandidateFormula":donor.mechanism.formula_wire(),"actualPairedExactComparison":actual,"actualSameOriginalObservedCaseNotCandidateSelfReport":true,"actualHistoricalRetentionIsIndependentGain":false,"actualHistoricalCoverageComparisonOnly":!independent,"actualOwnedProgramIndependentlyQualified":false,"actualOrdinaryScopedHistoryOnly":true,"conditionalMechanismNotSemanticTruth":true});
    if let Some(row)=crate::cognition::experience_kernel::source_experience_witness(&donor.witness["typedFamily"],&donor.artifact,&donor.witness["typedRole"],&dependencies,&content,&evidence,state,independent,PAIRED){result.push(row);evaluated.insert((donor.artifact.clone(),case_id.into()));}
   }
  }
 }Ok(result)
}
pub(super) fn collect(s:&Interaction,already:&BTreeMap<String,Value>,pending:&mut serde_json::Map<String,Value>,mut budget:u64,c:&AtomicBool)->R<Vec<Value>>{
 if !s.discourse["nativeConceptHypotheses"].is_object(){pending.clear();return Ok(vec![]);}if budget==0{return Ok(vec![]);}
 let sources=Sources::new(s)?;let mut result=Vec::new();
 let paired_budget=if already.values().filter(|w|w["kind"]==KIND&&w["epistemicState"]==STATE).filter_map(|w|w["artifactIdentity"].as_str()).collect::<BTreeSet<_>>().len()>=2{budget/3}else{0};
 budget=budget.saturating_sub(paired_budget);

 let current_bases=records(s).flat_map(|(key,r)|r["hypotheses"].as_array().into_iter().flatten().filter(|h|frozen_candidate(h)).map(move|h|basis(key,r,h))).collect::<BTreeSet<_>>();
 pending.retain(|_,r|r["digest"]==hash(&r["body"])&&r["body"]["actualOrdinaryConceptBasis"].as_str().is_some_and(|id|current_bases.contains(id)));
 let old=already.values().filter(|w|w["kind"]==KIND&&w["epistemicState"]==STATE).map(|w|(&w["originalEvidenceReceipt"],w)).filter_map(|(e,w)|Some((e["actualExactOrdinaryConceptBasis"].as_str()?,w))).collect::<BTreeMap<_,_>>();
 let old_exact=already.values().filter(|w|w["kind"]==KIND&&w["epistemicState"]==STATE&&w["originalEvidenceReceipt"]["actualOriginalNativeHeldCaseComparisons"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(|v|v["actualExactIndependentRelationalCase"].is_object()))).filter_map(|w|w["originalEvidenceReceipt"]["actualExactOrdinaryConceptBasis"].as_str()).collect::<BTreeSet<_>>();

 let old_counter=already.values().filter(|w|w["kind"]==KIND&&w["epistemicState"]==COUNTER).filter_map(|w|Some((w["originalEvidenceReceipt"]["actualOriginalCorrectionFeedbackDigest"].as_str()?,w))).collect::<BTreeMap<_,_>>();let old_counter_exact=already.values().filter(|w|w["kind"]==KIND&&w["epistemicState"]==COUNTER&&w["originalEvidenceReceipt"]["actualOriginalCorrectionExactComparison"].is_object()).filter_map(|w|w["originalEvidenceReceipt"]["actualOriginalCorrectionFeedbackDigest"].as_str()).collect::<BTreeSet<_>>();
 'primary: for(key,r)in records(s){for h in r["hypotheses"].as_array().into_iter().flatten().filter(|h|frozen_candidate(h)){
  if c.load(Ordering::Acquire)||budget==0{break 'primary;}let identity=basis(key,r,h);
  let legacy=old.get(identity.as_str()).copied();
  if old_exact.contains(identity.as_str()){pending.remove(&identity);continue;}
  if !candidate(h)&&legacy.is_none(){continue;}budget-=1;
  let Some(mechanism)=Mechanism::from_record(r,h)?else{continue;};if !sources.context_current(r,h)?{continue;}
  let fit=strings(&h["fitSourceRoots"]);let held=strings(&h["heldoutSourceRoots"]);
  let Some((mut source_identities,fp))=sources.source_identities(&fit,"fit")?else{continue;};
  let Some((other,hp))=sources.source_identities(&held,"held")?else{continue;};if !fp.is_disjoint(&hp){continue;}source_identities.extend(other);
  let memory=if s.meaning_memory_grant==0{8<<20}else{s.meaning_memory_grant/16};
  let Some(fc)=cases(&sources,r,h,"fit",memory)?else{continue;};let Some(hc)=cases(&sources,r,h,"held",memory)?else{continue;};
  let fi=fc.iter().map(|r|r.input_pin.clone()).collect::<BTreeSet<_>>();let hi=hc.iter().map(|r|r.input_pin.clone()).collect::<BTreeSet<_>>();
  if !fi.is_disjoint(&hi){continue;}
  // Freeze the exact original scope before any resumable comparison.
  // Already completed cases reopen their pin/outcome witnesses rather than
  // re-running every case whenever ordinary context receives more work.
  let scope=hash(&json!([identity,fp,hp,fi,hi]));let mut previous=pending.get(&identity).map(|r|open_progress(r,&scope)).unwrap_or(Value::Null);
  if previous.is_null(){if let Some(legacy)=legacy.filter(|w|current_in(s,w,&sources,true,false).unwrap_or(false)){
   let e=&legacy["originalEvidenceReceipt"];previous=json!({"fit":e["actualOriginalNativeFitCaseComparisons"],"held":e["actualOriginalNativeHeldCaseComparisons"]});
  }}
  let old=previous;
  if matches!(old["state"].as_str(),Some("source-disagreement"|"source-unresolved")){continue;}
  let(f,fit_rows,used)=replay(&mechanism,&fc,&old["fit"],budget,c)?;budget=budget.saturating_sub(used);
  if f!="complete"{pending.insert(identity.clone(),seal_progress(json!({"state":f,"actualOrdinaryConceptBasis":identity,"actualExactReplayScope":scope,"fit":fit_rows,"held":[]})));continue;}
  let(h,held_rows,used)=replay(&mechanism,&hc,&old["held"],budget,c)?;budget=budget.saturating_sub(used);
  if h!="complete"{pending.insert(identity.clone(),seal_progress(json!({"state":h,"actualOrdinaryConceptBasis":identity,"actualExactReplayScope":scope,"fit":fit_rows,"held":held_rows})));continue;}
  pending.remove(&identity);
  let artifact=mechanism.artifact();let family=mechanism.family();
  let original=fit.union(&held).cloned().collect::<BTreeSet<_>>();let mut dependencies=original.clone();dependencies.insert(r["conceptSource"].as_str().unwrap_or("").into());
  let all=fp.union(&hp).cloned().collect::<BTreeSet<_>>();let comparison=hash(&json!([identity,fit_rows,held_rows]));
  let evidence=json!({"actualComparisonDigest":comparison,"actualOrdinaryConceptRecordKey":key,"actualExactOrdinaryConceptBasis":identity,"actualOriginalSourceIdentities":source_identities,"actualOriginalSourceIdentitiesDigest":hash(&json!(source_identities)),"originalSourceDependencies":original,"conditionalCandidateRule":mechanism.rule_wire(),"conditionalCandidateFormula":mechanism.formula_wire(),"constructionContentPins":fp,"independentHeldContentPins":hp,"originalFitInputRelationPins":fi,"originalIndependentHeldInputRelationPins":hi,"actualOriginalNativeFitCaseComparisons":fit_rows,"actualOriginalNativeHeldCaseComparisons":held_rows,"actualExactOriginalConditionalRuleReplayMatched":!mechanism.is_formula(),"actualExactOriginalConditionalFormulaReplayMatched":mechanism.is_formula(),"actualObservedHeldPositiveAndNegativeOutcomes":true,"actualSourceOutcomeNotCandidateSelfReport":true,"actualCurrentContextRequiresFreshBindingAndProof":true,"actualOwnedProgramIndependentlyQualified":false,"actualOrdinaryScopedHistoryOnly":true,"conditionalMechanismNotSemanticTruth":true,"actualIndependentExternalEffectEstablished":false});
  if let Some(row)=crate::cognition::experience_kernel::source_experience_witness(&family,&artifact,&family,&dependencies,&all,&evidence,STATE,true,KIND){result.push(row);}
 }}
 // A previously qualified mechanism can be corrected by actual distinct
 // original class outcomes. Keep the contrary witness in the same typed
 // family, without allowing it or a prior success to become world truth.
 'corrections: for(key,r)in records(s){for h in r["hypotheses"].as_array().into_iter().flatten().filter(|h|frozen_candidate(h)){
  if budget==0||c.load(Ordering::Acquire){break 'corrections;}
  let Some(mechanism)=Mechanism::from_record(r,h)?else{continue;};if !sources.context_current(r,h)?{continue;}
  let fit=strings(&h["fitSourceRoots"]);let held=strings(&h["heldoutSourceRoots"]);
  let Some((mut identities,fp))=sources.source_identities(&fit,"fit")?else{continue;};
  let Some((other,hp))=sources.source_identities(&held,"held")?else{continue;};if !fp.is_disjoint(&hp){continue;}identities.extend(other);
  for feedback in h["feedback"].as_array().into_iter().flatten().filter(|r|r["status"]=="negative-example-refutes-definition"||mechanism.is_formula()&&r["status"]=="positive-example-refutes-definition"){
   if c.load(Ordering::Acquire)||budget==0{break 'corrections;}let feedback_pin=hash(feedback);let previous=old_counter.get(feedback_pin.as_str()).copied();if old_counter_exact.contains(feedback_pin.as_str()){continue;}budget-=1;
   let Some(case)=counter_case(&sources,r,h,feedback)?else{continue;};
   let Some((new_ids,new_pins))=sources.source_identities(&case.roots,"observed-counterexample")?else{continue;};
   if !new_pins.is_disjoint(&fp)||!new_pins.is_disjoint(&hp){continue;}
   let cost=case.facts.len()as u64+1;if cost>budget{continue;}budget-=cost;
   let(predicted,used)=if previous.is_some_and(|w|current_in(s,w,&sources,true,false).unwrap_or(false)){(Prediction::Known(!case.expected),0)}else{mechanism.predict(&case.facts,&case.atom,budget,c,false)?};budget=budget.saturating_sub(used);
   if predicted!=Prediction::Known(!case.expected){continue;}
   let artifact=mechanism.artifact();let family=mechanism.family();
   let original=fit.union(&held).cloned().collect::<BTreeSet<_>>();let mut deps=original.clone();deps.extend(case.roots.iter().cloned());deps.insert(r["conceptSource"].as_str().unwrap_or("").into());
   let mut content=fp.union(&hp).cloned().collect::<BTreeSet<_>>();content.extend(new_pins.iter().cloned());
   let identity=basis(key,r,h);
   let evidence=json!({"actualComparisonDigest":hash(&json!([identity,feedback_pin,case.input_pin,case.label_pin])),"actualOrdinaryConceptRecordKey":key,"actualExactOrdinaryConceptBasis":identity,"actualOriginalSourceIdentities":identities,"originalSourceDependencies":original,"conditionalCandidateRule":mechanism.rule_wire(),"conditionalCandidateFormula":mechanism.formula_wire(),"constructionContentPins":fp,"independentHeldContentPins":hp,"actualOriginalCorrectionFeedbackDigest":feedback_pin,"actualOriginalCorrectionSourceIdentities":new_ids,"actualOriginalCorrectionContentPins":new_pins,"actualOriginalCorrectionInputRelationDigest":case.input_pin,"actualOriginalCorrectionOutcomeProofDigest":case.label_pin,"actualOriginalCorrectionExactComparison":comparison(&case,!case.expected),"actualOriginalObservedOutcomePolarity":case.expected,"actualFrozenCandidatePrediction":!case.expected,"actualExactOriginalConditionalRuleReplayCompleted":!mechanism.is_formula(),"actualExactOriginalConditionalRuleReplayMatched":false,"actualExactOriginalConditionalFormulaReplayCompleted":mechanism.is_formula(),"actualExactOriginalConditionalFormulaReplayMatched":false,"actualSourceOutcomeNotCandidateSelfReport":true,"actualOrdinaryScopedHistoryOnly":true,"actualOrdinaryCounterexampleRequiresScopeRevision":true,"conditionalMechanismNotSemanticTruth":true});
   if let Some(row)=crate::cognition::experience_kernel::source_experience_witness(&family,&artifact,&family,&deps,&content,&evidence,COUNTER,true,KIND){result.push(row);}
  }
 }}
 if !c.load(Ordering::Acquire){let comparisons=paired(s,&sources,already,&result,paired_budget.saturating_add(budget),c)?;result.extend(comparisons);}
 Ok(result)
}
