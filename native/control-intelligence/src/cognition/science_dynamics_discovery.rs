//! Infer coupled differential laws from original time-series state
//! observations, validate whole trajectories, and construct executable
//! numerical experiments. Measured states are not mislabeled as measured
//! derivatives; derivative targets and uncertainty are derived locally.
use super::*;
#[path="science_invariant_discovery.rs"] mod science_invariant_discovery;
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Sample{time:f64,state:BTreeMap<String,f64>,standard_deviations:BTreeMap<String,f64>}
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Trajectory{id:String,source_root:String,controls:BTreeMap<String,f64>,samples:Vec<Sample>}
type State=BTreeMap<String,f64>;
#[derive(Clone)]struct Model{fits:Vec<Fit>,selection_error:f64,projection:Option<Vec<Vec<f64>>>}
fn state_values(values:&State,vars:&[Variable])->Option<Vec<f64>>{if values.len()!=vars.len(){return None;}vars.iter().map(|v|values.get(&v.name).copied().filter(|x|finite(*x)&&*x>=v.minimum&&*x<=v.maximum)).collect()}
fn validate_trajectories(states:&[Variable],controls:&[Variable],construction:&[Trajectory],assessment:&[Trajectory])->Result<(f64,f64),String>{
 if states.is_empty()||construction.len()<5{return Err("E_EVIDENCE: sufficient separate original construction trajectories and declared state variables required".into());}
 let mut keys=BTreeSet::new();for v in states.iter().chain(controls){if !identifier(&v.name)||!keys.insert(&v.name)||!finite(v.minimum)||!finite(v.maximum)||v.minimum>=v.maximum||v.dimensions.iter().any(|(k,n)|!identifier(k)||n.unsigned_abs()>16){return Err("E_TYPE: original dynamics variable domain or dimensions".into());}}
 let mut ids=BTreeSet::new();let mut roots=BTreeSet::new();let mut min=f64::INFINITY;let mut max=0.0f64;
 for(t,trajectory)in construction.iter().chain(assessment).enumerate(){
  if trajectory.id.is_empty()||trajectory.source_root.is_empty()||!ids.insert(&trajectory.id)||!roots.insert(&trajectory.source_root)||trajectory.samples.len()<9||state_values(&trajectory.controls,controls).is_none(){return Err("E_EVIDENCE: distinct original trajectory, state and control measurements required".into());}
  let mut previous=None;for row in &trajectory.samples{if !finite(row.time)||state_values(&row.state,states).is_none()||row.standard_deviations.len()!=states.len()||states.iter().any(|v|row.standard_deviations.get(&v.name).is_none_or(|x|!finite(*x)||*x<=0.0)){return Err("E_TYPE: exact measured state and positive uncertainty required".into());}
   if let Some(old)=previous{let dt=row.time-old;if !finite(dt)||dt<=0.0{return Err("E_RANGE: original trajectory times must increase".into());}
    if t<construction.len(){min=min.min(dt);max=max.max(dt);}else if dt>max*(1.0+1e-10){return Err("E_RANGE: independent assessment time interval outside construction integration domain".into());}}
   previous=Some(row.time);
  }
 }
 if !min.is_finite()||min<=0.0{return Err("E_RESOURCE: original trajectory integration extent too irregular".into());}Ok((min,max))
}
fn local_derivative(trajectory:&Trajectory,center:usize,state:&str)->Option<(f64,f64)>{
 let samples=&trajectory.samples[center-3..=center+3];let reference=trajectory.samples[center].time;let scale=(samples[6].time-reference).abs().max((samples[0].time-reference).abs());if scale<=0.0{return None;}
 let z=samples.iter().map(|r|(r.time-reference)/scale).collect::<Vec<_>>();let columns=(0..4).map(|p|z.iter().map(|x|x.powi(p)).collect::<Vec<_>>()).collect::<Vec<_>>();
 let rows=samples.iter().enumerate().map(|(i,r)|Measurement{id:format!("local-{i}"),source_root:trajectory.source_root.clone(),input:json!({}),value:r.state[state],standard_deviation:r.standard_deviations[state],kind:"observation".into(),intervention:None}).collect::<Vec<_>>();
 let selection=(0..7).collect::<Vec<_>>();let (cubic,errors,_)=fit(&[0,1,2,3],&columns,&rows,&selection)?;let (quadratic,_,_)=fit(&[0,1,2],&columns,&rows,&selection)?;
 let derivative=cubic[1]/scale;let sigma=(errors[1]/scale).max(((cubic[1]-quadratic[1])/scale).abs()).max(1e-8);
 if finite(derivative)&&finite(sigma){Some((derivative,sigma))}else{None}
}
fn derivative_samples(construction:&[Trajectory],states:&[Variable],controls:&[Variable],state:&str)->Result<(Vec<Measurement>,Vec<usize>),String>{
 let mut rows=vec![];let mut groups=vec![];for(i,t)in construction.iter().enumerate(){for j in 3..t.samples.len()-3{
  let Some((value,sigma))=local_derivative(t,j,state)else{continue;};let input=states.iter().map(|v|(v.name.clone(),json!(t.samples[j].state[&v.name]))).chain(controls.iter().map(|v|(v.name.clone(),json!(t.controls[&v.name])))).collect::<BTreeMap<_,_>>();
  rows.push(Measurement{id:format!("derived-{}-{j}-{state}",t.id),source_root:t.source_root.clone(),input:json!(input),value,standard_deviation:sigma,kind:"derived-local-differentiation".into(),intervention:None});groups.push(i);
 }}
 if rows.len()<24{return Err("E_EVIDENCE: insufficient local derivative support".into());}Ok((rows,groups))
}
fn grouped_assess(terms:Vec<usize>,features:&[Feature],columns:&[Vec<f64>],rows:&[Measurement],groups:&[usize])->Option<Fit>{
 let all=(0..rows.len()).collect::<Vec<_>>();let (coefficients,standard_errors,chi2)=fit(&terms,columns,rows,&all)?;let folds=groups.iter().copied().max()?+1;let mut sum=0.;
 for fold in 0..folds{let training=all.iter().copied().filter(|i|groups[*i]!=fold).collect::<Vec<_>>();let(coef,_,_)=fit(&terms,columns,rows,&training)?;
  for i in all.iter().copied().filter(|i|groups[*i]==fold){let predicted=terms.iter().zip(&coef).map(|(t,c)|columns[*t][i]*c).sum::<f64>();sum+=((rows[i].value-predicted)/rows[i].standard_deviation).powi(2);}}
 let cv=sum/rows.len()as f64;if !finite(cv){return None;}let complexity=terms.iter().map(|t|feature_cost(&features[*t])).sum::<usize>();
 let criterion=cv+(terms.len()as f64*(rows.len()as f64).ln()+0.35*complexity as f64)/rows.len()as f64;
 Some(Fit{terms,coefficients,standard_errors,chi2,cv,criterion,complexity})
}
fn grouped_search(features:&[Feature],columns:&[Vec<f64>],rows:&[Measurement],groups:&[usize],memory:u64,work:&mut u64,cancel:&AtomicBool)->Result<(Vec<Fit>,usize,bool),String>{
 let folds=groups.iter().copied().max().unwrap_or(0)+1;let min_training=(0..folds).map(|g|groups.iter().filter(|v|**v!=g).count()).min().unwrap_or(0);
 let capacity=usize::try_from(memory/(512u64.saturating_add(min_training as u64*64))).unwrap_or(usize::MAX).max(1);
 let mut pair_work=*work/4;let initial_pair=pair_work;let screened=super::science_feature_pair_screen::screen_budgeted(features,columns,rows,capacity,&mut pair_work,cancel)?;*work=work.saturating_sub(initial_pair-pair_work);
 let mut seen=BTreeSet::new();let mut seen_bytes=0u64;let mut all=vec![];let mut previous=Vec::<Fit>::new();let mut attempted=0;let mut deferred=false;
 for level in 1..min_training.saturating_sub(1){let mut current=vec![];'generation:for i in 0..features.len(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: coupled differential law invention".into());}
  let mut candidates=if level==1{vec![vec![i]]}else{previous.iter().filter(|m|!m.terms.contains(&i)).map(|m|{let mut t=m.terms.clone();t.push(i);t.sort_unstable();t}).collect()};if level==2&&i==0{candidates.extend(screened.iter().cloned());}
  for terms in candidates{if seen.contains(&terms){continue;}let size=128+terms.len()as u64*8;if size>memory/4-seen_bytes.min(memory/4){deferred=true;break 'generation;}seen_bytes+=size;seen.insert(terms.clone());let k=terms.len()as u64;let cost=(rows.len()as u64).saturating_mul(k.saturating_mul(k).saturating_add(k)).saturating_mul(folds as u64+1).saturating_mul(4);
   if *work<cost{deferred=true;break 'generation;}*work-=cost;attempted+=1;if let Some(f)=grouped_assess(terms,features,columns,rows,groups){current.push(f);}
   if current.len()>capacity.saturating_mul(2){current.sort_by(|a,b|a.criterion.total_cmp(&b.criterion).then(a.complexity.cmp(&b.complexity)));current.truncate(capacity);deferred=true;}
  }
 }current.sort_by(|a,b|a.criterion.total_cmp(&b.criterion).then(a.complexity.cmp(&b.complexity)));if current.len()>capacity{current.truncate(capacity);deferred=true;}
 if current.is_empty(){break;}let improvement=previous.first().map_or(true,|old|current[0].criterion<old.criterion);all.extend(current.iter().cloned());all.sort_by(|a,b|a.criterion.total_cmp(&b.criterion).then(a.complexity.cmp(&b.complexity)));if all.len()>capacity{all.truncate(capacity);deferred=true;}previous=current;if !improvement{break;}}
 if all.is_empty(){return Err("E_EVIDENCE: no rank-valid differential hypothesis".into());}Ok((all,attempted,deferred))
}
fn field(model:&Model,features:&[Feature],states:&[Variable],controls:&[Variable],state:&State,control:&State)->Option<State>{
 let input=states.iter().map(|v|state[&v.name]).chain(controls.iter().map(|v|control[&v.name])).collect::<Vec<_>>();
 let raw=states.iter().zip(&model.fits).map(|(v,f)|predict(f,features,&input).map(|p|(v.name.clone(),p))).collect::<Option<State>>()?;
 if let Some(matrix)=&model.projection{let values=states.iter().map(|s|raw[&s.name]).collect::<Vec<_>>();states.iter().zip(matrix).map(|(s,row)|{let value=dot(row,&values);finite(value).then_some((s.name.clone(),value))}).collect()}else{Some(raw)}
}
fn advance(state:&State,rate:&State,h:f64)->Option<State>{state.iter().map(|(k,v)|{let next=v+h*rate[k];finite(next).then_some((k.clone(),next))}).collect()}
fn rk4(model:&Model,features:&[Feature],states:&[Variable],controls:&[Variable],s:&State,c:&State,h:f64)->Option<State>{
 let k1=field(model,features,states,controls,s,c)?;let k2=field(model,features,states,controls,&advance(s,&k1,h/2.)?,c)?;let k3=field(model,features,states,controls,&advance(s,&k2,h/2.)?,c)?;let k4=field(model,features,states,controls,&advance(s,&k3,h)?,c)?;
 s.iter().map(|(name,v)|{let n=v+h*(k1[name]+2.*k2[name]+2.*k3[name]+k4[name])/6.;finite(n).then_some((name.clone(),n))}).collect()
}
fn simulate(model:&Model,features:&[Feature],states:&[Variable],controls:&[Variable],initial:&State,control:&State,deltas:&[f64],hmax:f64)->Option<Vec<State>>{
 let mut current=initial.clone();let mut trace=vec![current.clone()];for dt in deltas{
  let count=(*dt/hmax).ceil().max(1.0);if !count.is_finite()||count>=usize::MAX as f64{return None;}
  let mut remaining=*dt;for _ in 0..(count as usize).saturating_add(2){if remaining<=0.0{break;}let h=remaining.min(hmax);let next=remaining-h;if next>=remaining{return None;}current=rk4(model,features,states,controls,&current,control,h)?;remaining=next;}
  if remaining>0.0{return None;}trace.push(current.clone());
 }Some(trace)
}
// Admit the actual interval lattice and vector evaluation extent before
// allocating predictions or running candidate trajectory integrations.
fn integration_work(trajectories:&[Trajectory],hmax:f64,states:usize,features:usize)->Option<u64>{
 if !hmax.is_finite()||hmax<=0.0{return None;}let mut steps=0u64;
 for t in trajectories{for dt in deltas(t){let n=(dt/hmax).ceil();if !n.is_finite()||n>=u64::MAX as f64{return None;}steps=steps.checked_add((n as u64).checked_add(2)?)?;}}
 steps.checked_mul(states as u64)?.checked_mul(64u64.checked_add((features as u64).checked_mul(8)?)?)
}
fn deltas(t:&Trajectory)->Vec<f64>{t.samples.windows(2).map(|r|r[1].time-r[0].time).collect()}
fn score(model:&Model,features:&[Feature],states:&[Variable],controls:&[Variable],trajectories:&[Trajectory],hmax:f64)->Option<f64>{let mut sum=0.;let mut count=0;for t in trajectories{let trace=simulate(model,features,states,controls,&t.samples[0].state,&t.controls,&deltas(t),hmax)?;
 for(row,pred)in t.samples.iter().zip(trace){for s in states{sum+=((row.state[&s.name]-pred[&s.name])/row.standard_deviations[&s.name]).powi(2);count+=1;}}}let error=sum/count as f64;finite(error).then_some(error)}
fn v(n:&str)->Value{json!({"op":"var","name":n})}fn g(x:Value,k:&str)->Value{json!({"op":"get","value":x,"path":format!("/{k}")})}
fn rec(m:BTreeMap<String,Value>)->Value{json!({"op":"record","fields":m})}fn r(m:Vec<(&str,Value)>)->Value{rec(m.into_iter().map(|(k,x)|(k.into(),x)).collect())}
fn letv(name:&str,value:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":name,"value":value}],"body":body})}
fn call(name:&str,args:Vec<Value>)->Value{json!({"op":"call","name":name,"args":args})}fn cmp(op:&str,a:Value,b:Value)->Value{json!({"op":"compare","operator":op,"args":[a,b]})}
fn add(a:Value,b:Value)->Value{arithmetic("add",vec![a,b])}fn mul(a:Value,b:Value)->Value{arithmetic("mul",vec![a,b])}
fn sub(a:Value,b:Value)->Value{arithmetic("sub",vec![a,b])}
fn feature_scoped(f:&Feature,scope:&[Value])->Value{match f{
 Feature::Power(p)=>{let terms=p.iter().zip(scope).filter(|(e,_)|**e!=0).map(|(e,v)|if *e==2{v.clone()}else{arithmetic("pow",vec![v.clone(),c(json!(*e as f64/2.))])}).collect::<Vec<_>>();if terms.is_empty(){c(json!(1.))}else if terms.len()==1{terms[0].clone()}else{arithmetic("mul",terms)}},
 Feature::Transform{variable,op,scale,factor}=>arithmetic(op,vec![mul(c(json!(*factor)),arithmetic("div",vec![scope[*variable].clone(),c(json!(*scale))]))])
}}
fn simulator(model:&Model,features:&[Feature],states:&[Variable],controls:&[Variable],hmax:f64,max_interval:f64)->Value{
 let scope=states.iter().map(|v1|g(v("state"),&v1.name)).chain(controls.iter().map(|v1|g(v("controls"),&v1.name))).collect::<Vec<_>>();
 let raw_field=rec(states.iter().zip(&model.fits).map(|(state,f)|{let terms=f.terms.iter().zip(&f.coefficients).map(|(t,k)|mul(c(json!(*k)),feature_scoped(&features[*t],&scope))).collect::<Vec<_>>();(state.name.clone(),if terms.len()==1{terms[0].clone()}else{arithmetic("add",terms)})}).collect());
 let field=if let Some(matrix)=&model.projection{let projected=rec(states.iter().zip(matrix).map(|(s,row)|{let terms=states.iter().zip(row).filter(|(_,w)|**w!=0.).map(|(source,w)|mul(c(json!(*w)),g(v("raw_field"),&source.name))).collect::<Vec<_>>();(s.name.clone(),if terms.is_empty(){c(json!(0.))}else if terms.len()==1{terms[0].clone()}else{arithmetic("add",terms)})}).collect());letv("raw_field",raw_field,projected)}else{raw_field};
 let step=|rate:&str,factor:f64|rec(states.iter().map(|s|(s.name.clone(),add(g(v("state"),&s.name),mul(mul(v("h"),c(json!(factor))),g(v(rate),&s.name))))).collect());
 let next=rec(states.iter().map(|s|{let k1=g(v("k1"),&s.name);let k2=g(v("k2"),&s.name);let k3=g(v("k3"),&s.name);let k4=g(v("k4"),&s.name);
  let sum=arithmetic("add",vec![k1,mul(c(json!(2.)),k2),mul(c(json!(2.)),k3),k4]);(s.name.clone(),add(g(v("state"),&s.name),mul(v("h"),arithmetic("div",vec![sum,c(json!(6.))]))))}).collect());
 let controls_arg=v("controls");let rk=letv("k1",call("derivative",vec![v("state"),controls_arg.clone()]),letv("k2",call("derivative",vec![step("k1",0.5),controls_arg.clone()]),letv("k3",call("derivative",vec![step("k2",0.5),controls_arg.clone()]),letv("k4",call("derivative",vec![step("k3",1.),controls_arg]),next))));
 let functions=BTreeMap::from([("derivative",json!({"parameters":["state","controls"],"body":field})),("rk4",json!({"parameters":["state","controls","h"],"body":rk}))]);
 let remaining=g(v("substep"),"remaining");let h=arithmetic("min",vec![remaining.clone(),c(json!(hmax))]);
 let sub_body=letv("step_size",h,r(vec![("state",call("rk4",vec![g(v("substep"),"state"),v("controls"),v("step_size")])),("remaining",sub(remaining.clone(),v("step_size")))]));
 let iter=json!({"op":"iterate","stateName":"substep","indexName":"ordinal","initial":r(vec![("state",g(v("trace"),"state")),("remaining",v("dt"))]),"maximum":c(json!((max_interval/hmax).ceil()as u64+2)),"condition":cmp("gt",remaining,c(json!(0.))),"body":sub_body});
 let one=letv("integrated",iter,json!({"op":"assert","condition":g(v("integrated"),"complete"),"code":"E_SCIENCE_INTEGRATION_BOUND","value":letv("next",g(g(v("integrated"),"state"),"state"),r(vec![("state",v("next")),("values",json!({"op":"concat","args":[g(v("trace"),"values"),{"op":"array","items":[v("next")]}]}))]))}));
 let validated=json!({"op":"assert","condition":{"op":"and","items":[cmp("gt",v("dt"),c(json!(0.))),cmp("le",v("dt"),c(json!(max_interval*(1.+1e-10))))]},"code":"E_SCIENCE_TIME_INTERVAL_RANGE","value":one});
 let initial=json!({"op":"input","path":"/initial"});let body=letv("initial",initial,letv("controls",json!({"op":"input","path":"/controls"}),g(json!({"op":"fold","value":{"op":"input","path":"/deltas"},"initial":r(vec![("state",v("initial")),("values",json!({"op":"array","items":[v("initial")]}))]),"itemName":"dt","indexName":"sample_index","accumulatorName":"trace","body":validated}),"values")));
 json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,"body":body})
}
fn actual_trace(p:&Value,initial:&State,control:&State,deltas:&[f64],grant:&Value,cancel:&AtomicBool)->Result<Vec<State>,String>{let run=super::super::super::continuation::run(p,&json!({"initial":initial,"controls":control,"deltas":deltas}),grant,cancel)?;
 if run["state"]!="completed"{return Err(format!("E_EVIDENCE: native differential simulation incomplete: {}",run["state"]));}serde_json::from_value(run["result"].clone()).map_err(|e|e.to_string())}
