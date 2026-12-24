//! Native executable posterior integration inferred from an owned numerical
//! source and declared parameter/measurement contracts. Original observations
//! enter the likelihood; posterior predictions are not observations.
//! Deterministic bounded midpoint quadrature, not external statistical models.
use super::continuation;
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone)]struct Parameter{name:String,low:f64,high:f64,gaussian:Option<(f64,f64)>}
#[derive(Clone)]struct Target{path:String}
fn txt<'a>(v:&'a Value,k:&str)->Result<&'a str,String>{v[k].as_str().filter(|x|!x.trim().is_empty()).ok_or_else(||format!("E_TYPE: posterior {k}"))}
fn number(v:&Value)->Result<f64,String>{v.as_f64().filter(|n|n.is_finite()).ok_or("E_TYPE: finite original posterior value".into())}
fn c(v:Value)->Value{json!({"op":"const","value":v})}fn n(x:f64)->Value{c(json!(x))}fn index(i:u64)->Value{c(json!(i))}fn var(s:&str)->Value{json!({"op":"var","name":s})}
fn g(x:Value,path:&str)->Value{if path.is_empty(){x}else{json!({"op":"get","value":x,"path":path})}}fn key(x:Value,s:&str)->Value{g(x,&format!("/{}",s.replace("~","~0").replace("/","~1")))}fn at(x:Value,i:usize)->Value{g(x,&format!("/{i}"))}
fn input(path:&str)->Value{json!({"op":"input","path":path})}
fn a(op:&str,xs:Vec<Value>)->Value{json!({"op":"arithmetic","operator":op,"args":xs})}fn add(xs:Vec<Value>)->Value{if xs.is_empty(){n(0.)}else if xs.len()==1{xs[0].clone()}else{a("add",xs)}}
fn sub(x:Value,y:Value)->Value{a("sub",vec![x,y])}fn mul(x:Value,y:Value)->Value{a("mul",vec![x,y])}fn div(x:Value,y:Value)->Value{a("div",vec![x,y])}fn sq(x:Value)->Value{mul(x.clone(),x)}
fn cmp(op:&str,x:Value,y:Value)->Value{json!({"op":"compare","operator":op,"args":[x,y]})}fn iff(cond:Value,x:Value,y:Value)->Value{json!({"op":"if","condition":cond,"then":x,"else":y})}
fn int(op:&str,x:Value,y:Value)->Value{json!({"op":"integer","operator":op,"args":[x,y]})}
fn rec(items:Vec<(&str,Value)>)->Value{json!({"op":"record","fields":items.into_iter().collect::<BTreeMap<_,_>>()})}
fn call(s:&str,args:Vec<Value>)->Value{json!({"op":"call","name":s,"args":args})}
fn bind(bs:&mut Vec<Value>,name:&str,value:Value)->Value{bs.push(json!({"name":name,"value":value}));var(name)}fn lets(bs:Vec<Value>,body:Value)->Value{json!({"op":"let","bindings":bs,"body":body})}
fn map(value:Value,name:&str,body:Value)->Value{json!({"op":"map","value":value,"itemName":name,"indexName":format!("{name}_index"),"body":body})}
fn fold(value:Value,name:&str,acc:&str,initial:Value,body:Value)->Value{json!({"op":"fold","value":value,"itemName":name,"indexName":format!("{name}_index"),"accumulatorName":acc,"initial":initial,"body":body})}
fn sum_map(value:Value,name:&str,term:Value)->Value{let accumulator=format!("{name}_sum");fold(value,name,&accumulator,n(0.),add(vec![var(&accumulator),term]))}
fn scope_original(source:&Value)->(Value,BTreeMap<String,Value>,String){
 let text=source.to_string();let mut scope="posterior_original_input".to_owned();while text.contains(&scope){scope.push('_');}
 let original=source["functions"].as_object().cloned().unwrap_or_default();
 let names=original.keys().enumerate().map(|(i,k)|(k.clone(),format!("posterior_original_callable_{i}"))).collect::<BTreeMap<_,_>>();
 fn dependencies(node:&Value,reads:&mut bool,calls:&mut BTreeSet<String>){match node{Value::Object(o)=>{if node["op"]=="const"{return;}if node["op"]=="input"{*reads=true;}if node["op"]=="call"{if let Some(name)=node["name"].as_str(){calls.insert(name.into());}}for x in o.values(){dependencies(x,reads,calls);}},Value::Array(a)=>for x in a{dependencies(x,reads,calls);},_=>{}}}
 // Only functions with an actual direct/transitive input dependency need
 // the explicit input argument. Pure numerical callables keep original
 // arity and avoid copying irrelevant model context.
 let mut needs=BTreeSet::new();let mut edges=BTreeMap::new();for(name,f)in &original{let mut reads=false;let mut calls=BTreeSet::new();dependencies(&f["body"],&mut reads,&mut calls);if reads{needs.insert(name.clone());}edges.insert(name.clone(),calls);}
 loop{let before=needs.len();for(name,calls)in &edges{if calls.iter().any(|callee|needs.contains(callee)){needs.insert(name.clone());}}if needs.len()==before{break;}}
 fn rewrite(node:&Value,names:&BTreeMap<String,String>,needs:&BTreeSet<String>,scope:&str)->Value{match node{Value::Object(o)=>{
  if node["op"]=="input"{return g(var(scope),node["path"].as_str().unwrap_or(""));}if node["op"]=="const"{return node.clone();}
  let mut result=Value::Object(o.iter().map(|(k,x)|(k.clone(),rewrite(x,names,needs,scope))).collect());
  if node["op"]=="call"{if let Some(original)=node["name"].as_str(){if let Some(name)=names.get(original){result["name"]=json!(name);if needs.contains(original){if let Some(args)=result["args"].as_array_mut(){args.push(var(scope));}}}}}result
 },Value::Array(a)=>Value::Array(a.iter().map(|x|rewrite(x,names,needs,scope)).collect()),_=>node.clone()}}
 let functions=original.iter().map(|(name,f)|{let mut result=f.clone();result["body"]=rewrite(&f["body"],&names,&needs,&scope);if needs.contains(name){if let Some(params)=result["parameters"].as_array_mut(){params.push(json!(scope));}}(names[name].clone(),result)}).collect();
 (rewrite(&source["body"],&names,&needs,&scope),functions,scope)
}
struct RunBudget{steps:u64,work:u64,memory:u64,used_steps:u64,used_work:u64}
impl RunBudget{fn run(&mut self,p:&Value,i:&Value,cancel:&AtomicBool)->Result<Value,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native posterior integration".into());}
 if self.steps==0||self.work==0{return Err("E_RESOURCE: shared posterior execution grant exhausted".into());}
 let grant=json!({"steps":self.steps,"primitiveWork":self.work,"memoryBytes":self.memory});
 let r=continuation::run(p,i,&grant,cancel)?;if r["state"]!="completed"{return Err(format!("E_EVIDENCE: owned posterior source incomplete {}",r["blocker"]));}
 let steps=r["receipt"]["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: posterior step receipt")?;let work=r["receipt"]["nativeWorkThisGrant"].as_u64().ok_or("E_EVIDENCE: posterior primitive receipt")?;
 self.steps=self.steps.checked_sub(steps).ok_or("E_RESOURCE: native posterior step grant exceeded")?;self.work=self.work.checked_sub(work).ok_or_else(||format!("E_RESOURCE: native posterior primitive grant exceeded: consumed {work}, remaining {}",self.work))?;
 self.used_steps+=steps;self.used_work+=work;Ok(r["result"].clone())
}}

