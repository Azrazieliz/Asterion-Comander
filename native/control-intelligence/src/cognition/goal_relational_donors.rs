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
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn query_atom(v:&Value,grounded:bool)->Option<semantic::Atom>{let a=serde_json::from_value::<semantic::Atom>(v.clone()).ok()?;if a.validate(grounded).is_err()||json!(a)!=*v{return None;}Some(a)}
fn atom(v:&Value)->Option<semantic::Atom>{query_atom(v,true)}
fn known_query(facts:&[semantic::Atom],query:&semantic::Atom)->bool{facts.iter().any(|f|semantic::unify_atom(query,f,&mut semantic::Bindings::new()).unwrap_or(false)||semantic::unify_atom(&query.opposite(),f,&mut semantic::Bindings::new()).unwrap_or(false))}
fn facts(v:&Value)->Option<Vec<semantic::Atom>>{v.as_array()?.iter().map(atom).collect()}
fn paths(v:&Value,at:&str,out:&mut BTreeSet<String>){if !at.is_empty(){out.insert(at.to_owned());}if let Some(o)=v.as_object(){for(k,v)in o{paths(v,&format!("{at}/{}",k.replace('~',"~0").replace('/',"~1")),out);}}}
fn proof(w:&Value)->Option<(semantic::Rule,BTreeSet<String>,BTreeSet<String>,Vec<Value>)>{
 let mut body=w.clone();let seal=body.as_object_mut()?.remove("witnessDigest")?;
 if seal!=hash(&body)||w["familyDigest"]!=hash(&w["typedFamily"])||w["independentQualificationEstablished"]!=true||w["historicalValuesRetained"]!=false||w["externalEffectsAuthorized"]!=false{return None;}
 let inductive=w["kind"]=="native-inductive-rule-outcome"&&w["epistemicState"]=="independently-qualified-conditional-relation-mechanism";
 let attributed=w["kind"]=="native-attributed-explanation-mechanism"&&w["epistemicState"]=="independently-supported-source-attributed-explanation-mechanism";
 if !inductive&&!attributed{return None;}
 let e=&w["originalEvidenceReceipt"];let rule=serde_json::from_value::<semantic::Rule>(e["conditionalCandidateRule"].clone()).ok()?;
 if rule.epistemic!=semantic::Epistemic::Hypothesis||semantic::validate_rule(&rule).is_err(){return None;}
 let mut roots=strings(&w["sourceDependencies"]);if roots.len()!=1||!roots.iter().all(|r|r.starts_with("reviewed-work:")){return None;}
 let original=strings(&e["originalSourceDependencies"]);let rule_roots=rule.sources.iter().cloned().collect::<BTreeSet<_>>();
 if original.is_empty()||rule_roots.is_empty()||!rule_roots.is_subset(&original){return None;}roots.extend(original.iter().cloned());
 let fit=strings(&e["constructionContentPins"]);let held=strings(&e["independentHeldContentPins"]);let content=fit.union(&held).cloned().collect::<BTreeSet<_>>();
 if fit.is_empty()||held.is_empty()||!fit.is_disjoint(&held)||content!=strings(&w["originalEvidenceContentPins"])||!content.iter().all(|p|hex(p)){return None;}
 let fit_inputs=strings(&e["originalFitInputRelationPins"]);let held_inputs=strings(&e["originalIndependentHeldInputRelationPins"]);
 if fit_inputs.is_empty()||held_inputs.is_empty()||!fit_inputs.is_disjoint(&held_inputs){return None;}
 if inductive{
  if e["conditionalMechanismNotSemanticTruth"]!=true||rule.id.strip_prefix("source-induced:")!=w["artifactIdentity"].as_str()||rule_roots!=original{return None;}
  let digest=e["actualIndependentlyQualifiedOwnedProgramDigest"].as_str()?;semantic::rule_program::reopen_qualified_rule(&rule,digest).ok()?;
  if e["actualOwnedProgramIndependentComparisonCount"].as_u64().unwrap_or(0)<2||e["actualOwnedProgramIndependentComparisonDigests"].as_array().is_none_or(|a|a.len()as u64!=e["actualOwnedProgramIndependentComparisonCount"].as_u64().unwrap_or(0)||a.iter().any(|p|!p.as_str().is_some_and(hex))){return None;}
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
  if attributed{let partition=if r["partition"]=="held"{&held}else{&fit};if !partition.contains(pin)||!partition.contains(scope)||!upstream.is_subset(partition)||r["partition"]=="held"&&rule_roots.contains(id){return None;}}
  support.push(json!({"sourceId":id,"sourceSha256":pin,"sourceScopeDigest":scope,"originalIndependentWitnessSha256s":upstream,"supportKind":"source-operator"}));
 }
 if seen!=original{return None;}Some((rule,roots,content,support))
}
pub(super) fn scope_pins(q:&Value)->BTreeSet<String>{q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().into_iter().flatten().filter(|w|proof(w).is_some()).filter_map(|w|w["witnessDigest"].as_str().map(str::to_owned)).collect()}
fn wrapper(rule:&semantic::Rule,fp:&str,qp:&str,namespace:&str,enumerate:bool)->R<Value>{
 let p=if enumerate{semantic::rule_program::compile_query_results(rule)?}else{semantic::rule_program::compile_rule(rule)?};let(functions,call)=engineering::link_pure_mechanism(&p,namespace)?;
 let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,
  "body":{"op":"call","name":call,"args":[{"op":"record","fields":{"facts":{"op":"input","path":fp},"query":{"op":"input","path":qp}}}]}});
 engineering::validate_owned_execution(&program)?;Ok(program)
}
fn input_pairs(fit:&[Value],enumerate:bool)->Vec<(String,String,Vec<(Vec<semantic::Atom>,semantic::Atom)>)>{
 let Some(first)=fit.first()else{return vec![]};let mut all=BTreeSet::new();paths(&first["input"],"", &mut all);
 let mut containers=Vec::new();let mut goals=Vec::new();
 for path in all{if let Some(rows)=fit.iter().map(|r|facts(r["input"].pointer(&path)?)).collect::<Option<Vec<_>>>(){if rows.iter().any(|a|!a.is_empty()){containers.push((path.clone(),rows));}}
 if let Some(rows)=fit.iter().map(|r|query_atom(r["input"].pointer(&path)?,!enumerate)).collect::<Option<Vec<_>>>(){goals.push((path,rows));}}
 let mut out=vec![];for(fp,relations)in &containers{for(qp,queries)in &goals{if fp==qp||fp.starts_with(&(qp.clone()+"/"))||qp.starts_with(&(fp.clone()+"/")){continue;}
  let rows=relations.iter().cloned().zip(queries.iter().cloned()).collect::<Vec<_>>();if rows.iter().any(|(facts,q)|known_query(facts,q)){continue;}
  out.push((fp.clone(),qp.clone(),rows));}}
 out
}
pub(super) fn supports_mapping(mapping:&Value)->bool{
 if mapping["outputType"]=="boolean"{return true;}
 let item=&mapping["outputShape"]["item"];let fields=&item["fields"];
 mapping["outputType"]=="array"&&mapping["outputShape"]["kind"]=="array"&&item["kind"]=="record"&&fields["predicate"]["kind"]=="string"&&fields["negative"]["kind"]=="boolean"&&fields["arguments"]["kind"]=="array"
}
pub(super) fn collect(q:&Value,mapping:&Value,fit:&[Value],held:&[Value],prior_rows:&[Value],prior:&Value,cancel:&AtomicBool)->R<(Vec<Value>,Value)>{
 if !supports_mapping(mapping){return Ok((vec![],Value::Null));}
 let enumerate=mapping["outputType"]=="array";let mut pairs=input_pairs(fit,enumerate);
 // Selection never sees held outcomes. Reject an original relation/query
 // input interface if a protected held input already contains the queried
 // conclusion (or explicit opposite), which cannot independently assess
 // discovery of that relation. The rest of the goal workflow remains open.
 let input_pair_count=pairs.len();
 if enumerate{pairs.retain(|(fp,qp,_)|!held.iter().any(|r|{let a=r["input"].pointer(fp).and_then(facts);let b=r["input"].pointer(qp).and_then(|v|query_atom(v,false));a.zip(b).is_some_and(|(facts,query)|known_query(&facts,&query))}));}
 let contaminated_pairs=input_pair_count.saturating_sub(pairs.len());
 if pairs.is_empty(){return Ok((vec![],if contaminated_pairs==0{Value::Null}else{json!({"actualConstructionRoleSearchComplete":true,"actualOriginalQueryInputContaminationCount":contaminated_pairs,"actualHeldSourceLabelsConsulted":false,"externalEffectsAuthorized":false})}));}
 let eval_roots=strings(&q["evaluationSourceIds"]);let eval_content=q["sourceObservations"].as_array().into_iter().flatten().filter(|r|r["sourceId"].as_str().is_some_and(|s|eval_roots.contains(s))).flat_map(super::witness_pins).collect::<BTreeSet<_>>();
 // Only normalized held input identities are inspected for leakage;
 // their outcomes are never passed to construction or role mapping.
 let mut held_inputs=BTreeSet::new();for(fp,_,_)in &pairs{for row in held{if let Some(current)=row["input"].pointer(fp).and_then(facts){held_inputs.insert(semantic::original_relational_input_pin(&current)?);}}}

 let mut out=prior_rows.iter().map(|r|(hash(&r["program"]),r.clone())).collect::<BTreeMap<_,_>>();let mut seen_witnesses=BTreeSet::new();let mut pending=Vec::new();
 let mut complete_keys=strings(&prior["actualCompletedInputRoleSearchKeys"]);
 let mut cursors=prior["actualInputRoleSearchCheckpoints"].as_object().cloned().unwrap_or_default();
 let mut memory_pending=false;
 let grant=q["grant"]["work"].as_u64().or_else(||q["grant"]["steps"].as_u64()).unwrap_or(4096);
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let mut work=grant/3;
 let witnesses=q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let eligible=witnesses.iter().filter_map(|w|Some((w,proof(w)?))).filter(|(w,(_,roots,content,_))|{let e=&w["originalEvidenceReceipt"];let previous=strings(&e["originalFitInputRelationPins"]).union(&strings(&e["originalIndependentHeldInputRelationPins"])).cloned().collect::<BTreeSet<_>>();roots.is_disjoint(&eval_roots)&&content.is_disjoint(&eval_content)&&previous.is_disjoint(&held_inputs)}).collect::<Vec<_>>();
 let obligations=eligible.len().saturating_mul(pairs.iter().map(|(_,_,r)|r.len()).sum::<usize>()).max(1)as u64;
 let quantum=(work/obligations).max(1);
 for(w,(rule,roots,content,support))in eligible{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: current relational mechanism transfer".into());}
  let cert=w["witnessDigest"].as_str().unwrap_or("").to_owned();if !seen_witnesses.insert(cert.clone()){continue;}
  let template=crate::cognition::research_investigation::role_transfer::portable_rule_template(&rule);let contextual=crate::cognition::research_investigation::role_transfer::requires_contextual_binding(&template);
  for(fp,qp,rows)in &pairs{
   let mut candidates=BTreeMap::<String,(semantic::Rule,Value)>::new();
   if !contextual&&rows.iter().any(|(_,q)|q.predicate==rule.conclusion.predicate&&q.negative==rule.conclusion.negative&&q.arguments.len()==rule.conclusion.arguments.len()){
    candidates.insert(hash(&json!([rule.premises,rule.conclusion])),(rule.clone(),json!({"actualExactNativeRelationVocabularyRebound":true})));
   }
   let exact_vocab=!contextual&&rows.iter().any(|(facts,target)|target.predicate==rule.conclusion.predicate&&target.negative==rule.conclusion.negative&&rule.premises.iter().all(|p|facts.iter().any(|f|p.index_key()==f.index_key())));
   let mut just_completed=vec![];
   for(facts,target)in rows{
    let bridge=crate::cognition::research_investigation::role_transfer::representation_bridge_relevant(&template,facts,target);
    if !bridge&&(target.arguments.len()!=rule.conclusion.arguments.len()||exact_vocab&&target.predicate==rule.conclusion.predicate&&target.negative==rule.conclusion.negative){continue;}
    let key=hash(&json!([cert,fp,qp,facts,target]));if complete_keys.contains(&key){continue;}
    if work==0{pending.push(json!({"originalInputOnlySearchKey":key,"originalWitnessDigest":cert,"currentFactsPort":fp,"currentQueryPort":qp,"actualOwnerGrantExhausted":true}));continue;}
    let allowance=quantum.min(work);
    let result=crate::cognition::research_investigation::role_transfer::propose_input_mappings_step(&template,facts,target,allowance,memory/4,cancel,cursors.get(&key))?;
    work=work.saturating_sub(result["used"].as_u64().unwrap_or(allowance));
    if result["complete"]!=true{cursors.insert(key.clone(),result["checkpoint"].clone());pending.push(json!({"originalInputOnlySearchKey":key,"originalWitnessDigest":cert,"currentFactsPort":fp,"currentQueryPort":qp,"actualPendingRoleSearch":result["actualPendingInputRoleSearchCount"],"actualResourceBlocker":result["blocker"]}));}
    else{just_completed.push((key,result["checkpoint"].clone()));}
    for r in result["candidateRules"].as_array().into_iter().flatten(){let Ok(current)=serde_json::from_value::<semantic::Rule>(r["actualCurrentExecutableCandidateRule"].clone())else{continue;};
     let identity=hash(&json!([current.premises,current.conclusion]));candidates.entry(identity).or_insert((current,json!({"actualCurrentInputOnlyRoleMappingDigest":r["mappingDigest"],"actualCurrentPremiseGraphWitness":r["actualOriginalInputRelationDigest"],"actualFreshContextualRoleBindingDigest":r["actualCurrentContextualRoleBindingDigest"],"actualFreshFieldRoleBindingDigest":r["actualCurrentFieldRoleBindingDigest"],"actualReversibleRepresentationRoleBridge":r["actualReversibleRepresentationRoleBridge"]})));
    }
   }
   let mut pair_memory_pending=false;
   for(_, (candidate,role_proof))in candidates{
    let identity=if enumerate{hash(&json!([cert,fp,qp,candidate.premises,candidate.conclusion,"query-conclusion-enumeration"]))}else{hash(&json!([cert,fp,qp,candidate.premises,candidate.conclusion]))};
    let Ok(program)=wrapper(&candidate,fp,qp,&identity,enumerate)else{continue;};
    let actual_digest=hash(&program);if out.contains_key(&actual_digest){continue;}
    let row=json!({"sourceRoot":format!("qualified-relational-operator:{identity}"),"sourceLineage":roots,"sourceContentLineage":content,"retainedSourceEvidence":support,
     "program":program,"inputTypes":{(fp.clone()):"array",(qp.clone()):"object"},"originalComputationDomainIdentity":hash(&json!([rule.premises,rule.conclusion])),
     "actualFrozenWholeGraphDonor":{"currentOutputType":mapping["outputType"],"actualRelationalComputationMode":if enumerate{"current-query-grounded-conditional-conclusion-enumeration"}else{"grounded-conditional-relation-proof"},"actualOriginalRelationalWitnessDigest":cert,"actualOriginalPortableRuleProgramDigest":w["originalEvidenceReceipt"]["actualIndependentlyQualifiedOwnedProgramDigest"],"actualOriginalSourceMechanismKind":w["kind"],"priorOwnedProgramAlreadyQualified":w["kind"]=="native-inductive-rule-outcome","actualOriginalSourceAttributedConceptArtifact":if w["kind"]=="native-attributed-explanation-mechanism"{w["artifactIdentity"].clone()}else{Value::Null},"actualCurrentFactsPort":fp,"actualCurrentQueryPort":qp,"actualCurrentInputOnlyRoleCorrespondence":role_proof,"historicalValuesReused":false,"freshIndependentQualificationEstablished":false},
     "actualAcquisitionSourceKind":"source-qualified-relational-native-computation"});
    // Admit the actual serialized donor corpus under the existing memory
    // grant. No hard intrinsic bound on relation/pattern alternatives.
    let bytes=out.values().map(|r|r.to_string().len()as u64).sum::<u64>().saturating_add(row.to_string().len()as u64);
    if bytes.saturating_mul(8)>memory{memory_pending=true;pair_memory_pending=true;pending.push(json!({"originalWitnessDigest":cert,"actualDonorMemoryGrantExhausted":true,"minimumEstimatedBytes":bytes.saturating_mul(8)}));continue;}
    out.insert(actual_digest,row);
   }
   for(key,cursor)in just_completed{if pair_memory_pending{cursors.insert(key,cursor);}else{cursors.remove(&key);complete_keys.insert(key);}}
  }
 }
 let rows=out.into_values().collect::<Vec<_>>();let study=json!({"schema":"asterion.control.current-relational-program-donor-study/1","actualHostRevalidatedWitnessDigests":seen_witnesses,"actualDonorCandidateDigests":rows.iter().map(hash).collect::<Vec<_>>(),"actualUnresolvedResourceFrontier":pending,"actualCompletedInputRoleSearchKeys":complete_keys,"actualInputRoleSearchCheckpoints":cursors,"actualConstructionRoleSearchComplete":pending.is_empty()&&!memory_pending,"actualFitInputsOnlyUsedToConstructRoleMappings":true,"actualOriginalQueryInputContaminationCount":contaminated_pairs,"actualHeldSourceLabelsConsulted":false,"historicalOutcomeValuesReused":false,"activationAuthorized":false,"externalEffectsAuthorized":false});
 Ok((rows,study))
}