fn compare_trace(a:&[State],b:&[State])->Option<f64>{if a.len()!=b.len(){return None;}let mut max=0.0f64;for(x,y)in a.iter().zip(b){if x.len()!=y.len(){return None;}for(k,v)in x{max=max.max((v-y.get(k)?).abs());}}Some(max)}
fn proposal(models:&[Model],features:&[Feature],states:&[Variable],controls:&[Variable],duration:f64,hmax:f64,max_interval:f64,memory:u64,work:u64)->Option<Value>{
 if models.len()<2{return None;}let count=(duration/max_interval).ceil().max(1.)as usize;if (count as u64).saturating_mul(8)>memory/8{return None;}let state_row=states.iter().map(|s|s.name.len()as u64+64).sum::<u64>().saturating_add(128);let trace_memory=(count as u64).saturating_add(1).saturating_mul(state_row).saturating_mul(2);if trace_memory>memory/2{return None;}let dt=duration/count as f64;let deltas=vec![dt;count];let mut best=None::<(f64,Value)>;
 let mut vars=states.to_vec();vars.extend_from_slice(controls);
 let per_condition=(count as u64).saturating_mul((max_interval/hmax).ceil()as u64).saturating_mul(states.len()as u64).saturating_mul(models.len()as u64).saturating_mul(128).max(1);
 let maximum=(memory/((vars.len()as u64+1).saturating_mul(256))).min(work/per_condition)as usize;if maximum==0{return None;}
 let dummy=Response{name:"trajectory".into(),measurement_standard_deviation:1.,dimensions:BTreeMap::new()};
 for experiment in experiments(&vars,&dummy,&[],maximum){
  let initial=states.iter().map(|v|(v.name.clone(),experiment.input[&v.name].as_f64().unwrap())).collect::<State>();let control=controls.iter().map(|v|(v.name.clone(),experiment.input[&v.name].as_f64().unwrap())).collect::<State>();
  // Compare each alternative against the same actual source-scale
  // reference, retaining only two trajectory images at once.
  let Some(reference)=simulate(&models[0],features,states,controls,&initial,&control,&deltas,hmax)else{continue;};
  if reference.iter().any(|s|state_values(s,states).is_none()){continue;}let mut disagreement=0.;let mut valid=true;
  for model in models.iter().skip(1){let Some(trace)=simulate(model,features,states,controls,&initial,&control,&deltas,hmax)else{valid=false;break;};
   if trace.iter().any(|s|state_values(s,states).is_none()){valid=false;break;}
   for(a,b)in reference.iter().zip(&trace){for state in states{let span=state.maximum-state.minimum;disagreement+=((a[&state.name]-b[&state.name])/span).powi(2);}}
  }if !valid{continue;}
  if finite(disagreement)&&best.as_ref().is_none_or(|(score,_)|disagreement>*score){best=Some((disagreement,json!({"initial":initial,"controls":control,"deltas":deltas,"duration":duration,"normalizedModelTrajectoryDisagreement":disagreement,"state":"proposal-only","executed":false,"actualExternalEffectsAuthorized":false})));}
 }best.map(|(_,v)|v)
}
pub(super) fn discover(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let objective=q["objective"].as_str().filter(|s|!s.trim().is_empty()).ok_or("E_TYPE: original dynamic scientific objective")?;let root=q["sourceRoot"].as_str().ok_or("E_EVIDENCE: original scientific objective root")?;
 let states:Vec<Variable>=serde_json::from_value(q["states"].clone()).map_err(|e|e.to_string())?;let controls:Vec<Variable>=serde_json::from_value(q.get("controls").cloned().unwrap_or(json!([]))).map_err(|e|e.to_string())?;
 let construction:Vec<Trajectory>=serde_json::from_value(q["constructionTrajectories"].clone()).map_err(|e|e.to_string())?;let assessment:Vec<Trajectory>=serde_json::from_value(q.get("assessmentTrajectories").cloned().unwrap_or(json!([]))).map_err(|e|e.to_string())?;
 let duration=q["experimentDuration"].as_f64().filter(|v|finite(*v)&&*v>0.).ok_or("E_TYPE: declared experiment duration")?;
 let(min_gap,max_interval)=validate_trajectories(&states,&controls,&construction,&assessment)?;let hmax=min_gap/2.;let mut vars=states.clone();vars.extend(controls.clone());
 let split=construction.len()-1;let fit_trajectories=&construction[..split];let selection=&construction[split..];
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);let original_resident=super::super::super::engineering::resident_bytes(q)?.saturating_mul(4);if original_resident>memory{return Err("E_RESOURCE: actual original coupled trajectory source extent".into());}
 let full_work=q["grant"]["primitiveWork"].as_u64().or_else(||q["grant"]["work"].as_u64()).unwrap_or(600_000_000);
 let derivative_positions=fit_trajectories.iter().map(|t|t.samples.len().saturating_sub(6)as u64).sum::<u64>();let derived_count=derivative_positions.saturating_mul(states.len()as u64);
 let derivative_memory=derived_count.saturating_mul((vars.len()as u64).saturating_mul(128).saturating_add(512));let derivative_work=derived_count.saturating_mul(1536u64.saturating_add((vars.len()as u64).saturating_mul(24)));
 if original_resident.saturating_add(derivative_memory)>memory/2||derivative_work>=full_work/2{return Err("E_RESOURCE: actual source-derived coupled state derivative acquisition extent".into());}
 let initial_work=full_work-derivative_work;let mut feature_work=initial_work/4;let mut derivative_data=vec![];for s in &states{let(rows,groups)=derivative_samples(fit_trajectories,&states,&controls,&s.name)?;let input=rows.iter().map(|r|x(r,&vars)).collect::<Result<Vec<_>,_>>()?;derivative_data.push((rows,groups,input));}
 let first_inputs=&derivative_data[0].2;let (mut features,_,feature_deferred)=features(&vars,first_inputs,memory/4,&mut feature_work,cancel)?;features.retain(|f|derivative_data.iter().all(|(_,_,inputs)|inputs.iter().all(|x|feature_value(f,x).is_some())));
 let mut ranked=vec![];let mut attempted=0;let mut derivative_counts=vec![];let mut search_deferred=false;let mut state_work=initial_work/2;for(rows,groups,inputs)in &derivative_data{let columns=features.iter().map(|f|inputs.iter().map(|x|feature_value(f,x).unwrap()).collect::<Vec<_>>()).collect::<Vec<_>>();let mut share=state_work/(states.len().saturating_sub(ranked.len()).max(1)as u64);let start=share;let(fits,count,deferred)=grouped_search(&features,&columns,rows,groups,memory/4,&mut share,cancel)?;state_work-=start-share;search_deferred|=deferred;attempted+=count;derivative_counts.push(rows.len());ranked.push(fits);}
 let selection_cost=integration_work(selection,hmax,states.len(),features.len()).ok_or("E_RESOURCE: original trajectory integration extent")?.max(1);
 let assessment_cost=integration_work(&assessment,hmax/2.,states.len(),features.len()).and_then(|v|v.checked_add(integration_work(selection,hmax/2.,states.len(),features.len())?)).ok_or("E_RESOURCE: original refined trajectory integration extent")?;
 let remaining_work=(initial_work/4).saturating_add(state_work).saturating_add(feature_work);
 let required_replay=assessment_cost.saturating_mul(3).saturating_add(selection_cost.saturating_mul(5));
 if required_replay>=remaining_work{return Err("E_RESOURCE: original coupled trajectory replay exceeds actual work grant".into());}
 let hypothesis_work=remaining_work-required_replay;
 // Admit actual largest retained per-state model coefficient vectors,
 // rather than treating every candidate as a constant-size placeholder.
 let joint_extent=ranked.iter().map(|fits|fits.iter().map(|f|128u64.saturating_add(f.terms.len()as u64*32)).max().unwrap_or(128)).fold(1024u64,u64::saturating_add);
 let combination_capacity=(memory/8/joint_extent.max(1)).min(hypothesis_work/(selection_cost.saturating_mul(5)))as usize;if combination_capacity==0{return Err("E_RESOURCE: actual coupled numerical model selection budget".into());}let mut combinations=vec![vec![]];let mut combination_deferred=false;
 for fits in ranked{let mut next=vec![];for prev in &combinations{for fit in &fits{let mut combination=prev.clone();combination.push(fit.clone());next.push(combination);
  if next.len()>combination_capacity.saturating_mul(2){next.sort_by(|a,b|a.iter().map(|r|r.criterion).sum::<f64>().total_cmp(&b.iter().map(|r|r.criterion).sum::<f64>()));next.truncate(combination_capacity);combination_deferred=true;}
 }}next.sort_by(|a,b|a.iter().map(|r|r.criterion).sum::<f64>().total_cmp(&b.iter().map(|r|r.criterion).sum::<f64>()));if next.len()>combination_capacity{next.truncate(combination_capacity);combination_deferred=true;}combinations=next;}
 let actual_model_selection_count=combinations.len();let mut models=vec![];for fits in combinations{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: dynamic model selection".into());}let mut model=Model{fits,selection_error:0.,projection:None};if let Some(error)=score(&model,&features,&states,&controls,selection,hmax){model.selection_error=error;models.push(model);}}
 models.sort_by(|a,b|a.selection_error.total_cmp(&b.selection_error));if models.is_empty(){return Err("E_EVIDENCE: no stable coupled dynamic model on whole held construction trajectory".into());}
 let mut distinct=vec![];let mut signatures=vec![];for model in models{let signature=model.fits.iter().map(|f|f.terms.clone()).collect::<Vec<_>>();if !signatures.contains(&signature){signatures.push(signature);distinct.push(model);if distinct.len()>=q["maximumHypotheses"].as_u64().unwrap_or(6).max(1)as usize{break;}}}
 let baseline=distinct[0].clone();let invariant=science_invariant_discovery::discover(&states,fit_trajectories,selection);
 let baseline_program=simulator(&baseline,&features,&states,&controls,hmax,max_interval);
 let mut chosen=baseline.clone();let mut projected=false;let mut invariant_optimization=Value::Null;
 if let Some(inv)=&invariant{
  let drift_of=|m:&Model|->Option<f64>{let mut drift=0.0f64;for t in selection{let trace=simulate(m,&features,&states,&controls,&t.samples[0].state,&t.controls,&deltas(t),hmax)?;drift=drift.max(science_invariant_discovery::drift(&states,&inv.basis,&trace));}Some(drift)};
  let before=drift_of(&baseline).ok_or("E_EVIDENCE: unconstrained invariant drift")?;let mut alternatives=vec![];
  for current in &distinct{let mut candidate=current.clone();candidate.projection=Some(inv.projection.clone());if let Some(error)=score(&candidate,&features,&states,&controls,selection,hmax){candidate.selection_error=error;if let Some(after)=drift_of(&candidate){alternatives.push((candidate,after));}}}
  alternatives.sort_by(|a,b|a.0.selection_error.total_cmp(&b.0.selection_error));
  if let Some((candidate,after))=alternatives.into_iter().next(){if before>1e-10&&after<=before*0.1&&candidate.selection_error<=baseline.selection_error*1.05+0.001{chosen=candidate.clone();projected=true;}
   invariant_optimization=json!({"baselineHeldTrajectoryError":baseline.selection_error,"constrainedHeldTrajectoryError":candidate.selection_error,"baselineNormalizedInvariantDrift":before,"constrainedNormalizedInvariantDrift":after,"selected":projected,"selectionRequiresNoMeaningfulHeldPredictionRegressionAndActualDriftReduction":true});}
 }
 if projected{distinct.insert(0,chosen.clone());}
 let selected=&chosen;let p=simulator(selected,&features,&states,&controls,hmax,max_interval);let fine=simulator(selected,&features,&states,&controls,hmax/2.,max_interval);
 let mut grant=q.get("grant").cloned().unwrap_or(json!({}));if !grant.is_object(){return Err("E_TYPE: dynamics grant".into());}if grant["steps"].is_null(){grant["steps"]=json!(3000000);}if grant["memoryBytes"].is_null(){grant["memoryBytes"]=json!(128<<20);}
 let mut evidences=vec![];let mut numerical_error=0.0f64;for t in selection.iter().chain(&assessment){let ds=deltas(t);let initial=&t.samples[0].state;
  let predicted=actual_trace(&p,initial,&t.controls,&ds,&grant,cancel)?;let finer=actual_trace(&fine,initial,&t.controls,&ds,&grant,cancel)?;
  let rust=simulate(selected,&features,&states,&controls,initial,&t.controls,&ds,hmax).ok_or("E_EVIDENCE: native model reproduction")?;
  let difference=compare_trace(&predicted,&rust).ok_or("E_EVIDENCE: native dynamic trace shape")?;if difference>1e-8{return Err(format!("E_EVIDENCE: native dynamic simulation differs from independent Rust numerical prediction {difference}"));}
  numerical_error=numerical_error.max(compare_trace(&predicted,&finer).ok_or("E_EVIDENCE: step refinement trace")?);
  let mut sums=BTreeMap::<String,f64>::new();for(row,prediction)in t.samples.iter().zip(&predicted){for state in &states{*sums.entry(state.name.clone()).or_default()+=(row.state[&state.name]-prediction[&state.name]).powi(2);}}
  let rmse=sums.into_iter().map(|(k,v)|(k,(v/t.samples.len()as f64).sqrt())).collect::<BTreeMap<_,_>>();
  evidences.push(json!({"sourceRoot":t.source_root,"role":if selection.iter().any(|s|s.source_root==t.source_root){"construction-selection-trajectory"}else{"independent-assessment-trajectory"},"sensorObservationCount":t.samples.len(),"actualNativePredictedStates":predicted,"actualOriginalObservedStates":t.samples.iter().map(|s|&s.state).collect::<Vec<_>>(),"predictionRmse":rmse,"maximumNativeVsSeparateRustPredictionDifference":difference}));
 }
 let time_dimension=q.get("timeDimension").and_then(Value::as_str).unwrap_or("time");if !identifier(time_dimension){return Err("E_TYPE: time dimension label".into());}
 let fields=states.iter().zip(&selected.fits).map(|(s,f)|{let mut dims=s.dimensions.clone();*dims.entry(time_dimension.into()).or_default()-=1;let response=Response{name:s.name.clone(),measurement_standard_deviation:1.,dimensions:dims};json!({"state":s.name,"derivativeDimensions":response.dimensions,"constructionTrajectoryFoldPredictiveStandardizedMse":f.cv,"terms":f.terms.iter().enumerate().map(|(i,t)|json!({"feature":feature_name(&features[*t],&vars),"coefficient":f.coefficients[i],"coefficientStandardError":f.standard_errors[i],"coefficientDimensions":coefficient_dimension(&features[*t],&vars,&response)})).collect::<Vec<_>>()})}).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.native-differential-model-discovery/1","state":"native-differential-model-and-experiment-proposed","originalObjective":objective,"sourceRoot":root,"originalDifferentialEquationsProvided":false,"originalDerivativeObservationsProvided":false,"originalExperimentCandidatesProvided":false,"declaredStates":states,"declaredControls":controls,"fitTrajectorySourceRoots":fit_trajectories.iter().map(|t|&t.source_root).collect::<Vec<_>>(),"constructionSelectionTrajectorySourceRoots":selection.iter().map(|t|&t.source_root).collect::<Vec<_>>(),"independentAssessmentTrajectorySourceRoots":assessment.iter().map(|t|&t.source_root).collect::<Vec<_>>(),"derivedDerivativeSampleCounts":derivative_counts,"actualOriginalDerivedDerivativeAcquisitionWork":derivative_work,"actualCoupledModelSelectionCount":actual_model_selection_count,"derivativeEvidence":"local weighted cubic derivative estimate; uncertainty includes conditional fit error and cubic/quadratic discrepancy; samples correlated within a trajectory; trajectory-disjoint folds, not independent sensor derivatives","derivedModelStructuresEvaluated":attempted,"actualSourceFeatureFrontierResourceDeferred":feature_deferred,"actualTrajectoryModelSearchResourceDeferred":search_deferred,"actualCoupledModelCombinationResourceDeferred":combination_deferred,"derivedVectorFields":fields,"constructionSelectionNormalizedTrajectoryError":selected.selection_error,"selectedNativeSimulationProgram":p,"unconstrainedBaselineSimulationProgram":baseline_program,"refinedStepNativeSimulationProgram":fine,"sourceInvariantDiscovery":invariant.as_ref().map(|v|v.evidence.clone()),"invariantOptimization":invariant_optimization,"invariantProjectionSelected":projected,"sourceInvariantProjectionMatrix":selected.projection,"actualTrajectoryEvidence":evidences,"maximumActualStepHalvingDifference":numerical_error,"numericalMethod":"native generated fourth-order Runge-Kutta with bounded source-scale substeps and independent numerical step-halving sensitivity","nextExperiment":proposal(&distinct,&features,&states,&controls,duration,hmax,max_interval,memory/4,hypothesis_work.saturating_sub((actual_model_selection_count as u64).saturating_mul(selection_cost.saturating_mul(5)))),"physicalExperimentExecuted":false,"causalClaim":false,"generalScientificCompetenceQualified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
