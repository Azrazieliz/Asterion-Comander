//! Source-owned, reusable native regularized feature learning. The fit and
//! selection source are separate from held assessment, unknown labels are
//! ignored, and independent class work is resumable. No model is activated by
//! this computation. No application-domain operation vocabulary is assumed.
use super::engineering::{digest,resident_bytes};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::{collections::BTreeSet,sync::atomic::{AtomicBool,Ordering}};
fn sha(v:&[u8])->String{asterion_store::persistence::hash(v)}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native source feature learning".into())}else{Ok(())}}
fn text<'a>(v:&'a Value,k:&str)->Result<&'a str,String>{v[k].as_str().filter(|s|!s.trim().is_empty()).ok_or_else(||format!("E_INPUT: source feature {k} required"))}
#[derive(Clone)]
pub struct FeatureData{width:usize,labels:Vec<String>,groups:Vec<String>,feature_identity:String,source_digest:String,x:Vec<f32>,y:Vec<i8>}
impl FeatureData{
 fn rows(&self)->usize{self.groups.len()}
 fn feature(&self,i:usize)->&[f32]{&self.x[i*self.width..(i+1)*self.width]}
 fn label(&self,i:usize,k:usize)->i8{self.y[i*self.labels.len()+k]}
 fn make(meta:&Value,groups:Vec<String>,labels:Vec<String>,width:usize,x:Vec<f32>,y:Vec<i8>,bytes_sha:&str)->Result<Self,String>{
  if width==0||labels.is_empty()||groups.is_empty()||labels.iter().any(|v|v.trim().is_empty())||labels.iter().collect::<BTreeSet<_>>().len()!=labels.len()||groups.iter().any(|v|v.trim().is_empty())||groups.iter().collect::<BTreeSet<_>>().len()!=groups.len()||x.len()!=groups.len().checked_mul(width).ok_or("E_RESOURCE: feature extent")?||y.len()!=groups.len().checked_mul(labels.len()).ok_or("E_RESOURCE: label extent")?||x.iter().any(|v|!v.is_finite())||y.iter().any(|&v|!matches!(v,-1|0|1)){return Err("E_TYPE: exact finite source feature rows and explicit -1/0/1 labels required".into());}
  let source=text(meta,"sourceRoot")?;let feature_identity=text(meta,"featureIdentity")?.to_owned();
  let group_hashes=groups.iter().map(|id|sha(id.as_bytes())).collect::<Vec<_>>();
  let source_digest=digest("control.native.feature-source",&json!({"sourceRoot":source,"featureIdentity":feature_identity,"labels":labels,"width":width,"groups":group_hashes,"packedSha256":bytes_sha}))?;
  Ok(Self{width,labels,groups:group_hashes,feature_identity,source_digest,x,y})
 }
 pub fn packed(meta:&Value,raw:&[u8])->Result<Self,String>{
  if meta["packedSha256"]!=sha(raw){return Err("E_REVISION: exact original packed source features changed".into());}
  let width=meta["featureCount"].as_u64().filter(|v|*v>0).ok_or("E_TYPE: feature dimension")? as usize;
  let labels:Vec<String>=serde_json::from_value(meta["labels"].clone()).map_err(|_|"E_TYPE: label identities")?;
  let groups:Vec<String>=serde_json::from_value(meta["groupIds"].clone()).map_err(|_|"E_TYPE: source groups")?;
  let extent=groups.len().checked_mul(width).and_then(|v|v.checked_mul(4)).ok_or("E_RESOURCE: packed feature extent")?;
  let size=extent.checked_add(groups.len().checked_mul(labels.len()).ok_or("E_RESOURCE: packed labels")?).ok_or("E_RESOURCE: packed data extent")?;
  if raw.len()!=size{return Err("E_TYPE: packed source feature extent differs".into());}
  let x=raw[..extent].chunks_exact(4).map(|p|f32::from_le_bytes(p.try_into().unwrap())).collect();let y=raw[extent..].iter().map(|&v|v as i8).collect();
  Self::make(meta,groups,labels,width,x,y,&sha(raw))
 }
 fn json(meta:&Value)->Result<Self,String>{
  let width=meta["featureCount"].as_u64().ok_or("E_TYPE: source feature count")?as usize;let labels:Vec<String>=serde_json::from_value(meta["labels"].clone()).map_err(|_|"E_TYPE: original label identities")?;
  let rows=meta["rows"].as_array().ok_or("E_TYPE: original source feature rows")?;let mut groups=vec![];let mut x=vec![];let mut y=vec![];
  for r in rows{groups.push(text(r,"groupId")?.to_owned());let f:Vec<f32>=serde_json::from_value(r["features"].clone()).map_err(|_|"E_TYPE: exact feature row")?;let l:Vec<i8>=serde_json::from_value(r["labels"].clone()).map_err(|_|"E_TYPE: exact label row")?;if f.len()!=width||l.len()!=labels.len(){return Err("E_TYPE: source row width changed".into());}x.extend(f);y.extend(l);}
  let mut raw=Vec::with_capacity(x.len()*4+y.len());for f in &x{raw.extend(f.to_le_bytes());}raw.extend(y.iter().map(|&v|v as u8));Self::make(meta,groups,labels,width,x,y,&sha(&raw))
 }
}
fn disjoint(a:&FeatureData,b:&FeatureData)->Result<(),String>{
 if a.width!=b.width||a.labels!=b.labels||a.feature_identity!=b.feature_identity{return Err("E_REVISION: original fit and assessment feature identities differ".into());}
 let aa=a.groups.iter().collect::<BTreeSet<_>>();if b.groups.iter().any(|g|aa.contains(g)){return Err("E_SCOPE: original fit and assessment source groups overlap".into());}Ok(())
}
#[derive(Serialize,Deserialize,Clone)]
pub struct RidgeState{input_digest:String,next_class:usize,regularizations:Vec<f64>,weights:Vec<Vec<Vec<f64>>>,class_support:Vec<(usize,usize)>,optimization_iterations:Vec<Vec<u64>>}
fn reg_values(v:&[f64])->Result<(),String>{if v.is_empty()||v.iter().any(|x|!x.is_finite()||*x<=0.)||v.windows(2).any(|p|p[0]>=p[1]){return Err("E_TYPE: strictly increasing positive finite regularization candidates".into());}Ok(())}
fn fit_pin(fit:&FeatureData,selection:&FeatureData,regs:&[f64])->Result<String,String>{disjoint(fit,selection)?;reg_values(regs)?;digest("control.native.ridge-fit-input",&json!({"fit":fit.source_digest,"selection":selection.source_digest,"regularizations":regs,"candidateLearners":["ridge","logistic"]}))}
pub fn required_memory(fit:&FeatureData,selection:&FeatureData,regularizations:&[f64])->u64{
 let d=fit.width as u64;let k=fit.labels.len()as u64;let rows=fit.rows()as u64+selection.rows()as u64;
 rows.saturating_mul(d.saturating_mul(4).saturating_add(k).saturating_add(160)).saturating_mul(2)
 .saturating_add(rows.saturating_mul(d).saturating_mul(8))
 .saturating_add(d.saturating_mul(d).saturating_mul(24))
 .saturating_add((regularizations.len()as u64).saturating_mul(k).saturating_mul(d+1).saturating_mul(48)).saturating_add(1<<20)
}
pub fn start(fit:&FeatureData,selection:&FeatureData,regs:&[f64])->Result<RidgeState,String>{
 let pin=fit_pin(fit,selection,regs)?;
 Ok(RidgeState{input_digest:pin,next_class:0,regularizations:regs.to_vec(),weights:vec![vec![];regs.len()*2],class_support:vec![],optimization_iterations:vec![]})
}
fn scales(d:&FeatureData)->Vec<f64>{
 let mut a=vec![0.;d.width];let mut b=vec![0.;d.width];for x in d.x.chunks_exact(d.width){for(j,&v)in x.iter().enumerate(){let v=v as f64;a[j]+=v;b[j]+=v*v;}}
 let n=d.rows()as f64;(0..d.width).map(|j|{let v=(b[j]/n-(a[j]/n).powi(2)).max(0.).sqrt();if v>1e-8{v}else{1.}}).collect()
}
fn solve(mut a:Vec<f64>,rhs:&[f64],n:usize)->Result<Vec<f64>,String>{
 // Deterministic Cholesky of symmetric positive-definite ridge normal matrix.
 for i in 0..n{for j in 0..=i{let mut v=a[i*n+j];for k in 0..j{v-=a[i*n+k]*a[j*n+k];}if i==j{if !v.is_finite()||v<=0.{return Err("E_NUMERIC: original ridge matrix is not positive definite".into());}a[i*n+i]=v.sqrt();}else{a[i*n+j]=v/a[j*n+j];}}}
 let mut x=vec![0.;n];for i in 0..n{let mut v=rhs[i];for j in 0..i{v-=a[i*n+j]*x[j];}x[i]=v/a[i*n+i];}
 for i in(0..n).rev(){let mut v=x[i];for j in i+1..n{v-=a[j*n+i]*x[j];}x[i]=v/a[i*n+i];}
 if x.iter().any(|v|!v.is_finite()){return Err("E_NUMERIC: nonfinite source ridge coefficient".into());}Ok(x)
}
fn fit_class(fit:&FeatureData,k:usize,regs:&[f64],scales:&[f64],cancel:&AtomicBool)->Result<(Vec<Vec<f64>>,usize,usize,Vec<u64>),String>{
 let n=fit.width;let extent=n.checked_mul(n).ok_or("E_RESOURCE: source feature normal matrix extent")?;let mut gram=Vec::new();gram.try_reserve_exact(extent).map_err(|_|"E_RESOURCE: source feature normal matrix allocation")?;gram.resize(extent,0.);let mut sumx=vec![0.;n];let mut sumxy=vec![0.;n];let(mut pos,mut neg)=(0,0);let mut sumy=0.;let mut row=vec![0.;n];
 for i in 0..fit.rows(){if i%128==0{check(cancel)?;}let label=fit.label(i,k);if label==-1{continue;}let target=if label==1{pos+=1;1.}else{neg+=1;-1.};sumy+=target;
  for(j,&v)in fit.feature(i).iter().enumerate(){row[j]=v as f64/scales[j];sumx[j]+=row[j];sumxy[j]+=row[j]*target;}
  for a in 0..n{let v=row[a];for b in 0..=a{gram[a*n+b]+=v*row[b];}}
 }
 let count=pos+neg;if pos==0||neg==0{let mut constant=vec![0.;n+1];constant[n]=if count==0{0.}else{sumy/count as f64};return Ok((vec![constant;regs.len()*2],pos,neg,vec![0;regs.len()*2]));}
 let count=count as f64;let mut rhs=vec![0.;n];
 for a in 0..n{rhs[a]=sumxy[a]-sumx[a]*sumy/count;for b in 0..=a{let v=gram[a*n+b]-sumx[a]*sumx[b]/count;gram[a*n+b]=v;gram[b*n+a]=v;}}
 let mut output=vec![];
 for &lambda in regs{check(cancel)?;let mut g=gram.clone();for i in 0..n{g[i*n+i]+=lambda*count;}
  let w=solve(g,&rhs,n)?;let bias=sumy/count-w.iter().zip(&sumx).map(|(&w,&s)|w*s/count).sum::<f64>();let mut coeff=w.iter().zip(scales).map(|(&v,&s)|v/s).collect::<Vec<_>>();coeff.push(bias);output.push(coeff);
 }
 let center=sumx.iter().map(|&v|v/count).collect::<Vec<_>>();let mut original=vec![];let mut labels=vec![];
 for i in 0..fit.rows(){let y=fit.label(i,k);if y<0{continue;}original.push(fit.feature(i).iter().zip(scales).zip(&center).map(|((&x,&s),&m)|x as f64/s-m).collect::<Vec<_>>());labels.push(y as f64);}
 let mut iterations=vec![1u64;regs.len()];
 for &lambda in regs{let(w,steps)=fit_logistic(&original,&labels,lambda,pos,neg,cancel)?;let bias=w[n]-w[..n].iter().zip(&center).map(|(&v,&m)|v*m).sum::<f64>();let mut coeff=w[..n].iter().zip(scales).map(|(&v,&s)|v/s).collect::<Vec<_>>();coeff.push(bias);output.push(coeff);iterations.push(steps);}
 Ok((output,pos,neg,iterations))
}
fn logistic_eval(x:&[Vec<f64>],y:&[f64],w:&[f64],lambda:f64,c:&AtomicBool)->Result<(f64,Vec<f64>),String>{
 let d=w.len()-1;let mut loss=0.;let mut grad=vec![0.;w.len()];let count=y.len()as f64;
 for(i,(row,&label))in x.iter().zip(y).enumerate(){if i%128==0{check(c)?;}let z=w[d]+row.iter().zip(w).map(|(&v,&q)|v*q).sum::<f64>();
  loss+=z.max(0.)-label*z+(-z.abs()).exp().ln_1p();let p=if z>=0.{1./(1.+(-z).exp())}else{let e=z.exp();e/(1.+e)};let diff=p-label;
  for(j,&v)in row.iter().enumerate(){grad[j]+=diff*v;}grad[d]+=diff;
 }
 loss/=count;for j in 0..d{loss+=0.5*lambda*w[j]*w[j];grad[j]=grad[j]/count+lambda*w[j];}grad[d]/=count;
 if !loss.is_finite()||grad.iter().any(|v|!v.is_finite()){return Err("E_NUMERIC: original logistic source fit diverged".into());}Ok((loss,grad))
}
fn dot(a:&[f64],b:&[f64])->f64{a.iter().zip(b).map(|(&a,&b)|a*b).sum()}
fn fit_logistic(x:&[Vec<f64>],y:&[f64],lambda:f64,pos:usize,neg:usize,c:&AtomicBool)->Result<(Vec<f64>,u64),String>{
 let d=x.first().ok_or("E_EVIDENCE: original logistic sources")?.len();let mut w=vec![0.;d+1];w[d]=(pos as f64/neg as f64).ln();
 let(mut loss,mut g)=logistic_eval(x,y,&w,lambda,c)?;let mut history=Vec::<(Vec<f64>,Vec<f64>,f64)>::new();let mut iterations=0u64;
 loop{
  check(c)?;let norm=g.iter().map(|v|v.abs()).fold(0.,f64::max);if norm<=1e-7{return Ok((w,iterations));}
  let mut q=g.clone();let mut alpha=vec![];
  for(s,y,rho)in history.iter().rev(){let a=rho*dot(s,&q);alpha.push(a);for(i,v)in q.iter_mut().enumerate(){*v-=a*y[i];}}
  let scale=history.last().map(|(s,y,_)|dot(s,y)/dot(y,y).max(1e-30)).unwrap_or(1.);for v in &mut q{*v*=scale;}
  for((s,y,rho),a)in history.iter().zip(alpha.iter().rev()){let beta=rho*dot(y,&q);for(i,v)in q.iter_mut().enumerate(){*v+=s[i]*(a-beta);}}
  let mut direction=q.into_iter().map(|x|-x).collect::<Vec<_>>();let mut slope=dot(&g,&direction);
  if slope>=0.||!slope.is_finite(){history.clear();direction=g.iter().map(|v|-v).collect();slope=-dot(&g,&g);}
  let mut step=1.;let(mut next,mut next_loss,mut next_grad);
  loop{
   check(c)?;next=w.iter().zip(&direction).map(|(&v,&d)|v+step*d).collect::<Vec<_>>();(next_loss,next_grad)=logistic_eval(x,y,&next,lambda,c)?;
   if next_loss<=loss+1e-4*step*slope{break;}
   let extent=direction.iter().map(|v|v.abs()).fold(0.,f64::max)*step;
   if extent<=f64::EPSILON*w.iter().map(|v|v.abs()).fold(1.,f64::max){return Ok((w,iterations));}step*=0.5;
  }
  if next==w{return Ok((w,iterations));}
  let s=next.iter().zip(&w).map(|(&a,&b)|a-b).collect::<Vec<_>>();let yy=next_grad.iter().zip(&g).map(|(&a,&b)|a-b).collect::<Vec<_>>();let curvature=dot(&s,&yy);
  if curvature>1e-16{if history.len()==8{history.remove(0);}history.push((s,yy,1./curvature));}
  let decrease=(loss-next_loss).abs();w=next;loss=next_loss;g=next_grad;iterations=iterations.checked_add(1).ok_or("E_RESOURCE: native logistic iteration counter exhausted")?;
  if decrease<=1e-13*(1.+loss.abs())&&g.iter().map(|v|v.abs()).fold(0.,f64::max)<=1e-5{return Ok((w,iterations));}
 }
}

