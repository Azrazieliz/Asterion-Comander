//! Invent dynamic state algorithms from an exact unfamiliar executable's
//! observable record traces. Infer state/event roles, then enumerate typed
//! expressions and predicates by semantic behavior; synthesize simultaneous
//! register updates and branches for each observed action kind. Active
//! new-value counterexamples refine the actual closed emitted algorithm.
use super::{analysis,digest,program,resident_bytes};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn ptr(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}fn unptr(s:&str)->String{s.replace("~1","/").replace("~0","~")}
fn c(v:Value)->Value{json!({"op":"const","value":v})}fn v(n:&str)->Value{json!({"op":"var","name":n})}
fn g(base:Value,k:&str)->Value{json!({"op":"get","value":base,"path":format!("/{}",ptr(k))})}
fn cmp(op:&str,a:Value,b:Value)->Value{json!({"op":"compare","operator":op,"args":[a,b]})}
fn iff(g:Value,a:Value,b:Value)->Value{json!({"op":"if","condition":g,"then":a,"else":b})}
#[derive(Clone,Copy,Debug,Eq,PartialEq,Ord,PartialOrd)]enum Kind{Int,Bool,Text}
fn kind(v:&Value)->Option<Kind>{if v.as_i64().is_some(){Some(Kind::Int)}else if v.is_boolean(){Some(Kind::Bool)}else if v.is_string(){Some(Kind::Text)}else{None}}
fn fields(x:&Value)->Option<BTreeMap<String,Kind>>{let m=x.as_object()?;if m.is_empty()||m.len()>20{return None;}m.iter().map(|(k,v)|kind(v).map(|t|(k.clone(),t))).collect()}
fn paths(x:&Value,p:&str,arrays:&mut BTreeSet<String>,records:&mut BTreeSet<String>){match x{Value::Array(_)=>{arrays.insert(p.into());},Value::Object(m)=>{if fields(x).is_some(){records.insert(p.into());}for(k,v)in m{paths(v,&format!("{p}/{}",ptr(k)),arrays,records);}},_=>{}}}
fn set(x:&mut Value,path:&str,v:Value)->Result<(),String>{*x.pointer_mut(path).ok_or("E_EVIDENCE: original transducer input path absent")?=v;Ok(())}
fn trace<'a>(output:&'a Value,path:&str)->Option<&'a Vec<Value>>{let mut node=output;for key in path.trim_start_matches('/').split('/').filter(|_|!path.is_empty()){if node.as_object()?.len()!=1{return None;}node=node.get(unptr(key))?;}node.as_array()}
fn wrap(trace:Value,path:&str)->Value{path.trim_start_matches('/').split('/').filter(|_|!path.is_empty()).rev().fold(trace,|x,k|json!(BTreeMap::from([(unptr(k),x)])))}
#[derive(Clone)]struct Interface{event_path:String,initial_path:String,trace_path:String,event_types:BTreeMap<String,Kind>,state_types:BTreeMap<String,Kind>,discriminator:String,kinds:Vec<String>,baseline:Value}
fn infer(rows:&[Value])->Result<Interface,String>{
 if !(2..=64).contains(&rows.len()){return Err("E_EVIDENCE: original transducer observations".into());}
 let mut arrays=BTreeSet::new();let mut records=BTreeSet::new();paths(&rows[0]["input"],"",&mut arrays,&mut records);let mut output_paths=BTreeSet::new();paths(&rows[0]["expected"],"",&mut output_paths,&mut BTreeSet::new());let mut fits=vec![];
 for ep in arrays{if ep.is_empty(){continue;}let events=rows.iter().flat_map(|r|r["input"].pointer(&ep).and_then(Value::as_array).into_iter().flatten()).collect::<Vec<_>>();let Some(et)=events.first().and_then(|v|fields(v))else{continue;};if events.len()<4||events.iter().any(|e|fields(e).as_ref()!=Some(&et)){continue;}
  let discriminators=et.iter().filter(|(k,t)|**t==Kind::Text&&events.iter().filter_map(|e|e[k.as_str()].as_str()).collect::<BTreeSet<_>>().len()>=2).map(|(k,_)|k.clone()).collect::<Vec<_>>();
  let semantic=discriminators.iter().filter(|k|matches!(k.as_str(),"kind"|"type"|"action"|"event"|"operation")).cloned().collect::<Vec<_>>();
  let discriminator=if semantic.len()==1{semantic[0].clone()}else if discriminators.len()==1{discriminators[0].clone()}else{continue;};let kinds=events.iter().map(|e|e[&discriminator].as_str().unwrap().to_owned()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();if kinds.len()>12{continue;}
  for op in &output_paths{let observed=rows.iter().flat_map(|r|trace(&r["expected"],op).into_iter().flatten()).collect::<Vec<_>>();let Some(st)=observed.first().and_then(|v|fields(v))else{continue;};
   if observed.iter().any(|r|fields(r).as_ref()!=Some(&st))||rows.iter().any(|r|trace(&r["expected"],op).zip(r["input"].pointer(&ep).and_then(Value::as_array)).is_none_or(|(a,b)|a.len()!=b.len())){continue;}
   for ip in &records{if ip.is_empty()||rows.iter().any(|r|r["input"].pointer(ip).and_then(fields).as_ref()!=Some(&st)){continue;}
    let mut baseline=rows[0]["input"].clone();if set(&mut baseline,&ep,json!([])).is_err()||set(&mut baseline,ip,json!({})).is_err(){continue;}
    if rows.iter().any(|r|{let mut input=r["input"].clone();set(&mut input,&ep,json!([])).is_err()||set(&mut input,ip,json!({})).is_err()||input!=baseline}){continue;}
    // This profile requires the two original parameter records as the entire
    // mutable logical input, avoiding silent assumptions about hidden context.
    let mut unused=baseline.clone();if let (Some(a),Some(b))=(ep.strip_prefix('/'),ip.strip_prefix('/')){if !a.contains('/')&&!b.contains('/'){let Some(m)=unused.as_object_mut()else{continue;};m.remove(a);m.remove(b);if !m.is_empty(){continue;}}else{continue;}}
    fits.push(Interface{event_path:ep.clone(),initial_path:ip.clone(),trace_path:op.clone(),event_types:et.clone(),state_types:st.clone(),discriminator:discriminator.clone(),kinds:kinds.clone(),baseline});
   }
  }
 }
 if fits.len()!=1{return Err("E_EVIDENCE: unique observable initial state, event records and complete output state trace not established".into());}Ok(fits.remove(0))
}
#[derive(Clone)]struct Sample{prior:Value,event:Value,next:Value}
fn collect(interface:&Interface,input:&Value,output:&Value,rows:&mut BTreeMap<String,Vec<Sample>>)->Result<(),String>{
 let mut prior=input.pointer(&interface.initial_path).ok_or("E_EVIDENCE: original initial register record")?.clone();
 let events=input.pointer(&interface.event_path).and_then(Value::as_array).ok_or("E_TYPE: original event sequence")?;
 let next=trace(output,&interface.trace_path).ok_or("E_TYPE: original state trace")?;
 if events.len()!=next.len(){return Err("E_EVIDENCE: original trace length differs from event extent".into());}
 for (event,after)in events.iter().zip(next){if fields(event).as_ref()!=Some(&interface.event_types)||fields(after).as_ref()!=Some(&interface.state_types){return Err("E_TYPE: original state/event schema changed".into());}
  let mode=event[&interface.discriminator].as_str().ok_or("E_TYPE: original action discriminator")?;let samples=rows.get_mut(mode).ok_or("E_EVIDENCE: original action category outside admitted vocabulary")?;
  if let Some(old)=samples.iter().find(|r|r.prior==prior&&r.event==*event){if old.next!=*after{return Err("E_EVIDENCE: observable registers are insufficient to determine original transition".into());}}
  else{if samples.len()>=1024{return Err("E_RESOURCE: per-action symbolic observation limit".into());}samples.push(Sample{prior:prior.clone(),event:event.clone(),next:after.clone()});}prior=after.clone();
 }Ok(())
}
#[derive(Clone)]struct Term{ir:Value,values:Vec<Value>,cost:usize,kind:Kind}
fn signature(values:&[Value])->String{serde_json::to_string(values).unwrap()}
fn add_term(pool:&mut Vec<Term>,seen:&mut BTreeSet<String>,term:Term,limit:usize){let key=format!("{:?}:{}",term.kind,signature(&term.values));if pool.len()<limit&&seen.insert(key){pool.push(term);}}
fn numeric(op:&str,a:&Term,b:&Term)->Option<Term>{
 let values=a.values.iter().zip(&b.values).map(|(x,y)|{let a=x.as_i64()?;let b=y.as_i64()?;Some(json!(match op{"add"=>a.checked_add(b)?,"sub"=>a.checked_sub(b)?,"mul"=>a.checked_mul(b)?,"div"=>a.checked_div(b)?,"rem"=>i64::try_from((a as i128).checked_rem_euclid(b as i128)?).ok()?,_=>return None}))}).collect::<Option<Vec<_>>>()?;
 Some(Term{ir:json!({"op":"integer","operator":op,"args":[a.ir,b.ir]}),values,cost:a.cost+b.cost+1,kind:Kind::Int})
}
fn predicate(op:&str,a:&Term,b:&Term)->Option<Term>{
 let values=a.values.iter().zip(&b.values).map(|(x,y)|Some(json!(match op{"eq"=>x==y,"ne"=>x!=y,"lt"=>x.as_i64()?<y.as_i64()?,"le"=>x.as_i64()?<=y.as_i64()?,"gt"=>x.as_i64()?>y.as_i64()?,"ge"=>x.as_i64()?>=y.as_i64()?,_=>return None}))).collect::<Option<Vec<_>>>()?;
 Some(Term{ir:cmp(op,a.ir.clone(),b.ir.clone()),values,cost:a.cost+b.cost+1,kind:Kind::Bool})
}
fn logical(op:&str,a:&Term,b:&Term)->Option<Term>{let values=a.values.iter().zip(&b.values).map(|(x,y)|Some(json!(if op=="and"{x.as_bool()?&&y.as_bool()?}else{x.as_bool()?||y.as_bool()?}))).collect::<Option<Vec<_>>>()?;Some(Term{ir:json!({"op":op,"items":[a.ir,b.ir]}),values,cost:a.cost+b.cost+1,kind:Kind::Bool})}
fn terminals(interface:&Interface,samples:&[Sample])->Vec<Term>{
 let mut pool=vec![];let mut seen=BTreeSet::new();
 for (name,t)in &interface.state_types{add_term(&mut pool,&mut seen,Term{ir:g(v("prior"),name),values:samples.iter().map(|r|r.prior[name].clone()).collect(),cost:1,kind:*t},4096);}
 for (name,t)in &interface.event_types{add_term(&mut pool,&mut seen,Term{ir:g(v("event"),name),values:samples.iter().map(|r|r.event[name].clone()).collect(),cost:1,kind:*t},4096);}
 let mut constants=BTreeSet::from(["-1".to_owned(),"0".to_owned(),"1".to_owned(),"true".to_owned(),"false".to_owned()]);let mut frequency=BTreeMap::<i64,usize>::new();
 for sample in samples{for(k,t)in &interface.state_types{match t{Kind::Int=>{if let Some(delta)=sample.next[k].as_i64().unwrap().checked_sub(sample.prior[k].as_i64().unwrap()){if delta.unsigned_abs()<=10000{*frequency.entry(delta).or_default()+=1;}}},Kind::Text=>{constants.insert(sample.next[k].to_string());},_=>{}}}}
 let mut deltas=frequency.into_iter().filter(|(_,count)|*count>=2).collect::<Vec<_>>();deltas.sort_by_key(|(n,count)|(std::cmp::Reverse(*count),n.unsigned_abs()));for(n,_)in deltas.into_iter().take(6){constants.insert(n.to_string());}
 for literal in constants.into_iter().take(64){if let Ok(value)=serde_json::from_str::<Value>(&literal){if let Some(t)=kind(&value){add_term(&mut pool,&mut seen,Term{ir:c(value.clone()),values:vec![value;samples.len()],cost:1,kind:t},4096);}}}
 pool
}
fn pools(interface:&Interface,samples:&[Sample])->Result<(Vec<Term>,Vec<Term>),String>{
 let mut all=terminals(interface,samples);let mut seen=all.iter().map(|t|format!("{:?}:{}",t.kind,signature(&t.values))).collect::<BTreeSet<_>>();
 // Bottom-up typed expression enumeration with semantic observational
 // deduplication. No expected source expression or transition formula is read.
 for cost in [3usize,5]{let mut new=vec![];let mut local_seen=BTreeSet::new();
  'numeric:for (i,a)in all.iter().enumerate(){if a.kind!=Kind::Int{continue;}for (j,b)in all.iter().enumerate(){if b.kind!=Kind::Int||a.cost+b.cost+1!=cost{continue;}for op in ["add","sub","mul","div","rem"]{if matches!(op,"add"|"mul")&&i>j{continue;}if let Some(term)=numeric(op,a,b){let key=format!("{:?}:{}",term.kind,signature(&term.values));if !seen.contains(&key)&&local_seen.insert(key){new.push(term);if new.len()>=1600{break 'numeric;}}}}}}
  for term in new{add_term(&mut all,&mut seen,term,3200);}
 }
 let mut preds=all.iter().filter(|t|t.kind==Kind::Bool).cloned().collect::<Vec<_>>();let mut pseen=preds.iter().map(|t|signature(&t.values)).collect::<BTreeSet<_>>();
 for cost in [3usize,5]{'conditions:for (i,a)in all.iter().enumerate(){if a.cost>3{continue;}for(j,b)in all.iter().enumerate(){if a.kind!=b.kind||b.cost>3||a.cost+b.cost+1!=cost{continue;}let ops=if a.kind==Kind::Int{&["eq","ne","lt","le","gt","ge"][..]}else{&["eq","ne"][..]};
   for op in ops{if matches!(*op,"eq"|"ne")&&i>j{continue;}if let Some(p)=predicate(op,a,b){let key=signature(&p.values);if pseen.insert(key){preds.push(p);if preds.len()>=1600{break 'conditions;}}}}
  }}}
 let primitive=preds.iter().filter(|p|p.cost<=3).take(100).cloned().collect::<Vec<_>>();
 'logical:for (i,a)in primitive.iter().enumerate(){for b in primitive.iter().skip(i){for op in ["and","or"]{if let Some(p)=logical(op,a,b){if pseen.insert(signature(&p.values)){preds.push(p);if preds.len()>=2200{break 'logical;}}}}}}
 for term in &preds{add_term(&mut all,&mut seen,term.clone(),5500);}
 all.sort_by_key(|a|a.cost);preds.sort_by_key(|a|a.cost);Ok((all,preds))
}
fn mask(values:&[Value],test:impl Fn(usize,&Value)->bool)->Vec<u64>{let mut bits=vec![0u64;(values.len()+63)/64];for(i,v)in values.iter().enumerate(){if test(i,v){bits[i/64]|=1u64<<(i%64);}}bits}
fn covered(mismatch:&[u64],area:&[u64])->bool{mismatch.iter().zip(area).all(|(m,a)|m&a==0)}
fn intersect(a:&[u64],b:&[u64],invert:bool)->Vec<u64>{a.iter().zip(b).map(|(a,b)|a&if invert{!b}else{*b}).collect()}
fn solve_field(target:&[Value],target_kind:Kind,pool:&[Term],predicates:&[Term])->Option<Term>{
 let choices=pool.iter().filter(|t|t.kind==target_kind).map(|x|(x,mask(&x.values,|i,v|*v!=target[i]))).collect::<Vec<_>>();
 if let Some((term,_))=choices.iter().find(|(_,m)|m.iter().all(|n|*n==0)){return Some((*term).clone());}
 let total=mask(target,|_,_|true);let mut best=None::<Term>;
 if target_kind==Kind::Bool{
  // Goal-guided predicate discovery is not truncated by the general pool.
  // Search actual numeric comparisons involving low-cost computed quantities,
  // then compound discriminators over original observable transition samples.
  let nums=pool.iter().filter(|t|t.kind==Kind::Int&&t.cost<=3).collect::<Vec<_>>();
  for a in &nums{for b in &nums{if a.cost+b.cost>4{continue;}for op in ["eq","ne","lt","le","gt","ge"]{
   if best.as_ref().is_some_and(|x|a.cost+b.cost+1>=x.cost){continue;}
   if let Some(p)=predicate(op,a,b).filter(|p|p.values==target){best=Some(p);}
  }}}
  let desired=mask(target,|_,v|v==&json!(true));let primitive=predicates.iter().filter(|p|p.cost<=3).map(|p|(p,mask(&p.values,|_,v|v==&json!(true)))).collect::<Vec<_>>();
  for(i,(a,ma))in primitive.iter().enumerate(){for(b,mb)in primitive.iter().skip(i){let cost=a.cost+b.cost+1;if best.as_ref().is_some_and(|x|cost>=x.cost){continue;}
   for op in ["and","or"]{if ma.iter().zip(mb).zip(&desired).all(|((a,b),d)|if op=="and"{a&b==*d}else{a|b==*d}){best=logical(op,a,b);}}
  }}
 }
 if target_kind==Kind::Int{
  // Discover extremal expressions directly from the two observed value
  // alternatives; no task-specific peak/minimum algorithm is supplied.
  let small=choices.iter().filter(|(t,_)|t.cost<=3).collect::<Vec<_>>();
  for(i,(a,ma))in small.iter().enumerate(){for(b,mb)in small.iter().skip(i){if ma.iter().zip(mb).any(|(x,y)|x&y!=0){continue;}
   let cost=2*(a.cost+b.cost)+2;if best.as_ref().is_some_and(|x|cost>=x.cost){continue;}
   for op in ["lt","gt"]{let values=a.values.iter().zip(&b.values).map(|(x,y)|if (op=="lt"&&x.as_i64().unwrap()<y.as_i64().unwrap())||(op=="gt"&&x.as_i64().unwrap()>y.as_i64().unwrap()){x.clone()}else{y.clone()}).collect::<Vec<_>>();
    if values==target{best=Some(Term{ir:iff(cmp(op,a.ir.clone(),b.ir.clone()),a.ir.clone(),b.ir.clone()),values,cost,kind:Kind::Int});}
   }
  }}
 }
 for condition in predicates{let yes=intersect(&total,&mask(&condition.values,|_,v|v==&json!(true)),false);let no=intersect(&total,&yes,true);if yes.iter().all(|v|*v==0)||no.iter().all(|v|*v==0){continue;}
  if best.as_ref().is_some_and(|x|condition.cost+3>x.cost){continue;}
  let a=choices.iter().find(|(_,m)|covered(m,&yes)).map(|(t,_)|*t);let b=choices.iter().find(|(_,m)|covered(m,&no)).map(|(t,_)|*t);
  if let (Some(a),Some(b))=(a,b){let cost=condition.cost+a.cost+b.cost+1;if best.as_ref().is_none_or(|x|cost<x.cost){best=Some(Term{ir:iff(condition.ir.clone(),a.ir.clone(),b.ir.clone()),values:target.to_vec(),cost,kind:target_kind});}}
 }
 best
}
fn synthesize(interface:&Interface,samples:&BTreeMap<String,Vec<Sample>>,cancel:&AtomicBool)->Result<(Value,Value),String>{
 let mut modes=BTreeMap::new();let mut receipt=vec![];
 for (mode,rows)in samples{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: symbolic register invention".into());}if rows.len()<4{return Err(format!("E_EVIDENCE: too few transitions for action {mode}"));}let(mut pool,mut predicates)=pools(interface,rows)?;let mut updates=BTreeMap::new();
  // Boolean registers constrain other simultaneous updates. Reuse an
  // independently synthesized condition across numeric/text branches,
  // rather than rediscovering the same behavioral discriminator by chance.
  let mut order=interface.state_types.iter().collect::<Vec<_>>();order.sort_by_key(|(_,t)|**t!=Kind::Bool);
  for (field,t)in order{let target=rows.iter().map(|r|r.next[field].clone()).collect::<Vec<_>>();let found=solve_field(&target,*t,&pool,&predicates).ok_or_else(||format!("E_SYNTHESIS: no bounded typed register expression for {mode}.{field} ({} terms, {} predicates)",pool.len(),predicates.len()))?;
   if *t==Kind::Bool&&!predicates.iter().any(|p|p.values==found.values){predicates.push(found.clone());predicates.sort_by_key(|p|p.cost);pool.push(found.clone());pool.sort_by_key(|p|p.cost);}
   updates.insert(field.clone(),found.ir.clone());receipt.push(json!({"action":mode,"register":field,"expression":found.ir,"expressionCost":found.cost,"observedTransitions":rows.len(),"enumeratedTerms":pool.len(),"enumeratedPredicates":predicates.len()}));
  }modes.insert(mode.clone(),json!({"op":"record","fields":updates}));
 }
 let mut step=c(Value::Null);for (mode,expr)in modes.iter().rev(){step=iff(cmp("eq",g(v("event"),&interface.discriminator),c(json!(mode))),expr.clone(),step);}
 let supported=json!({"op":"or","items":interface.kinds.iter().map(|mode|cmp("eq",g(v("event"),&interface.discriminator),c(json!(mode)))).collect::<Vec<_>>()});
 let step=json!({"op":"assert","condition":supported,"code":"E_UNOBSERVED_ACTION_KIND","value":step});
 let body=json!({"op":"let","bindings":[{"name":"prior","value":g(v("acc"),"state")},{"name":"next","value":step}],"body":{"op":"record","fields":{"state":v("next"),"trace":{"op":"concat","args":[g(v("acc"),"trace"),{"op":"array","items":[v("next")]}]}}}});
 let folded=json!({"op":"fold","value":{"op":"input","path":interface.event_path},"initial":{"op":"record","fields":{"state":{"op":"input","path":interface.initial_path},"trace":c(json!([]))}},"itemName":"event","indexName":"event_index","accumulatorName":"acc","body":body});
 let mut output=g(folded,"trace");for key in interface.trace_path.trim_start_matches('/').split('/').filter(|_|!interface.trace_path.is_empty()).rev(){output=json!({"op":"record","fields":BTreeMap::from([(unptr(key),output)])});}
 let p=program(output,&BTreeMap::new());analysis::pure_closed(&p)?;Ok((p,json!(receipt)))
}
fn random(seed:&mut u64)->u64{*seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);*seed>>32}
fn mutate(record:&Value,types:&BTreeMap<String,Kind>,seed:&mut u64,skip:Option<&str>,magnitude:i64)->Value{
 let mut result=record.clone();for(k,t)in types{if skip==Some(k.as_str()){continue;}let choice=random(seed)%5;match t{
  Kind::Int if choice!=0=>{let original=record[k].as_i64().unwrap_or(0);let signed=(random(seed)%(magnitude as u64*2+1))as i64-magnitude;result[k]=json!(match choice{1=>0,2=>original.saturating_add(if signed<0{-1}else{1}),3=>signed,_=>original.saturating_add(signed)});},
  Kind::Bool if choice==1=>result[k]=json!(!record[k].as_bool().unwrap_or(false)),_=>{}
 }}result
}
fn generated(interface:&Interface,observations:&[Value],seed:u64,length:usize,magnitude:i64)->Result<Value,String>{
 let mut random_seed=seed;let mut templates=BTreeMap::<String,Vec<Value>>::new();for row in observations{for event in row["input"].pointer(&interface.event_path).and_then(Value::as_array).into_iter().flatten(){let mode=event[&interface.discriminator].as_str().unwrap();templates.entry(mode.into()).or_default().push(event.clone());}}
 let original=&observations[random(&mut random_seed)as usize%observations.len()]["input"];let initial=mutate(original.pointer(&interface.initial_path).unwrap(),&interface.state_types,&mut random_seed,None,magnitude);
 let mut events=vec![];for i in 0..length{let mode=if i<interface.kinds.len(){&interface.kinds[i]}else{&interface.kinds[random(&mut random_seed)as usize%interface.kinds.len()]};let rows=templates.get(mode).ok_or("E_EVIDENCE: original event category template")?;let template=&rows[random(&mut random_seed)as usize%rows.len()];events.push(mutate(template,&interface.event_types,&mut random_seed,Some(&interface.discriminator),magnitude));}
 let mut input=interface.baseline.clone();set(&mut input,&interface.event_path,json!(events))?;set(&mut input,&interface.initial_path,initial)?;Ok(input)
}
fn run_source(program:&Value,input:&Value,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let result=crate::cognition::continuation::run(program,input,grant,cancel)?;
 if result["state"]!="completed"{return Err(format!("E_EVIDENCE: executable source failed on an actively generated symbolic observation: {}",result["state"]));}Ok(result["result"].clone())
}
fn python(p:&Value,base:&Value)->Result<String,String>{
 let params=base.as_object().ok_or("E_TYPE: source original parameters")?.keys().cloned().collect::<Vec<_>>();if params.iter().any(|k|k.is_empty()||!k.bytes().next().is_some_and(|c|c.is_ascii_alphabetic()||c==b'_')||!k.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_')){return Err("E_TYPE: source parameter requires a language binding".into());}
 let (expr,prelude)=super::python_backend::compile("",&json!({"parameters":params}),p)?;let mut arg="_source_input".to_owned();while params.contains(&arg){arg.push('_');}
 let assignment=params.iter().map(|k|format!("    {k} = {arg}.get({})\n",serde_json::to_string(k).unwrap())).collect::<String>();Ok(format!("{prelude}\ndef solve({arg}):\n{assignment}    return {expr}\n"))
}
pub(super) fn construct(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let objective=q["objective"].as_str().ok_or("E_TYPE: symbolic algorithm objective")?;let root=q["sourceRoot"].as_str().ok_or("E_TYPE: symbolic source provenance")?;
 let source=&q["sourceProgram"];analysis::pure_closed(source)?;let source_pin=digest("control.target-source-program",source)?;if q.get("sourceProgramDigest").is_some()&&q["sourceProgramDigest"]!=source_pin{return Err("E_EVIDENCE: original source executable changed".into());}
 let original=q["observations"].as_array().ok_or("E_EVIDENCE: source register traces")?;let interface=infer(original)?;let mut grant=q["grant"].clone();let memory=grant["memoryBytes"].as_u64().unwrap_or(128<<20);
 let available=memory.checked_sub(resident_bytes(q)?.saturating_mul(2)).filter(|n|*n>=64<<20).ok_or("E_RESOURCE: symbolic expression frontier memory")?;grant["memoryBytes"]=json!(available);
 let mut rows=interface.kinds.iter().map(|k|(k.clone(),Vec::<Sample>::new())).collect::<BTreeMap<_,_>>();let mut queries=0usize;
 for sample in original{let actual=run_source(source,&sample["input"],&grant,cancel)?;queries+=1;if actual!=sample["expected"]{return Err("E_EVIDENCE: original external observation contradicts actual source".into());}collect(&interface,&sample["input"],&actual,&mut rows)?;}
 // Active training generates fresh event payloads and initial register values
 // rather than consuming a pre-authored collection of target algorithm answers.
 let training=q["trainingTraces"].as_u64().unwrap_or(10).clamp(6,32)as usize;let holdout=q["validationTraces"].as_u64().unwrap_or(16).clamp(8,48)as usize;
 for i in 0..training{let input=generated(&interface,original,0x243f6a8885a308d3u64.wrapping_add(i as u64*104729),12+i%9,8)?;let actual=run_source(source,&input,&grant,cancel)?;queries+=1;collect(&interface,&input,&actual,&mut rows)?;}
 let mut final_candidate=None;let mut counterexamples=vec![];
 for round in 0..6{let (p,updates)=synthesize(&interface,&rows,cancel)?;let mut validation=vec![];let mut refined=false;
  for i in 0..holdout{let input=generated(&interface,original,0x13198a2e03707344u64.wrapping_add((round*holdout+i)as u64*1299709),20+i%17,25+round as i64*5)?;let expected=run_source(source,&input,&grant,cancel)?;queries+=1;let actual=crate::cognition::continuation::run(&p,&input,&grant,cancel)?;
   if actual["state"]!="completed"||actual["result"]!=expected{
    let first=actual["result"].as_array().zip(expected.as_array()).and_then(|(a,b)|a.iter().zip(b).position(|(a,b)|a!=b));
    counterexamples.push(json!({"input":input,"firstDivergence":first,"source":expected,"candidate":actual["result"],"nativeState":actual["state"]}));collect(&interface,&input,&expected,&mut rows)?;refined=true;break;
   }validation.push(json!({"input":input,"expected":expected,"actual":actual["result"],"matched":true,"independentlyAuthored":false,"origin":"actively generated new-value source trace"}));
  }
  if !refined{final_candidate=Some((p,updates,validation));break;}
 }
 let (p,updates,validation)=final_candidate.ok_or("E_EVIDENCE: symbolic transducer counterexamples unresolved")?;let pin=digest("control.target-source-program",&p)?;
 let mut files=vec![];let py=python(&p,&interface.baseline)?;files.push(json!({"path":"source_program.py","source":py,"sha256":asterion_store::persistence::hash(py.as_bytes()),"language":"python"}));
 for language in ["java","javascript"]{let emitted=super::source_backends::emit(&json!({"program":p,"language":language}))?;files.extend(emitted["generatedFiles"].as_array().unwrap().iter().cloned().map(|mut f|{f["language"]=json!(language);f}));}
 let source=serde_json::to_string_pretty(&updates).map_err(|e|e.to_string())?;files.push(json!({"path":"inferred-register-updates.json","source":source,"sha256":asterion_store::persistence::hash(source.as_bytes()),"language":"json"}));
 let contract=json!({"schema":"asterion.control.symbolic-transducer-contract/1","complete":true,"sourceProgramDigest":source_pin,"originalStatePath":interface.initial_path,"originalEventPath":interface.event_path,"originalTracePath":interface.trace_path,"actionDiscriminator":interface.discriminator,"actionVocabulary":interface.kinds,"stateFields":interface.state_types.keys().collect::<Vec<_>>(),"eventFields":interface.event_types.keys().collect::<Vec<_>>(),"sourceBehaviorProfile":"observable state suffices for deterministic action updates; dynamically valued scalar registers and finite action categories","publicationAuthorized":false,"externalEffectsAuthorized":false});
 let result=json!({"schema":"asterion.control.native-symbolic-transducer/1","state":"native-symbolic-transducer-source-proposed","originalObjective":objective,"sourceRoot":root,"contract":contract,"sourceProgramDigest":source_pin,"mechanismDigest":pin,"program":p,"complete":true,"objectiveComplete":false,"inferredRegisterUpdates":updates,"prospectiveEvaluation":validation,"generatedFiles":files,"sourceBehaviorQueries":queries,"activeTrainingTraceCount":training,"counterexamples":counterexamples,"observedTransitionsByAction":rows.iter().map(|(k,r)|(k.clone(),r.len())).collect::<BTreeMap<_,_>>(),"originalSourceTransitionExpressionsReadForInvention":false,"constantOutputReplayUsed":false,"unboundedEquivalenceProven":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 if resident_bytes(&result)?.saturating_mul(2)>available{return Err("E_RESOURCE: symbolic transducer result retention".into());}Ok(result)
}
