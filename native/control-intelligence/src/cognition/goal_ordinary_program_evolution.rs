//! Ordinary, independently sourced observed errors become computational
//! repair parents, not merely retrieval scores or post-hoc comparators.
//! They remain different from prior held Work qualification. The original
//! recipe is reopened exactly, adapted through a bijection of original
//! typed roles, and construction can only inspect selected fit cases.
use super::{engineering,grammar_type,esc,sha,seal,prior_repair,residual_evolution,R};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn names(rows:&Value,key:&str)->Option<BTreeMap<String,String>>{let mut result=BTreeMap::new();for row in rows.as_array()?{let name=row[key].as_str()?;let canonical=canon(name);if canonical.is_empty()||result.insert(canonical,name.to_owned()).is_some(){return None;}}if result.is_empty(){None}else{Some(result)}}
fn pins(rows:&Value)->BTreeSet<String>{rows.as_array().into_iter().flatten().filter_map(Value::as_str).filter(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())).map(str::to_owned).collect()}
fn strings(rows:&Value)->BTreeSet<String>{rows.as_array().into_iter().flatten().filter_map(Value::as_str).filter(|s|!s.is_empty()).map(str::to_owned).collect()}
/// Freeze inputs and predecessor source before any independent outcome
/// assessment. Re-labeling a role is an executable adapter, never a new
/// vocabulary rule or an assumption that all similarly named roles match.
pub(super) fn freeze(curriculum:&Value,old:&Value,mapping:&Value,fit:&[Value])->R<Option<Value>>{
 let b=&curriculum["body"];let record=&b["actualPriorOriginalErrorCase"];
 if curriculum["digest"]!=sha(&b.to_string())||b["actualPriorOriginalSourceRecordRevalidated"]!=true||b["actualPriorErrorCaseIsConstructionOnly"]!=true||b["actualContradictoryOriginalOutcomesRequireResolution"]==true||(!b["actualExactOriginalObjectiveRepeated"].as_bool().unwrap_or(false)&&!b["actualTypedCurrentRoleTransfer"].as_bool().unwrap_or(false))||record["actualOutcomeMatched"]!=false||record["actualCompleteSameExternalInputRoleTuple"]!=true{return Ok(None);}
 if old["actualOrdinarySourceOutcomeWitnessDigest"]!=b["actualPriorOrdinaryFailureWitnessDigest"]||old["actualHistoricalCounterevidence"]!=true||old["actualCurrentIndependentQualificationRequired"]!=true||old["abstractCandidateOnly"]!=true||old["externalEffectsAuthorized"]!=false||b["actualPriorExecutableProgramDigest"]!=sha(&old["program"].to_string()){return Ok(None);}
 let Some(current)=names(&mapping["inputRoles"],"role")else{return Ok(None);};let Some(previous)=names(&b["actualPriorTypedExternalInputRoles"],"logicalRole")else{return Ok(None);};
 if current.keys().ne(previous.keys()){return Ok(None);}
 let role_rows=b["actualPriorTypedExternalInputRoles"].as_array().unwrap();let mapped_rows=mapping["inputRoles"].as_array().unwrap();
 let mut correspondence=BTreeMap::<String,String>::new();for(canon,old_name)in &previous{let name=&current[canon];let previous=role_rows.iter().find(|r|r["logicalRole"]==*old_name).unwrap();let now=mapped_rows.iter().find(|r|r["role"]==*name).unwrap();let prior_shape=&previous["actualOriginalInputShape"];let current_shape=&now["shape"];
  if grammar_type(prior_shape).is_none()||grammar_type(prior_shape)!=grammar_type(current_shape)||now["shape"]["optional"]==true||previous["actualOriginalInputShape"]["optional"]==true{return Ok(None);}correspondence.insert(old_name.clone(),name.clone());}
 // The exact source-corrected tuple must really enter the selected fit
 // cases, not simply occur somewhere in a source document's other roles.
 let Some(root)=record["sourceId"].as_str()else{return Ok(None);};let Some(want)=record["actualExpectedOutcomeDigest"].as_str()else{return Ok(None);};let Some(pointer_roles)=record["actualOriginalInputRolePointers"].as_array()else{return Ok(None);};
 if pointer_roles.len()!=correspondence.len(){return Ok(None);}let mut expected=BTreeMap::<String,String>::new();for r in pointer_roles{let(Some(old_role),Some(pin))=(r["logicalRole"].as_str(),r["actualInputValueDigest"].as_str())else{return Ok(None);};let Some(current_role)=correspondence.get(old_role)else{return Ok(None);};if expected.insert(current_role.clone(),pin.to_owned()).is_some(){return Ok(None);}}
 let exact=fit.iter().filter(|r|r["partition"]=="fit"&&r["sourceRoot"]==root&&sha(&r["output"].to_string())==want&&r["input"].as_object().is_some_and(|m|m.len()==expected.len()&&expected.iter().all(|(role,pin)|m.get(role).is_some_and(|v|sha(&v.to_string())==*pin)))).map(|r|r["id"].clone()).collect::<Vec<_>>();
 if exact.is_empty(){return Ok(None);}let historical=pins(&b["actualPreviousSourceContentPins"]);let inherited=pins(&old["sourceContentLineage"]);let roots=strings(&old["sourceLineage"]);if historical.is_empty()||historical!=inherited||!roots.contains(root){return Ok(None);}
 let record_pins=pins(&record["actualOriginalIndependentWitnessPins"]);if record_pins.is_empty()||!record_pins.is_subset(&historical)||!record["sourceSha256"].as_str().is_some_and(|s|record_pins.contains(s))||record["sourceScopeDigest"].as_str().is_none(){return Ok(None);}
 // Preserve the actual source program unchanged where role spellings
 // agree. Otherwise link its exact source behind an input projection.
 let original=&old["program"];let program=if correspondence.iter().all(|(a,b)|a==b){original.clone()}else{let identity=sha(&json!([original,correspondence]).to_string());let (functions,entry)=engineering::link_pure_mechanism(original,&format!("ordinary-repair-parent:{identity}"))?;let fields=correspondence.iter().map(|(old,current)|(old.clone(),json!({"op":"input","path":format!("/{}",esc(current))}))).collect::<BTreeMap<_,_>>();engineering::program(json!({"op":"call","name":entry,"args":[{"op":"record","fields":fields}]}),&functions)};
 engineering::validate_owned_execution(&program)?;
 let evidence=json!({"sourceId":root,"sourceSha256":record["sourceSha256"],"sourceScopeDigest":record["sourceScopeDigest"],"originalIndependentWitnessSha256s":record_pins,"supportKind":"construction"});
 let scope=seal(&json!({"schema":"asterion.control.ordinary-observed-error-construction-parent/1","actualConstructionSourceEvidence":[evidence],"originalConstructionSourceIds":[root],"originalConstructionContentPins":historical,"actualPreviousCompleteRecipeSourceRoots":roots,"actualOrdinaryFailureCurriculumDigest":curriculum["digest"],"actualPriorOrdinaryFailureWitnessDigest":b["actualPriorOrdinaryFailureWitnessDigest"],"actualExactOldErrorCaseFitIdentities":exact,"actualRoleProjection":correspondence,"actualPreviousTerminalRecipeProgramSha256":sha(&original.to_string()),"actualOriginalSourceOutcomeWasNotHeldQualification":true,"priorIndependentOutcomeValuesIncluded":false,"externalEffectsAuthorized":false}));
 let prior=json!({"program":program,"programDigest":engineering::digest("control.engineering.source",&program)?,"programContentSha256":sha(&program.to_string()),"originalRecipeProgramSha256":sha(&original.to_string()),"trainingRoots":roots,"actualInputContract":{"selectedActualInputRoles":current.values().cloned().collect::<BTreeSet<_>>()}});
 Ok(Some(json!({"prior":prior,"scope":scope,"actualPriorOrdinaryFailureWitnessDigest":b["actualPriorOrdinaryFailureWitnessDigest"],"actualPriorOrdinaryCurriculumDigest":curriculum["digest"],"actualFrozenBeforeIndependentOutcomeEvaluation":true,"actualInputRoleCorrespondence":correspondence,"historicalIndependentQualificationEstablished":false})))
}
/// Reopen the prior failed computation as a search parent. Source edit
/// synthesis may preserve a useful part even when no expected output was
/// previously correct; the independent result remains unavailable here.
pub(super) fn start(frozen:&Value,mapping:&Value,grammar:&Value,fit:&Value)->R<Option<Value>>{
 if !frozen.is_object(){return Ok(None);}prior_repair::start(&frozen["prior"],mapping,grammar,fit)
}
pub(super) fn prepare_residual(frozen:&Value,mapping:&Value,grammar:&Value,fit:&Value,baseline:&Value)->R<Option<Value>>{
 let scope=&frozen["scope"];let b=&scope["body"];
 if scope["digest"]!=sha(&b.to_string())||b["actualOriginalSourceOutcomeWasNotHeldQualification"]!=true{return Ok(None);}
 // Unlike a failed held Work result, this exact ordinary source error is
 // intentionally a fit-only observation. Entire prior original lineage
 // must nevertheless remain excluded from a new independent assessment.
 let failure=json!({"kind":"source-revalidated-ordinary-failure","receiptDigest":frozen["actualPriorOrdinaryFailureWitnessDigest"],"sourcePins":b["originalConstructionContentPins"],"sourceRoots":b["actualPreviousCompleteRecipeSourceRoots"],"independentFailures":0});
 residual_evolution::prepare_from_observed_failure(&frozen["prior"],scope,mapping,grammar,fit,baseline,&failure)
}
pub(super) fn structural_candidate(frozen:&Value,fit:&Value,candidate:&mut Value)->R<Value>{let proof=prior_repair::candidate(&frozen["prior"],&frozen["scope"],fit,candidate)?;Ok(json!({"actualObservedOrdinaryConstructionParent":frozen["scope"],"actualFreshFitStructuralCorrection":proof,"actualHistoricalOrdinaryOutcomeWasNotHeldQualification":true,"actualIndependentDifferentialImprovementStillRequired":true,"externalEffectsAuthorized":false}))}