fn score(w:&[f64],row:&[f32])->f64{w[row.len()]+w.iter().zip(row).map(|(&v,&x)|v*x as f64).sum::<f64>()}
fn metric(mut pairs:Vec<(f64,i8)>)->Option<(f64,f64,usize,usize)>{
 let pos=pairs.iter().filter(|p|p.1==1).count();let neg=pairs.len()-pos;if pos==0||neg==0{return None;}
 pairs.sort_by(|a,b|b.0.total_cmp(&a.0));let mut at=0;let mut tp=0usize;let mut seen=0usize;let(mut ap,mut auc)=(0.,0.);
 while at<pairs.len(){let mut end=at+1;while end<pairs.len()&&pairs[end].0==pairs[at].0{end+=1;}let gp=pairs[at..end].iter().filter(|p|p.1==1).count();let gn=end-at-gp;let prior_neg=seen-tp;auc+=gp as f64*(neg-prior_neg-gn)as f64+0.5*gp as f64*gn as f64;tp+=gp;seen+=end-at;ap+=gp as f64/pos as f64*tp as f64/seen as f64;at=end;
 }
 Some((auc/(pos*neg)as f64,ap,pos,neg))
}
fn metrics(weights:&[Vec<f64>],d:&FeatureData,c:&AtomicBool)->Result<Value,String>{
 if weights.len()!=d.labels.len()||weights.iter().any(|w|w.len()!=d.width+1||w.iter().any(|v|!v.is_finite())){return Err("E_TYPE: fitted source weights differ from feature identity".into());}
 let mut rows=vec![];let(mut au,mut ap,mut base,mut n,mut known)=(0.,0.,0.,0u64,0usize);
 for(k,w)in weights.iter().enumerate(){check(c)?;let mut pairs=vec![];for i in 0..d.rows(){let y=d.label(i,k);if y!=-1{pairs.push((score(w,d.feature(i)),y));known+=1;}}
  if let Some((a,p,pos,neg))=metric(pairs){n+=1;au+=a;ap+=p;base+=pos as f64/(pos+neg)as f64;rows.push(json!({"label":d.labels[k],"rocAuc":a,"averagePrecision":p,"verifiedPositive":pos,"verifiedNegative":neg}));}else{rows.push(json!({"label":d.labels[k],"metricsEstablished":false}));}
 }
 if n==0{return Err("E_EVIDENCE: original assessment has no class with both labels".into());}
 Ok(json!({"macroRocAuc":au/n as f64,"macroAveragePrecision":ap/n as f64,"macroConstantPriorAveragePrecision":base/n as f64,"verifiedClasses":n,"knownLabelPairs":known,"classes":rows}))
}
pub fn advance(fit:&FeatureData,selection:&FeatureData,state:&mut RidgeState,work:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 if state.input_digest!=fit_pin(fit,selection,&state.regularizations)?||state.weights.len()!=state.regularizations.len()*2||state.weights.iter().any(|w|w.len()!=state.next_class)||state.class_support.len()!=state.next_class||state.optimization_iterations.len()!=state.next_class||state.next_class>fit.labels.len(){return Err("E_REVISION: original native feature fit continuation changed".into());}
 let end=fit.labels.len().min(state.next_class.saturating_add(work.min(usize::MAX as u64)as usize));let sc=scales(fit);
 while state.next_class<end{check(c)?;let k=state.next_class;let (weights,pos,neg,iterations)=fit_class(fit,k,&state.regularizations,&sc,c)?;
  for(i,w)in weights.into_iter().enumerate(){state.weights[i].push(w);}state.class_support.push((pos,neg));state.optimization_iterations.push(iterations);state.next_class+=1;
 }
 if state.next_class<fit.labels.len(){return Ok(None);}
 let mut evaluated=vec![];let mut chosen=0usize;let mut best=f64::NEG_INFINITY;
 for(i,w)in state.weights.iter().enumerate(){let p=metrics(w,selection,c)?;let ap=p["macroAveragePrecision"].as_f64().unwrap();if ap>best{chosen=i;best=ap;}let count=state.regularizations.len();evaluated.push(json!({"learnerFamily":if i<count{"ridge"}else{"logistic"},"regularization":state.regularizations[i%count],"selection":p}));}
 let weights=state.weights[chosen].clone();let weights_sha=digest("control.native.ridge-weights",&json!(weights))?;
 let mut model=json!({"schema":"asterion.control.owned-native-feature-model/1","featureIdentity":fit.feature_identity,"featureCount":fit.width,"labels":fit.labels,"weights":weights,"weightsDigest":weights_sha,"selectedLearnerFamily":if chosen<state.regularizations.len(){"ridge"}else{"logistic"},"selectedRegularization":state.regularizations[chosen%state.regularizations.len()],"fitSourceDigest":fit.source_digest,"selectionSourceDigest":selection.source_digest,"fitGroupDigests":fit.groups,"selectionGroupDigests":selection.groups,"fitClassSupport":state.class_support,"nativeOptimizationIterationsByClassAndCandidate":state.optimization_iterations,"unknownLabelsIgnored":true,"externalModel":false});
 model["modelDigest"]=json!(digest("control.native.ridge-model",&model)?);
 Ok(Some(json!({"schema":"asterion.control.native-feature-fit/1","state":"native-fit-candidate-selected","complete":true,"objectiveComplete":false,"model":model,"selectionCandidates":evaluated,"actualNativeFit":true,"heldOpened":false,"successorActivated":false,"publicationAuthorized":false,"generalSelfEvolutionQualified":false})))
}
pub fn assess(model:&Value,held:&FeatureData,c:&AtomicBool)->Result<Value,String>{
 let mut pinned=model.clone();let claimed=pinned.as_object_mut().ok_or("E_TYPE: original native model")?.remove("modelDigest").ok_or("E_INTEGRITY: original native model digest missing")?;
 if model["schema"]!="asterion.control.owned-native-feature-model/1"||claimed!=digest("control.native.ridge-model",&pinned)?||model["featureIdentity"]!=held.feature_identity||model["featureCount"]!=held.width||model["labels"]!=json!(held.labels){return Err("E_REVISION: original native fitted model or held feature identity changed".into());}
 let fit:Vec<String>=serde_json::from_value(model["fitGroupDigests"].clone()).map_err(|_|"E_TYPE: original fit group identity")?;let sel:Vec<String>=serde_json::from_value(model["selectionGroupDigests"].clone()).map_err(|_|"E_TYPE: original selection group identity")?;
 let groups=fit.iter().chain(&sel).collect::<BTreeSet<_>>();if held.groups.iter().any(|id|groups.contains(id)){return Err("E_SCOPE: held source overlaps fit or selection".into());}
 let w:Vec<Vec<f64>>=serde_json::from_value(model["weights"].clone()).map_err(|_|"E_TYPE: original native feature coefficients")?;
 if model["weightsDigest"]!=digest("control.native.ridge-weights",&json!(w))?{return Err("E_REVISION: original native model coefficients changed".into());}
 let result=metrics(&w,held,c)?;
 Ok(json!({"schema":"asterion.control.native-feature-held-assessment/1","state":"held-assessed","complete":true,"objectiveComplete":false,"modelDigest":model["modelDigest"],"heldSourceDigest":held.source_digest,"heldRows":held.rows(),"held":result,"actualNativeHeldAssessment":true,"heldParametersUpdated":false,"fitSelectionHeldGroupsDisjoint":true,"successorActivated":false,"publicationAuthorized":false,"generalSelfEvolutionQualified":false}))
}
pub fn execute_cancelable(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);if resident_bytes(q)?.saturating_mul(4)>memory{return Err("E_RESOURCE: original source feature learning exceeds admitted memory".into());}
 if q["operation"]=="cognition.induction.feature_assess"{return assess(&q["model"],&FeatureData::json(&q["held"])?,c);}
 let fit=FeatureData::json(&q["fit"])?;let selection=FeatureData::json(&q["selection"])?;let regs:Vec<f64>=serde_json::from_value(q["regularizations"].clone()).map_err(|_|"E_TYPE: positive source learning regularization candidates")?;
 let need=required_memory(&fit,&selection,&regs).saturating_add(resident_bytes(q)?);
 if need>memory{return Err(format!("E_RESOURCE: native feature fit requires current physical memory {need} bytes"));}
 let mut state=if let Some(cursor)=q.get("checkpoint"){
  let raw=&cursor["state"];if cursor["digest"]!=digest("control.native.ridge-fit-cursor",raw)?{return Err("E_REVISION: original native fit cursor changed".into());}let state:RidgeState=serde_json::from_value(raw.clone()).map_err(|_|"E_TYPE: native fit cursor")?;if state.regularizations!=regs{return Err("E_REVISION: source learning regularization choices changed".into());}state
 }else{start(&fit,&selection,&regs)?};
 let work=q["grant"]["classWork"].as_u64().unwrap_or(1);
 let blocked=match advance(&fit,&selection,&mut state,work,c){Ok(Some(result))=>return Ok(result),Ok(None)=>Value::Null,Err(e)if e.starts_with("E_CANCELLED:")=>json!({"kind":"interrupted"}),Err(e)=>return Err(e)};
 let raw=serde_json::to_value(&state).map_err(|e|e.to_string())?;
 Ok(json!({"schema":"asterion.control.native-feature-fit/1","state":"suspended","complete":false,"objectiveComplete":false,"checkpoint":{"state":raw,"digest":digest("control.native.ridge-fit-cursor",&raw)?},"progress":{"completedClasses":state.next_class,"totalClasses":fit.labels.len()},"nextClassWork":1,"blocker":blocked,"successorActivated":false,"publicationAuthorized":false}))
}

