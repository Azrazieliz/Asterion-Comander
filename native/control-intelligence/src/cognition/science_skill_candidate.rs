//! Package independently exercised scientific source as reusable owned skill
//! candidates. Replay demonstrates computation, never measurement or truth.
use super::{continuation,open,validate_measurements};
use serde_json::{json,Value};
use std::{collections::BTreeSet,sync::atomic::{AtomicBool,Ordering}};

fn text<'a>(v:&'a Value,k:&str)->Result<&'a str,String>{v[k].as_str().filter(|s|!s.trim().is_empty()).ok_or_else(||format!("E_EVIDENCE: missing {k}"))}
fn array<'a>(v:&'a Value,k:&str)->Result<&'a Vec<Value>,String>{v[k].as_array().ok_or_else(||format!("E_EVIDENCE: missing {k}"))}
fn num(v:&Value)->Result<f64,String>{v.as_f64().filter(|x|x.is_finite()).ok_or("E_TYPE: finite scientific value".into())}
fn roots(v:&Value,k:&str)->Result<BTreeSet<String>,String>{let a=array(v,k)?;let mut r=BTreeSet::new();for item in a{if !r.insert(item.as_str().filter(|s|!s.is_empty()).ok_or("E_EVIDENCE: source identity")?.to_owned()){return Err("E_EVIDENCE: repeated source identity".into());}}Ok(r)}
fn run(p:&Value,input:&Value,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: scientific source qualification".into());}let r=continuation::run(p,input,grant,cancel)?;if r["state"]!="completed"{return Err(format!("E_EVIDENCE: science source replay incomplete: {}",r["state"]));}Ok(r["result"].clone())}
fn pin(p:&Value)->Result<String,String>{asterion_store::operative::digest("control.target-source-program",p).map_err(|e|e.to_string())}
fn row(input:&Value,actual:Value,root:&str)->Value{json!({"input":input,"actual":actual,"matched":true,"sourceRoot":root,"evidenceKind":"source-executable-prediction-replay"})}
fn outcome(kind:&str,d:&Value,objective:&str,p:&Value,rows:Vec<Value>,qualification:Value,qualified:bool)->Result<Value,String>{
 let root=text(d,"sourceRoot")?;let digest=pin(p)?;let candidate=if qualified{if rows.len()<2{return Err("E_EVIDENCE: two distinct actual executable replay examples".into());}crate::cognition::engineering::validate_owned_execution(p)?;
 json!({"schema":"asterion.control.scientific-source-skill-proposal/1","complete":true,"objectiveComplete":false,"program":p,"mechanismDigest":digest,"sourceRoot":root,"originalObjective":objective,"prospectiveEvaluation":rows,"sourceExamplesAreExecutablePredictions":true,"scientificPredictiveQualification":qualification,"publicationAuthorized":false,"externalEffectsAuthorized":false})}else{Value::Null};
 Ok(json!({"schema":"asterion.control.scientific-source-retention/1","state":if qualified{"source-qualified-scientific-skill-proposed"}else{"unqualified-scientific-source-retained-as-hypothesis"},"kind":kind,"mechanismDigest":digest,"sourceSkillCandidate":candidate,"scientificPredictiveQualification":qualification,"genericNativeSkillAdmissionRequired":qualified,"predictionReplayEstablishesMeasuredObservation":false,"physicalExperimentExecuted":false,"causalClaim":false,"generalScientificCompetenceQualified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
fn metrics(errors:&[f64],rms_bound:f64,max_bound:f64)->Result<(Value,bool),String>{
 if errors.is_empty()||errors.iter().any(|e|!e.is_finite()){return Err("E_EVIDENCE: finite independent standardized residuals required".into());}
 let max=errors.iter().map(|x|x.abs()).fold(0.,f64::max);let rms=(errors.iter().map(|e|e*e).sum::<f64>()/errors.len()as f64).sqrt();
 if !rms.is_finite(){return Err("E_EVIDENCE: finite independent RMS required".into());}
 Ok((json!({"standardizedResidualCount":errors.len(),"rootMeanSquareStandardizedResidual":rms,"maximumAbsoluteStandardizedResidual":max,"declaredRmsAdmissionBound":rms_bound,"declaredMaximumAdmissionBound":max_bound}),rms<=rms_bound&&max<=max_bound))
}
fn static_model(q:&Value,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let d=&q["discovery"];if d["schema"]!="asterion.control.native-scientific-discovery/1"{return Err("E_TYPE: static scientific discovery receipt".into());}
 let s=open(&q["assessmentCheckpoint"])?;if s.phase!="assessed"||s.measurement_index!=s.measurements.len()||s.observed_predictions.len()!=s.measurements.len()||!(3..=64).contains(&s.measurements.len()){return Err("E_EVIDENCE: completed assessment with 3–64 independent source measurement rows".into());}
 validate_measurements(&s.measurements,&s.hypotheses)?;
 let h=if let Some(id)=q["hypothesisId"].as_str(){s.hypotheses.iter().position(|h|h.id==id).ok_or("E_EVIDENCE: selected hypothesis absent")?}else{s.posterior.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1)).ok_or("E_EVIDENCE: assessed hypotheses absent")?.0};
 let model=&s.hypotheses[h];let original=array(d,"derivedHypotheses")?.iter().find(|m|m["id"]==model.id).ok_or("E_EVIDENCE: assessed model not found in original discovery")?;
 let construction=roots(d,"constructionSourceRoots")?;if construction.is_empty()||construction!=model.source_roots.iter().cloned().collect()||model.program!=original["program"]{return Err("E_INTEGRITY: assessed source does not match discovered model and construction roots".into());}
 crate::cognition::engineering::validate_owned_execution(&model.program)?;
 let mut rows=vec![];let mut errors=vec![];let mut measurements=vec![];
 for (i,m) in s.measurements.iter().enumerate(){let actual=run(&model.program,&m.input,grant,cancel)?;let predicted=num(&actual)?;let recorded=s.observed_predictions[i][h].ok_or("E_EVIDENCE: assessed model prediction missing")?;if (predicted-recorded).abs()>1e-10*(1.+recorded.abs()){return Err("E_INTEGRITY: actual model replay differs from assessment".into());}
 let error=(predicted-m.value)/m.standard_deviation;errors.push(error);if !rows.iter().any(|r:&Value|r["input"]==m.input){rows.push(row(&m.input,actual,&m.source_root));}
 measurements.push(json!({"originalReportedMeasurement":m,"replayedModelPrediction":predicted,"standardizedResidual":error}));}
 let (metrics,pass)=metrics(&errors,2.,4.)?;let qualified=pass&&rows.len()>=2;
 outcome("static-hypothesis",d,text(d,"originalObjective")?,&model.program,rows,json!({"kind":"source-separated-predictive-assessment","selectedHypothesis":model.id,"constructionSourceRoots":construction,"assessmentMeasurements":measurements,"metrics":metrics,"predictiveAdmissionPassed":qualified,"sourceIndependence": "distinct declared source roots, not independently authenticated physical provenance","predictiveAgreementIsGlobalTruth":false}),qualified)
}
fn dynamic_model(q:&Value,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let d=&q["discovery"];if d["schema"]!="asterion.control.native-differential-model-discovery/1"{return Err("E_TYPE: differential model discovery receipt".into());}
 let mut construction=roots(d,"fitTrajectorySourceRoots")?;let held=roots(d,"constructionSelectionTrajectorySourceRoots")?;if construction.is_empty()||held.is_empty()||!construction.is_disjoint(&held){return Err("E_EVIDENCE: distinct dynamic construction roots".into());}construction.extend(held);
 let trajectories=array(q,"assessmentTrajectories")?;if !(2..=8).contains(&trajectories.len()){return Err("E_EVIDENCE: 2–8 original independent assessment trajectories".into());}
 let states=array(d,"declaredStates")?;let controls=array(d,"declaredControls")?;if states.is_empty(){return Err("E_EVIDENCE: declared state contract".into());}
 let validate=|v:&Value,declarations:&[Value]|->Result<(),String>{if v.as_object().is_none_or(|o|o.len()!=declarations.len()){return Err("E_TYPE: declared trajectory port shape".into());}for decl in declarations{let name=text(decl,"name")?;let x=num(&v[name])?;if x<num(&decl["minimum"])?||x>num(&decl["maximum"])?{return Err("E_RANGE: original trajectory outside declared scientific domain".into());}}Ok(())};
 let p=&d["selectedNativeSimulationProgram"];crate::cognition::engineering::validate_owned_execution(p)?;
 let mut rows=vec![];let mut errors=vec![];let mut evidence=vec![];let mut assessment=BTreeSet::new();
 for t in trajectories{let root=text(t,"sourceRoot")?;if construction.contains(root)||!assessment.insert(root.to_owned()){return Err("E_EVIDENCE: dynamic model construction and assessment overlap".into());}
 validate(&t["controls"],controls)?;let samples=array(t,"samples")?;if !(4..=256).contains(&samples.len()){return Err("E_EVIDENCE: bounded original assessment trajectory samples".into());}
 let mut deltas=vec![];let mut previous=None;
 for sample in samples{validate(&sample["state"],states)?;let time=num(&sample["time"])?;if let Some(old)=previous{let dt:f64=time-old;if !dt.is_finite()||dt<=0.{return Err("E_TYPE: increasing trajectory times".into());}deltas.push(dt);}previous=Some(time);}
 let input=json!({"initial":samples[0]["state"],"controls":t["controls"],"deltas":deltas});let actual=run(p,&input,grant,cancel)?;let trace=actual.as_array().filter(|a|a.len()==samples.len()).ok_or("E_EVIDENCE: complete simulation trace")?;
 let mut source_errors=vec![];for (sample,prediction) in samples.iter().zip(trace).skip(1){for state in states{let name=text(state,"name")?;let sigma=num(&sample["standardDeviations"][name])?;if sigma<=0.{return Err("E_EVIDENCE: positive measurement uncertainty".into());}source_errors.push((num(&prediction[name])?-num(&sample["state"][name])?)/sigma);}}
 let (trajectory_metrics,_)=metrics(&source_errors,3.,6.)?;errors.extend(source_errors);evidence.push(json!({"sourceRoot":root,"originalReportedTrajectory":t,"replayedModelPrediction":actual,"metrics":trajectory_metrics}));if !rows.iter().any(|r:&Value|r["input"]==input){rows.push(row(&input,actual,root));}}
 let (metrics,pass)=metrics(&errors,3.,6.)?;let qualified=pass&&rows.len()>=2;
 outcome("dynamic-simulator",d,text(d,"originalObjective")?,p,rows,json!({"kind":"source-separated-trajectory-predictive-assessment","constructionSourceRoots":construction,"assessmentTrajectorySourceRoots":assessment,"assessmentTrajectories":evidence,"metrics":metrics,"predictiveAdmissionPassed":qualified,"sourceIndependence":"distinct declared original trajectory roots; correlated samples not claimed individually independent","initialObservationExcludedFromResiduals":true,"predictiveAgreementIsGlobalTruth":false}),qualified)
}
fn derivative(q:&Value,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let d=&q["derivative"];if d["schema"]!="asterion.control.native-symbolic-differentiation/1"{return Err("E_TYPE: native symbolic derivative receipt".into());}
 let p=&d["program"];if d["mechanismDigest"]!=pin(p)?{return Err("E_INTEGRITY: derivative source digest".into());}crate::cognition::engineering::validate_owned_execution(p)?;
 let root=text(d,"sourceRoot")?;let mut rows=vec![];let mut comparison_count=0;let mut qualifying_inputs=vec![];
 for e in array(d,"qualificationEvidence")?{let Some(checks)=e["independentDerivativeChecks"].as_array()else{continue;};if checks.is_empty(){continue;}
 let actual=run(p,&e["input"],grant,cancel)?;if actual!=e["actualSymbolicOutput"]{return Err("E_INTEGRITY: actual derivative replay mismatch".into());}
 if !rows.iter().any(|r:&Value|r["input"]==e["input"]){comparison_count+=checks.len();qualifying_inputs.push(e);rows.push(row(&e["input"],actual,root));}}
 let qualified=rows.len()>=2;
 outcome("symbolic-derivative",d,q["originalObjective"].as_str().unwrap_or("Reuse symbolic sensitivities derived from the exact original owned source"),p,rows,json!({"kind":"symbolic-source-replay","priorSourceNumericalPerturbationComparisons":comparison_count,"priorDerivativeQualificationEvidence":qualifying_inputs,"differentialDomains":d["differentialDomains"],"originalProgramDigest":d["originalProgramDigest"],"actualReplayVerified":qualified,"priorPerturbationVerificationRepeated":false,"globalProofClaim":false}),qualified)
}
pub(super) fn retain(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let mut grant=q.get("grant").cloned().unwrap_or(json!({}));if !grant.is_object(){return Err("E_TYPE: scientific replay grant".into());}if grant["steps"].is_null(){grant["steps"]=json!(3000000);}if grant["memoryBytes"].is_null(){grant["memoryBytes"]=json!(128<<20);}
 match text(q,"kind")?{"static-hypothesis"=>static_model(q,&grant,cancel),"dynamic-simulator"=>dynamic_model(q,&grant,cancel),"symbolic-derivative"=>derivative(q,&grant,cancel),_=>Err("E_TYPE: scientific source kind".into())}
}
