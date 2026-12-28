//! Actual completed ordinary research and connector-computation procedures.
//! Record typed methods and assessment identities, not old findings, values,
//! service endpoint permissions or an authority to perform another read.
use super::*;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn current_source<'a>(rows:&'a Value,id:&Value,pin:&Value,scope:&Value)->Option<&'a Value>{rows.as_array()?.iter().find(|r|r["sourceId"]==*id&&r["sourceSha256"]==*pin&&r["sourceScopeDigest"]==*scope&&r["originalSourceSelected"]==true&&r["externalEffectsAuthorized"]==false&&r["sourceJson"].as_str().is_some_and(|s|sha(s)==pin.as_str().unwrap_or("")))}
fn research(s:&Interaction)->Result<Option<Value>,String>{let report=&s.answers["candidate"];let b=&report["body"];let recipe=&b["reusableResearchSkill"];
 if report["state"]!="explanatory-hypotheses-and-observation-agenda"||report["digest"].as_str()!=Some(sha(&b.to_string()).as_str())||b["assessmentSourceSeparated"]!=true||b["externalEffectsAuthorized"]!=false||recipe["digest"].as_str()!=Some(sha(&recipe["body"].to_string()).as_str())||recipe["body"]["historicalValuesRetained"]!=false||recipe["body"]["authorityRetained"]!=false{return Ok(None);}
 let (rows,_)=super::super::super::autonomous_goal_dialogue::actual_original_observations(s)?;let mut fit=BTreeSet::<String>::new();let mut fit_pins=BTreeSet::<String>::new();let mut dependencies=BTreeSet::<String>::new();
 for table in b["selectedConstructionView"]["sourceTables"].as_array().into_iter().flatten(){let Some(source)=current_source(&rows,&table["sourceId"],&table["sourceSha256"],&table["scopeDigest"])else{return Ok(None);};let Some(id)=source["sourceId"].as_str()else{return Ok(None);};fit.insert(id.into());dependencies.insert(id.into());fit_pins.insert(source["sourceSha256"].as_str().unwrap_or("").into());fit_pins.extend(source["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
 if fit.is_empty(){return Ok(None);}
 let hypotheses=b["predictiveHypotheses"].as_array().ok_or("E_SCOPE: original research prediction hypotheses")?;let Some(base)=hypotheses.iter().find(|r|r["predictorRoles"].as_array().is_some_and(Vec::is_empty))else{return Ok(None);};
 let Some(baseline)=base["independentAssessmentLoss"].as_f64().filter(|x|x.is_finite()&&*x>=0.)else{return Ok(None);};
 // The independent outcomes qualify one construction-frozen candidate,
 // never choose whichever tested predictor happened to score best on them.
 let Some(frozen)=b["actualFrozenConstructionHypothesisId"].as_str().filter(|_|b["actualIndependentOutcomesNotUsedToSelectConstructionHypothesis"]==true)else{return Ok(None);};
 let Some(winner)=hypotheses.iter().find(|h|h["hypothesisId"]==frozen&&h["actualConstructionFrozenPredictiveHypothesis"]==true&&h["sourceDisjointAssessmentEstablished"]==true&&h["predictorRoles"].as_array().is_some_and(|r|!r.is_empty()))else{return Ok(None);};
 let Some(loss)=winner["independentAssessmentLoss"].as_f64().filter(|v|v.is_finite()&&*v>=0.)else{return Ok(None);};if loss>=baseline{return Ok(None);}
 let Some(trials)=winner["independentTrials"].as_array().filter(|r|r.len()>=3)else{return Ok(None);};let Some(base_trials)=base["independentTrials"].as_array().filter(|r|r.len()==trials.len())else{return Ok(None);};
 let baseline_rows=base_trials.iter().filter_map(|r|r["independentRowDigest"].as_str().map(|id|(id,r))).collect::<BTreeMap<_,_>>();if baseline_rows.len()!=trials.len(){return Ok(None);}
 let Some(scale)=b["actualFrozenConstructionResponseScale"].as_f64().filter(|x|x.is_finite()&&*x>0.)else{return Ok(None);};
 let close=|a:f64,b:f64|(a-b).abs()<=1e-10*(1.+a.abs().max(b.abs()));
 let error=|trial:&Value|->Option<f64>{let actual=&trial["observedTarget"];let p=&trial["prediction"];
  let loss=if let Some(prediction)=p.as_f64(){(actual.as_f64()? - prediction).abs()/scale}else{-p.as_object()?.get(&actual.to_string()).and_then(Value::as_f64).unwrap_or(1e-9).max(1e-9).ln()};
  let reported=trial["loss"].as_f64()?;(loss.is_finite()&&close(loss,reported)).then_some(loss)
 };
 let roles=winner["predictorRoles"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let mut ids=BTreeSet::<String>::new();let mut pins=BTreeSet::<String>::new();let mut unique=BTreeSet::new();let mut cohort_losses=BTreeMap::<String,(f64,f64,usize)>::new();let mut documents=BTreeMap::<String,Value>::new();let mut cohort_lineage=BTreeMap::<String,BTreeSet<String>>::new();
 for trial in trials{let Some(id)=trial["independentRowDigest"].as_str()else{return Ok(None);};if !unique.insert(id){return Ok(None);}let Some(base_trial)=baseline_rows.get(id)else{return Ok(None);};
  if trial["observedTarget"]!=base_trial["observedTarget"]||trial["originalTargetWitnesses"]!=base_trial["originalTargetWitnesses"]||trial["assessmentCohortViewDigest"]!=base_trial["assessmentCohortViewDigest"]{return Ok(None);}
  let Some(cohort)=trial["assessmentCohortViewDigest"].as_str()else{return Ok(None);};let (Some(err),Some(base_err))=(error(trial),error(base_trial))else{return Ok(None);};
  let Some(predictors)=trial["originalPredictorWitnesses"].as_array()else{return Ok(None);};if predictors.iter().filter_map(|r|r["role"].as_str()).collect::<BTreeSet<_>>()!=roles{return Ok(None);}
  let mut observed=vec![(&trial["observedTarget"],&trial["originalTargetWitnesses"])];observed.extend(predictors.iter().map(|r|(&r["observedValue"],&r["originalWitnesses"])));
  let lineage=cohort_lineage.entry(cohort.into()).or_default();
  for(value,witnesses)in observed{let Some(witnesses)=witnesses.as_array().filter(|a|!a.is_empty())else{return Ok(None);};for witness in witnesses{
   let Some(row)=current_source(&rows,&witness["sourceId"],&witness["sourceSha256"],&witness["sourceScopeDigest"])else{return Ok(None);};let Some(root)=row["sourceId"].as_str()else{return Ok(None);};let pin=row["sourceSha256"].as_str().unwrap_or("");if fit.contains(root)||fit_pins.contains(pin){return Ok(None);}
   let upstream=row["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>();if upstream.iter().any(|p|fit_pins.contains(*p)){return Ok(None);}
   if !documents.contains_key(pin){let Some(body)=row["sourceJson"].as_str().and_then(|raw|serde_json::from_str::<Value>(raw).ok())else{return Ok(None);};documents.insert(pin.into(),body);}
   let Some(actual)=witness["originalPointer"].as_str().and_then(|p|documents[pin].pointer(p))else{return Ok(None);};if witness["observedValueSha256"]!=sha(&actual.to_string())||value!=actual{return Ok(None);}
   ids.insert(root.into());pins.insert(pin.into());pins.extend(upstream.iter().map(|v|(*v).to_owned()));lineage.insert(format!("source:{root}"));lineage.insert(format!("content:{pin}"));lineage.extend(upstream.into_iter().map(|v|format!("content:{v}")));
  }}
  let entry=cohort_losses.entry(cohort.into()).or_default();entry.0+=err;entry.1+=base_err;entry.2+=1;
 }
 let known_cohorts=b["actualIndependentOriginalAssessmentCohorts"].as_array().into_iter().flatten().filter_map(|r|r["assessmentViewDigest"].as_str().map(|id|(id,r))).collect::<BTreeMap<_,_>>();if known_cohorts.len()!=cohort_losses.len(){return Ok(None);}
 let mut all_lineage=BTreeSet::new();for(cohort,lineage)in &cohort_lineage{if !all_lineage.is_disjoint(lineage){return Ok(None);}all_lineage.extend(lineage.iter().cloned());let Some(receipt)=known_cohorts.get(cohort.as_str())else{return Ok(None);};if receipt["actualSourceLineagesPairwiseSeparated"]!=true{return Ok(None);}}
 let mut cohort_reports=Vec::new();for(id,(candidate,base,count))in &cohort_losses{let Some(r)=known_cohorts.get(id.as_str())else{return Ok(None);};if *count==0||r["actualIndependentRowCount"].as_u64()!=Some(*count as u64)||candidate>base&&!close(*candidate,*base){return Ok(None);}
  cohort_reports.push(json!({"actualIndependentCohortDigest":id,"actualIndependentOutcomeCount":count,"actualBaselineLoss":*base/ *count as f64,"actualQualifiedProcedureLoss":*candidate/ *count as f64,"actualNoCohortRegression":true}));}
 let count=trials.len();let actual_loss=cohort_losses.values().map(|r|r.0).sum::<f64>()/count as f64;let actual_baseline=cohort_losses.values().map(|r|r.1).sum::<f64>()/count as f64;if !close(actual_loss,loss)||!close(actual_baseline,baseline)||actual_loss>=actual_baseline{return Ok(None);}
 // The winning role subset, not all exploratory predictor fields, is the
 // procedure actually assessed. The recipe is re-sealed with no old objective.
 let mut method=recipe["body"].clone();method["originalObjective"]=json!("source-observed explanatory procedure; previous objective omitted");let roles=winner["predictorRoles"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();if let Some(r)=method["typedExplanatoryRoles"].as_array_mut(){r.retain(|v|v["role"].as_str().is_some_and(|p|roles.contains(p)));}
 let method=json!({"body":method,"digest":sha(&method.to_string())});dependencies.extend(ids.iter().cloned());dependencies.extend(s.answers["projectCompetenceBinding"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));let body=json!({"schema":"asterion.control.actual-source-research-procedure-experience/1","originalAgendaDigest":report["digest"],"originalRecipeDigest":recipe["digest"],"portableResearchMethod":method,"actualIndependentAssessmentCount":count,"actualBaselineLoss":baseline,"actualQualifiedProcedureLoss":loss,"actualIndependentCohortQualification":cohort_reports,"actualIndependentOutcomeNotUsedToSelectCandidate":true,"selectedPredictiveHypothesisDigest":winner["hypothesisId"],"fitSourcePins":fit_pins,"independentAssessmentSourcePins":pins,"sourceDependencies":dependencies,"causalDirectionEstablished":false,"historicalValuesRetained":false,"externalEffectsAuthorized":false});Ok(Some(json!({"body":body,"digest":sha(&body.to_string())})))
}
fn connector(s:&Interaction)->Option<Value>{let a=&s.answers;if a["status"]!="observed-relational-query-result"||a["schema"]!="asterion.control.observed-relational-query/1"||a["additionalToolInvocation"]!=false||a["externalEffectsAuthorized"]!=false{return None;}
 let (source,facts)=super::super::super::observed_relational_dialogue::analysis_inputs(s,true,64<<20).ok()?.into_iter().find(|(source,_)|a["sourceRoot"]==source.root&&a["requestId"]==source.id&&a["originalReceiptSha256"]==source.sha)?;
 let plan=&a["derivedQuery"];let operation=plan["operation"].as_str()?;let witnesses=a["observationWitnesses"].as_array().filter(|v|!v.is_empty())?;
 let actual_fact_ids=facts.iter().map(|f|f.id.as_str()).collect::<BTreeSet<_>>();if actual_fact_ids.is_empty(){return None;}
 for witness in witnesses{let actual=facts.iter().find(|f|witness["factId"].as_str()==Some(f.id.as_str())&&f.arguments.get(1)==Some(&witness["path"])&&f.arguments.get(2)==Some(&witness["observedValue"])&&f.sources.iter().any(|r|r==&source.root))?;if actual.arguments.first().and_then(Value::as_str)!=Some(source.id.as_str()){return None;}}
 let mut role_paths=Vec::new();for key in ["collectionPath","numeratorPath","denominatorPath","groupBy","measure"]{if let Some(p)=plan[key].as_str(){role_paths.push(json!({"roleKind":key,"originalTypedRolePath":p}));}}
 let mut filters=Vec::new();for f in plan["filters"].as_array().into_iter().flatten(){filters.push(json!({"field":f["field"],"operator":f["operator"],"freshCriterionRequired":true}));}
 let Some(portable)=super::super::super::super::relational_observation::portable_role_contract(plan)else{return None;};
 let body=json!({"schema":"asterion.control.actual-original-connector-procedure-experience/1","actualPortableTypedProcedure":portable,"observedProcedureOperation":operation,"actualSourceObservationKind":a["actualSourceObservationKind"],"typedRolePaths":role_paths,"criterionRoles":filters,"sourceReceiptSha256":source.sha,"sourceDependencies":[source.root],"actualObservationWitnessDigest":sha(&json!(witnesses).to_string()),"actualAdmittedFactCount":actual_fact_ids.len(),"actualPureObservedComputationCompleted":true,"independentSourceTruthEstablished":false,"historicalValuesRetained":false,"connectorInvocationAuthorityRetained":false,"externalEffectsAuthorized":false});Some(json!({"body":body,"digest":sha(&body.to_string())}))
}
pub(super) fn capture(s:&Interaction)->Result<Value,String>{if s.meaning["act"]=="source-grounded-explanatory-research"{Ok(research(s)?.unwrap_or(Value::Null))}else if s.meaning["act"]=="observed-relational-query"{Ok(connector(s).unwrap_or(Value::Null))}else{Ok(Value::Null)}}