/// Source-disjoint work lanes may independently fit disjoint label ranges.
/// Selection is performed only after the exact original class inventory has
/// been merged; no lane opens held data or selects a model from held outcomes.
pub fn fit_shard(fit:&FeatureData,selection:&FeatureData,regs:&[f64],begin:usize,end:usize,c:&AtomicBool)->Result<Value,String>{
 let pin=fit_pin(fit,selection,regs)?;
 if begin>=end||end>fit.labels.len(){return Err("E_TYPE: original disjoint feature class range".into());}
 let scales=scales(fit);let mut weights=vec![vec![];regs.len()*2];let mut support=vec![];let mut iterations=vec![];
 for k in begin..end{check(c)?;let(w,p,n,i)=fit_class(fit,k,regs,&scales,c)?;for(j,v)in w.into_iter().enumerate(){weights[j].push(v);}support.push((p,n));iterations.push(i);}
 let mut result=json!({"schema":"asterion.control.native-feature-fit-shard/1","inputDigest":pin,"classStart":begin,"classEnd":end,"weights":weights,"classSupport":support,"optimizationIterations":iterations,"actualNativeFit":true,"heldOpened":false});
 result["shardDigest"]=json!(digest("control.native.feature-shard",&result)?);Ok(result)
}
pub fn merge_shards(fit:&FeatureData,selection:&FeatureData,regs:&[f64],shards:&[Value],c:&AtomicBool)->Result<Value,String>{
 let mut state=start(fit,selection,regs)?;let mut rows=shards.iter().collect::<Vec<_>>();rows.sort_by_key(|r|r["classStart"].as_u64().unwrap_or(u64::MAX));
 for shard in rows{check(c)?;let mut original=shard.clone();let sha=original.as_object_mut().ok_or("E_TYPE: original native fit shard")?.remove("shardDigest").ok_or("E_INTEGRITY: original native shard digest")?;
  let begin=shard["classStart"].as_u64().ok_or("E_TYPE: original fit shard start")?as usize;let end=shard["classEnd"].as_u64().ok_or("E_TYPE: original fit shard end")?as usize;
  if shard["schema"]!="asterion.control.native-feature-fit-shard/1"||sha!=digest("control.native.feature-shard",&original)?||shard["inputDigest"]!=state.input_digest||begin!=state.next_class||end<=begin||end>fit.labels.len(){return Err("E_REVISION: original fit shard source or class range changed".into());}
  let weights:Vec<Vec<Vec<f64>>>=serde_json::from_value(shard["weights"].clone()).map_err(|_|"E_TYPE: original fit shard weights")?;let support:Vec<(usize,usize)>=serde_json::from_value(shard["classSupport"].clone()).map_err(|_|"E_TYPE: original fit shard support")?;
  let iterations:Vec<Vec<u64>>=serde_json::from_value(shard["optimizationIterations"].clone()).map_err(|_|"E_TYPE: original fit shard optimization")?;
  if weights.len()!=state.weights.len()||weights.iter().any(|r|r.len()!=end-begin||r.iter().any(|w|w.len()!=fit.width+1||w.iter().any(|v|!v.is_finite())))||support.len()!=end-begin||iterations.len()!=end-begin{return Err("E_TYPE: original native shard source fit extent".into());}
  for(i,w)in weights.into_iter().enumerate(){state.weights[i].extend(w);}state.class_support.extend(support);state.optimization_iterations.extend(iterations);state.next_class=end;
 }
 if state.next_class!=fit.labels.len(){return Err("E_SCOPE: original native fit class ranges incomplete".into());}
 advance(fit,selection,&mut state,0,c)?.ok_or("E_INVARIANT: original complete fit merge did not reach independent selection".into())
}
impl FeatureData{pub fn class_count(&self)->usize{self.labels.len()}}