/// Identify actually selected complete donor productions; availability or
/// a shared grammar helper is not independent acquired competence.
pub(super) fn qualification(study:&Value,corpus:&Value,candidate:&Value,assessment:&Value)->Value{
 if study.is_null(){return Value::Null;}
 let mut report=study.clone();if let Some(o)=report.as_object_mut(){o.remove("actualInputRoleSearchCheckpoints");o.remove("actualCompletedInputRoleSearchKeys");}
 let passed=assessment["state"]=="evaluated"&&assessment["passed"]==true&&assessment["programDigest"]==candidate["programDigest"];
 let derivation=strings(&candidate["productionDerivation"]);let mut receipts=vec![];
 for row in corpus.as_array().into_iter().flatten().filter(|r|r["actualAcquisitionSourceKind"]=="source-qualified-relational-native-computation"){
  let program=&row["program"];let id=format!("whole-graph-{}",&hash(program)[..20]);
  let selected=derivation.contains(&id)||candidate["program"]["body"]==program["body"]&&program["functions"].as_object().is_some_and(|m|m.iter().all(|(k,f)|candidate["program"]["functions"].get(k)==Some(f)));
  receipts.push(json!({"actualOriginalRelationalWitnessDigest":row["actualFrozenWholeGraphDonor"]["actualOriginalRelationalWitnessDigest"],"actualOriginalSourceMechanismKind":row["actualFrozenWholeGraphDonor"]["actualOriginalSourceMechanismKind"],"actualRelationalComputationMode":row["actualFrozenWholeGraphDonor"]["actualRelationalComputationMode"],"actualDonorProgramDigest":hash(program),"actualWholeDonorProductionId":id,"actuallySelectedExecutableCompetence":selected,"actualIndependentQualificationEstablished":selected&&passed,"actualFreshIndependentAssessmentDigest":if selected&&passed{assessment["resultDigest"].clone()}else{Value::Null}}));
 }
 report["actualCurrentSelectedRelationalDonorQualifications"]=json!(receipts);report
}
