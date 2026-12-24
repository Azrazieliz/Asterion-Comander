//! Exact-rational interval reasoning over original pure numerical source.
//! A local optimization failure is not an impossibility proof. This separate
//! bounded exact-real interpretation retains uncertainty and undefined domains
//! explicitly, and does not claim IEEE binary64 execution equals real algebra.
use super::continuation;
use serde_json::{json,Value};
use num_bigint::BigInt;
use num_rational::BigRational as Q;
use num_traits::{Zero,One,Signed,ToPrimitive};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};

#[derive(Clone,Debug)]struct Interval{lo:Q,hi:Q}
impl Interval{fn point(x:Q)->Self{Self{lo:x.clone(),hi:x}}fn width(&self)->Q{&self.hi-&self.lo}fn singleton(&self)->bool{self.lo==self.hi}fn zero_included(&self)->bool{self.lo<=Q::zero()&&self.hi>=Q::zero()}fn midpoint(&self)->Q{(&self.lo+&self.hi)/Q::from_integer(2.into())}fn encode(&self)->Value{json!({"minimum":self.lo.to_string(),"maximum":self.hi.to_string()})}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Truth{True,False,Unknown}
#[derive(Clone,Debug)]enum Bound{Number(Interval),Boolean(Truth),Record(BTreeMap<String,Bound>),Array(Vec<Bound>),Atom(Value)}
#[derive(Debug)]enum Issue{AmbiguousDomain,Undefined,Unsupported(String),Resource}
type R<T>=Result<T,Issue>;
struct Budget<'a>{remaining:u64,bit_limit:u64,cancel:&'a AtomicBool}
impl Budget<'_>{fn spend(&mut self)->R<()>{if self.remaining==0||self.cancel.load(Ordering::Acquire){return Err(Issue::Resource);}self.remaining-=1;Ok(())}fn check(&self,i:Interval)->R<Interval>{if [&i.lo,&i.hi].iter().any(|q|q.numer().bits()>self.bit_limit||q.denom().bits()>self.bit_limit){Err(Issue::Resource)}else{Ok(i)}}}
fn rational(v:&Value)->R<Q>{if let Some(n)=v.as_i64(){Ok(Q::from_integer(n.into()))}else if let Some(n)=v.as_u64(){Ok(Q::from_integer(n.into()))}else if let Some(n)=v.as_f64(){Q::from_float(n).ok_or_else(||Issue::Unsupported("nonfinite numeric literal".into()))}else if let Some(s)=v.as_str(){
 if s.len()>256{return Err(Issue::Resource);}let(n,d)=s.split_once('/').unwrap_or((s,"1"));let n:BigInt=n.parse().map_err(|_|Issue::Unsupported("exact rational endpoint".into()))?;let d:BigInt=d.parse().map_err(|_|Issue::Unsupported("exact rational endpoint".into()))?;if d.is_zero(){return Err(Issue::Undefined);}Ok(Q::new(n,d))}else{Err(Issue::Unsupported("exact rational numeric input".into()))}}
fn interval(v:&Value,budget:&Budget)->R<Interval>{let i=Interval{lo:rational(&v["minimum"])?,hi:rational(&v["maximum"])?};if i.lo>i.hi{return Err(Issue::Unsupported("invalid rational interval".into()));}budget.check(i)}
fn number(v:Bound)->R<Interval>{match v{Bound::Number(x)=>Ok(x),_=>Err(Issue::Unsupported("numeric source interval expression required".into()))}}
fn boolean(v:Bound)->R<Truth>{match v{Bound::Boolean(x)=>Ok(x),_=>Err(Issue::Unsupported("boolean interval expression required".into()))}}
fn lift(v:&Value,budget:&mut Budget)->R<Bound>{budget.spend()?;Ok(match v{Value::Number(_)=>Bound::Number(budget.check(Interval::point(rational(v)?))?),Value::Bool(b)=>Bound::Boolean(if *b{Truth::True}else{Truth::False}),Value::Array(a)=>Bound::Array(a.iter().map(|x|lift(x,budget)).collect::<R<Vec<_>>>()?),Value::Object(o)=>Bound::Record(o.iter().map(|(k,x)|Ok((k.clone(),lift(x,budget)?))).collect::<R<BTreeMap<_,_>>>()?),_=>Bound::Atom(v.clone())})}
fn pointer(mut v:Bound,path:&str)->R<Bound>{if path.is_empty(){return Ok(v);}if !path.starts_with('/'){return Err(Issue::Unsupported("source pointer".into()));}
 for key in path[1..].split('/'){let k=key.replace("~1","/").replace("~0","~");v=match v{Bound::Record(mut o)=>o.remove(&k).ok_or(Issue::Undefined)?,Bound::Array(a)=>k.parse::<usize>().ok().and_then(|i|a.get(i)).cloned().ok_or(Issue::Undefined)?,_=>return Err(Issue::Undefined)};}Ok(v)}