#[cfg(test)]
mod tests{
 use super::*;
 fn source(part:&str)->Value{
  let mut rows=vec![];for(i,x)in [-2f32,-1.,1.,2.].iter().enumerate(){for(j,y)in [-2f32,-1.,1.,2.].iter().enumerate(){
   rows.push(json!({"groupId":format!("{part}-{i}-{j}"),"features":[x,y],"labels":[if *x>0.{1}else{0},if i==0&&j==0{-1}else if *y>0.{1}else{0}]}));
  }}
  json!({"sourceRoot":format!("source-{part}"),"featureIdentity":"original-typed-two-feature-fixture","featureCount":2,"labels":["left","right"],"rows":rows})
 }
 #[test]fn native_feature_fit_resumes_and_preserves_original_held_independence(){
  let c=AtomicBool::new(false);let mut q=json!({"operation":"cognition.induction.feature_fit","fit":source("fit"),"selection":source("selection"),"regularizations":[0.01,0.1],"grant":{"classWork":1,"memoryBytes":64<<20}});
  let suspended=execute_cancelable(&q,&c).unwrap();assert_eq!(suspended["state"],"suspended");assert_eq!(suspended["progress"]["completedClasses"],1);
  q["checkpoint"]=suspended["checkpoint"].clone();let done=execute_cancelable(&q,&c).unwrap();assert_eq!(done["actualNativeFit"],true);assert_eq!(done["heldOpened"],false);assert_eq!(done["successorActivated"],false);
  let hold=json!({"operation":"cognition.induction.feature_assess","model":done["model"],"held":source("held"),"grant":{"memoryBytes":64<<20}});
  let report=execute_cancelable(&hold,&c).unwrap();assert_eq!(report["held"]["macroRocAuc"],1.0);assert_eq!(report["held"]["knownLabelPairs"],31);assert_eq!(report["successorActivated"],false);
  let mut overlap=hold.clone();overlap["held"]=source("fit");assert!(execute_cancelable(&overlap,&c).is_err());
  let mut invalid=q.clone();invalid["checkpoint"]["state"]["next_class"]=json!(0);assert!(execute_cancelable(&invalid,&c).is_err());
  let fit=FeatureData::json(&source("fit")).unwrap();let sel=FeatureData::json(&source("selection")).unwrap();let reg=[0.01,0.1];
  let a=fit_shard(&fit,&sel,&reg,0,1,&c).unwrap();let b=fit_shard(&fit,&sel,&reg,1,2,&c).unwrap();let merged=merge_shards(&fit,&sel,&reg,&[b,a],&c).unwrap();
  assert_eq!(merged["model"]["weightsDigest"],done["model"]["weightsDigest"]);
 }
}
