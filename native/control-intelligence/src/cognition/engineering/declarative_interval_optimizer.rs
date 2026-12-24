//! Derive a new decision-space pruning/endpoint algorithm from the original
//! algebraic constraints. Source predicates are decomposed into affine
//! coefficients, with necessary bounds for remaining finite variables and
//! exact elimination for a single conjunctive affine decision. Outside a
//! proven safe signed arithmetic envelope, retain original exhaustive search.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
fn c(x:i64)->Value{json!({"op":"const","value":x})}fn v(n:&str)->Value{json!({"op":"var","name":n})}
fn g(x:Value,k:&str)->Value{json!({"op":"get","value":x,"path":format!("/{k}")})}
fn cmp(op:&str,a:Value,b:Value)->Value{json!({"op":"compare","operator":op,"args":[a,b]})}
fn iff(g:Value,a:Value,b:Value)->Value{json!({"op":"if","condition":g,"then":a,"else":b})}
fn constant(x:&Value)->Option<i64>{if x["op"]=="const"{x["value"].as_i64()}else{None}}
fn arithmetic(op:&str,a:Value,b:Value)->Value{
 if let(Some(x),Some(y))=(constant(&a),constant(&b)){if let Some(n)=match op{"add"=>x.checked_add(y),"sub"=>x.checked_sub(y),"mul"=>x.checked_mul(y),_=>None}{return c(n);}}
 if op=="add"&&constant(&a)==Some(0){return b;}if matches!(op,"add"|"sub")&&constant(&b)==Some(0){return a;}
 if op=="mul"{if constant(&a)==Some(0)||constant(&b)==Some(0){return c(0);}if constant(&a)==Some(1){return b;}if constant(&b)==Some(1){return a;}}
 json!({"op":"integer","operator":op,"args":[a,b]})
}
fn add(a:Value,b:Value)->Value{arithmetic("add",a,b)}fn sub(a:Value,b:Value)->Value{arithmetic("sub",a,b)}fn mul(a:Value,b:Value)->Value{arithmetic("mul",a,b)}
fn floor_div(n:Value,positive:Value)->Value{arithmetic("div",sub(n.clone(),arithmetic("rem",n,positive.clone())),positive)}
#[derive(Clone)]struct Affine{constant:Value,coeff:BTreeMap<String,Value>}
impl Affine{
 fn combine(self,other:Self,op:&str)->Self{let mut all=BTreeSet::new();all.extend(self.coeff.keys().cloned());all.extend(other.coeff.keys().cloned());
  let coeff=all.into_iter().filter_map(|k|{let v=arithmetic(op,self.coeff.get(&k).cloned().unwrap_or_else(||c(0)),other.coeff.get(&k).cloned().unwrap_or_else(||c(0)));if constant(&v)==Some(0){None}else{Some((k,v))}}).collect();Self{constant:arithmetic(op,self.constant,other.constant),coeff}}
 fn scaled(self,b:Value)->Self{Self{constant:mul(self.constant,b.clone()),coeff:self.coeff.into_iter().filter_map(|(k,a)|{let value=mul(a,b.clone());if constant(&value)==Some(0){None}else{Some((k,value))}}).collect()}}
}
fn affine(n:&Value,base:&BTreeMap<String,Value>,decisions:&BTreeSet<String>)->Option<Affine>{
 match n["kind"].as_str()?{
  "literal"=>Some(Affine{constant:c(n["value"].as_i64()?),coeff:BTreeMap::new()}),
  "field"=>{let name=n["name"].as_str()?;if decisions.contains(name){Some(Affine{constant:c(0),coeff:BTreeMap::from([(name.into(),c(1))])})}else{Some(Affine{constant:base.get(name)?.clone(),coeff:BTreeMap::new()})}},
  "arithmetic"=>{let a=affine(&n["left"],base,decisions)?;let b=affine(&n["right"],base,decisions)?;match n["op"].as_str()?{"add"=>Some(a.combine(b,"add")),"sub"=>Some(a.combine(b,"sub")),"mul" if a.coeff.is_empty()=>Some(b.scaled(a.constant)),"mul" if b.coeff.is_empty()=>Some(a.scaled(b.constant)),_=>None}},
  _=>None,
 }
}
fn normalize(p:&Value,base:&BTreeMap<String,Value>,decisions:&BTreeSet<String>,out:&mut Vec<Affine>)->bool{
 if p["kind"]=="all"{let Some(items)=p["items"].as_array()else{return false;};let mut all=true;for item in items{all&=normalize(item,base,decisions,out);}return all;}
 if p["kind"]!="comparison"{return false;}let(Some(a),Some(b))=(affine(&p["left"],base,decisions),affine(&p["right"],base,decisions))else{return false;};
 match p["op"].as_str().unwrap_or(""){
  "le"=>out.push(a.combine(b,"sub")),"ge"=>out.push(b.combine(a,"sub")),
  "lt"=>{let mut x=a.combine(b,"sub");x.constant=add(x.constant,c(1));out.push(x);},
  "gt"=>{let mut x=b.combine(a,"sub");x.constant=add(x.constant,c(1));out.push(x);},
  "eq"=>{out.push(a.clone().combine(b.clone(),"sub"));out.push(b.combine(a,"sub"));},_=>return false,
 }true
}
fn magnitude(x:&Value,fields:&BTreeMap<String,i128>)->Option<i128>{
 match x["kind"].as_str()?{"literal"=>Some((x["value"].as_i64()? as i128).abs()),"field"=>fields.get(x["name"].as_str()?).copied(),"arithmetic"=>{let a=magnitude(&x["left"],fields)?;let b=magnitude(&x["right"],fields)?;match x["op"].as_str()?{"add"|"sub"=>a.checked_add(b),"mul"=>a.checked_mul(b),_=>None}},_=>None}
}
fn safe_predicate(x:&Value,fields:&BTreeMap<String,i128>,limit:i128)->bool{
 match x["kind"].as_str(){Some("comparison")=>magnitude(&x["left"],fields).zip(magnitude(&x["right"],fields)).and_then(|(a,b)|a.checked_add(b)).is_some_and(|n|n<=limit),Some("all"|"any")=>x["items"].as_array().is_some_and(|a|a.iter().all(|v|safe_predicate(v,fields,limit))),Some("not")=>safe_predicate(&x["value"],fields,limit),_=>false}
}
fn bind(bindings:&mut Vec<Value>,name:String,value:Value)->Value{let result=v(&name);bindings.push(json!({"name":name,"value":value}));result}
pub(super) struct Optimization{pub intervals:Vec<Value>,pub endpoint:Option<Value>,pub safe_guard:Value,pub evidence:Value}
pub(super) fn derive(spec:&Value,base:&BTreeMap<String,Value>)->Result<Option<Optimization>,String>{
 let decisions=spec["decisions"].as_array().ok_or("E_TYPE: declarative decision variables")?;
 let names=decisions.iter().filter_map(|v|v["name"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();if names.len()!=decisions.len(){return Ok(None);}
 let domain=decisions.iter().map(|d|Ok((d["name"].as_str().ok_or("E_TYPE: decision name")?.to_owned(),d["min"].as_i64().ok_or("E_TYPE: decision min")?,d["max"].as_i64().ok_or("E_TYPE: decision max")?))).collect::<Result<Vec<_>,String>>()?;
 let safe=10000i64;let mut field_bounds=base.keys().map(|k|(k.clone(),safe as i128)).collect::<BTreeMap<_,_>>();for(name,lo,hi)in &domain{field_bounds.insert(name.clone(),((*lo as i128).abs().max((*hi as i128).abs())).max(1));}
 let margin=i64::MAX as i128/128;
 let constraints=spec["constraints"].as_array().ok_or("E_TYPE: declarative constraints")?;let objectives=spec["objectives"].as_array().ok_or("E_TYPE: declarative objectives")?;
 if !constraints.iter().all(|p|safe_predicate(p,&field_bounds,margin))||!objectives.iter().all(|o|magnitude(&o["expression"],&field_bounds).is_some_and(|m|m<=margin)){return Ok(None);}
 let mut inequalities=vec![];let mut complete=true;for p in constraints{complete&=normalize(p,base,&names,&mut inequalities);}if inequalities.is_empty(){return Ok(None);}
 let mut intervals=vec![];
 for (i,(current,min,max))in domain.iter().enumerate(){let mut bindings=vec![];let mut lo=c(*min);let mut hi=c(*max);let mut possible=json!({"op":"const","value":true});
  for (j,relation)in inequalities.iter().enumerate(){
   let coefficient=bind(&mut bindings,format!("bound_{i}_{j}_coefficient"),relation.coeff.get(current).cloned().unwrap_or_else(||c(0)));
   let mut offset=relation.constant.clone();
   for(k,(name,lo_domain,hi_domain))in domain.iter().enumerate(){if k==i{continue;}let Some(a)=relation.coeff.get(name)else{continue;};
    let contribution=if k<i{mul(a.clone(),v(&format!("decision_{k}")))}else{iff(cmp("ge",a.clone(),c(0)),mul(a.clone(),c(*lo_domain)),mul(a.clone(),c(*hi_domain)))};
    offset=add(offset,contribution);
   }
   let offset=bind(&mut bindings,format!("bound_{i}_{j}_offset"),offset);
   let lower=iff(cmp("lt",coefficient.clone(),c(0)),sub(c(0),floor_div(sub(c(0),offset.clone()),sub(c(0),coefficient.clone()))),c(*min));
   let upper=iff(cmp("gt",coefficient.clone(),c(0)),floor_div(sub(c(0),offset.clone()),coefficient.clone()),c(*max));
   let lower=bind(&mut bindings,format!("bound_{i}_{j}_lower"),lower);let upper=bind(&mut bindings,format!("bound_{i}_{j}_upper"),upper);
   lo=bind(&mut bindings,format!("bound_{i}_{j}_lo"),iff(cmp("gt",lo.clone(),lower.clone()),lo,lower));
   hi=bind(&mut bindings,format!("bound_{i}_{j}_hi"),iff(cmp("lt",hi.clone(),upper.clone()),hi,upper));
   possible=bind(&mut bindings,format!("bound_{i}_{j}_possible"),json!({"op":"and","items":[possible,iff(cmp("eq",coefficient,c(0)),cmp("le",offset,c(0)),json!({"op":"const","value":true}))]}));
  }
  intervals.push(json!({"op":"let","bindings":bindings,"body":{"op":"record","fields":{"lo":lo,"hi":hi,"possible":possible}}}));
 }
 let endpoint=if domain.len()==1&&complete{
  let current=&domain[0].0;let mut selection=g(v("interval_0"),"lo");let mut valid=true;
  for goal in objectives.iter().rev(){let Some(a)=affine(&goal["expression"],base,&names)else{valid=false;break;};let coeff=a.coeff.get(current).cloned().unwrap_or_else(||c(0));let (higher,lower)=if goal["direction"]=="max"{(g(v("interval_0"),"hi"),g(v("interval_0"),"lo"))}else{(g(v("interval_0"),"lo"),g(v("interval_0"),"hi"))};
   selection=iff(cmp("gt",coeff.clone(),c(0)),higher,iff(cmp("lt",coeff,c(0)),lower,selection));
  }if valid{Some(selection)}else{None}
 }else{None};
 let safe_guard=json!({"op":"and","items":base.values().flat_map(|x|[cmp("ge",x.clone(),c(-safe)),cmp("le",x.clone(),c(safe))]).collect::<Vec<_>>()});
 let evidence=json!({"algorithm":"source-affine interval pruning and exact single-variable endpoint elimination","derivedNecessaryInequalities":inequalities.len(),"allOriginalConstraintsAffineConjunctive":complete,"singleDecisionEndpointElimination":endpoint.is_some(),"safeSignedInputMagnitude":safe,"fallbackOutsideEnvelope":"original exhaustive source decision search","sourceOriginalObjectivesRetained":true,"domainSpecificKernelUsed":false});
 Ok(Some(Optimization{intervals,endpoint,safe_guard,evidence}))
}
