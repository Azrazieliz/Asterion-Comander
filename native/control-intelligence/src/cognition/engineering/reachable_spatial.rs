//! Infer the relationship between action arguments and a visible surface by
//! exercising original application source; do not infer this from field names.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
type Transform=(String,String,i64,i64,i64,i64);
fn grid(v:&Value)->Option<(usize,usize)>{
 let rows=v.as_array()?;let nc=rows.first()?.as_array()?.len();
 if !(2..=12).contains(&rows.len())||!(2..=12).contains(&nc)||rows.len()*nc>100{return None;}
 if !rows.iter().all(|r|r.as_array().is_some_and(|x|x.len()==nc&&x.iter().all(|a|a.is_boolean()||a.is_i64()||a.as_str().is_some_and(|s|s.chars().count()<=40)))){return None;}Some((rows.len(),nc))
}
fn changed(a:&Value,b:&Value)->Option<(usize,usize)>{
 let (h,w)=grid(a)?;if grid(b)!=Some((h,w)){return None}
 let mut loc=None;for r in 0..h{for c in 0..w{if a[r][c]!=b[r][c]{if loc.is_some(){return None;}loc=Some((r,c));}}}loc
}
fn candidates(points:&[(i64,i64,usize,usize)],a:&str,b:&str)->BTreeSet<Transform>{
 let mut out=BTreeSet::new();let Some(&(x,y,r,c))=points.first()else{return out};
 let cells=points.iter().map(|t|(t.2,t.3)).collect::<BTreeSet<_>>();
 // A diagonal by itself does not identify independent control of two axes.
 let independent=cells.iter().any(|&(r1,c1)|cells.iter().any(|&(r2,c2)|(r1 as i64-r as i64)*(c2 as i64-c as i64)!=(r2 as i64-r as i64)*(c1 as i64-c as i64)));
 if cells.len()<3||!independent{return out;}
 for swap in [false,true]{let (row,col,u,v)=if swap{(b,a,y,x)}else{(a,b,x,y)};
  for sr in [-1,1]{for sc in [-1,1]{let Some(ro)=u.checked_sub(sr*r as i64)else{continue};let Some(co)=v.checked_sub(sc*c as i64)else{continue};
   if points.iter().all(|&(i,j,rr,cc)|{let (vv,ww)=if swap{(j,i)}else{(i,j)};ro.checked_add(sr*rr as i64)==Some(vv)&&co.checked_add(sc*cc as i64)==Some(ww)}){out.insert((row.into(),col.into(),sr,ro,sc,co));}
  }}
 }out
}
pub(super) fn derive<F>(initial:&Value,actions:&[Value],enabled:&[bool],max_calls:usize,mut run:F)->Result<Value,String> where F:FnMut(usize,&Value)->Result<Option<Value>,String>{
 let surfaces=initial.as_object().into_iter().flatten().filter_map(|(k,v)|grid(v).map(|s|(k.clone(),s))).collect::<Vec<_>>();
 let mut count=0usize;let mut evidence=vec![];let mut bindings=vec![];
 if surfaces.len()>3||surfaces.is_empty()||max_calls==0{return Ok(json!({"bindings":[],"originalInterventions":0,"evidence":[]}));}
 for (ai,a) in actions.iter().enumerate(){if !enabled[ai]{continue}
  let ex=a["argumentExamples"].as_array().ok_or("E_SOURCE: original interaction argument evidence")?;
  let numeric=ex[0].as_object().into_iter().flatten().filter(|(_,v)|v.is_i64()).map(|(k,_)|k.clone()).collect::<Vec<_>>();
  if !(2..=4).contains(&numeric.len()){continue;}
  // Retain compact observations, never one full application state per probe.
  type Receipt=(BTreeMap<String,Option<(usize,usize)>>,BTreeSet<String>);
  let mut cache=BTreeMap::<String,Option<Receipt>>::new();
  let mut request=|args:&Value|->Result<Option<Receipt>,String>{
   let key=serde_json::to_string(args).map_err(|e|e.to_string())?;
   if !cache.contains_key(&key){if count>=max_calls{return Ok(None)}count+=1;let observed=run(ai,args)?.map(|after|{let cells=surfaces.iter().map(|(f,_)|(f.clone(),changed(&initial[f],&after[f]))).collect();let fields=initial.as_object().unwrap().keys().filter(|k|initial.get(*k)!=after.get(*k)).cloned().collect();(cells,fields)});cache.insert(key.clone(),observed);}
   Ok(cache[&key].clone())
  };
  let mut accepted=vec![];
  for (field,(h,w)) in &surfaces{
   for u in 0..numeric.len(){for v in (u+1)..numeric.len(){
    let (x,y)=(&numeric[u],&numeric[v]);let mut points=vec![];
    for example in ex.iter().take(2){let (Some(bx),Some(by))=(example[x].as_i64(),example[y].as_i64())else{continue};
     for(dx,dy)in [(0,0),(1,0),(-1,0),(0,1),(0,-1),(1,1),(-1,1),(1,-1),(-1,-1)]{
      let (Some(xx),Some(yy))=(bx.checked_add(dx),by.checked_add(dy))else{continue};let mut args=example.clone();args[x]=json!(xx);args[y]=json!(yy);
      if let Some((cells,_))=request(&args)?{if let Some((r,c))=cells.get(field).copied().flatten(){points.push((xx,yy,r,c));}}
     }
    }
    let transforms=candidates(&points,x,y);if transforms.len()!=1{continue}let tr=transforms.into_iter().next().unwrap();
    let mut verified=0;let mut observed_other=BTreeSet::new();let mut complete=true;
    'all:for r in 0..*h{for c in 0..*w{
     let mut hit=false;for base in ex.iter().take(2){let mut args=base.clone();let (Some(rv),Some(cv))=(tr.3.checked_add(tr.2*r as i64),tr.5.checked_add(tr.4*c as i64))else{complete=false;break 'all};args[&tr.0]=json!(rv);args[&tr.1]=json!(cv);
      if let Some((cells,fields))=request(&args)?{if let Some(cell)=cells.get(field).copied().flatten(){
       if cell!=(r,c){complete=false;break 'all}observed_other.extend(fields.into_iter().filter(|k|k!=field));hit=true;break
      }}
     }if !hit{complete=false;break 'all}verified+=1;
    }}
    if complete{accepted.push(json!({"action":ai,"stateField":field,"rows":h,"columns":w,"rowArgument":tr.0,"columnArgument":tr.1,"rowSign":tr.2,"rowOffset":tr.3,"columnSign":tr.4,"columnOffset":tr.5,"actualVerifiedCells":verified,"otherObservedChangingFields":observed_other,"derivedFromActualOneCellEffects":true,"liveCellEffectMustBeRechecked":true}));}
   }}
  }
  let unique=accepted.len()==1;if unique{bindings.push(accepted.pop().unwrap());}
  evidence.push(json!({"action":ai,"distinctTestedArgumentRecords":cache.len(),"unambiguousBinding":unique}));
 }
 Ok(json!({"bindings":bindings,"originalInterventions":count,"evidence":evidence,"unobservedSpatialMeaningClaimed":false}))
}
