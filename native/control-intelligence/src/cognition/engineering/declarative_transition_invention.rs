//! Construct stateful decision algorithms from original declarative constraints,
//! objective order and postconditions. A generic finite decision-space compiler
//! generates the exact state transition program; a separate declarative oracle
//! evaluates the original semantics and designs prospective boundary traces.
use super::{analysis,digest,program,resident_bytes};
use serde::{Deserialize,Serialize};use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(tag="kind",rename_all="camelCase")]
enum Number{Literal{value:i64},Field{name:String},Arithmetic{op:String,left:Box<Number>,right:Box<Number>}}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(tag="kind",rename_all="camelCase")]
enum Predicate{Comparison{op:String,left:Number,right:Number},All{items:Vec<Predicate>},Any{items:Vec<Predicate>},Not{value:Box<Predicate>}}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Decision{name:String,min:i64,max:i64}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Goal{direction:String,expression:Number}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Spec{state:Vec<String>,event:Vec<String>,decisions:Vec<Decision>,constraints:Vec<Predicate>,objectives:Vec<Goal>,updates:BTreeMap<String,Number>}
fn ident(s:&str)->bool{!s.is_empty()&&s.len()<=40&&s.bytes().next().is_some_and(|c|c.is_ascii_alphabetic())&&s.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_')}
fn tokenize(text:&str)->Vec<String>{let mut out=vec![];let mut w=String::new();for c in text.chars(){if c.is_alphanumeric()||c=='_'{w.extend(c.to_lowercase());}else{if !w.is_empty(){out.push(std::mem::take(&mut w));}if matches!(c,'('|')'|'+'|'-'|'*'|'<'|'>'|'='|'!'){out.push(c.to_string());}}}if !w.is_empty(){out.push(w);}out}
struct Parser<'a>{tokens:&'a[String],at:usize}
impl<'a> Parser<'a>{
 fn peek(&self)->&str{self.tokens.get(self.at).map(String::as_str).unwrap_or("")}
 fn take(&mut self,pattern:&[&str])->bool{if self.tokens.get(self.at..self.at+pattern.len()).is_some_and(|w|w.iter().zip(pattern).all(|(a,b)|a==b)){self.at+=pattern.len();true}else{false}}
 fn primary(&mut self)->Option<Number>{
  while self.take(&["the"]){}
  if self.take(&["("]){let n=self.sum()?;if !self.take(&[")"]){return None;}return Some(n);}
  if self.take(&["-"])||self.take(&["negative"]){return Some(Number::Arithmetic{op:"sub".into(),left:Box::new(Number::Literal{value:0}),right:Box::new(self.primary()?)});}
  let t=self.peek().to_owned();if t.is_empty()||matches!(t.as_str(),"and"|"or"|"is"|"at"|"than"|"to"|"equal"|"plus"|"minus"|"times"|"greater"|"less"|")"){return None;}self.at+=1;
  if let Ok(value)=t.parse(){Some(Number::Literal{value})}else if matches!(t.as_str(),"zero"|"one"){Some(Number::Literal{value:if t=="zero"{0}else{1}})}else if ident(&t){Some(Number::Field{name:t})}else{None}
 }
 fn product(&mut self)->Option<Number>{let mut x=self.primary()?;while self.take(&["*"])||self.take(&["times"])||self.take(&["multiplied","by"]){x=Number::Arithmetic{op:"mul".into(),left:Box::new(x),right:Box::new(self.primary()?)}}Some(x)}
 fn sum(&mut self)->Option<Number>{let mut x=self.product()?;loop{let op=if self.take(&["+"])||self.take(&["plus"]){"add"}else if self.take(&["-"])||self.take(&["minus"]){"sub"}else{break};x=Number::Arithmetic{op:op.into(),left:Box::new(x),right:Box::new(self.product()?)}}Some(x)}
 fn comparison(&mut self)->Option<Predicate>{let left=self.sum()?;self.take(&["is"]);if self.take(&["nonnegative"])||self.take(&["not","negative"]){return Some(Predicate::Comparison{op:"ge".into(),left,right:Number::Literal{value:0}});}
  let ops:Vec<(&[&str],&str)>=vec![(&["greater","than","or","equal","to"],"ge"),(&["less","than","or","equal","to"],"le"),(&["not","equal","to"],"ne"),(&["does","not","exceed"],"le"),(&["at","least"],"ge"),(&["at","most"],"le"),(&["greater","than"],"gt"),(&["less","than"],"lt"),(&["equal","to"],"eq"),(&["equals"],"eq"),(&["<","="],"le"),(&[">","="],"ge"),(&["!","="],"ne"),(&["=","="],"eq"),(&["<"],"lt"),(&[">"],"gt"),(&["="],"eq")];
  let op=ops.iter().find(|(w,_)|self.take(w)).map(|(_,op)|*op)?;Some(Predicate::Comparison{op:op.into(),left,right:self.sum()?})}
 fn atom(&mut self)->Option<Predicate>{if self.take(&["not"]){return Some(Predicate::Not{value:Box::new(self.atom()?)});}let at=self.at;if self.take(&["("]){if let Some(p)=self.any(){if self.take(&[")"]){return Some(p);}}self.at=at;}self.comparison()}
 fn all(&mut self)->Option<Predicate>{let mut items=vec![self.atom()?];while self.take(&["and"]){items.push(self.atom()?);}Some(if items.len()==1{items.pop()?}else{Predicate::All{items}})}
 fn any(&mut self)->Option<Predicate>{let mut items=vec![self.all()?];while self.take(&["or"]){items.push(self.all()?);}Some(if items.len()==1{items.pop()?}else{Predicate::Any{items}})}
}
fn number(s:&str)->Option<Number>{let tokens=tokenize(s);let mut p=Parser{tokens:&tokens,at:0};let x=p.sum()?;if p.at==tokens.len(){Some(x)}else{None}}
fn predicate(s:&str)->Option<Predicate>{let tokens=tokenize(s);let mut p=Parser{tokens:&tokens,at:0};let x=p.any()?;if p.at==tokens.len(){Some(x)}else{None}}
impl Number{
 fn names(&self,out:&mut BTreeSet<String>){match self{Self::Field{name}=>{out.insert(name.clone());},Self::Arithmetic{left,right,..}=>{left.names(out);right.names(out);},_=>{}}}
 fn literals(&self,out:&mut BTreeSet<i64>){match self{Self::Literal{value}=>{out.insert(*value);},Self::Arithmetic{left,right,..}=>{left.literals(out);right.literals(out);},_=>{}}}
 fn eval(&self,env:&BTreeMap<String,i64>)->Result<i64,String>{match self{Self::Literal{value}=>Ok(*value),Self::Field{name}=>env.get(name).copied().ok_or("E_EVIDENCE: original transition field absent".into()),Self::Arithmetic{op,left,right}=>{let(a,b)=(left.eval(env)?,right.eval(env)?);match op.as_str(){"add"=>a.checked_add(b),"sub"=>a.checked_sub(b),"mul"=>a.checked_mul(b),_=>None}.ok_or("E_NUMERIC: original signed transition expression".into())}}}
 fn lower(&self,scope:&BTreeMap<String,Value>)->Result<Value,String>{Ok(match self{Self::Literal{value}=>c(json!(value)),Self::Field{name}=>scope.get(name).cloned().ok_or("E_SCOPE: original transition field")?,Self::Arithmetic{op,left,right}=>json!({"op":"integer","operator":op,"args":[left.lower(scope)?,right.lower(scope)?]})})}
}
impl Predicate{
 fn names(&self,out:&mut BTreeSet<String>){match self{Self::Comparison{left,right,..}=>{left.names(out);right.names(out);},Self::All{items}|Self::Any{items}=>for p in items{p.names(out);},Self::Not{value}=>value.names(out)}}
 fn literals(&self,out:&mut BTreeSet<i64>){match self{Self::Comparison{left,right,..}=>{left.literals(out);right.literals(out);},Self::All{items}|Self::Any{items}=>for p in items{p.literals(out);},Self::Not{value}=>value.literals(out)}}
 fn eval(&self,env:&BTreeMap<String,i64>)->Result<bool,String>{Ok(match self{Self::Comparison{op,left,right}=>{let(a,b)=(left.eval(env)?,right.eval(env)?);match op.as_str(){"eq"=>a==b,"ne"=>a!=b,"lt"=>a<b,"le"=>a<=b,"gt"=>a>b,"ge"=>a>=b,_=>return Err("E_TYPE: original comparison".into())}},Self::All{items}=>{for p in items{if !p.eval(env)?{return Ok(false);}}true},Self::Any{items}=>{for p in items{if p.eval(env)?{return Ok(true);}}false},Self::Not{value}=>!value.eval(env)?})}
 fn lower(&self,scope:&BTreeMap<String,Value>)->Result<Value,String>{Ok(match self{Self::Comparison{op,left,right}=>cmp(op,left.lower(scope)?,right.lower(scope)?),Self::All{items}|Self::Any{items}=>json!({"op":if matches!(self,Self::All{..}){"and"}else{"or"},"items":items.iter().map(|p|p.lower(scope)).collect::<Result<Vec<_>,_>>()?}),Self::Not{value}=>json!({"op":"not","value":value.lower(scope)?})})}
}
fn fields(s:&str)->Option<Vec<String>>{let names=s.split(',').map(str::trim).map(str::to_owned).collect::<Vec<_>>();if names.is_empty()||names.len()>16||names.iter().any(|x|!ident(x))||names.iter().collect::<BTreeSet<_>>().len()!=names.len(){None}else{Some(names)}}
pub(super) fn probe(original:&str,root:&str)->Result<Option<Value>,String>{
 let mut source=vec![];let mut start=0;for(end,ch)in original.char_indices().chain(std::iter::once((original.len(),'\n'))){if matches!(ch,'.'|';'|'\n'){if start<end&&!original[start..end].trim().is_empty(){let raw=&original[start..end];source.push(json!({"sourceRoot":root,"span":[start,end],"text":raw}));}start=end.saturating_add(ch.len_utf8());}}
 let Some(title)=source.first().and_then(|r|r["text"].as_str())else{return Ok(None)};let title=title.trim().to_ascii_lowercase();
 if !title.contains("declarative")||!title.contains("stateful")||!title.contains("optimization")||!title.split_whitespace().next().is_some_and(|v|matches!(v,"build"|"create"|"construct"|"design"|"implement")){return Ok(None);}
 let mut state=None;let mut event=None;let mut decisions=vec![];let mut constraints=vec![];let mut objectives=vec![];let mut updates=BTreeMap::new();let mut preserve=false;let mut returns=false;
 for row in source.iter().skip(1){let raw=row["text"].as_str().unwrap().trim().to_ascii_lowercase();
  if let Some(s)=raw.strip_prefix("state fields ").or_else(||raw.strip_prefix("state has ")){let Some(names)=fields(s)else{return Ok(None)};if state.replace(names).is_some(){return Ok(None);}}
  else if let Some(s)=raw.strip_prefix("event fields ").or_else(||raw.strip_prefix("events have ")){let Some(names)=fields(s)else{return Ok(None)};if event.replace(names).is_some(){return Ok(None);}}
  else if let Some(s)=raw.strip_prefix("choose "){let Some((name,rest))=s.split_once(" integer from ")else{return Ok(None)};let Some((min,max))=rest.split_once(" to ")else{return Ok(None)};let(Ok(min),Ok(max))=(min.parse::<i64>(),max.parse::<i64>())else{return Ok(None)};
   if !ident(name)||min>max||max==i64::MAX||max.checked_sub(min).is_none_or(|d|d>=128)||decisions.iter().any(|d:&Decision|d.name==name){return Ok(None);}decisions.push(Decision{name:name.into(),min,max});
  }else if let Some(s)=raw.strip_prefix("require "){let Some(p)=predicate(s)else{return Ok(None)};constraints.push(p);}
  else if let Some(s)=raw.strip_prefix("maximize ").or_else(||raw.strip_prefix("then maximize ")){let Some(n)=number(s)else{return Ok(None)};objectives.push(Goal{direction:"max".into(),expression:n});}
  else if let Some(s)=raw.strip_prefix("minimize ").or_else(||raw.strip_prefix("then minimize ")){let Some(n)=number(s)else{return Ok(None)};objectives.push(Goal{direction:"min".into(),expression:n});}
  else if let Some(s)=raw.strip_prefix("next "){let Some((k,value))=s.split_once(" equals ").or_else(||s.split_once(" is "))else{return Ok(None)};let Some(n)=number(value)else{return Ok(None)};if !ident(k)||updates.insert(k.into(),n).is_some(){return Ok(None);}}
  else if raw=="if no feasible decision preserve state"{preserve=true;}
  else if raw=="return state after each event"||raw=="return updated state after each event"{returns=true;}
  else{return Ok(None);}
 }
 let(Some(state),Some(event))=(state,event)else{return Ok(None)};if decisions.is_empty()||decisions.len()>3||constraints.is_empty()||constraints.len()>16||objectives.is_empty()||objectives.len()>4||!preserve||!returns{return Ok(None);}
 let count=decisions.iter().map(|d|(d.max-d.min+1)as u64).try_fold(1u64,|a,b|a.checked_mul(b)).unwrap_or(u64::MAX);if count>8192{return Ok(None);}
 let mut declared=BTreeSet::new();for name in state.iter().chain(event.iter()).chain(decisions.iter().map(|d|&d.name)){if !declared.insert(name.clone()){return Ok(None);}}
 if updates.keys().cloned().collect::<BTreeSet<_>>()!=state.iter().cloned().collect::<BTreeSet<_>>(){return Ok(None);}
 let mut used=BTreeSet::new();for p in &constraints{p.names(&mut used);}for g in &objectives{g.expression.names(&mut used);}for n in updates.values(){n.names(&mut used);}if !used.is_subset(&declared){return Ok(None);}
 let spec=Spec{state,event,decisions,constraints,objectives,updates};
 Ok(Some(json!({"schema":"asterion.control.declarative-transition-contract/1","complete":true,"originalObjective":original,"sourceRoot":root,"sourceClauses":source,"semantics":spec,"candidateDecisionSpace":count,"inferredAlgorithm":"finite lexicographic constrained transition search; stable ascending decision tie order; explicit preserve-state on infeasibility","originalAlgorithmSpecified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false})))
}
fn c(v:Value)->Value{json!({"op":"const","value":v})}fn v(n:&str)->Value{json!({"op":"var","name":n})}fn g(x:Value,k:&str)->Value{json!({"op":"get","value":x,"path":format!("/{k}")})}
fn cmp(op:&str,a:Value,b:Value)->Value{json!({"op":"compare","operator":op,"args":[a,b]})}fn iff(x:Value,a:Value,b:Value)->Value{json!({"op":"if","condition":x,"then":a,"else":b})}
fn rec(m:Vec<(&str,Value)>)->Value{json!({"op":"record","fields":m.into_iter().collect::<BTreeMap<_,_>>()})}
fn fold(collection:Value,initial:Value,item:&str,acc:&str,body:Value)->Value{json!({"op":"fold","value":collection,"initial":initial,"itemName":item,"indexName":format!("decision_index_{item}"),"accumulatorName":acc,"body":body})}
fn letv(name:&str,value:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":name,"value":value}],"body":body})}
fn build(spec:&Spec)->Result<Value,String>{Ok(build_strategy(spec,false)?.0)}
fn build_strategy(spec:&Spec,optimized:bool)->Result<(Value,Option<Value>),String>{
 let mut base=BTreeMap::new();for k in &spec.state{base.insert(k.clone(),g(v("prior"),k));}for k in &spec.event{base.insert(k.clone(),g(v("event"),k));}
 let optimization=if optimized{super::declarative_interval_optimizer::derive(&json!(spec),&base)?}else{None};
 let mut scope=base.clone();for(i,d)in spec.decisions.iter().enumerate(){scope.insert(d.name.clone(),v(&format!("decision_{i}")));}
 let choice=json!({"op":"record","fields":spec.decisions.iter().map(|d|(d.name.clone(),scope[&d.name].clone())).collect::<BTreeMap<_,_>>()});
 let scores=json!({"op":"record","fields":spec.objectives.iter().enumerate().map(|(i,g)|Ok((format!("goal_{i}"),g.expression.lower(&scope)?))).collect::<Result<BTreeMap<_,_>,String>>()?});
 let proposal=rec(vec![("found",c(json!(true))),("choice",choice),("scores",v("scores"))]);
 let leaf_acc=format!("best_{}",spec.decisions.len()-1);let mut better=c(json!(false));
 for(i,goal)in spec.objectives.iter().enumerate().rev(){let key=format!("goal_{i}");let now=g(v("scores"),&key);let old=g(g(v(&leaf_acc),"scores"),&key);better=iff(cmp("eq",now.clone(),old.clone()),better,cmp(if goal.direction=="max"{"gt"}else{"lt"},now,old));}
 let choose=letv("scores",scores,iff(g(v(&leaf_acc),"found"),iff(better,proposal.clone(),v(&leaf_acc)),proposal));
 let checks=spec.constraints.iter().map(|p|p.lower(&scope)).collect::<Result<Vec<_>,_>>()?;
 let leaf=iff(json!({"op":"and","items":checks}),choose,v(&leaf_acc));let mut search=leaf.clone();
 for(i,d)in spec.decisions.iter().enumerate().rev(){let initial=if i==0{c(json!({"found":false,"choice":null,"scores":null}))}else{v(&format!("best_{}",i-1))};let domain=json!({"op":"range","start":c(json!(d.min)),"end":c(json!(d.max+1))});search=fold(domain,initial,&format!("decision_{i}"),&format!("best_{i}"),search);}
 let evidence=if let Some(optimization)=optimization{
  let mut pruned=leaf;for(i,_)in spec.decisions.iter().enumerate().rev(){
   let initial=if i==0{c(json!({"found":false,"choice":null,"scores":null}))}else{v(&format!("best_{}",i-1))};
   let interval=format!("interval_{i}");let lo=g(v(&interval),"lo");let hi=g(v(&interval),"hi");let possible=json!({"op":"and","items":[g(v(&interval),"possible"),cmp("le",lo.clone(),hi.clone())]});
   let body=if i==0&&spec.decisions.len()==1&&optimization.endpoint.is_some(){letv("best_0",initial.clone(),letv("decision_0",optimization.endpoint.clone().unwrap(),pruned))}
   else{let domain=json!({"op":"range","start":lo,"end":{"op":"integer","operator":"add","args":[hi,c(json!(1))]}});fold(domain,initial.clone(),&format!("decision_{i}"),&format!("best_{i}"),pruned)};
   pruned=letv(&interval,optimization.intervals[i].clone(),iff(possible,body,initial));
  }
  search=iff(optimization.safe_guard,pruned,search);Some(optimization.evidence)
 }else{None};
 let mut output_scope=base;for d in &spec.decisions{output_scope.insert(d.name.clone(),g(g(v("selected"),"choice"),&d.name));}
 let updated=json!({"op":"record","fields":spec.updates.iter().map(|(k,n)|Ok((k.clone(),n.lower(&output_scope)?))).collect::<Result<BTreeMap<_,_>,String>>()?});
 let step=letv("prior",g(v("acc"),"state"),letv("selected",search,letv("next",iff(g(v("selected"),"found"),updated,v("prior")),rec(vec![("state",v("next")),("trace",json!({"op":"concat","args":[g(v("acc"),"trace"),{"op":"array","items":[v("next")]}]}))]))));
 let body=g(fold(json!({"op":"input","path":"/problem/events"}),rec(vec![("state",json!({"op":"input","path":"/problem/initial"})),("trace",c(json!([])))]),"event","acc",step),"trace");
 let p=program(body,&BTreeMap::new());analysis::pure_closed(&p)?;Ok((p,evidence))
}
fn oracle(spec:&Spec,input:&Value,cancel:&AtomicBool)->Result<(Value,usize),String>{
 let mut state=input["initial"].clone();let mut trace=vec![];let mut feasible=0;
 for event in input["events"].as_array().ok_or("E_TYPE: original event sequence")?{
  let mut env=BTreeMap::new();for k in &spec.state{env.insert(k.clone(),state[k].as_i64().ok_or("E_TYPE: original state register")?);}for k in &spec.event{env.insert(k.clone(),event[k].as_i64().ok_or("E_TYPE: original event register")?);}
  fn visit(i:usize,s:&Spec,env:&mut BTreeMap<String,i64>,best:&mut Option<(Vec<i64>,BTreeMap<String,i64>)>,cancel:&AtomicBool)->Result<(),String>{
   if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: declarative decision oracle".into());}
   if i<s.decisions.len(){let d=&s.decisions[i];for n in d.min..=d.max{env.insert(d.name.clone(),n);visit(i+1,s,env,best,cancel)?;}return Ok(());}
   for constraint in &s.constraints{if !constraint.eval(env)?{return Ok(());}}
   let scores=s.objectives.iter().map(|g|g.expression.eval(env)).collect::<Result<Vec<_>,_>>()?;
   let better=best.as_ref().is_none_or(|(old,_)|scores.iter().zip(old).zip(&s.objectives).find(|((a,b),_)|a!=b).is_some_and(|((a,b),g)|if g.direction=="max"{a>b}else{a<b}));
   if better{*best=Some((scores,s.decisions.iter().map(|d|(d.name.clone(),env[&d.name])).collect()));}Ok(())
  }
  let mut best=None;visit(0,spec,&mut env,&mut best,cancel)?;if let Some((_,decision))=best{env.extend(decision);state=json!(spec.updates.iter().map(|(k,n)|Ok((k.clone(),n.eval(&env)?))).collect::<Result<BTreeMap<_,_>,String>>()?);feasible+=1;}trace.push(state.clone());
 }Ok((json!(trace),feasible))
}
fn cases(spec:&Spec,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let mut literals=BTreeSet::from([-3_i64,-1,0,1,2,4,7,10]);for d in &spec.decisions{for n in [d.min.saturating_sub(1),d.min,d.max,d.max.saturating_add(1)]{literals.insert(n);}}for p in &spec.constraints{p.literals(&mut literals);}
 let values=literals.into_iter().filter(|v|v.unsigned_abs()<=100000).collect::<Vec<_>>();let mut out=vec![];
 for seed in 0..8{let initial=spec.state.iter().enumerate().map(|(i,k)|(k.clone(),values[(seed*3+i*5+2)%values.len()])).collect::<BTreeMap<_,_>>();let events=(0..4).map(|j|spec.event.iter().enumerate().map(|(i,k)|(k.clone(),values[(seed*(i+1)+j*3+i*i+4)%values.len()])).collect::<BTreeMap<_,_>>()).collect::<Vec<_>>();
  let input=json!({"initial":initial,"events":events});let (expected,feasible)=oracle(spec,&input,cancel)?;out.push(json!({"input":{"problem":input},"expected":expected,"originalIndependentOracleFeasibleEvents":feasible,"origin":"source literal/decision boundary generated trace","independentlyAuthored":false}));
 }
 let empty=json!({"initial":spec.state.iter().map(|k|(k.clone(),0)).collect::<BTreeMap<_,_>>(),"events":[]});out.push(json!({"input":{"problem":empty},"expected":[],"originalIndependentOracleFeasibleEvents":0,"origin":"empty original event sequence","independentlyAuthored":false}));Ok(out)
}
pub(super) fn construct(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let objective=q["objective"].as_str().ok_or("E_TYPE: original declarative transition objective")?;let root=q["sourceRoot"].as_str().ok_or("E_TYPE: original declarative source")?;
 let Some(contract)=probe(objective,root)?else{return Ok(json!({"state":"native-declarative-transition-unresolved","complete":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));};
 let spec:Spec=serde_json::from_value(contract["semantics"].clone()).map_err(|e|e.to_string())?;let baseline=build(&spec)?;let (optimized,optimization)=build_strategy(&spec,true)?;let mut p=baseline.clone();let mut grant=q["grant"].clone();let memory=grant["memoryBytes"].as_u64().unwrap_or(128<<20).checked_sub(resident_bytes(q)?.saturating_mul(2)).ok_or("E_RESOURCE: original transition retention")?;grant["memoryBytes"]=json!(memory);
 let mut evaluations=cases(&spec,cancel)?;if optimization.is_some(){
  let mut outside=evaluations[0]["input"]["problem"].clone();outside["initial"][&spec.state[0]]=json!(10017);let(expected,feasible)=oracle(&spec,&outside,cancel)?;
  evaluations.push(json!({"input":{"problem":outside},"expected":expected,"originalIndependentOracleFeasibleEvents":feasible,"origin":"outside signed optimization envelope; original exhaustive fallback","independentlyAuthored":false}));
 }
 let mut baseline_steps=0u64;for row in &mut evaluations{let run=crate::cognition::continuation::run(&baseline,&row["input"],&grant,cancel)?;if run["state"]!="completed"||run["result"]!=row["expected"]{return Ok(json!({"state":"native-declarative-transition-verification-unresolved","complete":false,"contract":contract,"witness":row,"native":run,"publicationAuthorized":false,"externalEffectsAuthorized":false}));}let steps=run["receipt"]["totalSteps"].as_u64().unwrap_or(0);baseline_steps=baseline_steps.saturating_add(steps);row["baselineNativeSteps"]=json!(steps);row["actual"]=run["result"].clone();row["matched"]=json!(true);}
 let mut optimized_steps=0u64;let mut witness=Value::Null;let mut selected=false;
 if optimization.is_some(){for row in &mut evaluations{let run=crate::cognition::continuation::run(&optimized,&row["input"],&grant,cancel)?;if run["state"]!="completed"||run["result"]!=row["expected"]{witness=json!({"input":row["input"],"expected":row["expected"],"state":run["state"],"actual":run["result"]});break;}let steps=run["receipt"]["totalSteps"].as_u64().unwrap_or(0);optimized_steps=optimized_steps.saturating_add(steps);row["affineNativeSteps"]=json!(steps);row["affineMatched"]=json!(true);}
  if witness.is_null()&&optimized_steps>0&&optimized_steps<baseline_steps{p=optimized;selected=true;}
 }
 let algorithm_selection=json!({"selected":if selected{"affine-derived"}else{"exhaustive"},"sourceDerivedOptimization":optimization,"baselineProspectiveNativeSteps":baseline_steps,"affineProspectiveNativeSteps":optimized_steps,"actualMatchedAllIndependentProspectives":optimization.is_some()&&witness.is_null(),"optimizationCounterexample":witness,"actualMeasuredImprovement":selected});
 let pin=digest("control.target-source-program",&p)?;let mut files=vec![];for language in ["python","java","javascript"]{let emitted=super::source_backends::emit(&json!({"program":p,"language":language}))?;files.extend(emitted["generatedFiles"].as_array().unwrap().iter().cloned().map(|mut f|{f["language"]=json!(language);f}));}
 let source=serde_json::to_string_pretty(&contract).map_err(|e|e.to_string())?;files.push(json!({"path":"transition-contract.json","source":source,"sha256":asterion_store::persistence::hash(source.as_bytes()),"language":"json"}));
 let result=json!({"schema":"asterion.control.native-declarative-transition/1","state":"native-declarative-transition-source-proposed","originalObjective":objective,"sourceRoot":root,"contract":contract,"mechanismDigest":pin,"program":p,"generatedFiles":files,"prospectiveEvaluation":evaluations,"complete":true,"objectiveComplete":false,"originalAlgorithmInferredFromConstraints":true,"algorithmSelection":algorithm_selection,"domainSpecificGeneratorUsed":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 if resident_bytes(&result)?.saturating_mul(2)>memory{return Err("E_RESOURCE: declarative transition result retention".into());}Ok(result)
}

#[path="state_space_planning.rs"] mod state_space_planning;
pub(super) fn probe_planning(original:&str,root:&str)->Result<Option<Value>,String>{state_space_planning::probe(original,root)}
pub(super) fn construct_planning(q:&Value,cancel:&AtomicBool)->Result<Value,String>{state_space_planning::construct(q,cancel)}
#[path="learned_state_goal_planner.rs"] mod learned_state_goal_planner;
pub(super) fn probe_learned_state_planning(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{learned_state_goal_planner::probe(original,root,projects)}
pub(super) fn construct_learned_state_planning(q:&Value,cancel:&AtomicBool)->Result<Value,String>{learned_state_goal_planner::construct(q,cancel)}

#[path="bounded_source_search.rs"] mod bounded_source_search;
#[path="multi_skill_goal_planner.rs"] mod multi_skill_goal_planner;
pub(super) fn probe_multi_skill_planning(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{multi_skill_goal_planner::probe(original,root,projects)}
pub(super) fn construct_multi_skill_planning(q:&Value,cancel:&AtomicBool)->Result<Value,String>{multi_skill_goal_planner::construct(q,cancel)}
