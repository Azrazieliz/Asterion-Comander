//! Compose actual local inverse invention with exact-real interval reasoning.
//! A stalled local search triggers a separate proof/witness investigation;
//! exact-real claims and native binary64 behavior retain distinct evidence.
use super::{continuation,science_inverse_design,science_exact_interval};
use num_rational::BigRational;
use serde_json::{json,Value};
use std::{collections::BTreeSet,sync::atomic::{AtomicBool,Ordering}};
fn num(v:&Value)->Result<f64,String>{v.as_f64().filter(|x|x.is_finite()).ok_or("E_TYPE: finite certified design value".into())}
fn exact(v:&Value)->Result<BigRational,String>{if let Some(n)=v.as_i64(){Ok(BigRational::from_integer(n.into()))}else if let Some(n)=v.as_u64(){Ok(BigRational::from_integer(n.into()))}else{BigRational::from_float(num(v)?).ok_or("E_TYPE: exact dyadic requested design value".into())}}
fn grant(q:&Value,key:&str,default:Value)->Result<Value,String>{let x=q.get(key).cloned().unwrap_or(default);if !x.is_object(){return Err(format!("E_TYPE: independent certified design {key}"));}Ok(x)}
fn residual(result:&Value,outputs:&[Value],desired:&[Value])->Result<f64,String>{let mut sum=0.;for(i,t)in outputs.iter().enumerate(){let path=t["path"].as_str().ok_or("E_TYPE: certified design target path")?;let scale=num(&t["scale"])?;let actual=num(result.pointer(path).ok_or("E_TYPE: actual original source output target")?)?;let error=(actual-num(&desired[i])?)/scale;sum+=error*error;}if !sum.is_finite(){return Err("E_EVIDENCE: finite actual original objective residual".into());}Ok(sum)}
fn native(p:&Value,input:&Value,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: certified inverse refinement".into());}continuation::run(p,input,grant,cancel)}
pub(super) fn design(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let p=&q["program"];crate::cognition::engineering::validate_owned_execution(p)?;let root=q["sourceRoot"].as_str().filter(|s|!s.is_empty()).ok_or("E_EVIDENCE: original model source")?;let objective=q["objective"].as_str().filter(|s|!s.is_empty()).ok_or("E_TYPE: certified design objective")?;
 let parameters=q["parameters"].as_array().filter(|a|(1..=4).contains(&a.len())).ok_or("E_TYPE: bounded design parameter definitions")?;
 let outputs=q["outputs"].as_array().filter(|a|(1..=8).contains(&a.len())).ok_or("E_TYPE: original design target output definitions")?;
 let names=parameters.iter().map(|p|p["name"].as_str().filter(|s|!s.is_empty()).ok_or("E_TYPE: parameter key")).collect::<Result<BTreeSet<_>,_>>()?;
 if names.len()!=parameters.len(){return Err("E_TYPE: distinct bounded design parameter keys".into());}for p in parameters{let lo=num(&p["minimum"])?;let hi=num(&p["maximum"])?;if hi<=lo{return Err("E_RANGE: bounded design parameter domain".into());}}
 let tolerance=q.get("weightedResidualTolerance").cloned().unwrap_or(json!(1e-7));let tolerance_n=num(&tolerance)?;if tolerance_n<=0.{return Err("E_RANGE: positive weighted joint tolerance".into());}let tolerance_q=exact(&tolerance)?;
 let problems=q["qualificationProblems"].as_array().filter(|a|(2..=8).contains(&a.len())).ok_or("E_EVIDENCE: original independent design problem inputs")?;
 let mut contexts=vec![];let mut targets=vec![];for problem in problems{let starts=problem["initials"].as_array().filter(|a|(1..=8).contains(&a.len())).ok_or("E_TYPE: bounded multistart design points")?;
  let fixed=|start:&Value|->Result<Value,String>{let record=start.as_object().ok_or("E_TYPE: original model input record")?;if names.iter().any(|name|!record.contains_key(*name)){return Err("E_TYPE: original design parameter missing".into());}Ok(Value::Object(record.iter().filter(|(k,_)|!names.contains(k.as_str())).map(|(k,v)|(k.clone(),v.clone())).collect()))};
  let context=fixed(&starts[0])?;for start in starts{if fixed(start)?!=context{return Err("E_EVIDENCE: differing fixed model context across starts requires separate design problem".into());}}
  contexts.push(context);let desired=problem["targets"].as_array().filter(|a|a.len()==outputs.len()).ok_or("E_TYPE: complete target values")?;
  let mut intervals=vec![];for(i,t)in outputs.iter().enumerate(){let scale=exact(&t["scale"])?;if scale<=BigRational::from_integer(0.into()){return Err("E_TYPE: positive target residual scale".into());}let center=exact(&desired[i])?;let radius=&tolerance_q*scale;intervals.push(json!({"path":t["path"],"minimum":(&center-&radius).to_string(),"maximum":(&center+&radius).to_string()}));}targets.push(intervals);
 }
 let inverse_grant=grant(q,"inverseGrant",json!({"steps":12000000,"memoryBytes":256<<20,"primitiveWork":10000000}))?;
 let interval_grant=grant(q,"intervalGrant",json!({"intervalOperations":100000,"boxes":512,"depth":24,"rationalBits":2048,"steps":3000000,"memoryBytes":128<<20}))?;
 let refinement_grant=grant(q,"refinementGrant",json!({"steps":12000000,"primitiveWork":10000000,"memoryBytes":256<<20}))?;
 let mut request=q.clone();request["grant"]=inverse_grant;let local=science_inverse_design::construct(&request,cancel);
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: certified design".into());}
 let native_program=local.as_ref().ok().map(|r|&r["program"]);let mut receipts=vec![];
 for(i,problem)in problems.iter().enumerate(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: certified design".into());}
  let local_result=local.as_ref().ok().map(|r|r["prospectiveEvaluation"][i]["actual"]["best"].clone()).unwrap_or(Value::Null);
  let local_matched=local_result["withinTargetTolerance"]==true;
  if local_matched&&q["classifyAllObjectives"]!=true{receipts.push(json!({"originalProblem":problem,"localNativeDesignResult":local_result,"state":"actual-native-source-target-matched","exactRealProofNotRequiredForActualLocalWitness":true,"globalOptimalityClaimed":false}));continue;}
  let proof_request=json!({"operation":"cognition.science.exact_interval","program":p,"sourceRoot":root,"objective":objective,"interpretation":"exact-real-rational-source","parameters":parameters,"fixedInput":contexts[i],"outputs":targets[i],"grant":interval_grant});
  let proof=science_exact_interval::prove(&proof_request,cancel);
  let mut result=json!({"originalProblem":problem,"localNativeDesignResult":local_result,"necessaryExactRealTargetIntervals":targets[i],"necessaryButNotSufficientForJointWeightedTolerance":true,"globalOptimalityClaimed":false});
  match proof{
   Err(reason)=>{result["state"]=json!(if local_matched{"actual-native-source-target-matched-proof-unavailable"}else{"bounded-design-unresolved-proof-unavailable"});result["exactRealProofUnavailable"]=json!(reason);},
   Ok(proof)=>{result["exactRealProof"]=proof.clone();
    if proof["exactRealBoundedInfeasibilityProved"]==true{result["state"]=json!(if local_matched{"actual-binary64-witness-exact-real-infeasibility-interpretations-differ"}else{"exact-real-bounded-joint-design-infeasibility-proved"});result["binary64InfeasibilityProved"]=json!(false);}
    else if proof["exactRealFeasibleWitnessProved"]==true{
     let witness=&proof["witness"];let original=&witness["actualNativeSourceExecution"];let desired=problem["targets"].as_array().unwrap();
     if original["state"]=="completed"{let score=residual(&original["result"],outputs,desired)?;let witness_matched=score<=tolerance_n*tolerance_n;result["actualNativeOriginalWitnessWeightedSquaredResidual"]=json!(score);
      if witness_matched{result["state"]=json!(if local_matched{"actual-native-source-target-matched-exact-real-witness"}else{"actual-native-original-source-witness-recovered"});result["recoveredOriginalModelInput"]=witness["binary64Input"].clone();}
      else{result["state"]=json!(if local_matched{"actual-native-source-target-matched-exact-real-box-witness-only"}else{"necessary-exact-real-box-witness-not-joint-target"});}
      if !local_matched{if let(Some(solver),Some(candidate_input))=(native_program,witness.get("binary64Input").filter(|v|v.is_object())){let mut revised=problem.clone();let starts=revised["initials"].as_array_mut().unwrap();if !starts.contains(candidate_input){if starts.len()==8{starts.pop();}starts.push(candidate_input.clone());}
       let refined=native(solver,&revised,&refinement_grant,cancel)?;result["actualNativeSolverRefinementFromDiscoveredWitness"]=refined.clone();if refined["state"]=="completed"&&refined["result"]["best"]["withinTargetTolerance"]==true{
        let design=&refined["result"]["best"];let replay=native(p,&design["candidateInput"],&refinement_grant,cancel)?;if replay["state"]=="completed"&&residual(&replay["result"],outputs,desired)?<=tolerance_n*tolerance_n{result["state"]=json!("actual-native-solver-recovered-by-exact-witness");result["recoveredOriginalModelInput"]=design["candidateInput"].clone();result["actualRefinedOriginalSourceReplay"]=replay;}}}}
     }else{result["state"]=json!(if local_matched{"actual-native-source-target-matched-exact-real-witness-no-native-replay"}else{"exact-real-box-witness-native-replay-unresolved"});}
    }else{result["state"]=json!(if local_matched{"actual-native-source-target-matched-proof-unresolved"}else{"bounded-design-unresolved"});}
   }
  }receipts.push(result);
 }
 let digest=asterion_store::operative::digest("control.target-source-program",p).map_err(|e|e.to_string())?;
 Ok(json!({"schema":"asterion.control.native-certified-design/1","state":"native-local-inverse-and-exact-domain-investigation-completed","sourceRoot":root,"originalObjective":objective,"originalModelDigest":digest,"originalModelSourcePreserved":true,"originalSolverOrProofAlgorithmProvided":false,"actualLocalInverseConstruction":local.as_ref().ok(),"localInverseUnavailable":local.as_ref().err(),"actualDesignInvestigations":receipts,"localFailureNeverProvesGlobalInfeasibility":true,"exactRealProofDoesNotClaimBinary64Equivalence":true,"physicalExperimentExecuted":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
}