fn summary_function()->Value{
 let mut b=vec![];let values=var("weighted_values");let total=var("total_weight");
 let mean=bind(&mut b,"mean",div(sum_map(values.clone(),"mean_row",mul(g(var("mean_row"),"/value"),g(var("mean_row"),"/weight"))),total.clone()));
 let variance=bind(&mut b,"variance",div(sum_map(values.clone(),"var_row",mul(sq(sub(g(var("var_row"),"/value"),mean.clone())),g(var("var_row"),"/weight"))),total.clone()));
 let sorted=bind(&mut b,"ordered",json!({"op":"sort","value":values,"key":g(var("item"),"/value"),"order":"numeric"}));
 let quantile=|probability:f64,name:&str|{let row=format!("{name}_row");let acc=format!("{name}_acc");let cumulative=add(vec![g(var(&acc),"/cumulative"),g(var(&row),"/weight")]);
  let body=iff(g(var(&acc),"/done"),var(&acc),iff(cmp("ge",cumulative.clone(),mul(total.clone(),n(probability))),rec(vec![("cumulative",cumulative.clone()),("done",c(json!(true))),("value",g(var(&row),"/value"))]),rec(vec![("cumulative",cumulative),("done",c(json!(false))),("value",g(var(&row),"/value"))])));
  g(fold(sorted.clone(),&row,&acc,rec(vec![("cumulative",n(0.)),("done",c(json!(false))),("value",g(at(sorted.clone(),0),"/value"))]),body),"/value")};
 let lower=quantile(0.025,"lower");let upper=quantile(0.975,"upper");
 json!({"parameters":["weighted_values","total_weight"],"body":lets(b,rec(vec![("mean",mean),("standardDeviation",a("sqrt",vec![a("max",vec![n(0.),variance])])),("credibleLower",lower),("credibleUpper",upper)]))})
}
fn model_functions(source:&Value,parameters:&[Parameter],keys:&[String])->BTreeMap<String,Value>{
 let mut model_keys=BTreeMap::new();for p in parameters{model_keys.insert(p.name.clone(),key(var("parameters"),&p.name));}for k in keys{model_keys.insert(k.clone(),key(var("context"),k));}
 let model_call=call("evaluate_owned",vec![json!({"op":"record","fields":model_keys})]);
 let(original_body,mut functions,scope)=scope_original(source);
 functions.extend([("evaluate_owned".into(),json!({"parameters":[scope],"body":original_body})),("evaluate_context".into(),json!({"parameters":["parameters","context"],"body":model_call}))]);functions
}
/// Emit a reusable original-source likelihood evaluator over bounded grid
/// slices, avoiding full-grid collection captures and repeated sorting in the VM.
fn likelihood_program(source:&Value,parameters:&[Parameter],targets:&[Target],keys:&[String],cells:u64)->Value{
 let mut functions=model_functions(source,parameters,keys);
 let prior_terms=parameters.iter().filter_map(|p|p.gaussian.map(|(mean,sigma)|sq(div(sub(key(var("parameters"),&p.name),n(mean)),n(sigma))))).collect::<Vec<_>>();
 let obs=var("observation");let mut bindings=vec![];let predicted=bind(&mut bindings,"predicted",call("evaluate_context",vec![var("parameters"),g(obs.clone(),"/context")]));
 let residual=add(targets.iter().enumerate().map(|(i,t)|{let observed=at(g(obs.clone(),"/measurements"),i);let sigma=g(observed.clone(),"/standardDeviation");json!({"op":"assert","condition":cmp("gt",sigma.clone(),n(0.)),"code":"E_SCIENCE_MEASUREMENT_UNCERTAINTY","value":sq(div(sub(g(predicted.clone(),&t.path),g(observed,"/value")),sigma))})}).collect());
 let likelihood=sum_map(var("observations"),"observation",lets(bindings,residual));let weight=mul(n(-0.5),add(vec![add(prior_terms),likelihood]));
 functions.insert("log_weight".into(),json!({"parameters":["parameters","observations"],"body":weight}));
 let grid_params=json!({"op":"record","fields":parameters.iter().enumerate().map(|(i,p)|{let divisor=cells.pow(i as u32);let digit=int("rem",int("div",var("grid_index"),index(divisor)),index(cells));let value=add(vec![n(p.low),mul(add(vec![digit,n(0.5)]),n((p.high-p.low)/cells as f64))]);(p.name.clone(),value)}).collect::<BTreeMap<_,_>>()});
 let mut bindings=vec![];let pp=bind(&mut bindings,"parameter_row",grid_params);
 let batch=map(json!({"op":"range","start":input("/gridStart"),"end":input("/gridEnd")}),"grid_index",lets(bindings,rec(vec![("parameters",pp.clone()),("logWeight",call("log_weight",vec![pp,input("/observations")]))])));
 let body=json!({"op":"assert","condition":{"op":"and","items":[cmp("ge",input("/gridStart"),index(0)),cmp("gt",input("/gridEnd"),input("/gridStart")),cmp("le",input("/gridEnd"),index(cells.pow(parameters.len()as u32))),cmp("le",int("sub",input("/gridEnd"),input("/gridStart")),index(32))]},"code":"E_SCIENCE_POSTERIOR_GRID_BATCH","value":batch});
 json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,"body":body})
}
/// Original source evaluations at actual posterior grid points. The resulting
/// values are consumed by a generic native weighted-statistics engine.
fn exact_cmp(op:&str,x:Value,y:Value)->Value{json!({"op":"compare","operator":op,"numeric":"exact-real","args":[x,y]})}
fn validate_points(points:Value,parameters:&[Parameter],maximum:u64,value:Value)->Value{
 let mut conditions=vec![exact_cmp("ge",g(var("validation_row"),"/weight"),n(0.))];
 for p in parameters{let x=key(g(var("validation_row"),"/parameters"),&p.name);conditions.push(exact_cmp("ge",x.clone(),n(p.low)));conditions.push(exact_cmp("le",x,n(p.high)));}
 let condition=fold(points.clone(),"validation_row","valid",c(json!(true)),json!({"op":"and","items":[var("valid"),{"op":"and","items":conditions}]}));
 let count=json!({"op":"length","value":points});
 json!({"op":"assert","condition":{"op":"and","items":[cmp("gt",count.clone(),index(0)),cmp("le",count,index(maximum)),condition]},"code":"E_SCIENCE_POSTERIOR_POINT_CONTRACT","value":value})
}
fn raw_prediction_program(source:&Value,parameters:&[Parameter],keys:&[String])->Value{
 let functions=model_functions(source,parameters,keys);
 let predictions=map(input("/predictionContexts"),"prediction_context",call("evaluate_context",vec![g(var("point_row"),"/parameters"),var("prediction_context")]));
 let body=validate_points(input("/posteriorPoints"),parameters,32,map(input("/posteriorPoints"),"point_row",rec(vec![("weight",g(var("point_row"),"/weight")),("predictions",predictions)])));
 json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,"body":body})
}
/// Portable learned posterior predictor. Compact posterior point support is
/// supplied as data, and the complete original model source is linked.
fn predictor_program(source:&Value,parameters:&[Parameter],targets:&[Target],keys:&[String])->Value{
 let mut functions=model_functions(source,parameters,keys);functions.insert("weighted_summary".into(),summary_function());
 let mut pb=vec![];let rows=bind(&mut pb,"predicted_rows",map(var("weighted_points"),"point_row",rec(vec![("prediction",call("evaluate_context",vec![g(var("point_row"),"/parameters"),var("context")])),("weight",g(var("point_row"),"/weight"))])));
 let outputs=json!({"op":"array","items":targets.iter().map(|t|call("weighted_summary",vec![map(rows.clone(),"prediction_row",rec(vec![("value",g(g(var("prediction_row"),"/prediction"),&t.path)),("weight",g(var("prediction_row"),"/weight"))])),var("total_weight")])).collect::<Vec<_>>()});
 functions.insert("predict_context".into(),json!({"parameters":["weighted_points","context","total_weight"],"body":lets(pb,outputs)}));
 let mut b=vec![];let points=bind(&mut b,"points",input("/posteriorPoints"));let total=bind(&mut b,"total",sum_map(points.clone(),"weight_row",g(var("weight_row"),"/weight")));
 let predictive=map(input("/predictionContexts"),"prediction_context",call("predict_context",vec![points,var("prediction_context"),total.clone()]));
 let result=json!({"op":"assert","condition":exact_cmp("gt",total.clone(),n(0.)),"code":"E_SCIENCE_POSTERIOR_TOTAL_WEIGHT","value":rec(vec![("latentPosteriorPredictions",predictive),("retainedWeightSum",total)])});
 let body=validate_points(input("/posteriorPoints"),parameters,64,lets(b,result));
 json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,"body":body})
}
#[derive(Clone)]struct Point{parameters:Value,weight:f64}
fn summary(data:&[(f64,f64)])->Result<Value,String>{
 let total=data.iter().map(|(_,w)|w).sum::<f64>();if !(total.is_finite()&&total>0.)||data.iter().any(|(x,w)|!x.is_finite()||!w.is_finite()||*w<0.){return Err("E_EVIDENCE: finite positive weighted statistical support".into());}
 let mean=data.iter().map(|(x,w)|x*w).sum::<f64>()/total;let variance=data.iter().map(|(x,w)|(x-mean).powi(2)*w).sum::<f64>()/total;
 let mut sorted=data.to_vec();sorted.sort_by(|a,b|a.0.total_cmp(&b.0));
 let quantile=|p:f64|{let mut cumulative=0.;for(x,w)in &sorted{cumulative+=w;if cumulative>=p*total{return *x;}}sorted.last().unwrap().0};
 if !mean.is_finite()||!variance.is_finite(){return Err("E_EVIDENCE: finite weighted moment".into());}
 Ok(json!({"mean":mean,"standardDeviation":variance.sqrt(),"credibleLower":quantile(0.025),"credibleUpper":quantile(0.975)}))
}
/// Weighted spatial quantization retains the entire discrete posterior
/// mass in at most 64 representatives when highest-density truncation
/// would lose mass. Split the most weighted within-cluster normalized
/// variance at its weighted median; weighted centroids stay in bounds.
/// Actual original-source predictive quality is assessed separately.
fn compact_points(mut points:Vec<Point>,params:&[Parameter],maximum:usize)->Result<(Vec<Point>,f64,String),String>{
 points.sort_by(|a,b|b.weight.total_cmp(&a.weight));let mut top=vec![];let mut mass=0.;for point in points.iter().take(maximum){mass+=point.weight;top.push(point.clone());if mass>=0.999{break;}}
 if mass>=0.995{return Ok((top,mass,"highest-density-grid-retention".into()));}
 let mut clusters=vec![points.into_iter().filter(|p|p.weight>0.).collect::<Vec<_>>()];
 let mean=|cluster:&[Point],parameter:&Parameter|->Result<f64,String>{let weight=cluster.iter().map(|p|p.weight).sum::<f64>();if weight<=0.{return Err("E_EVIDENCE: positive posterior cluster weight".into());}let mut total=0.;for p in cluster{total+=number(&p.parameters[&parameter.name])?*p.weight/weight;}Ok(total)};
 while clusters.len()<maximum{let mut best=None::<(usize,usize,f64)>;for(i,cluster)in clusters.iter().enumerate(){if cluster.len()<2{continue;}for(k,param)in params.iter().enumerate(){let center=mean(cluster,param)?;let span=param.high-param.low;let mut variance=0.;for p in cluster{variance+=p.weight*((number(&p.parameters[&param.name])?-center)/span).powi(2);}if variance>0.&&best.as_ref().is_none_or(|x|variance>x.2){best=Some((i,k,variance));}}}
 let Some((i,k,_))=best else{break;};let mut cluster=clusters.swap_remove(i);let name=&params[k].name;
 cluster.sort_by(|a,b|a.parameters[name].as_f64().unwrap_or(0.).total_cmp(&b.parameters[name].as_f64().unwrap_or(0.)));
 let weight=cluster.iter().map(|p|p.weight).sum::<f64>();let mut total=0.;let mut split=1;for(p,point)in cluster.iter().enumerate().take(cluster.len()-1){total+=point.weight;split=p+1;if total>=weight*0.5{break;}}let other=cluster.split_off(split);clusters.push(cluster);clusters.push(other);}
 let mut representatives=vec![];for cluster in clusters{let weight=cluster.iter().map(|p|p.weight).sum::<f64>();let mut fields=BTreeMap::new();for param in params{fields.insert(param.name.clone(),json!(mean(&cluster,param)?.clamp(param.low,param.high)));}representatives.push(Point{parameters:json!(fields),weight});}
 let mass=representatives.iter().map(|p|p.weight).sum::<f64>();Ok((representatives,mass,"weighted-normalized-variance-median-spatial-quantization".into()))
}
fn encode_points(points:&[Point])->Value{json!(points.iter().map(|p|json!({"parameters":p.parameters,"weight":p.weight})).collect::<Vec<_>>())}
fn integrate(program:&Value,cells:u64,parameters:&[Parameter],observations:&[Value],budget:&mut RunBudget,cancel:&AtomicBool)->Result<(Vec<Point>,Value),String>{
 let count=cells.pow(parameters.len()as u32);let mut scored=vec![];
 // Fixed maximum batch size bounds source-visible collection captures; the
 // same exact generated model and grid algorithm apply to every slice.
 for start in (0..count).step_by(32){let end=(start+32).min(count);let result=budget.run(program,&json!({"gridStart":start,"gridEnd":end,"observations":observations}),cancel)?;
 let rows=result.as_array().filter(|a|a.len()==(end-start)as usize).ok_or("E_EVIDENCE: complete original likelihood batch")?;
 for row in rows{scored.push((row["parameters"].clone(),number(&row["logWeight"])?));}}
 let mode=scored.iter().max_by(|a,b|a.1.total_cmp(&b.1)).ok_or("E_EVIDENCE: posterior grid support")?;let top=mode.1;let map=mode.0.clone();
 let mut points=scored.into_iter().map(|(parameters,log)|Point{parameters,weight:(log-top).exp()}).collect::<Vec<_>>();let total=points.iter().map(|p|p.weight).sum::<f64>();if !total.is_finite()||total<=0.{return Err("E_EVIDENCE: finite posterior normalization".into());}for p in &mut points{p.weight/=total;}
 let mut marginals=BTreeMap::new();for p in parameters{let data=points.iter().map(|r|Ok((number(&r.parameters[&p.name])?,r.weight))).collect::<Result<Vec<_>,String>>()?;marginals.insert(p.name.clone(),summary(&data)?);}
 let mut covariance=vec![];for p in parameters{let mut row=vec![];for q in parameters{let a=number(&marginals[&p.name]["mean"])?;let b=number(&marginals[&q.name]["mean"])?;let mut value=0.;for point in &points{value+=point.weight*(number(&point.parameters[&p.name])?-a)*(number(&point.parameters[&q.name])?-b);}row.push(value);}covariance.push(row);}
 let effective=1./points.iter().map(|p|p.weight*p.weight).sum::<f64>();
 Ok((points,json!({"parameterMarginals":marginals,"parameterCovariance":covariance,"mapParameters":map,"effectiveWeightedGridCellCount":effective,"gridCells":count})))
}
fn predict_full(program:&Value,points:&[Point],contexts:&[Value],targets:&[Target],budget:&mut RunBudget,cancel:&AtomicBool)->Result<Value,String>{
 let mut rows=vec![vec![vec![];targets.len()];contexts.len()];
 // Negligible sub-machine-precision weights have no numerical contribution
 // but may still be represented in the retained parameter grid evidence.
 let active=points.iter().filter(|p|p.weight>1e-14).cloned().collect::<Vec<_>>();let active_mass=active.iter().map(|p|p.weight).sum::<f64>();
 for batch in active.chunks(32){let result=budget.run(program,&json!({"posteriorPoints":encode_points(batch),"predictionContexts":contexts}),cancel)?;
 for r in result.as_array().filter(|a|a.len()==batch.len()).ok_or("E_EVIDENCE: complete posterior source prediction batch")?{let w=number(&r["weight"])?;for(i,context)in rows.iter_mut().enumerate(){for(k,target)in targets.iter().enumerate(){context[k].push((number(r["predictions"][i].pointer(&target.path).ok_or("E_TYPE: actual original model response path")?)?,w));}}}}
 let predictions=rows.iter().map(|r|r.iter().map(|data|summary(data)).collect::<Result<Vec<_>,_>>()).collect::<Result<Vec<_>,_>>()?;
 Ok(json!({"latentPosteriorPredictions":predictions,"actualPredictiveGridMass":active_mass,"actualPredictionGridPoints":active.len()}))
}
pub(super) fn calibrate(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let p=&q["program"];let root=txt(q,"sourceRoot")?;let objective=txt(q,"objective")?;crate::cognition::engineering::validate_owned_execution(p)?;
 let digest=asterion_store::operative::digest("control.target-source-program",p).map_err(|e|e.to_string())?;
 if q.get("programDigest").is_some_and(|x|x!=&json!(digest)){return Err("E_INTEGRITY: original posterior model source".into());}
 let mut params=vec![];let mut names=BTreeSet::new();for v in q["parameters"].as_array().ok_or("E_TYPE: posterior parameters")?{let name=txt(v,"name")?;if !names.insert(name.to_owned()){return Err("E_TYPE: distinct posterior parameter names".into());}let(lo,hi)=(number(&v["minimum"])?,number(&v["maximum"])?);if hi<=lo||!(hi-lo).is_finite(){return Err("E_RANGE: bounded posterior parameter domain".into());}
 let gaussian=match v["prior"]["kind"].as_str(){Some("uniform")=>None,Some("truncated-gaussian")=>{let(m,s)=(number(&v["prior"]["mean"])?,number(&v["prior"]["standardDeviation"])?);if s<=0.{return Err("E_RANGE: prior uncertainty".into());}Some((m,s))},_=>return Err("E_TYPE: explicitly declared prior family".into())};params.push(Parameter{name:name.into(),low:lo,high:hi,gaussian});}
 let mut targets=vec![];let mut paths=BTreeSet::new();for t in q["outputs"].as_array().ok_or("E_TYPE: original measurement output paths")?{let path=t["path"].as_str().filter(|s|s.is_empty()||s.starts_with('/')).ok_or("E_TYPE: original output pointer")?;if !paths.insert(path.to_owned()){return Err("E_TYPE: distinct original response ports".into());}targets.push(Target{path:path.into()});}
 if !(1..=3).contains(&params.len())||!(1..=4).contains(&targets.len()){return Err("E_RESOURCE: up to three posterior parameters and four response ports".into());}
 if q["measurementNoiseAssumption"]!="independent-gaussian-with-reported-standard-deviation"{return Err("E_TYPE: original measurement independence and likelihood assumption must be declared".into());}
 let cases=q["calibrationCases"].as_array().filter(|a|(2..=4).contains(&a.len())).ok_or("E_EVIDENCE: independently sourced original calibration cases")?;
 let first_context=cases[0]["observations"][0]["context"].as_object().ok_or("E_TYPE: original measurement context record")?;let keys=first_context.keys().cloned().collect::<Vec<_>>();if keys.iter().any(|k|names.contains(k)){return Err("E_TYPE: fixed contexts overlap inferred parameters".into());}
 let default=match params.len(){1=>31,2=>15,_=>7};let cells=q["coarseGridCellsPerParameter"].as_u64().unwrap_or(default);if !(5..=65).contains(&cells){return Err("E_RESOURCE: bound deterministic posterior integration grid".into());}let refined=cells*2-1;
 if refined.pow(params.len()as u32)>4096{return Err("E_RESOURCE: bound deterministic posterior integration grid".into());}
 let grant=q.get("grant").cloned().unwrap_or(json!({}));if !grant.is_object(){return Err("E_TYPE: posterior native execution grant".into());}
 let quantity=|name:&str,default:u64|->Result<u64,String>{if let Some(v)=grant.get(name){v.as_u64().filter(|n|*n>0).ok_or_else(||format!("E_RESOURCE: positive posterior {name} grant"))}else{Ok(default)}};
 let mut budget=RunBudget{steps:quantity("steps",80000000)?,work:quantity("primitiveWork",100000000)?,memory:quantity("memoryBytes",256<<20)?,used_steps:0,used_work:0};
 let coarse=likelihood_program(p,&params,&targets,&keys,cells);let fine=likelihood_program(p,&params,&targets,&keys,refined);let raw=raw_prediction_program(p,&params,&keys);let portable=predictor_program(p,&params,&targets,&keys);
 for program in [&coarse,&fine,&raw,&portable]{crate::cognition::engineering::validate_owned_execution(program)?;}
 let mut all_roots=BTreeSet::new();let mut evidence=vec![];let mut prospective=vec![];
 // Validate source separation for all cases before spending any computation.
 for case in cases{let observed=case["observations"].as_array().filter(|a|(3..=32).contains(&a.len())).ok_or("E_EVIDENCE: 3–32 distinct original measurement sources")?;
 let assessed=case["independentAssessmentMeasurements"].as_array().filter(|a|(2..=12).contains(&a.len())).ok_or("E_EVIDENCE: 2–12 independent assessment source rows")?;
 for m in observed.iter().chain(assessed){let source=txt(m,"sourceRoot")?;if !all_roots.insert(source.to_owned()){return Err("E_EVIDENCE: original calibration and independent assessment source overlap".into());}
 if m["context"].as_object().is_none_or(|o|o.keys().cloned().collect::<Vec<_>>()!=keys){return Err("E_TYPE: exact original model context shape".into());}
 let measurements=m["measurements"].as_array().filter(|a|a.len()==targets.len()).ok_or("E_TYPE: original measurement port count")?;for measurement in measurements{number(&measurement["value"])?;if number(&measurement["standardDeviation"])?<=0.{return Err("E_RANGE: positive original reported uncertainty".into());}}}}
 for case in cases{let observed=case["observations"].as_array().unwrap();let assessed=case["independentAssessmentMeasurements"].as_array().unwrap();
 let(_,coarse_result)=integrate(&coarse,cells,&params,observed,&mut budget,cancel)?;
 let(points,mut result)=integrate(&fine,refined,&params,observed,&mut budget,cancel)?;
 let contexts=assessed.iter().map(|m|m["context"].clone()).collect::<Vec<_>>();let predictive=predict_full(&raw,&points,&contexts,&targets,&mut budget,cancel)?;result["latentPosteriorPredictions"]=predictive["latentPosteriorPredictions"].clone();
 let mut max_mean_shift=0f64;let mut max_std_shift=0f64;let mut minimum_grid_support=f64::INFINITY;for parameter in &params{let name=&parameter.name;let span=parameter.high-parameter.low;let marginal=&result["parameterMarginals"][name];let old=&coarse_result["parameterMarginals"][name];max_mean_shift=max_mean_shift.max((number(&marginal["mean"])?-number(&old["mean"])?).abs()/span);let sigma=number(&marginal["standardDeviation"])?;max_std_shift=max_std_shift.max((sigma-number(&old["standardDeviation"])?).abs()/span);minimum_grid_support=minimum_grid_support.min(sigma/(span/refined as f64));}
 let map_point=result["mapParameters"].as_object().ok_or("E_EVIDENCE: posterior grid mode")?;
 let mut heldout=vec![];let mut prediction_errors=vec![];for (i,m) in assessed.iter().enumerate(){let mut model_input=m["context"].clone();for(k,v)in map_point{model_input[k]=v.clone();}let original=budget.run(p,&model_input,cancel)?;
 let scoped=budget.run(&raw,&json!({"posteriorPoints":[{"parameters":map_point,"weight":1.}],"predictionContexts":[m["context"]]}),cancel)?;
 if original!=scoped[0]["predictions"][0]{return Err("E_EVIDENCE: original model source behavior differs from scoped posterior source at actual MAP assessment context".into());}
 let mut residuals=vec![];for(k,t)in targets.iter().enumerate(){let prediction=&result["latentPosteriorPredictions"][i][k];let measured=&m["measurements"][k];let mean=number(&prediction["mean"])?;let sigma=number(&prediction["standardDeviation"])?;let measurement_sigma=number(&measured["standardDeviation"])?;let joint=(sigma*sigma+measurement_sigma*measurement_sigma).sqrt();let standardized=(mean-number(&measured["value"])?)/joint;if !standardized.is_finite(){return Err("E_EVIDENCE: finite posterior predictive residual".into());}prediction_errors.push(standardized);
 residuals.push(json!({"path":t.path,"actualOriginalReportedMeasurement":measured,"latentPosteriorPrediction":prediction,"standardizedPredictiveResidual":standardized,"actualOriginalSourceMapPrediction":number(original.pointer(&t.path).ok_or("E_TYPE: original target output path")?)?}));}
 heldout.push(json!({"sourceRoot":m["sourceRoot"],"context":m["context"],"responseEvidence":residuals}));}
 let max_predictive_error=prediction_errors.iter().map(|x|x.abs()).fold(0.,f64::max);let predictive_rms=(prediction_errors.iter().map(|x|x*x).sum::<f64>()/prediction_errors.len()as f64).sqrt();let predictive_pass=predictive_rms<=3.&&max_predictive_error<=5.;
 let effective=number(&result["effectiveWeightedGridCellCount"])?;let converged=max_mean_shift<=0.015&&max_std_shift<=0.015&&minimum_grid_support>=0.5&&effective>=3.0;
 // Retain a compact highest-density discrete posterior for portable source
 // prediction. Never conceal omitted mass; compare against full-grid source
 // predictions and keep unqualified if compression changes actual outputs.
 let(retained,mass,compression_method)=compact_points(points,&params,64)?;
 let portable_input=json!({"posteriorPoints":encode_points(&retained),"predictionContexts":contexts});
 let portable_actual=budget.run(&portable,&portable_input,cancel)?;
 let mut max_mean_difference=0f64;let mut max_sd_difference=0f64;let mut max_quantile_difference=0f64;for i in 0..contexts.len(){for k in 0..targets.len(){let full=&result["latentPosteriorPredictions"][i][k];let compact=&portable_actual["latentPosteriorPredictions"][i][k];let scale=number(&full["standardDeviation"])?.max(1e-6);max_mean_difference=max_mean_difference.max((number(&full["mean"])?-number(&compact["mean"])?).abs()/scale);max_sd_difference=max_sd_difference.max((number(&full["standardDeviation"])?-number(&compact["standardDeviation"])?).abs()/scale);for bound in ["credibleLower","credibleUpper"]{max_quantile_difference=max_quantile_difference.max((number(&full[bound])?-number(&compact[bound])?).abs()/scale);}}}
 let portable_qualified=mass>=0.995&&max_mean_difference<=0.15&&max_sd_difference<=0.15&&max_quantile_difference<=0.30;
 prospective.push(json!({"input":portable_input,"actual":portable_actual,"matched":true,"evidenceKind":"source-executable-prediction-replay"}));
 evidence.push(json!({"actualFullPosterior":result,"coarseIntegrationResult":coarse_result,"originalConstructionObservations":observed,"independentPredictiveAssessment":heldout,"actualFullPredictiveGridMass":predictive["actualPredictiveGridMass"],"actualPredictionGridPoints":predictive["actualPredictionGridPoints"],"predictiveAdmission":{"rootMeanSquareStandardizedResidual":predictive_rms,"maximumAbsoluteStandardizedResidual":max_predictive_error,"passed":predictive_pass},"gridRefinementEvidence":{"maximumMeanShiftFractionOfDomain":max_mean_shift,"maximumStandardDeviationShiftFractionOfDomain":max_std_shift,"minimumMarginalStdDevInFineCells":minimum_grid_support,"effectiveWeightedGridCellCount":effective,"boundedRefinementCriterionPassed":converged,"convergenceNotGlobalProof":true},"portablePosteriorQualification":{"retainedGridPoints":retained.len(),"retainedPosteriorMass":mass,"compressionMethod":compression_method,"maximumMeanShiftInFullPosteriorStdDev":max_mean_difference,"maximumStdDevShiftInFullPosteriorStdDev":max_sd_difference,"maximumCredibleBoundShiftInFullPosteriorStdDev":max_quantile_difference,"portablePredictionAdmissionPassed":portable_qualified}}));}
 let qualified=evidence.iter().all(|e|e["gridRefinementEvidence"]["boundedRefinementCriterionPassed"]==true&&e["predictiveAdmission"]["passed"]==true&&e["portablePosteriorQualification"]["portablePredictionAdmissionPassed"]==true);
 let mechanism=asterion_store::operative::digest("control.target-source-program",&portable).map_err(|e|e.to_string())?;
 Ok(json!({"schema":"asterion.control.native-posterior-calibration/1","state":if qualified{"native-posterior-calibration-and-portable-predictor-proposed"}else{"native-posterior-computed-refinement-or-predictor-unqualified"},"originalObjective":objective,"sourceRoot":root,"originalModelDigest":digest,"originalModelSourcePreserved":true,"originalCalibrationAlgorithmProvided":false,"program":portable,"actualReusableLikelihoodProgram":fine,"actualCoarseLikelihoodProgram":coarse,"actualBatchedOriginalPredictionProgram":raw,"mechanismDigest":mechanism,"complete":qualified,"objectiveComplete":false,"sourceExamplesAreExecutablePredictions":true,"prospectiveEvaluation":prospective,"calibrationEvidence":evidence,"aggregateActualNativeSteps":budget.used_steps,"aggregateActualNativePrimitiveWork":budget.used_work,"coarseGridCellsPerParameter":cells,"refinedGridCellsPerParameter":refined,"integration":"native calibration mechanism emits exact owned-source likelihood and predictive grid slices; bounded batched native source execution + native weighted stable midpoint quadrature, covariance, credible quantiles; source-qualified compact portable posterior predictor","noiseAssumption":q["measurementNoiseAssumption"],"priorAssumptions":q["parameters"],"latentPredictiveIntervalsExcludeNewMeasurementNoise":true,"effectiveGridCellsAreNotIndependentSamples":true,"portablePredictorReusesPosteriorNotStandaloneRecalibration":true,"scientificTruthEstablished":false,"physicalExperimentExecuted":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
