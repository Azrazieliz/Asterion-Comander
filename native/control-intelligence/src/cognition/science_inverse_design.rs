//! Construct reusable bounded inverse solvers from actual owned numerical
//! source. The Jacobian is derived, not supplied; damped normal equations,
//! Cholesky factorization, projection and retry are emitted as native source.
use super::{continuation,science_derivative};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone)]struct Parameter{name:String,low:f64,high:f64}
#[derive(Clone)]struct Target{path:String,sigma:f64}
fn text<'a>(v:&'a Value,k:&str)->Result<&'a str,String>{v[k].as_str().filter(|s|!s.trim().is_empty()).ok_or_else(||format!("E_TYPE: {k}"))}
fn number(v:&Value)->Result<f64,String>{v.as_f64().filter(|x|x.is_finite()).ok_or("E_TYPE: finite inverse problem number".into())}
fn c(v:Value)->Value{json!({"op":"const","value":v})}fn n(x:f64)->Value{c(json!(x))}fn v(s:&str)->Value{json!({"op":"var","name":s})}
fn g(x:Value,path:&str)->Value{if path.is_empty(){x}else{json!({"op":"get","value":x,"path":path})}}
fn a(op:&str,xs:Vec<Value>)->Value{json!({"op":"arithmetic","operator":op,"args":xs})}
fn add(xs:Vec<Value>)->Value{if xs.is_empty(){n(0.)}else if xs.len()==1{xs[0].clone()}else{a("add",xs)}}
fn sub(x:Value,y:Value)->Value{a("sub",vec![x,y])}fn mul(x:Value,y:Value)->Value{a("mul",vec![x,y])}fn div(x:Value,y:Value)->Value{a("div",vec![x,y])}fn sq(x:Value)->Value{mul(x.clone(),x)}
fn cmp(op:&str,x:Value,y:Value)->Value{json!({"op":"compare","operator":op,"args":[x,y]})}
fn iff(cond:Value,x:Value,y:Value)->Value{json!({"op":"if","condition":cond,"then":x,"else":y})}
fn rec(items:Vec<(&str,Value)>)->Value{json!({"op":"record","fields":items.into_iter().collect::<BTreeMap<_,_>>()})}
fn call(s:&str,args:Vec<Value>)->Value{json!({"op":"call","name":s,"args":args})}
fn bind(bs:&mut Vec<Value>,name:&str,value:Value)->Value{bs.push(json!({"name":name,"value":value}));v(name)}
fn lets(bs:Vec<Value>,body:Value)->Value{json!({"op":"let","bindings":bs,"body":body})}
fn input(path:&str)->Value{json!({"op":"input","path":path})}
fn esc(s:&str)->String{s.replace("~","~0").replace("/","~1")}
fn rec_key(x:Value,s:&str)->Value{g(x,&format!("/{}",esc(s)))}
fn idx(x:Value,i:usize)->Value{g(x,&format!("/{i}"))}
fn rebase(node:&Value)->Value{match node{Value::Object(o)=>{if node["op"]=="input"{return g(v("model_input"),node["path"].as_str().unwrap_or(""));}if node["op"]=="const"{return node.clone();}Value::Object(o.iter().map(|(k,x)|(k.clone(),rebase(x))).collect())},Value::Array(a)=>Value::Array(a.iter().map(rebase).collect()),_=>node.clone()}}
fn run(p:&Value,i:&Value,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: inverse source design".into());}let r=continuation::run(p,i,grant,cancel)?;if r["state"]!="completed"{return Err(format!("E_EVIDENCE: owned numerical source incomplete {}",r["blocker"]));}Ok(r["result"].clone())}

fn solver(derivative:&Value,primal:&Value,parameters:&[Parameter],targets:&[Target],keys:&[String],maximum:u64,tolerance:f64)->Value{
 let cols=parameters.len();let rows=targets.len();
 let residual=|result:Value,i:usize,target_vals:Value|div(sub(g(result,&targets[i].path),idx(target_vals,i)),n(targets[i].sigma));
 let loss=|value:Value,target_vals:Value|add((0..rows).map(|i|sq(residual(value.clone(),i,target_vals.clone()))).collect());
 let mut bs=vec![];let current=g(v("search_state"),"/modelInput");let damping=g(v("search_state"),"/damping");
 let model=bind(&mut bs,"model_derivatives",call("evaluate_derivatives",vec![current.clone()]));
 let mut rr=vec![];let mut j=vec![];
 for i in 0..rows{rr.push(bind(&mut bs,&format!("residual_{i}"),residual(g(model.clone(),"/value"),i,v("target_values"))));
  let mut jr=vec![];for(k,p)in parameters.iter().enumerate(){let derivative=g(idx(g(model.clone(),"/derivatives"),k),"/value");
   jr.push(bind(&mut bs,&format!("jac_{i}_{k}"),mul(g(derivative,&targets[i].path),n((p.high-p.low)/targets[i].sigma))));}j.push(jr);}
 let mut gradient=vec![];for k in 0..cols{gradient.push(bind(&mut bs,&format!("gradient_{k}"),add((0..rows).map(|i|mul(j[i][k].clone(),rr[i].clone())).collect())));}
 // Cholesky lower triangle of J^T J + positive damping. Sequential
 // lexical bindings preserve the actual dependency graph of the solver.
 let mut l=vec![vec![Value::Null;cols];cols];
 for i in 0..cols{for k in 0..=i{let mut h=add((0..rows).map(|r|mul(j[r][i].clone(),j[r][k].clone())).collect());if i==k{h=add(vec![h,damping.clone()]);}
  let remainder=sub(h,add((0..k).map(|r|mul(l[i][r].clone(),l[k][r].clone())).collect()));
  l[i][k]=bind(&mut bs,&format!("chol_{i}_{k}"),if i==k{a("sqrt",vec![remainder])}else{div(remainder,l[k][k].clone())});}}
 let mut y:Vec<Value>=vec![];for i in 0..cols{let numerator=sub(gradient[i].clone(),add((0..i).map(|k|mul(l[i][k].clone(),y[k].clone())).collect()));
  y.push(bind(&mut bs,&format!("forward_{i}"),div(numerator,l[i][i].clone())));}
 let mut dx=vec![Value::Null;cols];for i in (0..cols).rev(){let numerator=sub(y[i].clone(),add((i+1..cols).map(|k|mul(l[k][i].clone(),dx[k].clone())).collect()));
  dx[i]=bind(&mut bs,&format!("backward_{i}"),div(numerator,l[i][i].clone()));}
 let trial=json!({"op":"record","fields":keys.iter().map(|key|{let old=rec_key(current.clone(),key);let val=if let Some((i,p))=parameters.iter().enumerate().find(|(_,p)|p.name==*key){a("max",vec![n(p.low),a("min",vec![n(p.high),sub(old,mul(n(p.high-p.low),dx[i].clone()))])])}else{old};(key.clone(),val)}).collect::<BTreeMap<_,_>>()});
 let proposed=bind(&mut bs,"trial_input",trial);let predicted=bind(&mut bs,"trial_prediction",call("evaluate_primal",vec![proposed.clone()]));
 let old_loss=g(v("search_state"),"/loss");let trial_loss=bind(&mut bs,"trial_loss",loss(predicted.clone(),v("target_values")));let better=cmp("lt",trial_loss.clone(),old_loss.clone());
 let next=iff(better,rec(vec![("modelInput",proposed),("prediction",predicted),("loss",trial_loss),("damping",a("max",vec![n(1e-12),mul(damping.clone(),n(0.3))]))]),rec(vec![("modelInput",current),("prediction",g(v("search_state"),"/prediction")),("loss",old_loss),("damping",mul(damping,n(10.)))]));
 let initial_prediction=call("evaluate_primal",vec![v("initial_model_input")]);let mut sb=vec![];let prediction=bind(&mut sb,"initial_prediction",initial_prediction);
 let initial=rec(vec![("modelInput",v("initial_model_input")),("prediction",prediction.clone()),("loss",loss(prediction,v("target_values"))),("damping",n(0.01))]);
 let bounds=parameters.iter().flat_map(|p|{let x=rec_key(v("initial_model_input"),&p.name);[cmp("ge",x.clone(),n(p.low)),cmp("le",x,n(p.high))]}).collect::<Vec<_>>();
 let initial=json!({"op":"assert","condition":{"op":"and","items":bounds},"code":"E_SCIENCE_DESIGN_INITIAL_BOUNDS","value":initial});
 let loop_condition=json!({"op":"and","items":[cmp("gt",g(v("search_state"),"/loss"),n(tolerance*tolerance)),cmp("lt",g(v("search_state"),"/damping"),n(1e12))]});
 let iter=json!({"op":"iterate","stateName":"search_state","indexName":"iteration","initial":initial,"maximum":c(json!(maximum)),"condition":loop_condition,"body":lets(bs,next)});
 let finished=bind(&mut sb,"finished_search",iter);let end=g(finished.clone(),"/state");let end_loss=g(end.clone(),"/loss");let solved=rec(vec![("candidateInput",g(end.clone(),"/modelInput")),("actualModelPrediction",g(end,"/prediction")),("weightedSquaredResidual",end_loss.clone()),("withinTargetTolerance",cmp("le",end_loss,n(tolerance*tolerance))),("iterations",g(finished.clone(),"/iterations")),("terminatedBeforeIterationBound",g(finished,"/complete"))]);let solve_body=lets(sb,solved);
 let functions=json!({"evaluate_derivatives":{"parameters":["model_input"],"body":rebase(derivative)},"evaluate_primal":{"parameters":["model_input"],"body":rebase(primal)},"solve_start":{"parameters":["initial_model_input","target_values"],"body":solve_body}});
 let starts=input("/initials");let mut body_bindings=vec![];
 let alternatives=bind(&mut body_bindings,"alternatives",json!({"op":"map","value":starts,"itemName":"start_input","indexName":"start_index","body":call("solve_start",vec![v("start_input"),input("/targets")])}));
 let best=json!({"op":"fold","value":alternatives.clone(),"initial":idx(alternatives.clone(),0),"itemName":"trial_result","indexName":"trial_index","accumulatorName":"best_result","body":iff(cmp("lt",g(v("trial_result"),"/weightedSquaredResidual"),g(v("best_result"),"/weightedSquaredResidual")),v("trial_result"),v("best_result"))});
 let body=lets(body_bindings,rec(vec![("best",best),("allStarts",alternatives)]));
 json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,"body":body})
}
fn diagnostics(derivative:&Value,params:&[Parameter],targets:&[Target])->Result<Value,String>{
 let n=params.len();let mut j=vec![vec![0.;n];targets.len()];for(i,t)in targets.iter().enumerate(){for(k,p)in params.iter().enumerate(){j[i][k]=number(derivative["derivatives"][k]["value"].pointer(&t.path).ok_or("E_EVIDENCE: derivative result port")?)?*(p.high-p.low)/t.sigma;}}
 // Rank diagnostic on normalized weighted Jacobian using reorthogonalized
 // column Gram-Schmidt. Near-dependent parameters remain unidentifiable.
 let mut basis:Vec<Vec<f64>>=vec![];let max_col=(0..n).map(|k|j.iter().map(|r|r[k]*r[k]).sum::<f64>().sqrt()).fold(0.,f64::max);let threshold=1e-8*max_col.max(1.);let mut diagonal=vec![];
 for k in 0..n{let mut col=j.iter().map(|r|r[k]).collect::<Vec<_>>();for _ in 0..2{for b in &basis{let projection=b.iter().zip(&col).map(|(a,b)|a*b).sum::<f64>();for(i,x)in col.iter_mut().enumerate(){*x-=projection*b[i];}}}
 let length=col.iter().map(|x|x*x).sum::<f64>().sqrt();diagonal.push(length);if length>threshold{basis.push(col.into_iter().map(|x|x/length).collect());}}
 let rank=basis.len();Ok(json!({"weightedNormalizedJacobian":j,"numericalRank":rank,"parameterCount":n,"locallyIdentifiableAtCandidate":rank==n,"orthogonalColumnPivotMagnitudes":diagonal,"rankThreshold":threshold,"globalIdentifiabilityEstablished":false,"uncertaintyBoundNotClaimedFromRankAlone":true}))
}
pub(super) fn construct(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let source=&q["program"];let root=text(q,"sourceRoot")?;let objective=text(q,"objective")?;let source_digest=asterion_store::operative::digest("control.target-source-program",source).map_err(|e|e.to_string())?;
 if q.get("programDigest").is_some_and(|x|x!=&json!(source_digest)){return Err("E_INTEGRITY: original inverse model source digest".into());}
 crate::cognition::engineering::validate_owned_execution(source)?;
 let mut params=vec![];let mut names=BTreeSet::new();for p in q["parameters"].as_array().ok_or("E_TYPE: design parameter definitions")?{let name=text(p,"name")?;if name.contains(['~','/'])||!names.insert(name.to_owned()){return Err("E_TYPE: distinct flat model parameter keys".into());}let(low,high)=(number(&p["minimum"])?,number(&p["maximum"])?);if high<=low||!(high-low).is_finite(){return Err("E_RANGE: finite positive parameter span".into());}params.push(Parameter{name:name.into(),low,high});}
 let mut targets=vec![];let mut paths=BTreeSet::new();for t in q["outputs"].as_array().ok_or("E_TYPE: target output definitions")?{let path=t["path"].as_str().filter(|s|s.is_empty()||s.starts_with('/')).ok_or("E_TYPE: target output JSON pointer")?;let sigma=number(&t["scale"])?;if sigma<=0.||!paths.insert(path.to_owned()){return Err("E_TYPE: distinct targets and positive residual scales".into());}targets.push(Target{path:path.into(),sigma});}
 if !(1..=4).contains(&params.len())||!(1..=8).contains(&targets.len()){return Err("E_RESOURCE: up to four continuous parameters and eight scalar target ports".into());}
 let qualification=q["qualificationInputs"].as_array().filter(|a|(2..=32).contains(&a.len())).ok_or("E_EVIDENCE: original model derivative qualification inputs")?;let keys=qualification[0].as_object().ok_or("E_TYPE: flat original model input")?.keys().cloned().collect::<Vec<_>>();if params.iter().any(|p|!keys.contains(&p.name)){return Err("E_TYPE: original model parameter field missing".into());}
 for input in qualification{if input.as_object().is_none_or(|o|o.keys().cloned().collect::<Vec<_>>()!=keys){return Err("E_TYPE: consistent original model input shape".into());}}
 let mut grant=q.get("grant").cloned().unwrap_or(json!({}));if !grant.is_object(){return Err("E_TYPE: design grant".into());}if grant["steps"].is_null(){grant["steps"]=json!(10000000);}if grant["memoryBytes"].is_null(){grant["memoryBytes"]=json!(256<<20);}
 let maximum=q["maximumIterations"].as_u64().unwrap_or(100);let tolerance=q["weightedResidualTolerance"].as_f64().unwrap_or(1e-7);if !(8..=256).contains(&maximum)||!tolerance.is_finite()||tolerance<=0.{return Err("E_RANGE: bounded solver iteration and tolerance".into());}
 let derivative=science_derivative::differentiate(&json!({"sourceRoot":root,"program":source,"programDigest":source_digest,"differentiateWithRespectTo":params.iter().map(|p|format!("/{}",p.name)).collect::<Vec<_>>(),"qualificationInputs":qualification,"grant":grant}),cancel)?;
 let derivative_body=science_derivative::normalized_numeric_body(&derivative["program"],cancel)?;let primal=science_derivative::normalized_numeric_body(source,cancel)?;
 let program=solver(&derivative_body,&primal,&params,&targets,&keys,maximum,tolerance);crate::cognition::engineering::validate_owned_execution(&program)?;
 let problems=q["qualificationProblems"].as_array().filter(|a|(2..=8).contains(&a.len())).ok_or("E_EVIDENCE: independent inverse objectives and start points")?;
 let mut evidence=vec![];for problem in problems{let initial=problem["initials"].as_array().filter(|a|(1..=8).contains(&a.len())).ok_or("E_TYPE: bounded multistart points")?;let target_vals=problem["targets"].as_array().filter(|a|a.len()==targets.len()).ok_or("E_TYPE: target value port count")?;for target in target_vals{number(target)?;}for start in initial{if start.as_object().is_none_or(|o|o.keys().cloned().collect::<Vec<_>>()!=keys){return Err("E_TYPE: complete model start input keys".into());}for p in &params{let x=number(&start[&p.name])?;if x<p.low||x>p.high{return Err("E_RANGE: initial model parameter outside bounds".into());}}}
 let actual=run(&program,problem,&grant,cancel)?;let solved=&actual["best"];let candidate=&solved["candidateInput"];
 let independent=run(source,candidate,&grant,cancel)?;if independent!=solved["actualModelPrediction"]{return Err("E_EVIDENCE: generated solver changed actual original numerical source behavior".into());}
 for p in &params{let x=number(&candidate[&p.name])?;if x<p.low||x>p.high{return Err("E_EVIDENCE: generated solver violated bounds".into());}}
 let mut squared=0.;for(i,t)in targets.iter().enumerate(){let residual=(number(independent.pointer(&t.path).ok_or("E_TYPE: original output target path")?)?-number(&target_vals[i])?)/t.sigma;squared+=residual*residual;}
 if !squared.is_finite()||(squared-number(&solved["weightedSquaredResidual"])?).abs()>1e-9*(1.+squared){return Err("E_EVIDENCE: generated inverse objective differs from original computation replay".into());}
 let local=run(&derivative["program"],candidate,&grant,cancel)?;
 evidence.push(json!({"input":problem,"actual":actual,"matched":true,"actualOriginalModelReplay":independent,"actualOriginalWeightedSquaredResidual":squared,"localIdentifiability":diagnostics(&local,&params,&targets)?,"evidenceKind":"source-executable-prediction-replay"}));}
 let digest=asterion_store::operative::digest("control.target-source-program",&program).map_err(|e|e.to_string())?;
 Ok(json!({"schema":"asterion.control.native-bounded-inverse-design/1","state":"native-inverse-design-source-proposed","sourceRoot":root,"originalObjective":objective,"originalModelDigest":source_digest,"originalModelSourcePreserved":true,"originalSolverAlgorithmProvided":false,"originalJacobianProvided":false,"nativeDerivedSymbolicJacobian":derivative,"program":program,"mechanismDigest":digest,"complete":true,"objectiveComplete":false,"sourceExamplesAreExecutablePredictions":true,"prospectiveEvaluation":evidence,"algorithm":"source-derived projected damped Gauss-Newton with symbolic Jacobian, sequential native Cholesky, adaptive damping, multi-start local selection, original-source residual replay","boundedLocalSearchNotGlobalOptimization":true,"infeasibleGoalNotProvenFromUnmatchedTarget":true,"physicalExperimentExecuted":false,"globalScientificTruthClaimed":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
