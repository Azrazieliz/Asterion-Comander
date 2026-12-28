//! Independently invent executable scientific hypotheses and discriminating
//! experiments from original numerical observations and declared physical
//! variable domains. No candidate law or experiment list is supplied.
//! Predictive model discovery is not causal proof or physical qualification.
use super::{Experiment,Hypothesis,Measurement};
use serde::{Deserialize,Serialize};use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Variable{name:String,minimum:f64,maximum:f64,#[serde(default)]dimensions:BTreeMap<String,i32>}
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Response{name:String,measurement_standard_deviation:f64,#[serde(default)]dimensions:BTreeMap<String,i32>}
#[derive(Clone,Debug)]enum Feature{Power(Vec<i8>),Transform{variable:usize,op:&'static str,scale:f64,factor:f64}}
#[derive(Clone)]struct Fit{terms:Vec<usize>,coefficients:Vec<f64>,standard_errors:Vec<f64>,chi2:f64,cv:f64,criterion:f64,complexity:usize}
fn identifier(s:&str)->bool{!s.is_empty()&&s.len()<=40&&s.bytes().next().is_some_and(|c|c.is_ascii_alphabetic())&&s.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_')}
fn finite(x:f64)->bool{x.is_finite()&&x.abs()<1e100}
fn feature_value(f:&Feature,x:&[f64])->Option<f64>{let out=match f{
 Feature::Power(p)=>p.iter().zip(x).try_fold(1.0,|acc,(exp,v)|{let y=if *exp==0{1.0}else{v.powf(*exp as f64/2.0)};if finite(y)&&finite(acc*y){Some(acc*y)}else{None}})?,
 Feature::Transform{variable,op,scale,factor}=>{let z=x[*variable]/scale*factor;match *op{"exp"=>z.exp(),"log"=>z.ln(),"sin"=>z.sin(),"cos"=>z.cos(),_=>return None}}
 };finite(out).then_some(out)}
fn feature_cost(f:&Feature)->usize{match f{Feature::Power(p)=>1+p.iter().map(|x|x.unsigned_abs()as usize).sum::<usize>()+p.iter().filter(|x|**x!=0).count(),Feature::Transform{..}=>6}}
fn feature_name(f:&Feature,vars:&[Variable])->String{match f{
 Feature::Power(p)=>{let terms=p.iter().zip(vars).filter(|(e,_)|**e!=0).map(|(e,v)|if *e==2{v.name.clone()}else{format!("{}^{}",v.name,*e as f64/2.)}).collect::<Vec<_>>();if terms.is_empty(){"1".into()}else{terms.join(" * ")}},
 Feature::Transform{variable,op,scale,factor}=>format!("{op}({factor} * {}/{scale})",vars[*variable].name)
}}
fn c(v:Value)->Value{json!({"op":"const","value":v})}fn arithmetic(op:&str,args:Vec<Value>)->Value{json!({"op":"arithmetic","operator":op,"args":args})}
fn feature_source(f:&Feature,vars:&[Variable])->Value{match f{
 Feature::Power(p)=>{let terms=p.iter().zip(vars).filter(|(n,_)|**n!=0).map(|(n,var)|{let input=json!({"op":"input","path":format!("/{}",var.name)});if *n==2{input}else{arithmetic("pow",vec![input,c(json!(*n as f64/2.0))])}}).collect::<Vec<_>>();if terms.is_empty(){c(json!(1.0))}else if terms.len()==1{terms[0].clone()}else{arithmetic("mul",terms)}},
 Feature::Transform{variable,op,scale,factor}=>arithmetic(op,vec![arithmetic("mul",vec![c(json!(*factor)),arithmetic("div",vec![json!({"op":"input","path":format!("/{}",vars[*variable].name)}),c(json!(*scale))])])])
}}
fn coefficient_dimension(f:&Feature,vars:&[Variable],response:&Response)->BTreeMap<String,f64>{
 let mut d=response.dimensions.iter().map(|(k,v)|(k.clone(),*v as f64)).collect::<BTreeMap<_,_>>();
 if let Feature::Power(p)=f{for(exp,var)in p.iter().zip(vars){for(k,v)in &var.dimensions{*d.entry(k.clone()).or_default()-=*v as f64*(*exp as f64/2.0);}}}
 d.retain(|_,v|*v!=0.0);d
}
// Enumerate source-derived primitive features and higher-order sparse
// interactions under actual work and resident column/frontier storage.
// Admit every original variable's linear role first; never silently drop
// an unfamiliar variable because it occurred after the first three.
fn features(vars:&[Variable],inputs:&[Vec<f64>],memory:u64,work:&mut u64,c:&AtomicBool)->Result<(Vec<Feature>,Vec<Vec<f64>>,bool),String>{
 let column_extent=(inputs.len()as u64).saturating_mul(8).saturating_add(vars.len()as u64*2).saturating_add(256);
 let feature_capacity=usize::try_from(memory/column_extent.max(1)).unwrap_or(usize::MAX);
 if feature_capacity<vars.len()+1{return Err("E_RESOURCE: native original scientific variable baseline cannot fit the actual feature allocation".into());}
 let mut out=Vec::new();let mut columns=Vec::new();let mut seen=BTreeSet::<Vec<i8>>::new();let mut frontier=BTreeSet::<(usize,Vec<i8>)>::new();let mut deferred=false;
 let mut seeds=vec![vec![0i8;vars.len()]];for i in 0..vars.len(){let mut base=vec![0;vars.len()];base[i]=2;seeds.push(base);}
 let evaluate=|feature:Feature,out:&mut Vec<Feature>,columns:&mut Vec<Vec<f64>>,work:&mut u64|->bool{
  let cost=(inputs.len()as u64).saturating_mul(vars.len().max(1)as u64).saturating_mul(2);
  if *work<cost||out.len()>=feature_capacity{return false;}*work-=cost;
  if let Some(values)=inputs.iter().map(|x|feature_value(&feature,x)).collect::<Option<Vec<_>>>(){out.push(feature);columns.push(values);}
  true
 };
 for powers in seeds{if !evaluate(Feature::Power(powers.clone()),&mut out,&mut columns,work){return Err("E_RESOURCE: complete original scientific variable baseline work".into());}seen.insert(powers);}
 let mut push=|powers:Vec<i8>,frontier:&mut BTreeSet<(usize,Vec<i8>)>,seen:&mut BTreeSet<Vec<i8>>,work:&mut u64,deferred:&mut bool|{
  if *work==0||frontier.len().saturating_add(seen.len())as u64*(vars.len()as u64+128)>memory/3{*deferred=true;return;}*work-=1;
  if seen.insert(powers.clone()){let cost=feature_cost(&Feature::Power(powers.clone()));frontier.insert((cost,powers));}
 };
 // Lowest-complexity marginal powers for all original variables, followed
 // by arbitrary interaction terms from the same combinational grammar.
 for(i,var)in vars.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native scientific feature invention".into());}
  let exps:&[i8]=if var.minimum>0.0{&[-8,-6,-4,-2,-1,1,4,6,8]}else{&[4,6,8]};
  for &exponent in exps{let mut p=vec![0;vars.len()];p[i]=exponent;push(p,&mut frontier,&mut seen,work,&mut deferred);}
  let scale=var.minimum.abs().max(var.maximum.abs());if scale<=0.0{continue;}
  for (op,factors) in [("exp",&[-2.,-1.,1.,2.][..]),("log",&[1.][..]),("sin",&[1.,2.][..]),("cos",&[1.,2.][..])]{if op=="log"&&var.minimum<=0.0{continue;}for &factor in factors{if !evaluate(Feature::Transform{variable:i,op,scale,factor},&mut out,&mut columns,work){deferred=true;break;}}}
 }
 for i in 0..vars.len(){for j in i+1..vars.len(){if *work==0{deferred=true;break;}let mut p=vec![0;vars.len()];p[i]=2;p[j]=2;push(p,&mut frontier,&mut seen,work,&mut deferred);}}
 while let Some((_,powers))=frontier.pop_first(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native scientific feature invention".into());}
  if !evaluate(Feature::Power(powers.clone()),&mut out,&mut columns,work){deferred=true;break;}
  for(i,var)in vars.iter().enumerate(){if *work==0{deferred=true;break;}let mut next=powers.clone();
   // General composition, including higher-order interactions and powers;
   // physically invalid fractional powers of nonpositive variables are
   // never proposed by the grammar.
   if next[i]==0{next[i]=2;push(next,&mut frontier,&mut seen,work,&mut deferred);}
   else{let direction=if next[i]<0{-2}else{2};if let Some(value)=next[i].checked_add(direction).filter(|v|var.minimum>0.0||*v>=0){next[i]=value;push(next,&mut frontier,&mut seen,work,&mut deferred);}}
  }
 }
 Ok((out,columns,deferred))
}
fn x(row:&Measurement,vars:&[Variable])->Result<Vec<f64>,String>{let m=row.input.as_object().ok_or("E_TYPE: scientific observation input record")?;if m.len()!=vars.len(){return Err("E_TYPE: exact declared scientific input fields required".into());}vars.iter().map(|v|row.input[&v.name].as_f64().filter(|x|finite(*x)&&*x>=v.minimum&&*x<=v.maximum).ok_or("E_RANGE: original scientific observation outside declared variable domain".into())).collect()}
fn validate(vars:&[Variable],response:&Response,construction:&[Measurement],assessment:&[Measurement])->Result<(),String>{
 if vars.is_empty()||construction.len()<12{return Err("E_EVIDENCE: sufficient independent original constructions and declared variable domain required".into());}
 let mut names=BTreeSet::new();for v in vars{if !identifier(&v.name)||!names.insert(&v.name)||!finite(v.minimum)||!finite(v.maximum)||v.minimum>=v.maximum||v.dimensions.iter().any(|(k,n)|!identifier(k)||n.unsigned_abs()>16){return Err("E_TYPE: declared variable name, range or dimensions".into());}}
 if !identifier(&response.name)||!finite(response.measurement_standard_deviation)||response.measurement_standard_deviation<=0.0||response.dimensions.iter().any(|(k,n)|!identifier(k)||n.unsigned_abs()>16){return Err("E_TYPE: declared response units or measurement uncertainty".into());}
 let mut ids=BTreeSet::new();let mut roots=BTreeSet::new();for row in construction.iter().chain(assessment){if row.id.is_empty()||row.source_root.is_empty()||!ids.insert(&row.id)||!roots.insert(&row.source_root)||!finite(row.value)||!finite(row.standard_deviation)||row.standard_deviation<=0.0||!matches!(row.kind.as_str(),"observation"|"intervention")||(row.kind=="intervention"&&row.intervention.is_none()){return Err("E_EVIDENCE: distinct independently sourced measurement and uncertainty required".into());}x(row,vars)?;}
 Ok(())
}
fn dot(a:&[f64],b:&[f64])->f64{a.iter().zip(b).map(|(x,y)|x*y).sum()}
/// Reorthogonalized modified Gram-Schmidt. Scaling columns avoids normal
/// equations (which square the condition number) and rank-deficient feature
/// aliases are rejected instead of silently assigning arbitrary coefficients.
fn fit(terms:&[usize],columns:&[Vec<f64>],rows:&[Measurement],selected:&[usize])->Option<(Vec<f64>,Vec<f64>,f64)>{
 let k=terms.len();let n=selected.len();if n<=k+1{return None;}let y=selected.iter().map(|i|rows[*i].value/rows[*i].standard_deviation).collect::<Vec<_>>();
 let mut q=Vec::<Vec<f64>>::new();let mut r=vec![vec![0.0;k];k];let mut scale=vec![0.0;k];
 for(j,term)in terms.iter().enumerate(){let mut col=selected.iter().map(|i|columns[*term][*i]/rows[*i].standard_deviation).collect::<Vec<_>>();
  let norm=dot(&col,&col).sqrt();if !finite(norm)||norm<=1e-100{return None;}scale[j]=norm;for v in &mut col{*v/=norm;}
  for _ in 0..2{for(i,base)in q.iter().enumerate(){let coeff=dot(base,&col);r[i][j]+=coeff;for(v,b)in col.iter_mut().zip(base){*v-=coeff*b;}}}
  let norm=dot(&col,&col).sqrt();if !finite(norm)||norm<1e-9{return None;}r[j][j]=norm;for v in &mut col{*v/=norm;}q.push(col);
 }
 let mut z=vec![0.;k];for j in (0..k).rev(){z[j]=(dot(&q[j],&y)-(j+1..k).map(|l|r[j][l]*z[l]).sum::<f64>())/r[j][j];}
 let coefficients=z.iter().zip(&scale).map(|(v,s)|v/s).collect::<Vec<_>>();if coefficients.iter().any(|v|!finite(*v)){return None;}
 let chi2=selected.iter().map(|i|{let prediction=terms.iter().zip(&coefficients).map(|(t,c)|columns[*t][*i]*c).sum::<f64>();((rows[*i].value-prediction)/rows[*i].standard_deviation).powi(2)}).sum::<f64>();if !finite(chi2){return None;}
 let mut inverse=vec![vec![0.;k];k];for col in 0..k{for i in(0..k).rev(){inverse[i][col]=((if i==col{1.}else{0.})-(i+1..k).map(|j|r[i][j]*inverse[j][col]).sum::<f64>())/r[i][i];}}
 let inflation=(chi2/(n-k)as f64).max(1.);let errors=(0..k).map(|i|(dot(&inverse[i],&inverse[i])*inflation).sqrt()/scale[i]).collect::<Vec<_>>();
 if errors.iter().any(|v|!finite(*v)){return None;}Some((coefficients,errors,chi2))
}
fn assess(terms:Vec<usize>,features:&[Feature],columns:&[Vec<f64>],rows:&[Measurement])->Option<Fit>{
 let all=(0..rows.len()).collect::<Vec<_>>();let (coefficients,standard_errors,chi2)=fit(&terms,columns,rows,&all)?;
 let mut sum=0.0;for fold in 0..4{let train=all.iter().copied().filter(|i|i%4!=fold).collect::<Vec<_>>();let (coef,_,_)=fit(&terms,columns,rows,&train)?;for i in all.iter().copied().filter(|i|i%4==fold){let predicted=terms.iter().zip(&coef).map(|(t,c)|columns[*t][i]*c).sum::<f64>();sum+=((rows[i].value-predicted)/rows[i].standard_deviation).powi(2);}}
 let cv=sum/rows.len()as f64;if !finite(cv){return None;}let complexity=terms.iter().map(|t|feature_cost(&features[*t])).sum::<usize>();
 // Out-of-fold predictive error plus an explicit description/parameter
 // complexity penalty. Independent assessment samples never enter this fit.
 let criterion=cv+(terms.len()as f64*(rows.len()as f64).ln()+0.35*complexity as f64)/rows.len()as f64;
 Some(Fit{terms,coefficients,standard_errors,chi2,cv,criterion,complexity})
}
fn search(features:&[Feature],columns:&[Vec<f64>],rows:&[Measurement],memory:u64,work:&mut u64,cancel:&AtomicBool)->Result<(Vec<Fit>,usize,bool),String>{
 let mut seen=BTreeSet::new();let mut all=vec![];let mut previous=Vec::<Fit>::new();let mut attempted=0;let mut deferred=false;
 let rank_limit=rows.len().saturating_mul(3)/4;
 let capacity=usize::try_from(memory/(512u64.saturating_add(rank_limit as u64*64))).unwrap_or(usize::MAX).max(1);
 let mut pair_work=*work/4;let initial_pair=pair_work;let screened=science_feature_pair_screen::screen_budgeted(features,columns,rows,capacity,&mut pair_work,cancel)?;*work=work.saturating_sub(initial_pair-pair_work);let mut seen_bytes=0u64;
 'levels:for level in 1..rank_limit.saturating_sub(1){let mut current=vec![];'generation:for i in 0..features.len(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: scientific model invention".into());}
  let mut candidates=if level==1{vec![vec![i]]}else{previous.iter().filter(|m|!m.terms.contains(&i)).map(|m|{let mut t=m.terms.clone();t.push(i);t.sort_unstable();t}).collect()};if level==2&&i==0{candidates.extend(screened.iter().cloned());}
  for terms in candidates{if seen.contains(&terms){continue;}let entry_extent=128u64.saturating_add(terms.len()as u64*8);if entry_extent>memory/4-seen_bytes.min(memory/4){deferred=true;break 'generation;}seen_bytes+=entry_extent;seen.insert(terms.clone());let k=terms.len()as u64;let cost=(rows.len()as u64).saturating_mul(k.saturating_mul(k).saturating_add(k)).saturating_mul(12);
   if *work<cost{deferred=true;break 'generation;}*work-=cost;attempted+=1;if let Some(f)=assess(terms,features,columns,rows){current.push(f);}
   if current.len()>capacity.saturating_mul(2){current.sort_by(|a,b|a.criterion.total_cmp(&b.criterion).then(a.complexity.cmp(&b.complexity)));current.truncate(capacity);deferred=true;}
  }if deferred&&*work<(rows.len()as u64).saturating_mul(24){break;}
 }current.sort_by(|a,b|a.criterion.total_cmp(&b.criterion).then(a.complexity.cmp(&b.complexity)));if current.len()>capacity{current.truncate(capacity);deferred=true;}
 if current.is_empty(){break;}let improvement=previous.first().map_or(true,|old|current[0].criterion<old.criterion);
 all.extend(current.iter().cloned());all.sort_by(|a,b|a.criterion.total_cmp(&b.criterion).then(a.complexity.cmp(&b.complexity)));if all.len()>capacity{all.truncate(capacity);deferred=true;}
 previous=current;if !improvement||*work<(rows.len()as u64).saturating_mul(24){break 'levels;}
 }
 if all.is_empty(){return Err("E_EVIDENCE: no rank-valid scientific hypothesis derived within actual grant".into());}Ok((all,attempted,deferred))
}
fn program(fit:&Fit,features:&[Feature],vars:&[Variable])->Value{
 let terms=fit.terms.iter().zip(&fit.coefficients).map(|(i,k)|arithmetic("mul",vec![c(json!(*k)),feature_source(&features[*i],vars)])).collect::<Vec<_>>();
 json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":{},"body":if terms.len()==1{terms[0].clone()}else{arithmetic("add",terms)}})
}
fn predict(fit:&Fit,features:&[Feature],inputs:&[f64])->Option<f64>{let result=fit.terms.iter().zip(&fit.coefficients).try_fold(0.0,|sum,(i,k)|Some(sum+feature_value(&features[*i],inputs)?*k))?;finite(result).then_some(result)}
fn experiments(vars:&[Variable],response:&Response,construction:&[Measurement],maximum:usize)->Vec<Experiment>{
 let mut seen=construction.iter().map(|r|r.input.to_string()).collect::<BTreeSet<_>>();let mut out=Vec::new();
 let mut add_point=|fractions:&[f64]|{if out.len()>=maximum{return;}let input=vars.iter().zip(fractions).map(|(v,f)|(v.name.clone(),json!(v.minimum+(v.maximum-v.minimum)*f))).collect::<BTreeMap<_,_>>();let value=json!(input);if seen.insert(value.to_string()){out.push(Experiment{id:format!("source-derived-experiment-{}",out.len()),input:value,standard_deviation:response.measurement_standard_deviation,intervention:None,authorized_capability:None});}};
 let mut fractions=vec![0.5;vars.len()];add_point(&fractions);
 for i in 0..vars.len(){for f in [0.,0.25,0.75,1.]{fractions[i]=f;add_point(&fractions);}fractions[i]=0.5;}
 // Deterministic joint space-filling exploration rather than 5^N
 // Cartesian explosion. Actual model disagreement ranks these proposals.
 for sample in 0..maximum{for (i,f)in fractions.iter_mut().enumerate(){let mut z=(sample as u64+1).wrapping_mul(0x9e3779b97f4a7c15)^(i as u64+1).wrapping_mul(0xbf58476d1ce4e5b9);z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);*f=(z>>11)as f64/(1u64<<53)as f64;}add_point(&fractions);}
 out
}
pub(super) fn discover(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let objective=q["objective"].as_str().filter(|s|!s.trim().is_empty()).ok_or("E_TYPE: original scientific objective")?;let root=q["sourceRoot"].as_str().filter(|s|!s.is_empty()).ok_or("E_EVIDENCE: original scientific objective source")?;
 let vars:Vec<Variable>=serde_json::from_value(q["variables"].clone()).map_err(|e|format!("E_TYPE: original variable domains {e}"))?;let response:Response=serde_json::from_value(q["response"].clone()).map_err(|e|format!("E_TYPE: original response {e}"))?;
 let construction:Vec<Measurement>=serde_json::from_value(q["constructionMeasurements"].clone()).map_err(|e|format!("E_TYPE: original construction measurements {e}"))?;let assessment:Vec<Measurement>=serde_json::from_value(q.get("assessmentMeasurements").cloned().unwrap_or(json!([]))).map_err(|e|e.to_string())?;
 validate(&vars,&response,&construction,&assessment)?;
 let inputs=construction.iter().map(|r|x(r,&vars)).collect::<Result<Vec<_>,_>>()?;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);let initial_work=q["grant"]["primitiveWork"].as_u64().or_else(||q["grant"]["work"].as_u64()).unwrap_or(600_000_000);let mut feature_work=initial_work/4;let mut search_work=initial_work/2;
 let (available,columns,feature_deferred)=features(&vars,&inputs,memory/3,&mut feature_work,cancel)?;
 let (ranked,attempted,search_deferred)=search(&available,&columns,&construction,memory/3,&mut search_work,cancel)?;
 let limit=q.get("maximumHypotheses").and_then(Value::as_u64).unwrap_or(6).max(1).min(memory/(4096+vars.len()as u64*256)).min(ranked.len()as u64)as usize;if limit==0{return Err("E_RESOURCE: native scientific hypothesis retention extent".into());}
 // Do not inflate model uncertainty with nearly identical combinations of
 // tiny fitted coefficients. Retain the best from each prediction-distinct
 // class across the authorized variable domain, not only observed rows.
 let experiment_work=initial_work.saturating_sub(initial_work/4-feature_work).saturating_sub(initial_work/2-search_work);let experiment_extent=(vars.len()as u64).saturating_mul(512).saturating_add(4096);let experiment_limit=(memory/8/experiment_extent).min(experiment_work/((vars.len()as u64+1).saturating_mul(limit.max(1)as u64).saturating_mul(128))).max(1)as usize;
 let design_points=experiments(&vars,&response,&[],experiment_limit).into_iter().map(|e|vars.iter().map(|v|e.input[&v.name].as_f64().unwrap()).collect::<Vec<_>>()).collect::<Vec<_>>();
 let mut distinct:Vec<(Fit,Vec<f64>)>=vec![];for model in ranked{
  let Some(predictions)=design_points.iter().map(|input|predict(&model,&available,input)).collect::<Option<Vec<_>>>()else{continue;};
  if distinct.iter().any(|(_,prior)|predictions.iter().zip(prior).all(|(a,b)|(a-b).abs()<=0.2*response.measurement_standard_deviation)){continue;}
  distinct.push((model,predictions));if distinct.len()==limit{break;}
 }
 let ranked=distinct.into_iter().map(|(model,_)|model).collect::<Vec<_>>();if ranked.is_empty(){return Err("E_EVIDENCE: no finite model over declared experiment domain".into());}
 let roots=construction.iter().map(|m|m.source_root.clone()).collect::<Vec<_>>();let mut hypotheses=vec![];let mut evidence=vec![];let mut grant=q.get("grant").cloned().unwrap_or(json!({}));if !grant.is_object(){return Err("E_TYPE: scientific discovery grant object".into());}if grant["steps"].is_null(){grant["steps"]=json!(3000000);}if grant["memoryBytes"].is_null(){grant["memoryBytes"]=json!(128<<20);}
 let best=ranked[0].criterion;for(i,fit)in ranked.iter().enumerate(){let id=format!("discovered-model-{i}");let p=program(fit,&available,&vars);
  // Cross-check actual native model implementation against independent
  // numerical fit predictions at source-observed boundaries. No new
  // observation is created by executing a prediction.
  let mut checked=vec![];for row in [&construction[0],&construction[construction.len()/2],construction.last().unwrap()]{let prediction=predict(fit,&available,&x(row,&vars)?).ok_or("E_NUMERIC: fitted model prediction")?;let run=super::super::continuation::run(&p,&row.input,&grant,cancel)?;
   if run["state"]!="completed"||run["result"].as_f64().is_none_or(|v|(v-prediction).abs()>1e-9*(1.+prediction.abs())){return Err("E_EVIDENCE: actual native model source differs from numerical hypothesis".into());}checked.push(json!({"sourceRoot":row.source_root,"nativePrediction":run["result"],"numericalPrediction":prediction,"observation":row.value}));}
  let prior=(-0.5*(fit.criterion-best).min(60.0)).exp();hypotheses.push(Hypothesis{id:id.clone(),program:p.clone(),source_roots:roots.clone(),prior});
  let terms=fit.terms.iter().enumerate().map(|(j,t)|json!({"feature":feature_name(&available[*t],&vars),"expression":feature_source(&available[*t],&vars),"coefficient":fit.coefficients[j],"coefficientStandardError":fit.standard_errors[j],"coefficientDimensions":coefficient_dimension(&available[*t],&vars,&response)})).collect::<Vec<_>>();
  evidence.push(json!({"id":id,"program":p,"terms":terms,"constructionChiSquared":fit.chi2,"constructionFoldPredictiveStandardizedMse":fit.cv,"complexityAdjustedCriterion":fit.criterion,"structuralComplexity":fit.complexity,"priorWeight":prior,"nativeSourcePredictionsMatched":checked}));
 }
 let mut alternatives=experiments(&vars,&response,&construction,experiment_limit);
 // Pre-rank candidate measurement conditions by weighted between-model
 // disagreement on the declared variable domain; retain diverse strongest
 // alternatives for the independent native investigation entropy criterion.
 let priors=hypotheses.iter().map(|m|m.prior).collect::<Vec<_>>();let total=priors.iter().sum::<f64>();
 let mut scored=vec![];for experiment in alternatives.drain(..){let inputs=vars.iter().map(|v|experiment.input[&v.name].as_f64().unwrap()).collect::<Vec<_>>();let predictions=ranked.iter().map(|f|predict(f,&available,&inputs)).collect::<Option<Vec<_>>>();if let Some(p)=predictions{let mean=p.iter().zip(&priors).map(|(p,w)|p*w/total).sum::<f64>();let variance=p.iter().zip(&priors).map(|(p,w)|w*(p-mean).powi(2)/total).sum::<f64>();let score=variance/(response.measurement_standard_deviation.powi(2));if finite(score){scored.push((score,experiment));}}}
 scored.sort_by(|a,b|b.0.total_cmp(&a.0));scored.truncate(experiment_limit.min((memory/16/experiment_extent).max(1)as usize));let alternatives=scored.iter().map(|(_,e)|e.clone()).collect::<Vec<_>>();
 let start=super::start(&json!({"hypotheses":hypotheses,"measurements":assessment,"experiments":alternatives}))?;
 grant["modelTurns"]=json!(1024);let mut investigation=start;for _ in 0..32{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: scientific experiment qualification".into());}investigation=super::resume(&json!({"checkpoint":investigation["checkpoint"],"grant":grant}),cancel)?;if investigation["computationComplete"]==true||investigation["state"]=="blocked"{break;}if investigation["blocker"]["kind"]=="memory"{break;}}
 Ok(json!({"schema":"asterion.control.native-scientific-discovery/1","state":if investigation["computationComplete"]==true{"native-scientific-hypotheses-and-experiment-proposed"}else{"native-scientific-discovery-investigation-pending"},"originalObjective":objective,"sourceRoot":root,"constructionSourceRoots":roots,"declaredVariables":vars,"declaredResponse":response,"originalHypothesesProvided":false,"originalExperimentCandidatesProvided":false,"derivedFeatureCount":available.len(),"modelStructuresEvaluated":attempted,"actualSourceFeatureFrontierResourceDeferred":feature_deferred,"actualSourceModelSearchResourceDeferred":search_deferred,"actualJointExperimentDomainPoints":design_points.len(),"derivedHypotheses":evidence,"independentInvestigation":investigation,"experimentDomainBasis":"declared variable ranges only; unmeasured conditions are proposals","fitMethod":"all-pair joint predictor screening, weighted reorthogonalized QR, construction-only four-fold prediction, explicit complexity ranking and prediction-distinct hypothesis classes","coefficientUncertainty":"approximate conditional WLS standard errors, not causal uncertainty nor a calibrated global confidence claim","generalScientificCompetenceQualified":false,"physicalExperimentExecuted":false,"causalClaim":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"predictionsAreObservations":false}))
}

#[path="science_dynamics_discovery.rs"] mod science_dynamics_discovery;
pub(super) fn discover_dynamics(q:&Value,cancel:&AtomicBool)->Result<Value,String>{science_dynamics_discovery::discover(q,cancel)}

#[path="science_feature_pair_screen.rs"] mod science_feature_pair_screen;
