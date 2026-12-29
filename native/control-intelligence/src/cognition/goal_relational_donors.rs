//! Reopen a source-qualified conditional relation computation as an owned
//! callable candidate for ordinary goal acquisition. Current typed role
//! paths and abstract correspondence are determined from original *input*
//! rows alone; fit outcomes and independent assessment remain the normal
//! whole-program acquisition path. No stored source answers are arguments.
use crate::cognition::{engineering,semantic};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
#[path="goal_relation_record_adapter.rs"] mod record_adapter;
#[path="goal_relational_composition.rs"] mod composition;
#[path="goal_relational_observed_interface.rs"] mod observed_interface;
#[path="goal_relational_recurrence.rs"] mod recurrence;
use record_adapter::Encoding;
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn known_query(facts:&[semantic::Atom],query:&semantic::Atom)->bool{facts.iter().any(|f|semantic::unify_atom(query,f,&mut semantic::Bindings::new()).unwrap_or(false)||semantic::unify_atom(&query.opposite(),f,&mut semantic::Bindings::new()).unwrap_or(false))}
fn paths(v:&Value,at:&str,out:&mut BTreeSet<String>){if !at.is_empty(){out.insert(at.to_owned());}if let Some(o)=v.as_object(){for(k,v)in o{paths(v,&format!("{at}/{}",k.replace('~',"~0").replace('/',"~1")),out);}}}
fn proof(w:&Value,allow_ordinary:bool)->Option<(semantic::Rule,BTreeSet<String>,BTreeSet<String>,Vec<Value>)>{
 let mut body=w.clone();let seal=body.as_object_mut()?.remove("witnessDigest")?;
 if seal!=hash(&body)||w["familyDigest"]!=hash(&w["typedFamily"])||w["independentQualificationEstablished"]!=true||w["historicalValuesRetained"]!=false||w["externalEffectsAuthorized"]!=false{return None;}
 let inductive=w["kind"]=="native-inductive-rule-outcome"&&w["epistemicState"]=="independently-qualified-conditional-relation-mechanism";
 let attributed=w["kind"]=="native-attributed-explanation-mechanism"&&w["epistemicState"]=="independently-supported-source-attributed-explanation-mechanism";
 let acquired=w["kind"]=="native-acquired-relational-concept-bridge"&&w["epistemicState"]=="independently-supported-source-acquired-relational-concept";
 let ordinary=allow_ordinary&&w["kind"]=="native-ordinary-source-conditional-concept"&&w["epistemicState"]=="independently-observed-source-bound-dialogue-rule";
 if !inductive&&!attributed&&!acquired&&!ordinary{return None;}
 let e=&w["originalEvidenceReceipt"];let rule=serde_json::from_value::<semantic::Rule>(e["conditionalCandidateRule"].clone()).ok()?;
 if rule.epistemic!=semantic::Epistemic::Hypothesis||!acquired&&semantic::validate_rule(&rule).is_err(){return None;}
 let mut roots=strings(&w["sourceDependencies"]);if !ordinary&&(roots.len()!=1||!roots.iter().all(|r|r.starts_with("reviewed-work:"))){return None;}
 let original=strings(&e["originalSourceDependencies"]);let rule_roots=rule.sources.iter().cloned().collect::<BTreeSet<_>>();
 if original.is_empty()||rule_roots.is_empty()||!rule_roots.is_subset(&original)||ordinary&&!original.is_subset(&roots){return None;}roots.extend(original.iter().cloned());
 let fit=strings(&e["constructionContentPins"]);let held=strings(&e["independentHeldContentPins"]);let content=fit.union(&held).cloned().collect::<BTreeSet<_>>();
 if fit.is_empty()||held.is_empty()||!fit.is_disjoint(&held)||content!=strings(&w["originalEvidenceContentPins"])||!content.iter().all(|p|hex(p)){return None;}
 let fit_inputs=strings(&e["originalFitInputRelationPins"]);let held_inputs=strings(&e["originalIndependentHeldInputRelationPins"]);
 if fit_inputs.is_empty()||held_inputs.is_empty()||!fit_inputs.is_disjoint(&held_inputs){return None;}
 if ordinary{
  // Ordinary history/local source qualification is intentionally not a
  // host Work/owned executable certificate. Only the ordinary current
  // proposal path admits it, after the source context has been reopened.
  let artifact=w["artifactIdentity"].as_str().filter(|v|hex(v))?;
  if rule.id.strip_prefix("ordinary-source-concept:")!=Some(artifact)||artifact!=hash(&json!([rule.premises,rule.conclusion]))||
     rule_roots!=original||!original.is_subset(&roots)||roots.difference(&original).any(|p|!p.strip_prefix("utterance:").is_some_and(hex))||
     e["actualOrdinaryScopedHistoryOnly"]!=true||e["actualExactOriginalConditionalRuleReplayMatched"]!=true||e["actualObservedHeldPositiveAndNegativeOutcomes"]!=true||
     e["actualSourceOutcomeNotCandidateSelfReport"]!=true||e["actualOwnedProgramIndependentlyQualified"]!=false||
     e["actualCurrentContextRequiresFreshBindingAndProof"]!=true||e["conditionalMechanismNotSemanticTruth"]!=true||
     e["actualIndependentExternalEffectEstablished"]!=false||e["actualOriginalSourceIdentitiesDigest"]!=hash(&e["actualOriginalSourceIdentities"]){return None;}
  let basis=e["actualExactOrdinaryConceptBasis"].as_str().filter(|x|hex(x))?;
  let a=e["actualOriginalNativeFitCaseComparisons"].as_array()?;let b=e["actualOriginalNativeHeldCaseComparisons"].as_array()?;
  if e["actualComparisonDigest"]!=hash(&json!([basis,a,b])){return None;}
  for(rows,inputs,partition)in [(a,&fit_inputs,"fit"),(b,&held_inputs,"held")]{
   let partition_roots=e["actualOriginalSourceIdentities"].as_array()?.iter().filter(|r|r["partition"]==partition).filter_map(|r|r["sourceRoot"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
   let actual=rows.iter().filter_map(|r|r["actualOriginalInputRelationDigest"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
   if actual!=*inputs||!rows.iter().any(|r|r["actualOriginalObservedOutcomePolarity"]==true)||!rows.iter().any(|r|r["actualOriginalObservedOutcomePolarity"]==false)||
      rows.iter().any(|r|r["actualPredictionMatched"]!=true||r["actualOriginalOutcomeWasExcludedFromInputs"]!=true||!r["actualOriginalObservedOutcomePolarity"].is_boolean()||
        r["actualFrozenCandidatePrediction"]!=r["actualOriginalObservedOutcomePolarity"]||!r["actualIndependentObservedOutcomeProofDigest"].as_str().is_some_and(hex)||
        strings(&r["actualOriginalSourceRoots"]).is_empty()||!strings(&r["actualOriginalSourceRoots"]).is_subset(&partition_roots)){return None;}
  }
 }else if inductive{
  if e["conditionalMechanismNotSemanticTruth"]!=true||rule.id.strip_prefix("source-induced:")!=w["artifactIdentity"].as_str()||rule_roots!=original{return None;}
  let digest=e["actualIndependentlyQualifiedOwnedProgramDigest"].as_str()?;semantic::rule_program::reopen_qualified_rule(&rule,digest).ok()?;
  if e["actualOwnedProgramIndependentComparisonCount"].as_u64().unwrap_or(0)<2||e["actualOwnedProgramIndependentComparisonDigests"].as_array().is_none_or(|a|a.len()as u64!=e["actualOwnedProgramIndependentComparisonCount"].as_u64().unwrap_or(0)||a.iter().any(|p|!p.as_str().is_some_and(hex))){return None;}
 }else if acquired{
  let mut exact=e.clone();let bridge=exact.as_object_mut()?.remove("actualOriginalAcquiredConceptBridgeDigest")?;exact.as_object_mut()?.remove("actualComparisonDigest");
  if bridge!=hash(&exact)||e["actualIndependentWrapperBehaviorPassed"]!=true||e["actualPriorCanonicalRuleProgramIndependentlyQualified"]!=false||e["actualCurrentContextRequiresFreshBindingAndProof"]!=true||e["conditionalMechanismNotSemanticTruth"]!=true||
    e["actualSupportingConditionalCount"].as_u64().unwrap_or(0)==0||e["actualContraryConditionalCount"]!=0||e["actualOriginalSourceIdentities"].as_array().is_none_or(|a|a.len()<2)||
    w["artifactIdentity"]!=hash(&json!([rule.premises,rule.conclusion])){return None;}
 }else{
  // Document explanation Work independently supported the original
  // conditional source relation, not an already qualified owned program.
  // The host reopens that exact selected Work and source identities; this
  // prototype still needs fresh current executable fit and held assessment.
  let graph=e["actualAbstractExplanationGraphIdentity"].as_str().filter(|x|hex(x))?;
  if e["sourceAttributedConditionalOnly"]!=true||e["actualAttributedSourceConceptCanBeNativeCandidate"]!=true||e["priorOwnedProgramIndependentlyQualified"]!=false||
     e["actualSupportingConditionalCount"].as_u64().unwrap_or(0)==0||e["actualContraryConditionalCount"]!=0||e["actualAbstractExplanationGraphIdentity"]!=hash(&e["abstractExplanationGraph"])||
     w["artifactIdentity"]!=hash(&json!([graph,rule.premises,rule.conclusion]))||
     !["actualComparisonDigest","originalDocumentExplanationStudyDigest","actualInducedMappingDigest","actualInducedMappingReportDigest","actualOriginalSourceIdentitiesDigest"].iter().all(|k|e[*k].as_str().is_some_and(hex))||
     e["actualOriginalSourceIdentitiesDigest"]!=hash(&e["actualOriginalSourceIdentities"]){return None;}
 }
 let mut support=Vec::new();let mut seen=BTreeSet::new();
 for r in e["actualOriginalSourceIdentities"].as_array()?{
  let id=r["sourceRoot"].as_str()?;let pin=r["sourceSha256"].as_str()?;let scope=r["sourceScopeDigest"].as_str()?;
  if !original.contains(id)||!content.contains(pin)||!hex(pin)||!hex(scope)||!seen.insert(id.to_owned())||!matches!(r["partition"].as_str(),Some("fit"|"held")){return None;}
  let upstream=strings(&r["originalIndependentWitnessSha256s"]);if !upstream.is_subset(&content){return None;}
  if attributed||acquired||ordinary{let partition=if r["partition"]=="held"{&held}else{&fit};if !partition.contains(pin)||!partition.contains(scope)||!upstream.is_subset(partition)||!acquired&&!ordinary&&r["partition"]=="held"&&rule_roots.contains(id){return None;}}
  support.push(json!({"sourceId":id,"sourceSha256":pin,"sourceScopeDigest":scope,"originalIndependentWitnessSha256s":upstream,"supportKind":"source-operator"}));
 }
 if seen!=original{return None;}Some((rule,roots,content,support))
}
fn composition_member(w:&Value,rule:semantic::Rule,roots:BTreeSet<String>,content:BTreeSet<String>,support:Vec<Value>)->composition::Mechanism{
 let rule=if matches!(w["kind"].as_str(),Some("native-acquired-relational-concept-bridge"|"native-ordinary-source-conditional-concept")){rule}else{crate::cognition::research_investigation::role_transfer::portable_rule_template(&rule)};
 let historical_inputs=strings(&w["originalEvidenceReceipt"]["originalFitInputRelationPins"]).union(&strings(&w["originalEvidenceReceipt"]["originalIndependentHeldInputRelationPins"])).cloned().collect();
 composition::Mechanism{rule,observed_interfaces:vec![w["originalEvidenceReceipt"]["actualSourceObservedRelationInterfaces"].clone()].into_iter().filter(|v|v.is_object()).collect(),witnesses:BTreeSet::from([w["witnessDigest"].as_str().unwrap_or("").to_owned()]),roots,content,support,historical_inputs,edges:vec![]}
}
/// Shared symbolic proposal path for actual native query and planning
/// obligations. A composed row is deliberately NOT a retained witness or
/// independently qualified mechanism; each original member is revalidated
/// from its exact admitted witness and the same resolution proof machinery.
pub(super) fn ordinary_composition_hypotheses(witnesses:&[Value],prior:&Value,excluded:&BTreeSet<String>,work:u64,memory:u64,cancel:&AtomicBool)->R<Value>{
 let originals=witnesses.iter().filter_map(|w|{let(rule,roots,content,support)=proof(w,true)?;Some((w,composition_member(w,rule,roots,content,support)))}).collect::<Vec<_>>();
 let base=originals.iter().map(|(_,m)|m.clone()).collect::<Vec<_>>();
 let basis=hash(&json!(base));let empty=Value::Null;let cursor=if prior["basis"]==basis{prior}else{&empty};
 let batch=composition::expand(&base,cursor,work/2,memory,cancel)?;
 let mut used=batch.used;let mut pending_replay=false;let mut candidates=Vec::new();
 for m in batch.candidates{
  if excluded.contains(&m.identity()){continue;}
  let replay_work=(m.edges.len() as u64).saturating_add(m.witnesses.len() as u64).max(1);if used.saturating_add(replay_work)>work{pending_replay=true;continue;}used=used.saturating_add(replay_work);
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native ordinary relation composition".into());}
  let roots=originals.iter().filter(|(w,_)|w["witnessDigest"].as_str().is_some_and(|s|m.witnesses.contains(s))).flat_map(|(w,_)|strings(&w["sourceDependencies"])).collect::<BTreeSet<_>>();
  let artifacts=originals.iter().filter(|(w,_)|w["witnessDigest"].as_str().is_some_and(|s|m.witnesses.contains(s))).flat_map(|(w,_)|[w["artifactIdentity"].as_str(),w["originalEvidenceReceipt"]["actualAbstractExplanationGraphIdentity"].as_str()].into_iter().flatten().map(str::to_owned)).collect::<BTreeSet<_>>();
  let body=json!(m);let pin=hash(&body);let receipt=json!({"digest":pin,"body":body});
  let reconstructed=composition::replay(&base,&receipt)?;
  let compact_body=json!({"schema":"asterion.control.ordinary-source-condition-composition-proof/1","actualNativeReplayedCompositionDigest":receipt["digest"],"witnesses":m.witnesses,"actualOriginalResolutionEdges":m.edges,"actualResolvedRuleTopologyDigest":hash(&json!([m.rule.premises,m.rule.conclusion])),"actualEveryOriginalSourceMemberRevalidated":true,"actualCompositeMechanismIndependentlyQualified":false,"actualIntermediateWorldFactEstablished":false,"externalEffectsAuthorized":false});
  let compact_receipt=json!({"digest":hash(&compact_body),"body":compact_body});
  if reconstructed.identity()!=m.identity()||roots.len()<2{continue;}
  candidates.push(json!({"kind":"native-current-composed-conditional-hypothesis","artifactIdentity":hash(&json!([m.rule.premises,m.rule.conclusion])),"actualSourceCompositionIdentity":m.identity(),"sourceDependencies":roots,"originalEvidenceContentPins":m.content,"actualOriginalMemberArtifacts":artifacts,"actualOriginalMemberWitnessDigests":m.witnesses,
   "originalEvidenceReceipt":{"conditionalCandidateRule":m.rule,"originalSourceDependencies":m.roots,"originalFitInputRelationPins":m.historical_inputs,"actualSourceCompositionBasis":compact_receipt,"conditionalMechanismNotSemanticTruth":true,"actualOriginalMemberQualificationEstablished":true,"actualCompositeMechanismIndependentlyQualified":false},"independentQualificationEstablished":false,"historicalValuesRetained":false,"externalEffectsAuthorized":false}));
 }
 Ok(json!({"actualSourceConditionalCompositionHypotheses":candidates,"actualCompositionFrontier":batch.cursor,"actualSearchComplete":batch.complete&&!pending_replay,"actualWorkUsed":used,"actualResourceBlocker":if pending_replay&&batch.blocker.is_null(){json!({"kind":"work","actualPendingSourceCompositionReplay":true})}else{batch.blocker},"actualOriginalMemberBasis":basis,"actualOriginalMemberWitnessDigests":base.iter().flat_map(|m|m.witnesses.iter().cloned()).collect::<BTreeSet<_>>(),"externalEffectsAuthorized":false}))
}
pub(super) fn compile_current_relational_recurrence(rule:&semantic::Rule,enumerate:bool)->R<(Value,Value)>{recurrence::compile(rule,enumerate)}
pub(super) fn scope_pins(q:&Value)->BTreeSet<String>{q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().into_iter().flatten().filter(|w|proof(w,false).is_some()).filter_map(|w|w["witnessDigest"].as_str().map(str::to_owned)).collect()}
#[derive(Clone)]
struct InputPair{facts_port:String,query_port:String,facts_encoding:Option<Encoding>,query_encoding:Option<Encoding>}
impl InputPair{
 fn adapted(&self)->bool{self.facts_encoding.is_some()||self.query_encoding.is_some()}
 fn adapter(&self)->Value{if self.adapted(){json!({"actualFactsRecordRoleEncoding":self.facts_encoding,"actualQueryRecordRoleEncoding":self.query_encoding,"actualTypedRawRoleCorrespondenceFromConstructionInputsOnly":true,"historicalValuesReused":false})}else{Value::Null}}
 fn actual_facts(&self,row:&Value)->Option<Vec<semantic::Atom>>{record_adapter::facts(row["input"].pointer(&self.facts_port)?,self.facts_encoding.as_ref())}
 fn actual_query(&self,row:&Value,enumerate:bool)->Option<semantic::Atom>{record_adapter::atom(row["input"].pointer(&self.query_port)?,self.query_encoding.as_ref(),!enumerate)}
 fn rows(&self,fit:&[Value],enumerate:bool)->Option<Vec<(Vec<semantic::Atom>,semantic::Atom)>>{fit.iter().map(|r|Some((self.actual_facts(r)?,self.actual_query(r,enumerate)?))).collect()}
}
fn wrapper(rule:&semantic::Rule,pair:&InputPair,namespace:&str,enumerate:bool)->R<Value>{
 let p=if enumerate{semantic::rule_program::compile_query_results(rule)?}else{semantic::rule_program::compile_rule(rule)?};wrapper_program(&p,pair,namespace)
}
fn wrapper_program(p:&Value,pair:&InputPair,namespace:&str)->R<Value>{
 let(functions,call)=engineering::link_pure_mechanism(p,namespace)?;
 let facts=json!({"op":"input","path":pair.facts_port});let query=json!({"op":"input","path":pair.query_port});
 let facts=if let Some(mode)=&pair.facts_encoding{mode.facts_expression(facts)}else{facts};let query=if let Some(mode)=&pair.query_encoding{mode.expression(query)}else{query};
 let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,
  "body":{"op":"call","name":call,"args":[{"op":"record","fields":{"facts":facts,"query":query}}]}});
 engineering::validate_owned_execution(&program)?;Ok(program)
}
/// Original raw record layouts are a finite typed inventory, not examples
/// relabeled to a prewritten connector/data family. Keep the compact layout
/// alternatives; actual original fact rows are materialized only for the
/// currently selected fit/search frontier.
fn input_pairs(fit:&[Value],enumerate:bool,memory:u64)->R<Vec<InputPair>>{
 let Some(first)=fit.first()else{return Ok(vec![])};let mut all=BTreeSet::new();paths(&first["input"],"", &mut all);
 let mut containers=Vec::new();let mut goals=Vec::new();let mut resident=0u64;
 for path in all{
  if let Some(rows)=fit.iter().map(|r|r["input"].pointer(&path)?.as_array()).collect::<Option<Vec<_>>>(){
   let original=rows.into_iter().flatten().collect::<Vec<_>>();if !original.is_empty(){let alternatives=record_adapter::discover(&original,true,memory.saturating_sub(resident)/4)?;if !alternatives.is_empty(){resident=resident.saturating_add((json!(alternatives).to_string().len() as u64).saturating_mul(4));containers.push((path.clone(),alternatives));}}
  }
  if let Some(rows)=fit.iter().map(|r|r["input"].pointer(&path).filter(|v|v.is_object())).collect::<Option<Vec<_>>>(){
   let alternatives=record_adapter::discover(&rows,!enumerate,memory.saturating_sub(resident)/4)?;if !alternatives.is_empty(){resident=resident.saturating_add((json!(alternatives).to_string().len() as u64).saturating_mul(4));goals.push((path,alternatives));}
  }
 }
 if resident>=memory{return Err(format!("E_RESOURCE: original typed relation role inventory requires at least {}",resident.saturating_add(1)));}
 let mut out=vec![];
 for(fp,encodings)in &containers{for(qp,query_encodings)in &goals{
  if fp==qp||fp.starts_with(&(qp.clone()+"/"))||qp.starts_with(&(fp.clone()+"/")){continue;}
  for f in encodings{for q in query_encodings{
   let pair=InputPair{facts_port:fp.clone(),query_port:qp.clone(),facts_encoding:f.clone(),query_encoding:q.clone()};
   resident=resident.saturating_add((pair.adapter().to_string().len() as u64+fp.len()as u64+qp.len()as u64+256).saturating_mul(4));
   if resident>=memory{return Err(format!("E_RESOURCE: original relation role pair inventory requires at least {}",resident.saturating_add(1)));}
   out.push(pair);
  }}
 }}
 Ok(out)
}
pub(super) fn supports_mapping(mapping:&Value)->bool{
 if mapping["outputType"]=="boolean"{return true;}
 let item=&mapping["outputShape"]["item"];let fields=&item["fields"];
 mapping["outputType"]=="array"&&mapping["outputShape"]["kind"]=="array"&&item["kind"]=="record"&&fields["predicate"]["kind"]=="string"&&fields["negative"]["kind"]=="boolean"&&fields["arguments"]["kind"]=="array"
}
pub(super) fn collect(q:&Value,mapping:&Value,fit:&[Value],held:&[Value],prior_rows:&[Value],prior:&Value,composed:bool,cancel:&AtomicBool)->R<(Vec<Value>,Value)>{
 if !supports_mapping(mapping){return Ok((vec![],Value::Null));}
 let enumerate=mapping["outputType"]=="array";let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 let raw_pairs=match input_pairs(fit,enumerate,memory/4){Ok(pairs)=>pairs,Err(error)if error.starts_with("E_RESOURCE")=>{let mut study=if prior.is_object(){prior.clone()}else{json!({"schema":"asterion.control.current-relational-program-donor-study/1"})};study["actualConstructionRoleSearchComplete"]=json!(false);study["actualUnresolvedResourceFrontier"]=json!([{"actualOriginalTypedRelationLayoutInventoryPending":true,"actualResourceBlocker":error}]);study["actualHeldSourceLabelsConsulted"]=json!(false);study["externalEffectsAuthorized"]=json!(false);return Ok((prior_rows.to_vec(),study));},Err(error)=>return Err(error)};
 let eval_roots=strings(&q["evaluationSourceIds"]);let eval_content=q["sourceObservations"].as_array().into_iter().flatten().filter(|r|r["sourceId"].as_str().is_some_and(|s|eval_roots.contains(s))).flat_map(super::witness_pins).collect::<BTreeSet<_>>();
 let mut pairs=Vec::new();let mut contaminated_pairs=0usize;let mut held_inputs=BTreeSet::new();
 for pair in raw_pairs{
  let Some(rows)=pair.rows(fit,enumerate)else{continue;};if rows.iter().any(|(facts,q)|known_query(facts,q)){continue;}
  // Protected independent inputs are examined only for existing input
  // identity/target contamination, never for their separately held outcomes.
  if (enumerate||pair.adapted())&&held.iter().any(|r|pair.actual_facts(r).zip(pair.actual_query(r,enumerate)).is_some_and(|(facts,query)|known_query(&facts,&query))){contaminated_pairs+=1;continue;}
  for row in held{if let Some(current)=pair.actual_facts(row){held_inputs.insert(semantic::original_relational_input_pin(&current)?);}}
  pairs.push(pair);
 }
 if pairs.is_empty(){return Ok((prior_rows.to_vec(),if contaminated_pairs==0&&!composed{Value::Null}else{json!({"actualConstructionRoleSearchComplete":true,"actualOriginalCompositionSearchComplete":true,"actualOriginalQueryInputContaminationCount":contaminated_pairs,"actualHeldSourceLabelsConsulted":false,"externalEffectsAuthorized":false})}));}

 let mut out=prior_rows.iter().map(|r|(hash(&r["program"]),r.clone())).collect::<BTreeMap<_,_>>();let mut seen_witnesses=BTreeSet::new();let mut pending=Vec::new();
 let mut complete_keys=strings(&prior["actualCompletedInputRoleSearchKeys"]);
 let mut cursors=prior["actualInputRoleSearchCheckpoints"].as_object().cloned().unwrap_or_default();
 let mut memory_pending=false;
 let grant=q["grant"]["work"].as_u64().or_else(||q["grant"]["steps"].as_u64()).unwrap_or(4096);
 let mut work=grant/3;
 let witnesses=q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let original_eligible=witnesses.iter().filter_map(|w|Some((w,proof(w,false)?))).filter(|(w,(_,roots,content,_))|{let e=&w["originalEvidenceReceipt"];let previous=strings(&e["originalFitInputRelationPins"]).union(&strings(&e["originalIndependentHeldInputRelationPins"])).cloned().collect::<BTreeSet<_>>();roots.is_disjoint(&eval_roots)&&content.is_disjoint(&eval_content)&&previous.is_disjoint(&held_inputs)}).collect::<Vec<_>>();
 let mut completed_composed=strings(&prior["actualCompletedComposedMechanismBindings"]);
 let mut composition_state=prior["actualSourceCompositionFrontier"].clone();let mut composition_complete=true;let mut composition_blocker=Value::Null;
 let eligible=if composed{
  let base=original_eligible.iter().map(|(w,(rule,roots,content,support))|composition_member(w,rule.clone(),roots.clone(),content.clone(),support.clone())).collect::<Vec<_>>();
  let allowance=if composition_state.is_null()||prior["actualCurrentCompositionRoleSearchComplete"]==true{(work/3).max(1).min(work)}else{0};
  let batch=composition::expand(&base,&composition_state,allowance,memory/4,cancel)?;
  composition_state=batch.cursor;composition_complete=batch.complete;composition_blocker=batch.blocker;work=work.saturating_sub(batch.used);
  batch.candidates.into_iter().filter(|m|!completed_composed.contains(&m.identity())).map(|m|{
   let body=json!(m);let cert=hash(&body);let pseudo=json!({"kind":"native-source-composed-conditional-hypothesis","witnessDigest":cert,"actualSourceCompositionBasis":{"digest":cert,"body":body},"actualSourceCompositionMechanismIdentity":m.identity(),"originalEvidenceReceipt":{"originalFitInputRelationPins":m.historical_inputs}});
   (pseudo,(m.rule,m.roots,m.content,m.support))
  }).collect::<Vec<_>>()
 }else{original_eligible.into_iter().map(|(w,proof)|(w.clone(),proof)).collect::<Vec<_>>()};
 let obligations=eligible.len().saturating_mul(pairs.len().saturating_mul(fit.len())).max(1)as u64;
 let quantum=(work/obligations).max(1);
 for(w,(rule,roots,content,support))in eligible{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: current relational mechanism transfer".into());}
  let cert=w["witnessDigest"].as_str().unwrap_or("").to_owned();if !seen_witnesses.insert(cert.clone()){continue;}let pending_before=pending.len();
  let template=if w["kind"]=="native-acquired-relational-concept-bridge"||w["kind"]=="native-source-composed-conditional-hypothesis"{rule.clone()}else{crate::cognition::research_investigation::role_transfer::portable_rule_template(&rule)};let contextual=crate::cognition::research_investigation::role_transfer::requires_contextual_binding(&template);
  for pair in &pairs{
   let fp=&pair.facts_port;let qp=&pair.query_port;let adapter=pair.adapter();let Some(rows)=pair.rows(fit,enumerate)else{continue;};
   let mut candidates=BTreeMap::<String,(semantic::Rule,Value)>::new();
   if !contextual&&rows.iter().any(|(_,q)|q.predicate==rule.conclusion.predicate&&q.negative==rule.conclusion.negative&&q.arguments.len()==rule.conclusion.arguments.len()){
    candidates.insert(hash(&json!([rule.premises,rule.conclusion])),(rule.clone(),json!({"actualExactNativeRelationVocabularyRebound":true})));
   }
   let exact_vocab=!contextual&&rows.iter().any(|(facts,target)|target.predicate==rule.conclusion.predicate&&target.negative==rule.conclusion.negative&&rule.premises.iter().all(|p|facts.iter().any(|f|p.index_key()==f.index_key())));
   let mut just_completed=vec![];
   for(facts,target)in &rows{
    let bridge=crate::cognition::research_investigation::role_transfer::representation_bridge_relevant(&template,facts,target);
    if !bridge&&(target.arguments.len()!=rule.conclusion.arguments.len()||exact_vocab&&target.predicate==rule.conclusion.predicate&&target.negative==rule.conclusion.negative){continue;}
    let key=if pair.adapted(){hash(&json!([cert,fp,qp,adapter,facts,target]))}else{hash(&json!([cert,fp,qp,facts,target]))};if complete_keys.contains(&key){continue;}
    if work==0{pending.push(json!({"originalInputOnlySearchKey":key,"originalWitnessDigest":cert,"currentFactsPort":fp,"currentQueryPort":qp,"actualOwnerGrantExhausted":true}));continue;}
    let allowance=quantum.min(work);
    let result=crate::cognition::research_investigation::role_transfer::propose_input_mappings_step(&template,facts,target,allowance,memory/4,cancel,cursors.get(&key))?;
    work=work.saturating_sub(result["used"].as_u64().unwrap_or(allowance));
    if result["complete"]!=true{cursors.insert(key.clone(),result["checkpoint"].clone());pending.push(json!({"originalInputOnlySearchKey":key,"originalWitnessDigest":cert,"currentFactsPort":fp,"currentQueryPort":qp,"actualPendingRoleSearch":result["actualPendingInputRoleSearchCount"],"actualResourceBlocker":result["blocker"]}));}
    else{just_completed.push((key,result["checkpoint"].clone()));}
    for r in result["candidateRules"].as_array().into_iter().flatten(){let Ok(current)=serde_json::from_value::<semantic::Rule>(r["actualCurrentExecutableCandidateRule"].clone())else{continue;};
     let identity=hash(&json!([current.premises,current.conclusion]));candidates.entry(identity).or_insert((current,json!({"actualCurrentInputOnlyRoleMappingDigest":r["mappingDigest"],"actualCurrentPremiseGraphWitness":r["actualOriginalInputRelationDigest"],"actualFreshContextualRoleBindingDigest":r["actualCurrentContextualRoleBindingDigest"],"actualFreshFieldRoleBindingDigest":r["actualCurrentFieldRoleBindingDigest"],"actualReversibleRepresentationRoleBridge":r["actualReversibleRepresentationRoleBridge"],"actualSourceConclusionRoleProjection":r["actualSourceConclusionRoleProjection"]})));
    }
   }
   let mut pair_memory_pending=false;
   for(_, (candidate,role_proof))in candidates{
    let identity=if pair.adapted(){hash(&json!([cert,fp,qp,adapter,candidate.premises,candidate.conclusion,enumerate]))}else if enumerate{hash(&json!([cert,fp,qp,candidate.premises,candidate.conclusion,"query-conclusion-enumeration"]))}else{hash(&json!([cert,fp,qp,candidate.premises,candidate.conclusion]))};
    let Ok(program)=wrapper(&candidate,pair,&identity,enumerate)else{continue;};
    let mut variants=vec![(identity.clone(),program,Value::Null)];
    // The existing source-owned conditional rule is a one-step candidate;
    // a source recurrent typed interface also permits a finite repeated
    // computation hypothesis. The same original fit and held evaluator
    // must establish whether that actually improves unfamiliar behavior.
    if let Ok((closure,basis))=recurrence::compile(&candidate,enumerate){
      let recurrent_identity=hash(&json!([identity,"source-finite-relational-recurrence",basis]));
      if let Ok(program)=wrapper_program(&closure,pair,&recurrent_identity){variants.push((recurrent_identity,program,basis));}
    }
    for(identity,program,recurrence_basis)in variants{
    let actual_digest=hash(&program);if out.contains_key(&actual_digest){continue;}
    let row=json!({"sourceRoot":format!("qualified-relational-operator:{identity}"),"sourceLineage":roots,"sourceContentLineage":content,"retainedSourceEvidence":support,
      "program":program,"actualConstructionOnlyRecursiveRelationRule":if recurrence_basis.is_object(){json!(candidate)}else{Value::Null},"inputTypes":{(fp.clone()):"array",(qp.clone()):"object"},"originalComputationDomainIdentity":hash(&json!([rule.premises,rule.conclusion])),
     "actualFrozenWholeGraphDonor":{"currentOutputType":mapping["outputType"],"actualRelationalComputationMode":if enumerate{"current-query-grounded-conditional-conclusion-enumeration"}else{"grounded-conditional-relation-proof"},"actualOriginalRelationalWitnessDigest":cert,"actualPriorHistoricalFactRelationInputPins":strings(&w["originalEvidenceReceipt"]["originalFitInputRelationPins"]).union(&strings(&w["originalEvidenceReceipt"]["originalIndependentHeldInputRelationPins"])).cloned().collect::<BTreeSet<_>>(),"actualOriginalPortableRuleProgramDigest":w["originalEvidenceReceipt"]["actualIndependentlyQualifiedOwnedProgramDigest"],"actualOriginalSourceMechanismKind":w["kind"],"actualSourceRecurrenceBasis":recurrence_basis,"actualSourceRecurrenceAlreadyIndependentlyQualified":false,"actualSourceCompositionBasis":w["actualSourceCompositionBasis"],"priorOwnedProgramAlreadyQualified":w["kind"]=="native-inductive-rule-outcome","actualOriginalSourceAttributedConceptArtifact":if w["kind"]=="native-attributed-explanation-mechanism"{w["artifactIdentity"].clone()}else{Value::Null},"actualCurrentValueFreeConditionalRule":crate::cognition::research_investigation::role_transfer::portable_rule_template(&candidate),"actualCurrentExecutableRuleDigest":hash(&json!(candidate)),"actualCurrentFactsPort":fp,"actualCurrentQueryPort":qp,"actualCurrentInputOnlyRoleCorrespondence":role_proof,"actualCurrentRawRelationRecordAdapter":adapter,"historicalValuesReused":false,"freshIndependentQualificationEstablished":false},
     "actualAcquisitionSourceKind":"source-qualified-relational-native-computation"});
    // Admit the actual serialized donor corpus under the existing memory
    // grant. No hard intrinsic bound on relation/pattern alternatives.
    let bytes=out.values().map(|r|r.to_string().len()as u64).sum::<u64>().saturating_add(row.to_string().len()as u64);
    if bytes.saturating_mul(8)>memory{memory_pending=true;pair_memory_pending=true;pending.push(json!({"originalWitnessDigest":cert,"actualDonorMemoryGrantExhausted":true,"minimumEstimatedBytes":bytes.saturating_mul(8)}));continue;}
    out.insert(actual_digest,row);
    }
   }
   for(key,cursor)in just_completed{if pair_memory_pending{cursors.insert(key,cursor);}else{cursors.remove(&key);complete_keys.insert(key);}}
  }
  if composed&&pending.len()==pending_before{if let Some(id)=w["actualSourceCompositionMechanismIdentity"].as_str(){completed_composed.insert(id.into());}}
 }
 let rows=out.into_values().collect::<Vec<_>>();let study=json!({"schema":"asterion.control.current-relational-program-donor-study/1","actualHostRevalidatedWitnessDigests":seen_witnesses,"actualDonorCandidateDigests":rows.iter().map(hash).collect::<Vec<_>>(),"actualUnresolvedResourceFrontier":pending,"actualCompletedInputRoleSearchKeys":complete_keys,"actualInputRoleSearchCheckpoints":cursors,"actualConstructionRoleSearchComplete":pending.is_empty()&&!memory_pending,"actualSourceCompositionFrontier":composition_state,"actualCompletedComposedMechanismBindings":completed_composed,"actualCurrentCompositionRoleSearchComplete":pending.is_empty()&&!memory_pending,"actualOriginalCompositionSearchComplete":composition_complete,"actualOriginalCompositionResourceBlocker":composition_blocker,"actualFitInputsOnlyUsedToConstructRoleMappings":true,"actualOriginalQueryInputContaminationCount":contaminated_pairs,"actualOriginalRelationRecordLayoutCandidateCount":pairs.len(),"actualOriginalAdaptedRelationLayoutCandidateCount":pairs.iter().filter(|p|p.adapted()).count(),"actualHeldSourceLabelsConsulted":false,"historicalOutcomeValuesReused":false,"activationAuthorized":false,"externalEffectsAuthorized":false});
 Ok((rows,study))
}

/// Identify actually selected complete donor productions; availability or
/// a shared grammar helper is not independent acquired competence.
pub(super) fn qualification(study:&Value,corpus:&Value,candidate:&Value,assessment:&Value)->Value{
 if study.is_null(){return Value::Null;}
 let mut report=study.clone();if let Some(context)=report.get_mut("actualContextRoleStudy").and_then(Value::as_object_mut){if let Some(cursor)=context.remove("actualContextRoleSearchCursor"){context.insert("actualContextRoleSearchFrontierDigest".into(),json!(hash(&cursor)));}}if let Some(o)=report.as_object_mut(){o.remove("actualInputRoleSearchCheckpoints");o.remove("actualCompletedInputRoleSearchKeys");if let Some(frontier)=o.remove("actualSourceCompositionFrontier"){if frontier.is_object(){o.insert("actualCompactSourceCompositionFrontierReceipt".into(),json!({"actualExactConstructionFrontierDigest":hash(&frontier),"actualComposedMechanismCount":frontier["generated"].as_array().map(Vec::len).unwrap_or(0),"actualSearchComplete":frontier["complete"],"historicalValuesRetained":false}));}}}
 let passed=assessment["state"]=="evaluated"&&assessment["passed"]==true&&assessment["programDigest"]==candidate["programDigest"];
 let derivation=strings(&candidate["productionDerivation"]);let mut receipts=vec![];
 for row in corpus.as_array().into_iter().flatten().filter(|r|r["actualAcquisitionSourceKind"]=="source-qualified-relational-native-computation"){
  let program=&row["program"];let id=format!("whole-graph-{}",&hash(program)[..20]);
  let selected=derivation.contains(&id)||candidate["program"]["body"]==program["body"]&&program["functions"].as_object().is_some_and(|m|m.iter().all(|(k,f)|candidate["program"]["functions"].get(k)==Some(f)));
  let exact_recurrence=selected&&passed&&candidate["program"]==*program&&row["actualFrozenWholeGraphDonor"]["actualSourceRecurrenceBasis"].is_object();
  receipts.push(json!({"actualOriginalRelationalWitnessDigest":row["actualFrozenWholeGraphDonor"]["actualOriginalRelationalWitnessDigest"],"actualOriginalSourceMechanismKind":row["actualFrozenWholeGraphDonor"]["actualOriginalSourceMechanismKind"],"actualSelectedSourceRecurrenceBasis":if exact_recurrence{row["actualFrozenWholeGraphDonor"]["actualSourceRecurrenceBasis"].clone()}else{Value::Null},"actualIndependentRecurrentBehaviorQualified":exact_recurrence,"actualSourceRecurrenceComponentPresent":selected&&row["actualFrozenWholeGraphDonor"]["actualSourceRecurrenceBasis"].is_object(),"actualRelationalComputationMode":row["actualFrozenWholeGraphDonor"]["actualRelationalComputationMode"],"actualDonorProgramDigest":hash(program),"actualWholeDonorProductionId":id,"actuallySelectedExecutableCompetence":selected,"actualIndependentQualificationEstablished":selected&&passed,"actualFreshIndependentAssessmentDigest":if selected&&passed{assessment["resultDigest"].clone()}else{Value::Null}}));
 }
 report["actualCurrentSelectedRelationalDonorQualifications"]=json!(receipts);report
}

/// Once the complete pure relation program has been frozen from its actual
/// fit execution, independently establish mapped source input identities.
/// Different raw source wrappers or query-variable spellings cannot turn
/// an already seen logical query/fact input into fresh qualification.
pub(super) fn protected_mapped_inputs(q:&Value,corpus:&Value,candidate:&Value,fit:&[Value],held:&[Value],cancel:&AtomicBool)->R<Value>{
 let spec=&candidate["actualFrozenRelationalDonor"];if spec.is_null(){return Ok(Value::Null);}
 let selected=corpus.as_array().into_iter().flatten().find(|r|r["sourceRoot"]==spec["sourceRoot"]&&r["program"]==candidate["program"]&&r["actualFrozenWholeGraphDonor"]==spec["actualOriginalRoleAndRepresentationBinding"]).ok_or("E_INTEGRITY: exact selected source relational donor unavailable")?;
 if spec["programContentSha256"]!=hash(&candidate["program"]){return Err("E_INTEGRITY: frozen original relation executable changed".into());}
 let source=&selected["actualFrozenWholeGraphDonor"];if source["actualOriginalRelationalWitnessDigest"]!=spec["sourceWitnessDigest"]{return Err("E_INTEGRITY: frozen original relational source scope changed".into());}
 if source["actualCurrentContextRepresentationBinding"].is_object(){return super::context_donors::protected(q,selected,candidate,fit,held,cancel);}
 let history=if source["actualSourceCompositionBasis"].is_object(){
  let receipt=&source["actualSourceCompositionBasis"];if receipt["digest"]!=spec["sourceWitnessDigest"]{return Err("E_INTEGRITY: frozen original composed relation identity changed".into());}
  let members=strings(&receipt["body"]["witnesses"]);let base=q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().into_iter().flatten().filter(|w|w["witnessDigest"].as_str().is_some_and(|id|members.contains(id))).filter_map(|w|{let(rule,roots,content,support)=proof(w,false)?;Some(composition_member(w,rule,roots,content,support))}).collect::<Vec<_>>();
  let m=composition::replay(&base,receipt)?;
  if m.witnesses!=members||m.roots!=strings(&selected["sourceLineage"])||m.content!=strings(&selected["sourceContentLineage"])||json!(m.support)!=selected["retainedSourceEvidence"]{return Err("E_PROVENANCE: frozen original composed relation source lineage changed".into());}
  m.historical_inputs
 }else{
  let witness=q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().into_iter().flatten().find(|w|w["witnessDigest"]==spec["sourceWitnessDigest"]).ok_or("E_PROVENANCE: selected original relational source witness unavailable")?;
  if proof(witness,false).is_none(){return Err("E_PROVENANCE: original relational source candidate evidence changed".into());}
  strings(&witness["originalEvidenceReceipt"]["originalFitInputRelationPins"]).union(&strings(&witness["originalEvidenceReceipt"]["originalIndependentHeldInputRelationPins"])).cloned().collect::<BTreeSet<_>>()
 };
 let adapter=&source["actualCurrentRawRelationRecordAdapter"];
 let facts_encoding=if adapter.is_object(){serde_json::from_value::<Option<Encoding>>(adapter["actualFactsRecordRoleEncoding"].clone()).map_err(|e|e.to_string())?}else{None};
 let query_encoding=if adapter.is_object(){serde_json::from_value::<Option<Encoding>>(adapter["actualQueryRecordRoleEncoding"].clone()).map_err(|e|e.to_string())?}else{None};
 let pair=InputPair{facts_port:source["actualCurrentFactsPort"].as_str().ok_or("E_INTEGRITY: frozen facts input port")?.to_owned(),query_port:source["actualCurrentQueryPort"].as_str().ok_or("E_INTEGRITY: frozen query input port")?.to_owned(),facts_encoding,query_encoding};
 let enumerate=source["actualRelationalComputationMode"]=="current-query-grounded-conditional-conclusion-enumeration";
 if source["actualSourceRecurrenceBasis"].is_object(){
  // Reconstruct the exact finite recursive native program from the
  // selected current role binding, not from a self-described program.
  let rule:semantic::Rule=serde_json::from_value(selected["actualConstructionOnlyRecursiveRelationRule"].clone()).map_err(|e|e.to_string())?;
  if source["actualCurrentExecutableRuleDigest"]!=hash(&json!(rule)){return Err("E_INTEGRITY: selected original recursive rule changed".into());}
  let(program,basis)=recurrence::compile(&rule,enumerate)?;
  let namespace=selected["sourceRoot"].as_str().and_then(|r|r.strip_prefix("qualified-relational-operator:")).ok_or("E_INTEGRITY: original recursive program namespace")?;
  if basis!=source["actualSourceRecurrenceBasis"]||wrapper_program(&program,&pair,namespace)?!=candidate["program"]{return Err("E_INTEGRITY: selected original source recurrence semantic replay changed".into());}
 }

 let observed_rule=serde_json::from_value::<semantic::Rule>(source["actualCurrentValueFreeConditionalRule"].clone()).ok();

 let mut fit_pins=BTreeSet::new();let mut held_pins=BTreeSet::new();let mut fit_witnesses=vec![];let mut held_witnesses=vec![];let mut overlaps=vec![];
 for (is_held,rows) in [(false,fit),(true,held)]{
  for row in rows{
   if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: protected mapped original relation input identity".into());}
   if row["partition"]!=(if is_held{"evaluation"}else{"fit"}){return Err("E_SCOPE: protected native relation input partition changed".into());}
   let facts=pair.actual_facts(row).ok_or("E_EVIDENCE: current original source omits frozen raw relation fact role")?;let query=pair.actual_query(row,enumerate).ok_or("E_EVIDENCE: current original source omits frozen raw relation query role")?;
   let facts_pin=semantic::original_relational_input_pin(&facts)?;let query_pin=semantic::relational_context_identity::anonymous_query_pin(&query);let combined=hash(&json!([facts_pin,query_pin]));
   let mut identity=json!({"originalCaseId":row["id"],"originalSourceRoot":row["sourceRoot"],"actualCanonicalOriginalFactRelationDigest":facts_pin,"actualAnonymousOriginalQueryRoleDigest":query_pin,"actualMappedNativeRelationInputDigest":combined});
   if let Some(rule)=observed_rule.as_ref(){identity["actualObservedRelationInterfaceShapes"]=json!(observed_interface::project(rule,facts.iter().cloned().chain(std::iter::once(query.clone()))));}
   if is_held{
    let overlap=fit_pins.contains(&combined)||history.contains(&facts_pin)||!held_pins.insert(combined)||known_query(&facts,&query);
    identity["actualRepeatedOrTargetContaminatedInput"]=json!(overlap);if overlap{overlaps.push(identity.clone());}held_witnesses.push(identity);
   }else{fit_pins.insert(combined);fit_witnesses.push(identity);}
  }
 }
 let novel=overlaps.is_empty()&&fit_pins.len()>=2&&held_pins.len()>=2;
 let body=json!({"schema":"asterion.control.protected-mapped-native-relational-input-identities/1","actualOriginalSourceWitnessDigest":spec["sourceWitnessDigest"],"actualFrozenExecutableProgramContentSha256":spec["programContentSha256"],"actualMappedOriginalFitInputWitnesses":fit_witnesses,"actualMappedIndependentInputWitnesses":held_witnesses,"actualRepeatedOrContaminatedOriginalInputs":overlaps,
  "actualDistinctMappedFitInputCount":fit_pins.len(),"actualDistinctMappedIndependentInputCount":held_pins.len(),"actualIndependentMappedRelationInputsNovelWithinOriginalScope":novel,"actualQueryVariableSpellingsExcludedFromInputIdentity":true,"independentOutcomeLabelsRead":false,"heldIdentityUsedToSelectAlternativeMechanism":false,"externalEffectsAuthorized":false});
 Ok(json!({"digest":hash(&body),"body":body}))
}

/// Retain the selected current rule topology only after the actual frozen
/// wrapper passed novel independent mapped inputs. No historical literal
/// or authored expected value becomes a future reasoning premise.
pub(super) fn acquired_concept_bridge(v:&Value,outcome:&Value,source_rows:&[Value])->Value{
 let candidate=&v["candidate"];let spec=&candidate["actualFrozenRelationalDonor"];
 if !spec.is_object(){return Value::Null;}
 let Some(row)=v["corpus"].as_array().into_iter().flatten().find(|r|r["sourceRoot"]==spec["sourceRoot"]&&r["program"]==candidate["program"]&&r["actualFrozenWholeGraphDonor"]==spec["actualOriginalRoleAndRepresentationBinding"])else{return Value::Null;};
 let donor=&row["actualFrozenWholeGraphDonor"];let assessment=&v["assessment"];let identities=&v["actualProtectedMappedRelationalInputIdentityStudy"];let identity=&identities["body"];let experience=&outcome["body"];
 if donor["actualOriginalRelationalWitnessDigest"]!=spec["sourceWitnessDigest"]||spec["programContentSha256"]!=hash(&candidate["program"])||identities["digest"]!=hash(identity)||identity["actualFrozenExecutableProgramContentSha256"]!=spec["programContentSha256"]||identity["actualIndependentMappedRelationInputsNovelWithinOriginalScope"]!=true||
 assessment["state"]!="evaluated"||assessment["passed"]!=true||assessment["programDigest"]!=candidate["programDigest"]||experience["independentActualBehaviorPassed"]!=true||outcome["digest"]!=hash(experience)||experience["actualNativeAssessmentDigest"]!=assessment["resultDigest"]{return Value::Null;}
 let Some(mut rule)=serde_json::from_value::<semantic::Rule>(donor["actualCurrentValueFreeConditionalRule"].clone()).ok()else{return Value::Null;};
 if rule.epistemic!=semantic::Epistemic::Hypothesis{return Value::Null;}
 let mut fit=strings(&experience["originalConstructionSourcePins"]);let mut held=strings(&experience["originalIndependentSourcePins"]);let original_roots=strings(&experience["sourceDependencies"]);
 if fit.is_empty()||held.is_empty()||!fit.is_disjoint(&held)||original_roots.is_empty(){return Value::Null;}
 // All original sources admitted to the current native acquisition are
 // conservative construction exposure, except exact current held sources.
 // Retain original root/hash/scope identities; no corpus bytes survive.
 let mut source_identities=BTreeMap::<String,Value>::new();
 for r in source_rows{
  let (Some(root),Some(pin),Some(scope))=(r["sourceId"].as_str(),r["sourceSha256"].as_str().filter(|x|hex(x)),r["sourceScopeDigest"].as_str().filter(|x|hex(x)))else{return Value::Null;};
  let independent=r["supportKind"]=="independent-assessment";let upstream=strings(&r["originalIndependentWitnessSha256s"]);
  let row=json!({"sourceRoot":root,"sourceSha256":pin,"sourceScopeDigest":scope,"partition":if independent{"held"}else{"fit"},"originalIndependentWitnessSha256s":upstream});
  if let Some(old)=source_identities.get_mut(root){if old["sourceSha256"]!=pin||old["sourceScopeDigest"]!=scope||old["partition"]!=row["partition"]{return Value::Null;}let mut merged=strings(&old["originalIndependentWitnessSha256s"]);merged.extend(upstream.iter().cloned());old["originalIndependentWitnessSha256s"]=json!(merged);}else{source_identities.insert(root.into(),row);}
  let content=if independent{&mut held}else{&mut fit};content.insert(pin.into());content.insert(scope.into());content.extend(upstream);
 }
 if !fit.is_disjoint(&held)||source_identities.keys().cloned().collect::<BTreeSet<_>>()!=original_roots{return Value::Null;}
 let fit_rows=&identity["actualMappedOriginalFitInputWitnesses"];let held_rows=&identity["actualMappedIndependentInputWitnesses"];
 let mut fit_rel=fit_rows.as_array().into_iter().flatten().filter_map(|r|r["actualCanonicalOriginalFactRelationDigest"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 let held_rel=held_rows.as_array().into_iter().flatten().filter_map(|r|r["actualCanonicalOriginalFactRelationDigest"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 fit_rel.extend(strings(&donor["actualPriorHistoricalFactRelationInputPins"]));
 let Some(results)=assessment["results"].as_array()else{return Value::Null;};
 if results.len()!=held_rows.as_array().map(Vec::len).unwrap_or(0)||results.iter().any(|r|r["passed"]!=true||!held_rows.as_array().into_iter().flatten().any(|i|i["originalCaseId"]==r["observation"]&&i["originalSourceRoot"]==r["sourceRoot"])){return Value::Null;}
 let positive=results.iter().filter(|r|r["actual"]==true||r["actual"].as_array().is_some_and(|a|!a.is_empty())).count();
 if positive==0||fit_rel.is_empty()||held_rel.is_empty()||!fit_rel.is_disjoint(&held_rel){return Value::Null;}
 let mut comparisons=Vec::new();for result in results{
  let Some(mapped)=held_rows.as_array().into_iter().flatten().find(|r|r["originalCaseId"]==result["observation"]&&r["originalSourceRoot"]==result["sourceRoot"])else{return Value::Null;};
  let Some(source)=result["sourceRoot"].as_str().and_then(|id|source_identities.get(id))else{return Value::Null;};
  if source["partition"]!="held"{return Value::Null;}
  let case=semantic::relational_context_identity::original_record_case(source["sourceSha256"].as_str().unwrap_or(""),mapped["actualCanonicalOriginalFactRelationDigest"].as_str().unwrap_or(""),mapped["actualAnonymousOriginalQueryRoleDigest"].as_str().unwrap_or(""),&result["actual"]);
  comparisons.push(json!({"sourceSha256":source["sourceSha256"],"actualMappedNativeRelationInputDigest":mapped["actualMappedNativeRelationInputDigest"],"actualObservedCompleteOutcomeDigest":hash(&result["actual"]),"actualExactIndependentRelationalCase":case,"actualFullOutcomeMatched":true}));
 }
 // Preserve current predicate/variable structure. The rule has no
 // original literals or record keys; sources are the exact scope roots.
 rule.sources=original_roots.iter().cloned().collect();
 rule.id=format!("source-acquired-concept:{}",hash(&json!([rule.premises,rule.conclusion])));
 let actual_observed_interfaces=observed_interface::consolidate(&rule,fit_rows,held_rows,results);
 let body=json!({"schema":"asterion.control.independently-acquired-relational-concept-bridge/1","conditionalCandidateRule":rule,"actualSourceObservedRelationInterfaces":actual_observed_interfaces,"actualSourceQualifiedRecurrenceBasis":donor["actualSourceRecurrenceBasis"],"actualIndependentRecurrentBehaviorQualified":donor["actualSourceRecurrenceBasis"].is_object(),"actualCurrentExecutableRuleDigest":donor["actualCurrentExecutableRuleDigest"],"actualOriginalSourceWitnessDigest":spec["sourceWitnessDigest"],"actualSelectedNativeProgramDigest":candidate["programDigest"],"actualSelectedNativeProgramContentSha256":spec["programContentSha256"],"actualIndependentAssessmentDigest":assessment["resultDigest"],"actualFrozenAssessmentEvidenceDigest":assessment["evidenceDigest"],"actualMappedInputIdentityProofDigest":identities["digest"],"actualUnifiedExperienceOutcomeDigest":outcome["digest"],"originalSourceDependencies":original_roots,"actualOriginalSourceIdentities":source_identities.into_values().collect::<Vec<_>>(),"actualCompactIndependentWrapperComparisons":comparisons,"constructionContentPins":fit,"independentHeldContentPins":held,"originalFitInputRelationPins":fit_rel,"originalIndependentHeldInputRelationPins":held_rel,"actualSupportingConditionalCount":positive,"actualContraryConditionalCount":0,"actualIndependentWrapperBehaviorPassed":true,"actualPriorCanonicalRuleProgramIndependentlyQualified":false,"actualCurrentContextRequiresFreshBindingAndProof":true,"conditionalMechanismNotSemanticTruth":true,"historicalValuesRetained":false,"activationAuthorized":false,"externalEffectsAuthorized":false});
 json!({"digest":hash(&body),"body":body})
}