fn add(a:&Interval,b:&Interval)->Interval{Interval{lo:&a.lo+&b.lo,hi:&a.hi+&b.hi}}
fn sub(a:&Interval,b:&Interval)->Interval{Interval{lo:&a.lo-&b.hi,hi:&a.hi-&b.lo}}
fn mul(a:&Interval,b:&Interval)->Interval{let v=[&a.lo*&b.lo,&a.lo*&b.hi,&a.hi*&b.lo,&a.hi*&b.hi];Interval{lo:v.iter().min().unwrap().clone(),hi:v.iter().max().unwrap().clone()}}
fn inverse(a:&Interval)->R<Interval>{if a.zero_included(){return Err(if a.singleton(){Issue::Undefined}else{Issue::AmbiguousDomain});}Ok(Interval{lo:a.hi.recip(),hi:a.lo.recip()})}
fn absolute(a:&Interval)->Interval{let maximum=a.lo.abs().max(a.hi.abs());Interval{lo:if a.zero_included(){Q::zero()}else{a.lo.abs().min(a.hi.abs())},hi:maximum}}
fn power(a:&Interval,b:i32,budget:&mut Budget)->R<Interval>{if b.unsigned_abs()>32{return Err(Issue::Unsupported("exact interval integer power outside admitted range".into()));}if b==0{return Ok(Interval::point(Q::one()));}
 let base=if b<0{inverse(a)?}else{a.clone()};let base=if b%2==0{absolute(&base)}else{base};
 let exponent=b.unsigned_abs()as i32;let lo=base.lo.pow(exponent);let hi=base.hi.pow(exponent);budget.spend()?;budget.check(Interval{lo,hi})}
fn relation(op:&str,a:&Interval,b:&Interval)->R<Truth>{let (yes,no)=match op{"lt"=>(a.hi<b.lo,a.lo>=b.hi),"le"=>(a.hi<=b.lo,a.lo>b.hi),"gt"=>(a.lo>b.hi,a.hi<=b.lo),"ge"=>(a.lo>=b.hi,a.hi<b.lo),"eq"=>(a.singleton()&&b.singleton()&&a.lo==b.lo,a.hi<b.lo||a.lo>b.hi),"ne"=>(a.hi<b.lo||a.lo>b.hi,a.singleton()&&b.singleton()&&a.lo==b.lo),_=>return Err(Issue::Unsupported(format!("exact interval relation {op}")))};Ok(if yes{Truth::True}else if no{Truth::False}else{Truth::Unknown})}
fn unite(a:Bound,b:Bound)->R<Bound>{Ok(match(a,b){(Bound::Number(a),Bound::Number(b))=>Bound::Number(Interval{lo:a.lo.min(b.lo),hi:a.hi.max(b.hi)}),(Bound::Boolean(a),Bound::Boolean(b))=>Bound::Boolean(if a==b{a}else{Truth::Unknown}),
 (Bound::Record(a),Bound::Record(mut b))=>{if a.len()!=b.len(){return Err(Issue::Unsupported("branch output shape varies".into()));}Bound::Record(a.into_iter().map(|(k,v)|Ok((k.clone(),unite(v,b.remove(&k).ok_or_else(||Issue::Unsupported("branch output shape varies".into()))?)?))).collect::<R<BTreeMap<_,_>>>()?)},
 (Bound::Array(a),Bound::Array(b))=>{if a.len()!=b.len(){return Err(Issue::Unsupported("branch output shape varies".into()));}Bound::Array(a.into_iter().zip(b).map(|(a,b)|unite(a,b)).collect::<R<Vec<_>>>()?)},(Bound::Atom(a),Bound::Atom(b))if a==b=>Bound::Atom(a),_=>return Err(Issue::Unsupported("branch output type varies".into()))})}
fn branch(a:R<Bound>,b:R<Bound>)->R<Bound>{match(a,b){(Ok(a),Ok(b))=>unite(a,b),(Err(Issue::Undefined),Err(Issue::Undefined))=>Err(Issue::Undefined),(Err(Issue::Resource),_)|(_,Err(Issue::Resource))=>Err(Issue::Resource),(Err(Issue::Unsupported(s)),_)|(_,Err(Issue::Unsupported(s)))=>Err(Issue::Unsupported(s)),_=>Err(Issue::AmbiguousDomain)}}
fn items<'a>(v:&'a Value,k:&str)->R<&'a Vec<Value>>{v[k].as_array().ok_or_else(||Issue::Unsupported(format!("source {k} array")))}
fn field<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().ok_or_else(||Issue::Unsupported(format!("source {k} label")))}
fn eval(node:&Value,input:&Bound,env:&BTreeMap<String,Bound>,functions:&Value,budget:&mut Budget,depth:usize)->R<Bound>{
 budget.spend()?;if depth>128{return Err(Issue::Resource);}let op=field(node,"op")?;
 let child=|x:&Value,b:&mut Budget|eval(x,input,env,functions,b,depth+1);
 match op{
 "input"=>pointer(input.clone(),field(node,"path")?),"const"=>lift(&node["value"],budget),"var"=>env.get(field(node,"name")?).cloned().ok_or_else(||Issue::Unsupported("source lexical variable".into())),
 "get"=>pointer(child(&node["value"],budget)?,field(node,"path")?),
 "record"=>Ok(Bound::Record(node["fields"].as_object().ok_or_else(||Issue::Unsupported("source record".into()))?.iter().map(|(k,x)|Ok((k.clone(),child(x,budget)?))).collect::<R<BTreeMap<_,_>>>()?)),
 "array"=>Ok(Bound::Array(items(node,"items")?.iter().map(|x|child(x,budget)).collect::<R<Vec<_>>>()?)),
 "let"=>{let mut local=env.clone();for b in items(node,"bindings")?{let value=eval(&b["value"],input,&local,functions,budget,depth+1)?;local.insert(field(b,"name")?.into(),value);}eval(&node["body"],input,&local,functions,budget,depth+1)},
 "call"=>{let f=&functions[field(node,"name")?];let params=items(f,"parameters")?;let args=items(node,"args")?;if params.len()!=args.len(){return Err(Issue::Unsupported("source callable arity".into()));}let mut local=BTreeMap::new();for(p,a)in params.iter().zip(args){local.insert(p.as_str().ok_or_else(||Issue::Unsupported("source callable parameter".into()))?.into(),child(a,budget)?);}eval(&f["body"],input,&local,functions,budget,depth+1)},
 "arithmetic"=>{let args=items(node,"args")?.iter().map(|x|number(child(x,budget)?)).collect::<R<Vec<_>>>()?;let operator=field(node,"operator")?;let unary=||args.first().filter(|_|args.len()==1).ok_or_else(||Issue::Unsupported("source unary arity".into()));let binary=||if args.len()==2{Ok((&args[0],&args[1]))}else{Err(Issue::Unsupported("source binary arity".into()))};
 let value=match operator{"add"|"mul"|"min"|"max"=>{let mut it=args.into_iter();let mut value=it.next().ok_or_else(||Issue::Unsupported("source aggregate arity".into()))?;for a in it{value=budget.check(match operator{"add"=>add(&value,&a),"mul"=>mul(&value,&a),"min"=>Interval{lo:value.lo.min(a.lo),hi:value.hi.min(a.hi)},_=>Interval{lo:value.lo.max(a.lo),hi:value.hi.max(a.hi)}})?;}value},
 "sub"=>{let(a,b)=binary()?;sub(a,b)},"div"=>{let(a,b)=binary()?;mul(a,&inverse(b)?)},"neg"=>{let a=unary()?;Interval{lo:-&a.hi,hi:-&a.lo}},"abs"=>absolute(unary()?),"pow"=>{let(a,b)=binary()?;if !b.singleton()||!b.lo.is_integer(){return Err(Issue::Unsupported("nonconstant or noninteger exact-real exponent".into()));}power(a,b.lo.to_integer().to_i32().ok_or(Issue::Resource)?,budget)?},
 _=>return Err(Issue::Unsupported(format!("no exact rational interval law for {operator}")))};Ok(Bound::Number(budget.check(value)?))},
 "compare"=>{let args=items(node,"args")?;if args.len()!=2{return Err(Issue::Unsupported("source comparison arity".into()));}let a=number(child(&args[0],budget)?)?;let b=number(child(&args[1],budget)?)?;Ok(Bound::Boolean(relation(field(node,"operator")?,&a,&b)?))},
 "not"=>Ok(Bound::Boolean(match boolean(child(&node["value"],budget)?)?{Truth::True=>Truth::False,Truth::False=>Truth::True,Truth::Unknown=>Truth::Unknown})),
 "and"|"or"=>{let mut unknown=false;for x in items(node,"items")?{let truth=match child(x,budget){Ok(v)=>boolean(v)?,Err(Issue::Undefined)if unknown=>return Err(Issue::AmbiguousDomain),Err(e)=>return Err(e)};if(op=="and"&&truth==Truth::False)||(op=="or"&&truth==Truth::True){return Ok(Bound::Boolean(truth));}unknown|=truth==Truth::Unknown;}Ok(Bound::Boolean(if unknown{Truth::Unknown}else if op=="and"{Truth::True}else{Truth::False}))},
 "if"=>{match boolean(child(&node["condition"],budget)?)?{Truth::True=>child(&node["then"],budget),Truth::False=>child(&node["else"],budget),Truth::Unknown=>{let a=child(&node["then"],budget);let b=child(&node["else"],budget);branch(a,b)}}},
 "assert"=>match boolean(child(&node["condition"],budget)?)?{Truth::True=>child(&node["value"],budget),Truth::False=>Err(Issue::Undefined),Truth::Unknown=>Err(Issue::AmbiguousDomain)},
 _=>Err(Issue::Unsupported(format!("no exact rational interval law for original operation {op}"))),
 }
}
#[derive(Clone)]struct BoxRegion{coordinates:Vec<Interval>,path:String,depth:usize}
struct Target{path:String,interval:Interval}
fn encode_region(b:&BoxRegion,names:&[String])->Value{json!({"path":b.path,"depth":b.depth,"parameterBox":names.iter().zip(&b.coordinates).map(|(k,v)|(k.clone(),v.encode())).collect::<BTreeMap<_,_>>()})}
fn source_input(b:&BoxRegion,names:&[String],fixed:&BTreeMap<String,Bound>)->Bound{let mut fields=fixed.clone();for(k,v)in names.iter().zip(&b.coordinates){fields.insert(k.clone(),Bound::Number(v.clone()));}Bound::Record(fields)}
fn evaluate_box(p:&Value,b:&BoxRegion,names:&[String],fixed:&BTreeMap<String,Bound>,targets:&[Target],budget:&mut Budget)->R<Vec<Interval>>{
 let result=eval(&p["body"],&source_input(b,names,fixed),&BTreeMap::new(),&p["functions"],budget,0)?;
 targets.iter().map(|t|number(pointer(result.clone(),&t.path)?)).collect()
}
fn classify(outputs:&[Interval],targets:&[Target])->&'static str{if outputs.iter().zip(targets).any(|(out,t)|out.hi<t.interval.lo||out.lo>t.interval.hi){"excluded-target-disjoint"}else if outputs.iter().zip(targets).all(|(out,t)|out.lo>=t.interval.lo&&out.hi<=t.interval.hi){"certified-inside-target"}else{"overlap"}}
fn explain(e:Issue)->String{match e{Issue::Undefined=>"original source undefined throughout this exact-real region".into(),Issue::AmbiguousDomain=>"original source domain unresolved over this region".into(),Issue::Resource=>"exact interval resource or cancellation boundary".into(),Issue::Unsupported(s)=>format!("unsupported original source exact-real operation: {s}")}}
fn as_error(e:Issue)->String{format!("E_SCIENCE_INTERVAL: {}",explain(e))}
pub(super) fn prove(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let p=&q["program"];crate::cognition::engineering::validate_owned_execution(p)?;let root=field(q,"sourceRoot").map_err(as_error)?;let objective=field(q,"objective").map_err(as_error)?;
 if q["interpretation"]!="exact-real-rational-source"{return Err("E_TYPE: explicitly identify exact-real interpretation rather than binary64 equivalence".into());}
 let digest=asterion_store::operative::digest("control.target-source-program",p).map_err(|e|e.to_string())?;
 if q.get("programDigest").is_some_and(|x|x!=&json!(digest)){return Err("E_INTEGRITY: exact original interval source digest".into());}
 let work=q["grant"]["intervalOperations"].as_u64().unwrap_or(100000);let bits=q["grant"]["rationalBits"].as_u64().unwrap_or(2048);let max_boxes=q["grant"]["boxes"].as_u64().unwrap_or(512);let max_depth=q["grant"]["depth"].as_u64().unwrap_or(24);
 if work==0||!(64..=4096).contains(&bits)||!(1..=2048).contains(&max_boxes)||max_depth>64{return Err("E_RESOURCE: bounded rational interval grant".into());}let mut budget=Budget{remaining:work,bit_limit:bits,cancel};
 let mut names=vec![];let mut initial=vec![];let mut seen=BTreeSet::new();for v in items(q,"parameters").map_err(as_error)?{let name=field(v,"name").map_err(as_error)?;if name.is_empty()||!seen.insert(name.to_owned()){return Err("E_TYPE: distinct exact-real model parameter keys".into());}names.push(name.into());initial.push(interval(v,&budget).map_err(as_error)?);}
 if !(1..=4).contains(&names.len()){return Err("E_RESOURCE: one to four bounded continuous model parameters".into());}
 let fixed_original=q.get("fixedInput").cloned().unwrap_or(json!({}));let fixed_fields=fixed_original.as_object().ok_or("E_TYPE: fixed original input record")?;let mut fixed=BTreeMap::new();for(k,v)in fixed_fields{if seen.contains(k){return Err("E_TYPE: fixed input overlaps varied parameter".into());}fixed.insert(k.clone(),lift(v,&mut budget).map_err(as_error)?);}
 let mut targets=vec![];let mut target_paths=BTreeSet::new();for t in items(q,"outputs").map_err(as_error)?{let path=t["path"].as_str().filter(|s|s.is_empty()||s.starts_with('/')).ok_or("E_TYPE: original model output pointer")?;if !target_paths.insert(path.to_owned()){return Err("E_TYPE: distinct target output paths".into());}targets.push(Target{path:path.into(),interval:interval(t,&budget).map_err(as_error)?});}
 if !(1..=8).contains(&targets.len()){return Err("E_RESOURCE: one to eight exact-real target output intervals".into());}
 let classify_all=q["searchMode"]=="classify";let initial_box=BoxRegion{coordinates:initial.clone(),path:"".into(),depth:0};let original=encode_region(&initial_box,&names);let widths=initial.iter().map(Interval::width).collect::<Vec<_>>();
 let mut queue=vec![initial_box];let mut terminal=vec![];let mut splits=vec![];let mut explored=0;let mut witness=None;let mut excluded=0;let mut undefined=0;let mut inside=0;let mut unresolved=0;
 while let Some(b)=queue.pop(){if explored>=max_boxes||budget.remaining==0||cancel.load(Ordering::Acquire){queue.push(b);break;}explored+=1;
  let evaluation=evaluate_box(p,&b,&names,&fixed,&targets,&mut budget);
  let mut output_bounds=Value::Null;let mut reason=match evaluation{Ok(outputs)=>{output_bounds=json!(outputs.iter().map(Interval::encode).collect::<Vec<_>>());classify(&outputs,&targets).to_owned()},Err(Issue::Undefined)=>"excluded-source-undefined".into(),Err(Issue::AmbiguousDomain)=>"domain-overlap".into(),Err(Issue::Resource)=>{queue.push(b);break;},Err(Issue::Unsupported(s))=>return Err(format!("E_SCIENCE_INTERVAL: no supported exact-real proof for {s}"))};
  if reason=="certified-inside-target"||reason=="overlap"{if witness.is_none(){let mid=BoxRegion{coordinates:b.coordinates.iter().map(|v|Interval::point(v.midpoint())).collect(),path:b.path.clone(),depth:b.depth};
   if let Ok(outputs)=evaluate_box(p,&mid,&names,&fixed,&targets,&mut budget){if classify(&outputs,&targets)=="certified-inside-target"{witness=Some((mid,outputs));}}}}
  if reason=="excluded-target-disjoint"{excluded+=1;}else if reason=="excluded-source-undefined"{undefined+=1;}else if reason=="certified-inside-target"{inside+=1;}else{
    let widest=b.coordinates.iter().enumerate().filter(|(i,x)|!x.singleton()&&!widths[*i].is_zero()).map(|(i,x)|(i,x.width()/&widths[i])).max_by(|a,b|a.1.cmp(&b.1));
    if let Some((index,_))=widest.filter(|_|b.depth<(max_depth as usize)){let middle=b.coordinates[index].midpoint();if budget.check(Interval::point(middle.clone())).is_ok(){let mut left=b.clone();let mut right=b.clone();left.coordinates[index].hi=middle.clone();right.coordinates[index].lo=middle.clone();left.depth+=1;right.depth+=1;left.path.push('0');right.path.push('1');splits.push(json!({"parentPath":b.path,"parameter":names[index],"exactSplit":middle.to_string()}));queue.push(right);queue.push(left);if witness.is_some()&&!classify_all{break;}continue;}}
    unresolved+=1;reason=format!("unresolved-{reason}");
  }
  terminal.push(json!({"region":encode_region(&b,&names),"classification":reason,"exactOutputBounds":output_bounds}));
  if witness.is_some()&&!classify_all{break;}
 }
 let mut replay=Value::Null;let witnessed=witness.is_some();if let Some((b,result))=witness{let mut original_input=fixed_original.clone();let mut representable=true;for(name,v)in names.iter().zip(&b.coordinates){if let Some(x)=v.lo.to_f64().filter(|x|x.is_finite()){original_input[name]=json!(x);}else{representable=false;}}
 let native=if representable{continuation::run(p,&original_input,&json!({"steps":q["grant"]["steps"].as_u64().unwrap_or(3000000),"memoryBytes":q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20)}),cancel).ok()}else{None};
 let native_within=native.as_ref().filter(|r|r["state"]=="completed").map(|r|targets.iter().all(|t|r["result"].pointer(&t.path).and_then(|v|rational(v).ok()).is_some_and(|x|x>=t.interval.lo&&x<=t.interval.hi)));
 replay=json!({"exactWitnessBox":encode_region(&b,&names),"exactRealWitnessOutputBounds":result.iter().map(Interval::encode).collect::<Vec<_>>(),"binary64Input":if representable{original_input}else{Value::Null},"actualNativeSourceExecution":native,"actualNativeBinary64TargetMatched":native_within,"binary64ReplayNotExactRealProof":true});}
 let complete=queue.is_empty()&&unresolved==0;let infeasible=complete&&!witnessed&&inside==0;let status=if infeasible{"exact-real-bounded-infeasible-proved"}else if witnessed{"exact-real-bounded-feasible-witness-proved"}else{"exact-real-bounded-feasibility-unresolved"};
 Ok(json!({"schema":"asterion.control.native-exact-rational-interval-proof/1","state":status,"sourceRoot":root,"originalObjective":objective,"originalModelDigest":digest,"originalModelSourcePreserved":true,"interpretation":"exact real rational arithmetic over exact integers and dyadic representation of source binary64 numeric literals; not IEEE execution equivalence","targetDefinitions":targets.iter().map(|t|json!({"path":t.path,"exactInterval":t.interval.encode()})).collect::<Vec<_>>(),"arithmetic":"exact arbitrary-precision rational interval enclosure, split by normalized relative width; no floating rounding uncertainty in exact-real proof","initialRegion":original,"splitPartition":splits,"terminalRegionCertificates":terminal,"unexploredRegions":queue.iter().map(|b|encode_region(b,&names)).collect::<Vec<_>>(),"exploredRegionCount":explored,"excludedTargetRegionCount":excluded,"excludedUndefinedRegionCount":undefined,"certifiedEntireRegionCount":inside,"unresolvedTerminalRegionCount":unresolved,"exactRealWholeDomainClassified":complete,"exactRealBoundedInfeasibilityProved":infeasible,"exactRealFeasibleWitnessProved":witnessed,"witness":replay,"actualIntervalOperations":work-budget.remaining,"intervalOperationGrant":work,"physicalExperimentExecuted":false,"binary64GlobalProofClaimed":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
}
